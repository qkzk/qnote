use serde::Deserialize;

/// Serialized content for a text todo
#[derive(Deserialize, Debug)]
pub struct CreateTextTodo {
    pub title: String,
    pub content: String,
}

/// Serialized content for a check box todo
#[derive(Deserialize, Debug)]
pub struct CreateCheckboxesTodo {
    pub title: String,
    pub done: Vec<String>,
    pub todo: Vec<String>,
}

/// Serialized content for a conversation message with kind text
#[derive(Deserialize, Debug)]
pub struct CreateTextMessage {
    pub content: String,
}
