use crate::tasks::model::AssignedTasksPayload;
use anyhow::Context;
use redis::{aio::ConnectionManager, AsyncCommands};
use uuid::Uuid;

#[derive(Clone)]
pub struct TaskCache {
    manager: ConnectionManager,
}

impl TaskCache {
    pub async fn connect(redis_url: &str) -> anyhow::Result<Self> {
        let client = redis::Client::open(redis_url).context("invalid REDIS_URL")?;
        let manager = ConnectionManager::new(client)
            .await
            .context("failed to connect to Redis")?;
        Ok(Self { manager })
    }

    pub async fn get(&self, user_id: Uuid) -> anyhow::Result<Option<AssignedTasksPayload>> {
        let key = cache_key(user_id);
        let mut conn = self.manager.clone();
        let value: Option<String> = conn.get(key).await?;
        value
            .map(|raw| serde_json::from_str(&raw).context("failed to decode cached task payload"))
            .transpose()
    }

    pub async fn set(&self, user_id: Uuid, payload: &AssignedTasksPayload) -> anyhow::Result<()> {
        let key = cache_key(user_id);
        let value = serde_json::to_string(payload).context("failed to encode task payload")?;
        let mut conn = self.manager.clone();
        let _: () = conn.set(key, value).await?;
        Ok(())
    }

    pub async fn invalidate(&self, user_id: Uuid) -> anyhow::Result<()> {
        let key = cache_key(user_id);
        let mut conn = self.manager.clone();
        let _: () = conn.del(key).await?;
        Ok(())
    }
}

fn cache_key(user_id: Uuid) -> String {
    format!("view-my-tasks:{user_id}")
}
