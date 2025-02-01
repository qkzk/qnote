use askama::Template;

use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, sqlite::SqliteRow, Decode, Encode, Row};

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

// impl From<Option<String>> for Content {
//     fn from(s: Option<String>) -> Self {
//         let Some(s) = s else {
//             return Self::default();
//         };
//         let Some((_, content)) = s.split_once(':') else {
//             return Self::default();
//         };
//         let content = content.strip_suffix("\"}").unwrap().to_string();
//         if s.starts_with("{\"Text}") {
//             Self::Text(content)
//         } else {
//             let read = serde_json::from_str::<Checkboxes>(&content);
//             println!("From to Content {read:#?}");
//             Self::Checkboxes(read.unwrap())
//             // Self::Checkboxes(Checkboxes::default())
//         }
//     }
// }

#[derive(Default, Debug, Clone, Serialize, Deserialize, FromRow, Encode, Decode)]
pub struct Checkboxes {
    pub todo: Vec<String>,
    pub done: Vec<String>,
}

impl Checkboxes {
    fn contains(&self, key: &str) -> bool {
        self.todo.iter().any(|item| item.contains(key))
            || self.done.iter().any(|item| item.contains(key))
    }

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

    fn push(&mut self, item: String) {
        self.todo.push(item);
    }

    fn remove(&mut self, elt: &str) {
        if let Some(index) = self
            .todo
            .iter()
            .enumerate()
            .find(|(_index, val)| *val == elt)
            .map(|(index, _)| index)
        {
            self.todo.remove(index);
            return;
        }
        if let Some(index) = self
            .done
            .iter()
            .enumerate()
            .find(|(_index, val)| *val == elt)
            .map(|(index, _)| index)
        {
            self.done.remove(index);
        }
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

    pub fn new_checkboxes(title: String, content: String) -> Self {
        Self {
            id: 0,
            title,
            content: Content::Checkboxes(Checkboxes::default()),
            archived: false,
        }
    }

    pub fn push_empty_item(&mut self) {
        match &mut self.content {
            Content::Text(_) => (),
            Content::Checkboxes(ref mut checks) => checks.push("".to_string()),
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

    pub fn truncated_text(&self) -> String {
        match &self.content {
            Content::Text(s) => truncate(s, 30),
            _ => "".to_string(),
        }
    }
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub todos: Vec<Todo>,
}

#[derive(Template)]
#[template(path = "editor.html")]
pub struct EditTemplate {
    pub todo: Todo,
}

fn truncate(text: &str, max_len: usize) -> String {
    if text.len() > max_len {
        format!("{}...", &text[..max_len])
    } else {
        text.to_string()
    }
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
