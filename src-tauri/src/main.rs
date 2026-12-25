// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    prepare_linux_env();

    nudge_paw_lib::run()
}

/// Wayland does not let an app place its own windows or keep them on top, and
/// the pet needs both, so prefer X11 (XWayland). WebKit's DMABUF renderer
/// breaks transparent windows on some drivers.
#[cfg(target_os = "linux")]
fn prepare_linux_env() {
    for (name, value) in [
        ("GDK_BACKEND", "x11,wayland"),
        ("WEBKIT_DISABLE_DMABUF_RENDERER", "1"),
    ] {
        if std::env::var_os(name).is_none() {
            // SAFETY: called first thing in `main`, before any thread exists.
            unsafe { std::env::set_var(name, value) };
        }
    }
}
