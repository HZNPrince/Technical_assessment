use crate::users::model::User;
use chrono::{DateTime, Duration, Utc};
use rand::Rng;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::password;

#[derive(Debug, FromRow)]
#[allow(dead_code)]
pub struct LoginChallenge {
    pub id: Uuid,
    pub user_id: Uuid,
    pub code_hash: String,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

pub fn generate_code() -> String {
    format!("{:06}", rand::thread_rng().gen_range(0..=999_999))
}

pub async fn create_challenge(
    db: &PgPool,
    user: &User,
    ttl_seconds: i64,
) -> anyhow::Result<(Uuid, String)> {
    let challenge_id = Uuid::new_v4();
    let code = generate_code();
    let code_hash = password::hash_password(&code)?;
    let expires_at = Utc::now() + Duration::seconds(ttl_seconds);

    sqlx::query(
        r#"
        INSERT INTO login_challenges (id, user_id, code_hash, expires_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(challenge_id)
    .bind(user.id)
    .bind(code_hash)
    .bind(expires_at)
    .execute(db)
    .await?;

    Ok((challenge_id, code))
}

pub async fn verify_challenge(
    db: &PgPool,
    challenge_id: Uuid,
    code: &str,
) -> anyhow::Result<Option<Uuid>> {
    let Some(challenge) = sqlx::query_as::<_, LoginChallenge>(
        r#"
        SELECT id, user_id, code_hash, expires_at, used_at, created_at
        FROM login_challenges
        WHERE id = $1
        "#,
    )
    .bind(challenge_id)
    .fetch_optional(db)
    .await?
    else {
        return Ok(None);
    };

    if challenge.used_at.is_some() || challenge.expires_at <= Utc::now() {
        return Ok(None);
    }
    if !password::verify_password(code, &challenge.code_hash) {
        return Ok(None);
    }

    let updated = sqlx::query(
        "UPDATE login_challenges SET used_at = now() WHERE id = $1 AND used_at IS NULL",
    )
    .bind(challenge.id)
    .execute(db)
    .await?;

    if updated.rows_affected() == 1 {
        Ok(Some(challenge.user_id))
    } else {
        Ok(None)
    }
}
