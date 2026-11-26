use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;

use omniflow_server::handlers::{create_task, get_tasks, update_task_status};
use omniflow_server::model::{CreateTaskInput, TaskPriority, TaskStatus, UpdateTaskStatusInput};
use omniflow_server::state::AppState;

#[tokio::test]
async fn test_get_tasks_returns_initial_tasks() {
    let state = AppState::new();
    let Json(res) = get_tasks(State(state)).await;
    assert!(res.success);
    let tasks = res.data.unwrap();
    assert_eq!(tasks.len(), 3);
}

#[tokio::test]
async fn test_create_task_adds_new_task() {
    let state = AppState::new();
    let input = CreateTaskInput {
        title: "Rust 单元测试任务".to_string(),
        description: Some("验证 create_task handler".to_string()),
        priority: Some(TaskPriority::Urgent),
    };

    let (status, Json(res)) = create_task(State(state.clone()), Json(input)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(res.success);
    let created = res.data.unwrap();
    assert_eq!(created.title, "Rust 单元测试任务");
    assert_eq!(created.priority, TaskPriority::Urgent);
    assert_eq!(created.status, TaskStatus::Todo);

    // 验证状态已写入全局状态
    let Json(list_res) = get_tasks(State(state)).await;
    let list = list_res.data.unwrap();
    assert_eq!(list.len(), 4);
    assert_eq!(list[0].id, created.id);
}

#[tokio::test]
async fn test_update_task_status_lifecycle() {
    let state = AppState::new();

    // 1. 成功流转现有任务
    let update_input = UpdateTaskStatusInput {
        status: TaskStatus::InProgress,
    };
    let res = update_task_status(
        State(state.clone()),
        Path("task-3".to_string()),
        Json(update_input),
    )
    .await;

    assert!(res.is_ok());
    let Json(ok_res) = res.unwrap();
    assert!(ok_res.success);
    assert_eq!(ok_res.data.unwrap().status, TaskStatus::InProgress);

    // 2. 针对不存在的 ID 返回 404
    let not_found_input = UpdateTaskStatusInput {
        status: TaskStatus::Done,
    };
    let err_res = update_task_status(
        State(state),
        Path("non-existent-999".to_string()),
        Json(not_found_input),
    )
    .await;

    assert!(err_res.is_err());
    let (status_code, Json(err_body)) = err_res.unwrap_err();
    assert_eq!(status_code, StatusCode::NOT_FOUND);
    assert!(!err_body.success);
    assert!(err_body.error.unwrap().contains("non-existent-999"));
}
