//! `main` mounts the page on the current platform.

// Release builds on Windows open without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

fn main() {
    bunny_ui::run_with_config(bolor::home, bunny_ui::AppConfig::new().size(1240.0, 780.0));
}
