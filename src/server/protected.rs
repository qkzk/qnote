use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
    routing::{delete, get, patch, post},
    Json, Router,
};
use axum_messages::{Message, Messages};
use sqlx::{query, query_as, sqlite::SqliteQueryResult, Pool, Sqlite, SqlitePool};
use tower_http::services::ServeDir;

use crate::{
    server::{
        users::AuthSession, CreateCheckboxesTodo, CreateTextTodo, DDB_PATH, QUERY_DELETE,
        QUERY_FETCH_ARCHIVED, QUERY_FETCH_TODOS, QUERY_FETCH_TODO_BY_ID, QUERY_INSERT_CHECKBOXES,
        QUERY_INSERT_TEXT, QUERY_PATCH_CHECKBOXES, QUERY_PATCH_CHECKBOXES_CONTENT,
        QUERY_PATCH_TEXT, QUERY_TOGGLE_ARCHIVE,
    },
    todo::{self, Checkboxes, EditTemplate, IndexTemplate},
};

#[derive(Template)]
#[template(path = "protected.html")]
struct ProtectedTemplate<'a> {
    messages: Vec<Message>,
    username: &'a str,
}

#[rustfmt::skip]
pub fn router(shared_pool: Arc<Pool<Sqlite>>) -> Router<()> {
    Router::new()
        // .route("/", get(self::get::protected))
        .route("/", get(self::get::show_todos))
        .route("/archived", get(self::get::show_archived))
        .route("/edit/{id}", get(self::get::edit))
        .route("/new_text", get(self::get::new_text))
        .route("/new_checkbox", get(self::get::new_checkbox))
        .route("/delete/{id}", get(self::get::delete_todo))
        .route("/archive_todo/{id}", get(self::get::archive_todo))
        .route("/checkboxes_insert_item/{id}", get(self::get::checkboxes_insert_item),)
        .route("/delete_todo_item/{id}/{index}", get(self::get::delete_todo_item),)
        .route("/delete_done_item/{id}/{index}", get(self::get::delete_done_item),)
        .route("/move_to_done/{id}/{index}", get(self::get::move_to_done))
        .route("/move_to_todo/{id}/{index}", get(self::get::move_to_todo))
        .route("/api/get_todos", get(self::get::get_todos))
        .route("/api/get_todo_by_id/{id}", get(self::get::get_todo_by_id))

        .route("/api/post_text", post(self::post::post_text))
        .route("/api/post_checkboxes", post(self::post::post_checkboxes))

        .route("/api/delete_todo/{id}", delete(self::delete::delete_todo_by_id),)

        .route("/api/toggle_archived/{id}", patch(self::patch::toggle_archived),)
        .route("/api/patch_todo_text/{id}", patch(self::patch::patch_todo_text),)
        .route("/api/patch_todo_checkboxes/{id}", patch(patch_todo_checkboxes),)

        .nest_service("/static", ServeDir::new("static")) // Serve static files
        .with_state(shared_pool)
}

mod get {
    use super::*;

    pub async fn protected(auth_session: AuthSession, messages: Messages) -> impl IntoResponse {
        match auth_session.user {
            Some(user) => Html(
                ProtectedTemplate {
                    messages: messages.into_iter().collect(),
                    username: &user.username,
                }
                .render()
                .unwrap(),
            )
            .into_response(),

            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn show_todos(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                let todos = fetch_todos(State(pool), false).await;
                let template = IndexTemplate {
                    messages: messages.into_iter().collect(),
                    todos,
                    is_archived: false,
                };
                Html(
                    template.render().unwrap_or_else(|error| {
                        panic!("Askama coudln't render template: {error:?}")
                    }),
                )
                .into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }
    pub async fn show_archived(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                let todos = fetch_todos(State(pool), true).await;
                let template = IndexTemplate {
                    messages: messages.into_iter().collect(),
                    todos,
                    is_archived: true,
                };
                Html(
                    template.render().unwrap_or_else(|error| {
                        panic!("Askama coudln't render template: {error:?}")
                    }),
                )
                .into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn edit(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                let todo = fetch_todo_by_id(State(pool), Path(id))
                    .await
                    .unwrap_or_default();
                let template = EditTemplate {
                    messages: messages.into_iter().collect(),
                    todo,
                };
                Html(
                    template.render().unwrap_or_else(|error| {
                        panic!("Askama couldn't render template: {error:?}")
                    }),
                )
                .into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn new_text(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                let sql_query_result =
                    insert_text(State(pool.clone()), "".to_string(), "".to_string())
                        .await
                        .unwrap_or_default();
                let last_row_id = sql_query_result.last_insert_rowid();

                let todo = fetch_todo_by_id(State(pool), Path(last_row_id as u32))
                    .await
                    .unwrap_or_default();
                let template = EditTemplate {
                    messages: messages.into_iter().collect(),
                    todo,
                };
                Html(
                    template.render().unwrap_or_else(|error| {
                        panic!("Askama couldn't render template: {error:?}")
                    }),
                )
                .into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn new_checkbox(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                let sql_query_result =
                    insert_checkboxes(State(pool.clone()), "".to_string(), Checkboxes::default())
                        .await
                        .unwrap_or_default();
                let last_row_id = sql_query_result.last_insert_rowid();

                let todo = fetch_todo_by_id(State(pool), Path(last_row_id as u32))
                    .await
                    .unwrap_or_default();
                let template = EditTemplate {
                    messages: messages.into_iter().collect(),
                    todo,
                };
                Html(
                    template.render().unwrap_or_else(|error| {
                        panic!("Askama couldn't render template: {error:?}")
                    }),
                )
                .into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn delete_todo(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                delete::delete_todo_by_id(auth_session, State(pool.clone()), Path(id))
                    .await
                    .unwrap_or_default();
                Redirect::to("/").into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn archive_todo(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                tracing::info!("archive_todo: id {id}");
                let response =
                    patch::toggle_archived(auth_session, State(pool.clone()), Path(id)).await;
                println!("{response:#?}");
                Redirect::permanent("/").into_response()
            }

            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn checkboxes_insert_item(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                tracing::info!("checkboxes_insert_item: id {id}");
                let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
                tracing::info!("checkboxes_insert_item found id {id}: todo {todo:#?}");
                if let Ok(mut todo) = todo {
                    todo.push_empty_item();
                    if let Some(checkboxes) = todo.checkboxes() {
                        let _ =
                            patch_checkboxes(State(pool.clone()), todo.id, checkboxes.to_owned())
                                .await;
                    }
                }
                let uri = format!("/edit/{id}");
                tracing::info!("checkboxes_insert_item redirect to {uri}");
                Redirect::to(&uri).into_response()
            }

            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn delete_todo_item(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                tracing::info!("delete_todo_item: id {id}");
                let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
                tracing::info!("delete_todo_item found id {id}: todo {todo:#?}");
                if let Ok(mut todo) = todo {
                    todo.delete_todo_item(index as usize);
                    if let Some(checkboxes) = todo.checkboxes() {
                        let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
                    };
                };
                let uri = format!("/edit/{id}");
                tracing::info!("delete_todo_item redirect to {uri}");
                Redirect::to(&uri).into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn delete_done_item(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                tracing::info!("delete_done_item: id {id}");
                let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
                tracing::info!("delete_done_item found id {id}: todo {todo:#?}");
                if let Ok(mut todo) = todo {
                    todo.delete_done_item(index as usize);
                    if let Some(checkboxes) = todo.checkboxes() {
                        let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
                    };
                };
                let uri = format!("/edit/{id}");
                tracing::info!("delete_done_item redirect to {uri}");
                Redirect::to(&uri).into_response()
            }

            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn move_to_done(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                tracing::info!("move_to_done: id {id}");
                let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
                tracing::info!("move_to_done found id {id}: todo {todo:#?}");
                if let Ok(mut todo) = todo {
                    todo.move_to_done(index as usize);
                    if let Some(checkboxes) = todo.checkboxes() {
                        let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
                    };
                };
                let uri = format!("/edit/{id}");
                tracing::info!("move_to_done redirect to {uri}");
                Redirect::to(&uri).into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn move_to_todo(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => {
                tracing::info!("move_to_todo: id {id}");
                let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
                tracing::info!("move_to_todo found id {id}: todo {todo:#?}");
                if let Ok(mut todo) = todo {
                    todo.move_to_todo(index as usize);
                    if let Some(checkboxes) = todo.checkboxes() {
                        let _ = patch_checkboxes(State(pool), todo.id, checkboxes.to_owned()).await;
                    };
                };
                let uri = format!("/edit/{id}");
                tracing::info!("move_to_todo redirect to {uri}");
                Redirect::to(&uri).into_response()
            }
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn get_todos(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        match auth_session.user {
            Some(_) => Json(fetch_todos(State(pool), false).await).into_response(),
            None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    pub async fn get_todo_by_id(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<Json<todo::Todo>, StatusCode> {
        match auth_session.user {
            Some(_) => {
                let todo = fetch_todo_by_id(State(pool), Path(id)).await;
                let Ok(todo) = todo else {
                    return Err(StatusCode::NOT_FOUND);
                };
                Ok(Json(todo))
            }
            None => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}

mod post {
    use super::*;

    pub async fn post_text(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Json(payload): Json<CreateTextTodo>,
    ) -> Result<StatusCode, StatusCode> {
        match auth_session.user {
            Some(_) => {
                match insert_text(State(pool), payload.title, payload.content).await {
                    Ok(_) => Ok(StatusCode::CREATED),                 // 201
                    Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
                }
            }
            None => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }

    pub async fn post_checkboxes(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Json(payload): Json<CreateCheckboxesTodo>,
    ) -> Result<StatusCode, StatusCode> {
        match auth_session.user {
            Some(_) => {
                tracing::info!("post_checkboxes: payload {payload:?}");
                let content = Checkboxes {
                    todo: payload.todo,
                    done: payload.done,
                };
                send_checkboxes(State(pool), payload.title, content).await
            }
            None => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}

mod delete {
    use super::*;

    pub async fn delete_todo_by_id(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<StatusCode, StatusCode> {
        match auth_session.user {
            Some(_) => {
                tracing::info!("delete_text: id {id}");

                let query = query(QUERY_DELETE).bind(id);
                let result = query.execute(&*pool).await;
                tracing::info!("delete_todo: {result:?}");

                match result {
                    Ok(delete_result) if delete_result.rows_affected() > 0 => {
                        Ok(StatusCode::NO_CONTENT)
                    } // 204 No Content
                    Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
                    Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
                }
            }
            None => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}

mod patch {
    use super::*;

    pub async fn toggle_archived(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<StatusCode, StatusCode> {
        match auth_session.user {
            Some(_) => {
                tracing::info!("toggle_archived: id {id}");

                let query = query(QUERY_TOGGLE_ARCHIVE).bind(id);
                let result = query.execute(&*pool).await;
                tracing::info!("toggle_archived: {result:?}");

                match result {
                    Ok(update_result) if update_result.rows_affected() > 0 => {
                        Ok(StatusCode::NO_CONTENT)
                    } // 204 No Content
                    Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
                    Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
                }
            }
            None => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }

    pub async fn patch_todo_text(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
        Json(payload): Json<CreateTextTodo>,
    ) -> Result<StatusCode, StatusCode> {
        match auth_session.user {
            Some(_) => {
                tracing::info!("patch_todo_text: id {id} - payloard {payload:#?}");
                let query = query(QUERY_PATCH_TEXT)
                    .bind(payload.content)
                    .bind(payload.title)
                    .bind(id);
                let result = query.execute(&*pool).await;
                tracing::info!("patch_todo_text: {result:?}");

                match result {
                    Ok(update_result) if update_result.rows_affected() > 0 => {
                        Ok(StatusCode::NO_CONTENT)
                    } // 204 No Content
                    Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
                    Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
                }
            }
            None => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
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

async fn fetch_todo_by_id(
    State(pool): State<Arc<SqlitePool>>,
    Path(id): Path<u32>,
) -> Result<todo::Todo, sqlx::Error> {
    tracing::info!("get_todo_by_id: id {id}");

    // let mut query_builder = QueryBuilder::new(QUERY_FETCH_TODO_BY_ID);
    // query_builder.push("id = ").push_bind(id);
    // let query = query_builder.build_query_as::<todo::Todo>();
    let query = query_as::<_, todo::Todo>(QUERY_FETCH_TODO_BY_ID).bind(id);
    let todo = query.fetch_one(&*pool).await;
    tracing::info!("get_todo_by_id found id {id}: todo {todo:#?}");
    todo
}

async fn insert_text(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: String,
) -> Result<SqliteQueryResult, sqlx::Error> {
    tracing::info!("post_text: {title} - {content}");

    let query = query(QUERY_INSERT_TEXT).bind(title).bind(content);
    let result = query.execute(&*pool).await;
    tracing::info!("insert_text {result:?}");
    result
}

async fn insert_checkboxes(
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
    tracing::info!("insert_checkboxes {result:?}");
    result
}

async fn send_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    title: String,
    content: Checkboxes,
) -> Result<StatusCode, StatusCode> {
    let result = insert_checkboxes(State(pool), title, content).await;
    match result {
        Ok(_) => Ok(StatusCode::CREATED),                 // 201
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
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
    let query = query(QUERY_PATCH_CHECKBOXES)
        .bind(content_json)
        .bind(payload.title)
        .bind(id);
    let result = query.execute(&*pool).await;
    tracing::info!("patch_todo_checkboxes: {result:?}");

    match result {
        Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
        Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
    }
}

async fn patch_checkboxes(
    State(pool): State<Arc<SqlitePool>>,
    id: i64,
    content: Checkboxes,
) -> Result<StatusCode, StatusCode> {
    let content_json =
        serde_json::to_string(&content).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let query = query(QUERY_PATCH_CHECKBOXES_CONTENT)
        .bind(content_json)
        .bind(id);
    let result = query.execute(&*pool).await;
    tracing::info!("update_checkboxes: insert todo {result:?}");

    match result {
        Ok(_) => Ok(StatusCode::NO_CONTENT),              // 204
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
    }
}
