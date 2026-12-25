use std::sync::Arc;

use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::{query, query_as, sqlite::SqliteQueryResult, Result, SqlitePool};

use crate::{
    conversation_messages::ConversationMessage,
    server::{
        CreateTextTodo, QUERY_DELETE, QUERY_DELETE_MESSAGE, QUERY_FETCH_ARCHIVED,
        QUERY_FETCH_MESSAGES, QUERY_FETCH_MESSAGE_BY_ID, QUERY_FETCH_MESSAGE_OLDER_THAN,
        QUERY_FETCH_TODOS, QUERY_FETCH_TODO_BY_ID, QUERY_INSERT_CHECKBOXES, QUERY_INSERT_TEXT,
        QUERY_NEW_MESSAGE, QUERY_PATCH_CHECKBOXES, QUERY_PATCH_CHECKBOXES_CONTENT,
        QUERY_PATCH_TEXT, QUERY_TOGGLE_ARCHIVE,
    },
    todo::{self, Checkboxes},
};

pub async fn select_todos(
    State(pool): State<Arc<SqlitePool>>,
    is_archived: bool,
) -> Vec<todo::Todo> {
    tracing::info!("fetch_todos");
    let query = if is_archived {
        QUERY_FETCH_ARCHIVED
    } else {
        QUERY_FETCH_TODOS
    };
    query_as::<_, todo::Todo>(query)
        .fetch_all(&*pool)
        .await
        .unwrap_or_else(|error| panic!("sqlx coudln't execute query : {error:?}"))
}

pub async fn select_todo_by_id(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Result<todo::Todo, sqlx::Error> {
    tracing::info!("get_todo_by_id: id {id}");
    let query = query_as::<_, todo::Todo>(QUERY_FETCH_TODO_BY_ID).bind(id);
    let todo = query.fetch_one(&*pool).await;
    tracing::info!("get_todo_by_id found id {id}: todo {todo:#?}");
    todo
}

pub async fn insert_text(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: String,
) -> Result<SqliteQueryResult, sqlx::Error> {
    tracing::info!("insert_text: {title} - {content}");
    let query = query(QUERY_INSERT_TEXT).bind(title).bind(content);
    let result = query.execute(&*pool).await;
    tracing::info!("insert_text: {result:?}");
    result
}

pub async fn insert_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: Checkboxes,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let content_json = serde_json::to_string(&content)
        .unwrap_or_else(|error| panic!("serde_json couldn't encode Checkboxes content: {error:?}"));
    let query = query(QUERY_INSERT_CHECKBOXES)
        .bind(title)
        .bind(content_json);
    let result = query.execute(&*pool).await;
    tracing::info!("insert_checkboxes_inner {result:?}");
    result
}

pub async fn update_text(
    State(pool): State<Arc<SqlitePool>>,
    id: u32,
    Json(payload): Json<CreateTextTodo>,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let query = query(QUERY_PATCH_TEXT)
        .bind(payload.content)
        .bind(payload.title)
        .bind(id);
    let result = query.execute(&*pool).await;
    tracing::info!("patch_todo_text: {result:?}");
    result
}

pub async fn update_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    id: i64,
    title: String,
    content: Checkboxes,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let content_json =
        serde_json::to_string(&content).map_err(|e| sqlx::Error::Decode(e.into()))?;
    let query = query(QUERY_PATCH_CHECKBOXES)
        .bind(content_json)
        .bind(title)
        .bind(id);
    query.execute(&*pool).await
}

pub async fn update_checkboxes_content(
    State(pool): State<Arc<SqlitePool>>,
    id: i64,
    content: Checkboxes,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let content_json =
        serde_json::to_string(&content).map_err(|e| sqlx::Error::Decode(e.into()))?;
    let query = query(QUERY_PATCH_CHECKBOXES_CONTENT)
        .bind(content_json)
        .bind(id);
    query.execute(&*pool).await
}

pub async fn update_toggle_archive(
    State(pool): State<Arc<SqlitePool>>,
    id: u32,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let query = query(QUERY_TOGGLE_ARCHIVE).bind(id);
    query.execute(&*pool).await
}

pub async fn delete_by_id(
    State(pool): State<Arc<SqlitePool>>,
    id: u32,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let query = query(QUERY_DELETE).bind(id);
    query.execute(&*pool).await
}

pub async fn select_messages(
    State(pool): State<Arc<SqlitePool>>,
    limit: u32,
    before: u32,
) -> Vec<ConversationMessage> {
    // let query = query(QUERY_FETCH_MESSAGES).bind(limit).bind(before);
    query_as::<_, ConversationMessage>(QUERY_FETCH_MESSAGES)
        .bind(limit)
        .bind(before)
        .fetch_all(&*pool)
        .await
        .unwrap_or_else(|error| panic!("sqlx coudln't execute query : {error:?}"))
}

pub async fn get_message_by_id(
    State(pool): State<Arc<SqlitePool>>,
    id: u32,
) -> Option<ConversationMessage> {
    match query_as::<_, ConversationMessage>(QUERY_FETCH_MESSAGE_BY_ID)
        .bind(id)
        .fetch_one(&*pool)
        .await
    {
        Ok(message) => Some(message),
        Err(e) => {
            tracing::info!("Coudln't get message id: {id} - {e:#?}");
            None
        }
    }
}

pub async fn get_message_older_than(
    State(pool): State<Arc<SqlitePool>>,
    a_month_ago_ts: u64,
) -> Result<Vec<ConversationMessage>> {
    query_as::<_, ConversationMessage>(QUERY_FETCH_MESSAGE_OLDER_THAN)
        .bind(a_month_ago_ts as i64)
        .fetch_all(&*pool)
        .await
}

pub async fn create_message(
    State(pool): State<Arc<SqlitePool>>,
    message: &ConversationMessage,
) -> Result<i64, sqlx::Error> {
    let query = query(QUERY_NEW_MESSAGE)
        .bind(message.created_at as i64)
        .bind(message.kind.to_str())
        .bind(&message.content)
        .bind(&message.filename)
        .bind(&message.stored_name)
        .bind(&message.mime_type)
        .bind(message.size);
    let result = query.execute(&*pool).await?;

    Ok(result.last_insert_rowid())
}

pub async fn delete_message_by_id(
    State(pool): State<Arc<SqlitePool>>,
    id: i64,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let query = query(QUERY_DELETE_MESSAGE).bind(id);
    query.execute(&*pool).await
}
