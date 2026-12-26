#![windows_subsystem = "windows"]

#[allow(dead_code, unused_imports)]
#[path = "../../src/kit/mod.rs"]
mod kit;

#[allow(dead_code)]
#[macro_use]
#[path = "../../src/lang.rs"]
mod lang;

#[allow(dead_code)]
#[path = "../../src/theme.rs"]
mod theme;

mod install;

mod store {
    pub struct Settings {
        pub theme: String,
        pub accent: Option<u32>,
        pub zoom: f32,
        pub animations: bool,
        pub pixel_titles: bool,
    }
}

use std::path::PathBuf;
use crate::lang::tr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::{self, Align2, RichText, Sense, pos2, vec2};
use install::Options;

static PAYLOAD: &[u8] = include_bytes!(env!("KECKS_EXE"));

enum Stage {
    Ask,
    Done(Result<(), String>),
}

struct Setup {
    uninstall: bool,
    stage: Stage,
    opts: Options,
    remove_data: bool,
    update: bool,
    shot: Option<(PathBuf, u32, Arc<AtomicBool>)>,
}

fn main() -> eframe::Result {
    lang::set("auto");
    let args: Vec<String> = std::env::args().collect();
    let uninstall = args.iter().any(|a| a == "--uninstall");
    if args.iter().any(|a| a == "--silent") {
        let result = if uninstall {
            install::uninstall(args.iter().any(|a| a == "--remove-data"))
        } else {
            install::install(PAYLOAD, &Options { start_menu: true, desktop: false, launch: false }).map(|_| ())
        };
        std::process::exit(if result.is_ok() { 0 } else { 1 });
    }
    let shot = std::env::var("KECKSCLIENT_SETUP_SHOT").ok().map(|p| (PathBuf::from(p), 0, Arc::new(AtomicBool::new(false))));
    let icon = egui::IconData { rgba: include_bytes!("../../assets/icon64.rgba").to_vec(), width: 64, height: 64 };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(if uninstall { tr("Kecks Client entfernen") } else { tr("Kecks Client Setup") })
        .with_icon(icon)
        .with_inner_size([520.0, 430.0])
        .with_resizable(false)
        .with_maximize_button(false);
    if shot.is_some() {
        viewport = viewport.with_position([-20000.0, -20000.0]).with_active(false).with_taskbar(false);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        tr("Kecks Client Setup"),
        options,
        Box::new(move |cc| {
            let look = store::Settings { theme: "keks".into(), accent: None, zoom: 1.0, animations: true, pixel_titles: true };
            theme::apply(&cc.egui_ctx, &look);
            Ok(Box::new(Setup {
                uninstall,
                stage: Stage::Ask,
                opts: Options { start_menu: true, desktop: true, launch: true },
                remove_data: false,
                update: install::is_installed(),
                shot,
            }))
        }),
    )
}

impl Setup {
    fn header(ui: &mut egui::Ui, title: &str, sub: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.0), Sense::hover());
        theme::cookie(ui.painter(), pos2(rect.left(), rect.top() + 4.0), 4.5);
        theme::crumbs(ui.painter(), pos2(rect.left(), rect.top() + 4.0), 4.5);
        let x = rect.left() + 118.0;
        ui.painter().text(pos2(x, rect.top() + 18.0), Align2::LEFT_TOP, title, theme::pixel(30.0), theme::TEXT());
        ui.painter().text(pos2(x, rect.top() + 56.0), Align2::LEFT_TOP, sub, theme::font(13.5), theme::MUTED());
    }

    fn ask(&mut self, ui: &mut egui::Ui) {
        if self.uninstall {
            Self::header(ui, tr("Entfernen"), tr("Kecks Client wird von diesem PC gelöscht."));
            ui.add_space(18.0);
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::toggle_setting(ui, tr("Auch meine Daten löschen"), tr("Instanzen, Welten, Screenshots und Einstellungen. Aus lassen, wenn du später neu installierst."), &mut self.remove_data);
            });
            ui.add_space(18.0);
            if theme::button(ui, tr("Entfernen"), vec2(ui.available_width(), 46.0), true).clicked() {
                self.stage = Stage::Done(install::uninstall(self.remove_data));
            }
            return;
        }
        let sub = if self.update { tf!("Update auf Version {}", install::VERSION) } else { tf!("Version {}, ohne Adminrechte", install::VERSION) };
        Self::header(ui, "Kecks Client", &sub);
        ui.add_space(18.0);
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            theme::toggle_setting(ui, tr("Im Startmenü"), "", &mut self.opts.start_menu);
            theme::toggle_setting(ui, tr("Auf dem Desktop"), "", &mut self.opts.desktop);
            theme::toggle_setting(ui, tr("Danach starten"), "", &mut self.opts.launch);
        });
        ui.add_space(18.0);
        let label = if self.update { tr("Aktualisieren") } else { tr("Installieren") };
        if theme::button(ui, label, vec2(ui.available_width(), 46.0), true).clicked() {
            let result = install::install(PAYLOAD, &self.opts).map(|_| ());
            if result.is_ok() && self.opts.launch {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            self.stage = Stage::Done(result);
        }
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(tr("Deine Instanzen und Welten bleiben bei Updates erhalten.")).color(theme::MUTED()).size(12.0));
        });
    }

    fn done(&mut self, ui: &mut egui::Ui, result: Result<(), String>) {
        match result {
            Ok(()) if self.uninstall => {
                Self::header(ui, tr("Erledigt"), tr("Kecks Client ist entfernt."));
                ui.add_space(24.0);
                if theme::button(ui, tr("Schließen"), vec2(ui.available_width(), 46.0), true).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Ok(()) => {
                Self::header(ui, tr("Fertig"), tr("Viel Spaß beim Spielen."));
                ui.add_space(24.0);
                if theme::button(ui, tr("Kecks Client starten"), vec2(ui.available_width(), 46.0), true).clicked() {
                    let _ = std::process::Command::new(install::install_dir().join("KecksClient.exe")).spawn();
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Err(error) => {
                Self::header(ui, tr("Hat nicht geklappt"), "");
                ui.add_space(12.0);
                ui.label(RichText::new(error).color(theme::DANGER()));
                ui.add_space(16.0);
                if theme::button(ui, tr("Nochmal"), vec2(ui.available_width(), 46.0), true).clicked() {
                    self.stage = Stage::Ask;
                }
            }
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some((path, frames, done)) = &mut self.shot else { return };
        *frames += 1;
        if *frames == 8 {
            let (path, done, repaint) = (path.clone(), done.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_array()).collect();
                let _ = image::save_buffer(&path, &bytes, image.width() as u32, image.height() as u32, image::ColorType::Rgba8);
                done.store(true, Ordering::Relaxed);
                repaint.request_repaint();
            })));
        }
        if done.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

impl eframe::App for Setup {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG()).inner_margin(egui::Margin::same(28))).show(ui, |ui| {
            match std::mem::replace(&mut self.stage, Stage::Ask) {
                Stage::Ask => self.ask(ui),
                Stage::Done(result) => {
                    self.stage = Stage::Done(result.clone());
                    self.done(ui, result);
                }
            }
        });
        self.screenshot(&ctx);
    }
}
