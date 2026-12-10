(() => {
  // This window is created once, hidden, at app startup (see
  // ensure_context_menu_window in Rust) and reused on every right-click —
  // open_context_menu only repositions + shows it. That's what makes it
  // feel instant like a native context menu instead of rebuilding a whole
  // WebView2 page on every single click.
  const { invoke } = window.__TAURI__.core;
  const { getCurrentWindow } = window.__TAURI__.window;
  const { listen } = window.__TAURI__.event;

  const win = getCurrentWindow();
  const ctxColors = document.getElementById("ctxColors");
  const darkToggleBtn = document.getElementById("darkToggleBtn");

  let noteId = null;
  let openedAt = 0;

  // This window has no native chrome of its own to supply a menu for.
  window.addEventListener("contextmenu", (e) => e.preventDefault());

  function closeMenu() {
    win.hide();
  }

  async function send(action, payload) {
    closeMenu();
    await invoke("relay_note_action", { noteId, action, payload: payload ?? null });
  }

  document.querySelectorAll(".ctx-item[data-action]").forEach((btn) => {
    btn.addEventListener("click", () => send(btn.dataset.action));
  });

  // Dark mode is a global app setting, not tied to any one note, so it goes
  // through its own command instead of the per-note relay.
  darkToggleBtn.addEventListener("click", async () => {
    closeMenu();
    await invoke("toggle_dark_mode");
  });

  function applyTheme(dark) {
    document.documentElement.classList.toggle("dark", !!dark);
    darkToggleBtn.classList.toggle("active", !!dark);
  }

  // Kept live even while hidden, so there's never a stale-theme flash the
  // instant this window reappears — no extra round trip needed on open.
  listen("theme-changed", (event) => applyTheme(event.payload));

  // Sent by open_context_menu right before showing the window: tells us
  // which note this instance of the menu is acting on.
  listen("show-menu", (event) => {
    noteId = event.payload;
    openedAt = performance.now();
  });

  async function init() {
    const [palette, settings] = await Promise.all([
      invoke("get_palette"),
      invoke("get_settings"),
    ]);

    applyTheme(settings.dark_mode);

    palette.forEach((color) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "swatch";
      btn.style.background = color;
      btn.title = "Change color";
      btn.addEventListener("click", () => send("color", color));
      ctxColors.appendChild(btn);
    });
  }

  // Dismiss like a real context menu: losing focus (click elsewhere) or
  // Escape. Ignore a blur in the first instant after showing — some
  // platforms emit a spurious focus-out/in blip right as a window is
  // shown/focused, which would otherwise close the menu immediately.
  window.addEventListener("blur", () => {
    if (performance.now() - openedAt < 250) return;
    closeMenu();
  });
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeMenu();
  });

  init();
})();
