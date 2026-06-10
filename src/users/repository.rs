use super::model::{Role, User};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn upsert_user(
    db: &PgPool,
    full_name: &str,
    email: &str,
    hashed_password: &str,
    role: Role,
) -> sqlx::Result<User> {
    sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (id, full_name, email, hashed_password, role)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (email) DO UPDATE
        SET full_name = EXCLUDED.full_name,
            hashed_password = EXCLUDED.hashed_password,
            role = EXCLUDED.role,
            updated_at = now()
        RETURNING id, full_name, email, hashed_password, role, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(full_name)
    .bind(email)
    .bind(hashed_password)
    .bind(role.as_str())
    .fetch_one(db)
    .await
}

pub async fn find_by_email(db: &PgPool, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, full_name, email, hashed_password, role, created_at, updated_at FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(db)
    .await
}

pub async fn find_by_id(db: &PgPool, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as::<_, User>(
        "SELECT id, full_name, email, hashed_password, role, created_at, updated_at FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}
