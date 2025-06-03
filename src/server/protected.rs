use std::sync::Arc;

use askama::Template;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
    routing::{delete, get, patch, post},
    Json, Router,
};
use axum_messages::Messages;
use sqlx::{Pool, Sqlite, SqlitePool};

use crate::{
    server::{users::AuthSession, CreateCheckboxesTodo, CreateTextTodo},
    todo::{self, Checkboxes},
};

#[rustfmt::skip]
pub fn router(shared_pool: Arc<Pool<Sqlite>>) -> Router<()> {
    Router::new()
        .route("/", get(self::get::show_todos))
        .route("/archived", get(self::get::show_archived))
        .route("/edit/{id}", get(self::get::edit))
        .route("/new_text", get(self::get::new_text))
        .route("/new_checkbox", get(self::get::new_checkbox))
        .route("/delete/{id}", get(self::get::delete_todo))
        .route("/checkboxes_insert_item/{id}/{index}", get(self::get::checkboxes_insert_item),)
        .route("/checkboxes_insert_item/{id}", get(self::get::checkboxes_insert_item_default),)
        .route("/delete_todo_item/{id}/{index}", get(self::get::delete_todo_item),)
        .route("/delete_done_item/{id}/{index}", get(self::get::delete_done_item),)
        .route("/move_to_done/{id}/{index}", get(self::get::move_to_done))
        .route("/move_to_todo/{id}/{index}", get(self::get::move_to_todo))
        .route("/api/get_todos", get(self::get::get_todos))
        .route("/api/get_todo_by_id/{id}", get(self::get::get_todo_by_id))
        .route("/titles", get(self::get::titles))

        .route("/api/post_text", post(self::post::post_text))
        .route("/api/post_checkboxes", post(self::post::post_checkboxes))

        .route("/api/delete_todo/{id}", delete(self::delete::delete_todo_by_id),)

        .route("/api/toggle_archived/{id}", patch(self::patch::patch_toggle_archived),)
        .route("/api/patch_todo_text/{id}", patch(self::patch::patch_todo_text),)
        .route("/api/patch_todo_checkboxes/{id}", patch(self::patch::patch_todo_checkboxes),)
        .route("/api/patch_text_to_todo/{id}", patch(self::patch::patch_text_to_todo),)

        .with_state(shared_pool)
}

mod get {
    use super::*;
    use crate::server::sql;
    use crate::todo::{EditTemplate, IndexTemplate, TitleTemplate};

    pub async fn show_todos(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        let todos = sql::select_todos(State(pool), false).await;
        let template = IndexTemplate {
            messages: messages.into_iter().collect(),
            todos,
            is_archived: false,
        };
        Html(
            template
                .render()
                .unwrap_or_else(|error| panic!("Askama coudln't render template: {error:?}")),
        )
        .into_response()
    }

    pub async fn show_archived(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        let todos = sql::select_todos(State(pool), true).await;
        let template = IndexTemplate {
            messages: messages.into_iter().collect(),
            todos,
            is_archived: true,
        };
        Html(
            template
                .render()
                .unwrap_or_else(|error| panic!("Askama coudln't render template: {error:?}")),
        )
        .into_response()
    }

    pub async fn edit(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        let todo = sql::select_todo_by_id(State(pool), Path(id))
            .await
            .unwrap_or_default();
        let focused = if let Some(checkboxes) = todo.checkboxes() {
            (checkboxes.todo.len() as u32).saturating_sub(1)
        } else {
            0
        };
        let template = EditTemplate {
            messages: messages.into_iter().collect(),
            todo,
            focused,
        };
        Html(
            template
                .render()
                .unwrap_or_else(|error| panic!("Askama couldn't render template: {error:?}")),
        )
        .into_response()
    }

    pub async fn new_text(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        let sql_query_result =
            sql::insert_text(State(pool.clone()), "".to_string(), "".to_string())
                .await
                .unwrap_or_default();
        let last_row_id = sql_query_result.last_insert_rowid();
        Redirect::to(&format!("/edit/{last_row_id}")).into_response()
    }

    pub async fn new_checkbox(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        let sql_query_result =
            sql::insert_checkboxes(State(pool.clone()), "".to_string(), Checkboxes::default())
                .await
                .unwrap_or_default();
        let last_row_id = sql_query_result.last_insert_rowid();
        Redirect::to(&format!("/edit/{last_row_id}")).into_response()
    }

    pub async fn delete_todo(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        delete::delete_todo_by_id(auth_session, State(pool.clone()), Path(id))
            .await
            .unwrap_or_default();
        Redirect::to("/").into_response()
    }

    pub async fn checkboxes_insert_item(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        tracing::info!("checkboxes_insert_item: id {id}");
        let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
        tracing::info!("checkboxes_insert_item found id {id}: todo {todo:#?}");
        if let Ok(mut todo) = todo {
            todo.insert_empty_item(index);
            if let Some(checkboxes) = todo.checkboxes() {
                let _ = sql::update_checkboxes_content(
                    State(pool.clone()),
                    todo.id,
                    checkboxes.to_owned(),
                )
                .await;
            }
        }
        let todo = sql::select_todo_by_id(State(pool), Path(id))
            .await
            .unwrap_or_default();
        let template = EditTemplate {
            messages: vec![],
            todo,
            focused: index + 1,
        };
        Html(
            template
                .render()
                .unwrap_or_else(|error| panic!("Askama couldn't render template: {error:?}")),
        )
        .into_response()
    }

    pub async fn checkboxes_insert_item_default(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        tracing::info!("checkboxes_insert_item_default: id {id}");
        let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
        tracing::info!("checkboxes_insert_item_default found id {id}: todo {todo:#?}");
        let mut index = 0;
        if let Ok(mut todo) = todo {
            if let Some(checkboxes) = todo.checkboxes() {
                index = (checkboxes.todo.len() as u32).saturating_sub(1);
                todo.insert_empty_item(index);
            }
            if let Some(checkboxes) = todo.checkboxes() {
                let _ = sql::update_checkboxes_content(
                    State(pool.clone()),
                    todo.id,
                    checkboxes.to_owned(),
                )
                .await;
            }
        }
        let todo = sql::select_todo_by_id(State(pool), Path(id))
            .await
            .unwrap_or_default();
        let template = EditTemplate {
            messages: vec![],
            todo,
            focused: index + 1,
        };
        Html(
            template
                .render()
                .unwrap_or_else(|error| panic!("Askama couldn't render template: {error:?}")),
        )
        .into_response()
    }

    pub async fn delete_todo_item(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        tracing::info!("delete_todo_item: id {id}");
        let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
        tracing::info!("delete_todo_item found id {id}: todo {todo:#?}");
        if let Ok(mut todo) = todo {
            todo.delete_todo_item(index as usize);
            if let Some(checkboxes) = todo.checkboxes() {
                let _ = sql::update_checkboxes_content(State(pool), todo.id, checkboxes.to_owned())
                    .await;
            };
        };
        let uri = format!("/edit/{id}");
        tracing::info!("delete_todo_item redirect to {uri}");
        Redirect::to(&uri).into_response()
    }

    pub async fn delete_done_item(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        tracing::info!("delete_done_item: id {id}");
        let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
        tracing::info!("delete_done_item found id {id}: todo {todo:#?}");
        if let Ok(mut todo) = todo {
            todo.delete_done_item(index as usize);
            if let Some(checkboxes) = todo.checkboxes() {
                let _ = sql::update_checkboxes_content(State(pool), todo.id, checkboxes.to_owned())
                    .await;
            };
        };
        let uri = format!("/edit/{id}");
        tracing::info!("delete_done_item redirect to {uri}");
        Redirect::to(&uri).into_response()
    }

    pub async fn move_to_done(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        tracing::info!("move_to_done: id {id}");
        let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
        tracing::info!("move_to_done found id {id}: todo {todo:#?}");
        if let Ok(mut todo) = todo {
            todo.move_to_done(index as usize);
            if let Some(checkboxes) = todo.checkboxes() {
                let _ = sql::update_checkboxes_content(State(pool), todo.id, checkboxes.to_owned())
                    .await;
            };
        };
        let uri = format!("/edit/{id}");
        tracing::info!("move_to_done redirect to {uri}");
        Redirect::to(&uri).into_response()
    }

    pub async fn move_to_todo(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path((id, index)): Path<(u32, u32)>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        tracing::info!("move_to_todo: id {id}");
        let todo = get_todo_by_id(auth_session, State(pool.clone()), Path(id)).await;
        tracing::info!("move_to_todo found id {id}: todo {todo:#?}");
        if let Ok(mut todo) = todo {
            todo.move_to_todo(index as usize);
            if let Some(checkboxes) = todo.checkboxes() {
                let _ = sql::update_checkboxes_content(State(pool), todo.id, checkboxes.to_owned())
                    .await;
            };
        };
        let uri = format!("/edit/{id}");
        tracing::info!("move_to_todo redirect to {uri}");
        Redirect::to(&uri).into_response()
    }

    pub async fn get_todos(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        Json(sql::select_todos(State(pool), false).await).into_response()
    }

    pub async fn get_todo_by_id(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<Json<todo::Todo>, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        let todo = sql::select_todo_by_id(State(pool), Path(id)).await;
        let Ok(todo) = todo else {
            return Err(StatusCode::NOT_FOUND);
        };
        Ok(Json(todo))
    }

    pub async fn titles(
        auth_session: AuthSession,
        messages: Messages,
        State(pool): State<Arc<SqlitePool>>,
    ) -> impl IntoResponse {
        if auth_session.user.is_none() {
            return StatusCode::FORBIDDEN.into_response();
        }
        let todos = sql::select_todos(State(pool), false).await;
        let template = TitleTemplate {
            messages: messages.into_iter().collect(),
            todos,
            is_archived: false,
        };
        Html(
            template
                .render()
                .unwrap_or_else(|error| panic!("Askama coudln't render template: {error:?}")),
        )
        .into_response()
    }
}

mod post {
    use super::*;
    use crate::server::sql;

    pub async fn post_text(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Json(payload): Json<CreateTextTodo>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        match sql::insert_text(State(pool), payload.title, payload.content).await {
            Ok(_) => Ok(StatusCode::CREATED),                 // 201
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
        }
    }

    pub async fn post_checkboxes(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Json(payload): Json<CreateCheckboxesTodo>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::info!("post_checkboxes: payload {payload:?}");
        let content = Checkboxes {
            todo: payload.todo,
            done: payload.done,
        };
        let result = sql::insert_checkboxes(State(pool), payload.title, content).await;
        match result {
            Ok(_) => Ok(StatusCode::CREATED),
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    }
}

mod delete {
    use super::*;
    use crate::server::sql;

    pub async fn delete_todo_by_id(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::info!("delete_text: id {id}");

        let result = sql::delete_by_id(State(pool), id).await;
        tracing::info!("delete_todo: {result:?}");

        match result {
            Ok(delete_result) if delete_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
            Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
        }
    }
}

mod patch {
    use super::*;
    use crate::server::sql;

    pub async fn patch_toggle_archived(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::info!("toggle_archived: id {id}");

        let result = sql::update_toggle_archive(State(pool), id).await;
        tracing::info!("toggle_archived: result {result:?}");

        match result {
            Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
            Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
        }
    }

    pub async fn patch_todo_text(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
        Json(payload): Json<CreateTextTodo>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::info!("patch_todo_text: id {id} - payloard {payload:#?}");
        let result = sql::update_text(State(pool), id, Json(payload)).await;

        match result {
            Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
            Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
        }
    }

    pub async fn patch_todo_checkboxes(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
        Json(payload): Json<CreateCheckboxesTodo>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        tracing::info!("patch_todo_checkboxes: id {id} - payloard {payload:#?}");

        let content = Checkboxes {
            todo: payload.todo,
            done: payload.done,
        };
        let update_result =
            sql::update_checkboxes(State(pool), id as i64, payload.title, content).await;
        tracing::info!("patch_todo_checkboxes: {update_result:?}");

        match update_result {
            Ok(update_result) if update_result.rows_affected() > 0 => Ok(StatusCode::NO_CONTENT), // 204 No Content
            Ok(_) => Err(StatusCode::NOT_FOUND), // 404 Not Found if no rows affected
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500 Internal Server Error
        }
    }

    pub async fn patch_text_to_todo(
        auth_session: AuthSession,
        State(pool): State<Arc<SqlitePool>>,
        Path(id): Path<u32>,
    ) -> Result<StatusCode, StatusCode> {
        if auth_session.user.is_none() {
            return Err(StatusCode::FORBIDDEN);
        }
        let Ok(todo) = sql::select_todo_by_id(State(pool.clone()), Path(id)).await else {
            return Err(StatusCode::NOT_FOUND);
        };
        let todo::Content::Text(content) = &todo.content else {
            return Err(StatusCode::NOT_ACCEPTABLE);
        };
        let todos: Vec<String> = content.lines().map(|line| line.to_string()).collect();
        let new_content = Checkboxes {
            todo: todos,
            done: vec![],
        };

        let result = sql::update_checkboxes(State(pool), id as i64, todo.title, new_content).await;
        tracing::info!("patch_todo_checkboxes: {result:?}");

        match result {
            Ok(_) => Ok(StatusCode::NO_CONTENT),              // 204
            Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR), // 500
        }
    }
}
