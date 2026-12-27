#![allow(dead_code)]
use super::stoff;
use super::themen::PLAIN;
use eframe::egui::{self, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};
use std::sync::RwLock;

#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub id: &'static str,
    pub name: &'static str,
    pub plate: Color32,
    pub key: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub well: Color32,
    pub dark: bool,
}

pub(super) const fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub(super) const fn look(id: &'static str, name: &'static str, plate: u32, key: u32, text: u32, muted: u32, accent: u32, well: u32, dark: bool) -> Look {
    Look { id, name, plate: hex(plate), key: hex(key), text: hex(text), muted: hex(muted), accent: hex(accent), well: hex(well), dark }
}

pub fn find(id: &str) -> &'static Look {
    let id = if id == "ozean" { "tokyo" } else { id };
    PLAIN.iter().find(|l| l.id == id).unwrap_or(&PLAIN[0])
}

pub fn keep(theme: &str, other: &str) -> String {
    let known = |id: &&str| *id == "ozean" || PLAIN.iter().any(|l| l.id == *id);
    [theme, other].into_iter().find(known).unwrap_or(PLAIN[0].id).into()
}

static CALM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LOOK: RwLock<Look> = RwLock::new(PLAIN[0]);

pub fn set(id: &str) {
    *LOOK.write().unwrap() = *find(id);
}

pub fn calm(on: bool) {
    CALM.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_calm() -> bool {
    CALM.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn pace(time: f32) -> f32 {
    if is_calm() { 0.0 } else { time }
}

pub fn put(look: Look) {
    *LOOK.write().unwrap() = look;
}

pub fn now() -> Look {
    *LOOK.read().unwrap()
}

pub fn edge() -> Color32 {
    if now().dark { Color32::from_white_alpha(18) } else { Color32::from_black_alpha(26) }
}

pub fn on_accent() -> Color32 {
    let c = now().accent;
    if 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32 > 140.0 { hex(0x1e130c) } else { Color32::WHITE }
}

pub fn plate(p: &Painter, rect: Rect) {
    p.rect_filled(rect, 0.0, now().plate);
}

pub fn well_shape(rect: Rect) -> Shape {
    stoff::deep(rect, 8.0, now().well)
}

pub fn well(p: &Painter, rect: Rect) {
    p.add(well_shape(rect));
}

pub fn bezel(p: &Painter, rect: Rect) {
    stoff::frame(p, rect);
}

pub fn card(p: &Painter, rect: Rect, tint: Color32) {
    p.add(card_shape(rect, tint));
}

pub fn card_shape(rect: Rect, tint: Color32) -> Shape {
    stoff::face(rect, 9.0, tint, false)
}

pub fn groove(p: &Painter, a: Pos2, b: Pos2) {
    let down = if (a.x - b.x).abs() < 0.5 { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) };
    p.line_segment([a, b], Stroke::new(1.0, Color32::from_black_alpha(if !now().dark { 36 } else { 130 })));
    p.line_segment([a + down, b + down], Stroke::new(1.0, Color32::from_white_alpha(if now().dark { 26 } else { 120 })));
}

pub fn lamp(p: &Painter, center: Pos2, big: bool, color: Color32, power: f32) {
    p.circle_filled(center, if big { 6.0 } else { 4.0 }, now().muted.gamma_multiply(0.35).lerp_to_gamma(color, power.min(1.0)));
}

pub fn caps(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("geraet".into()))
}

pub fn thin(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("normal".into()))
}

pub fn spaced(p: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) -> Rect {
    p.text(at, anchor, text, if size < 13.0 { thin(size + 1.5) } else { caps(size + 1.5) }, color)
}

pub fn label(p: &Painter, at: Pos2, text: &str) -> Rect {
    spaced(p, at, Align2::CENTER_CENTER, text, 10.5, now().text.gamma_multiply(0.82))
}

pub fn heading(p: &Painter, center: Pos2, width: f32, text: &str) {
    let left = pos2(center.x - width / 2.0, center.y);
    let r = spaced(p, left, Align2::LEFT_CENTER, text, 13.5, now().text);
    groove(p, pos2(r.right() + 12.0, center.y + 1.0), pos2(left.x + width, center.y + 1.0));
}

pub fn digits(p: &Painter, min: Pos2, text: &str, height: f32) -> f32 {
    p.text(min + vec2(0.0, height / 2.0), Align2::LEFT_CENTER, text, caps(height * 0.82), now().text).width()
}

pub fn dial(ui: &mut Ui, center: Pos2, id: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, step: f32, big: bool) -> Response {
    let ring = if big { 55.5 } else { 35.5 };
    let rect = Rect::from_center_size(center, Vec2::splat(ring * 2.0 + 10.0));
    let mut resp = ui.interact(rect, ui.scope_id().with(id), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeVertical);
    let (lo, hi) = (*range.start(), *range.end());
    let before = *value;
    let mut free = ui.data(|d| d.get_temp::<f32>(resp.id)).unwrap_or(*value);
    if resp.drag_started() {
        free = *value;
    }
    if resp.dragged() {
        let d = resp.drag_delta();
        free = (free + (d.x - d.y) / 170.0 * (hi - lo)).clamp(lo, hi);
        *value = (free / step).round() * step;
    }
    ui.data_mut(|d| d.insert_temp(resp.id, free));
    if resp.hovered() {
        let wheel = ui.input(|i| i.smooth_scroll_delta().y);
        let pile = ui.data(|d| d.get_temp::<f32>(resp.id.with("rad"))).unwrap_or(0.0) + wheel;
        let ticks = (pile / 40.0).trunc();
        ui.data_mut(|d| d.insert_temp(resp.id.with("rad"), pile - ticks * 40.0));
        *value += ticks * step;
    }
    if resp.has_focus() {
        let keys = ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32);
        *value += keys * step;
    }
    *value = value.clamp(lo, hi);
    if *value != before {
        resp.mark_changed();
    }
    let shown = ui.ctx().animate_value_with_time(resp.id.with("z"), (*value - lo) / (hi - lo), pace(0.09));
    let l = now();
    let p = ui.painter();
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() || resp.dragged(), pace(0.12));
    stoff::turn(p, center, if big { 42.0 } else { 28.0 }, shown, hot);
    if resp.has_focus() {
        p.circle_stroke(center, ring + 9.0, Stroke::new(1.0, l.accent));
    }
    let v = *value as f64;
    resp.widget_info(|| egui::WidgetInfo::slider(true, v, id));
    resp
}

pub fn lever(ui: &mut Ui, center: Pos2, on: &mut bool, name: &str) -> Response {
    let rect = Rect::from_center_size(center - vec2(0.0, 14.0), vec2(44.0, 96.0));
    let mut resp = ui.interact(rect, ui.scope_id().with(("hebel", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, pace(0.11));
    stoff::toggle(ui.painter(), Rect::from_center_size(center - vec2(0.0, 8.0), vec2(44.0, 24.0)), t, f32::from(resp.hovered()));
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0, now().accent), egui::StrokeKind::Outside);
    }
    let state = *on;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state, name));
    resp
}

pub fn key_shape(rect: Rect, down: bool, hover: f32, on: f32) -> Shape {
    let l = now();
    let toward = if l.dark { Color32::WHITE } else { l.muted };
    stoff::lit(rect, 7.0, l.key.lerp_to_gamma(toward, 0.07 * hover), down, on)
}

pub fn key_tinted(rect: Rect, down: bool, tint: Color32) -> Shape {
    stoff::face(rect, 7.0, tint, down)
}

pub fn slide(p: &Painter, rect: Rect, on: f32, hover: f32) {
    stoff::toggle(p, Rect::from_center_size(rect.center(), vec2(rect.width().min(44.0), rect.height().min(24.0))), on, hover);
}

pub fn meter(p: &Painter, rect: Rect, value: f32, color: Color32) {
    stoff::track(p, rect, value, color);
}

pub fn key(ui: &mut Ui, rect: Rect, id: impl egui::AsIdSalt, lit: bool, paint: impl FnOnce(&Painter, Rect, Color32)) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() || resp.has_focus(), pace(0.12));
    let on = ui.ctx().animate_bool_with_time(resp.id.with("l"), lit, pace(0.18));
    let down = resp.is_pointer_button_down_on();
    let l = now();
    ui.painter().add(key_shape(rect, down, hover, on));
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 7.0, Stroke::new(1.0, l.accent), egui::StrokeKind::Inside);
    }
    paint(ui.painter(), rect, l.text.gamma_multiply(0.72).lerp_to_gamma(l.text, hover).lerp_to_gamma(l.accent, on));
    resp
}

pub fn key_text(ui: &mut Ui, rect: Rect, text: &str, lit: bool) -> Response {
    let resp = key(ui, rect, text, lit, |p, r, c| {
        spaced(p, r.center(), Align2::CENTER_CENTER, text, 10.5, c);
    });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, lit, text));
    resp
}

pub fn tab(ui: &mut Ui, rect: Rect, name: &str, on: bool) -> Response {
    let resp = ui.interact(rect, ui.scope_id().with(("reiter", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() || resp.has_focus(), pace(0.12));
    let lit = ui.ctx().animate_bool_with_time(resp.id.with("l"), on, pace(0.18));
    let (l, p) = (now(), ui.painter());
    if lit > 0.5 {
        p.add(key_shape(rect, false, hover, lit));
    } else {
        p.rect_filled(rect, 7.0, l.text.gamma_multiply(0.05 * hover));
    }
    if resp.has_focus() {
        p.rect_stroke(rect, 7.0, Stroke::new(1.0, l.accent), egui::StrokeKind::Inside);
    }
    spaced(p, rect.center(), Align2::CENTER_CENTER, name, 11.5, l.muted.lerp_to_gamma(l.text, hover * 0.6).lerp_to_gamma(l.accent, lit));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    resp
}

pub fn title(p: &Painter, left: Pos2, second: &str) {
    let r = spaced(p, left, Align2::LEFT_CENTER, "Kecks", 15.5, now().text);
    spaced(p, pos2(r.right() + 5.0, left.y), Align2::LEFT_CENTER, second, 15.5, now().accent);
}

pub fn round_button(ui: &Ui, p: &Painter, center: Pos2, name: &str, hover: bool) {
    let t = ui.ctx().animate_bool_with_time(ui.scope_id().with(("rund", name)), hover, pace(0.12));
    let l = now();
    let close = name == "zu";
    p.add(stoff::knob(center, 12.5, t));
    if close {
        p.circle_filled(center, 11.5, hex(0xd8432f).gamma_multiply(t));
    }
    let ink = Stroke::new(1.3, l.muted.lerp_to_gamma(if close { Color32::WHITE } else { l.text }, t));
    match name {
        "zu" => {
            p.line_segment([center + vec2(-3.6, -3.6), center + vec2(3.6, 3.6)], ink);
            p.line_segment([center + vec2(-3.6, 3.6), center + vec2(3.6, -3.6)], ink);
        }
        "gross" => {
            p.rect_stroke(Rect::from_center_size(center, Vec2::splat(7.5)), 1.5, ink, egui::StrokeKind::Middle);
        }
        _ => {
            p.line_segment([center - vec2(4.0, 0.0), center + vec2(4.0, 0.0)], ink);
        }
    }
}

pub fn needle(p: &Painter, rect: Rect, value: f32, name: &str) {
    let c = rect.center_bottom() - vec2(0.0, 12.0);
    stoff::ticks(p, c, -1.5, 1.5, 21, (32.0, 40.0), value.clamp(0.0, 1.0));
    spaced(p, c - vec2(0.0, 5.0), Align2::CENTER_CENTER, name, 10.0, now().text);
}

pub fn cassette(p: &Painter, rect: Rect, lit: f32, hover: f32) -> (Rect, Rect) {
    let l = now();
    p.add(stoff::lit(rect, 9.0, l.key.lerp_to_gamma(if l.dark { Color32::WHITE } else { l.muted }, 0.08 * hover), false, lit));
    let split = rect.bottom() - 34.0;
    (Rect::from_min_max(rect.min + vec2(6.0, 6.0), pos2(rect.right() - 6.0, split)), Rect::from_min_max(pos2(rect.left() + 1.0, split + 4.0), rect.max))
}

pub fn fonts(fonts: &mut egui::FontDefinitions) {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let family = FontFamily::Name("geraet".into());
    let mut names = Vec::new();
    for (name, file) in [("geraet", "seguisb.ttf"), ("geraet2", "segoeui.ttf")] {
        if let Ok(b) = std::fs::read(format!("{dir}\\Fonts\\{file}")) {
            fonts.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
            names.push(name.to_string());
        }
    }
    names.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    let mut thin = names.clone();
    thin.retain(|n| n != "geraet");
    fonts.families.insert(FontFamily::Name("normal".into()), thin);
    fonts.families.insert(family, names);
}
