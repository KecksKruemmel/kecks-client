use crate::app::App;
use crate::client_mod;
use crate::pages::{muted, scroll};
use crate::store::{self, ROOT, Settings};
use crate::theme;
use eframe::egui::{self, RichText, Ui, vec2};

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    General,
    Appearance,
    Game,
    ClientMod,
    Java,
    Data,
    About,
}

impl Section {
    pub fn nth(n: usize) -> Section {
        Section::ALL.get(n).map_or(Section::General, |s| s.0)
    }

    const ALL: [(Section, &'static str); 7] = [
        (Section::General, "Allgemein"),
        (Section::Appearance, "Aussehen"),
        (Section::Game, "Spiel"),
        (Section::ClientMod, "Kecks-Mod"),
        (Section::Java, "Java & Leistung"),
        (Section::Data, "Daten"),
        (Section::About, "Über"),
    ];
}

const SIZES: [(u32, u32, &str); 5] = [(0, 0, "Standard"), (1280, 720, "1280 × 720"), (1600, 900, "1600 × 900"), (1920, 1080, "1920 × 1080"), (2560, 1440, "2560 × 1440")];

impl App {
    pub fn settings_page(&mut self, ui: &mut Ui) {
        let before = serde_json::to_string(&self.settings).unwrap_or_default();
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(180.0);
                for (section, label) in Section::ALL {
                    if theme::nav(ui, label, self.section == section) {
                        self.section = section;
                    }
                }
            });
            ui.add_space(18.0);
            ui.vertical(|ui| {
                ui.set_height(height);
                scroll().id_salt(self.section as u8).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 12.0);
                    match self.section {
                        Section::General => self.general(ui),
                        Section::Appearance => self.appearance(ui),
                        Section::Game => self.game(ui),
                        Section::ClientMod => self.client_mod(ui),
                        Section::Java => self.java(ui),
                        Section::Data => self.data(ui),
                        Section::About => about(ui),
                    }
                });
            });
        });
        if serde_json::to_string(&self.settings).unwrap_or_default() != before {
            theme::configure(ui.ctx(), &self.settings);
            self.save_settings();
        }
    }

    fn appearance(&mut self, ui: &mut Ui) {
        let s = &mut self.settings;
        theme::section(ui, "Farbschema", "Gilt sofort für den ganzen Launcher.", |ui| {
            let gap = 12.0;
            let columns = ((ui.available_width() + gap) / (180.0 + gap)).floor().max(1.0) as usize;
            let width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
            for row in theme::THEMES.chunks(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (id, name, palette) in row {
                        if theme_card(ui, width, name, palette, s.theme == *id).clicked() {
                            s.theme = id.to_string();
                        }
                    }
                });
                ui.add_space(4.0);
            }
        });
        theme::section(ui, "Akzentfarbe", "Für Knöpfe, Auswahl und Fortschritt.", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let own = theme::resolve(&s.theme, None).accent;
                if swatch(ui, own, s.accent.is_none(), "Passend zum Farbschema").clicked() {
                    s.accent = None;
                }
                ui.add_space(8.0);
                for color in theme::ACCENTS {
                    if swatch(ui, egui::Color32::from_rgb((color >> 16) as u8, (color >> 8) as u8, color as u8), s.accent == Some(color), "").clicked() {
                        s.accent = Some(color);
                    }
                }
                ui.add_space(8.0);
                let current = theme::ACCENT();
                let mut rgb = [current.r(), current.g(), current.b()];
                if ui.color_edit_button_srgb(&mut rgb).on_hover_text("Eigene Farbe").changed() {
                    s.accent = Some(theme::hex_of(egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])));
                }
            });
        });
        theme::section(ui, "Darstellung", "", |ui| {
            theme::setting(ui, "Größe", "Skaliert Schrift und Bedienelemente.", |ui| {
                for (zoom, label) in [(1.25, "125 %"), (1.1, "110 %"), (1.0, "100 %"), (0.9, "90 %")] {
                    if theme::chip(ui, label, (s.zoom - zoom).abs() < 0.01).clicked() {
                        s.zoom = zoom;
                    }
                }
            });
            theme::toggle_setting(ui, "Animationen", "Übergänge, Hover-Effekte und Krümel. Bleiben aus, wenn Windows Animationen abschaltet.", &mut s.animations);
            theme::toggle_setting(ui, "Pixel-Überschriften", "Titel in der Kecks-Pixelschrift statt in normaler Schrift.", &mut s.pixel_titles);
            theme::toggle_setting(ui, "Screenshot als Startbild", "Zeigt deinen neuesten Screenshot im Startbereich, sonst den Keks.", &mut s.hero_shots);
            theme::toggle_setting(ui, "Skin auf der Startseite", "Dein Skin steht unten links und bewegt sich. Die Animation wählst du unter Konto & Skin.", &mut s.home_skin);
        });
    }

    fn general(&mut self, ui: &mut Ui) {
        let mut server_changed = false;
        let s = &mut self.settings;
        theme::section(ui, "Launcher", "Was der Launcher beim Spielen macht.", |ui| {
            theme::toggle_setting(ui, "Minimieren beim Spielen", "Der Launcher geht aus dem Weg, solange Minecraft läuft, und kommt danach zurück.", &mut s.hide_on_launch);
            theme::toggle_setting(ui, "Nach dem Start schließen", "Spart Arbeitsspeicher. Konsole und Startzeit gibt es dann nicht.", &mut s.close_on_launch);
            theme::toggle_setting(ui, "Konsole bei Absturz öffnen", "Zeigt sofort die letzten Zeilen, wenn Minecraft mit einem Fehler endet.", &mut s.console_on_crash);
            theme::toggle_setting(ui, "Nach Mod-Updates suchen", "Prüft beim Start auf Modrinth, ob es neuere Versionen deiner Mods gibt, und sagt Bescheid. Installiert nichts von selbst.", &mut s.check_updates);
        });
        theme::section(ui, "Server", "", |ui| {
            theme::setting(ui, "Server auf der Startseite", "Wird angepingt und lässt sich mit einem Klick betreten.", |ui| {
                server_changed = ui.add(egui::TextEdit::singleline(&mut s.server).desired_width(260.0)).changed();
            });
        });
        if server_changed {
            self.server = None;
            self.pinged = None;
        }
    }

    fn game(&mut self, ui: &mut Ui) {
        let s = &mut self.settings;
        theme::section(ui, "Fenster", "Gilt für alle Instanzen.", |ui| {
            theme::setting(ui, "Fenstergröße", "Größe des Minecraft-Fensters beim Start.", |ui| {
                let current = SIZES.iter().find(|z| z.0 == s.width && z.1 == s.height).map_or("Eigene", |z| z.2);
                egui::ComboBox::from_id_salt("size").width(160.0).selected_text(current).show_ui(ui, |ui| {
                    for (w, h, name) in SIZES {
                        if ui.selectable_label(s.width == w && s.height == h, name).clicked() {
                            s.width = w;
                            s.height = h;
                        }
                    }
                });
            });
            if s.width > 0 {
                theme::setting(ui, "Eigene Größe", "Breite × Höhe in Pixeln.", |ui| {
                    ui.add(egui::DragValue::new(&mut s.height).range(240..=4320).suffix(" px"));
                    ui.label("×");
                    ui.add(egui::DragValue::new(&mut s.width).range(320..=7680).suffix(" px"));
                });
            }
            theme::toggle_setting(ui, "Vollbild", "Startet Minecraft direkt im Vollbild. F11 schaltet im Spiel um.", &mut s.fullscreen);
        });
        theme::section(ui, "Versionen", "", |ui| {
            theme::toggle_setting(ui, "Snapshots anzeigen", "Testversionen von Mojang in der Versionsliste. Können Welten beschädigen.", &mut s.snapshots);
        });
    }

    fn client_mod(&mut self, ui: &mut Ui) {
        let s = &mut self.settings;
        theme::section(ui, "Kecks-Mod", "Unser eigener Mod mit HUD, Zoom und mehr. Im Spiel öffnet Rechts-Shift das Menü.", |ui| {
            theme::toggle_setting(ui, "Kecks-Mod mitladen", &format!("Wird beim Start automatisch in Fabric- und Quilt-Instanzen mit Minecraft {} gelegt, Fabric API inklusive.", client_mod::GAME), &mut s.client_mod);
        });
        let Some(instance) = self.selected().cloned() else { return };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Module für").font(theme::bold(15.0)));
            self.instance_picker(ui, 240.0);
        });
        ui.add_space(6.0);
        if !self.settings.client_mod {
            ui.label(muted("Der Kecks-Mod ist ausgeschaltet."));
            return;
        }
        if !client_mod::supported(&instance) {
            ui.label(muted(format!("Der Kecks-Mod läuft nur mit Fabric oder Quilt auf Minecraft {}. Diese Instanz ist {}.", client_mod::GAME, instance.label())));
            return;
        }
        if self.mod_config.as_ref().is_none_or(|c| c.0 != instance.id) {
            self.mod_config = Some((instance.id.clone(), client_mod::load(&instance)));
        }
        let mut error = None;
        let Some((_, config)) = &mut self.mod_config else { return };
        for group in ["HUD", "PvP", "Spiel", "Optik", "Leistung"] {
            theme::section(ui, group, "", |ui| {
                let list: Vec<_> = client_mod::MODULES.iter().filter(|m| m.group == group).collect();
                ui.columns(2, |cols| {
                    for (n, module) in list.iter().enumerate() {
                        let col = &mut cols[n % 2];
                        let mut on = client_mod::enabled(config, module);
                        if theme::setting(col, module.name, "", |ui| theme::switch(ui, &mut on, module.name).changed())
                            && let Err(e) = client_mod::set(&instance, config, module.id, on)
                        {
                            error = Some(e);
                        }
                    }
                });
            });
        }
        ui.label(muted("Position, Farben und alle weiteren Einstellungen änderst du im Spiel mit Rechts-Shift. Änderungen hier gelten beim nächsten Start."));
        if let Some(e) = error {
            self.error(e);
        }
    }

    fn java(&mut self, ui: &mut Ui) {
        let total = store::total_ram_mb();
        let s = &mut self.settings;
        theme::section(ui, "Arbeitsspeicher", "Mehr ist nicht immer schneller. Vanilla läuft mit 2 bis 4 GB gut, große Modpacks wollen 6 bis 8 GB.", |ui| {
            let max = if total > 0 { (total as u32 * 3 / 4).clamp(2048, 32768) } else { 16384 };
            theme::setting(ui, "Zugewiesen", &if total > 0 { format!("Dein PC hat {} GB.", (total as f64 / 1024.0).round()) } else { String::new() }, |ui| {
                ui.allocate_ui_with_layout(vec2(290.0, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().slider_width = 200.0;
                    ui.add(egui::Slider::new(&mut s.ram_mb, 1024..=max).step_by(512.0).trailing_fill(true).custom_formatter(|v, _| format!("{:.1} GB", v / 1024.0).replace('.', ",")));
                });
            });
            ui.horizontal(|ui| {
                for gb in [2u32, 4, 6, 8, 12] {
                    if gb * 1024 <= max && ui.selectable_label(s.ram_mb == gb * 1024, format!("{gb} GB")).clicked() {
                        s.ram_mb = gb * 1024;
                    }
                }
            });
            ui.add_space(4.0);
        });
        theme::section(ui, "Java", "", |ui| {
            theme::setting(ui, "Java-Argumente", "Für Fortgeschrittene. Leer lassen ist auch in Ordnung.", |ui| {
                if ui.button("Zurücksetzen").clicked() {
                    s.jvm_args = Settings::default().jvm_args;
                }
                ui.add(egui::TextEdit::singleline(&mut s.jvm_args).desired_width(220.0));
            });
            theme::setting(ui, "Eigenes Java", "Leer lassen: der Launcher lädt für jede Version das passende Java selbst.", |ui| {
                if !s.java_path.is_empty() && ui.button("Leeren").clicked() {
                    s.java_path.clear();
                }
                if ui.button("Wählen").clicked()
                    && let Some(file) = rfd::FileDialog::new().add_filter("java.exe", &["exe"]).pick_file()
                {
                    s.java_path = file.to_string_lossy().into_owned();
                }
                ui.add(egui::TextEdit::singleline(&mut s.java_path).hint_text("automatisch").desired_width(180.0));
            });
        });
    }

    fn data(&mut self, ui: &mut Ui) {
        theme::section(ui, "Ordner", "Alles liegt in einem Ordner, nichts im Minecraft-Ordner von Mojang.", |ui| {
            for (title, desc, dir) in [
                ("Launcher-Ordner", ROOT.to_string_lossy().into_owned(), ROOT.clone()),
                ("Instanzen", "Welten, Mods und Einstellungen jeder Instanz.".into(), ROOT.join("instances")),
                ("Weltsicherungen", "ZIP-Dateien aus „Welten → Sichern“.".into(), ROOT.join("backups")),
                ("Java-Laufzeiten", "Vom Launcher geladene Java-Versionen.".into(), ROOT.join("runtime")),
            ] {
                theme::setting(ui, title, &desc, |ui| {
                    if ui.button("Öffnen").clicked() {
                        store::open_dir(&dir);
                    }
                });
            }
        });
        theme::section(ui, "Versionsliste", "", |ui| {
            theme::setting(ui, "Neu laden", "Holt die Liste der Minecraft-Versionen erneut von Mojang.", |ui| {
                if ui.button("Neu laden").clicked() {
                    self.load_versions();
                }
            });
        });
    }
}

fn about(ui: &mut Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(64.0, 64.0), egui::Sense::hover());
            theme::cookie(ui.painter(), rect.min, 4.0);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("Kecks Client").font(theme::pixel(30.0)));
                ui.label(muted(concat!("Version ", env!("CARGO_PKG_VERSION"), ", by Kecks_Krümmel")));
            });
        });
        ui.add_space(10.0);
        ui.label(format!("Kecks-Mod für Minecraft {} ist eingebaut.", client_mod::GAME));
        ui.label(muted("Open Source unter MIT. Keine Telemetrie. Kein offizielles Minecraft-Produkt, nicht mit Mojang oder Microsoft verbunden."));
    });
}

fn theme_card(ui: &mut Ui, width: f32, name: &str, p: &theme::Palette, active: bool) -> egui::Response {
    let (slot, resp) = ui.allocate_exact_size(vec2(width, 104.0), egui::Sense::click());
    let hot = theme::fade(ui.ctx(), resp.id.with("hot"), resp.hovered(), 0.12);
    let rect = egui::Rect::from_center_size(slot.center(), slot.size() * theme::press_scale(ui, &resp));
    let painter = ui.painter();
    painter.rect_filled(rect, theme::R_CARD, p.bg);
    let inner = egui::Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(rect.width() - 20.0, 52.0));
    painter.rect_filled(inner, theme::R_CONTROL, p.card);
    painter.rect_filled(egui::Rect::from_min_size(inner.min + vec2(10.0, 10.0), vec2(inner.width() * 0.45, 7.0)), 3.5, p.text);
    painter.rect_filled(egui::Rect::from_min_size(inner.min + vec2(10.0, 23.0), vec2(inner.width() * 0.3, 5.0)), 2.5, p.muted);
    painter.rect_filled(egui::Rect::from_min_size(inner.right_bottom() - vec2(52.0, 20.0), vec2(42.0, 12.0)), 6.0, p.accent);
    painter.text(egui::pos2(rect.left() + 12.0, rect.bottom() - 12.0), egui::Align2::LEFT_BOTTOM, name, theme::bold(13.5), p.text);
    let ring = if active { theme::ACCENT() } else { theme::LINE().gamma_multiply(hot) };
    painter.rect_stroke(rect, theme::R_CARD, egui::Stroke::new(2.0, ring), egui::StrokeKind::Outside);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, active, name));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn swatch(ui: &mut Ui, color: egui::Color32, active: bool, hint: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::click());
    let hot = theme::fade(ui.ctx(), resp.id.with("hot"), resp.hovered(), 0.12);
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 11.0 + hot, color);
    if active {
        painter.circle_stroke(rect.center(), 14.0, egui::Stroke::new(2.0, theme::TEXT()));
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, active, hint));
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if hint.is_empty() { resp } else { resp.on_hover_text(hint) }
}
