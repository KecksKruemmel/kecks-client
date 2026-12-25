#![allow(dead_code)]
use super::parts::{ATLAS, PARTS, SIGNS};
use super::themen::PLAIN;
use eframe::egui::{self, Align2, Color32, ColorImage, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};
use std::sync::{OnceLock, RwLock};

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
    pub flat: bool,
}

pub(super) const fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub(super) const fn look(id: &'static str, name: &'static str, plate: u32, key: u32, text: u32, muted: u32, accent: u32, well: u32, dark: bool) -> Look {
    Look { id, name, plate: hex(plate), key: hex(key), text: hex(text), muted: hex(muted), accent: hex(accent), well: hex(well), dark, flat: false }
}

pub const LOOKS: [Look; 6] = [
    look("geraet", "Gerät", 0x25252a, 0x303137, 0xece9e4, 0x96959c, 0xffb891, 0x0d0d10, true),
    look("silber", "Silber", 0xc6c7cb, 0xe4e4e7, 0x1d1d21, 0x5d5e66, 0xff8a4c, 0x121215, false),
    look("creme", "Creme", 0xd9cdb2, 0xf0e7d2, 0x2c2519, 0x6f6550, 0xff7a4a, 0x17130e, false),
    look("nussbaum", "Nussbaum", 0x5a3620, 0x2c211b, 0xf5e6d2, 0xc2a081, 0xffb454, 0x110b08, true),
    look("nacht", "Nachtblau", 0x202b45, 0x2b3858, 0xe6ecf8, 0x92a0bd, 0x7cc7ff, 0x0a0e18, true),
    look("funk", "Funkgrün", 0x323d30, 0x414e3d, 0xe9efe0, 0x9fab95, 0xa4f58a, 0x0b100a, true),
];

pub fn find(id: &str) -> &'static Look {
    let id = if id == "ozean" { "tokyo" } else { id };
    PLAIN.iter().chain(&LOOKS).find(|l| l.id == id).unwrap_or(&PLAIN[0])
}

struct Kit {
    atlas: TextureHandle,
    plate: TextureHandle,
}

static KIT: OnceLock<Kit> = OnceLock::new();
static CALM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LOOK: RwLock<Look> = RwLock::new(LOOKS[0]);

fn picture(bytes: &[u8]) -> ColorImage {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    let size = [info.width as usize, info.height as usize];
    match info.color_type {
        png::ColorType::Rgba => ColorImage::from_rgba_unmultiplied(size, &data),
        _ => ColorImage::from_gray(size, &data),
    }
}

pub fn load(ctx: &egui::Context) {
    let soft = TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
    KIT.get_or_init(|| Kit { atlas: ctx.load_texture("teile", picture(include_bytes!("atlas.png")), soft), plate: ctx.load_texture("platte", picture(include_bytes!("platte.png")), TextureOptions::LINEAR) });
}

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

pub fn flat() -> bool {
    now().flat
}

pub fn case(text: &str) -> String {
    if flat() { text.to_owned() } else { super::sprache::upper(text) }
}

pub fn edge() -> Color32 {
    if now().dark { Color32::from_white_alpha(18) } else { Color32::from_black_alpha(26) }
}

pub fn on_accent() -> Color32 {
    let c = now().accent;
    if 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32 > 140.0 { hex(0x1e130c) } else { Color32::WHITE }
}

fn part(name: &str) -> (Rect, Vec2) {
    let p = PARTS.iter().find(|p| p.0 == name).unwrap().1;
    let uv = Rect::from_min_max(pos2(p[0] / ATLAS[0], p[1] / ATLAS[1]), pos2((p[0] + p[2]) / ATLAS[0], (p[1] + p[3]) / ATLAS[1]));
    (uv, vec2(p[2], p[3]) / 2.0)
}

fn atlas() -> egui::TextureId {
    KIT.get().unwrap().atlas.id()
}

pub fn stamp(p: &Painter, name: &str, center: Pos2, scale: f32, tint: Color32) {
    let (uv, size) = part(name);
    p.image(atlas(), Rect::from_center_size(center, size * scale), uv, tint);
}

pub fn fill(p: &Painter, name: &str, rect: Rect, tint: Color32) {
    p.image(atlas(), rect, part(name).0, tint);
}

fn nine(p: &Painter, name: &str, rect: Rect, corner: f32, tint: Color32, hollow: bool) {
    p.add(nine_shape(name, rect, corner, tint, hollow));
}

fn nine_shape(name: &str, rect: Rect, corner: f32, tint: Color32, hollow: bool) -> Shape {
    let (uv, size) = part(name);
    let c = corner.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let xs = [rect.left(), rect.left() + c, rect.right() - c, rect.right()];
    let ys = [rect.top(), rect.top() + c, rect.bottom() - c, rect.bottom()];
    let (cu, cv) = (corner / size.x * uv.width(), corner / size.y * uv.height());
    let mid = |long: f32, part: f32, uv: f32| (long - 2.0 * c).min(part - 2.0 * corner).max(0.0) / part * uv;
    let us = [[uv.left(), uv.left() + cu], [uv.left() + cu, uv.left() + cu + mid(rect.width(), size.x, uv.width())], [uv.right() - cu, uv.right()]];
    let vs = [[uv.top(), uv.top() + cv], [uv.top() + cv, uv.top() + cv + mid(rect.height(), size.y, uv.height())], [uv.bottom() - cv, uv.bottom()]];
    let mut mesh = Mesh::with_texture(atlas());
    for i in 0..3 {
        for j in 0..3 {
            if hollow && i == 1 && j == 1 {
                continue;
            }
            mesh.add_rect_with_uv(Rect::from_min_max(pos2(xs[i], ys[j]), pos2(xs[i + 1], ys[j + 1])), Rect::from_min_max(pos2(us[i][0], vs[j][0]), pos2(us[i][1], vs[j][1])), tint);
        }
    }
    Shape::mesh(mesh)
}

fn lift(c: Color32, by: f32) -> Color32 {
    let by = (by / 0.8).min(255.0 / c.r().max(c.g()).max(c.b()).max(1) as f32);
    let f = |v: u8| (v as f32 * by).round() as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

pub fn plate(p: &Painter, rect: Rect) {
    if flat() {
        p.rect_filled(rect, 0.0, now().plate);
        return;
    }
    let kit = KIT.get().unwrap();
    p.image(kit.plate.id(), rect, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), lift(now().plate, 1.0));
}

pub fn plate_edge(p: &Painter, rect: Rect) {
    let l = now();
    if l.flat {
        return;
    }
    let (hi, lo) = if l.dark { (70, 120) } else { (190, 70) };
    p.line_segment([rect.left_top() + vec2(0.0, 0.5), rect.right_top() + vec2(0.0, 0.5)], Stroke::new(1.0, Color32::from_white_alpha(hi)));
    p.line_segment([rect.left_bottom() - vec2(0.0, 0.5), rect.right_bottom() - vec2(0.0, 0.5)], Stroke::new(1.0, Color32::from_black_alpha(lo)));
}

pub fn screws(p: &Painter, rect: Rect, inset: f32) {
    if flat() {
        return;
    }
    for c in [rect.left_top() + vec2(inset, inset), rect.right_top() + vec2(-inset, inset), rect.left_bottom() + vec2(inset, -inset), rect.right_bottom() - vec2(inset, inset)] {
        stamp(p, "schraube", c, 0.8, Color32::WHITE);
    }
}

pub fn well_shape(rect: Rect) -> Shape {
    if flat() {
        return Shape::Rect(egui::epaint::RectShape::new(rect, 8.0, now().well, Stroke::new(1.0, edge()), egui::StrokeKind::Inside));
    }
    let inner = rect.shrink(1.0);
    Shape::Vec(vec![nine_shape("mulde", rect.expand(11.0), 24.0, Color32::WHITE, true), Shape::rect_filled(inner, 7.0, now().well), nine_shape("tiefe", inner, 16.0, Color32::from_white_alpha(if now().dark { 170 } else { 70 }), true)])
}

pub fn well(p: &Painter, rect: Rect) {
    p.add(well_shape(rect));
}

pub fn bezel(p: &Painter, rect: Rect) {
    if flat() {
        p.rect_stroke(rect, 4.0, Stroke::new(1.0, edge()), egui::StrokeKind::Outside);
        return;
    }
    nine(p, "rahmen", rect.expand(19.0), 34.0, Color32::WHITE, true);
}

pub fn card(p: &Painter, rect: Rect, tint: Color32) {
    p.add(card_shape(rect, tint));
}

pub fn card_shape(rect: Rect, tint: Color32) -> Shape {
    if flat() {
        return Shape::Rect(egui::epaint::RectShape::new(rect, 8.0, tint, Stroke::new(1.0, edge()), egui::StrokeKind::Inside));
    }
    nine_shape("karte", rect.expand(10.0), 24.0, lift(tint, 1.0), false)
}

pub fn groove(p: &Painter, a: Pos2, b: Pos2) {
    if flat() {
        p.line_segment([a, b], Stroke::new(1.0, edge()));
        return;
    }
    let down = if (a.x - b.x).abs() < 0.5 { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) };
    p.line_segment([a, b], Stroke::new(1.0, Color32::from_black_alpha(130)));
    p.line_segment([a + down, b + down], Stroke::new(1.0, Color32::from_white_alpha(if now().dark { 26 } else { 120 })));
}

fn glow_tint(color: Color32, power: f32) -> Color32 {
    let c = color.to_normalized_gamma_f32();
    let a = power.min(1.0);
    Color32::from_rgba_premultiplied((c[0] * a * 255.0) as u8, (c[1] * a * 255.0) as u8, (c[2] * a * 255.0) as u8, (a * if now().dark { 0.0 } else { 90.0 }) as u8)
}

pub fn glow(p: &Painter, center: Pos2, radius: f32, color: Color32, power: f32) {
    if power > 0.01 && !flat() {
        fill(p, "schein", Rect::from_center_size(center, Vec2::splat(radius * 2.0)), glow_tint(color, power));
    }
}

pub fn lamp(p: &Painter, center: Pos2, big: bool, color: Color32, power: f32) {
    if flat() {
        let r = if big { 6.0 } else { 4.0 };
        p.circle_filled(center, r, now().muted.gamma_multiply(0.35).lerp_to_gamma(color, power.min(1.0)));
        return;
    }
    let (name, r) = if big { ("juwel", 12.4) } else { ("lampe", 5.2) };
    stamp(p, name, center, 1.0, Color32::WHITE);
    if power > 0.01 {
        fill(p, "linse", Rect::from_center_size(center, Vec2::splat(r * 2.0)), color.gamma_multiply(power.min(1.0)));
        glow(p, center, r * 3.6, color, power * 0.55);
    }
}

pub fn caps(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("geraet".into()))
}

pub fn thin(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("normal".into()))
}

pub fn spaced(p: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, gap: f32, color: Color32) -> Rect {
    let (size, gap) = if flat() { (size + 1.5, 0.0) } else { (size, gap) };
    let format = egui::TextFormat { font_id: caps(size), color, extra_letter_spacing: gap, ..Default::default() };
    let galley = p.layout_job(egui::text::LayoutJob::single_section(text.to_owned(), format));
    let shift = if anchor.x() == egui::Align::Center { gap / 2.0 } else { 0.0 };
    let rect = anchor.anchor_size(at, galley.size()).translate(vec2(shift, 0.0));
    p.galley(rect.min, galley, color);
    rect
}

pub fn engrave(p: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) -> Rect {
    if flat() {
        return spaced(p, at, anchor, text, size, 0.0, color);
    }
    let under = if now().dark { Color32::from_black_alpha(150) } else { Color32::from_white_alpha(170) };
    let off = if now().dark { -1.0 } else { 1.0 };
    let gap = size * 0.16;
    spaced(p, at + vec2(0.0, off), anchor, text, size, gap, under);
    spaced(p, at, anchor, text, size, gap, color)
}

pub fn label(p: &Painter, at: Pos2, text: &str) -> Rect {
    engrave(p, at, Align2::CENTER_CENTER, &case(text), 10.5, now().text.gamma_multiply(0.82))
}

pub fn heading(p: &Painter, center: Pos2, width: f32, text: &str) {
    if flat() {
        let left = pos2(center.x - width / 2.0, center.y);
        let r = spaced(p, left, Align2::LEFT_CENTER, text, 13.5, 0.0, now().text);
        groove(p, pos2(r.right() + 12.0, center.y + 1.0), pos2(left.x + width, center.y + 1.0));
        return;
    }
    let r = engrave(p, center, Align2::CENTER_CENTER, &case(text), 10.0, now().text.gamma_multiply(0.72));
    groove(p, pos2(center.x - width / 2.0, center.y), pos2(r.left() - 10.0, center.y));
    groove(p, pos2(r.right() + 10.0, center.y), pos2(center.x + width / 2.0, center.y));
}

pub fn digits(p: &Painter, min: Pos2, text: &str, height: f32) -> f32 {
    if flat() {
        return p.text(min + vec2(0.0, height / 2.0), Align2::LEFT_CENTER, text, caps(height * 0.82), now().text).width();
    }
    let (uv, _) = part("ziffern");
    let size = vec2(height * 0.75, height);
    let step = size.x + height * 0.07;
    let mut x = min.x;
    for c in text.chars() {
        let n = SIGNS.chars().position(|s| s == c).unwrap_or(13);
        let cell = vec2(uv.width() / 12.0, uv.height() / 4.0);
        let from = uv.min + vec2((n % 12) as f32 * cell.x, (n / 12) as f32 * cell.y);
        p.image(atlas(), Rect::from_min_size(pos2(x, min.y), size), Rect::from_min_size(from, cell), Color32::WHITE);
        x += step;
    }
    x - min.x - height * 0.07
}

pub fn digits_width(count: usize, height: f32) -> f32 {
    count as f32 * height * 0.82 - height * 0.07
}

fn arc(p: &Painter, center: Pos2, radius: f32, from: f32, to: f32, width: f32, color: Color32) {
    let n = (((to - from).abs() * radius / 2.5) as usize).max(2);
    let points = (0..=n)
        .map(|i| {
            let a = from + (to - from) * i as f32 / n as f32;
            center + vec2(a.sin(), -a.cos()) * radius
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(width, color)));
}

pub fn dial(ui: &mut Ui, center: Pos2, id: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, step: f32, big: bool) -> Response {
    if flat() {
        return slider(ui, center, id, value, range, step);
    }
    let (name, r, ring) = if big { ("knopf", 46.0, 55.5) } else { ("regler", 27.0, 35.5) };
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
    stamp(p, name, center, 1.0, Color32::WHITE);
    let (a0, a1) = (-2.356, 2.356);
    let at = a0 + (a1 - a0) * shown;
    arc(p, center, ring, a0, a1, 4.0, Color32::from_gray(46));
    if shown > 0.005 {
        let hot = if resp.hovered() || resp.dragged() { 0.30 } else { 0.20 };
        arc(p, center, ring, a0, at, 9.0, l.accent.gamma_multiply(hot));
        arc(p, center, ring, a0, at, 3.6, l.accent.lerp_to_gamma(Color32::WHITE, 0.25));
    }
    let dir = vec2(at.sin(), -at.cos());
    p.line_segment([center + dir * r * 0.42, center + dir * r * 0.74], Stroke::new(if big { 3.0 } else { 2.2 }, Color32::from_gray(238)));
    if resp.has_focus() {
        p.circle_stroke(center, ring + 9.0, Stroke::new(1.0, l.accent));
    }
    let v = *value as f64;
    resp.widget_info(|| egui::WidgetInfo::slider(true, v, id));
    resp
}

fn slider(ui: &mut Ui, center: Pos2, id: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, step: f32) -> Response {
    let (lo, hi) = (*range.start(), *range.end());
    let track = Rect::from_center_size(center, vec2(76.0, 5.0));
    let mut resp = ui.interact(track.expand2(vec2(9.0, 13.0)), ui.scope_id().with(id), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let before = *value;
    if let Some(at) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
        let t = ((at.x - track.left()) / track.width()).clamp(0.0, 1.0);
        *value = ((lo + t * (hi - lo)) / step).round() * step;
    }
    if resp.has_focus() {
        *value += ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32) * step;
    }
    *value = value.clamp(lo, hi);
    if *value != before {
        resp.mark_changed();
    }
    let shown = ui.ctx().animate_value_with_time(resp.id.with("z"), (*value - lo) / (hi - lo), pace(0.09));
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() || resp.dragged() || resp.has_focus(), pace(0.12));
    let l = now();
    let p = ui.painter();
    let x = track.left() + track.width() * shown;
    p.rect_filled(track, 2.5, l.muted.gamma_multiply(0.35));
    p.rect_filled(Rect::from_min_max(track.min, pos2(x, track.bottom())), 2.5, l.accent);
    p.circle_filled(pos2(x, center.y), 7.5 + hot, l.accent);
    if resp.has_focus() {
        p.circle_stroke(pos2(x, center.y), 11.0, Stroke::new(1.0, l.accent));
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
    if flat() {
        let l = now();
        let body = Rect::from_center_size(center - vec2(0.0, 16.0), vec2(38.0, 21.0));
        ui.painter().rect_filled(body, 10.5, l.muted.gamma_multiply(0.4).lerp_to_gamma(l.accent, t));
        ui.painter().circle_filled(pos2(body.left() + 10.5 + 17.0 * t, body.center().y), 7.5, Color32::WHITE);
    } else {
        let step = ((1.0 - t) * 4.0).round() as usize;
        lamp(ui.painter(), center - vec2(0.0, 50.0), false, now().accent, t);
        stamp(ui.painter(), ["hebel0", "hebel1", "hebel2", "hebel3", "hebel4"][step], center, 1.0, Color32::WHITE);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0, now().accent), egui::StrokeKind::Outside);
    }
    let state = *on;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state, name));
    resp
}

pub fn key_shape(rect: Rect, down: bool, hover: f32, on: f32) -> Shape {
    let l = now();
    if l.flat {
        let toward = if l.dark { Color32::WHITE } else { Color32::BLACK };
        let base = l.key.lerp_to_gamma(toward, 0.07 * hover).lerp_to_gamma(l.accent, on);
        let color = if down { base.lerp_to_gamma(Color32::BLACK, 0.12) } else { base };
        return Shape::Rect(egui::epaint::RectShape::new(rect, 7.0, color, Stroke::new(1.0, edge()), egui::StrokeKind::Inside));
    }
    let tint = lift(l.key, if down { 0.88 } else { 1.0 + hover * 0.14 });
    let mut all = vec![nine_shape(if down { "taste_an" } else { "taste" }, rect.expand(12.0), 26.0, tint, false)];
    if on > 0.0 {
        let power = on * if l.dark { 0.34 } else { 0.5 };
        let (uv, _) = part("schein");
        let r = rect.width().min(130.0) * 0.8;
        let full = Rect::from_center_size(rect.center(), Vec2::splat(r * 2.0));
        let cut = full.intersect(rect);
        let at = |v: Pos2| uv.min + (v - full.min) / full.size() * uv.size();
        let mut mesh = Mesh::with_texture(atlas());
        mesh.add_rect_with_uv(cut, Rect::from_min_max(at(cut.min), at(cut.max)), glow_tint(l.accent, power));
        all.push(Shape::mesh(mesh));
    }
    Shape::Vec(all)
}

pub fn key_tinted(rect: Rect, down: bool, tint: Color32) -> Shape {
    nine_shape(if down { "taste_an" } else { "taste" }, rect.expand(12.0), 26.0, lift(tint, if down { 0.88 } else { 1.0 }), false)
}

pub fn slide(p: &Painter, rect: Rect, on: f32, hover: f32) {
    let l = now();
    well(p, rect);
    let inner = rect.shrink(4.0);
    p.rect_filled(inner, 5.0, l.accent.gamma_multiply(0.55 * on));
    let w = inner.width() * 0.5;
    let knob = Rect::from_min_size(pos2(inner.left() + (inner.width() - w) * on, inner.top()), vec2(w, inner.height()));
    let steel = Color32::from_gray((150.0 + 45.0 * hover) as u8);
    p.add(nine_shape("taste", knob.expand(12.0), 26.0, lift(steel, 1.0), false));
    for i in -1..=1 {
        let x = knob.center().x + i as f32 * 3.0;
        p.line_segment([pos2(x, knob.top() + 3.0), pos2(x, knob.bottom() - 3.0)], Stroke::new(1.0, Color32::from_black_alpha(110)));
    }
}

pub fn meter(p: &Painter, rect: Rect, value: f32, color: Color32) {
    let n = (rect.width() / 7.0).floor().max(4.0) as usize;
    let step = rect.width() / n as f32;
    let lit = (value.clamp(0.0, 1.0) * n as f32).round().max(if value > 0.0 { 1.0 } else { 0.0 }) as usize;
    p.rect_filled(rect.expand(2.0), 2.0, Color32::from_rgb(14, 14, 16));
    for i in 0..n {
        let r = Rect::from_min_size(pos2(rect.left() + i as f32 * step + 0.75, rect.top()), vec2(step - 1.5, rect.height()));
        p.rect_filled(r, 1.0, if i < lit { color.lerp_to_gamma(Color32::WHITE, 0.12) } else { Color32::from_gray(44) });
    }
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
    let lamp = if l.flat { on_accent() } else if l.dark { l.accent.lerp_to_gamma(Color32::WHITE, 0.2) } else { l.text };
    let color = l.text.gamma_multiply(0.72).lerp_to_gamma(l.text, hover).lerp_to_gamma(lamp, on);
    paint(ui.painter(), rect.translate(vec2(0.0, if down && !l.flat { 1.0 } else { 0.0 })), color);
    resp
}

pub fn key_text(ui: &mut Ui, rect: Rect, text: &str, lit: bool) -> Response {
    let resp = key(ui, rect, text, lit, |p, r, c| {
        let text = case(text);
        let gap = ((r.width() - 16.0 - p.layout_no_wrap(text.clone(), caps(10.5), c).size().x) / text.chars().count() as f32).clamp(0.2, 1.6);
        spaced(p, r.center(), Align2::CENTER_CENTER, &text, 10.5, gap, c);
    });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, lit, text));
    resp
}

pub fn round_button(ui: &Ui, p: &Painter, center: Pos2, name: &str, hover: bool) {
    let t = ui.ctx().animate_bool_with_time(ui.scope_id().with(("rund", name)), hover, pace(0.12));
    if flat() {
        let l = now();
        let close = name == "zu";
        let back = if close { hex(0xd8432f) } else { l.muted.gamma_multiply(0.3) };
        p.rect_filled(Rect::from_center_size(center, Vec2::splat(28.0)), 6.0, back.gamma_multiply(t));
        let ink = Stroke::new(1.4, if close { l.text.lerp_to_gamma(Color32::WHITE, t) } else { l.text });
        if close {
            p.line_segment([center + vec2(-4.5, -4.5), center + vec2(4.5, 4.5)], ink);
            p.line_segment([center + vec2(-4.5, 4.5), center + vec2(4.5, -4.5)], ink);
        } else {
            p.line_segment([center + vec2(-5.0, 0.0), center + vec2(5.0, 0.0)], ink);
        }
        return;
    }
    stamp(p, name, center, 1.0, Color32::WHITE);
    glow(p, center, 20.0, if name == "zu" { Color32::from_rgb(255, 90, 70) } else { now().accent }, t * 0.5);
}

pub fn needle(p: &Painter, rect: Rect, value: f32, name: &str) {
    let l = now();
    if l.flat {
        spaced(p, rect.left_center() - vec2(0.0, 4.0), Align2::LEFT_CENTER, name, 10.5, 0.0, l.text);
        let bar = Rect::from_min_size(rect.left_center() + vec2(0.0, 11.0), vec2(rect.width(), 6.0));
        p.rect_filled(bar, 3.0, l.muted.gamma_multiply(0.3));
        let full = Rect::from_min_size(bar.min, vec2(bar.width() * value.clamp(0.0, 1.0), bar.height()));
        p.rect_filled(full, 3.0, if value > 0.9 { hex(0xe5533d) } else { l.accent });
        return;
    }
    bezel(p, rect);
    let face = Color32::from_rgb(243, 226, 192).lerp_to_gamma(l.accent, 0.10);
    p.rect_filled(rect, 5.0, face);
    let c = p.with_clip_rect(rect);
    glow(&c, rect.center_bottom(), rect.width() * 0.75, Color32::from_rgb(255, 190, 120), 0.35);
    let pivot = rect.center_bottom() + vec2(0.0, rect.height() * 0.34);
    let long = rect.height() * 1.10;
    let ink = Color32::from_rgb(45, 34, 26);
    let red = Color32::from_rgb(200, 52, 34);
    let angle = |t: f32| (t - 0.5) * 1.45;
    arc(&c, pivot, long, angle(0.0), angle(0.76), 1.4, ink);
    arc(&c, pivot, long, angle(0.76), angle(1.0), 3.0, red);
    for i in 0..=10 {
        let a = angle(i as f32 / 10.0);
        let d = vec2(a.sin(), -a.cos());
        let out = if i % 5 == 0 { 8.0 } else { 5.0 };
        c.line_segment([pivot + d * long, pivot + d * (long + out)], Stroke::new(1.2, if i > 7 { red } else { ink }));
    }
    spaced(&c, rect.center_bottom() - vec2(0.0, 11.0), Align2::CENTER_CENTER, name, 9.0, 1.4, ink);
    let a = angle(value.clamp(-0.02, 1.04));
    let d = vec2(a.sin(), -a.cos());
    c.line_segment([pivot + vec2(2.0, 2.5), pivot + d * (long + 4.0) + vec2(2.0, 2.5)], Stroke::new(1.6, Color32::from_black_alpha(50)));
    c.line_segment([pivot, pivot + d * (long + 4.0)], Stroke::new(1.6, Color32::from_rgb(24, 18, 16)));
    nine(&c, "tiefe", rect, 16.0, Color32::from_white_alpha(90), true);
}

pub fn cassette(p: &Painter, rect: Rect, lit: f32, hover: f32) -> (Rect, Rect) {
    if flat() {
        let l = now();
        p.add(card_shape(rect, l.key.lerp_to_gamma(l.accent, 0.10 * hover)));
        if lit > 0.0 {
            p.rect_stroke(rect, 8.0, Stroke::new(2.0, l.accent.gamma_multiply(lit)), egui::StrokeKind::Outside);
        }
        let split = rect.bottom() - 36.0;
        return (Rect::from_min_max(rect.min, pos2(rect.right(), split)), Rect::from_min_max(pos2(rect.left() + 3.0, split + 4.0), rect.max));
    }
    let k = rect.width() / 232.0;
    let (uv, size) = part("kassette");
    let l = now();
    p.image(atlas(), Rect::from_center_size(rect.center(), size * k), uv, lift(l.key, 1.0 + 0.1 * hover));
    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_center_size(rect.center() + vec2(x, y) * k, vec2(w, h) * k);
    for x in [-95.0, 95.0] {
        fill(p, "nabe", at(x, 58.0, 26.0, 26.0), Color32::WHITE);
    }
    if lit > 0.0 {
        p.rect_stroke(rect.expand(1.0), 9.0 * k, Stroke::new(2.0, l.accent.gamma_multiply(lit)), egui::StrokeKind::Outside);
        glow(p, rect.center(), rect.width() * 0.72, l.accent, 0.16 * lit);
    }
    let paper = at(0.0, 58.0, 148.0, 32.0);
    p.rect_filled(paper, 2.0, Color32::from_rgb(240, 231, 212));
    (at(0.0, -24.0, 192.0, 108.0), paper)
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
