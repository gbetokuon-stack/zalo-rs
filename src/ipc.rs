use crate::config::ThemeMode;
use serde::Deserialize;
use url::Url;

pub const ZALO_WEB_URL: &str = "https://chat.zalo.me/";

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcMessage {
    UnreadCount {
        count: u32,
    },
    Notify {
        title: String,
        body: String,
    },
    OpenExternal {
        url: String,
    },
    UpdateConfig {
        theme: Option<ThemeMode>,
        compact_mode: Option<bool>,
        close_to_tray: Option<bool>,
        notifications: Option<bool>,
    },
    Action {
        action: String,
    },
}

/// Returns true if the URL belongs to Zalo Web / auth / CDN and should stay inside the WebView.
pub fn is_zalo_internal_url(raw: &str) -> bool {
    if raw.starts_with("about:") || raw.starts_with("blob:") || raw.starts_with("data:") {
        return true;
    }

    let Ok(parsed) = Url::parse(raw) else {
        return false;
    };

    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return false;
    }

    let Some(host) = parsed.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();

    let allowed_suffixes = [
        "zalo.me",
        "zaloapp.com",
        "zdn.vn",
        "zadn.vn",
        "zalo.ai",
        "zing.vn",
    ];

    allowed_suffixes
        .iter()
        .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

/// Parses a Zalo document title such as "(3) Zalo" into an unread count.
pub fn parse_unread_from_title(title: &str) -> u32 {
    let trimmed = title.trim();
    if let Some(rest) = trimmed.strip_prefix('(')
        && let Some((num, _)) = rest.split_once(')')
    {
        return num.trim().trim_end_matches('+').parse::<u32>().unwrap_or(0);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_urls_stay_in_webview() {
        assert!(is_zalo_internal_url("https://chat.zalo.me/"));
        assert!(is_zalo_internal_url("https://id.zalo.me/account?continue=abc"));
        assert!(is_zalo_internal_url("https://stc-zaloprofile.zdn.vn/icon.png"));
        assert!(is_zalo_internal_url("blob:https://chat.zalo.me/123"));
        assert!(!is_zalo_internal_url("https://github.com/rust-lang/rust"));
        assert!(!is_zalo_internal_url("https://evil-zalo.me.example.com"));
        assert!(!is_zalo_internal_url("javascript:alert(1)"));
    }

    #[test]
    fn parses_unread_title() {
        assert_eq!(parse_unread_from_title("Zalo"), 0);
        assert_eq!(parse_unread_from_title("(3) Zalo"), 3);
        assert_eq!(parse_unread_from_title("(99+) Zalo"), 99);
        assert_eq!(parse_unread_from_title("(12) Tin nhắn mới"), 12);
    }
}
