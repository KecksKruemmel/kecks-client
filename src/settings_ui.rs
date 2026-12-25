use crate::app::App;
use crate::lang::tr;
use crate::tf;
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
                    if theme::nav(ui, tr(label), self.section == section) {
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
        theme::section(ui, tr("Stil"), tr("Normal ist schlicht und flach. Retro sieht aus wie ein echtes Gerät mit Tasten und Schrauben."), |ui| {
            let retro = theme::look(&s.theme).is_some();
            if !retro {
                let (r, _) = ui.allocate_exact_size(vec2(220.0, 34.0), egui::Sense::hover());
                if crate::kit::flach::segment(ui, r, "Stil", 0, &["Normal", "Retro"]).is_some() {
                    s.swap_look();
                }
                return;
            }
            ui.horizontal(|ui| {
                for (name, on) in [("Normal", !retro), ("Retro", retro)] {
                    if theme::chip(ui, name, on).clicked() && !on {
                        s.swap_look();
                    }
                }
            });
        });
        theme::section(ui, tr("Farbschema"), tr("Gilt sofort für den ganzen Launcher."), |ui| {
            let gap = 12.0;
            let columns = ((ui.available_width() + gap) / (180.0 + gap)).floor().max(1.0) as usize;
            let width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
            let retro = theme::look(&s.theme).is_some();
            let themes: Vec<_> = theme::THEMES.iter().filter(|t| theme::look(t.0).is_some() == retro).collect();
            for row in themes.chunks(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (id, name, palette) in row {
                        if theme_card(ui, width, id, name, palette, s.theme == *id).clicked() {
                            s.theme = id.to_string();
                        }
                    }
                });
                ui.add_space(4.0);
            }
        });
        theme::section(ui, tr("Akzentfarbe"), tr("Für Knöpfe, Auswahl und Fortschritt."), |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let own = theme::resolve(&s.theme, None).accent;
                if swatch(ui, own, s.accent.is_none(), tr("Passend zum Farbschema")).clicked() {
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
                if ui.color_edit_button_srgb(&mut rgb).on_hover_text(tr("Eigene Farbe")).changed() {
                    s.accent = Some(theme::hex_of(egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2])));
                }
            });
        });
        theme::section(ui, tr("Darstellung"), "", |ui| {
            theme::setting(ui, tr("Größe"), tr("Skaliert Schrift und Bedienelemente."), |ui| {
                for (zoom, label) in [(1.25, "125 %"), (1.1, "110 %"), (1.0, "100 %"), (0.9, "90 %")] {
                    if theme::chip(ui, label, (s.zoom - zoom).abs() < 0.01).clicked() {
                        s.zoom = zoom;
                    }
                }
            });
            theme::toggle_setting(ui, tr("Animationen"), tr("Übergänge, Hover-Effekte und Krümel. Bleiben aus, wenn Windows Animationen abschaltet."), &mut s.animations);
            theme::toggle_setting(ui, tr("Pixel-Überschriften"), tr("Titel in der Kecks-Pixelschrift statt in normaler Schrift."), &mut s.pixel_titles);
            theme::toggle_setting(ui, tr("Screenshot als Startbild"), tr("Zeigt deinen neuesten Screenshot im Startbereich, sonst den Keks."), &mut s.hero_shots);
            theme::toggle_setting(ui, tr("Skin auf der Startseite"), tr("Dein Skin steht unten links und bewegt sich. Die Animation wählst du unter Konto & Skin."), &mut s.home_skin);
        });
    }

    pub fn cf_key_field(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            theme::field(ui, egui::TextEdit::singleline(&mut self.cf_key).password(true).hint_text(tr("API-Schlüssel einfügen")).desired_width(280.0));
            if theme::button(ui, tr("Speichern"), vec2(110.0, 32.0), true).clicked() {
                self.cf_status = match crate::curseforge::save_key(&self.cf_key) {
                    Ok(()) => tr("Gespeichert").into(),
                    Err(e) => e,
                };
                self.searched = None;
            }
            if !self.cf_status.is_empty() {
                ui.label(muted(&self.cf_status));
            }
        });
    }

    pub fn cf_key_card(&mut self, ui: &mut Ui) {
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(tr("CurseForge braucht einen eigenen Schlüssel")).font(theme::bold(15.0)));
            ui.label(muted(tr("Auf console.curseforge.com kostenlos anmelden, einen API-Schlüssel erstellen und hier einfügen. Er wird verschlüsselt auf diesem PC gespeichert und nirgends sonst hingeschickt.")));
            ui.add_space(8.0);
            self.cf_key_field(ui);
            ui.add_space(8.0);
            if theme::button(ui, tr("Seite öffnen"), vec2(150.0, 32.0), false).clicked() {
                store::open("https://console.curseforge.com/");
            }
        });
    }

    fn general(&mut self, ui: &mut Ui) {
        let mut server_changed = false;
        let s = &mut self.settings;
        theme::section(ui, tr("Launcher"), tr("Was der Launcher beim Spielen macht."), |ui| {
            theme::toggle_setting(ui, tr("Minimieren beim Spielen"), tr("Der Launcher geht aus dem Weg, solange Minecraft läuft, und kommt danach zurück."), &mut s.hide_on_launch);
            theme::toggle_setting(ui, tr("Nach dem Start schließen"), tr("Spart Arbeitsspeicher. Konsole und Startzeit gibt es dann nicht."), &mut s.close_on_launch);
            theme::toggle_setting(ui, tr("Konsole bei Absturz öffnen"), tr("Zeigt sofort die letzten Zeilen, wenn Minecraft mit einem Fehler endet."), &mut s.console_on_crash);
            theme::toggle_setting(ui, tr("Nach Mod-Updates suchen"), tr("Prüft beim Start auf Modrinth, ob es neuere Versionen deiner Mods gibt, und sagt Bescheid. Installiert nichts von selbst."), &mut s.check_updates);
        });
        theme::section(ui, tr("Sprache"), "", |ui| {
            theme::setting(ui, tr("Sprache"), tr("Die Sprache des Launchers. Der Kecks-Mod hat sein eigenes Menü."), |ui| {
                let before = s.language.clone();
                let shown = crate::lang::LANGS.iter().find(|l| l.0 == s.language).map_or(tr("Automatisch"), |l| l.1);
                egui::ComboBox::from_id_salt("language").width(160.0).selected_text(shown).show_ui(ui, |ui| {
                    if ui.selectable_label(s.language == "auto", tr("Automatisch")).clicked() {
                        s.language = "auto".into();
                    }
                    for (code, name) in crate::lang::LANGS {
                        if ui.selectable_label(s.language == code, name).clicked() {
                            s.language = code.into();
                        }
                    }
                });
                if s.language != before {
                    crate::lang::set(&s.language);
                }
            });
        });
        theme::section(ui, tr("Server"), "", |ui| {
            theme::setting(ui, tr("Server auf der Startseite"), tr("Wird angepingt und lässt sich mit einem Klick betreten."), |ui| {
                server_changed = theme::field(ui, egui::TextEdit::singleline(&mut s.server).desired_width(260.0)).changed();
            });
        });
        if server_changed {
            self.server = None;
            self.pinged = None;
        }
        theme::section(ui, "CurseForge", tr("Eigener API-Schlüssel, kostenlos bei CurseForge. Er bleibt verschlüsselt auf diesem PC."), |ui| self.cf_key_field(ui));
    }

    fn game(&mut self, ui: &mut Ui) {
        let s = &mut self.settings;
        theme::section(ui, tr("Fenster"), tr("Gilt für alle Instanzen."), |ui| {
            theme::setting(ui, tr("Fenstergröße"), tr("Größe des Minecraft-Fensters beim Start."), |ui| {
                let current = SIZES.iter().find(|z| z.0 == s.width && z.1 == s.height).map_or(tr("Eigene"), |z| tr(z.2));
                egui::ComboBox::from_id_salt("size").width(160.0).selected_text(current).show_ui(ui, |ui| {
                    for (w, h, name) in SIZES {
                        if ui.selectable_label(s.width == w && s.height == h, tr(name)).clicked() {
                            s.width = w;
                            s.height = h;
                        }
                    }
                });
            });
            if s.width > 0 {
                theme::setting(ui, tr("Eigene Größe"), tr("Breite × Höhe in Pixeln."), |ui| {
                    ui.add(egui::DragValue::new(&mut s.height).range(240..=4320).suffix(" px"));
                    ui.label("×");
                    ui.add(egui::DragValue::new(&mut s.width).range(320..=7680).suffix(" px"));
                });
            }
            theme::toggle_setting(ui, tr("Vollbild"), tr("Startet Minecraft direkt im Vollbild. F11 schaltet im Spiel um."), &mut s.fullscreen);
        });
        theme::section(ui, tr("Versionen"), "", |ui| {
            theme::toggle_setting(ui, tr("Snapshots anzeigen"), tr("Testversionen von Mojang in der Versionsliste. Können Welten beschädigen."), &mut s.snapshots);
        });
    }

    fn client_mod(&mut self, ui: &mut Ui) {
        let s = &mut self.settings;
        theme::section(ui, tr("Kecks-Mod"), tr("Unser eigener Mod mit HUD, Zoom und mehr. Im Spiel öffnet Rechts-Shift das Menü."), |ui| {
            theme::toggle_setting(ui, tr("Kecks-Mod mitladen"), &tf!("Wird beim Start automatisch in Fabric- und Quilt-Instanzen mit Minecraft {} gelegt, Fabric API inklusive.", client_mod::GAME), &mut s.client_mod);
        });
        let Some(instance) = self.selected().cloned() else { return };
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Module für")).font(theme::bold(15.0)));
            self.instance_picker(ui, 240.0);
        });
        ui.add_space(6.0);
        if !self.settings.client_mod {
            ui.label(muted(tr("Der Kecks-Mod ist ausgeschaltet.")));
            return;
        }
        if !client_mod::supported(&instance) {
            ui.label(muted(tf!("Der Kecks-Mod läuft nur mit Fabric oder Quilt auf Minecraft {}. Diese Instanz ist {}.", client_mod::GAME, instance.label())));
            return;
        }
        if self.mod_config.as_ref().is_none_or(|c| c.0 != instance.id) {
            self.mod_config = Some((instance.id.clone(), client_mod::load(&instance)));
        }
        let mut error = None;
        let Some((_, config)) = &mut self.mod_config else { return };
        for group in ["HUD", "PvP", "Spiel", "Optik", "Leistung"] {
            theme::section(ui, tr(group), "", |ui| {
                let list: Vec<_> = client_mod::MODULES.iter().filter(|m| m.group == group).collect();
                ui.columns(2, |cols| {
                    for (n, module) in list.iter().enumerate() {
                        let col = &mut cols[n % 2];
                        let mut on = client_mod::enabled(config, module);
                        if theme::setting(col, tr(module.name), "", |ui| theme::switch(ui, &mut on, tr(module.name)).changed())
                            && let Err(e) = client_mod::set(&instance, config, module.id, on)
                        {
                            error = Some(e);
                        }
                    }
                });
            });
        }
        ui.label(muted(tr("Position, Farben und alle weiteren Einstellungen änderst du im Spiel mit Rechts-Shift. Änderungen hier gelten beim nächsten Start.")));
        if let Some(e) = error {
            self.error(e);
        }
    }

    fn java(&mut self, ui: &mut Ui) {
        let total = store::total_ram_mb();
        let s = &mut self.settings;
        theme::section(ui, tr("Arbeitsspeicher"), tr("Mehr ist nicht immer schneller. Vanilla läuft mit 2 bis 4 GB gut, große Modpacks wollen 6 bis 8 GB."), |ui| {
            let max = if total > 0 { (total as u32 * 3 / 4).clamp(2048, 32768) } else { 16384 };
            theme::setting(ui, tr("Zugewiesen"), &if total > 0 { tf!("Dein PC hat {} GB.", (total as f64 / 1024.0).round()) } else { String::new() }, |ui| {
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
            theme::setting(ui, tr("Java-Argumente"), tr("Für Fortgeschrittene. Leer lassen ist auch in Ordnung."), |ui| {
                if ui.button(tr("Zurücksetzen")).clicked() {
                    s.jvm_args = Settings::default().jvm_args;
                }
                theme::field(ui, egui::TextEdit::singleline(&mut s.jvm_args).desired_width(220.0));
            });
            theme::setting(ui, tr("Eigenes Java"), tr("Leer lassen: der Launcher lädt für jede Version das passende Java selbst."), |ui| {
                if !s.java_path.is_empty() && ui.button(tr("Leeren")).clicked() {
                    s.java_path.clear();
                }
                if ui.button(tr("Wählen")).clicked()
                    && let Some(file) = rfd::FileDialog::new().add_filter("java.exe", &["exe"]).pick_file()
                {
                    s.java_path = file.to_string_lossy().into_owned();
                }
                theme::field(ui, egui::TextEdit::singleline(&mut s.java_path).hint_text("automatisch").desired_width(180.0));
            });
        });
    }

    fn data(&mut self, ui: &mut Ui) {
        theme::section(ui, tr("Ordner"), tr("Alles liegt in einem Ordner, nichts im Minecraft-Ordner von Mojang."), |ui| {
            for (title, desc, dir) in [
                (tr("Launcher-Ordner"), ROOT.to_string_lossy().into_owned(), ROOT.clone()),
                (tr("Instanzen"), tr("Welten, Mods und Einstellungen jeder Instanz.").into(), ROOT.join("instances")),
                (tr("Weltsicherungen"), tr("ZIP-Dateien aus „Welten → Sichern“.").into(), ROOT.join("backups")),
                (tr("Java-Laufzeiten"), tr("Vom Launcher geladene Java-Versionen.").into(), ROOT.join("runtime")),
            ] {
                theme::setting(ui, title, &desc, |ui| {
                    if ui.button(tr("Öffnen")).clicked() {
                        store::open_dir(&dir);
                    }
                });
            }
        });
        theme::section(ui, tr("Versionsliste"), "", |ui| {
            theme::setting(ui, tr("Neu laden"), tr("Holt die Liste der Minecraft-Versionen erneut von Mojang."), |ui| {
                if ui.button(tr("Neu laden")).clicked() {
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
        ui.label(tf!("Kecks-Mod für Minecraft {} ist eingebaut.", client_mod::GAME));
        ui.label(muted(tr("Open Source unter MIT. Keine Telemetrie. Kein offizielles Minecraft-Produkt, nicht mit Mojang oder Microsoft verbunden.")));
    });
}

fn theme_card(ui: &mut Ui, width: f32, id: &'static str, name: &'static str, p: &theme::Palette, active: bool) -> egui::Response {
    let retro = theme::THEMES.iter().find(|t| t.0 == id).and_then(|t| theme::look(t.0));
    let Some(look) = retro else {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 124.0), egui::Sense::hover());
        return crate::kit::flach::tile(ui, rect, &p.look(id, name), active);
    };
    let (slot, resp) = ui.allocate_exact_size(vec2(width, 104.0), egui::Sense::click());
    let hot = theme::fade(ui.ctx(), resp.id.with("hot"), resp.hovered(), 0.12);
    let rect = egui::Rect::from_center_size(slot.center(), slot.size() * theme::press_scale(ui, &resp));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, active, name));
    let painter = ui.painter();
    crate::kit::card(painter, rect, look.plate);
    let key = egui::Rect::from_min_size(rect.min + vec2(14.0, 14.0), vec2(rect.width() * 0.5, 30.0));
    painter.add(crate::kit::key_tinted(key, false, p.accent));
    crate::kit::lamp(painter, rect.right_top() + vec2(-30.0, 29.0), true, look.accent, if active { 1.0 } else { 0.35 * hot });
    painter.text(rect.left_bottom() + vec2(14.0, -14.0), egui::Align2::LEFT_BOTTOM, crate::kit::sprache::tr(name), theme::bold(13.5), look.text);
    if active {
        painter.rect_stroke(rect, 7.0, egui::Stroke::new(2.0, theme::ACCENT()), egui::StrokeKind::Outside);
    }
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
