use eframe::egui::{self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Response, Sense, Stroke, Ui, Vec2, pos2, vec2};
use crate::kit;
use crate::lang::tr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, RwLock};

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg: Color32,
    pub rail: Color32,
    pub card: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub on_accent: Color32,
    pub ok: Color32,
    pub danger: Color32,
    pub top: Color32,
    pub dark: bool,
}

const fn hex(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

#[allow(clippy::too_many_arguments)]
const fn palette(bg: u32, rail: u32, card: u32, hover: u32, line: u32, text: u32, muted: u32, accent: u32, accent_hi: u32, on_accent: u32, top: u32, dark: bool) -> Palette {
    Palette {
        bg: hex(bg),
        rail: hex(rail),
        card: hex(card),
        hover: hex(hover),
        line: hex(line),
        text: hex(text),
        muted: hex(muted),
        accent: hex(accent),
        accent_hi: hex(accent_hi),
        on_accent: hex(on_accent),
        ok: if dark { hex(0x9cd07c) } else { hex(0x4f8f35) },
        danger: if dark { hex(0xe8725e) } else { hex(0xc4472f) },
        top: hex(top),
        dark,
    }
}

const OWN: [(&str, &str, Palette); 12] = [
    ("keks", "Keks", palette(0x17110d, 0x100b08, 0x221913, 0x2e221a, 0x3d2d22, 0xf5eadb, 0xa6907b, 0xe8a95b, 0xf4be78, 0x2b1709, 0x1a130e, true)),
    ("zartbitter", "Zartbitter", palette(0x0d0a09, 0x070505, 0x181210, 0x221a17, 0x30251f, 0xf0e6dc, 0x97857a, 0xd98a4e, 0xe9a06a, 0x1f0f05, 0x120e0c, true)),
    ("milchkeks", "Milchkeks", palette(0xf4ecdf, 0xeadfcd, 0xfffaf2, 0xefe4d3, 0xdccdb6, 0x2a1c12, 0x7c6652, 0xc8742c, 0xb5641f, 0xfffaf2, 0xe9dcc8, false)),
    ("minze", "Minzschoko", palette(0x0f1513, 0x0a0f0d, 0x17201d, 0x1f2b27, 0x2b3a35, 0xe6f2ec, 0x8aa399, 0x7fd1b0, 0x9be0c4, 0x0b2219, 0x121a17, true)),
    ("himbeere", "Himbeere", palette(0x160f11, 0x0f0a0b, 0x21161a, 0x2c1d22, 0x3b2830, 0xf5e6ea, 0xa88c94, 0xee7a98, 0xf596ae, 0x2a0b14, 0x1b1215, true)),
    ("nacht", "Mitternacht", palette(0x111214, 0x0b0c0d, 0x1a1c1f, 0x23262a, 0x2f3338, 0xeceef1, 0x8c929a, 0xe8a95b, 0xf4be78, 0x2b1709, 0x16171a, true)),
    ("geraet", "Gerät", palette(0x25252a, 0x0f0f12, 0x303137, 0x3b3c43, 0x47484f, 0xece9e4, 0xa09fa6, 0xffb891, 0xffcfb2, 0x3a1c0c, 0x303137, true)),
    ("silber", "Silber", palette(0xc6c7cb, 0xf1f1ef, 0xe4e4e7, 0xd3d4d8, 0xb4b5bb, 0x1d1d21, 0x5a5b63, 0xc9561b, 0xb04812, 0xffffff, 0xe4e4e7, false)),
    ("creme", "Creme", palette(0xd9cdb2, 0xf8f2e4, 0xf0e7d2, 0xe2d6bb, 0xc2b494, 0x2c2519, 0x6a604b, 0xc2501f, 0xa84217, 0xfffaf2, 0xf0e7d2, false)),
    ("nussbaum", "Nussbaum", palette(0x5a3620, 0x150e0a, 0x3a281d, 0x4a3325, 0x5f4230, 0xf5e6d2, 0xc2a081, 0xffb454, 0xffca85, 0x2c1704, 0x3a281d, true)),
    ("nachtblau", "Nachtblau", palette(0x202b45, 0x0c101b, 0x2b3858, 0x364670, 0x435486, 0xe6ecf8, 0x9aa8c6, 0x7cc7ff, 0xa6d9ff, 0x08223a, 0x2b3858, true)),
    ("funk", "Funkgrün", palette(0x323d30, 0x0d120c, 0x414e3d, 0x4d5c48, 0x5a6b54, 0xe9efe0, 0xa6b29c, 0xa4f58a, 0xc2fbae, 0x12300a, 0x414e3d, true)),
];

pub const ACCENTS: [u32; 8] = [0xe8a95b, 0xd98a4e, 0xe8725e, 0xee7a98, 0xb79cf0, 0x6fa8f5, 0x7fd1b0, 0x9cd07c];

pub static THEMES: LazyLock<Vec<(&str, &str, Palette)>> = LazyLock::new(|| {
    let own = |id: &str| OWN.iter().any(|t| t.0 == id);
    let shared = kit::PLAIN.iter().filter(|l| !own(l.id)).map(|l| (l.id, l.name, Palette::from_look(l)));
    OWN.into_iter().chain(shared).collect()
});

impl Palette {
    fn from_look(l: &kit::Look) -> Palette {
        let mix = |by: f32| l.plate.lerp_to_gamma(l.text, by);
        Palette {
            bg: l.plate,
            rail: l.well,
            card: l.key,
            hover: l.key.lerp_to_gamma(l.text, 0.07),
            line: mix(0.14),
            text: l.text,
            muted: l.muted,
            accent: l.accent,
            accent_hi: l.accent.lerp_to_gamma(l.text, 0.25),
            on_accent: ink_on(l.accent),
            ok: if l.dark { hex(0x9cd07c) } else { hex(0x3f7d28) },
            danger: if l.dark { hex(0xe8725e) } else { hex(0xc4472f) },
            top: l.key,
            dark: l.dark,
        }
    }

    pub fn look(&self, id: &'static str, name: &'static str) -> kit::Look {
        kit::Look { id, name, plate: self.bg, key: self.card, text: self.text, muted: self.muted, accent: self.accent, well: self.rail, dark: self.dark, flat: true }
    }
}

fn ink_on(c: Color32) -> Color32 {
    let light = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32 > 140.0;
    if light { hex(0x1e130c) } else { Color32::WHITE }
}

static PAL: RwLock<Palette> = RwLock::new(OWN[0].2);
static DEVICE: AtomicBool = AtomicBool::new(false);
static ANIMATE: AtomicBool = AtomicBool::new(true);
static PIXEL: AtomicBool = AtomicBool::new(true);
const DOUGH: Color32 = hex(0xe8a95b);

macro_rules! colors {
    ($($name:ident $field:ident),*) => {$(
        #[allow(non_snake_case)]
        pub fn $name() -> Color32 {
            PAL.read().unwrap().$field
        }
    )*};
}

colors!(BG bg, RAIL rail, CARD card, HOVER hover, LINE line, TEXT text, MUTED muted, ACCENT accent, ACCENT_HI accent_hi, ON_ACCENT on_accent, OK ok, DANGER danger, TOP_HOVER top);

pub fn hex_of(c: Color32) -> u32 {
    (c.r() as u32) << 16 | (c.g() as u32) << 8 | c.b() as u32
}

pub fn resolve(theme: &str, accent: Option<u32>) -> Palette {
    let mut p = THEMES.iter().find(|t| t.0 == theme).map_or(OWN[0].2, |t| t.2);
    if let Some(a) = accent {
        p.accent = hex(a);
        let light = 0.299 * p.accent.r() as f32 + 0.587 * p.accent.g() as f32 + 0.114 * p.accent.b() as f32 > 150.0;
        p.accent_hi = if p.dark { p.accent.lerp_to_gamma(Color32::WHITE, 0.18) } else { p.accent.lerp_to_gamma(Color32::BLACK, 0.12) };
        p.on_accent = if light { hex(0x2b1709) } else { Color32::WHITE };
    }
    p
}

pub fn look(theme: &str) -> Option<&'static kit::Look> {
    let id = if theme == "nachtblau" { "nacht" } else if theme == "nacht" { "" } else { theme };
    kit::LOOKS.iter().find(|l| l.id == id)
}

pub fn device() -> bool {
    DEVICE.load(Ordering::Relaxed)
}

pub fn configure(ctx: &egui::Context, s: &crate::store::Settings) {
    let p = resolve(&s.theme, s.accent);
    *PAL.write().unwrap() = p;
    let look = look(&s.theme);
    DEVICE.store(look.is_some(), Ordering::Relaxed);
    if let Some(l) = look {
        kit::put(kit::Look { accent: p.accent, well: p.rail, key: p.card, ..*l });
    } else {
        kit::put(p.look("normal", ""));
    }
    kit::calm(*REDUCE_MOTION || !s.animations);
    ANIMATE.store(s.animations, Ordering::Relaxed);
    PIXEL.store(s.pixel_titles, Ordering::Relaxed);
    style(ctx);
    ctx.set_zoom_factor(s.zoom.clamp(0.75, 1.5));
}

const COOKIE: [&str; 16] = [
    "................",
    ".....OOOOOO.....",
    "...OOLLLLLLOO...",
    "..OLLLLCCLLLLO..",
    ".OLLLLLCCLLBBBO.",
    ".OLCCLLLLLB.....",
    "OLLCCLLLLLB.....",
    "OLLLLLLCCLLB....",
    "OLLLLLLCCLLLBBBO",
    "OBLCLLLLLLLLLLBO",
    ".OBLLLLLLCCLLBO.",
    ".OBBLLCCLCCLBBO.",
    "..OBBLCCLLLBBO..",
    "...OOBBBBBBOO...",
    ".....OOOOOO.....",
    "................",
];

fn cookie_color(c: u8) -> Option<Color32> {
    match c {
        b'O' => Some(Color32::from_rgb(122, 74, 36)),
        b'L' => Some(DOUGH),
        b'B' => Some(Color32::from_rgb(196, 132, 64)),
        b'C' => Some(Color32::from_rgb(74, 42, 24)),
        _ => None,
    }
}

pub const BITES: [(f32, f32, f32); 8] =
    [(14.5, 2.0, 3.2), (15.5, 11.0, 3.4), (10.5, 15.5, 3.4), (4.0, 15.0, 3.6), (0.0, 10.0, 3.8), (0.5, 3.5, 3.8), (6.5, -0.5, 3.8), (15.0, 8.0, 11.0)];

pub fn cookie(painter: &egui::Painter, min: egui::Pos2, px: f32) {
    cookie_eaten(painter, min, px, 0.0);
}

pub fn cookie_eaten(painter: &egui::Painter, min: egui::Pos2, px: f32, eaten: f32) {
    let taken = eaten.clamp(0.0, 1.0) * BITES.len() as f32;
    for (y, line) in COOKIE.iter().enumerate() {
        for (x, c) in line.bytes().enumerate() {
            let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut edge = false;
            let mut gone = false;
            for (n, (bx, by, r)) in BITES.iter().enumerate() {
                let grow = (taken - n as f32).clamp(0.0, 1.0);
                if grow <= 0.0 {
                    break;
                }
                let d = ((cx - bx).powi(2) + (cy - by).powi(2)).sqrt();
                gone |= d < r * grow;
                edge |= d < r * grow + 1.0;
            }
            if gone {
                continue;
            }
            let c = if edge && c == b'L' { b'B' } else { c };
            if let Some(color) = cookie_color(c) {
                let p = pos2(min.x + x as f32 * px, min.y + y as f32 * px);
                painter.rect_filled(egui::Rect::from_min_size(p, vec2(px + 0.5, px + 0.5)), 0.0, color);
            }
        }
    }
}

pub fn crumbs(painter: &egui::Painter, min: egui::Pos2, px: f32) {
    let bits = [(16.5, 2.0, 1.0, b'L'), (18.5, 5.0, 0.7, b'B'), (17.2, 8.5, 0.5, b'L'), (20.0, 1.0, 0.5, b'C'), (21.0, 6.5, 0.8, b'L')];
    for (x, y, s, c) in bits {
        let color = cookie_color(c).unwrap_or(DOUGH);
        painter.rect_filled(egui::Rect::from_min_size(pos2(min.x + x * px, min.y + y * px), vec2(s * px, s * px)), 0.0, color);
    }
}

pub fn pixel(size: f32) -> FontId {
    if PIXEL.load(Ordering::Relaxed) { FontId::new(size, FontFamily::Name("pixel".into())) } else { bold(size * 0.92) }
}

pub const R_CONTROL: f32 = 8.0;
pub const R_CARD: f32 = 12.0;

static REDUCE_MOTION: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: i32 = 1;
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut _, 0) };
    ok != 0 && on == 0
});

pub fn motion(seconds: f32) -> f32 {
    if *REDUCE_MOTION || !ANIMATE.load(Ordering::Relaxed) { 0.0 } else { seconds }
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4)
}

pub fn fade(ctx: &egui::Context, id: egui::Id, on: bool, seconds: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, motion(seconds), egui::emath::easing::cubic_out)
}

#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    start: f64,
}

pub fn glide(ctx: &egui::Context, id: egui::Id, target: f32, seconds: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let seconds = motion(seconds);
    let mut g = ctx.data(|d| d.get_temp::<Glide>(id)).unwrap_or(Glide { from: target, to: target, start: now });
    let current = |g: &Glide| {
        let t = if seconds <= 0.0 { 1.0 } else { ((now - g.start) as f32 / seconds).clamp(0.0, 1.0) };
        g.from + (g.to - g.from) * ease_out(t)
    };
    if g.to != target {
        g = Glide { from: current(&g), to: target, start: now };
        ctx.data_mut(|d| d.insert_temp(id, g));
    }
    let value = current(&g);
    if value != target {
        ctx.request_repaint();
    }
    value
}

pub fn press_scale(ui: &Ui, resp: &Response) -> f32 {
    let down = resp.is_pointer_button_down_on() && ui.is_enabled();
    1.0 - 0.03 * fade(ui.ctx(), resp.id.with("press"), down, 0.1)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

fn load_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let mut bold = fonts.families[&FontFamily::Proportional].clone();
    for (name, file, family) in [("ui", "segoeui.ttf", FontFamily::Proportional), ("semibold", "seguisb.ttf", FontFamily::Name("bold".into())), ("code", "consola.ttf", FontFamily::Monospace)] {
        let Ok(bytes) = std::fs::read(format!("{windows}\\Fonts\\{file}")) else { continue };
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        if name == "semibold" {
            bold.insert(0, name.into());
        } else {
            fonts.families.get_mut(&family).unwrap().insert(0, name.into());
        }
    }
    fonts.families.insert(FontFamily::Name("bold".into()), bold.clone());
    fonts.font_data.insert("pixel".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fonts/KecksPixel-Regular.ttf"))));
    let mut pixel = vec!["pixel".to_string()];
    pixel.extend(bold);
    fonts.families.insert(FontFamily::Name("pixel".into()), pixel);
    kit::fonts(&mut fonts);
    ctx.set_fonts(fonts);
    kit::load(ctx);
}

pub fn apply(ctx: &egui::Context, settings: &crate::store::Settings) {
    load_fonts(ctx);
    configure(ctx, settings);
}

fn style(ctx: &egui::Context) {
    let dark = PAL.read().unwrap().dark;
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.all_styles_mut(|style| {
        style.visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let v = &mut style.visuals;
        v.panel_fill = BG();
        v.window_fill = CARD();
        v.window_stroke = Stroke::new(1.0, LINE());
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(8);
        v.extreme_bg_color = RAIL();
        v.selection.bg_fill = ACCENT().gamma_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, ACCENT_HI());
        v.hyperlink_color = ACCENT();
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT());
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE());
        for (w, fill) in [(&mut v.widgets.inactive, HOVER()), (&mut v.widgets.hovered, LINE()), (&mut v.widgets.active, LINE()), (&mut v.widgets.open, LINE())] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::NONE;
            w.fg_stroke = Stroke::new(1.0, TEXT());
            w.corner_radius = CornerRadius::same(8);
            w.expansion = 0.0;
        }
        style.spacing.item_spacing = vec2(10.0, 8.0);
        style.spacing.button_padding = vec2(14.0, 7.0);
        style.spacing.interact_size.y = 32.0;
        style.spacing.slider_width = 280.0;
        for (kind, size) in [(egui::TextStyle::Body, 14.0), (egui::TextStyle::Button, 14.0), (egui::TextStyle::Small, 12.0), (egui::TextStyle::Monospace, 12.5)] {
            if let Some(f) = style.text_styles.get_mut(&kind) {
                f.size = size;
            }
        }
    });
}

pub fn button(ui: &mut Ui, label: &str, size: Vec2, primary: bool) -> Response {
    let font = bold(if size.y >= 48.0 { 19.0 } else { 14.0 });
    let galley = ui.painter().layout_no_wrap(label.into(), font, if primary { ON_ACCENT() } else { TEXT() });
    let size = vec2(size.x.max(galley.size().x + 28.0), size.y);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    let hot = fade(ui.ctx(), resp.id.with("hover"), enabled && resp.hovered(), 0.12);
    let (base, high) = if primary { (ACCENT(), ACCENT_HI()) } else { (HOVER(), LINE()) };
    let mut fill = base.lerp_to_gamma(high, hot);
    if !enabled {
        fill = fill.gamma_multiply(0.45);
    }
    let rect = egui::Rect::from_center_size(rect.center(), rect.size() * press_scale(ui, &resp));
    raised(ui.painter(), rect, enabled && resp.is_pointer_button_down_on(), fill, primary);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), R_CONTROL + 2.0, Stroke::new(1.5, ACCENT_HI()), egui::StrokeKind::Outside);
    }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, TEXT());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled && resp.hovered() { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

pub fn raised(p: &egui::Painter, rect: egui::Rect, down: bool, fill: Color32, primary: bool) {
    if !device() {
        let edge = if primary { Stroke::NONE } else { Stroke::new(1.0, kit::edge()) };
        p.rect(rect, R_CONTROL, fill, edge, egui::StrokeKind::Inside);
        return;
    }
    p.add(kit::key_tinted(rect, down, Color32::from_rgb(fill.r(), fill.g(), fill.b())));
    if primary {
        kit::glow(&p.with_clip_rect(rect.expand(14.0).intersect(p.clip_rect())), rect.center_bottom(), rect.width() * 0.5, ACCENT(), 0.10);
    }
}

pub fn slab(p: &egui::Painter, rect: egui::Rect, fill: Color32) {
    if device() {
        kit::card(p, rect, fill);
    } else {
        p.rect(rect, R_CARD, fill, Stroke::new(1.0, kit::edge()), egui::StrokeKind::Inside);
    }
}

pub fn field(ui: &mut Ui, edit: egui::TextEdit) -> Response {
    if !device() {
        return ui.add(edit);
    }
    let under = ui.painter().add(egui::Shape::Noop);
    let resp = ui
        .scope(|ui| {
            ui.visuals_mut().text_edit_bg_color = Some(Color32::TRANSPARENT);
            ui.add(edit)
        })
        .inner;
    ui.painter().set(under, kit::well_shape(resp.rect));
    resp
}

pub fn nav(ui: &mut Ui, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let hot = fade(ui.ctx(), resp.id.with("hover"), resp.hovered() || resp.has_focus(), 0.12);
    let on = fade(ui.ctx(), resp.id.with("active"), active, 0.18);
    if device() {
        if on > 0.0 || hot > 0.0 {
            ui.painter().add(kit::key_shape(rect.shrink2(vec2(2.0, 1.0)), resp.is_pointer_button_down_on(), 0.0, on));
        }
    } else {
        ui.painter().rect_filled(rect, R_CONTROL, kit::flach::soft(0.05 * hot + 0.09 * on));
    }
    let color = MUTED().lerp_to_gamma(TEXT(), on.max(hot * 0.6));
    ui.painter().text(pos2(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, label, bold(13.5), color);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

pub struct Card(egui::Frame);

pub fn card() -> Card {
    Card(egui::Frame::new().fill(CARD()).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(16)))
}

impl Card {
    pub fn stroke(self, stroke: Stroke) -> Self {
        Self(self.0.stroke(stroke))
    }

    pub fn inner_margin(self, margin: egui::Margin) -> Self {
        Self(self.0.inner_margin(margin))
    }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        if !device() {
            let edge = if self.0.stroke.width > 0.0 { self.0.stroke } else { Stroke::new(1.0, kit::edge()) };
            return self.0.stroke(edge).show(ui, body);
        }
        let ring = self.0.stroke;
        let under = ui.painter().add(egui::Shape::Noop);
        let shown = self.0.fill(Color32::TRANSPARENT).stroke(Stroke::new(ring.width, Color32::TRANSPARENT)).show(ui, body);
        let rect = shown.response.rect;
        let mut shapes = vec![kit::card_shape(rect, CARD())];
        if ring.width > 0.0 && ring.color != CARD() {
            shapes.push(egui::epaint::RectShape::stroke(rect, 7.0, ring, egui::StrokeKind::Inside).into());
        }
        ui.painter().set(under, egui::Shape::Vec(shapes));
        shown
    }
}

pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(42.0, 24.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = fade(ui.ctx(), resp.id, *on, 0.16);
    let fill = LINE().lerp_to_gamma(ACCENT(), t);
    let fill = if resp.hovered() { fill.gamma_multiply(1.12) } else { fill };
    if device() {
        kit::slide(ui.painter(), rect.shrink2(vec2(0.0, 1.0)), t, f32::from(resp.hovered()));
    } else {
        ui.painter().rect_filled(rect, 12.0, fill);
        let knob = pos2(rect.left() + 12.0 + t * 18.0, rect.center().y);
        ui.painter().circle_filled(knob, 8.0, if PAL.read().unwrap().dark { Color32::WHITE.lerp_to_gamma(ON_ACCENT(), t) } else { Color32::WHITE });
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 14.0, Stroke::new(1.5, ACCENT_HI()), egui::StrokeKind::Outside);
    }
    let value = *on;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, value, label));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn setting<R>(ui: &mut Ui, title: &str, desc: &str, control: impl FnOnce(&mut Ui) -> R) -> R {
    let height = if desc.is_empty() { 34.0 } else { 48.0 };
    if ui.cursor().top() > ui.min_rect().top() + 1.0 {
        let y = ui.cursor().top() + 2.0;
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, HOVER()));
        ui.add_space(5.0);
    }
    let width = ui.available_width();
    let inner = ui
        .allocate_ui_with_layout(vec2(width, height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_size(vec2(width, height));
            let text_width = (width - 300.0).max(150.0);
            if desc.is_empty() {
                ui.allocate_ui_with_layout(vec2(text_width, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(text_width);
                    ui.label(egui::RichText::new(title).font(bold(14.0)));
                });
            } else {
                ui.vertical(|ui| {
                    ui.set_width(text_width);
                    ui.label(egui::RichText::new(title).font(bold(14.0)));
                    ui.add(egui::Label::new(egui::RichText::new(desc).color(MUTED()).size(12.5)).wrap());
                });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control).inner
        })
        .inner;
    inner
}

pub fn chip(ui: &mut Ui, label: &str, active: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(label.into(), bold(13.5), TEXT());
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(28.0, 16.0), Sense::click());
    let hot = fade(ui.ctx(), resp.id.with("hover"), resp.hovered() && !active, 0.12);
    let on = fade(ui.ctx(), resp.id.with("active"), active, 0.18);
    if device() {
        ui.painter().add(kit::key_shape(rect.shrink(1.0), resp.is_pointer_button_down_on(), hot, on));
    } else {
        ui.painter().rect_filled(rect, R_CONTROL, kit::flach::soft(0.05 * hot + 0.12 * on));
    }
    let color = MUTED().lerp_to_gamma(TEXT(), hot).lerp_to_gamma(TEXT(), on);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, active, label));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn toggle_setting(ui: &mut Ui, title: &str, desc: &str, on: &mut bool) -> bool {
    setting(ui, title, desc, |ui| switch(ui, on, title).changed())
}

pub fn section(ui: &mut Ui, title: &str, desc: &str, body: impl FnOnce(&mut Ui)) {
    ui.label(egui::RichText::new(title).font(pixel(20.0)));
    if !desc.is_empty() {
        ui.label(egui::RichText::new(desc).color(MUTED()));
    }
    ui.add_space(6.0);
    card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        body(ui);
    });
    ui.add_space(18.0);
}

pub fn tab(ui: &mut Ui, rect: egui::Rect, label: &str, active: bool) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(("tab", label)), Sense::click());
    let hot = fade(ui.ctx(), resp.id.with("hover"), (resp.hovered() || resp.has_focus()) && !active, 0.12);
    if !device() {
        ui.painter().rect_filled(rect, R_CONTROL, Color32::TRANSPARENT.lerp_to_gamma(TOP_HOVER(), hot));
    }
    let on = fade(ui.ctx(), resp.id.with("active"), active, 0.2);
    let color = MUTED().lerp_to_gamma(TEXT(), on.max(hot * 0.6));
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, bold(14.0), color);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, active, label));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

pub fn tab_marker(ui: &Ui, rect: egui::Rect) {
    let ctx = ui.ctx();
    let id = egui::Id::unique("tab-marker");
    let x = glide(ctx, id.with("x"), rect.center().x, 0.28);
    let w = glide(ctx, id.with("w"), rect.width(), 0.28);
    let pill = egui::Rect::from_center_size(pos2(x, rect.center().y), vec2(w, rect.height()));
    if device() {
        ui.painter().add(kit::key_shape(pill, false, 0.0, 1.0));
        return;
    }
    ui.painter().rect_filled(pill, R_CONTROL, CARD());
    ui.painter().rect_filled(egui::Rect::from_center_size(pos2(x, rect.bottom() + 6.0), vec2(18.0, 3.0)), 2.0, ACCENT());
}

pub fn gear(painter: &egui::Painter, center: egui::Pos2, color: Color32) {
    let (root, tip) = (6.6, 9.4);
    let mut points = Vec::with_capacity(40);
    for n in 0..8 {
        let base = n as f32 * std::f32::consts::FRAC_PI_4;
        for (offset, radius) in [(-0.27, root), (-0.17, tip), (0.17, tip), (0.27, root), (0.39, root)] {
            let a = base + offset;
            points.push(center + vec2(a.cos(), a.sin()) * radius);
        }
    }
    let stroke = Stroke::new(1.7, color);
    painter.add(egui::epaint::PathShape::closed_line(points, stroke));
    painter.circle_stroke(center, 3.0, stroke);
}

pub fn icon_button(ui: &mut Ui, rect: egui::Rect, label: &str, active: bool, icon: impl FnOnce(&egui::Painter, egui::Pos2, Color32)) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(("icon", label)), Sense::click());
    let hot = fade(ui.ctx(), resp.id.with("hover"), resp.hovered() || resp.has_focus(), 0.12);
    let on = fade(ui.ctx(), resp.id.with("active"), active, 0.2);
    let rect = egui::Rect::from_center_size(rect.center(), rect.size() * press_scale(ui, &resp));
    if device() {
        ui.painter().add(kit::key_shape(rect.shrink(1.0), resp.is_pointer_button_down_on(), hot, on));
    } else {
        ui.painter().rect_filled(rect, R_CONTROL, Color32::TRANSPARENT.lerp_to_gamma(TOP_HOVER(), hot).lerp_to_gamma(CARD(), on));
    }
    icon(ui.painter(), rect.center(), MUTED().lerp_to_gamma(TEXT(), hot).lerp_to_gamma(ACCENT(), on));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    resp.on_hover_text(label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

pub fn account_chip(ui: &mut Ui, right_center: egui::Pos2, name: Option<&str>, active: bool) -> Response {
    let label = name.unwrap_or(tr("Anmelden"));
    let galley = ui.painter().layout_no_wrap(label.into(), bold(13.5), TEXT());
    let width = galley.size().x + if name.is_some() { 50.0 } else { 28.0 };
    let rect = egui::Rect::from_min_size(pos2(right_center.x - width, right_center.y - 17.0), vec2(width, 34.0));
    let resp = ui.interact(rect, ui.scope_id().with("account"), Sense::click());
    let hot = fade(ui.ctx(), resp.id.with("hover"), resp.hovered() || resp.has_focus() || active, 0.12);
    let fill = if name.is_some() { TOP_HOVER().lerp_to_gamma(CARD(), hot) } else { ACCENT().lerp_to_gamma(ACCENT_HI(), hot) };
    let rect = egui::Rect::from_center_size(rect.center(), rect.size() * press_scale(ui, &resp));
    if device() {
        ui.painter().add(kit::key_tinted(rect, resp.is_pointer_button_down_on(), fill));
    } else {
        ui.painter().rect_filled(rect, rect.height() / 2.0, fill);
    }
    if let Some(name) = name {
        let avatar = pos2(rect.left() + 19.0, rect.center().y);
        ui.painter().circle_filled(avatar, 12.0, ACCENT());
        let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        ui.painter().text(avatar, Align2::CENTER_CENTER, initial, bold(13.0), ON_ACCENT());
        ui.painter().galley(pos2(rect.left() + 38.0, rect.center().y - galley.size().y / 2.0), galley, TEXT());
    } else {
        let text = ui.painter().layout_no_wrap(label.into(), bold(13.5), ON_ACCENT());
        ui.painter().galley(rect.center() - text.size() / 2.0, text, ON_ACCENT());
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
