CREATE TABLE messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,

    created_at INTEGER NOT NULL DEFAULT (
        CAST(strftime('%s', 'now') AS INTEGER)
    ),

    kind TEXT NOT NULL CHECK (
        kind IN ('text', 'link', 'file')
    ),

    content TEXT,

    filename TEXT,
    stored_name TEXT,
    mime_type TEXT,
    size INTEGER,

    CHECK (
        (
            kind IN ('text', 'link')
            AND content IS NOT NULL
            AND filename IS NULL
            AND stored_name IS NULL
            AND mime_type IS NULL
            AND size IS NULL
        )
        OR
        (
            kind = 'file'
            AND content IS NULL
            AND filename IS NOT NULL
            AND stored_name IS NOT NULL
            AND mime_type IS NOT NULL
            AND size IS NOT NULL
            AND size >= 0
        )
    )
);

CREATE INDEX idx_messages_created_at
ON messages (created_at DESC, id DESC);
