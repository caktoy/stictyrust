(() => {
  const { invoke } = window.__TAURI__.core;
  const { getCurrentWindow } = window.__TAURI__.window;

  const win = getCurrentWindow();
  const noteId = win.label;

  const noteEl = document.getElementById("note");
  const contentEl = document.getElementById("content");
  const pinBtn = document.getElementById("pinBtn");
  const closeBtn = document.getElementById("closeBtn");
  const toolbar = document.getElementById("floatToolbar");
  const imgHandle = document.getElementById("imgHandle");

  const MAX_IMAGE_BYTES = 50 * 1024; // 50KB
  let saveTimer = null;

  function hexToRgb(hex) {
    const clean = hex.replace("#", "");
    const n = parseInt(clean, 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }

  function darkenColor(hex, factor = 0.26) {
    const [r, g, b] = hexToRgb(hex);
    return `rgb(${Math.round(r * factor)}, ${Math.round(g * factor)}, ${Math.round(b * factor)})`;
  }

  function applyColor(color) {
    noteEl.style.setProperty("--note-color", color);
    noteEl.style.setProperty("--note-color-dark", darkenColor(color));
  }

  function escapeHtml(str) {
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  function looksLikeHtml(str) {
    return /<[a-z][\s\S]*>/i.test(str);
  }

  function scheduleSave() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      invoke("update_content", { id: noteId, content: getSavableHtml() });
    }, 400);
  }

  // Strip transient "revealed" state from protected spans before persisting —
  // a note should always reopen blurred, never mid-reveal.
  function getSavableHtml() {
    const clone = contentEl.cloneNode(true);
    clone.querySelectorAll(".protected-text.revealed").forEach((el) => {
      el.classList.remove("revealed");
    });
    return clone.innerHTML;
  }

  // --- Image paste: compress down to <= 50KB, then insert inline ---
  function loadImage(blob) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => resolve(img);
      img.onerror = reject;
      img.src = URL.createObjectURL(blob);
    });
  }

  async function compressImageToDataUrl(blob) {
    const img = await loadImage(blob);
    let width = img.naturalWidth;
    let height = img.naturalHeight;
    const maxDim = 1400;
    if (width > maxDim || height > maxDim) {
      const scale = maxDim / Math.max(width, height);
      width = Math.round(width * scale);
      height = Math.round(height * scale);
    }

    let quality = 0.85;
    let dataUrl = "";

    for (let attempt = 0; attempt < 12; attempt++) {
      const canvas = document.createElement("canvas");
      canvas.width = width;
      canvas.height = height;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(img, 0, 0, width, height);
      dataUrl = canvas.toDataURL("image/jpeg", quality);

      const approxBytes = Math.ceil((dataUrl.length * 3) / 4);
      if (approxBytes <= MAX_IMAGE_BYTES) break;

      if (quality > 0.35) {
        quality -= 0.12;
      } else {
        width = Math.round(width * 0.8);
        height = Math.round(height * 0.8);
        quality = 0.6;
      }
    }

    URL.revokeObjectURL(img.src);
    return { dataUrl, width, height };
  }

  function insertImageAtCursor(dataUrl, width, height) {
    contentEl.focus();
    const sel = window.getSelection();
    // Natural (pre-resize) dimensions are kept as data attributes so the
    // resize handle has a sane starting aspect ratio to work from.
    const imgTag = `<img src="${dataUrl}" data-natural-w="${width}" data-natural-h="${height}">`;
    if (sel && sel.rangeCount > 0 && contentEl.contains(sel.anchorNode)) {
      document.execCommand("insertHTML", false, imgTag);
    } else {
      contentEl.insertAdjacentHTML("beforeend", imgTag);
    }
  }

  contentEl.addEventListener("paste", async (e) => {
    const items = e.clipboardData ? e.clipboardData.items : [];
    for (const item of items) {
      if (item.type && item.type.startsWith("image/")) {
        e.preventDefault();
        const blob = item.getAsFile();
        if (!blob) continue;
        const { dataUrl, width, height } = await compressImageToDataUrl(blob);
        insertImageAtCursor(dataUrl, width, height);
        scheduleSave();
        return;
      }
    }
    // Plain-text paste only — strips any rich formatting/styles from source.
    e.preventDefault();
    const text = (e.clipboardData || window.clipboardData).getData("text/plain");
    document.execCommand("insertText", false, text);
    scheduleSave();
  });

  contentEl.addEventListener("input", scheduleSave);

  // --- Image resize: click an image to select it, drag the handle to resize ---
  let selectedImg = null;
  let resizing = false;
  let resizeStartX = 0;
  let resizeStartWidth = 0;

  function clearImageSelection() {
    if (selectedImg) selectedImg.classList.remove("selected");
    selectedImg = null;
    imgHandle.classList.remove("visible");
  }

  function positionHandle() {
    if (!selectedImg) return;
    const r = selectedImg.getBoundingClientRect();
    imgHandle.style.left = `${r.right - 7}px`;
    imgHandle.style.top = `${r.bottom - 7}px`;
  }

  contentEl.addEventListener("click", (e) => {
    if (e.target.tagName === "IMG") {
      selectedImg = e.target;
      selectedImg.classList.add("selected");
      imgHandle.classList.add("visible");
      positionHandle();
    } else {
      clearImageSelection();
    }
  });

  imgHandle.addEventListener("mousedown", (e) => {
    if (!selectedImg) return;
    e.preventDefault();
    resizing = true;
    resizeStartX = e.clientX;
    resizeStartWidth = selectedImg.getBoundingClientRect().width;
  });

  window.addEventListener("mousemove", (e) => {
    if (!resizing || !selectedImg) return;
    const delta = e.clientX - resizeStartX;
    const minWidth = 60;
    const maxWidth = contentEl.clientWidth - 8;
    const next = Math.max(minWidth, Math.min(maxWidth, resizeStartWidth + delta));
    selectedImg.style.width = `${Math.round(next)}px`;
    selectedImg.style.height = "auto";
    positionHandle();
  });

  window.addEventListener("mouseup", () => {
    if (resizing) {
      resizing = false;
      scheduleSave();
    }
  });

  contentEl.addEventListener("scroll", positionHandle);
  window.addEventListener("resize", () => {
    if (selectedImg) positionHandle();
  });

  // --- Privacy: protect/unprotect a text selection (blurs it) ---
  function protectSelection() {
    const sel = window.getSelection();
    if (!sel || sel.rangeCount === 0 || sel.isCollapsed) return;
    const range = sel.getRangeAt(0);
    if (!contentEl.contains(range.commonAncestorContainer)) return;

    // If the selection sits entirely inside one protected span already,
    // treat this as "unprotect": unwrap that span back to plain content.
    let node = range.commonAncestorContainer;
    if (node.nodeType === Node.TEXT_NODE) node = node.parentElement;
    const existing = node ? node.closest(".protected-text") : null;
    if (existing && existing.textContent === sel.toString()) {
      const parent = existing.parentNode;
      while (existing.firstChild) parent.insertBefore(existing.firstChild, existing);
      parent.removeChild(existing);
      sel.removeAllRanges();
      scheduleSave();
      return;
    }

    const span = document.createElement("span");
    span.className = "protected-text";
    try {
      range.surroundContents(span);
    } catch (err) {
      // Selection spans multiple elements; extract + re-wrap instead.
      const frag = range.extractContents();
      span.appendChild(frag);
      range.insertNode(span);
    }
    sel.removeAllRanges();
    scheduleSave();
  }

  // Click a protected span to reveal it; click elsewhere re-blurs it.
  // Only one span stays revealed at a time, and losing focus hides all of them.
  contentEl.addEventListener("click", (e) => {
    const span = e.target.closest(".protected-text");
    if (span) span.classList.toggle("revealed");
    contentEl.querySelectorAll(".protected-text.revealed").forEach((el) => {
      if (el !== span) el.classList.remove("revealed");
    });
  });

  function reblurAll() {
    contentEl.querySelectorAll(".protected-text.revealed").forEach((el) => {
      el.classList.remove("revealed");
    });
  }

  window.addEventListener("blur", () => {
    reblurAll();
    clearImageSelection();
  });

  // --- Floating selection toolbar (shown only while text is selected) ---
  function updateToolbarState() {
    [...toolbar.querySelectorAll("button[data-cmd]")].forEach((btn) => {
      const active = document.queryCommandState(btn.dataset.cmd);
      btn.classList.toggle("active", !!active);
    });
  }

  function hideToolbar() {
    toolbar.classList.remove("visible");
  }

  function showToolbarForSelection() {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed || sel.rangeCount === 0) {
      hideToolbar();
      return;
    }
    if (!contentEl.contains(sel.anchorNode)) {
      hideToolbar();
      return;
    }
    const rect = sel.getRangeAt(0).getBoundingClientRect();
    if (rect.width === 0 && rect.height === 0) {
      hideToolbar();
      return;
    }

    toolbar.classList.add("visible");
    updateToolbarState();

    const toolbarRect = toolbar.getBoundingClientRect();
    let left = rect.left + rect.width / 2 - toolbarRect.width / 2;
    let top = rect.top - toolbarRect.height - 8;

    left = Math.max(4, Math.min(left, window.innerWidth - toolbarRect.width - 4));
    if (top < 4) top = rect.bottom + 8;

    toolbar.style.left = `${left}px`;
    toolbar.style.top = `${top}px`;
  }

  document.addEventListener("selectionchange", () => {
    // Defer so the browser finishes updating the selection rects first.
    requestAnimationFrame(showToolbarForSelection);
  });

  toolbar.querySelectorAll("button[data-cmd]").forEach((btn) => {
    // Keep the text selection alive when pressing a toolbar button.
    btn.addEventListener("mousedown", (e) => e.preventDefault());
    btn.addEventListener("click", () => {
      document.execCommand(btn.dataset.cmd, false, null);
      updateToolbarState();
      scheduleSave();
    });
  });

  const toolbarProtectBtn = document.getElementById("toolbarProtectBtn");
  toolbarProtectBtn.addEventListener("mousedown", (e) => e.preventDefault());
  toolbarProtectBtn.addEventListener("click", () => {
    protectSelection();
    hideToolbar();
  });

  window.addEventListener("scroll", hideToolbar, true);
  contentEl.addEventListener("blur", () => {
    // Small delay so a toolbar button click (which also blurs) still fires.
    setTimeout(hideToolbar, 150);
  });

  // --- Custom right-click menu: opened as its own small floating OS window
  // (ctxmenu.html) so it always renders in full even when this note window
  // is smaller than the menu's content. Since the menu lives in a different
  // window, it can't touch this page's selection directly — it sends the
  // chosen action back here via relay_note_action, and we restore whatever
  // selection/caret existed at right-click time before running it. ---
  let savedRange = null;

  window.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    hideToolbar();

    const sel = window.getSelection();
    savedRange =
      sel && sel.rangeCount > 0 && contentEl.contains(sel.anchorNode)
        ? sel.getRangeAt(0).cloneRange()
        : null;

    invoke("open_context_menu", {
      noteId,
      x: e.screenX,
      y: e.screenY,
    });
  });

  function restoreSelection() {
    contentEl.focus();
    if (!savedRange) return;
    const sel = window.getSelection();
    sel.removeAllRanges();
    sel.addRange(savedRange);
  }

  window.__TAURI__.event.listen("note-action", (event) => {
    const { action, payload } = event.payload;

    switch (action) {
      case "bold":
      case "italic":
      case "underline":
        restoreSelection();
        document.execCommand(action, false, null);
        scheduleSave();
        break;
      case "protect":
        restoreSelection();
        protectSelection();
        break;
      case "cut":
      case "copy":
      case "paste":
        restoreSelection();
        try {
          document.execCommand(action);
        } catch (err) {
          /* clipboard permission may block execCommand('paste'); Ctrl+V still works */
        }
        if (action !== "paste") scheduleSave();
        break;
      case "color":
        applyColor(payload);
        invoke("update_color", { id: noteId, color: payload });
        break;
      case "delete-note":
        invoke("delete_note", { id: noteId });
        break;
      default:
        break;
    }
  });

  async function init() {
    const [note, settings] = await Promise.all([
      invoke("get_note", { id: noteId }),
      invoke("get_settings"),
    ]);

    applyTheme(settings.dark_mode);

    if (!note) return;

    if (note.content) {
      contentEl.innerHTML = looksLikeHtml(note.content)
        ? note.content
        : escapeHtml(note.content).replace(/\n/g, "<br>");
    }

    applyColor(note.color);
    pinBtn.classList.toggle("active", !!note.pinned);
    pinBtn.setAttribute("aria-pressed", String(!!note.pinned));
  }

  function applyTheme(dark) {
    document.documentElement.classList.toggle("dark", !!dark);
  }

  window.__TAURI__.event.listen("theme-changed", (event) => {
    applyTheme(event.payload);
  });

  const addBtn = document.getElementById("addBtn");
  addBtn.addEventListener("click", () => {
    invoke("create_note");
  });

  pinBtn.addEventListener("click", async () => {
    const pinned = await invoke("toggle_pin", { id: noteId });
    pinBtn.classList.toggle("active", pinned);
    pinBtn.setAttribute("aria-pressed", String(pinned));
  });

  closeBtn.addEventListener("click", async () => {
    // Hides the window only — the note itself is kept. Deleting it for real
    // is a separate, explicit action (right-click menu / tray "Delete Note").
    clearTimeout(saveTimer);
    await invoke("update_content", { id: noteId, content: getSavableHtml() });
    await invoke("hide_note", { id: noteId });
  });

  init();
})();
