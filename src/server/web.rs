use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, Json, Redirect},
    routing::{delete, get, patch, post},
    Router,
};
use dotenv::dotenv;
use serde::Deserialize;
use sqlx::{
    query, query_as,
    sqlite::{SqlitePool, SqliteQueryResult},
    QueryBuilder,
};
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::todo::{self, Checkboxes, Content, EditTemplate, IndexTemplate};

const DEFAULT_ADDR: &str = "0.0.0.0:7777";
const DDB_PATH: &str = "sqlite:todos.db";

const QUERY_FETCH_TODOS: &str = "
        SELECT id, title, kind, content, archived
        FROM todos 
        WHERE archived=FALSE;
        ";
const QUERY_FETCH_ARCHIVED: &str = "
        SELECT id, title, kind, content, archived
        FROM todos 
        WHERE archived=TRUE;
        ";
const QUERY_FETCH_TODO_BY_ID: &str = "
    SELECT id, title, kind, content, archived
    FROM todos
    WHERE
    ";

// Define the request payload structure
#[derive(Deserialize, Debug)]
struct CreateTextTodo {
    title: String,
    content: String,
}

// Define the request payload structure
#[derive(Deserialize, Debug)]
struct CreateCheckboxesTodo {
    title: String,
    done: Vec<String>,
    todo: Vec<String>,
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
    let pool = SqlitePool::connect(DDB_PATH)
        .await
        .unwrap_or_else(|error| panic!("sqlx coudln't open {DDB_PATH}: {error:?}"));

    // Create tables if they don't exist
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap_or_else(|error| panic!("sqlx coudln't migrate {DDB_PATH}: {error:?}"));

    // Wrap pool in an `Arc` for sharing across the app
    let shared_pool = Arc::new(pool);

    // Set up routes
    let app = Router::new()
        .route("/", get(show_todos))
        .route("/archived", get(show_archived))
        .route("/edit/{id}", get(edit))
        .route("/new_text", get(new_text))
        .route("/new_checkbox", get(new_checkbox))
        .route("/delete/{id}", get(delete_todo))
        .route("/api/get_todos", get(get_todos))
        .route("/api/get_todo_by_id/{id}", get(get_todo_by_id))
        .route("/api/search/{key}", get(search))
        .route("/api/post_text", post(post_text))
        .route("/api/post_checkboxes", post(post_checkboxes))
        .route("/api/delete_todo/{id}", delete(delete_todo_by_id))
        .route("/api/toggle_archived/{id}", patch(toggle_archived))
        .route("/api/patch_todo_text/{id}", patch(patch_todo_text))
        .route(
            "/api/patch_todo_checkboxes/{id}",
            patch(patch_todo_checkboxes),
        )
        .route("/checkboxes_insert_item/{id}", get(checkboxes_insert_item))
        .route("/delete_todo_item/{id}/{index}", get(delete_todo_item))
        .route("/delete_done_item/{id}/{index}", get(delete_done_item))
        .route("/move_to_done/{id}/{index}", get(move_to_done))
        .route("/move_to_todo/{id}/{index}", get(move_to_todo))
        .nest_service("/static", ServeDir::new("static")) // Serve static files
        .with_state(shared_pool);

    let listener = tokio::net::TcpListener::bind(DEFAULT_ADDR)
        .await
        .unwrap_or_else(|error| panic!("Tokio couldn't bind {DEFAULT_ADDR}: {error:?}"));
    tracing::info!(
        "listening on {}",
        listener
            .local_addr()
            .unwrap_or_else(|error| panic!("Tokio couldn't listen: {error:?}"))
    );
    axum::serve(listener, app)
        .await
        .unwrap_or_else(|error| panic!("Axum couldn't serve on {DEFAULT_ADDR}: {error:?}"));
}

async fn show_archived(State(pool): State<Arc<SqlitePool>>) -> Html<String> {
    let todos = fetch_todos(State(pool), true).await;
    let template = IndexTemplate { todos };
    Html(
        template
            .render()
            .unwrap_or_else(|error| panic!("Askama coudln't render template: {error:?}")),
    )
}

async fn show_todos(State(pool): State<Arc<SqlitePool>>) -> Html<String> {
    let todos = fetch_todos(State(pool), false).await;
    let template = IndexTemplate { todos };
    Html(
        template
            .render()
            .unwrap_or_else(|error| panic!("Askama coudln't render template: {error:?}")),
    )
}

async fn edit(State(pool): State<Arc<SqlitePool>>, Path(id): Path<u32>) -> Html<String> {
    let todo = fetch_todo_by_id(State(pool), Path(id))
        .await
        .unwrap_or_default();
    let template = EditTemplate { todo };
    Html(
        template
            .render()
            .unwrap_or_else(|error| panic!("Askama couldn't render template: {error:?}")),
    )
}

async fn new_text(State(pool): State<Arc<SqlitePool>>) -> Html<String> {
    let sql_query_result = insert_text(State(pool.clone()), "".to_string(), "".to_string())
        .await
        .unwrap_or_default();
    let last_row_id = sql_query_result.last_insert_rowid();

    let todo = fetch_todo_by_id(State(pool), Path(last_row_id as u32))
        .await
        .unwrap_or_default();
    let template = EditTemplate { todo };
    Html(
        template
            .render()
            .unwrap_or_else(|error| panic!("Askama couldn't render template: {error:?}")),
    )
}

async fn new_checkbox(State(pool): State<Arc<SqlitePool>>) -> Html<String> {
    let sql_query_result =
        insert_checkboxes(State(pool.clone()), "".to_string(), Checkboxes::default())
            .await
            .unwrap_or_default();
    let last_row_id = sql_query_result.last_insert_rowid();

    let todo = fetch_todo_by_id(State(pool), Path(last_row_id as u32))
        .await
        .unwrap_or_default();
    let template = EditTemplate { todo };
    Html(
        template
            .render()
            .unwrap_or_else(|error| panic!("Askama couldn't render template: {error:?}")),
    )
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
        .unwrap_or_else(|error| panic!("sqlx coudln't execute query on {DDB_PATH}: {error:?}"))
}

async fn get_todos(State(pool): State<Arc<SqlitePool>>) -> Json<Vec<todo::Todo>> {
    Json(fetch_todos(State(pool), false).await)
}

async fn fetch_todo_by_id(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Result<todo::Todo, sqlx::Error> {
    tracing::info!("get_todo_by_id: id {id}");

    let mut query_builder = QueryBuilder::new(QUERY_FETCH_TODO_BY_ID);
    query_builder.push("id = ").push_bind(id);
    let query = query_builder.build_query_as::<todo::Todo>();
    let todo = query.fetch_one(&*pool).await;
    tracing::info!("get_todo_by_id found id {id}: todo {todo:#?}");
    todo
}

async fn get_todo_by_id(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Result<Json<todo::Todo>, StatusCode> {
    let todo = fetch_todo_by_id(State(pool), Path(id)).await;
    let Ok(todo) = todo else {
        return Err(StatusCode::NOT_FOUND);
    };
    Ok(Json(todo))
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
async fn post_text(
    State(pool): State<Arc<SqlitePool>>,
    Json(payload): Json<CreateTextTodo>,
) -> Result<StatusCode, StatusCode> {
    match insert_text(State(pool), payload.title, payload.content).await {
        Ok(_) => Ok(StatusCode::CREATED),                 // 201
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    }
}

async fn insert_text(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: String,
) -> Result<SqliteQueryResult, sqlx::Error> {
    tracing::info!("post_text: {title} - {content}");

    let result = query!(
        r#"
        INSERT INTO todos (title, kind, content, archived)
        VALUES (?, 'Text', ?, 0)
        "#,
        title,
        content,
    )
    .execute(&*pool)
    .await;
    tracing::info!("insert_text {result:?}");
    result
}

async fn post_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    Json(payload): Json<CreateCheckboxesTodo>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("post_checkboxes: payload {payload:?}");

    let content = Checkboxes {
        todo: payload.todo,
        done: payload.done,
    };
    send_checkboxes(State(pool), payload.title, content).await
}
async fn insert_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: Checkboxes,
) -> Result<SqliteQueryResult, sqlx::Error> {
    let content_json = serde_json::to_string(&content)
        .unwrap_or_else(|error| panic!("serde_json couldn't encode Checkboxes content: {error:?}"));
    let result = query!(
        r#"
        INSERT INTO todos (title, kind, content, archived)
        VALUES (?, 'Checkboxes', ?, 0)
        "#,
        title,
        content_json,
    )
    .execute(&*pool)
    .await;
    tracing::info!("insert_checkboxes {result:?}");
    result
}

async fn send_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: Checkboxes,
) -> Result<StatusCode, StatusCode> {
    let content_json =
        serde_json::to_string(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let result = query!(
        r#"
        INSERT INTO todos (title, kind, content, archived)
        VALUES (?, 'Checkboxes', ?, 0)
        "#,
        title,
        content_json,
    )
    .execute(&*pool)
    .await;
    tracing::info!("post_checkboxes: insert todo {result:?}");

    match result {
        Ok(_) => Ok(StatusCode::CREATED),                 // 201
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    }
}

async fn delete_todo(State(pool): State<Arc<SqlitePool>>, Path(id): Path<u32>) -> Redirect {
    delete_todo_by_id(State(pool.clone()), Path(id))
        .await
        .unwrap_or_default();
    Redirect::permanent("/")
}

async fn delete_todo_by_id(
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

async fn patch_todo_text(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
    Json(payload): Json<CreateTextTodo>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("patch_todo_text: id {id} - payloard {payload:#?}");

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
    tracing::info!("patch_todo_text: {result:?}");

    match result {
        Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
        Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
    }
}

async fn patch_todo_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
    Json(payload): Json<CreateCheckboxesTodo>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("patch_todo_checkboxes: id {id} - payloard {payload:#?}");

    let content = Checkboxes {
        todo: payload.todo,
        done: payload.done,
    };
    let content_json = serde_json::to_string(&content)
        .unwrap_or_else(|error| panic!("serde_json couldn't encode Checkboxes content: {error:?}"));
    let result = query!(
        r#"
        UPDATE todos
        SET content = ?,
            title = ?
        WHERE id=?
        "#,
        content_json,
        payload.title,
        id,
    )
    .execute(&*pool)
    .await;
    tracing::info!("patch_todo_checkboxes: {result:?}");

    match result {
        Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
        Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
    }
}

async fn checkboxes_insert_item(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Redirect {
    tracing::info!("checkboxes_insert_item: id {id}");
    let todo = get_todo_by_id(State(pool.clone()), Path(id)).await;
    tracing::info!("checkboxes_insert_item found id {id}: todo {todo:#?}");
    if let Ok(mut todo) = todo {
        todo.push_empty_item();
        if let Some(checkboxes) = todo.checkboxes() {
            let _ = patch_checkboxes(State(pool.clone()), todo.id, checkboxes.to_owned()).await;
        }
    }
    let uri = format!("/edit/{id}");
    tracing::info!("checkboxes_insert_item redirect to {uri}");
    Redirect::to(&uri)
}

async fn delete_todo_item(
    State(pool): State<Arc<SqlitePool>>,
    Path((id, index)): Path<(u32, u32)>,
) -> Redirect {
    tracing::info!("delete_todo_item: id {id}");
    let todo = get_todo_by_id(State(pool.clone()), Path(id)).await;
    tracing::info!("delete_todo_item found id {id}: todo {todo:#?}");
    if let Ok(mut todo) = todo {
        todo.delete_todo_item(index as usize);
        if let Some(checkboxes) = todo.checkboxes() {
            let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
        };
    };
    let uri = format!("/edit/{id}");
    tracing::info!("delete_todo_item redirect to {uri}");
    Redirect::to(&uri)
}

async fn delete_done_item(
    State(pool): State<Arc<SqlitePool>>,
    Path((id, index)): Path<(u32, u32)>,
) -> Redirect {
    tracing::info!("delete_done_item: id {id}");
    let todo = get_todo_by_id(State(pool.clone()), Path(id)).await;
    tracing::info!("delete_done_item found id {id}: todo {todo:#?}");
    if let Ok(mut todo) = todo {
        todo.delete_done_item(index as usize);
        if let Some(checkboxes) = todo.checkboxes() {
            let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
        };
    };
    let uri = format!("/edit/{id}");
    tracing::info!("delete_done_item redirect to {uri}");
    Redirect::to(&uri)
}

async fn move_to_done(
    State(pool): State<Arc<SqlitePool>>,
    Path((id, index)): Path<(u32, u32)>,
) -> Redirect {
    tracing::info!("move_to_done: id {id}");
    let todo = get_todo_by_id(State(pool.clone()), Path(id)).await;
    tracing::info!("move_to_done found id {id}: todo {todo:#?}");
    if let Ok(mut todo) = todo {
        todo.move_to_done(index as usize);
        if let Some(checkboxes) = todo.checkboxes() {
            let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
        };
    };
    let uri = format!("/edit/{id}");
    tracing::info!("move_to_done redirect to {uri}");
    Redirect::to(&uri)
}
async fn move_to_todo(
    State(pool): State<Arc<SqlitePool>>,
    Path((id, index)): Path<(u32, u32)>,
) -> Redirect {
    tracing::info!("move_to_todo: id {id}");
    let todo = get_todo_by_id(State(pool.clone()), Path(id)).await;
    tracing::info!("move_to_todo found id {id}: todo {todo:#?}");
    if let Ok(mut todo) = todo {
        todo.move_to_todo(index as usize);
        if let Some(checkboxes) = todo.checkboxes() {
            let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
        };
    };
    let uri = format!("/edit/{id}");
    tracing::info!("move_to_todo redirect to {uri}");
    Redirect::to(&uri)
}

async fn patch_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    id: i64,
    content: Checkboxes,
) -> Result<StatusCode, StatusCode> {
    let content_json =
        serde_json::to_string(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let result = query!(
        r#"
        UPDATE todos 
        SET content=?
        WHERE id=?
        "#,
        content_json,
        id,
    )
    .execute(&*pool)
    .await;
    tracing::info!("update_checkboxes: insert todo {result:?}");

    match result {
        Ok(_) => Ok(StatusCode::NO_CONTENT),              // 204
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    }
}
