use std::sync::Arc;

use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::{query, query_as, sqlite::SqliteQueryResult, SqlitePool};

use crate::{
    server::{
        CreateTextTodo, QUERY_DELETE, QUERY_FETCH_ARCHIVED, QUERY_FETCH_TODOS,
        QUERY_FETCH_TODO_BY_ID, QUERY_INSERT_CHECKBOXES, QUERY_INSERT_TEXT, QUERY_PATCH_CHECKBOXES,
        QUERY_PATCH_CHECKBOXES_CONTENT, QUERY_PATCH_TEXT, QUERY_TOGGLE_ARCHIVE,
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
