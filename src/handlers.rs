use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};

use crate::model::{ApiResponse, CreateTaskInput, Task, TaskPriority, TaskStatus, UpdateTaskStatusInput};
use crate::state::AppState;

/// 健康检查
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().timestamp_millis(),
        "runtime": "Rust Tokio + Axum"
    }))
}

/// 示例参考：获取所有任务
/// 演示：从 Axum State 中提取只读锁，读取数据并封装为强类型响应
pub async fn get_tasks(State(state): State<AppState>) -> Json<ApiResponse<Vec<Task>>> {
    // 1. 获取异步读锁 (Read Lock)，支持高并发并发读取
    let tasks_guard = state.tasks.read().await;

    // 2. 克隆数据用于序列化
    let tasks = tasks_guard.clone();

    Json(ApiResponse {
        success: true,
        data: Some(tasks),
        error: None,
        timestamp: chrono::Utc::now().timestamp_millis(),
    })
}

/// 【你的任务 1】：创建新任务
/// 请求：POST /api/tasks
/// 参数：State(state), Json(payload): Json<CreateTaskInput>
/// 目标：
/// 1. 构造一个 Task 实例：
///    - id: format!("task-{}", chrono::Utc::now().timestamp_millis())
///    - title: payload.title
///    - description: payload.description.unwrap_or_default()
///    - priority: payload.priority.unwrap_or(TaskPriority::Medium)
///    - status: TaskStatus::Todo
///    - created_at: chrono::Utc::now().to_rfc3339()
/// 2. 获取异步写锁：let mut tasks = state.tasks.write().await;
/// 3. 将新任务插入到数组头部：tasks.insert(0, new_task.clone());
/// 4. 返回 (StatusCode::CREATED, Json(ApiResponse { ... }))
pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTaskInput>,
) -> (StatusCode, Json<ApiResponse<Task>>) {
    // TODO: 请在此编写你的代码
    todo!("实现 create_task")
}

/// 【你的任务 2】：流转任务状态
/// 请求：PATCH /api/tasks/:id/status
/// 参数：State(state), Path(id): Path<String>, Json(payload): Json<UpdateTaskStatusInput>
/// 目标：
/// 1. 获取异步写锁：let mut tasks = state.tasks.write().await;
/// 2. 在数组中寻找对应 id 的任务：
///    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
///        task.status = payload.status;
///        // 返回 200 OK
///    } else {
///        // 返回 404 NOT_FOUND
///    }
pub async fn update_task_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTaskStatusInput>,
) -> Result<Json<ApiResponse<Task>>, (StatusCode, Json<ApiResponse<Task>>)> {
    // TODO: 请在此编写你的代码
    todo!("实现 update_task_status")
}
