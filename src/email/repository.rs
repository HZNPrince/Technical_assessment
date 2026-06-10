use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, FromRow, Serialize)]
pub struct EmailLog {
    pub id: Uuid,
    pub to_email: String,
    pub subject: String,
    pub body: String,
    pub code: Option<String>,
    pub challenge_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

pub async fn insert_email_log(
    db: &PgPool,
    to_email: &str,
    subject: &str,
    body: &str,
    code: Option<&str>,
    challenge_id: Option<Uuid>,
) -> sqlx::Result<EmailLog> {
    sqlx::query_as::<_, EmailLog>(
        r#"
        INSERT INTO email_logs (id, to_email, subject, body, code, challenge_id)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, to_email, subject, body, code, challenge_id, created_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(to_email)
    .bind(subject)
    .bind(body)
    .bind(code)
    .bind(challenge_id)
    .fetch_one(db)
    .await
}

pub async fn latest_email_log(db: &PgPool) -> sqlx::Result<Option<EmailLog>> {
    sqlx::query_as::<_, EmailLog>(
        r#"
        SELECT id, to_email, subject, body, code, challenge_id, created_at
        FROM email_logs
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .fetch_optional(db)
    .await
}
