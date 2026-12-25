pub const QUERY_FETCH_TODOS: &str = "
    SELECT id, title, kind, content, archived
    FROM todos 
    WHERE archived=FALSE
    ORDER BY id DESC
    ";

pub const QUERY_FETCH_ARCHIVED: &str = "
    SELECT id, title, kind, content, archived
    FROM todos 
    WHERE archived=TRUE
    ORDER BY id DESC
    ";

pub const QUERY_FETCH_TODO_BY_ID: &str = "
    SELECT id, title, kind, content, archived
    FROM todos
    WHERE id = ?
    ";

pub const QUERY_INSERT_CHECKBOXES: &str = "
    INSERT INTO todos (title, kind, content, archived)
    VALUES (?, 'Checkboxes', ?, 0)
    ";

pub const QUERY_INSERT_TEXT: &str = "
    INSERT INTO todos (title, kind, content, archived)
    VALUES (?, 'Text', ?, 0)
    ";

pub const QUERY_DELETE: &str = "
    DELETE FROM todos
    WHERE id=?
    ";

pub const QUERY_TOGGLE_ARCHIVE: &str = "
    UPDATE todos
    SET archived = 1 - archived
    WHERE id=?
    ";

pub const QUERY_PATCH_TEXT: &str = "
    UPDATE todos
    SET content = ?,
        title = ?
    WHERE id=?
    ";

pub const QUERY_PATCH_CHECKBOXES: &str = "
    UPDATE todos
    SET content = ?,
        title = ?,
        kind = 'Checkboxes'
    WHERE id=?
    ";

pub const QUERY_PATCH_CHECKBOXES_CONTENT: &str = "
    UPDATE todos 
    SET content=?,
        kind = 'Checkboxes'
    WHERE id=?
    ";

pub const QUERY_DELETE_MESSAGE: &str = "
    DELETE FROM messages
    WHERE id=?
    ";

pub const QUERY_FETCH_MESSAGES: &str = "
    SELECT id, created_at, kind, content, filename, stored_name, mime_type, size
    FROM messages 
    ORDER BY id DESC
    LIMIT ?
    OFFSET ?
    ";

pub const QUERY_NEW_MESSAGE: &str = "
    INSERT INTO messages 
    (created_at, kind, content, filename, stored_name, mime_type, size)
    VALUES (?, ?, ?, ?, ?, ?, ?)
    ";

pub const QUERY_FETCH_MESSAGE_BY_ID: &str = "
    SELECT * 
    FROM messages
    WHERE id = ?;
";

pub const QUERY_FETCH_MESSAGE_OLDER_THAN: &str = "
    SELECT *
    FROM messages
    WHERE created_at < ?;
";
