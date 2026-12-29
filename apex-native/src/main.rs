#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod core;
mod extensions;
mod telemetry;

#[cfg(target_os = "linux")]
mod linux_ui;

#[cfg(not(target_os = "linux"))]
mod windows_ui;

fn main() {
    #[cfg(target_os = "linux")]
    linux_ui::run();

    #[cfg(not(target_os = "linux"))]
    windows_ui::run();
}
