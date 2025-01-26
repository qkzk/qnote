
CREATE TABLE todos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    kind TEXT,
    content TEXT,
    archived INTEGER NOT NULL DEFAULT 0
);
