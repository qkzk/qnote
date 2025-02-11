const todos = document.getElementsByClassName("todo-link");
for (let i = 0; i < todos.length; i++) {
  let todo = todos[i];
  let todo_id = todo.classList[0];
  console.log(todo);
  todo.addEventListener("click", function () {
    window.open(`/edit/${todo_id}`, "_self")
  });
}

document.getElementById("search").addEventListener("input", function () {
  let query = this.value.trim().toLowerCase();
  let items = document.querySelectorAll("#todo-list li");

  items.forEach(item => {
    let text = item.textContent.toLowerCase();
    item.style.display = text.includes(query) ? "block" : "none";
  });
});

  document.addEventListener("DOMContentLoaded", function () {
    document.querySelectorAll("span.math").forEach(el => {
      try {
        katex.render(el.textContent, el, {
          throwOnError: false,
          displayMode: el.classList.contains("math-display")
        });
      } catch (e) {
        console.error("KaTeX error:", e);
      }
    });
  });
