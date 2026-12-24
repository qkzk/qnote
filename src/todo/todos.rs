use std::{iter::Take, slice::Iter};

use askama::Template;

use axum_messages::Message;
use pulldown_cmark::{html, Options, Parser};
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, sqlite::SqliteRow, Decode, Encode, Row};

use crate::conversation_messages::{ConversationMessage, MessageKind};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Content {
    Text(String),
    Checkboxes(Checkboxes),
}

impl Default for Content {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize, FromRow, Encode, Decode)]
pub struct Checkboxes {
    pub todo: Vec<String>,
    pub done: Vec<String>,
}

impl Checkboxes {
    fn move_to_done(&mut self, index: usize) {
        if index >= self.todo.len() {
            return;
        }
        let item = self.todo.remove(index);
        self.done.insert(0, item);
    }

    fn move_to_todo(&mut self, index: usize) {
        if index >= self.done.len() {
            return;
        }
        let item = self.done.remove(index);
        self.todo.push(item);
    }

    fn insert(&mut self, index: usize, item: String) {
        let pos = if index >= self.todo.len() {
            self.todo.len().saturating_sub(1)
        } else {
            index + 1
        };
        self.todo.insert(pos, item);
    }

    fn done_limited(&self, max_item: usize) -> Take<Iter<'_, String>> {
        self.done.iter().take(max_item)
    }

    fn is_done_limited(&self, max_item: usize) -> bool {
        self.done.len() > max_item
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub content: Content,
    pub archived: bool,
}

impl FromRow<'_, SqliteRow> for Todo {
    fn from_row(row: &SqliteRow) -> sqlx::Result<Self> {
        let id = row.try_get("id")?;
        let title = row.try_get("title")?;
        let kind = row.try_get("kind")?;
        let archived = row.try_get("archived")?;
        let data = row.try_get("content")?;
        let content = match kind {
            "Text" => Content::Text(data),
            "Checkboxes" => Content::Checkboxes(
                serde_json::from_str(&data).expect("Couldn't parse checkboxe from json"),
            ),
            _ => unreachable!("kind {kind} not supported"),
        };
        Ok(Self {
            id,
            title,
            content,
            archived,
        })
    }
}
impl Todo {
    pub fn new_text(title: String, content: String) -> Self {
        Self {
            id: 0,
            title,
            content: Content::Text(content),
            archived: false,
        }
    }

    pub fn is_text(&self) -> bool {
        matches!(self.content, Content::Text(_))
    }

    pub fn insert_empty_item(&mut self, index: u32) {
        match &mut self.content {
            Content::Text(_) => (),
            Content::Checkboxes(ref mut checks) => checks.insert(index as _, "".to_string()),
        }
    }

    pub fn delete_todo_item(&mut self, index: usize) {
        match &mut self.content {
            Content::Text(_) => (),
            Content::Checkboxes(ref mut checks) => {
                if index < checks.todo.len() {
                    checks.todo.remove(index);
                };
            }
        }
    }

    pub fn delete_done_item(&mut self, index: usize) {
        match &mut self.content {
            Content::Text(_) => (),
            Content::Checkboxes(ref mut checks) => {
                if index < checks.done.len() {
                    checks.done.remove(index);
                };
            }
        }
    }

    pub fn move_to_done(&mut self, index: usize) {
        match &mut self.content {
            Content::Text(_) => (),
            Content::Checkboxes(ref mut checks) => {
                checks.move_to_done(index);
            }
        }
    }

    pub fn move_to_todo(&mut self, index: usize) {
        match &mut self.content {
            Content::Text(_) => (),
            Content::Checkboxes(ref mut checks) => {
                checks.move_to_todo(index);
            }
        }
    }

    pub fn checkboxes(&self) -> Option<&Checkboxes> {
        match &self.content {
            Content::Text(_) => None,
            Content::Checkboxes(checks) => Some(checks),
        }
    }

    pub fn marked_text(&self) -> String {
        match &self.content {
            Content::Text(text) => markdown_to_html(text),
            _ => "".to_string(),
        }
    }
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub messages: Vec<Message>,
    pub todos: Vec<Todo>,
    pub is_archived: bool,
    pub conversation_messages: Vec<ConversationMessage>,
}

#[derive(Template)]
#[template(path = "titles.html")]
pub struct TitleTemplate {
    pub messages: Vec<Message>,
    pub todos: Vec<Todo>,
    pub is_archived: bool,
}

#[derive(Template)]
#[template(path = "editor.html")]
pub struct EditTemplate {
    pub messages: Vec<Message>,
    pub todo: Todo,
    pub focused: u32,
}

fn markdown_to_html(input: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_MATH);

    let parser = Parser::new_ext(input, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toggle_archive() {
        let mut td1 = Todo::new_text("Title1".to_string(), "line1\nline2".to_string());
        td1.archived = true;
        assert!(td1.archived, "Todo 1 should be archived");
    }
}
