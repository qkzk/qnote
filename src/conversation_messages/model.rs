use askama::Template;
use axum_messages::Message;
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, sqlite::SqliteRow, Decode, Encode, Row};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum MessageKind {
    #[default]
    Text,
    Link,
    File,
}

impl MessageKind {
    pub fn to_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Link => "link",
            Self::File => "file",
        }
    }
}

impl FromRow<'_, SqliteRow> for MessageKind {
    fn from_row(row: &'_ SqliteRow) -> Result<Self, sqlx::Error> {
        let kind = row.try_get("kind")?;
        let kind = match kind {
            "text" => Self::Text,
            "link" => Self::Link,
            "file" => Self::File,
            _ => unreachable!("kind {kind} not supported"),
        };
        Ok(kind)
    }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize, Encode, Decode)]
pub struct ConversationMessage {
    pub id: i64,
    pub created_at: u64,
    pub kind: MessageKind,
    pub content: Option<String>,
    pub filename: Option<String>,
    pub stored_name: Option<String>,
    pub mime_type: Option<String>,
    pub size: Option<i64>,
}

impl FromRow<'_, SqliteRow> for ConversationMessage {
    fn from_row(row: &'_ SqliteRow) -> Result<Self, sqlx::Error> {
        let id = row.try_get("id")?;
        let created_at = row.try_get("created_at")?;
        let kind = MessageKind::from_row(row)?;
        let content = row.try_get("content")?;
        let filename = row.try_get("filename")?;
        let stored_name = row.try_get("stored_name")?;
        let mime_type = row.try_get("mime_type")?;
        let size = row.try_get("size")?;
        Ok(Self {
            id,
            created_at,
            kind,
            content,
            filename,
            stored_name,
            mime_type,
            size,
        })
    }
}

impl ConversationMessage {
    pub fn datetime(&self) -> String {
        let ts = time::UtcDateTime::UNIX_EPOCH
            .saturating_add(time::Duration::new(self.created_at as i64, 0));
        let yea = ts.date().year();
        let mon = ts.date().month() as u8;
        let day = ts.date().day();
        let hou = ts.time().hour();
        let min = ts.time().minute();
        let sec = ts.time().second();

        format!("{yea}/{mon:02}/{day:02} {hou:02}:{min:02}:{sec:02}")
    }

    pub fn is_file(&self) -> bool {
        matches!(self.kind, MessageKind::File)
    }
}

#[derive(Template)]
#[template(path = "messages.html")]
pub struct MessageTemplate {
    pub messages: Vec<Message>,
    pub conversation_messages: Vec<ConversationMessage>,
}
