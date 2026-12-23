const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);
const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));

// Tabs
const tabs = [["notes", "Notes"], ["clipboard", "Clipboard"], ["launcher", "Launcher"]];
function show(id) {
  for (const [t] of tabs) {
    $(t).classList.toggle("on", t === id);
    $("tab-" + t).classList.toggle("on", t === id);
  }
  if (id === "clipboard") loadClip();
  $({ notes: "n-in", clipboard: "c-in", launcher: "l-name" }[id]).focus();
}
for (const [id, label] of tabs) {
  const b = document.createElement("button");
  b.id = "tab-" + id; b.textContent = label; b.onclick = () => show(id);
  $("tabs").appendChild(b);
}

// Notes
function renderNotes(list) {
  $("n-list").innerHTML = list.map((n) =>
    `<div class="row ${n.done ? "done" : ""}" data-id="${n.id}"><span>${esc(n.text)}</span><b class="x">&times;</b></div>`).join("");
  document.querySelectorAll("#n-list .row").forEach((r) => {
    const id = Number(r.dataset.id);
    r.onclick = () => invoke("notes_toggle", { id }).then(renderNotes);
    r.querySelector(".x").onclick = (e) => { e.stopPropagation(); invoke("notes_delete", { id }).then(renderNotes); };
  });
}
$("n-in").onkeydown = (e) => {
  if (e.key === "Enter" && e.target.value.trim()) {
    invoke("notes_add", { text: e.target.value.trim() }).then(renderNotes);
    e.target.value = "";
  }
};

// Clipboard
let clip = [];
function renderClip() {
  const q = $("c-in").value.toLowerCase();
  const items = clip.filter((t) => t.toLowerCase().includes(q));
  $("c-list").innerHTML = items.map((t, i) => `<div class="row" data-i="${i}"><span>${esc(t.slice(0, 200))}</span></div>`).join("") || "<small>Nothing copied yet.</small>";
  document.querySelectorAll("#c-list .row").forEach((r) => {
    r.onclick = () => invoke("clipboard_paste", { text: items[Number(r.dataset.i)] });
  });
}
const loadClip = () => invoke("clipboard_list").then((l) => { clip = l; renderClip(); });
$("c-in").oninput = renderClip;

// Launcher
function renderLauncher(list) {
  $("l-list").innerHTML = list.map((it, i) =>
    `<div class="row" data-i="${i}"><span>${esc(it.name)} <small>${esc(it.target)}</small></span><b class="x">&times;</b></div>`).join("");
  document.querySelectorAll("#l-list .row").forEach((r) => {
    const i = Number(r.dataset.i);
    r.onclick = () => invoke("launcher_open", { target: list[i].target });
    r.querySelector(".x").onclick = (e) => { e.stopPropagation(); invoke("launcher_remove", { index: i }).then(renderLauncher); };
  });
}
$("l-target").onkeydown = (e) => {
  const name = $("l-name").value.trim(), target = e.target.value.trim();
  if (e.key === "Enter" && name && target) {
    invoke("launcher_add", { name, target }).then(renderLauncher);
    $("l-name").value = ""; e.target.value = "";
  }
};

invoke("notes_list").then(renderNotes);
invoke("launcher_list").then(renderLauncher);
show("notes");
