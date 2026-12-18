// Frontend glue. It only calls the Rust commands; all rules live in app-core.
//
// `window.__TAURI__` is available because tauri.conf.json sets
// app.withGlobalTauri, so this file needs no bundler and no npm packages.

const invoke = window.__TAURI__?.core?.invoke;

const form = document.getElementById("greet-form");
const nameInput = document.getElementById("name");
const button = document.getElementById("greet-button");
const output = document.getElementById("output");
const themeToggle = document.getElementById("theme-toggle");
const lastName = document.getElementById("last-name");

let settings = { theme: "light", last_name: "" };

function show(text, kind) {
  output.textContent = text;
  output.className = `output ${kind}`;
}

function render(settings) {
  document.documentElement.dataset.theme = settings.theme;
  themeToggle.textContent = settings.theme === "dark" ? "Light mode" : "Dark mode";
  lastName.textContent = settings.last_name ? `Last greeted: ${settings.last_name}` : "";
}

async function call(command, args) {
  if (!invoke) {
    throw new Error("Tauri API is not available. Run the app through Tauri, not a plain browser.");
  }
  return invoke(command, args);
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  button.disabled = true;
  try {
    const greeting = await call("greet", { name: nameInput.value });
    show(greeting.message, "ok");
    settings = await call("get_settings");
    render(settings);
  } catch (error) {
    show(String(error), "error");
  } finally {
    button.disabled = false;
  }
});

themeToggle.addEventListener("click", async () => {
  const next = settings.theme === "dark" ? "light" : "dark";
  try {
    settings = await call("set_theme", { theme: next });
    render(settings);
  } catch (error) {
    show(String(error), "error");
  }
});

// Load the settings the Rust side already holds when the window opens.
call("get_settings")
  .then((loaded) => {
    settings = loaded;
    render(settings);
  })
  .catch(() => {
    // First paint still works without the call; the button reports errors.
  });
