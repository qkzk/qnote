use askama::Template;

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub todos: Vec<TodoData>,
}

#[derive(Debug, Clone)]
pub struct TodoData {
    pub title: String,
    pub content: String,
}
