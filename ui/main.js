const { invoke } = window.__TAURI__.core;

invoke("list_modules").then((mods) => {
  const ul = document.getElementById("modules");
  for (const m of mods) {
    const li = document.createElement("li");
    li.innerHTML = `${m.name}<small>${m.description}</small>`;
    ul.appendChild(li);
  }
});
