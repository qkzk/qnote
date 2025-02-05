CREATE TABLE IF NOT EXISTS todos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    kind TEXT,
    content TEXT,
    archived INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS users
(
    id INTEGER PRIMARY KEY NOT NULL,
    username TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL
);

-- Insert "qkzk" user.
INSERT INTO users (id, username, password)
VALUES (1, 'qkzk', '$argon2id$v=19$m=19456,t=2,p=1$0BkK5zDXWvkaKg2xpxjf+w$zg9r4TS9WpnYIECGwVdo+yy4Q4GoPY4GcRZgR+JMx20');
