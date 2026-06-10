use crate::{cache::TaskCache, config::Config, db, email, tasks, users};
use axum::{routing::{get, post}, Router};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: PgPool,
    pub task_cache: TaskCache,
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        let db = db::connect(&config.database_url).await?;
        let task_cache = TaskCache::connect(&config.redis_url).await?;
        Ok(Self { config, db, task_cache })
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/seed/users", post(users::handlers::seed_users))
        .route("/auth/login", post(crate::auth::handlers::login))
        .route("/auth/verify-2fa", post(crate::auth::handlers::verify_2fa))
        .route("/dev/email-logs/latest", get(email::handlers::latest_email_log))
        .route("/tasks", post(tasks::handlers::create_task))
        .route("/tasks/assign", post(tasks::handlers::assign_tasks))
        .route("/tasks/view-my-tasks", get(tasks::handlers::view_my_tasks))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
