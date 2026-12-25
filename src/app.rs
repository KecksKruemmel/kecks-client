use crate::kit;
use crate::auth::{self, Account, DeviceCode};
use crate::lang::tr;
use crate::tf;
use crate::content::{self, ServerStatus};
use crate::images::Images;
use crate::mc::{self, Version};
use crate::curseforge;
use crate::modrinth::{self, Hit, Kind};
use crate::net::{Ctx, Progress, Result};
use crate::store::{self, Instance, Loader, Settings};
use crate::{theme, window};
use eframe::egui::{self, Align2, Rect, ViewportCommand, pos2, vec2};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Job = Box<dyn FnOnce(&mut App) + Send>;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;
pub struct PackPick {
    pub file: std::path::PathBuf,
    pub name: String,
    pub files: Vec<(String, bool)>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Instances,
    Mods,
    Discover,
    Worlds,
    Screenshots,
    Skin,
    Console,
    Settings,
}

impl Page {
    pub const ALL: [(Page, &'static str, &'static str); 9] = [
        (Page::Home, "Start", "home"),
        (Page::Instances, "Instanzen", "instances"),
        (Page::Mods, "Mods", "mods"),
        (Page::Discover, "Entdecken", "discover"),
        (Page::Worlds, "Welten", "worlds"),
        (Page::Screenshots, "Screenshots", "screenshots"),
        (Page::Skin, "Konto & Skin", "skin"),
        (Page::Console, "Konsole", "console"),
        (Page::Settings, "Einstellungen", "settings"),
    ];
}

#[derive(Clone, Copy, PartialEq)]
pub enum Source {
    Modrinth,
    CurseForge,
}

pub enum Confirm {
    DeleteInstance(String),
    DeleteFile(std::path::PathBuf),
}

pub struct App {
    pub page: Page,
    pub settings: Settings,
    pub instances: Vec<Instance>,
    pub account: Option<Account>,
    pub versions: Vec<Version>,
    pub versions_error: bool,
    pub progress: Progress,
    pub busy: bool,
    pub toast: Option<(String, bool, Instant)>,
    pub images: Images,
    pub editor: Option<Instance>,
    pub confirm: Option<Confirm>,
    pub query: String,
    pub kind: Kind,
    pub source: Source,
    pub cf_key: String,
    pub cf_status: String,
    pub hits: Vec<Hit>,
    pub searched: Option<(Kind, String, Source)>,
    pub search_id: u32,
    pub server: Option<Result<ServerStatus>>,
    pub pinged: Option<Instant>,
    pub login: Option<(String, String)>,
    pub login_generation: Arc<AtomicU32>,
    pub skin: Arc<crate::skin3d::Skin>,
    pub skin_requested: bool,
    pub slim: bool,
    pub console: Arc<Mutex<VecDeque<String>>>,
    pub game: Arc<Mutex<Option<Child>>>,
    pub running: bool,
    pub ready: Arc<Mutex<Option<Duration>>>,
    pub category: Option<&'static str>,
    pub sort: &'static str,
    pub installed: std::collections::HashSet<String>,
    pub updates: (String, usize),
    pub pack_pick: Option<PackPick>,
    pub section: crate::settings_ui::Section,
    pub mod_config: Option<(String, serde_json::Value)>,
    pub searching: bool,
    pub search_error: Option<String>,
    pub burst: Option<(f64, f32, f32)>,
    pub launching: Option<Instant>,
    pub eaten: f32,
    pub bites: usize,
    shown_page: Page,
    page_since: f64,
    pill: Option<(String, egui::Color32, Option<f32>)>,
    pub ctx: egui::Context,
    tx: Sender<Job>,
    rx: Receiver<Job>,
    styled: bool,
    shot: Option<(std::path::PathBuf, Instant, bool)>,
    shot_done: Arc<AtomicBool>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<(std::path::PathBuf, String)>) -> Self {
        let (tx, rx) = channel();
        let settings = store::load::<Settings>("settings.json");
        crate::lang::set(&std::env::var("KECKSCLIENT_LANG").ok().filter(|_| shot.is_some()).unwrap_or_else(|| settings.language.clone()));
        theme::apply(&cc.egui_ctx, &settings);
        let instances: Vec<Instance> = store::load("instances.json");
        let (shot_page, shot_section) = shot.as_ref().map_or(("home", None), |(_, p)| match p.split_once(':') {
            Some((page, n)) => (page, n.parse().ok()),
            None => (p.as_str(), None),
        });
        let page = Page::ALL.iter().find(|x| x.2 == shot_page).map_or(Page::Home, |x| x.0);
        let section = shot_section.map_or(crate::settings_ui::Section::General, crate::settings_ui::Section::nth);
        let mut app = App {
            page,
            settings,
            instances,
            account: if shot.is_some() { None } else { auth::load() },
            versions: Vec::new(),
            versions_error: false,
            progress: Progress::default(),
            busy: false,
            toast: None,
            images: Images::new(&cc.egui_ctx),
            editor: None,
            confirm: None,
            query: String::new(),
            kind: Kind::Mod,
            source: Source::Modrinth,
            cf_key: curseforge::load_key(),
            cf_status: String::new(),
            hits: Vec::new(),
            searched: None,
            search_id: 0,
            server: None,
            pinged: None,
            login: None,
            login_generation: Arc::default(),
            skin: Arc::new(cached_skin().unwrap_or_else(crate::skin3d::Skin::keks)),
            skin_requested: false,
            slim: false,
            console: Arc::default(),
            game: Arc::default(),
            running: false,
            ready: Arc::default(),
            category: None,
            sort: "relevance",
            installed: Default::default(),
            updates: (String::new(), 0),
            pack_pick: None,
            section,
            mod_config: None,
            searching: false,
            search_error: None,
            burst: None,
            launching: None,
            eaten: 0.0,
            bites: 0,
            shown_page: page,
            page_since: 0.0,
            pill: None,
            ctx: cc.egui_ctx.clone(),
            tx,
            rx,
            styled: false,
            shot: shot.map(|(path, _)| (path, Instant::now(), false)),
            shot_done: Arc::default(),
        };
        if app.instances.is_empty() {
            let mut first = Instance { name: tr("Kecks 1.21.11").into(), version: "1.21.11".into(), loader: Loader::Fabric, ..Default::default() };
            first.id = store::new_id(&first.name, &[]);
            app.instances.push(first);
            app.save_instances();
        }
        app.load_versions();
        app.refresh_account();
        if app.settings.check_updates && app.shot.is_none() {
            app.check_updates(true);
        }
        app
    }

    fn refresh_account(&mut self) {
        let Some(account) = self.account.clone().filter(|a| a.expires < auth::now() + 3600) else { return };
        self.spawn(move || auth::refreshed(&account), |app, result| {
            if let Ok(account) = result {
                app.account = Some(account);
            }
        });
    }

    pub fn selected(&self) -> Option<&Instance> {
        self.instances.iter().find(|i| i.id == self.settings.selected).or(self.instances.first())
    }

    pub fn report(&mut self, result: Result<()>) {
        if let Err(e) = result {
            self.error(e);
        }
    }

    pub fn error(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), true, Instant::now()));
    }

    pub fn info(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), false, Instant::now()));
    }

    pub fn save_instances(&mut self) {
        let result = store::save("instances.json", &self.instances);
        self.report(result);
    }

    pub fn save_settings(&mut self) {
        let result = store::save("settings.json", &self.settings);
        self.report(result);
    }

    pub fn spawn<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static, done: impl FnOnce(&mut App, T) + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let value = work();
            let _ = tx.send(Box::new(move |app: &mut App| done(app, value)));
            ctx.request_repaint();
        });
    }

    pub fn task<T: Send + 'static>(&mut self, work: impl FnOnce(Progress) -> Result<T> + Send + 'static, done: impl FnOnce(&mut App, T) + Send + 'static) {
        if self.busy {
            return self.error(tr("Es läuft schon eine Aufgabe"));
        }
        self.busy = true;
        self.toast = None;
        self.progress.set(tr("Arbeite"), 0, 0);
        let progress = self.progress.clone();
        self.spawn(
            move || work(progress),
            |app, result| {
                app.busy = false;
                match result {
                    Ok(value) => done(app, value),
                    Err(e) => app.error(e),
                }
            },
        );
    }

    pub fn load_versions(&mut self) {
        self.versions_error = false;
        self.spawn(mc::versions, |app, result| match result {
            Ok(v) => app.versions = v,
            Err(e) => {
                app.versions_error = true;
                app.error(e);
            }
        });
    }

    pub fn refresh_server(&mut self) {
        self.pinged = Some(Instant::now());
        let address = self.settings.server.clone();
        self.spawn(move || content::ping(&address), |app, status| app.server = Some(status));
    }

    pub fn play(&mut self, join: bool) {
        if self.running || self.busy {
            return;
        }
        let Some(mut instance) = self.selected().cloned() else { return self.error(tr("Lege zuerst eine Instanz an")) };
        let Some(account) = self.account.clone() else {
            self.page = Page::Skin;
            return self.info(tr("Melde dich an, um zu spielen"));
        };
        let settings = self.settings.clone();
        let server = (join && !settings.server.trim().is_empty()).then(|| settings.server.trim().to_string());
        let console = self.console.clone();
        let game = self.game.clone();
        let ready = self.ready.clone();
        let clicked = Instant::now();
        self.launching = Some(clicked);
        self.eaten = 0.0;
        self.bites = 0;
        console.lock().unwrap().clear();
        *ready.lock().unwrap() = None;
        self.task(
            move |progress| {
                let account = auth::refreshed(&account)?;
                crate::client_mod::sync(&instance, settings.client_mod, &progress)?;
                instance.last_played = auth::now();
                let player = mc::Player { name: account.name.clone(), uuid: account.uuid.clone(), token: account.token.clone(), demo: false };
                let launch = mc::prepare(&mut instance, &settings, &player, server.as_deref(), &progress)?;
                progress.set(tr("Minecraft startet"), 0, 0);
                let mut child = Command::new(&launch.java)
                    .args(&launch.args)
                    .current_dir(&launch.dir)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .creation_flags(CREATE_NO_WINDOW | ABOVE_NORMAL_PRIORITY_CLASS)
                    .spawn()
                    .ctx(tr("Java starten"))?;
                let streams: [Option<Box<dyn Read + Send>>; 2] = [child.stdout.take().map(|s| Box::new(s) as _), child.stderr.take().map(|s| Box::new(s) as _)];
                for stream in streams.into_iter().flatten() {
                    let (console, token, ready) = (console.clone(), player.token.clone(), ready.clone());
                    std::thread::spawn(move || {
                        let mut reader = BufReader::new(stream);
                        let mut raw = Vec::new();
                        while reader.read_until(b'\n', &mut raw).is_ok_and(|n| n > 0) {
                            if let Some(line) = mc::log_line(String::from_utf8_lossy(&raw).trim_end()) {
                                if line.contains("Sound engine started") {
                                    ready.lock().unwrap().get_or_insert(clicked.elapsed());
                                }
                                let mut log = console.lock().unwrap();
                                log.push_back(line.replace(&token, "***"));
                                if log.len() > 3000 {
                                    log.pop_front();
                                }
                            }
                            raw.clear();
                        }
                    });
                }
                *game.lock().unwrap() = Some(child);
                Ok((account, instance))
            },
            |app, (account, instance)| {
                app.account = Some(account);
                if let Some(slot) = app.instances.iter_mut().find(|i| i.id == instance.id) {
                    *slot = instance;
                    app.save_instances();
                }
                app.running = true;
                if app.settings.close_on_launch {
                    app.ctx.send_viewport_cmd(ViewportCommand::Close);
                } else if app.settings.hide_on_launch {
                    app.ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                app.watch_game();
            },
        );
    }

    fn watch_game(&mut self) {
        let game = self.game.clone();
        self.spawn(
            move || loop {
                std::thread::sleep(Duration::from_millis(500));
                let mut guard = game.lock().unwrap();
                let Some(child) = guard.as_mut() else { return None };
                match child.try_wait() {
                    Ok(None) => {}
                    status => {
                        *guard = None;
                        return status.ok().flatten();
                    }
                }
            },
            |app, status| {
                app.running = false;
                if app.settings.hide_on_launch {
                    app.ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                }
                if status.is_some_and(|s| !s.success()) {
                    if app.settings.console_on_crash {
                        app.page = Page::Console;
                    }
                    app.error(tr("Minecraft wurde mit einem Fehler beendet, siehe Konsole"));
                }
            },
        );
    }

    pub fn stop_game(&mut self) {
        if let Some(mut child) = self.game.lock().unwrap().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.running = false;
    }

    pub fn start_login(&mut self) {
        let generation = self.login_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let shared = self.login_generation.clone();
        self.login = Some((String::new(), String::new()));
        self.spawn(auth::request_code, move |app, result| match result {
            Ok(code) => app.await_login(code, shared, generation),
            Err(e) => {
                app.login = None;
                app.error(e);
            }
        });
    }

    fn await_login(&mut self, code: DeviceCode, shared: Arc<AtomicU32>, generation: u32) {
        if shared.load(Ordering::SeqCst) != generation {
            return;
        }
        self.login = Some((code.user_code.clone(), code.url.clone()));
        self.ctx.copy_text(code.user_code.clone());
        store::open(&code.url);
        let check = shared.clone();
        self.spawn(
            move || auth::wait_for_login(&code, || check.load(Ordering::SeqCst) != generation),
            move |app, result| {
                if shared.load(Ordering::SeqCst) != generation {
                    return;
                }
                app.login = None;
                match result {
                    Ok(account) => {
                        app.info(tf!("Angemeldet als {}", account.name));
                        app.account = Some(account);
                        app.skin_requested = false;
                    }
                    Err(e) => app.error(e),
                }
            },
        );
    }

    pub fn load_skin(&mut self) {
        let Some(account) = self.account.clone() else { return };
        self.skin_requested = true;
        self.spawn(
            move || -> Result<_> {
                let account = auth::refreshed(&account)?;
                let skin = match auth::skin_url(&account.token)? {
                    Some((url, slim)) => {
                        let png = crate::net::get_bytes(&url)?;
                        let skin = crate::skin3d::Skin::from_png(&png, slim);
                        if skin.is_some() {
                            forget_skin();
                            let _ = store::write_atomic(&skin_cache(slim), &png);
                        }
                        skin
                    }
                    None => None,
                };
                Ok((account, skin))
            },
            |app, result| match result {
                Ok((account, skin)) => {
                    app.account = Some(account);
                    if let Some(skin) = skin {
                        app.slim = skin.slim;
                        app.skin = Arc::new(skin);
                    }
                }
                Err(e) => app.error(e),
            },
        );
    }

    pub fn change_skin(&mut self, file: Option<std::path::PathBuf>) {
        let Some(account) = self.account.clone() else { return };
        let slim = self.slim;
        self.task(
            move |progress| {
                progress.set(tr("Skin ändern"), 0, 0);
                let account = auth::refreshed(&account)?;
                match file {
                    Some(path) => auth::upload_skin(&account.token, &std::fs::read(path).ctx(tr("Skin lesen"))?, slim)?,
                    None => auth::reset_skin(&account.token)?,
                }
                Ok(())
            },
            |app, ()| {
                app.skin_requested = false;
                app.info(tr("Skin geändert"));
            },
        );
    }

    pub fn search(&mut self) {
        self.search_id += 1;
        let id = self.search_id;
        let (query, kind, instance, category, sort, source) = (self.query.clone(), self.kind, self.selected().cloned(), self.category, self.sort, self.source);
        self.searched = Some((kind, instance.as_ref().map(Instance::label).unwrap_or_default(), source));
        self.hits.clear();
        self.searching = true;
        self.search_error = None;
        self.spawn(
            move || {
                if source == Source::CurseForge {
                    return Ok((curseforge::search(&query, kind, instance.as_ref(), sort)?, Default::default()));
                }
                let hits = modrinth::search(&query, kind, instance.as_ref(), category, sort)?;
                let installed = match (&instance, kind) {
                    (Some(i), Kind::Mod | Kind::Shader | Kind::ResourcePack) => modrinth::installed_projects(&i.dir().join(kind.folder())).unwrap_or_default(),
                    _ => Default::default(),
                };
                Ok((hits, installed))
            },
            move |app, result| {
                if app.search_id == id {
                    app.searching = false;
                    match result {
                        Ok((hits, installed)) => {
                            app.hits = hits;
                            app.installed = installed;
                        }
                        Err(e) => app.search_error = Some(e),
                    }
                }
            },
        );
    }

    pub fn check_updates(&mut self, announce: bool) {
        let Some(instance) = self.selected().cloned() else { return };
        self.updates = (instance.id.clone(), 0);
        self.spawn(
            move || Ok((instance.id.clone(), instance.name.clone(), modrinth::count_updates(&instance)?)),
            move |app, result: Result<(String, String, usize)>| {
                if let Ok((id, name, n)) = result {
                    app.updates = (id, n);
                    if announce && n > 0 {
                        app.info(tf!("{n} Mod-Updates für {name}, siehe Mods"; n = n, name = name));
                    }
                }
            },
        );
    }

    pub fn install(&mut self, hit: &Hit) {
        let (project, title, kind, source) = (hit.project_id.clone(), hit.title.clone(), self.kind, self.source);
        if kind == Kind::Modpack {
            return self.choose_pack(
                move |progress| if source == Source::CurseForge { curseforge::modpack_file(&project, progress) } else { modrinth::modpack_file(&project, progress) },
                title,
            );
        }
        let Some(instance) = self.selected().cloned() else { return self.error(tr("Lege zuerst eine Instanz an")) };
        let id = hit.project_id.clone();
        self.task(
            move |progress| if source == Source::CurseForge { curseforge::install(&project, kind, &instance, &progress) } else { modrinth::install(&project, kind, &instance, &progress) },
            move |app, count| {
                app.installed.insert(id);
                app.info(tf!("{title} installiert ({count} Dateien)"; title = title, count = count));
            },
        );
    }

    pub fn update_all(&mut self, instance: Instance) {
        self.task(
            move |p| modrinth::update_mods(&instance, &p).map(|n| (instance.id.clone(), n)),
            |app, (id, n)| {
                app.updates = (id, 0);
                app.info(if n == 0 { tr("Alles aktuell").to_string() } else { tf!("{n} Mods aktualisiert"; n = n) });
            },
        );
    }

    pub fn choose_pack(&mut self, source: impl FnOnce(&Progress) -> Result<std::path::PathBuf> + Send + 'static, name: String) {
        self.task(
            move |progress| {
                let file = source(&progress)?;
                let (title, files) = modrinth::pack_contents(&file)?;
                Ok(PackPick { file, name: if name.is_empty() { title } else { name }, files: files.into_iter().map(|f| (f, true)).collect() })
            },
            |app, pick| app.pack_pick = Some(pick),
        );
    }

    pub fn import_pack(&mut self, pick: PackPick) {
        let skip: std::collections::HashSet<String> = pick.files.iter().filter(|f| !f.1).map(|f| f.0.clone()).collect();
        let (file, name) = (pick.file, pick.name);
        let mut instance = Instance { id: store::new_id(&name, &self.instances), name, ..Default::default() };
        self.task(
            move |progress| {
                match modrinth::import_pack(&file, &mut instance, &skip, &progress) {
                    Ok(skipped) => Ok((instance, skipped)),
                    Err(e) => {
                        let _ = store::recycle(&instance.dir());
                        Err(e)
                    }
                }
            },
            |app, (instance, skipped)| {
                app.settings.selected = instance.id.clone();
                app.info(if skipped == 0 { tf!("{} ist bereit", instance.name) } else { tf!("{name} ist bereit, {n} Dateien gibt es nur auf CurseForge"; name = instance.name, n = skipped) });
                app.instances.push(instance);
                app.save_instances();
                app.save_settings();
                app.page = Page::Home;
            },
        );
    }

    pub fn delete_confirmed(&mut self, confirm: Confirm) {
        match confirm {
            Confirm::DeleteFile(path) => {
                let result = store::recycle(&path);
                self.report(result);
            }
            Confirm::DeleteInstance(id) => {
                let Some(dir) = self.instances.iter().find(|i| i.id == id).map(Instance::dir) else { return };
                if dir.exists()
                    && let Err(e) = store::recycle(&dir)
                {
                    return self.error(e);
                }
                self.instances.retain(|i| i.id != id);
                self.save_instances();
            }
        }
    }

    fn take_screenshot(&mut self, ctx: &egui::Context) {
        let Some((path, started, requested)) = &mut self.shot else { return };
        ctx.request_repaint_after(Duration::from_millis(100));
        if !*requested && started.elapsed() > Duration::from_secs(5) {
            *requested = true;
            let (path, done, repaint) = (path.clone(), self.shot_done.clone(), ctx.clone());
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_array()).collect();
                let _ = image::save_buffer(&path, &bytes, image.width() as u32, image.height() as u32, image::ColorType::Rgba8);
                done.store(true, Ordering::Relaxed);
                repaint.request_repaint();
            })));
        }
        if self.shot_done.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.styled {
            window::round_corners(frame);
            self.styled = true;
        }
        while let Ok(job) = self.rx.try_recv() {
            job(self);
        }
        if self.busy || self.running {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        self.take_screenshot(&ctx);
        if self.page == Page::Home && !self.running && ctx.memory(|m| m.focused().is_none()) && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.play(false);
        }

        let device = theme::device();
        if device {
            let all = ui.max_rect();
            kit::plate(ui.painter(), all);
            kit::plate_edge(ui.painter(), all);
            kit::screws(ui.painter(), all, 13.0);
            kit::groove(ui.painter(), pos2(all.left() + 26.0, 64.0), pos2(all.right() - 26.0, 64.0));
        }
        if !device {
            ui.painter().rect_filled(ui.max_rect(), 0.0, theme::RAIL());
            egui::Panel::left("side").exact_size(212.0).resizable(false).show_separator_line(false).frame(egui::Frame::new()).show(ui, |ui| self.side_bar(ui));
        }
        egui::Panel::top("top")
            .exact_size(if device { 64.0 } else { 40.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(egui::Color32::TRANSPARENT))
            .show(ui, |ui| {
                if device {
                    self.top_bar(ui);
                } else {
                    let bar = ui.max_rect();
                    window::drag_area(ui, bar);
                    window::controls(ui, bar.right_top());
                }
            });
        let sheet = if device {
            egui::Frame::new()
        } else {
            egui::Frame::new().fill(theme::BG()).stroke(egui::Stroke::new(1.0, kit::edge())).corner_radius(12).outer_margin(egui::Margin { left: 0, right: 10, top: 0, bottom: 10 })
        };
        egui::CentralPanel::default().frame(sheet).show(ui, |ui| {
            let side = ((ui.available_width() - 1280.0) / 2.0).max(28.0) as i8;
            let now = ui.input(|i| i.time);
            if self.shown_page != self.page {
                self.shown_page = self.page;
                self.page_since = now;
            }
            let t = if theme::motion(1.0) == 0.0 { 1.0 } else { theme::ease_out(((now - self.page_since) / 0.22) as f32) };
            if t < 1.0 {
                ui.ctx().request_repaint();
            }
            egui::Frame::new().inner_margin(egui::Margin { left: side, right: side, top: 22, bottom: 18 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.multiply_opacity(t);
                ui.add_space((1.0 - t) * 10.0);
                self.page_ui(ui);
            });
        });
        self.status(&ctx);
        self.dialogs(&ctx);
        window::resize_edges(&ctx);
    }
}

impl App {
    fn side_bar(&mut self, ui: &mut egui::Ui) {
        let all = ui.max_rect();
        window::drag_area(ui, Rect::from_min_size(all.min, vec2(all.width(), 58.0)));
        theme::cookie(ui.painter(), pos2(all.left() + 20.0, all.top() + 18.0), 1.5);
        ui.painter().text(pos2(all.left() + 53.0, all.top() + 30.0), Align2::LEFT_CENTER, "Kecks Client", theme::bold(15.0), theme::TEXT());
        let row = |y: f32| Rect::from_min_size(pos2(all.left() + 10.0, y), vec2(all.width() - 20.0, 34.0));
        let pending = self.selected().filter(|i| i.id == self.updates.0).map_or(0, |_| self.updates.1);
        let signs = [(Page::Home, "start"), (Page::Instances, "stapel"), (Page::Mods, "puzzle"), (Page::Discover, "kompass"), (Page::Worlds, "welt"), (Page::Screenshots, "bild"), (Page::Console, "konsole")];
        let mut y = all.top() + 66.0;
        for (page, sign) in signs {
            let name = Page::ALL.iter().find(|p| p.0 == page).map_or("", |p| tr(p.1));
            let r = row(y);
            if kit::flach::nav(ui, r, sign, name, self.page == page).clicked() {
                self.page = page;
            }
            if page == Page::Mods && pending > 0 {
                let text = ui.painter().layout_no_wrap(pending.to_string(), theme::bold(10.5), theme::ON_ACCENT());
                let pill = Rect::from_center_size(r.right_center() - vec2(18.0, 0.0), vec2((text.size().x + 9.0).max(18.0), 17.0));
                ui.painter().rect_filled(pill, 8.5, theme::ACCENT());
                ui.painter().galley(pill.center() - text.size() / 2.0, text, theme::ON_ACCENT());
            }
            y += 37.0;
        }
        if kit::flach::nav(ui, row(all.bottom() - 98.0), "zahnrad", tr("Einstellungen"), self.page == Page::Settings).clicked() {
            self.page = Page::Settings;
        }
        let r = Rect::from_min_size(pos2(all.left() + 10.0, all.bottom() - 58.0), vec2(all.width() - 20.0, 48.0));
        let name = self.account.as_ref().map(|a| a.name.clone());
        if name.is_none() {
            if kit::flach::button(ui, r.shrink2(vec2(0.0, 5.0)), "", tr("Anmelden"), kit::flach::Kind::Main).clicked() {
                self.page = Page::Skin;
            }
            return;
        }
        let name = name.unwrap_or_default();
        let resp = ui.interact(r, ui.scope_id().with("account"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let hot = theme::fade(ui.ctx(), resp.id.with("hover"), resp.hovered() || resp.has_focus(), 0.12);
        let on = theme::fade(ui.ctx(), resp.id.with("active"), self.page == Page::Skin, 0.18);
        let p = ui.painter();
        p.rect_filled(r, 8.0, kit::flach::soft(0.05 * hot + 0.09 * on));
        let c = r.left_center() + vec2(24.0, 0.0);
        p.circle_filled(c, 14.0, theme::ACCENT());
        p.text(c, Align2::CENTER_CENTER, name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default(), theme::bold(14.0), theme::ON_ACCENT());
        kit::flach::clipped(p, r.left_center() + vec2(48.0, -8.0), &name, theme::bold(13.5), r.width() - 58.0, theme::TEXT());
        p.text(r.left_center() + vec2(48.0, 10.0), Align2::LEFT_CENTER, tr("Konto & Skin"), theme::font(11.5), theme::MUTED());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, self.page == Page::Skin, &name));
        if resp.clicked() {
            self.page = Page::Skin;
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let bar = if theme::device() { ui.max_rect().shrink2(vec2(12.0, 0.0)) } else { ui.max_rect() };
        window::drag_area(ui, bar);
        let mid = bar.center().y;
        theme::cookie(ui.painter(), pos2(bar.left() + 22.0, mid - 14.0), 1.75);
        let logo = ui.painter().text(pos2(bar.left() + 60.0, mid + 1.0), Align2::LEFT_CENTER, "Kecks", theme::pixel(20.0), theme::TEXT());
        let logo = ui.painter().text(pos2(logo.right() + 8.0, mid + 1.0), Align2::LEFT_CENTER, "Client", theme::pixel(20.0), theme::ACCENT());

        let right = bar.right() - window::CONTROLS_WIDTH - 10.0;
        let gear = Rect::from_center_size(pos2(right - 20.0, mid), vec2(38.0, 38.0));
        if theme::icon_button(ui, gear, tr("Einstellungen"), self.page == Page::Settings, theme::gear) {
            self.page = Page::Settings;
        }
        let name = self.account.as_ref().map(|a| a.name.clone());
        let chip = theme::account_chip(ui, pos2(gear.left() - 10.0, mid), name.as_deref(), self.page == Page::Skin);
        if chip.clicked() {
            self.page = Page::Skin;
        }
        window::controls(ui, bar.right_top());

        let tabs: Vec<(Page, &str)> = Page::ALL.iter().filter(|p| p.0 != Page::Settings && p.0 != Page::Skin).map(|p| (p.0, tr(p.1))).collect();
        let widths: Vec<f32> = tabs.iter().map(|t| ui.painter().layout_no_wrap(t.1.into(), theme::bold(14.0), theme::TEXT()).size().x + 28.0).collect();
        let total: f32 = widths.iter().sum::<f32>() + 4.0 * (tabs.len() - 1) as f32;
        let (left, right) = (logo.right() + 24.0, chip.rect.left() - 16.0);
        let mut x = (bar.center().x - total / 2.0).clamp(left, (right - total).max(left));
        let rects: Vec<Rect> = widths
            .iter()
            .map(|w| {
                let r = Rect::from_min_size(pos2(x, mid - 17.0), vec2(*w, 34.0));
                x += w + 4.0;
                r
            })
            .collect();
        if let Some(n) = tabs.iter().position(|t| t.0 == self.page) {
            theme::tab_marker(ui, rects[n]);
        }
        let pending = self.selected().filter(|i| i.id == self.updates.0).map_or(0, |_| self.updates.1);
        for ((page, label), rect) in tabs.into_iter().zip(rects) {
            if theme::tab(ui, rect, label, self.page == page) {
                self.page = page;
            }
            if page == Page::Mods && pending > 0 {
                let text = ui.painter().layout_no_wrap(pending.to_string(), theme::bold(10.5), theme::ON_ACCENT());
                let pill = Rect::from_center_size(pos2(rect.right() - 4.0, rect.top() + 4.0), vec2((text.size().x + 9.0).max(17.0), 17.0));
                ui.painter().rect_filled(pill, 8.5, theme::ACCENT());
                ui.painter().galley(pill.center() - text.size() / 2.0, text, theme::ON_ACCENT());
            }
        }
    }

    fn status(&mut self, ctx: &egui::Context) {
        let current = if self.busy {
            let (label, done, total) = self.progress.get();
            let text = if total > 0 { tf!("{label}  {done} / {total}"; label = label, done = done, total = total) } else { label };
            Some((text, theme::TEXT(), Some(if total > 0 { done as f32 / total as f32 } else { -1.0 })))
        } else if let Some((message, error, at)) = &self.toast {
            let (message, error, at) = (message.clone(), *error, *at);
            if at.elapsed() > Duration::from_secs(if error { 20 } else { 6 }) {
                self.toast = None;
                None
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
                Some((message, if error { theme::DANGER() } else { theme::OK() }, None))
            }
        } else if self.running {
            let text = match *self.ready.lock().unwrap() {
                Some(t) => tf!("Minecraft läuft, bereit nach {} s", format!("{:.1}", t.as_secs_f32()).replace('.', ",")),
                None => tr("Minecraft startet").into(),
            };
            Some((text, theme::OK(), None))
        } else {
            None
        };
        let visible = current.is_some();
        if current.is_some() {
            self.pill = current;
        }
        let t = theme::fade(ctx, egui::Id::unique("status-pill"), visible, if visible { 0.22 } else { 0.14 });
        let Some((text, color, progress)) = self.pill.clone() else { return };
        if t <= 0.0 {
            self.pill = None;
            return;
        }
        egui::Area::new(egui::Id::unique("status"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -18.0 + (1.0 - t) * 14.0))
            .order(egui::Order::Foreground)
            .interactable(true)
            .show(ctx, |ui| {
                ui.multiply_opacity(t);
                egui::Frame::new()
                    .fill(theme::HOVER())
                    .stroke(egui::Stroke::new(1.0, theme::LINE()))
                    .corner_radius(20)
                    .inner_margin(egui::Margin::symmetric(18, 10))
                    .shadow(egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: egui::Color32::from_black_alpha(110) })
                    .show(ui, |ui| {
                        ui.set_max_width(620.0);
                        ui.horizontal(|ui| {
                            match progress {
                                Some(f) if f >= 0.0 => {
                                    let shown = theme::glide(ui.ctx(), egui::Id::unique("status-progress"), f, 0.3);
                                    ui.add(egui::ProgressBar::new(shown).desired_width(140.0).desired_height(6.0).fill(theme::ACCENT()));
                                }
                                Some(_) => {
                                    ui.add(egui::Spinner::new().size(14.0).color(theme::ACCENT()));
                                }
                                None => {}
                            }
                            ui.add(egui::Label::new(egui::RichText::new(&text).color(color)).truncate()).on_hover_text(&text);
                        });
                    });
            });
    }
}

fn skin_cache(slim: bool) -> std::path::PathBuf {
    store::ROOT.join(if slim { "skin-slim.png" } else { "skin.png" })
}

fn cached_skin() -> Option<crate::skin3d::Skin> {
    [false, true].into_iter().find_map(|slim| crate::skin3d::Skin::from_png(&std::fs::read(skin_cache(slim)).ok()?, slim))
}

pub fn forget_skin() {
    for slim in [false, true] {
        let _ = std::fs::remove_file(skin_cache(slim));
    }
}
