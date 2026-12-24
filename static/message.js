const form = document.querySelector("#formdata");

const send = document.querySelector("#send");
const input_box = document.querySelector("#content");
send.addEventListener("click", sendAndClear);
form.addEventListener("submit", sendAndClear);

function sendAndClear(event) {
  event.preventDefault();
  sendMessage
 ();
}

async function sendMessage() {
  const formData = new FormData(form);

  const data = {
    content: formData.get("content")
  };

  try {
    const request = {
      method: "POST",
      headers: {
        "Content-Type": "application/json"
      },
      body: JSON.stringify(data)
    };
    const response = await fetch("/api/messages/post_text", request);

    console.log(response.status, await response.text());
  } catch (e) {
    console.error(e);
  }
  input_box.value = "";
  window.location.reload();
}


const dropZone = document.getElementById("drop-zone");
dropZone.addEventListener("drop", dropHandler);

window.addEventListener("drop", (e) => {
  if ([...e.dataTransfer.items].some((item) => item.kind === "file")) {
    e.preventDefault();
  }
});

dropZone.addEventListener("dragover", (e) => {
  const fileItems = [...e.dataTransfer.items].filter(
    (item) => item.kind === "file",
  );
  if (fileItems.length > 0) {
    e.preventDefault();
    e.dataTransfer.dropEffect = "copy";
  }
});

window.addEventListener("dragover", (e) => {
  const fileItems = [...e.dataTransfer.items].filter(
    (item) => item.kind === "file",
  );
  if (fileItems.length > 0) {
    e.preventDefault();
    if (!dropZone.contains(e.target)) {
      e.dataTransfer.dropEffect = "none";
    }
  }
});

function dropHandler(ev) {
  ev.preventDefault();
  const files = [...ev.dataTransfer.items]
    .map((item) => item.getAsFile())
    .filter((file) => file);
  sendFiles(files);
}

async function sendFiles(files) {
  var data = new FormData();

  if (files.length === 0) {
    return;
  }
  if (files[0].size > 100_000_000) {
    console.log("File too big", files[0].size);
    return;
  }
  console.log("sending files");
  data.append("file", files[0]);
  console.log(files);
  console.log(files[0]);

  try {
    const response = await fetch("/api/messages/post_file", {
      method: "POST",
      body: data,
    });

    console.log(response.status, await response.text());
  } catch (e) {
    console.error(e);
  }

  window.location.reload();
}

const fileInput = document.getElementById("file-input");
fileInput.addEventListener("change", (e) => {
  sendFiles(e.target.files);
});

async function deleteMessage(id) {
  console.log("delete message", id);
  try {
    const response = await fetch(`/api/messages/delete/${id}`, {method: "DELETE"});
  } catch (e) {
    console.error(e)
  }
  window.location.reload()
}
