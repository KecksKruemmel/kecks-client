#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod auth;
mod client_mod;
mod content;
mod curseforge;
mod images;
mod kit;
mod lang;
mod mc;
mod modrinth;
mod net;
mod pages;
mod settings_ui;
mod skin3d;
mod store;
mod theme;
mod window;

use eframe::egui;

fn main() -> eframe::Result {
    let shot = std::env::var("KECKSCLIENT_SHOT").ok().map(|v| {
        let (path, page) = v.split_once(';').unwrap_or((&v, "home"));
        (std::path::PathBuf::from(path), page.to_string())
    });
    if shot.is_none() && !window::first_instance() {
        return Ok(());
    }
    let icon = egui::IconData { rgba: include_bytes!("../assets/icon64.rgba").to_vec(), width: 64, height: 64 };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Kecks Client")
        .with_icon(icon)
        .with_decorations(false)
        .with_inner_size([1180.0, 740.0])
        .with_min_inner_size([1060.0, 640.0]);
    if shot.is_some() {
        viewport = viewport.with_position([-20000.0, -20000.0]).with_active(false).with_taskbar(false);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Kecks Client", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, shot)))))
}
