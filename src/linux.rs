use crate::config::{AppConfig, ThemeMode};
use crate::icon::generate_argb_icon;
use crate::ipc::{IpcMessage, ZALO_WEB_URL, is_zalo_internal_url, parse_unread_from_title};
use crate::notify::send_desktop_notification;
use crate::single_instance;
use crate::theme::{background_rgb, build_css, build_sync_script};

use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use ksni::blocking::TrayMethods;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use webkit6::prelude::*;
use webkit6::{
    HardwareAccelerationPolicy, LoadEvent, NetworkError, NetworkSession, PolicyDecisionType,
    Settings, UserContentInjectedFrames, UserContentManager, UserScript, UserScriptInjectionTime,
    WebProcessTerminationReason, WebView,
};

#[derive(Debug, Clone)]
enum TrayAction {
    ToggleWindow,
    CycleTheme,
    Reload,
    Quit,
}

struct ZaloTray {
    unread: u32,
    theme_label: String,
    tx: TraySender,
}

impl std::fmt::Debug for ZaloTray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZaloTray")
            .field("unread", &self.unread)
            .field("theme_label", &self.theme_label)
            .finish()
    }
}

impl ksni::Tray for ZaloTray {
    fn id(&self) -> String {
        "zalo-rs".into()
    }

    fn title(&self) -> String {
        if self.unread > 0 {
            format!("Zalo-RS ({} unread)", self.unread)
        } else {
            "Zalo-RS".into()
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![ksni::Icon {
            width: 32,
            height: 32,
            data: generate_argb_icon(32, self.unread > 0),
        }]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send(TrayAction::ToggleWindow);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem {
                label: "Show / Hide Zalo".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayAction::ToggleWindow);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: format!("Theme: {}", self.theme_label),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayAction::CycleTheme);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Reload Zalo".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayAction::Reload);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit Zalo-RS".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send(TrayAction::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn run() {
    let app = gtk4::Application::builder()
        .application_id("io.github.zalors.ZaloRS")
        .build();

    app.connect_activate(|app| {
        if let Some(win) = app.active_window() {
            win.set_visible(true);
            win.present();
            return;
        }
        build_ui(app);
    });

    app.run();
    single_instance::cleanup();
}

fn build_ui(app: &gtk4::Application) {
    let config = Rc::new(RefCell::new(AppConfig::load()));
    let force_quit = Rc::new(Cell::new(false));
    let unread_count = Rc::new(Cell::new(0u32));

    let (init_w, init_h, start_minimized, initial_theme, initial_theme_label) = {
        let cfg = config.borrow();
        (
            cfg.window_width,
            cfg.window_height,
            cfg.start_minimized,
            cfg.theme,
            cfg.theme.label().to_string(),
        )
    };

    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title("Zalo-RS")
        .default_width(init_w)
        .default_height(init_h)
        .build();

    // Persistent WebKit6 session (cookies, IndexedDB, QR login state).
    // Passing None for cache_directory avoids a WebKitGTK 2.52.x disk-cache stall
    // where chat.zalo.me hangs at COMMITTED with #app hidden (display: none).
    let data_dir = AppConfig::data_dir().join("webkit-data");
    let _ = std::fs::create_dir_all(&data_dir);
    let _ = std::fs::remove_dir_all(AppConfig::cache_dir().join("webkit-cache"));

    let session = NetworkSession::new(data_dir.to_str(), None);
    let ucm = UserContentManager::new();
    ucm.register_script_message_handler("zaloBridge", None);

    let initial_state = {
        let cfg = config.borrow();
        serde_json::json!({
            "theme": cfg.theme,
            "compact_mode": cfg.compact_mode,
            "close_to_tray": cfg.close_to_tray,
            "notifications": cfg.notifications,
            "css": build_css(&cfg),
        })
    };
    let bootstrap_js = format!(
        "window.__ZALO_RS_INITIAL__ = {};\n{}",
        initial_state,
        include_str!("bridge.js")
    );
    let user_script = UserScript::new(
        &bootstrap_js,
        UserContentInjectedFrames::AllFrames,
        UserScriptInjectionTime::Start,
        &[],
        &[],
    );
    ucm.add_script(&user_script);

    let settings = Settings::new();
    settings.set_enable_smooth_scrolling(true);
    settings.set_enable_webgl(true);
    settings.set_enable_webrtc(true);
    settings.set_enable_media_stream(true);
    settings.set_enable_mediasource(true);
    settings.set_enable_webaudio(true);
    settings.set_enable_developer_extras(true);
    settings.set_enable_write_console_messages_to_stdout(std::env::var_os("ZALO_RS_DEBUG").is_some());
    settings.set_hardware_acceleration_policy(HardwareAccelerationPolicy::Always);
    settings.set_user_agent(Some(
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36",
    ));

    let webview = WebView::builder()
        .network_session(&session)
        .user_content_manager(&ucm)
        .settings(&settings)
        .build();
    webview.set_background_color(&theme_rgba(initial_theme));
    webview.set_vexpand(true);
    webview.set_hexpand(true);
    webview.load_uri(ZALO_WEB_URL);

    window.set_child(Some(&webview));

    // Tray & single-instance channel -> wakes GTK main loop without polling
    let (tray_tx, tray_rx) = tray_channel();
    let tray_handle = ZaloTray {
        unread: 0,
        theme_label: initial_theme_label,
        tx: tray_tx.clone(),
    }
    .spawn()
    .ok();
    let tray_handle = Rc::new(tray_handle);

    // Single-instance listener focuses window when user launches zalo-rs again
    {
        let tx = tray_tx.clone();
        single_instance::start_listener(move || {
            let _ = tx.send(TrayAction::ToggleWindow);
        });
    }

    // Helper to sync updated config into WebView + disk + tray
    let sync_config_everywhere = {
        let config = config.clone();
        let webview = webview.clone();
        let tray_handle = tray_handle.clone();
        move || {
            let cfg = config.borrow();
            let _ = cfg.save();
            webview.set_background_color(&theme_rgba(cfg.theme));
            let js = build_sync_script(&cfg);
            webview.evaluate_javascript(&js, None, None, None::<&gtk4::gio::Cancellable>, |_| {});
            if let Some(handle) = tray_handle.as_ref() {
                let label = cfg.theme.label().to_string();
                handle.update(move |t| {
                    t.theme_label = label;
                });
            }
        }
    };

    // Handle tray / single-instance events on GTK main thread
    {
        let window = window.clone();
        let webview = webview.clone();
        let config = config.clone();
        let force_quit = force_quit.clone();
        let sync_fn = sync_config_everywhere.clone();

        tray_rx.attach(move |action| {
            match action {
                TrayAction::ToggleWindow => {
                    if window.is_visible() && window.is_active() {
                        window.set_visible(false);
                    } else {
                        window.set_visible(true);
                        window.present();
                    }
                }
                TrayAction::CycleTheme => {
                    {
                        let mut cfg = config.borrow_mut();
                        cfg.theme = cfg.theme.cycle();
                    }
                    sync_fn();
                }
                TrayAction::Reload => {
                    webview.reload();
                }
                TrayAction::Quit => {
                    force_quit.set(true);
                    window.close();
                }
            }
        });
    }

    // IPC messages from bridge.js
    {
        let config = config.clone();
        let webview = webview.clone();
        let window = window.clone();
        let force_quit = force_quit.clone();
        let unread_count = unread_count.clone();
        let tray_handle = tray_handle.clone();
        let sync_fn = sync_config_everywhere.clone();

        ucm.connect_script_message_received(None, move |_ucm, value| {
            let raw = value.to_str();
            let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                return;
            };
            match msg {
                IpcMessage::UnreadCount { count } => {
                    if unread_count.get() != count {
                        unread_count.set(count);
                        if let Some(handle) = tray_handle.as_ref() {
                            handle.update(move |t| t.unread = count);
                        }
                    }
                }
                IpcMessage::Notify { title, body } => {
                    if config.borrow().notifications {
                        send_desktop_notification(title, body);
                    }
                }
                IpcMessage::OpenExternal { url } => {
                    if !is_zalo_internal_url(&url) {
                        let _ = open::that(&url);
                    }
                }
                IpcMessage::UpdateConfig {
                    theme,
                    compact_mode,
                    close_to_tray,
                    notifications,
                } => {
                    {
                        let mut cfg = config.borrow_mut();
                        if let Some(t) = theme {
                            cfg.theme = t;
                        }
                        if let Some(c) = compact_mode {
                            cfg.compact_mode = c;
                        }
                        if let Some(tray) = close_to_tray {
                            cfg.close_to_tray = tray;
                        }
                        if let Some(n) = notifications {
                            cfg.notifications = n;
                        }
                    }
                    sync_fn();
                }
                IpcMessage::Action { action } => match action.as_str() {
                    "reload" => webview.reload(),
                    "quit" => {
                        force_quit.set(true);
                        window.close();
                    }
                    _ => {}
                },
            }
        });
    }

    // Title updates -> window title + unread count fallback
    {
        let window = window.clone();
        let unread_count = unread_count.clone();
        let tray_handle = tray_handle.clone();
        webview.connect_title_notify(move |wv| {
            let title = wv.title().map(|s| s.to_string()).unwrap_or_default();
            let parsed = parse_unread_from_title(&title);
            if parsed != unread_count.get() {
                unread_count.set(parsed);
                if let Some(handle) = tray_handle.as_ref() {
                    handle.update(move |t| t.unread = parsed);
                }
            }
            if title.is_empty() {
                window.set_title(Some("Zalo-RS"));
            } else {
                window.set_title(Some(&format!("{title} — Zalo-RS")));
            }
        });
    }

    // External link / popup policy
    {
        let webview_ref = webview.clone();
        webview.connect_decide_policy(move |_wv, decision, decision_type| {
            if decision_type == PolicyDecisionType::NewWindowAction
                && let Ok(nav) = decision.clone().downcast::<webkit6::NavigationPolicyDecision>()
                && let Some(action) = nav.navigation_action()
                && let Some(req) = action.request()
                && let Some(uri) = req.uri()
            {
                let uri_str = uri.as_str();
                if is_zalo_internal_url(uri_str) {
                    webview_ref.load_uri(uri_str);
                } else {
                    let _ = open::that(uri_str);
                }
                decision.ignore();
                return true;
            }
            false
        });
    }

    // Track load lifecycle, network errors, and web-process crashes so failures never fail silently as a blank screen
    let debug_logs = std::env::var_os("ZALO_RS_DEBUG").is_some();
    let crash_reloads = Rc::new(Cell::new(0u8));
    {
        let crash_reloads = crash_reloads.clone();
        webview.connect_load_changed(move |wv, event| {
            if debug_logs {
                let uri = wv.uri().map(|s| s.to_string()).unwrap_or_default();
                eprintln!("[zalo-rs] load-changed: {event:?} uri={uri}");
            }
            if event == LoadEvent::Finished {
                crash_reloads.set(0);
            }
        });
    }

    {
        let config = config.clone();
        webview.connect_load_failed(move |wv, _event, failing_uri, error| {
            if error.matches(NetworkError::Cancelled) {
                return false;
            }
            eprintln!("[zalo-rs] load failed for {failing_uri}: {error}");
            let html = build_error_html(
                config.borrow().theme,
                "Unable to load Zalo Web",
                &format!("{error} ({failing_uri})"),
            );
            wv.load_html(&html, Some(ZALO_WEB_URL));
            true
        });
    }

    {
        let config = config.clone();
        webview.connect_web_process_terminated(move |wv, reason| {
            eprintln!("[zalo-rs] WebKit web process terminated: {reason:?}");
            let count = crash_reloads.get();
            if count < 1 && !matches!(reason, WebProcessTerminationReason::ExceededMemoryLimit) {
                crash_reloads.set(count + 1);
                wv.load_uri(ZALO_WEB_URL);
            } else {
                let html = build_error_html(
                    config.borrow().theme,
                    "Renderer Process Stopped",
                    &format!("WebKit renderer exited ({reason:?}). Click Retry to reload Zalo."),
                );
                wv.load_html(&html, Some(ZALO_WEB_URL));
            }
        });
    }

    // Allow microphone, camera, and notification permissions for Zalo calls
    webview.connect_permission_request(|_wv, req| {
        if req.is::<webkit6::UserMediaPermissionRequest>()
            || req.is::<webkit6::NotificationPermissionRequest>()
        {
            req.allow();
            return true;
        }
        false
    });

    // Close-to-tray + persist window geometry
    {
        let config = config.clone();
        let force_quit = force_quit.clone();
        window.connect_close_request(move |win| {
            let (w, h) = (win.width(), win.height());
            {
                let mut cfg = config.borrow_mut();
                if w > 300 && h > 300 {
                    cfg.window_width = w;
                    cfg.window_height = h;
                }
                let _ = cfg.save();
            }

            if !force_quit.get() && config.borrow().close_to_tray {
                win.set_visible(false);
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }

    if start_minimized {
        window.set_visible(false);
    } else {
        window.present();
    }
}

thread_local! {
    static TRAY_DISPATCH: RefCell<Option<(std::sync::mpsc::Receiver<TrayAction>, Box<dyn FnMut(TrayAction)>)>> =
        const { RefCell::new(None) };
}

fn drain_tray_actions() {
    TRAY_DISPATCH.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut()
            && let Some((rx, handler)) = guard.as_mut()
        {
            while let Ok(action) = rx.try_recv() {
                handler(action);
            }
        }
    });
}

#[derive(Clone)]
struct TraySender {
    tx: std::sync::mpsc::Sender<TrayAction>,
}

impl TraySender {
    fn send(&self, action: TrayAction) -> Result<(), ()> {
        self.tx.send(action).map_err(|_| ())?;
        glib::MainContext::default().invoke(drain_tray_actions);
        Ok(())
    }
}

struct TrayReceiver {
    rx: std::sync::mpsc::Receiver<TrayAction>,
}

impl TrayReceiver {
    fn attach<F: FnMut(TrayAction) + 'static>(self, handler: F) {
        TRAY_DISPATCH.with(|cell| {
            *cell.borrow_mut() = Some((self.rx, Box::new(handler)));
        });
        drain_tray_actions();
    }
}

fn theme_rgba(theme: ThemeMode) -> gdk::RGBA {
    let (r, g, b) = background_rgb(theme);
    gdk::RGBA::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

fn build_error_html(theme: ThemeMode, heading: &str, detail: &str) -> String {
    let (r, g, b) = background_rgb(theme);
    let bg = format!("rgb({r}, {g}, {b})");
    let is_light = matches!(theme, ThemeMode::ZaloDefault);
    let fg = if is_light { "#1f2328" } else { "#dbdee1" };
    let card_bg = if is_light { "#f6f8fa" } else { "#2b2d31" };
    let escaped_heading = glib::markup_escape_text(heading);
    let escaped_detail = glib::markup_escape_text(detail);
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><style>
        body {{ margin:0; min-height:100vh; display:flex; align-items:center; justify-content:center;
               background:{bg}; color:{fg}; font-family:Inter,Segoe UI,system-ui,sans-serif; }}
        .card {{ max-width:460px; padding:24px; border-radius:12px; background:{card_bg};
                 border:1px solid rgba(128,128,128,0.25); box-shadow:0 12px 32px rgba(0,0,0,0.3); }}
        h2 {{ margin:0 0 8px; font-size:18px; }}
        p {{ margin:0 0 16px; font-size:13px; opacity:0.85; word-break:break-word; }}
        button {{ background:#5865f2; color:#fff; border:none; border-radius:6px; padding:8px 16px;
                  font-weight:600; cursor:pointer; }}
        </style></head><body><div class="card">
        <h2>{escaped_heading}</h2><p>{escaped_detail}</p>
        <button onclick="window.location.href='{ZALO_WEB_URL}'">Retry</button>
        </div></body></html>"#
    )
}

fn tray_channel() -> (TraySender, TrayReceiver) {
    let (tx, rx) = std::sync::mpsc::channel();
    (TraySender { tx }, TrayReceiver { rx })
}
