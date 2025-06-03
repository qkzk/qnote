const todos = document.getElementsByClassName("todo-link");
for (let i = 0; i < todos.length; i++) {
  let todo = todos[i];
  let todo_id = todo.classList[0];
  todo.addEventListener("click", function () {
    window.open(`/edit/${todo_id}`, "_self")
  });
}

document.getElementById("search").addEventListener("input", function () {
  let query = this.value.trim().toLowerCase();
  let items = document.querySelectorAll("#todo-list li");
  if (items.length === 0) {
    items = document.querySelectorAll("#titles-grid div");
    console.log("titles items:", items);
  }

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

let toggle_archives = document.getElementsByClassName("toggle_archive");
for (let i = 0; i < toggle_archives.length; i++) {
  let button = toggle_archives[i];
  let id = button.classList[0];
  button.addEventListener("click", function () {
      fetch(`/api/toggle_archived/${id}`, {
        method: "PATCH",
        headers: {
          "Content-Type": "application/json"
        },
      })
        .then(response => {
          if (!response.ok) {
            alert("Error saving todo.");
          } else {
            window.location.reload();
          }
        })
        .catch(error => console.error("Error:", error));
  });
}

// Hash string into an integer
function basicHash(str) {
  let hash = 5;
  for (let i = 0; i < str.length; i++) {
    hash = str.charCodeAt(i) + ((hash << 5) - hash);
    hash = hash & hash; // Convert to 32bit integer
  }
  return hash;
}

// Convert a number to dark pastel HSL 
function darkPastel(number) {
  const h = Math.abs(number) % 360; // random hue
  const s = 15 // same saturation as default background
  const l = 21 // same luminance as default background

  return `hsl(${h}, ${s}%, ${l}%)`;
}

function pastelColorFromString(str) {
  const hash = basicHash(str);
  return darkPastel(hash)
}

window.addEventListener("DOMContentLoaded", () => {
  const todos = document.querySelectorAll(".todo-link");
  todos.forEach(todo => {
    const titleEl = todo.querySelector(".todo-title");
    if (titleEl) {
      const title = titleEl.innerText.trim();
      const color = pastelColorFromString(title);
      todo.style.backgroundColor = color;
    }
  });
});
