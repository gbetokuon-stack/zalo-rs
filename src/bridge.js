(() => {
  if (window.__ZALO_RS__) return;

  function sendIpc(payload) {
    try {
      const msg = JSON.stringify(payload);
      if (window.webkit?.messageHandlers?.zaloBridge) {
        window.webkit.messageHandlers.zaloBridge.postMessage(msg);
      } else if (window.ipc && typeof window.ipc.postMessage === "function") {
        window.ipc.postMessage(msg);
      }
    } catch (_) {}
  }

  let state = window.__ZALO_RS_INITIAL__ || {
    theme: "discord-dark",
    compact_mode: false,
    close_to_tray: true,
    notifications: true,
    css: "",
  };

  function ensureStyleElement() {
    const target = document.head || document.documentElement;
    if (!target) return;
    let style = document.getElementById("zalo-rs-theme-css");
    if (!style) {
      style = document.createElement("style");
      style.id = "zalo-rs-theme-css";
      target.appendChild(style);
    }
    if (style.textContent !== state.css) {
      style.textContent = state.css || "";
    }
  }

  function parseUnreadCount(title) {
    const m = /^\((\d+)\+?/.exec((title || "").trim());
    return m ? parseInt(m[1], 10) : 0;
  }

  let lastUnread = -1;
  function syncUnreadFromTitle() {
    const count = parseUnreadCount(document.title);
    if (count !== lastUnread) {
      lastUnread = count;
      sendIpc({ type: "unread_count", count });
    }
  }

  // Intercept Web Notifications and forward to native OS notifications
  const NativeNotification = window.Notification;
  if (NativeNotification) {
    const BridgedNotification = function (title, options) {
      const body = (options && options.body) || "";
      sendIpc({
        type: "notify",
        title: String(title || "Zalo"),
        body: String(body),
      });
      this.title = title;
      this.body = body;
      this.close = () => {};
    };
    BridgedNotification.permission = "granted";
    BridgedNotification.requestPermission = (cb) => {
      if (typeof cb === "function") cb("granted");
      return Promise.resolve("granted");
    };
    window.Notification = BridgedNotification;
  }

  // Shadow DOM quick settings & floating toggle pill
  let overlayRoot = null;
  let overlayOpen = false;

  function renderOverlay() {
    if (!overlayRoot) return;
    const panel = overlayRoot.getElementById("zrs-panel");
    const themeSelect = overlayRoot.getElementById("zrs-theme");
    const compactChk = overlayRoot.getElementById("zrs-compact");
    const trayChk = overlayRoot.getElementById("zrs-tray");
    const notifChk = overlayRoot.getElementById("zrs-notif");

    if (panel) panel.style.display = overlayOpen ? "flex" : "none";
    if (themeSelect) themeSelect.value = state.theme;
    if (compactChk) compactChk.checked = !!state.compact_mode;
    if (trayChk) trayChk.checked = !!state.close_to_tray;
    if (notifChk) notifChk.checked = !!state.notifications;
  }

  function ensureOverlay() {
    if (!document.body || document.getElementById("zalo-rs-overlay-host")) return;
    const host = document.createElement("div");
    host.id = "zalo-rs-overlay-host";
    host.style.cssText = "position:fixed;bottom:14px;left:12px;z-index:2147483647;font-family:Inter,Segoe UI,system-ui,sans-serif;";
    overlayRoot = host.attachShadow({ mode: "open" });

    overlayRoot.innerHTML = `
      <style>
        .fab {
          width: 34px; height: 34px; border-radius: 10px;
          border: 1px solid rgba(255,255,255,0.12);
          background: rgba(30, 31, 34, 0.88);
          color: #dbdee1; cursor: pointer;
          display: flex; align-items: center; justify-content: center;
          backdrop-filter: blur(8px);
          box-shadow: 0 4px 12px rgba(0,0,0,0.35);
          transition: background 0.15s, transform 0.15s;
          font-size: 15px;
        }
        .fab:hover { background: #5865f2; color: #fff; transform: translateY(-1px); }
        .backdrop {
          position: fixed; inset: 0; background: rgba(0,0,0,0.55);
          display: none; align-items: center; justify-content: center;
        }
        .card {
          width: 340px; border-radius: 12px;
          background: #2b2d31; color: #dbdee1;
          border: 1px solid #3f4147;
          box-shadow: 0 18px 40px rgba(0,0,0,0.6);
          padding: 18px; display: flex; flex-direction: column; gap: 12px;
        }
        .header { display:flex; justify-content:space-between; align-items:center; }
        .title { font-weight: 700; font-size: 15px; color: #f2f3f5; }
        .badge { font-size: 11px; padding: 2px 7px; border-radius: 999px; background: #5865f2; color: #fff; }
        .row { display:flex; justify-content:space-between; align-items:center; font-size: 13px; }
        select {
          background: #1e1f22; color: #f2f3f5; border: 1px solid #3f4147;
          border-radius: 6px; padding: 5px 8px; font-size: 13px;
        }
        .actions { display:flex; gap: 8px; margin-top: 4px; }
        button.btn {
          flex: 1; padding: 7px 10px; border-radius: 6px; border: none;
          cursor: pointer; font-size: 12px; font-weight: 600;
          background: #383a40; color: #dbdee1;
        }
        button.btn:hover { background: #4e5058; }
        button.btn.primary { background: #5865f2; color: #fff; }
        button.btn.primary:hover { background: #4752c4; }
        .hint { font-size: 11px; color: #949ba4; line-height: 1.4; }
      </style>
      <button class="fab" id="zrs-fab" title="Zalo-RS Settings (Ctrl+,)">⚙</button>
      <div class="backdrop" id="zrs-panel">
        <div class="card">
          <div class="header">
            <span class="title">Zalo-RS Settings</span>
            <span class="badge">Rust Native</span>
          </div>
          <label class="row">
            <span>Theme</span>
            <select id="zrs-theme">
              <option value="discord-dark">Discord Dark</option>
              <option value="amoled-midnight">AMOLED Midnight</option>
              <option value="zalo-default">Zalo Original</option>
            </select>
          </label>
          <label class="row">
            <span>Compact Layout</span>
            <input type="checkbox" id="zrs-compact" />
          </label>
          <label class="row">
            <span>Close to System Tray</span>
            <input type="checkbox" id="zrs-tray" />
          </label>
          <label class="row">
            <span>Desktop Notifications</span>
            <input type="checkbox" id="zrs-notif" />
          </label>
          <div class="hint">
            Shortcuts: <b>Ctrl+,</b> Settings · <b>Ctrl+Shift+T</b> Cycle Theme · <b>Ctrl+R</b> Reload · <b>Ctrl+Q</b> Quit
          </div>
          <div class="actions">
            <button class="btn" id="zrs-reload">Reload</button>
            <button class="btn" id="zrs-quit">Quit App</button>
            <button class="btn primary" id="zrs-close">Done</button>
          </div>
        </div>
      </div>
    `;

    overlayRoot.getElementById("zrs-fab").addEventListener("click", () => {
      overlayOpen = !overlayOpen;
      renderOverlay();
    });
    overlayRoot.getElementById("zrs-close").addEventListener("click", () => {
      overlayOpen = false;
      renderOverlay();
    });
    overlayRoot.getElementById("zrs-panel").addEventListener("click", (e) => {
      if (e.target.id === "zrs-panel") {
        overlayOpen = false;
        renderOverlay();
      }
    });
    overlayRoot.getElementById("zrs-theme").addEventListener("change", (e) => {
      sendIpc({ type: "update_config", theme: e.target.value });
    });
    overlayRoot.getElementById("zrs-compact").addEventListener("change", (e) => {
      sendIpc({ type: "update_config", compact_mode: e.target.checked });
    });
    overlayRoot.getElementById("zrs-tray").addEventListener("change", (e) => {
      sendIpc({ type: "update_config", close_to_tray: e.target.checked });
    });
    overlayRoot.getElementById("zrs-notif").addEventListener("change", (e) => {
      sendIpc({ type: "update_config", notifications: e.target.checked });
    });
    overlayRoot.getElementById("zrs-reload").addEventListener("click", () => {
      sendIpc({ type: "action", action: "reload" });
    });
    overlayRoot.getElementById("zrs-quit").addEventListener("click", () => {
      sendIpc({ type: "action", action: "quit" });
    });

    document.body.appendChild(host);
    renderOverlay();
  }

  window.addEventListener("keydown", (e) => {
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.key === ",") {
      e.preventDefault();
      overlayOpen = !overlayOpen;
      ensureOverlay();
      renderOverlay();
    } else if (mod && e.shiftKey && (e.key === "T" || e.key === "t")) {
      e.preventDefault();
      const order = ["discord-dark", "amoled-midnight", "zalo-default"];
      const next = order[(order.indexOf(state.theme) + 1) % order.length];
      sendIpc({ type: "update_config", theme: next });
    } else if ((mod && (e.key === "r" || e.key === "R")) || e.key === "F5") {
      e.preventDefault();
      sendIpc({ type: "action", action: "reload" });
    } else if (mod && (e.key === "q" || e.key === "Q")) {
      e.preventDefault();
      sendIpc({ type: "action", action: "quit" });
    }
  });

  // Intercept target="_blank" external anchors cleanly
  document.addEventListener(
    "click",
    (e) => {
      const anchor = e.target?.closest?.("a[href]");
      if (!anchor) return;
      const href = anchor.getAttribute("href") || "";
      if (!href || href.startsWith("#") || href.startsWith("javascript:")) return;
      try {
        const u = new URL(href, window.location.href);
        const host = u.hostname.toLowerCase();
        const isZalo =
          host === "zalo.me" ||
          host.endsWith(".zalo.me") ||
          host.endsWith(".zaloapp.com") ||
          host.endsWith(".zdn.vn") ||
          host.endsWith(".zadn.vn");
        if (!isZalo && (u.protocol === "https:" || u.protocol === "http:")) {
          e.preventDefault();
          e.stopPropagation();
          sendIpc({ type: "open_external", url: u.toString() });
        }
      } catch (_) {}
    },
    true
  );

  const observer = new MutationObserver(() => {
    ensureStyleElement();
    ensureOverlay();
    syncUnreadFromTitle();
  });

  function bootstrap() {
    ensureStyleElement();
    ensureOverlay();
    syncUnreadFromTitle();
    if (document.documentElement) {
      observer.observe(document.documentElement, {
        childList: true,
        subtree: true,
      });
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", bootstrap);
  } else {
    bootstrap();
  }
  ensureStyleElement();

  window.__ZALO_RS__ = {
    applyState(next) {
      state = { ...state, ...next };
      ensureStyleElement();
      renderOverlay();
    },
    toggleSettings() {
      overlayOpen = !overlayOpen;
      ensureOverlay();
      renderOverlay();
    },
  };
})();
