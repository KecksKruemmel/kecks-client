#![allow(dead_code)]
use super::geraet::*;
use eframe::egui::{self, Align2, Color32, CursorIcon, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

pub const RED: Color32 = Color32::from_rgb(0xe5, 0x53, 0x3d);

pub fn soft(by: f32) -> Color32 {
    now().text.gamma_multiply(by)
}

pub fn accent_ink() -> Color32 {
    on_accent()
}

pub fn icon(p: &Painter, name: &str, c: Pos2, color: Color32) {
    let s = Stroke::new(1.4, color);
    let at = |x: f32, y: f32| c + vec2(x, y);
    let path = |points: &[(f32, f32)], closed: bool| {
        let points: Vec<Pos2> = points.iter().map(|(x, y)| at(*x, *y)).collect();
        p.add(if closed { Shape::closed_line(points, s) } else { Shape::line(points, s) });
    };
    let full = |points: &[(f32, f32)]| {
        p.add(Shape::convex_polygon(points.iter().map(|(x, y)| at(*x, *y)).collect(), color, Stroke::NONE));
    };
    let frame = |x: f32, y: f32, w: f32, h: f32, r: f32| {
        p.rect_stroke(Rect::from_min_size(at(x, y), vec2(w, h)), r, s, StrokeKind::Middle);
    };
    match name {
        "clips" => {
            frame(-7.0, -5.5, 14.0, 11.0, 2.5);
            full(&[(-2.0, -2.8), (2.8, 0.0), (-2.0, 2.8)]);
        }
        "aufnahme" => {
            p.circle_stroke(c, 6.5, s);
            p.circle_filled(c, 2.8, color);
        }
        "blitz" => path(&[(1.0, -7.0), (-4.5, 1.0), (-0.5, 1.0), (-1.0, 7.0), (4.5, -1.0), (0.5, -1.0)], true),
        "spiele" => {
            frame(-7.5, -4.5, 15.0, 9.0, 4.5);
            path(&[(-3.6, -1.8), (-3.6, 1.8)], false);
            path(&[(-5.4, 0.0), (-1.8, 0.0)], false);
            p.circle_filled(at(3.0, 1.2), 1.0, color);
            p.circle_filled(at(4.8, -1.2), 1.0, color);
        }
        "aussehen" => {
            p.circle_stroke(c, 6.5, s);
            let half: Vec<(f32, f32)> = (0..=12).map(|i| (i as f32 / 12.0 * std::f32::consts::PI).sin_cos()).map(|(x, y)| (x * 6.5, -y * 6.5)).collect();
            full(&half);
        }
        "spielen" => full(&[(-3.5, -5.5), (5.5, 0.0), (-3.5, 5.5)]),
        "pause" => {
            p.rect_filled(Rect::from_min_size(at(-4.5, -5.0), vec2(3.2, 10.0)), 1.0, color);
            p.rect_filled(Rect::from_min_size(at(1.3, -5.0), vec2(3.2, 10.0)), 1.0, color);
        }
        "schere" => {
            p.circle_stroke(at(-4.5, -3.8), 2.1, s);
            p.circle_stroke(at(-4.5, 3.8), 2.1, s);
            path(&[(-2.7, -2.7), (6.5, 4.0)], false);
            path(&[(-2.7, 2.7), (6.5, -4.0)], false);
        }
        "hoch" => {
            frame(-4.0, -7.0, 8.0, 14.0, 2.0);
            path(&[(-1.2, 4.6), (1.2, 4.6)], false);
        }
        "ordner" => path(&[(-7.0, -5.0), (-2.0, -5.0), (-0.4, -3.0), (7.0, -3.0), (7.0, 5.5), (-7.0, 5.5)], true),
        "weg" => {
            path(&[(-6.0, -4.0), (6.0, -4.0)], false);
            path(&[(-2.0, -4.0), (-2.0, -6.2), (2.0, -6.2), (2.0, -4.0)], false);
            path(&[(-4.6, -4.0), (-3.9, 6.2), (3.9, 6.2), (4.6, -4.0)], false);
        }
        "start" => {
            path(&[(-7.0, -0.5), (0.0, -6.8), (7.0, -0.5)], false);
            path(&[(-5.0, -2.0), (-5.0, 6.0), (5.0, 6.0), (5.0, -2.0)], false);
        }
        "stapel" => {
            path(&[(0.0, -6.8), (7.0, -3.2), (0.0, 0.4), (-7.0, -3.2)], true);
            path(&[(-7.0, 0.4), (0.0, 4.0), (7.0, 0.4)], false);
            path(&[(-7.0, 3.6), (0.0, 7.2), (7.0, 3.6)], false);
        }
        "puzzle" => {
            for (x, y) in [(-6.5, -6.5), (-6.5, 1.0), (1.0, 1.0)] {
                frame(x, y, 5.5, 5.5, 1.5);
            }
            path(&[(3.8, -7.4), (7.4, -3.8), (3.8, -0.2), (0.2, -3.8)], true);
        }
        "kompass" => {
            p.circle_stroke(c, 6.8, s);
            path(&[(3.2, -3.2), (1.2, 1.2), (-3.2, 3.2), (-1.2, -1.2)], true);
        }
        "welt" => {
            p.circle_stroke(c, 6.8, s);
            path(&[(-6.8, 0.0), (6.8, 0.0)], false);
            let oval: Vec<(f32, f32)> = (0..24).map(|i| (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos()).map(|(x, y)| (x * 3.0, y * 6.8)).collect();
            path(&oval, true);
        }
        "bild" => {
            frame(-7.0, -5.8, 14.0, 11.6, 2.5);
            p.circle_stroke(at(-3.0, -2.0), 1.3, s);
            path(&[(-6.0, 4.6), (-1.5, 0.8), (1.2, 3.0), (3.6, 0.4), (6.8, 3.4)], false);
        }
        "konsole" => {
            frame(-7.0, -5.8, 14.0, 11.6, 2.5);
            path(&[(-4.0, -2.0), (-1.6, 0.2), (-4.0, 2.4)], false);
            path(&[(0.4, 2.6), (4.0, 2.6)], false);
        }
        "zahnrad" => {
            let teeth: Vec<(f32, f32)> = (0..8)
                .flat_map(|n| [(-0.27, 5.2), (-0.17, 7.2), (0.17, 7.2), (0.27, 5.2)].map(|(o, r): (f32, f32)| (n as f32 * std::f32::consts::FRAC_PI_4 + o, r)))
                .map(|(a, r)| (a.cos() * r, a.sin() * r))
                .collect();
            path(&teeth, true);
            p.circle_stroke(c, 2.3, s);
        }
        "haken" => path(&[(-4.5, 0.2), (-1.4, 3.4), (4.8, -3.4)], false),
        "unten" => path(&[(-3.5, -1.8), (0.0, 1.8), (3.5, -1.8)], false),
        "von" => path(&[(2.5, -6.0), (-2.5, -6.0), (-2.5, 6.0), (2.5, 6.0)], false),
        "bis" => path(&[(-2.5, -6.0), (2.5, -6.0), (2.5, 6.0), (-2.5, 6.0)], false),
        _ => {}
    }
}

fn ring(ui: &Ui, r: &Response, rect: Rect, radius: f32) {
    if r.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), radius + 2.0, Stroke::new(1.5, now().accent), StrokeKind::Outside);
    }
}

fn press(ui: &Ui, rect: Rect, id: impl egui::AsIdSalt) -> (Response, f32) {
    let r = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let r = if r.enabled() { r.on_hover_cursor(CursorIcon::PointingHand) } else { r };
    let hover = ui.ctx().animate_bool_with_time(r.id.with("h"), r.hovered() || r.has_focus(), pace(0.1));
    (r, hover)
}

pub fn text(p: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) -> Rect {
    p.text(at, anchor, text, thin(size), color)
}

pub fn strong(p: &Painter, at: Pos2, anchor: Align2, text: &str, size: f32, color: Color32) -> Rect {
    p.text(at, anchor, text, caps(size), color)
}

pub fn clipped(p: &Painter, at: Pos2, words: &str, font: egui::FontId, width: f32, color: Color32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(words.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let g = p.layout_job(job);
    let rect = Align2::LEFT_CENTER.anchor_size(at, g.size());
    p.galley(rect.min, g, color);
    rect
}

pub fn nav(ui: &Ui, rect: Rect, sign: &str, name: &str, on: bool) -> Response {
    let (r, hover) = press(ui, rect, ("nav", name));
    let lit = ui.ctx().animate_bool_with_time(r.id.with("l"), on, pace(0.14));
    let p = ui.painter();
    p.rect_filled(rect, 6.0, soft(0.05 * hover + 0.09 * lit));
    let ink = now().muted.lerp_to_gamma(now().text, lit.max(hover * 0.6));
    icon(p, sign, rect.left_center() + vec2(18.0, 0.0), ink);
    strong(p, rect.left_center() + vec2(36.0, 0.0), Align2::LEFT_CENTER, name, 13.0, ink);
    ring(ui, &r, rect, 6.0);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    r
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Main,
    Plain,
    Bare,
    Danger,
}

pub fn button(ui: &Ui, rect: Rect, sign: &str, name: &str, kind: Kind) -> Response {
    let (r, hover) = press(ui, rect, ("knopf", name));
    let l = now();
    let p = ui.painter();
    let toward = if l.dark { Color32::WHITE } else { Color32::BLACK };
    let down = r.is_pointer_button_down_on();
    let (back, ink) = match kind {
        Kind::Main => (l.accent.lerp_to_gamma(toward, 0.10 * hover), on_accent()),
        Kind::Danger => (RED.lerp_to_gamma(toward, 0.10 * hover), Color32::WHITE),
        Kind::Plain => (l.key.lerp_to_gamma(toward, 0.06 * hover), l.text),
        Kind::Bare => (soft(0.07 * hover), l.muted.lerp_to_gamma(l.text, hover)),
    };
    let back = if down { back.lerp_to_gamma(Color32::BLACK, 0.10) } else { back };
    let edge = if kind == Kind::Plain { Stroke::new(1.0, edge()) } else { Stroke::NONE };
    p.rect(rect, 6.0, back, edge, StrokeKind::Inside);
    let wide = p.layout_no_wrap(name.to_owned(), caps(13.0), ink).size().x;
    let sign_wide = if sign.is_empty() { 0.0 } else if name.is_empty() { 16.0 } else { 22.0 };
    let left = rect.center().x - (wide + sign_wide) / 2.0;
    icon(p, sign, pos2(left + 8.0, rect.center().y), ink);
    strong(p, pos2(left + sign_wide, rect.center().y), Align2::LEFT_CENTER, name, 13.0, ink);
    ring(ui, &r, rect, 6.0);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    r
}

pub fn switch(ui: &Ui, right: Pos2, on: &mut bool, name: &str) -> Response {
    let rect = Rect::from_min_size(right - vec2(36.0, 10.0), vec2(36.0, 20.0));
    let (mut r, hover) = press(ui, rect.expand2(vec2(6.0, 8.0)), ("schalter", name));
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(r.id, *on, pace(0.14));
    let l = now();
    let p = ui.painter();
    p.rect_filled(rect, 10.0, soft(0.18 + 0.06 * hover).lerp_to_gamma(l.accent, t));
    let knob = if l.dark { Color32::WHITE.lerp_to_gamma(on_accent(), t) } else { Color32::WHITE };
    p.circle_filled(pos2(rect.left() + 10.0 + 16.0 * t, rect.center().y), 7.0, knob);
    ring(ui, &r, rect, 10.0);
    let state = *on;
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state, name));
    r
}

pub fn segment(ui: &Ui, rect: Rect, id: &str, at: usize, names: &[&str]) -> Option<usize> {
    let l = now();
    let p = ui.painter();
    p.rect(rect, 8.0, l.well, Stroke::new(1.0, edge()), StrokeKind::Inside);
    let inner = rect.shrink(3.0);
    let w = inner.width() / names.len() as f32;
    let x = ui.ctx().animate_value_with_time(ui.scope_id().with(("segment", id)), at.min(names.len() - 1) as f32, pace(0.14));
    if at < names.len() {
        let knob = Rect::from_min_size(inner.min + vec2(x * w, 0.0), vec2(w, inner.height()));
        let back = if l.dark { l.key.lerp_to_gamma(Color32::WHITE, 0.09) } else { Color32::WHITE };
        p.rect(knob, 6.0, back, Stroke::new(1.0, edge()), StrokeKind::Inside);
    }
    let mut hit = None;
    for (i, name) in names.iter().enumerate() {
        let cell = Rect::from_min_size(inner.min + vec2(i as f32 * w, 0.0), vec2(w, inner.height()));
        let (r, hover) = press(ui, cell, (id, i));
        let ink = if i == at { l.text } else { l.muted.lerp_to_gamma(l.text, hover) };
        strong(p, cell.center(), Align2::CENTER_CENTER, name, 12.5, ink);
        ring(ui, &r, cell.shrink(1.0), 5.0);
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, i == at, format!("{id} {name}")));
        if r.clicked() && i != at {
            hit = Some(i);
        }
    }
    hit
}

pub fn slider(ui: &Ui, left: Pos2, width: f32, id: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>, step: f32) -> Response {
    let (lo, hi) = (*range.start(), *range.end());
    let track = Rect::from_min_size(left - vec2(0.0, 2.0), vec2(width, 4.0));
    let mut r = ui.interact(track.expand2(vec2(8.0, 12.0)), ui.scope_id().with(("regler", id)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    let before = *value;
    if let Some(at) = r.interact_pointer_pos().filter(|_| r.is_pointer_button_down_on() || r.clicked()) {
        let t = ((at.x - track.left()) / width).clamp(0.0, 1.0);
        *value = ((lo + t * (hi - lo)) / step).round() * step;
    }
    if r.has_focus() {
        *value += ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32) * step;
    }
    *value = value.clamp(lo, hi);
    if *value != before {
        r.mark_changed();
    }
    let t = ui.ctx().animate_value_with_time(r.id.with("z"), (*value - lo) / (hi - lo), pace(0.08));
    let hot = ui.ctx().animate_bool_with_time(r.id.with("h"), r.hovered() || r.dragged() || r.has_focus(), pace(0.12));
    let l = now();
    let p = ui.painter();
    let c = pos2(track.left() + width * t, track.center().y);
    p.rect_filled(track, 2.0, soft(0.16));
    p.rect_filled(Rect::from_min_max(track.min, pos2(c.x, track.bottom())), 2.0, l.accent);
    p.circle_filled(c, 11.0, l.accent.gamma_multiply(0.18 * hot));
    p.circle(c, 7.0, if l.dark { l.text } else { Color32::WHITE }, Stroke::new(1.0, Color32::from_black_alpha(50)));
    let v = *value as f64;
    r.widget_info(|| egui::WidgetInfo::slider(true, v, id));
    r
}

pub fn bar(p: &Painter, rect: Rect, value: f32) {
    p.rect_filled(rect, rect.height() / 2.0, soft(0.10));
    let w = rect.width() * value.clamp(0.0, 1.0);
    if w > 1.0 {
        let color = if value > 0.93 { RED } else { now().text.lerp_to_gamma(now().muted, 0.35) };
        p.rect_filled(Rect::from_min_size(rect.min, vec2(w, rect.height())), rect.height() / 2.0, color);
    }
}

pub fn keycap(p: &Painter, right: Pos2, name: &str, ink: Color32) {
    let g = p.layout_no_wrap(name.to_owned(), caps(11.0), ink);
    let r = Align2::RIGHT_CENTER.anchor_size(right, g.size() + vec2(12.0, 6.0));
    p.rect(r, 4.0, ink.gamma_multiply(0.12), Stroke::new(1.0, ink.gamma_multiply(0.22)), StrokeKind::Inside);
    p.galley(r.min + vec2(6.0, 3.0), g, ink);
}

pub fn tile(ui: &Ui, rect: Rect, look: &Look, on: bool) -> Response {
    let (r, hover) = press(ui, rect, ("theme", look.id));
    let p = ui.painter();
    let shot = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 24.0));
    let q = p.with_clip_rect(shot);
    let line = if look.dark { Color32::from_white_alpha(18) } else { Color32::from_black_alpha(26) };
    p.rect_filled(shot, 8.0, look.plate);
    let side = Rect::from_min_max(shot.min, pos2(shot.left() + shot.width() * 0.3, shot.bottom()));
    p.rect_filled(side, egui::CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 }, look.well);
    for i in 0..3 {
        let y = shot.top() + 12.0 + i as f32 * 9.0;
        q.rect_filled(Rect::from_min_size(pos2(side.left() + 8.0, y), vec2(side.width() - 18.0 - i as f32 * 4.0, 3.0)), 1.5, if i == 0 { look.text } else { look.muted.gamma_multiply(0.7) });
    }
    let card = Rect::from_min_max(pos2(side.right() + 9.0, shot.top() + 10.0), shot.max - vec2(9.0, 10.0));
    q.rect(card, 4.0, look.key, Stroke::new(1.0, line), StrokeKind::Inside);
    q.rect_filled(Rect::from_min_size(card.min + vec2(8.0, 8.0), vec2(card.width() * 0.45, 3.0)), 1.5, look.text);
    q.rect_filled(Rect::from_min_size(card.min + vec2(8.0, 15.0), vec2(card.width() * 0.3, 3.0)), 1.5, look.muted);
    q.rect_filled(Rect::from_min_size(card.right_bottom() - vec2(30.0, 14.0), vec2(22.0, 7.0)), 2.5, look.accent);
    p.rect_stroke(shot, 8.0, Stroke::new(1.0, line), StrokeKind::Inside);
    if on {
        p.rect_stroke(shot.expand(2.0), 10.0, Stroke::new(2.0, now().accent), StrokeKind::Outside);
    } else if hover > 0.0 {
        p.rect_stroke(shot, 8.0, Stroke::new(1.0, soft(0.35 * hover)), StrokeKind::Outside);
    }
    strong(p, pos2(rect.left() + 2.0, rect.bottom() - 9.0), Align2::LEFT_CENTER, super::sprache::tr(look.name), 12.0, if on { now().text } else { now().muted.lerp_to_gamma(now().text, hover) });
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, super::sprache::tr(look.name)));
    r
}

pub fn window_button(ui: &Ui, rect: Rect, close: bool, name: &str) -> Response {
    let (r, hover) = press(ui, rect, name);
    let p = ui.painter();
    p.rect_filled(rect, 6.0, if close { RED.gamma_multiply(hover) } else { soft(0.09 * hover) });
    let ink = Stroke::new(1.3, now().muted.lerp_to_gamma(if close { Color32::WHITE } else { now().text }, hover));
    let c = rect.center();
    if close {
        p.line_segment([c - Vec2::splat(4.5), c + Vec2::splat(4.5)], ink);
        p.line_segment([c + vec2(-4.5, 4.5), c + vec2(4.5, -4.5)], ink);
    } else {
        p.line_segment([c - vec2(5.0, 0.0), c + vec2(5.0, 0.0)], ink);
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    r
}

pub struct Card {
    pub rect: Rect,
    y: f32,
    row: f32,
    first: bool,
}

pub fn card_rows(p: &Painter, min: Pos2, width: f32, rows: usize, row: f32) -> Card {
    let rect = Rect::from_min_size(min, vec2(width, rows as f32 * row));
    p.rect(rect, 10.0, now().key, Stroke::new(1.0, edge()), StrokeKind::Inside);
    Card { rect, y: min.y, row, first: true }
}

impl Card {
    pub fn row(&mut self, p: &Painter, title: &str, help: &str) -> Pos2 {
        let (left, right) = (self.rect.left() + 16.0, self.rect.right() - 16.0);
        if !self.first {
            p.line_segment([pos2(left, self.y), pos2(right, self.y)], Stroke::new(1.0, edge()));
        }
        self.first = false;
        let mid = self.y + self.row / 2.0;
        self.y += self.row;
        if help.is_empty() {
            strong(p, pos2(left, mid), Align2::LEFT_CENTER, title, 13.5, now().text);
        } else {
            strong(p, pos2(left, mid - 9.0), Align2::LEFT_CENTER, title, 13.5, now().text);
            text(p, pos2(left, mid + 9.0), Align2::LEFT_CENTER, help, 12.0, now().muted);
        }
        pos2(right, mid)
    }
}
