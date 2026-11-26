use std::sync::Arc;
use tokio::sync::RwLock;

use crate::model::{Task, TaskPriority, TaskStatus};

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<RwLock<Vec<Task>>>,
}

impl AppState {
    pub fn new() -> Self {
        let initial_tasks = vec![
            Task {
                id: "task-1".to_string(),
                title: "搭建 OmniFlow 极速全栈 Monorepo 骨架".to_string(),
                description: "基于 Vite+ (Rolldown/Oxlint) 与 Rust 契约打通".to_string(),
                status: TaskStatus::Done,
                priority: TaskPriority::Urgent,
                created_at: chrono::Utc::now().to_rfc3339(),
            },
            Task {
                id: "task-2".to_string(),
                title: "在前端接入 TanStack Router 与 Query".to_string(),
                description: "实现 100% 类型安全路由与缓存同步引擎".to_string(),
                status: TaskStatus::InProgress,
                priority: TaskPriority::High,
                created_at: chrono::Utc::now().to_rfc3339(),
            },
            Task {
                id: "task-3".to_string(),
                title: "将后端全量升级为纯 Rust 架构".to_string(),
                description: "采用 Tokio + Axum + ts-rs 实现高吞吐系统级服务".to_string(),
                status: TaskStatus::Todo,
                priority: TaskPriority::Medium,
                created_at: chrono::Utc::now().to_rfc3339(),
            },
        ];

        Self {
            tasks: Arc::new(RwLock::new(initial_tasks)),
        }
    }
}
