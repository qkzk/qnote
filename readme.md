# QNote

- simple, lightweight, fast note taking application built with rust.
- single user only atm, all notes are stored in a sqlite database. By default it's in `$HOME/.config/qnote/todos.db`

## Messages

You can send simple text messages or files to the server. Files should be small. Links are displayed and can be clicked. Uploaded files are saved with a safe name in `$HOME/.local/share/qnote/upload/`.

Messages and associated files are deleted after 30 days.

## Notes 

Every note has a title, a content and some labels. Content is either a text or checkboxes.

### Text notes 

Simple text notes with (or without ?) markdown formating

### Checkbox notes 

Simple checkboxes which you can validate (moving to the bottom).
When you type an item, already checked one are proposed to completion and you can pick them.

## Welcome screen 

Your notes are sorted and showed to you in basic cards.

## Manage your notes 

- Archive / Restore
- Delete
- Search (title, content, label)

## Storage 

Notes are saved to a simple SQLite database

## Web server

- Backend is a Web API
- Web client 

## Neovim plugin

There's also a [neovim plugin called qnote](https://github.com/qkzk/qnote.nvim) which allows you to list, edit, create, archive and delete notes directly from your favorite text editor.

## Seting up your server.

Requirements :

- A TLS certificate for your server. You can use [Let's Encrypt](https://letsencrypt.org/) which is _a nonprofit Certificate Authority providing TLS certificates_.

1. Install the server with `cargo install qnote` [not deployed yet] 

   or 
   
   Build it from source : `git clone https://github.com/qkzk/qnote.git`, `cd qnote` and `cargo build`.
2. Setup your config file in `$HOME/.config/qnote/config.toml`. You can place your database next to it.
3. Run the server with `qnote`
4. Open `https://localhost:4000` in a web browser.


## Configuration

```toml 
# $HOME/.config/qnote/config.toml
# qnote config file

# Where should the database be stored ? 
# Replace `user` by your username or change it completely.
database_url = "/home/user/.local/share/qnote/todos.db"
upload_url = "/home/user/.local/share/qnote/upload/"
# What port does it use ?
port = 4000
# Where is your certificate private key ?
# Replace `example.com` by your domain name
key_path = "/etc/letsencrypt/live/example.com/privkey.pem"
# Where is your certficate full chain ?
# Replace `example.com` by your domain name
cert_path = "/etc/letsencrypt/live/example.com/fullchain.pem"
```

## AI disclaimer

This application was partially written by me and by chatGPT.
I asked guidance for axum & sqlx related stuff and wrote most of the rest myself.
