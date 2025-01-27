use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, patch, post},
    Router,
};
use dotenv::dotenv;
use serde::Deserialize;
use sqlx::{query, query_as, sqlite::SqlitePool, QueryBuilder};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::todo;

// Define the request payload structure
#[derive(Deserialize, Debug)]
struct CreateTextTodo {
    title: String,
    content: String,
}

#[tokio::main]
pub async fn serve() {
    dotenv().ok();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    // Initialize SQLite connection pool
    let pool = SqlitePool::connect("sqlite:todos.db").await.unwrap();

    // Create tables if they don't exist
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();

    // Wrap pool in an `Arc` for sharing across the app
    let shared_pool = Arc::new(pool);

    // Set up routes
    let app = Router::new()
        .route("/get_todos", get(get_todos))
        .route("/post_text", post(post_text))
        .route("/delete_todo/{id}", delete(delete_todo))
        .route("/toggle_archived/{id}", patch(toggle_archived))
        .route("/update_text/{id}", patch(update_text))
        .route("/search/{key}", get(search))
        .with_state(shared_pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:6000")
        .await
        .expect("Tokio couldn't bind 0.0.0.0:6000");
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

// Handler to fetch all todos
async fn get_todos(State(pool): State<Arc<SqlitePool>>) -> Json<Vec<todo::Todo>> {
    tracing::info!("get_todos");
    let todos = query_as::<_, todo::Todo>(
        "
        SELECT id, title, kind, content, archived
        FROM todos 
        ",
    )
    .fetch_all(&*pool)
    .await
    .unwrap();
    Json(todos)
}

async fn post_text(
    State(pool): State<Arc<SqlitePool>>,
    Json(payload): Json<CreateTextTodo>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("post_text: payload {payload:?}");

    let result = query!(
        r#"
        INSERT INTO todos (title, kind, content, archived)
        VALUES (?, 'Text', ?, 0)
        "#,
        payload.title,
        payload.content,
    )
    .execute(&*pool)
    .await;
    tracing::info!("post_text: insert todo {result:?}");

    match result {
        Ok(_) => Ok(StatusCode::CREATED),                 // 201
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    }
}

async fn delete_todo(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("delete_text: id {id}");

    let result = query!(
        r#"
        DELETE FROM todos
        WHERE id=?
        "#,
        id,
    )
    .execute(&*pool)
    .await;
    tracing::info!("delete_todo: {result:?}");

    match result {
        Ok(delete_result) if delete_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
        Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
    }
}

async fn toggle_archived(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("toggle_archived: id {id}");

    let result = query!(
        r#"
        UPDATE todos
        SET archived = 1 - archived
        WHERE id=?
        "#,
        id,
    )
    .execute(&*pool)
    .await;
    tracing::info!("toggle_archived: {result:?}");

    match result {
        Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
        Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
    }
}

async fn update_text(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
    Json(payload): Json<CreateTextTodo>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("update_text: id {id}");

    let result = query!(
        r#"
        UPDATE todos
        SET content = ?,
            title = ?
        WHERE id=?
        "#,
        payload.content,
        payload.title,
        id,
    )
    .execute(&*pool)
    .await;
    tracing::info!("update_text: {result:?}");

    match result {
        Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
        Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
    }
}

async fn search(
    State(pool): State<Arc<SqlitePool>>,
    Path(key): Path<String>,
) -> Result<Json<Vec<todo::Todo>>, StatusCode> {
    tracing::info!("search");
    let search_pattern = format!("%{key}%");

    let mut query_builder = QueryBuilder::new(
        r#"
    SELECT id, title, kind, content, archived
    FROM todos
    WHERE
    "#,
    );

    query_builder
        .push("title LIKE ")
        .push_bind(search_pattern.clone());
    query_builder
        .push(" OR content LIKE ")
        .push_bind(search_pattern);

    let query = query_builder.build_query_as::<todo::Todo>();
    let todos = query.fetch_all(&*pool).await;
    tracing::info!("search: {todos:#?}");
    match todos {
        Ok(todos) => Ok(Json(todos)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
