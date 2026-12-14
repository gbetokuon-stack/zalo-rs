#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod config;
mod icon;
mod ipc;
mod notify;
mod single_instance;
mod theme;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "windows")]
mod windows;

fn main() {
    #[cfg(target_os = "linux")]
    configure_linux_webkit_env();

    if single_instance::try_focus_existing() {
        return;
    }

    #[cfg(target_os = "linux")]
    linux::run();

    #[cfg(target_os = "windows")]
    windows::run();

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    compile_error!("zalo-rs currently targets Linux and Windows");
}

#[cfg(target_os = "linux")]
fn configure_linux_webkit_env() {
    // WebKitGTK 6.0 DMA-BUF compositing frequently renders a blank white surface on Wayland/NVIDIA/Mesa.
    // Apply before any threads or GTK/WebKit initialization unless explicitly overridden by the user.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: Called at the very start of main() while the process is single-threaded.
        unsafe {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
}
