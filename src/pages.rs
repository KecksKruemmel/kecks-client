use crate::app::{App, Confirm, Page, Source};
use crate::curseforge;
use crate::lang::tr;
use crate::tf;
use crate::content::{self, Entry};
use crate::modrinth::{self, Kind};
use crate::store::{self, Instance, Loader, ROOT};
use crate::theme::{self, button};
use eframe::egui::{self, Align, Align2, Color32, Layout, Rect, RichText, Sense, Ui, pos2, vec2};
use std::sync::atomic::Ordering;

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(theme::MUTED())
}

pub fn scroll() -> egui::ScrollArea {
    egui::ScrollArea::vertical().auto_shrink(false)
}

fn row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    theme::card().inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(add);
    });
}

fn right(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), add);
}

fn size_text(bytes: u64) -> String {
    if bytes >= 1 << 20 { format!("{:.1} MB", bytes as f64 / (1u64 << 20) as f64) } else { format!("{} KB", bytes.div_ceil(1024)) }
}

fn ago(secs: u64) -> String {
    match secs {
        0..60 => tr("gerade eben").into(),
        60..3600 => tf!("vor {} Min.", secs / 60),
        3600..86400 => tf!("vor {} Std.", secs / 3600),
        86400..172800 => "gestern".into(),
        _ => tf!("vor {} Tagen", secs / 86400),
    }
}

fn crumb_burst(painter: &egui::Painter, origin: egui::Pos2, px: f32, age: f32) {
    let colors = [theme::ACCENT(), Color32::from_rgb(196, 132, 64), Color32::from_rgb(74, 42, 24)];
    for n in 0..14u32 {
        let h = n.wrapping_mul(2_654_435_761);
        let angle = -1.9 + (h % 1000) as f32 / 1000.0 * 2.6;
        let speed = px * (9.0 + (h >> 10) as f32 % 9.0);
        let size = px * (0.35 + ((h >> 20) % 5) as f32 * 0.12);
        let p = origin + vec2(angle.cos(), angle.sin()) * speed * age + vec2(0.0, 0.5 * px * 60.0 * age * age);
        let alpha = (1.0 - age / 0.9).clamp(0.0, 1.0);
        painter.rect_filled(Rect::from_center_size(p, vec2(size, size)), 0.0, colors[n as usize % 3].gamma_multiply(alpha));
    }
}

fn play_button(ui: &mut Ui, size: egui::Vec2) -> egui::Response {
    let (slot, resp) = ui.allocate_exact_size(size, Sense::click());
    let hot = theme::fade(ui.ctx(), resp.id.with("hot"), resp.hovered() || resp.has_focus(), 0.15);
    let rect = Rect::from_center_size(slot.center(), slot.size() * theme::press_scale(ui, &resp));
    theme::raised(ui.painter(), rect, resp.is_pointer_button_down_on(), theme::ACCENT().lerp_to_gamma(theme::ACCENT_HI(), hot), true);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, tr("SPIELEN"), theme::pixel(26.0), theme::ON_ACCENT());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn play_progress(ui: &mut Ui, size: egui::Vec2, label: &str, fraction: Option<f32>) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    let full = rect;
    let rect = if theme::device() { rect.shrink(4.0) } else { rect };
    if theme::device() {
        crate::kit::well(painter, full);
    } else {
        painter.rect_filled(rect, theme::R_CONTROL, theme::HOVER());
    }
    match fraction {
        Some(f) => {
            let shown = theme::glide(ui.ctx(), egui::Id::unique("play-progress"), f, 0.3);
            painter.rect_filled(rect.with_max_x(rect.left() + rect.width() * shown), theme::R_CONTROL, theme::ACCENT().gamma_multiply(0.85));
        }
        None => {
            let t = (ui.input(|i| i.time) as f32 * 0.9).fract();
            let band = rect.width() * 0.35;
            let x = rect.left() - band + (rect.width() + band) * t;
            let shimmer = Rect::from_min_max(pos2(x.max(rect.left()), rect.top()), pos2((x + band).min(rect.right()), rect.bottom()));
            painter.rect_filled(shimmer, theme::R_CONTROL, theme::ACCENT().gamma_multiply(0.35));
            ui.ctx().request_repaint();
        }
    }
    let text = match fraction {
        Some(f) => tf!("{label}  {} %", (f * 100.0).round() as u32; label = label),
        None => label.to_string(),
    };
    painter.text(rect.center(), Align2::CENTER_CENTER, text, theme::bold(15.0), theme::TEXT());
}

fn badge(painter: &egui::Painter, at: egui::Pos2, text: &str) {
    let galley = painter.layout_no_wrap(text.into(), theme::bold(11.5), theme::MUTED());
    let pill = Rect::from_min_size(at, galley.size() + vec2(16.0, 8.0));
    painter.rect_filled(pill, pill.height() / 2.0, theme::HOVER());
    painter.galley(pill.min + vec2(8.0, 4.0), galley, theme::MUTED());
}

fn count(n: u64) -> String {
    match n {
        1_000_000.. => format!("{} Mio.", format!("{:.1}", n as f64 / 1e6).replace('.', ",")),
        1_000.. => format!("{} Tsd.", n / 1000),
        _ => n.to_string(),
    }
}

fn head(ui: &mut Ui, title: &str, sub: &str, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(theme::pixel(28.0)));
            ui.label(muted(sub));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), actions);
    });
    ui.add_space(14.0);
}

fn empty(ui: &mut Ui, title: &str, text: &str, action: Option<&str>) -> bool {
    let mut clicked = false;
    ui.add_space((ui.available_height() * 0.16).max(12.0));
    ui.vertical_centered(|ui| {
        let px = 4.0;
        let (rect, _) = ui.allocate_exact_size(vec2(16.0 * px, 16.0 * px), Sense::hover());
        theme::cookie(ui.painter(), rect.min, px);
        ui.add_space(16.0);
        ui.label(RichText::new(title).font(theme::pixel(22.0)));
        ui.add_space(2.0);
        ui.label(muted(text));
        if let Some(action) = action {
            ui.add_space(14.0);
            clicked = button(ui, action, vec2(0.0, 38.0), true).clicked();
        }
    });
    clicked
}

fn skeleton(ui: &mut Ui) {
    let pulse = if theme::motion(1.0) == 0.0 { 0.5 } else { (ui.input(|i| i.time) as f32 * 3.0).sin() * 0.5 + 0.5 };
    let shade = theme::CARD().lerp_to_gamma(theme::HOVER(), pulse);
    for n in 0..6 {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 72.0), Sense::hover());
        let painter = ui.painter();
        theme::slab(painter, rect, theme::CARD());
        painter.rect_filled(Rect::from_min_size(rect.min + vec2(12.0, 12.0), vec2(48.0, 48.0)), theme::R_CONTROL, shade);
        let width = rect.width() * [0.32, 0.24, 0.4, 0.28, 0.36, 0.22][n];
        painter.rect_filled(Rect::from_min_size(rect.min + vec2(74.0, 18.0), vec2(width, 12.0)), 6.0, shade);
        painter.rect_filled(Rect::from_min_size(rect.min + vec2(74.0, 40.0), vec2(width * 1.6, 10.0)), 5.0, shade);
        ui.add_space(4.0);
    }
    ui.ctx().request_repaint();
}

impl App {
    pub fn page_ui(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Home => self.home(ui),
            Page::Instances => self.instances_page(ui),
            Page::Mods => self.mods(ui),
            Page::Discover => self.discover(ui),
            Page::Worlds => self.worlds(ui),
            Page::Screenshots => self.screenshots(ui),
            Page::Skin => self.account_page(ui),
            Page::Console => self.console_page(ui),
            Page::Settings => self.settings_page(ui),
        }
    }

    pub fn instance_picker(&mut self, ui: &mut Ui, width: f32) {
        let current = self.selected().map(|i| (i.id.clone(), i.name.clone()));
        let (mut id, name) = current.unwrap_or_default();
        let before = id.clone();
        egui::ComboBox::from_id_salt("instance").width(width).selected_text(name).show_ui(ui, |ui| {
            for i in &self.instances {
                ui.selectable_value(&mut id, i.id.clone(), format!("{} ({})", i.name, i.label()));
            }
        });
        if id != before {
            self.settings.selected = id;
            self.save_settings();
        }
    }

    fn home(&mut self, ui: &mut Ui) {
        if self.pinged.is_none_or(|t| t.elapsed().as_secs() > 30) {
            self.refresh_server();
        }
        let Some(instance) = self.selected().cloned() else {
            if empty(ui, tr("Noch keine Instanz"), tr("Leg eine an und du bist in Sekunden im Spiel."), Some(tr("Neue Instanz"))) {
                self.editor = Some(Instance::default());
            }
            if button(ui, tr("Instanz anlegen"), vec2(0.0, 36.0), true).clicked() {
                self.page = Page::Instances;
                self.editor = Some(Instance::default());
            }
            return;
        };
        let height = (ui.available_height() - 196.0).clamp(260.0, 320.0);
        let (hero, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let painter = ui.painter_at(hero);
        let mods = content::list(&instance.dir().join("mods"), &[".jar"]).iter().filter(|m| m.enabled).count();
        let mut chips = vec![(instance.label(), false), (tf!("{mods} Mods"; mods = mods), false)];
        if self.settings.client_mod && crate::client_mod::supported(&instance) {
            chips.push((tr("Kecks-Mod").into(), true));
        }
        let ram = if instance.ram_mb > 0 { instance.ram_mb } else { self.settings.ram_mb };
        chips.push((format!("{} GB RAM", ram / 1024), false));
        let played = match instance.last_played {
            0 => tr("Noch nie gespielt").to_string(),
            t => tf!("Zuletzt gespielt {}", ago(crate::auth::now().saturating_sub(t))),
        };
        let shot = if self.settings.hero_shots { content::list(&instance.dir().join("screenshots"), &[".png"]).pop() } else { None };
        let texture = shot.and_then(|s| self.images.get(ui.ctx(), &s.path.to_string_lossy(), 1600));
        let (left, top_block, art) = match &texture {
            Some(tex) => {
                let [w, h] = tex.resolution().map(|v| v as f32);
                let ratio = (hero.width() / hero.height()) / (w / h);
                let crop = if ratio > 1.0 { vec2(1.0, 1.0 / ratio) } else { vec2(ratio, 1.0) };
                let uv = Rect::from_center_size(pos2(0.5, 0.5), crop);
                painter.add(egui::epaint::RectShape::filled(hero, theme::R_CARD, Color32::WHITE).with_texture(tex.id(), uv));
                let mut mesh = egui::Mesh::default();
                let scrim = hero.with_max_x(hero.left() + hero.width() * 0.75);
                for (pos, alpha) in [(scrim.left_top(), 220), (scrim.right_top(), 0), (scrim.right_bottom(), 0), (scrim.left_bottom(), 220)] {
                    mesh.colored_vertex(pos, Color32::from_black_alpha(alpha));
                }
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                painter.add(mesh);
                (hero.left() + 40.0, hero.center().y, None)
            }
            None => {
                painter.rect_filled(hero, theme::R_CARD, if theme::device() { theme::RAIL() } else { theme::CARD() });
                let px = (hero.height() * 0.62 / 16.0).min(hero.width() * 0.4 / 23.0).floor();
                let art = pos2(hero.right() - 23.0 * px - 40.0, hero.center().y - 8.0 * px);
                let eaten = self.cookie_progress(ui);
                theme::cookie_eaten(&painter, art, px, eaten);
                theme::crumbs(&painter, art, px);
                (hero.left() + 44.0, hero.center().y, Some((art, px)))
            }
        };
        if theme::device() {
            crate::kit::bezel(&painter, hero);
        }
        let max_text = art.map_or(hero.width() * 0.6, |(a, _)| a.x - left - 40.0);
        let (ink, soft) = if texture.is_some() { (Color32::from_rgb(0xf5, 0xea, 0xdb), Color32::from_rgb(0xd6, 0xc4, 0xb2)) } else { (theme::TEXT(), theme::MUTED()) };
        let title = painter.layout(instance.name.clone(), theme::pixel(48.0), ink, max_text);
        let block = title.size().y + 172.0;
        let mut y = top_block - block / 2.0;
        painter.text(pos2(left, y), Align2::LEFT_TOP, tr("Ausgewählte Instanz"), theme::font(13.0), soft);
        y += 22.0;
        let title_h = title.size().y;
        painter.galley(pos2(left, y), title, ink);
        y += title_h + 16.0;
        let play = Rect::from_min_size(pos2(left, y), vec2(280.0, 64.0));
        y += 64.0 + 18.0;
        let mut x = left;
        for (text, accent) in &chips {
            let galley = painter.layout_no_wrap(text.clone(), theme::bold(12.5), if *accent { theme::ACCENT() } else { theme::TEXT() });
            let pill = Rect::from_min_size(pos2(x, y), galley.size() + vec2(20.0, 10.0));
            if pill.right() > left + max_text {
                break;
            }
            painter.rect_filled(pill, pill.height() / 2.0, if *accent { theme::ACCENT().gamma_multiply(0.14) } else { theme::HOVER() });
            painter.galley(pill.min + vec2(10.0, 5.0), galley, theme::TEXT());
            x = pill.right() + 6.0;
        }
        if x + 12.0 + 160.0 < left + max_text {
            painter.text(pos2(x + 6.0, y + 13.0), Align2::LEFT_CENTER, &played, theme::font(13.0), soft);
        }
        let mut overlay = ui.new_child(egui::UiBuilder::new().max_rect(play.expand2(vec2(220.0, 0.0)).with_min_x(play.left())));
        overlay.horizontal(|ui| {
            if self.running {
                if button(ui, tr("Beenden"), play.size(), false).clicked() {
                    self.stop_game();
                }
            } else if self.busy {
                let (label, done, total) = self.progress.get();
                play_progress(ui, play.size(), &label, (total > 0).then(|| done as f32 / total as f32));
            } else {
                if play_button(ui, play.size()).clicked() {
                    self.burst = Some((ui.input(|i| i.time), 14.5, 6.0));
                    self.play(false);
                }
            }
        });
        if let (Some((art, px)), Some((start, bx, by))) = (art, self.burst) {
            let age = (ui.input(|i| i.time) - start) as f32;
            if age > 0.9 || theme::motion(1.0) == 0.0 {
                self.burst = None;
            } else {
                crumb_burst(&painter, art + vec2(bx * px, by * px), px, age);
                ui.ctx().request_repaint();
            }
        }

        ui.add_space(20.0);
        let server_width = 320.0;
        ui.horizontal_top(|ui| {
            if self.settings.home_skin {
                let (stage, _) = ui.allocate_exact_size(vec2(150.0, 204.0), Sense::hover());
                let anim = self.settings.skin_anim.clone();
                if self.skin_stage(ui, stage, &anim, false).on_hover_text(tr("Konto & Skin")).clicked() {
                    self.page = Page::Skin;
                }
                ui.add_space(14.0);
            }
            let library = ui.available_width() - server_width - 18.0 - 2.0 * ui.spacing().item_spacing.x;
            ui.allocate_ui_with_layout(vec2(library, 156.0), Layout::top_down(Align::Min), |ui| self.library(ui));
            ui.add_space(18.0);
            ui.allocate_ui_with_layout(vec2(server_width, 156.0), Layout::top_down(Align::Min), |ui| self.server_card(ui));
        });
    }

    fn cookie_progress(&mut self, ui: &Ui) -> f32 {
        let Some(since) = self.launching.filter(|_| self.busy || self.running) else {
            self.launching = None;
            self.eaten = 0.0;
            self.bites = 0;
            return theme::glide(ui.ctx(), egui::Id::unique("cookie-eaten"), 0.0, 0.5);
        };
        let target = if self.busy {
            let (_, done, total) = self.progress.get();
            let share = if total > 0 { done as f32 / total as f32 } else { 1.0 - (-since.elapsed().as_secs_f32() / 6.0).exp() };
            0.1 + 0.45 * share
        } else if self.ready.lock().unwrap().is_some() {
            1.0
        } else {
            0.55 + 0.4 * (1.0 - (-since.elapsed().as_secs_f32() / 12.0).exp())
        };
        self.eaten = self.eaten.max(target);
        let shown = theme::glide(ui.ctx(), egui::Id::unique("cookie-eaten"), self.eaten, 0.35);
        let bites = (shown * theme::BITES.len() as f32).ceil() as usize;
        if bites > self.bites {
            self.bites = bites;
            let (bx, by, _) = theme::BITES[bites.min(theme::BITES.len()) - 1];
            self.burst = Some((ui.input(|i| i.time), bx, by));
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        shown
    }

    fn library(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Deine Instanzen")).font(theme::bold(16.0)));
            right(ui, |ui| {
                if ui.link(muted(tr("Alle verwalten"))).clicked() {
                    self.page = Page::Instances;
                }
            });
        });
        ui.add_space(4.0);
        let selected = self.selected().map(|i| i.id.clone());
        egui::ScrollArea::horizontal().id_salt("library").show(ui, |ui| {
            ui.horizontal(|ui| {
                for instance in self.instances.clone() {
                    let (slot, resp) = ui.allocate_exact_size(vec2(200.0, 112.0), Sense::click());
                    let active = selected.as_ref() == Some(&instance.id);
                    let hot = theme::fade(ui.ctx(), resp.id.with("hot"), resp.hovered() || resp.has_focus(), 0.15);
                    let lift = theme::fade(ui.ctx(), resp.id.with("active"), active, 0.2);
                    let rect = Rect::from_center_size(slot.center() - vec2(0.0, 2.0 * hot), slot.size() * theme::press_scale(ui, &resp));
                    let painter = ui.painter();
                    theme::slab(painter, rect, theme::CARD().lerp_to_gamma(theme::HOVER(), hot));
                    if lift > 0.0 {
                        painter.rect_stroke(rect, theme::R_CARD, egui::Stroke::new(2.0, theme::ACCENT().gamma_multiply(lift)), egui::StrokeKind::Inside);
                    }
                    badge(painter, rect.min + vec2(14.0, 14.0), instance.loader.name());
                    let name = painter.layout(instance.name.clone(), theme::bold(15.0), theme::TEXT(), rect.width() - 28.0);
                    painter.galley(pos2(rect.left() + 14.0, rect.bottom() - 34.0 - name.size().y), name, theme::TEXT());
                    painter.text(pos2(rect.left() + 14.0, rect.bottom() - 14.0), Align2::LEFT_BOTTOM, format!("Minecraft {}", instance.version), theme::font(12.5), theme::MUTED());
                    let resp = resp.on_hover_text(tr("Doppelklick startet")).on_hover_cursor(egui::CursorIcon::PointingHand);
                    if resp.clicked() || resp.double_clicked() {
                        self.settings.selected = instance.id.clone();
                        self.save_settings();
                    }
                    if resp.double_clicked() && !self.running {
                        self.play(false);
                    }
                }
                let (slot, resp) = ui.allocate_exact_size(vec2(112.0, 112.0), Sense::click());
                let rect = Rect::from_center_size(slot.center(), slot.size() * theme::press_scale(ui, &resp));
                let hot = resp.hovered();
                ui.painter().rect_stroke(rect, theme::R_CARD, egui::Stroke::new(1.5, if hot { theme::ACCENT() } else { theme::LINE() }), egui::StrokeKind::Inside);
                ui.painter().text(rect.center() - vec2(0.0, 10.0), Align2::CENTER_CENTER, "+", theme::font(30.0), if hot { theme::ACCENT() } else { theme::MUTED() });
                ui.painter().text(rect.center() + vec2(0.0, 20.0), Align2::CENTER_CENTER, tr("Neu"), theme::bold(13.0), if hot { theme::TEXT() } else { theme::MUTED() });
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.editor = Some(Instance::default());
                }
            });
        });
    }

    fn server_card(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Server")).font(theme::bold(16.0)));
            right(ui, |ui| {
                if ui.link(muted(tr("Ändern"))).clicked() {
                    self.page = Page::Settings;
                    self.section = crate::settings_ui::Section::General;
                }
            });
        });
        ui.add_space(4.0);
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(78.0);
            ui.label(RichText::new(&self.settings.server).font(theme::bold(16.0)));
            let (color, text, ping) = match &self.server {
                Some(Ok(s)) => (theme::OK(), tf!("{} von {} online", s.online, s.max), format!("{} ms", s.millis)),
                Some(Err(_)) => (theme::DANGER(), tr("Nicht erreichbar").to_string(), String::new()),
                None => (theme::MUTED(), tr("Wird geprüft").to_string(), String::new()),
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(text).color(color));
                right(ui, |ui| {
                    ui.label(muted(ping));
                });
            });
            ui.add_space(2.0);
            ui.add_enabled_ui(!self.busy && !self.running, |ui| {
                if button(ui, tr("Beitreten"), vec2(ui.available_width(), 32.0), false).clicked() {
                    self.play(true);
                }
            });
        });
    }

    fn instances_page(&mut self, ui: &mut Ui) {
        let sub = tf!("{} Instanzen", self.instances.len());
        head(ui, tr("Instanzen"), &sub, |ui| {
            if button(ui, tr("Neue Instanz"), vec2(0.0, 34.0), true).clicked() {
                self.editor = Some(Instance::default());
            }
            if button(ui, tr(".mrpack importieren"), vec2(0.0, 34.0), false).clicked()
                && let Some(file) = rfd::FileDialog::new().add_filter(tr("Modrinth-Modpack"), &["mrpack"]).pick_file()
            {
                self.choose_pack(move |_| Ok(file), String::new());
            }
        });
        let selected = self.selected().map(|i| i.id.clone());
        let gap = 14.0;
        let columns = ((ui.available_width() + gap) / (280.0 + gap)).floor().max(1.0) as usize;
        let width = (ui.available_width() - 12.0 - gap * (columns - 1) as f32) / columns as f32;
        let instances = self.instances.clone();
        scroll().show(ui, |ui| {
            for chunk in instances.chunks(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for instance in chunk {
                        let active = selected.as_ref() == Some(&instance.id);
                        let frame = theme::card().stroke(egui::Stroke::new(2.0, if active { theme::ACCENT() } else { theme::CARD() }));
                        let pick_id = ui.scope_id().with(("pick", &instance.id));
                        let pick = ui.ctx().data(|d| d.get_temp::<Rect>(pick_id)).map(|r| ui.interact(r, pick_id, Sense::click()));
                        let card = frame.show(ui, |ui| ui.vertical(|ui| {
                            ui.set_width(width - 32.0);
                            ui.horizontal(|ui| {
                                egui::Frame::new().fill(theme::HOVER()).corner_radius(10).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
                                    ui.label(RichText::new(instance.loader.name()).font(theme::bold(11.5)).color(theme::MUTED()));
                                });
                            });
                            ui.add_space(6.0);
                            ui.add(egui::Label::new(RichText::new(&instance.name).font(theme::bold(17.0))).truncate());
                            let mods = content::list(&instance.dir().join("mods"), &[".jar"]).len();
                            let ram = if instance.ram_mb > 0 { format!(", {} GB RAM", instance.ram_mb / 1024) } else { String::new() };
                            ui.label(muted(tf!("Minecraft {}, {mods} Mods{ram}", instance.version; mods = mods, ram = ram)));
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.add_enabled_ui(!self.busy && !self.running, |ui| {
                                    if button(ui, tr("Spielen"), vec2(84.0, 30.0), true).clicked() {
                                        self.settings.selected = instance.id.clone();
                                        self.save_settings();
                                        self.play(false);
                                    }
                                });
                                right(ui, |ui| {
                                    ui.menu_button(tr("Mehr"), |ui| {
                                        if ui.button(tr("Bearbeiten")).clicked() {
                                            self.editor = Some(instance.clone());
                                        }
                                        if ui.button(tr("Ordner öffnen")).clicked() {
                                            store::open_dir(&instance.dir());
                                        }
                                        if ui.button(RichText::new(tr("Löschen")).color(theme::DANGER())).clicked() {
                                            self.confirm = Some(Confirm::DeleteInstance(instance.id.clone()));
                                        }
                                    });
                                });
                            });
                        }));
                        ui.ctx().data_mut(|d| d.insert_temp(pick_id, card.response.rect));
                        if !active && pick.is_some_and(|p| p.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()) {
                            self.settings.selected = instance.id.clone();
                            self.save_settings();
                        }
                    }
                });
                ui.add_space(gap);
            }
        });
    }

    fn mods(&mut self, ui: &mut Ui) {
        let Some(instance) = self.selected().cloned() else { return };
        let dir = instance.dir().join("mods");
        let mods = content::list(&dir, &[".jar"]);
        let active = mods.iter().filter(|m| m.enabled).count();
        let modded = instance.loader != Loader::Vanilla;
        let free = !self.busy && !self.running && modded;
        head(ui, tr("Mods"), &tf!("{} Mods, {active} aktiv", mods.len(); active = active), |ui| {
            ui.add_enabled_ui(modded, |ui| {
                if button(ui, tr("Mods suchen"), vec2(0.0, 34.0), !mods.is_empty()).clicked() {
                    self.page = Page::Discover;
                    self.kind = Kind::Mod;
                }
            });
            ui.add_enabled_ui(free, |ui| {
                if button(ui, tr("Alle aktualisieren"), vec2(0.0, 34.0), false).clicked() {
                    self.update_all(instance.clone());
                }
            });
            if button(ui, tr("Datei hinzufügen"), vec2(0.0, 34.0), false).clicked()
                && let Some(files) = rfd::FileDialog::new().add_filter(tr("Mod"), &["jar"]).pick_files()
            {
                for file in files {
                    let result = content::add_file(&file, &dir);
                    self.report(result);
                }
            }
            self.instance_picker(ui, 220.0);
        });
        if !modded {
            if empty(ui, tr("Vanilla bleibt vanilla"), tr("Stell die Instanz auf Fabric oder Quilt, dann laufen hier Mods."), Some(tr("Instanz bearbeiten"))) {
                self.editor = Some(instance.clone());
            }
            return;
        }
        if mods.is_empty() {
            if empty(ui, tr("Noch keine Mods"), tr("Fertige Pakete für Performance, PvP, Komfort und Optik findest du unter Entdecken."), Some(tr("Pakete ansehen"))) {
                self.page = Page::Discover;
                self.kind = Kind::Mod;
            }
            return;
        }
        if self.settings.check_updates && self.updates.0 != instance.id && !self.busy {
            self.check_updates(false);
        }
        if self.updates.0 == instance.id && self.updates.1 > 0 {
            let n = self.updates.1;
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if n == 1 { tr("1 Update verfügbar").to_string() } else { tf!("{n} Updates verfügbar"; n = n) }).font(theme::bold(15.0)).color(theme::ACCENT()));
                    right(ui, |ui| {
                        ui.add_enabled_ui(free, |ui| {
                            if button(ui, tr("Jetzt aktualisieren"), vec2(0.0, 32.0), true).clicked() {
                                self.update_all(instance.clone());
                            }
                        });
                    });
                });
            });
            ui.add_space(8.0);
        }
        scroll().show_rows(ui, 48.0, mods.len(), |ui, range| {
            for entry in &mods[range] {
                row(ui, |ui| {
                    let mut on = entry.enabled;
                    if ui.add_enabled(!self.running, egui::Checkbox::without_text(&mut on)).changed() {
                        let result = content::toggle(entry);
                        self.report(result);
                    }
                    ui.label(RichText::new(&entry.name).color(if entry.enabled { theme::TEXT() } else { theme::MUTED() }));
                    right(ui, |ui| {
                        if ui.add_enabled(!self.running, egui::Button::new(tr("Entfernen"))).clicked() {
                            self.confirm = Some(Confirm::DeleteFile(entry.path.clone()));
                        }
                        ui.label(muted(size_text(entry.size)));
                    });
                });
            }
        });
    }

    fn discover(&mut self, ui: &mut Ui) {
        let label = self.selected().map(Instance::label).unwrap_or_default();
        let mut again = self.searched.as_ref() != Some(&(self.kind, label, self.source));
        head(ui, tr("Entdecken"), tr("Mods, Shader und Modpacks von Modrinth und CurseForge"), |ui| {
            if self.kind != Kind::Modpack {
                self.instance_picker(ui, 220.0);
            }
        });
        ui.horizontal(|ui| {
            for (source, name) in [(Source::Modrinth, "Modrinth"), (Source::CurseForge, "CurseForge")] {
                if theme::chip(ui, name, self.source == source).clicked() && self.source != source {
                    self.source = source;
                    self.category = None;
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (kind, name) in Kind::ALL {
                if theme::chip(ui, tr(name), self.kind == kind).clicked() && self.kind != kind {
                    self.kind = kind;
                    again = true;
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let field = theme::field(
                ui,
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(if self.source == Source::Modrinth { tr("Auf Modrinth suchen und Enter drücken") } else { tr("Auf CurseForge suchen und Enter drücken") })
                    .desired_width(ui.available_width() - 160.0)
                    .margin(egui::Margin::symmetric(12, 8)),
            );
            again |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let before = self.sort;
            egui::ComboBox::from_id_salt("sort").width(140.0).selected_text(modrinth::SORTS.iter().find(|s| s.0 == self.sort).map_or("", |s| tr(s.1))).show_ui(ui, |ui| {
                for (id, name) in modrinth::SORTS {
                    ui.selectable_value(&mut self.sort, id, tr(name));
                }
            });
            again |= before != self.sort;
        });
        if self.kind == Kind::Mod && self.source == Source::Modrinth {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if theme::chip(ui, tr("Alle"), self.category.is_none()).clicked() && self.category.is_some() {
                    self.category = None;
                    again = true;
                }
                for (id, name) in modrinth::CATEGORIES {
                    if theme::chip(ui, tr(name), self.category == Some(id)).clicked() {
                        self.category = if self.category == Some(id) { None } else { Some(id) };
                        again = true;
                    }
                }
            });
        }
        if self.source == Source::CurseForge && !curseforge::has_key() {
            ui.add_space(8.0);
            self.cf_key_card(ui);
            return;
        }
        if again {
            self.search();
        }
        ui.add_space(4.0);
        if self.searching {
            skeleton(ui);
            return;
        }
        if let Some(error) = self.search_error.clone() {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(if self.source == Source::Modrinth { tr("Modrinth antwortet gerade nicht") } else { tr("CurseForge antwortet gerade nicht") }).font(theme::bold(15.0)));
                ui.label(muted(error));
                ui.add_space(8.0);
                if button(ui, tr("Erneut versuchen"), vec2(150.0, 32.0), true).clicked() {
                    self.search();
                }
            });
            return;
        }
        if self.hits.is_empty() {
            let text = if self.query.trim().is_empty() { tr("Hier ist noch nichts.").to_string() } else { tf!("Keine Treffer für „{}“.", self.query.trim()) };
            ui.add_space(24.0);
            ui.vertical_centered(|ui| ui.label(muted(text)));
            return;
        }
        scroll().show(ui, |ui| {
            for hit in self.hits.clone() {
                row(ui, |ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
                    ui.painter().rect_filled(rect, 8.0, theme::HOVER());
                    if ui.is_rect_visible(rect)
                        && let Some(tex) = hit.icon_url.as_deref().filter(|u| u.starts_with("https://")).and_then(|u| self.images.get(ui.ctx(), u, 96))
                    {
                        egui::Image::new((tex.id(), rect.size())).corner_radius(8.0).paint_at(ui, rect);
                    }
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 130.0).max(100.0));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&hit.title).font(theme::bold(15.0)));
                            ui.label(muted(tf!("von {}, {} Downloads", hit.author, count(hit.downloads))));
                        });
                        ui.add(egui::Label::new(muted(&hit.description)).truncate());
                    });
                    right(ui, |ui| {
                        if self.installed.contains(&hit.project_id) {
                            ui.add_sized(vec2(100.0, 32.0), egui::Label::new(RichText::new(tr("Installiert")).color(theme::OK())));
                            return;
                        }
                        let label = if self.kind == Kind::Modpack { tr("Auswählen") } else { tr("Installieren") };
                        ui.add_enabled_ui(!self.busy && !self.running, |ui| {
                            if button(ui, label, vec2(100.0, 32.0), false).clicked() {
                                self.install(&hit);
                            }
                        });
                    });
                });
            }
        });
    }

    fn worlds(&mut self, ui: &mut Ui) {
        let Some(instance) = self.selected().cloned() else { return };
        let saves = instance.dir().join("saves");
        let backups = ROOT.join("backups").join(&instance.id);
        let worlds = content::list(&saves, &[]);
        let mut saved: Vec<Entry> = content::list(&backups, &[".zip"]);
        saved.reverse();
        let free = !self.busy && !self.running;
        head(ui, tr("Welten"), &tf!("{} Welten, {} Sicherungen", worlds.len(), saved.len()), |ui| {
            if button(ui, tr("Ordner öffnen"), vec2(0.0, 34.0), false).clicked() {
                store::open_dir(&saves);
            }
            self.instance_picker(ui, 220.0);
        });
        if worlds.is_empty() && saved.is_empty() {
            if empty(ui, tr("Noch keine Welten"), tr("Erstell im Spiel eine Welt, dann kannst du sie hier sichern."), Some(tr("Spielen"))) && free {
                self.play(false);
            }
            return;
        }
        scroll().show(ui, |ui| {
            for world in &worlds {
                row(ui, |ui| {
                    ui.label(RichText::new(&world.name).font(theme::bold(15.0)));
                    right(ui, |ui| {
                        if ui.add_enabled(free, egui::Button::new(tr("Löschen"))).clicked() {
                            self.confirm = Some(Confirm::DeleteFile(world.path.clone()));
                        }
                        if ui.add_enabled(free, egui::Button::new(tr("Sichern"))).clicked() {
                            let (id, world) = (instance.id.clone(), world.clone());
                            self.task(
                                move |p| {
                                    p.set(tr("Welt sichern"), 0, 0);
                                    content::backup_world(&id, &world)
                                },
                                |app, _| app.info(tr("Welt gesichert")),
                            );
                        }
                    });
                });
            }
            if !saved.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new(tr("Sicherungen")).font(theme::bold(16.0)));
            }
            for backup in &saved {
                row(ui, |ui| {
                    ui.label(backup.name.trim_end_matches(".zip").rsplit_once("__").map_or(backup.name.as_str(), |s| s.0));
                    right(ui, |ui| {
                        if ui.button(tr("Löschen")).clicked() {
                            self.confirm = Some(Confirm::DeleteFile(backup.path.clone()));
                        }
                        if ui.add_enabled(free, egui::Button::new(tr("Wiederherstellen"))).clicked() {
                            let (file, saves) = (backup.path.clone(), saves.clone());
                            self.task(
                                move |p| {
                                    p.set(tr("Welt wiederherstellen"), 0, 0);
                                    content::restore_world(&file, &saves)
                                },
                                |app, name| app.info(tf!("Wiederhergestellt als {name}"; name = name)),
                            );
                        }
                        ui.label(muted(size_text(backup.size)));
                    });
                });
            }
        });
    }

    fn screenshots(&mut self, ui: &mut Ui) {
        let Some(instance) = self.selected().cloned() else { return };
        let dir = instance.dir().join("screenshots");
        let mut shots = content::list(&dir, &[".png"]);
        shots.reverse();
        head(ui, tr("Screenshots"), &tf!("{} Bilder", shots.len()), |ui| {
            if button(ui, tr("Ordner öffnen"), vec2(0.0, 34.0), false).clicked() {
                store::open_dir(&dir);
            }
            self.instance_picker(ui, 220.0);
        });
        if shots.is_empty() {
            empty(ui, tr("Noch keine Screenshots"), tr("Drück im Spiel F2, dann landen die Bilder hier."), None);
            return;
        }
        let columns = (ui.available_width() / 270.0).floor().max(1.0) as usize;
        let width = (ui.available_width() - 16.0 - 10.0 * (columns - 1) as f32) / columns as f32;
        let height = width * 9.0 / 16.0;
        scroll().show_rows(ui, height, shots.len().div_ceil(columns), |ui, range| {
            for line in range {
                ui.horizontal(|ui| {
                    for shot in shots.iter().skip(line * columns).take(columns) {
                        let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
                        theme::slab(ui.painter(), rect, theme::CARD());
                        if let Some(tex) = self.images.get(ui.ctx(), &shot.path.to_string_lossy(), 480) {
                            egui::Image::new((tex.id(), rect.size())).corner_radius(theme::R_CARD).paint_at(ui, rect);
                        }
                        let resp = resp.on_hover_text(tf!("{}\nKlick öffnet, Rechtsklick löscht", shot.name));
                        if resp.clicked() {
                            store::open(&shot.path.to_string_lossy());
                        }
                        if resp.secondary_clicked() {
                            self.confirm = Some(Confirm::DeleteFile(shot.path.clone()));
                        }
                    }
                });
            }
        });
    }

    fn account_page(&mut self, ui: &mut Ui) {
        if let Some((code, url)) = self.login.clone() {
            theme::card().show(ui, |ui| {
                if code.is_empty() {
                    ui.label(tr("Hole Anmeldecode"));
                } else {
                    ui.label(tr("Gib diesen Code auf der Microsoft-Seite ein (er liegt schon in der Zwischenablage):"));
                    ui.label(RichText::new(code).font(theme::bold(36.0)).color(theme::ACCENT()));
                    ui.hyperlink(url);
                }
                if ui.button(tr("Abbrechen")).clicked() {
                    self.login_generation.fetch_add(1, Ordering::SeqCst);
                    self.login = None;
                }
            });
            return;
        }
        let account = self.account.clone();
        if account.is_some() && !self.skin_requested {
            self.load_skin();
        }
        ui.horizontal_top(|ui| {
            theme::card().show(ui, |ui| {
                ui.set_width(300.0);
                let (rect, _) = ui.allocate_exact_size(vec2(300.0, 400.0), Sense::hover());
                let anim = self.settings.skin_anim.clone();
                self.skin_stage(ui, rect.shrink2(vec2(20.0, 16.0)), &anim, true);
                ui.label(muted(tr("Ziehen zum Drehen")));
            });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                let Some(account) = &account else {
                    ui.label(RichText::new(tr("Noch nicht angemeldet")).font(theme::pixel(26.0)));
                    ui.label(muted(tr("Du brauchst ein Microsoft-Konto mit Minecraft: Java Edition. Das Passwort sieht nur Microsoft.")));
                    ui.add_space(12.0);
                    if button(ui, tr("Mit Microsoft anmelden"), vec2(220.0, 38.0), true).clicked() {
                        self.start_login();
                    }
                    ui.add_space(22.0);
                    self.anim_picker(ui);
                    return;
                };
                ui.label(RichText::new(&account.name).font(theme::bold(26.0)));
                ui.label(muted(tr("Microsoft-Konto")));
                ui.add_space(12.0);
                ui.checkbox(&mut self.slim, tr("Schmale Arme"));
                ui.add_enabled_ui(!self.busy, |ui| {
                    if button(ui, tr("Skin hochladen"), vec2(180.0, 34.0), true).clicked()
                        && let Some(file) = rfd::FileDialog::new().add_filter(tr("Skin"), &["png"]).pick_file()
                    {
                        self.change_skin(Some(file));
                    }
                    if button(ui, tr("Standard-Skin"), vec2(180.0, 34.0), false).clicked() {
                        self.change_skin(None);
                    }
                });
                ui.add_space(22.0);
                self.anim_picker(ui);
                ui.add_space(22.0);
                if ui.button(tr("Abmelden")).clicked() {
                    crate::auth::logout();
                    crate::app::forget_skin();
                    self.account = None;
                    self.skin = std::sync::Arc::new(crate::skin3d::Skin::keks());
                    self.skin_requested = false;
                }
            });
        });
    }

    fn anim_picker(&mut self, ui: &mut Ui) {
        ui.label(RichText::new(tr("Animation")).font(theme::bold(15.0)));
        ui.add_space(6.0);
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            for id in std::iter::once("mix").chain(crate::skin3d::ANIMS.iter().map(|a| a.0)) {
                if theme::chip(ui, crate::skin3d::label(id), self.settings.skin_anim == id).clicked() {
                    picked = Some(id);
                }
            }
        });
        if let Some(id) = picked {
            self.settings.skin_anim = id.into();
            self.save_settings();
        }
        ui.add_space(8.0);
        let changed = ui
            .horizontal(|ui| {
                let changed = theme::switch(ui, &mut self.settings.home_skin, tr("Auf der Startseite zeigen")).changed();
                ui.add_space(6.0);
                ui.label(egui::RichText::new(tr("Auf der Startseite zeigen")).color(theme::TEXT()));
                changed
            })
            .inner;
        if changed {
            self.save_settings();
        }
    }

    fn skin_stage(&mut self, ui: &mut Ui, rect: Rect, anim: &str, drag: bool) -> egui::Response {
        let id = egui::Id::unique(("skin-stage", drag));
        let response = ui.interact(rect, id, if drag { Sense::click_and_drag() } else { Sense::click() });
        let now = ui.input(|i| i.time);
        let moving = theme::motion(1.0) > 0.0;
        let t = if moving { now } else { 0.0 };
        let mut yaw: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(-0.45);
        if drag && response.dragged() {
            yaw += response.drag_delta().x * 0.012;
            ui.data_mut(|d| d.insert_temp(id, yaw));
        }
        let sway = if drag || !moving { 0.0 } else { (now * 0.35).sin() as f32 * 0.25 };
        let (pose, _) = crate::skin3d::current(anim, t, 0.0);
        let hot = theme::fade(ui.ctx(), id.with("hot"), response.hovered(), 0.15);
        if !drag && hot > 0.0 {
            ui.painter().rect_filled(rect, theme::R_CARD, theme::HOVER().gamma_multiply(hot * 0.6));
        }
        self.skin.draw(ui.painter(), rect, &pose, yaw + sway, 1.0);
        if moving && ui.is_rect_visible(rect) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(30));
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(if drag { egui::CursorIcon::Grab } else { egui::CursorIcon::PointingHand });
        }
        response
    }

    fn console_page(&mut self, ui: &mut Ui) {
        let lines: Vec<String> = self.console.lock().unwrap().iter().cloned().collect();
        let crashes = self.selected().map(|i| i.dir().join("crash-reports"));
        let sub = match (self.running, lines.len()) {
            (true, _) => tr("Minecraft läuft").to_string(),
            (false, 0) => tr("Live-Ausgabe von Minecraft").to_string(),
            (false, n) => tf!("{n} Zeilen vom letzten Start"; n = n),
        };
        head(ui, tr("Konsole"), &sub, |ui| {
            if !lines.is_empty() {
                if button(ui, tr("Kopieren"), vec2(0.0, 34.0), false).clicked() {
                    ui.ctx().copy_text(lines.join("\n"));
                }
                if button(ui, tr("Leeren"), vec2(0.0, 34.0), false).clicked() {
                    self.console.lock().unwrap().clear();
                }
            }
            if let Some(dir) = crashes.filter(|d| d.is_dir())
                && button(ui, tr("Absturzberichte"), vec2(0.0, 34.0), false).clicked()
            {
                store::open_dir(&dir);
            }
        });
        if lines.is_empty() {
            empty(ui, tr("Noch still hier"), tr("Sobald Minecraft startet, siehst du hier live, was passiert."), None);
            return;
        }
        let height = ui.text_style_height(&egui::TextStyle::Monospace);
        egui::ScrollArea::both().auto_shrink(false).stick_to_bottom(true).show_rows(ui, height, lines.len(), |ui, range| {
            for line in &lines[range] {
                let color = if line.contains("ERROR") || line.contains("Exception") {
                    theme::DANGER()
                } else if line.contains("WARN") {
                    theme::ACCENT()
                } else {
                    theme::MUTED()
                };
                ui.add(egui::Label::new(RichText::new(line).monospace().color(color)).extend());
            }
        });
    }

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(mut pick) = self.pack_pick.take() {
            let mut choice = None;
            let modal = egui::Modal::new(egui::Id::unique("pack-pick")).show(ctx, |ui| {
                ui.set_width(520.0);
                ui.label(RichText::new(&pick.name).font(theme::bold(18.0)));
                let on = pick.files.iter().filter(|f| f.1).count();
                ui.horizontal(|ui| {
                    ui.label(muted(tf!("{on} von {} Dateien", pick.files.len(); on = on)));
                    right(ui, |ui| {
                        let all = on == pick.files.len();
                        if ui.link(muted(if all { tr("Keine") } else { tr("Alle") })).clicked() {
                            pick.files.iter_mut().for_each(|f| f.1 = !all);
                        }
                    });
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for (path, keep) in &mut pick.files {
                        let (folder, file) = path.rsplit_once('/').unwrap_or(("", path));
                        ui.horizontal(|ui| {
                            ui.checkbox(keep, file.trim_end_matches(".jar"));
                            right(ui, |ui| {
                                ui.label(muted(folder));
                            });
                        });
                    }
                });
                ui.add_space(8.0);
                ui.label(muted(tr("Abgewählte Dateien werden nicht geladen. Fehlt eine Abhängigkeit, startet das Pack eventuell nicht.")));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if button(ui, tr("Instanz anlegen"), vec2(150.0, 34.0), true).clicked() {
                        choice = Some(true);
                    }
                    if button(ui, tr("Abbrechen"), vec2(100.0, 34.0), false).clicked() {
                        choice = Some(false);
                    }
                });
            });
            match choice {
                Some(true) => self.import_pack(pick),
                None if !modal.should_close() => self.pack_pick = Some(pick),
                _ => {}
            }
        }
        if let Some(mut draft) = self.editor.take() {
            let mut keep = true;
            let modal = egui::Modal::new(egui::Id::unique("editor")).show(ctx, |ui| {
                ui.set_width(380.0);
                let new = draft.id.is_empty();
                ui.label(RichText::new(if new { tr("Neue Instanz") } else { tr("Instanz bearbeiten") }).font(theme::bold(18.0)));
                ui.label(muted("Name"));
                theme::field(ui, egui::TextEdit::singleline(&mut draft.name).desired_width(f32::INFINITY).char_limit(60));
                ui.label(muted(tr("Minecraft-Version")));
                let before = (draft.version.clone(), draft.loader);
                if draft.version.is_empty() {
                    draft.version = self.versions.iter().find(|v| v.release).map(|v| v.id.clone()).unwrap_or_default();
                }
                egui::ComboBox::from_id_salt("version").width(360.0).selected_text(&draft.version).show_ui(ui, |ui| {
                    for v in self.versions.iter().filter(|v| v.release || self.settings.snapshots) {
                        ui.selectable_value(&mut draft.version, v.id.clone(), &v.id);
                    }
                });
                if self.versions_error && ui.button(tr("Versionsliste neu laden")).clicked() {
                    self.load_versions();
                }
                ui.label(muted(tr("Mod-Loader")));
                ui.horizontal(|ui| {
                    for loader in Loader::ALL {
                        ui.selectable_value(&mut draft.loader, loader, loader.name());
                    }
                });
                if before != (draft.version.clone(), draft.loader) {
                    draft.loader_version.clear();
                }
                let mut own = draft.ram_mb > 0;
                if ui.checkbox(&mut own, tr("Eigener Arbeitsspeicher")).changed() {
                    draft.ram_mb = if own { self.settings.ram_mb } else { 0 };
                }
                if own {
                    ui.add(egui::Slider::new(&mut draft.ram_mb, 1024..=16384).step_by(512.0).suffix(" MB"));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let valid = !draft.name.trim().is_empty() && !draft.version.is_empty();
                    ui.add_enabled_ui(valid, |ui| {
                        if button(ui, tr("Speichern"), vec2(120.0, 34.0), true).clicked() {
                            keep = false;
                            let mut saved = draft.clone();
                            if new {
                                saved.id = store::new_id(&saved.name, &self.instances);
                                self.settings.selected = saved.id.clone();
                                self.save_settings();
                                self.instances.push(saved);
                            } else if let Some(slot) = self.instances.iter_mut().find(|i| i.id == saved.id) {
                                *slot = saved;
                            }
                            self.save_instances();
                        }
                    });
                    if button(ui, tr("Abbrechen"), vec2(100.0, 34.0), false).clicked() {
                        keep = false;
                    }
                });
            });
            if keep && !modal.should_close() {
                self.editor = Some(draft);
            }
        }
        if let Some(confirm) = self.confirm.take() {
            let what = match &confirm {
                Confirm::DeleteInstance(id) => self.instances.iter().find(|i| &i.id == id).map(|i| tf!("Instanz „{}“ mit Welten und Mods", i.name)).unwrap_or_default(),
                Confirm::DeleteFile(path) => format!("„{}“", path.file_name().unwrap_or_default().to_string_lossy()),
            };
            let mut choice = None;
            let modal = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
                ui.set_width(380.0);
                ui.label(RichText::new(tr("In den Papierkorb verschieben?")).font(theme::bold(18.0)));
                ui.label(what);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if button(ui, tr("Verschieben"), vec2(120.0, 34.0), true).clicked() {
                        choice = Some(true);
                    }
                    if button(ui, tr("Abbrechen"), vec2(100.0, 34.0), false).clicked() {
                        choice = Some(false);
                    }
                });
            });
            match choice {
                Some(true) => self.delete_confirmed(confirm),
                None if !modal.should_close() => self.confirm = Some(confirm),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_read_short() {
        assert_eq!(super::count(303_308_589), "303,3 Mio.");
        assert_eq!(super::count(4_200), "4 Tsd.");
        assert_eq!(super::count(12), "12");
        assert_eq!(super::ago(30), "gerade eben");
        assert_eq!(super::ago(7200), "vor 2 Std.");
    }
}
