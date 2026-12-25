use std::sync::Arc;

use axum::extract::State;
use sqlx::SqlitePool;

use crate::server::{
    sql::{self, delete_message_by_id},
    UPLOAD_DIR,
};

/// A month of 30 days has 24 hours of 3600 seconds.
const A_MONTH_IN_SECONDS: u64 = 30 * 24 * 3600;

/// Delete every message older than a month from database
/// Remove associated files from file system if necessary
pub async fn clean_old_messages(State(pool): State<Arc<SqlitePool>>) {
    let a_month_ago_ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .saturating_sub(A_MONTH_IN_SECONDS);
    let Ok(messages) = sql::get_message_older_than(State(pool.clone()), a_month_ago_ts).await
    else {
        tracing::info!("Couldn't get messages older than {a_month_ago_ts}");
        return;
    };
    let Some(upload_dir) = UPLOAD_DIR.get() else {
        tracing::info!("upload dir should be set from config");
        return;
    };
    for message in &messages {
        message.delete_file(upload_dir).await;
        if let Err(error) = delete_message_by_id(State(pool.clone()), message.id).await {
            tracing::info!("Couldn't delete message {id} - {error:#?}", id = message.id);
        } else {
            tracing::info!("Deleted old message {id}", id = message.id);
        }
    }
}
