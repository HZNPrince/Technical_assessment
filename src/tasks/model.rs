use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

impl TaskPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Clone, Debug, FromRow)]
#[allow(dead_code)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub created_by_id: Uuid,
    pub assigned_to_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, FromRow)]
pub struct AssignedTaskRow {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TaskResponse {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize, Serialize)]
pub struct AssignedTaskResponse {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Clone, Debug, serde::Deserialize, Serialize)]
pub struct ViewUser {
    pub email: String,
    pub role: String,
}

#[derive(Clone, Debug, serde::Deserialize, Serialize)]
pub struct AssignedTasksSummary {
    pub total_assigned_tasks: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct CacheMeta {
    pub hit: bool,
}

#[derive(Clone, Debug, serde::Deserialize, Serialize)]
pub struct AssignedTasksPayload {
    pub user: ViewUser,
    pub tasks: Vec<AssignedTaskResponse>,
    pub summary: AssignedTasksSummary,
}

#[derive(Clone, Debug, Serialize)]
pub struct ViewMyTasksResponse {
    pub user: ViewUser,
    pub tasks: Vec<AssignedTaskResponse>,
    pub summary: AssignedTasksSummary,
    pub cache: CacheMeta,
}

impl ViewMyTasksResponse {
    pub fn from_payload(payload: AssignedTasksPayload, hit: bool) -> Self {
        Self {
            user: payload.user,
            tasks: payload.tasks,
            summary: payload.summary,
            cache: CacheMeta { hit },
        }
    }
}

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
}

#[derive(Deserialize)]
pub struct AssignTasksRequest {
    pub task_ids: Vec<Uuid>,
    pub assignee_email: String,
}

#[derive(Serialize)]
pub struct AssignTasksResponse {
    pub assigned_to: String,
    pub assigned_count: u64,
}
