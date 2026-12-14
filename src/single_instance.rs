use crate::config::AppConfig;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

fn port_file() -> PathBuf {
    AppConfig::data_dir().join("instance.port")
}

/// Attempts to focus an already-running instance.
/// Returns `true` if an existing instance responded and the caller should exit.
pub fn try_focus_existing() -> bool {
    let Ok(raw) = fs::read_to_string(port_file()) else {
        return false;
    };
    let Ok(port) = raw.trim().parse::<u16>() else {
        return false;
    };
    let addr = format!("127.0.0.1:{port}");
    let Ok(mut stream) = TcpStream::connect_timeout(
        &addr.parse().expect("valid loopback addr"),
        Duration::from_millis(250),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    if stream.write_all(b"SHOW\n").is_err() {
        return false;
    }
    let mut buf = [0u8; 8];
    matches!(stream.read(&mut buf), Ok(n) if n > 0 && &buf[..n] == b"OK")
}

/// Starts a background listener that invokes `on_focus` whenever another launch occurs.
pub fn start_listener<F>(on_focus: F)
where
    F: Fn() + Send + 'static,
{
    let dir = AppConfig::data_dir();
    let _ = fs::create_dir_all(&dir);

    let Ok(listener) = TcpListener::bind("127.0.0.1:0") else {
        return;
    };
    let Ok(addr) = listener.local_addr() else {
        return;
    };
    let _ = fs::write(port_file(), addr.port().to_string());

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 32];
            if let Ok(n) = stream.read(&mut buf)
                && buf[..n].starts_with(b"SHOW")
            {
                let _ = stream.write_all(b"OK");
                on_focus();
            }
        }
    });
}

pub fn cleanup() {
    let _ = fs::remove_file(port_file());
}
