use std::thread;

pub fn send_desktop_notification(title: String, body: String) {
    thread::spawn(move || {
        let mut n = notify_rust::Notification::new();
        n.summary(&title).body(&body).appname("Zalo-RS");
        #[cfg(target_os = "linux")]
        {
            n.hint(notify_rust::Hint::DesktopEntry("zalo-rs".to_string()));
        }
        let _ = n.show();
    });
}
