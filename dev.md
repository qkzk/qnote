# TODO 

- [ ] IMP: [axum-login](https://github.com/maxcountryman/axum-login/tree/main/examples/sqlite)
- [ ] IMP: api: replace login by token attached in arg / form
    1. store hardcoded token in db
    1. fetch it from db, attach it to api calls 
    2. external api calls should include it manually

    - **front** user login, token is retrieved, included in every api call 
    - **curl** user attach token himself
- [ ] BUG: footer out of sight on phone
- [ ] IMP: save should be easy to access

## Neovim plugin qnote

### import 

curl -X POST "https://qkzk.ddns.net:4000/login" \\n     -H "Content-Type: application/x-www-form-urlencoded" \\n     -d "username=qkzk&password=azeQSD123" \\n     -c cookies.txt
curl -X GET "https://qkzk.ddns.net:4000/todo" \\n     -b cookies.txt
1. res = fetch todo (all info) - [lua make http request](https://stackoverflow.com/questions/78846295/can-i-perform-a-get-request-fetch-inside-of-a-neovim-plugin)
2. format_telescope(res) id, title + preview (content) - start point [telescope for devs](https://github.com/nvim-telescope/telescope.nvim/blob/master/developers.md#guide-to-your-first-picker)
3. pick -> create temp file -> buffer + autocommand - see above
4. when save autocommand -> export = update_todo(parsed_temp_file(buffer)) - same as request

### export 


format for text export 

```markdown
id, archived 

# title 


blabla
```


```markdown 
id, archived 

# title 


-[ ] item 
-[ ] item 
-[x] item
```

read, parse json go
