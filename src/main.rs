//! `main` mounts the root on the current platform.

// Release builds on Windows open without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

fn main() {
    bunny_ui::run_with_config(bolor::root, bunny_ui::AppConfig::new().size(1440.0, 900.0));
}
