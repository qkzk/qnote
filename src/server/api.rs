use std::sync::Arc;

use axum::{
    extract::State,
    routing::{delete, get, patch, post},
    Json, Router,
};
use sqlx::{query_as, Pool, Sqlite, SqlitePool};
use tower_http::services::ServeDir;

use crate::{
    server::{QUERY_FETCH_ARCHIVED, QUERY_FETCH_TODOS},
    todo,
};

pub fn router(shared_pool: Arc<Pool<Sqlite>>) -> Router<()> {
    Router::new()
        .route("/api2/get_todos", get(get_todos))
        .nest_service("/static", ServeDir::new("static")) // Serve static files
        .with_state(shared_pool)
}

async fn fetch_todos(State(pool): State<Arc<SqlitePool>>, is_archived: bool) -> Vec<todo::Todo> {
    tracing::info!("fetch_todos");
    let query = if is_archived {
        QUERY_FETCH_ARCHIVED
    } else {
        QUERY_FETCH_TODOS
    };
    query_as::<_, todo::Todo>(query)
        .fetch_all(&*pool)
        .await
        .unwrap_or_else(|error| panic!("sqlx coudln't execute query: {error:?}"))
}

async fn get_todos(State(pool): State<Arc<SqlitePool>>) -> Json<Vec<todo::Todo>> {
    Json(fetch_todos(State(pool), false).await)
}
