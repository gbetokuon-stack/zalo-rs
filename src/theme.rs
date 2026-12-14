use crate::config::{AppConfig, ThemeMode};

/// Returns the initial WebView background RGB color matching the active theme to avoid white flashes.
pub fn background_rgb(theme: ThemeMode) -> (u8, u8, u8) {
    match theme {
        ThemeMode::DiscordDark => (49, 51, 56),      // #313338
        ThemeMode::AmoledMidnight => (14, 16, 20),   // #0e1014
        ThemeMode::ZaloDefault => (255, 255, 255),   // #ffffff
    }
}

pub fn build_css(config: &AppConfig) -> String {
    let mut css = String::new();

    match config.theme {
        ThemeMode::DiscordDark => css.push_str(DISCORD_DARK_CSS),
        ThemeMode::AmoledMidnight => {
            css.push_str(DISCORD_DARK_CSS);
            css.push_str(AMOLED_OVERRIDE_CSS);
        }
        ThemeMode::ZaloDefault => {}
    }

    if config.compact_mode {
        css.push_str(COMPACT_CSS);
    }

    let custom = config.load_custom_css();
    if !custom.trim().is_empty() {
        css.push('\n');
        css.push_str(&custom);
    }

    css
}

/// Builds a JS snippet that updates the injected theme & overlay state live.
pub fn build_sync_script(config: &AppConfig) -> String {
    let payload = serde_json::json!({
        "theme": config.theme,
        "compact_mode": config.compact_mode,
        "close_to_tray": config.close_to_tray,
        "notifications": config.notifications,
        "css": build_css(config),
    });
    format!("window.__ZALO_RS__?.applyState({payload});")
}

const DISCORD_DARK_CSS: &str = r#"
:root {
  color-scheme: dark !important;
  --zrs-bg-rail: #1e1f22;
  --zrs-bg-sidebar: #2b2d31;
  --zrs-bg-chat: #313338;
  --zrs-bg-elevated: #383a40;
  --zrs-bg-hover: #35373c;
  --zrs-bg-active: #404249;
  --zrs-border: #3f4147;
  --zrs-text-primary: #dbdee1;
  --zrs-text-secondary: #949ba4;
  --zrs-text-muted: #80848e;
  --zrs-accent: #5865f2;
  --zrs-accent-hover: #4752c4;
  --zrs-bubble-me: #3c4270;
  --zrs-bubble-other: #2b2d31;

  --surface-background: var(--zrs-bg-chat) !important;
  --layer-background: var(--zrs-bg-sidebar) !important;
  --layer-background-hover: var(--zrs-bg-hover) !important;
  --layer-background-selected: var(--zrs-bg-active) !important;
  --text-primary: var(--zrs-text-primary) !important;
  --text-secondary: var(--zrs-text-secondary) !important;
  --border-primary: var(--zrs-border) !important;
}

html, body, #root, #app, .app-container {
  background-color: var(--zrs-bg-chat) !important;
  color: var(--zrs-text-primary) !important;
  font-family: "Inter", "Segoe UI", "Noto Sans", system-ui, -apple-system, sans-serif !important;
}

/* Keep Zalo login header subtitle readable over dark background */
.wrapper-page .header h2 {
  color: var(--zrs-text-primary) !important;
}

/* Left navigation rail (Discord server bar style) */
#sidebarNav,
nav[id*="sidebar"],
[class*="main-tab"] {
  background-color: var(--zrs-bg-rail) !important;
  border-right: 1px solid rgba(255, 255, 255, 0.05) !important;
}

/* Conversation list & secondary panels */
#conversationListId,
#contact-search-input,
.conv-item,
[class*="conversation-list"],
[class*="chat-info-general"],
[class*="chat-info-header"],
[class*="left-panel"] {
  background-color: var(--zrs-bg-sidebar) !important;
  color: var(--zrs-text-primary) !important;
  border-color: var(--zrs-border) !important;
}

.conv-item:hover,
[class*="conv-item"]:hover {
  background-color: var(--zrs-bg-hover) !important;
  border-radius: 6px !important;
}

.conv-item.selected,
[class*="conv-item"][class*="selected"] {
  background-color: var(--zrs-bg-active) !important;
  border-radius: 6px !important;
}

/* Main chat surface & header */
#chatView,
#messageView,
#header,
.chat-box-container,
[class*="chat-view"],
[class*="message-view"],
[class*="chat-header"] {
  background-color: var(--zrs-bg-chat) !important;
  color: var(--zrs-text-primary) !important;
  border-color: var(--zrs-border) !important;
}

/* Message bubbles */
.card.me,
[class*="card"][class*="me"]:not([class*="media"]) {
  background-color: var(--zrs-bubble-me) !important;
  color: #f2f3f5 !important;
  border: 1px solid rgba(88, 101, 242, 0.25) !important;
}

.card:not(.me),
[class*="message-item"] .card:not([class*="me"]) {
  background-color: var(--zrs-bubble-other) !important;
  color: var(--zrs-text-primary) !important;
  border: 1px solid rgba(255, 255, 255, 0.04) !important;
}

/* Composer / Chat input area */
#chatInput,
.chat-input,
#richInput,
[class*="chat-input"],
[class*="chat-box-bar"] {
  background-color: var(--zrs-bg-elevated) !important;
  color: var(--zrs-text-primary) !important;
  border-color: var(--zrs-border) !important;
}

input, textarea, [contenteditable="true"] {
  color: var(--zrs-text-primary) !important;
  caret-color: var(--zrs-accent) !important;
}

input::placeholder, textarea::placeholder {
  color: var(--zrs-text-muted) !important;
}

/* Popups, context menus, modals */
.z-menu,
.popover,
.modal-dialog,
[class*="context-menu"],
[class*="modal-content"],
[class*="z--dropdown"] {
  background-color: var(--zrs-bg-rail) !important;
  color: var(--zrs-text-primary) !important;
  border: 1px solid var(--zrs-border) !important;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45) !important;
}

/* Crisp Discord-style thin scrollbars */
::-webkit-scrollbar {
  width: 7px !important;
  height: 7px !important;
}
::-webkit-scrollbar-track {
  background: transparent !important;
}
::-webkit-scrollbar-thumb {
  background: #1a1b1e !important;
  border-radius: 999px !important;
}
::-webkit-scrollbar-thumb:hover {
  background: #4e5058 !important;
}
"#;

const AMOLED_OVERRIDE_CSS: &str = r#"
:root {
  --zrs-bg-rail: #000000;
  --zrs-bg-sidebar: #090a0d;
  --zrs-bg-chat: #0e1014;
  --zrs-bg-elevated: #171920;
  --zrs-bg-hover: #14161c;
  --zrs-bg-active: #1f222b;
  --zrs-border: #1e212a;
  --zrs-bubble-me: #27305c;
  --zrs-bubble-other: #14161c;
}
"#;

const COMPACT_CSS: &str = r#"
.conv-item,
[class*="conv-item"] {
  padding-top: 6px !important;
  padding-bottom: 6px !important;
  min-height: 52px !important;
}

.message-item,
[class*="message-item"] {
  margin-bottom: 2px !important;
}

.card {
  padding: 7px 11px !important;
  border-radius: 10px !important;
}
"#;
