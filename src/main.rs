use qnote::todo::*;

fn main() {
    println!("Hello World!");
    let mut todos = Todos::default();
    let td1 = Todo::new_text(
        "Title1".to_string(),
        "line1\nline2".to_string(),
        vec!["cool".to_string()],
    );
    let td2 = Todo::new_text(
        "Title2".to_string(),
        "line1\nline2".to_string(),
        vec!["cat".to_string(), "cool".to_string()],
    );
    let td3 = Todo::new_text("Title3".to_string(), "cool".to_string(), vec![]);
    let td4 = Todo::new_text("cool".to_string(), "line1\nline2".to_string(), vec![]);
    let td5 = Todo::new_text("cool".to_string(), "line1\nline2".to_string(), vec![]);
    todos.push(td1);
    todos.push(td2);
    todos.push(td3);
    todos.push(td4);
    todos.push(td5);
    todos.toggle_archive(3);
    todos.delete(4);
    println!("todos: {todos:#?}");
    println!(
        "todos containg cool: {cool:#?}",
        cool = todos.search("cool")
    );
}
