use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
};

use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, sqlite::SqliteRow, Row};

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

impl From<Option<String>> for Content {
    fn from(s: Option<String>) -> Self {
        let Some(s) = s else {
            return Self::default();
        };
        let Some((_, content)) = s.split_once(':') else {
            return Self::default();
        };
        let content = content.strip_suffix("\"}").unwrap().to_string();
        if s.starts_with("{\"Text}") {
            Self::Text(content)
        } else {
            Self::Checkboxes(Checkboxes::default())
        }
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Checkboxes {
    todo: Vec<String>,
    done: Vec<String>,
}

impl Checkboxes {
    fn contains(&self, key: &str) -> bool {
        self.todo.iter().any(|item| item.contains(key))
            || self.done.iter().any(|item| item.contains(key))
    }

    fn set_done(&mut self, index: usize) {
        if index >= self.todo.len() {
            return;
        }
        let item = self.todo.remove(index);
        self.done.push(item);
    }

    fn set_todo(&mut self, index: usize) {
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
        let content = match kind {
            "Text" => Content::Text(row.try_get::<&str, &str>("content")?.to_owned()),
            "Checkboxes" => Content::Checkboxes(Checkboxes::default()),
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
}

impl Hash for Todo {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state)
    }
}

impl PartialEq for Todo {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Todo {}

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Todos {
    id: i64,
    todos: HashMap<i64, Todo>,
    labels: HashMap<String, Vec<i64>>,
}

impl Todos {
    pub fn push(&mut self, mut todo: Todo) {
        self.id += 1;
        todo.id = self.id;
        self.todos.insert(self.id, todo);
    }

    pub fn toggle_archive(&mut self, id: i64) {
        self.todos
            .entry(id)
            .and_modify(|todo| todo.archived = !todo.archived);
    }

    pub fn delete(&mut self, id: i64) {
        self.todos.remove(&id);
    }

    fn search_content(&self, key: &str) -> HashSet<&Todo> {
        self.todos
            .values()
            .filter(|todo| match &todo.content {
                Content::Text(text) => text.contains(key),
                Content::Checkboxes(checkboxes) => checkboxes.contains(key),
            })
            .collect()
    }

    fn search_title(&self, key: &str) -> HashSet<&Todo> {
        self.todos
            .values()
            .filter(|todo| todo.title.contains(key))
            .collect()
    }

    pub fn search(&self, key: &str) -> HashSet<&Todo> {
        let mut result = self.search_title(key);
        result.extend(&self.search_content(key));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_todos() {
        let mut todos = Todos::default();
        let td1 = Todo::new_text("Title1".to_string(), "line1\nline2".to_string());
        let td2 = Todo::new_text("Title2".to_string(), "line1\nline2".to_string());
        let td3 = Todo::new_text("Title3".to_string(), "cool".to_string());
        let td4 = Todo::new_text("cool".to_string(), "line1\nline2".to_string());
        let td5 = Todo::new_text("cool".to_string(), "line1\nline2".to_string());

        todos.push(td1);
        todos.push(td2);
        todos.push(td3);
        todos.push(td4);
        todos.push(td5);

        assert_eq!(todos.todos.len(), 5);
    }

    #[test]
    fn test_toggle_archive() {
        let mut todos = Todos::default();
        let td1 = Todo::new_text("Title1".to_string(), "line1\nline2".to_string());
        let td2 = Todo::new_text("Title2".to_string(), "line1\nline2".to_string());

        todos.push(td1);
        todos.push(td2);

        todos.toggle_archive(1); // Assuming IDs start at 1
        let archived = todos.todos.get(&1).unwrap().archived;

        assert!(archived, "Todo 1 should be archived");
    }

    #[test]
    fn test_delete_todo() {
        let mut todos = Todos::default();
        let td1 = Todo::new_text("Title1".to_string(), "line1\nline2".to_string());
        let td2 = Todo::new_text("Title2".to_string(), "line1\nline2".to_string());

        todos.push(td1);
        todos.push(td2);

        todos.delete(1); // Assuming IDs start at 1
        assert_eq!(todos.todos.len(), 1);
        assert!(!todos.todos.contains_key(&1), "Todo 1 should be deleted");
    }

    #[test]
    fn test_search_todos() {
        let mut todos = Todos::default();
        let td1 = Todo::new_text("Title1".to_string(), "line1\nline2".to_string());
        let td2 = Todo::new_text("cool".to_string(), "line1\nline2".to_string());
        let td3 = Todo::new_text("Title3".to_string(), "cool".to_string());

        todos.push(td1);
        todos.push(td2);
        todos.push(td3);

        let results = todos.search("cool");
        assert_eq!(results.len(), 2);
    }
}
