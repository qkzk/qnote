pub const QUERY_FETCH_TODOS: &str = "
    SELECT id, title, kind, content, archived
    FROM todos 
    WHERE archived=FALSE;
    ";

pub const QUERY_FETCH_ARCHIVED: &str = "
    SELECT id, title, kind, content, archived
    FROM todos 
    WHERE archived=TRUE;
    ";

pub const QUERY_FETCH_TODO_BY_ID: &str = "
    SELECT id, title, kind, content, archived
    FROM todos
    WHERE id = ?
    ";
// pub const QUERY_FETCH_TODO_BY_ID: &str = "
//     SELECT id, title, kind, content, archived
//     FROM todos
//     WHERE
//     ";

pub const QUERY_INSERT_CHECKBOXES: &str = "
        INSERT INTO todos (title, kind, content, archived)
        VALUES (?, 'Checkboxes', ?, 0)
        ";

pub const QUERY_SEND_CHECKBOXES: &str = "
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
        title = ?
    WHERE id=?
    ";

pub const QUERY_PATCH_CHECKBOXES_CONTENT: &str = "
    UPDATE todos 
    SET content=?
    WHERE id=?
    ";
