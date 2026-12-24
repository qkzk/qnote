use serde::Deserialize;

// Define the request payload structure
#[derive(Deserialize, Debug)]
pub struct CreateTextTodo {
    pub title: String,
    pub content: String,
}

// Define the request payload structure
#[derive(Deserialize, Debug)]
pub struct CreateCheckboxesTodo {
    pub title: String,
    pub done: Vec<String>,
    pub todo: Vec<String>,
}

// Define the request payload structure
#[derive(Deserialize, Debug)]
pub struct CreateTextMessage {
    pub content: String,
}
