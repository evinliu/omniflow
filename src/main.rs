use std::net::SocketAddr;
use axum::{
    routing::{get, patch, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use omniflow_server::handlers;
use omniflow_server::state::AppState;

#[tokio::main]
async fn main() {
    // 1. 初始化结构化日志追踪
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "omniflow_server=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 2. 初始化全局共享状态
    let state = AppState::new();

    // 3. 配置跨域规则 (CORS)
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 4. 构建 Axum 路由树
    let app = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/api/tasks", get(handlers::get_tasks))
        .route("/api/tasks", post(handlers::create_task))
        .route("/api/tasks/{id}/status", patch(handlers::update_task_status))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    // 5. 绑定端口并启动服务
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3001);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("🚀 [OmniFlow Rust Server] running on http://localhost:{}", port);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use omniflow_server::model::*;
    use ts_rs::TS;

    #[test]
    fn export_bindings() {
        TaskStatus::export().expect("Failed to export TaskStatus");
        TaskPriority::export().expect("Failed to export TaskPriority");
        Task::export().expect("Failed to export Task");
        CreateTaskInput::export().expect("Failed to export CreateTaskInput");
        UpdateTaskStatusInput::export().expect("Failed to export UpdateTaskStatusInput");
    }
}
