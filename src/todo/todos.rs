use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
};

#[derive(Debug, Clone)]
pub enum Content {
    Text(String),
    Checkboxes(Checkboxes),
    Image(Image),
}

impl Default for Content {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

#[derive(Default, Debug, Clone)]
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

#[derive(Default, Debug, Clone)]
pub struct Image {
    name: String,
}

#[derive(Default, Debug, Clone)]
pub struct Todo {
    id: usize,
    title: String,
    content: Content,
    archived: bool,
    labels: Vec<String>,
}

impl Todo {
    pub fn new_text(title: String, content: String, labels: Vec<String>) -> Self {
        Self {
            id: 0,
            title,
            content: Content::Text(content),
            archived: false,
            labels,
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

#[derive(Default, Debug)]
pub struct Todos {
    id: usize,
    todos: HashMap<usize, Todo>,
    labels: HashMap<String, Vec<usize>>,
}

impl Todos {
    pub fn push(&mut self, mut todo: Todo) {
        self.id += 1;
        todo.id = self.id;
        for label in todo.labels.iter() {
            self.labels
                .entry(label.to_string())
                .and_modify(|ids| ids.push(self.id))
                .or_insert(vec![self.id]);
        }
        self.todos.insert(self.id, todo);
    }

    pub fn toggle_archive(&mut self, id: usize) {
        self.todos
            .entry(id)
            .and_modify(|todo| todo.archived = !todo.archived);
    }

    pub fn delete(&mut self, id: usize) {
        self.todos.remove(&id);
    }

    pub fn search_label(&self, label: &str) -> HashSet<&Todo> {
        self.todos
            .values()
            .filter(|todo| todo.labels.contains(&label.to_string()))
            .collect()
    }

    fn search_content(&self, key: &str) -> HashSet<&Todo> {
        self.todos
            .values()
            .filter(|todo| match &todo.content {
                Content::Image(image) => image.name.contains(key),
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
        let mut result = self.search_label(key);
        result.extend(&self.search_title(key));
        result.extend(&self.search_content(key));
        result
    }
}
