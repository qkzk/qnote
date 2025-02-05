# TODO 


- [ ] IMP: [axum-login](https://github.com/maxcountryman/axum-login/tree/main/examples/sqlite)
- [ ] BUG: footer out of sight on phone
- [ ] IMP: save should be easy to access

## Neovim plugin qnote

- import 
    1. res = fetch todo (all info)
    2. format_telescope(res) id, title + preview (content)
    3. pick -> create temp file -> buffer + autocommand
    4. when save autocommand -> export = update_todo(parsed_temp_file(buffer))
- export `# title ## id, archived \n content` -update-> or `# title ## id, \archived \n -[ ] item -[ ] item -[x] item` - update_todo(string) -> todo 

