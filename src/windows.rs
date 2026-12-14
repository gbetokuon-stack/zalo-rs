use crate::config::{AppConfig, ThemeMode};
use crate::icon::generate_rgba_icon;
use crate::ipc::{IpcMessage, ZALO_WEB_URL, is_zalo_internal_url, parse_unread_from_title};
use crate::notify::send_desktop_notification;
use crate::single_instance;
use crate::theme::{background_rgb, build_css, build_sync_script};

use std::cell::RefCell;
use std::rc::Rc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon as WindowIcon, Theme as WindowTheme, WindowBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon as TrayIconImg, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

enum UserEvent {
    FocusWindow,
    Ipc(String),
    TitleChanged(String),
    TrayClick,
    MenuEvent(String),
}

pub fn run() {
    let config = Rc::new(RefCell::new(AppConfig::load()));
    let (init_w, init_h, start_minimized, initial_theme) = {
        let cfg = config.borrow();
        (
            cfg.window_width,
            cfg.window_height,
            cfg.start_minimized,
            cfg.theme,
        )
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    {
        let p = proxy.clone();
        single_instance::start_listener(move || {
            let _ = p.send_event(UserEvent::FocusWindow);
        });
    }

    let win_rgba = generate_rgba_icon(64, false);
    let win_icon = WindowIcon::from_rgba(win_rgba, 64, 64).ok();

    let window = WindowBuilder::new()
        .with_title("Zalo-RS")
        .with_inner_size(LogicalSize::new(init_w as f64, init_h as f64))
        .with_visible(!start_minimized)
        .with_theme(window_theme_for(initial_theme))
        .with_window_icon(win_icon)
        .build(&event_loop)
        .expect("create main window");

    // System tray menu
    let tray_menu = Menu::new();
    let item_toggle = MenuItem::with_id("toggle", "Show / Hide Zalo", true, None);
    let item_theme = MenuItem::with_id(
        "cycle_theme",
        format!("Theme: {}", config.borrow().theme.label()),
        true,
        None,
    );
    let item_reload = MenuItem::with_id("reload", "Reload Zalo", true, None);
    let item_quit = MenuItem::with_id("quit", "Quit Zalo-RS", true, None);
    let _ = tray_menu.append_items(&[
        &item_toggle,
        &item_theme,
        &item_reload,
        &PredefinedMenuItem::separator(),
        &item_quit,
    ]);

    let tray_normal_icon = TrayIconImg::from_rgba(generate_rgba_icon(32, false), 32, 32).ok();
    let tray_unread_icon = TrayIconImg::from_rgba(generate_rgba_icon(32, true), 32, 32).ok();

    let tray_icon = tray_normal_icon.clone().and_then(|icon| {
        TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("Zalo-RS")
            .with_icon(icon)
            .build()
            .ok()
    });

    {
        let p = proxy.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = p.send_event(UserEvent::TrayClick);
            }
        }));
    }
    {
        let p = proxy.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let _ = p.send_event(UserEvent::MenuEvent(event.id.0));
        }));
    }

    // Persistent WebView2 profile
    let profile_dir = AppConfig::data_dir().join("webview2-profile");
    let _ = std::fs::create_dir_all(&profile_dir);
    let mut web_context = WebContext::new(Some(profile_dir));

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

    let p_ipc = proxy.clone();
    let p_title = proxy.clone();

    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_url(ZALO_WEB_URL)
        .with_initialization_script(&bootstrap_js)
        .with_devtools(true)
        .with_background_color(theme_rgba_u8(initial_theme))
        .with_ipc_handler(move |req| {
            let _ = p_ipc.send_event(UserEvent::Ipc(req.body().clone()));
        })
        .with_document_title_changed_handler(move |title| {
            let _ = p_title.send_event(UserEvent::TitleChanged(title));
        })
        .with_navigation_handler(|url| {
            if is_zalo_internal_url(&url) {
                true
            } else {
                let _ = open::that(&url);
                false
            }
        })
        .with_new_window_req_handler(|url, _features| {
            if is_zalo_internal_url(&url) {
                NewWindowResponse::Allow
            } else {
                let _ = open::that(&url);
                NewWindowResponse::Deny
            }
        })
        .build(&window)
        .expect("build WebView2");

    let mut last_unread = 0u32;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let size = window.inner_size().to_logical::<i32>(window.scale_factor());
                {
                    let mut cfg = config.borrow_mut();
                    if size.width > 300 && size.height > 300 {
                        cfg.window_width = size.width;
                        cfg.window_height = size.height;
                    }
                    let _ = cfg.save();
                }
                if config.borrow().close_to_tray {
                    window.set_visible(false);
                } else {
                    single_instance::cleanup();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::FocusWindow => {
                    window.set_visible(true);
                    window.set_focus();
                }
                UserEvent::TrayClick => {
                    if window.is_visible() && window.is_focused() {
                        window.set_visible(false);
                    } else {
                        window.set_visible(true);
                        window.set_focus();
                    }
                }
                UserEvent::MenuEvent(id) => match id.as_str() {
                    "toggle" => {
                        if window.is_visible() {
                            window.set_visible(false);
                        } else {
                            window.set_visible(true);
                            window.set_focus();
                        }
                    }
                    "cycle_theme" => {
                        let (next_theme, next_label) = {
                            let mut cfg = config.borrow_mut();
                            cfg.theme = cfg.theme.cycle();
                            let _ = cfg.save();
                            let js = build_sync_script(&cfg);
                            let _ = webview.evaluate_script(&js);
                            (cfg.theme, cfg.theme.label().to_string())
                        };
                        window.set_theme(window_theme_for(next_theme));
                        let _ = webview.set_background_color(theme_rgba_u8(next_theme));
                        item_theme.set_text(format!("Theme: {next_label}"));
                    }
                    "reload" => {
                        let _ = webview.evaluate_script("window.location.reload();");
                    }
                    "quit" => {
                        single_instance::cleanup();
                        *control_flow = ControlFlow::Exit;
                    }
                    _ => {}
                },
                UserEvent::TitleChanged(title) => {
                    let display = if title.is_empty() {
                        "Zalo-RS".to_string()
                    } else {
                        format!("{title} — Zalo-RS")
                    };
                    window.set_title(&display);

                    let count = parse_unread_from_title(&title);
                    if count != last_unread {
                        last_unread = count;
                        if let Some(tray) = tray_icon.as_ref() {
                            let tip = if count > 0 {
                                format!("Zalo-RS ({count} unread)")
                            } else {
                                "Zalo-RS".to_string()
                            };
                            let _ = tray.set_tooltip(Some(tip));
                            let icon = if count > 0 {
                                tray_unread_icon.clone()
                            } else {
                                tray_normal_icon.clone()
                            };
                            let _ = tray.set_icon(icon);
                        }
                    }
                }
                UserEvent::Ipc(raw) => {
                    let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                        return;
                    };
                    match msg {
                        IpcMessage::UnreadCount { count } => {
                            if count != last_unread {
                                last_unread = count;
                                if let Some(tray) = tray_icon.as_ref() {
                                    let tip = if count > 0 {
                                        format!("Zalo-RS ({count} unread)")
                                    } else {
                                        "Zalo-RS".to_string()
                                    };
                                    let _ = tray.set_tooltip(Some(tip));
                                    let icon = if count > 0 {
                                        tray_unread_icon.clone()
                                    } else {
                                        tray_normal_icon.clone()
                                    };
                                    let _ = tray.set_icon(icon);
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
                            let (next_theme, next_label) = {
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
                                let _ = cfg.save();
                                let js = build_sync_script(&cfg);
                                let _ = webview.evaluate_script(&js);
                                (cfg.theme, cfg.theme.label().to_string())
                            };
                            window.set_theme(window_theme_for(next_theme));
                            let _ = webview.set_background_color(theme_rgba_u8(next_theme));
                            item_theme.set_text(format!("Theme: {next_label}"));
                        }
                        IpcMessage::Action { action } => match action.as_str() {
                            "reload" => {
                                let _ = webview.evaluate_script("window.location.reload();");
                            }
                            "quit" => {
                                single_instance::cleanup();
                                *control_flow = ControlFlow::Exit;
                            }
                            _ => {}
                        },
                    }
                }
            },
            _ => {}
        }
    });
}

fn theme_rgba_u8(theme: ThemeMode) -> (u8, u8, u8, u8) {
    let (r, g, b) = background_rgb(theme);
    (r, g, b, 255)
}

fn window_theme_for(theme: ThemeMode) -> Option<WindowTheme> {
    match theme {
        ThemeMode::ZaloDefault => None,
        ThemeMode::DiscordDark | ThemeMode::AmoledMidnight => Some(WindowTheme::Dark),
    }
}
