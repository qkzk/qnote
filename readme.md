# QNote

- simple, lightweight, fast note taking application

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

## Fronted

- Backend is a Web API
- Web client 

## Neovim plugin

There's also a [neovim plugin called qnote](https://github.com/qkzk/qnote.nvim) which allows you to list, edit, create, archive and delete notes directly from your favorite text editor.

## Seting up your server.

1. Install the server with `cargo install qnote`
2. Run the server with `qnote`
3. You need to have an https certificate somewhere on the server and provides the addresses for the adresses as environment variables.
