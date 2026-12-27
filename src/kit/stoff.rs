#![allow(dead_code)]
use super::geraet::{Look, now};
use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};
use egui::epaint::{PathShape, PathStroke, RectShape, Shadow};
use std::f32::consts::FRAC_PI_2;

const W: Color32 = Color32::WHITE;
const B: Color32 = Color32::BLACK;

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}

pub fn luma(c: Color32) -> f32 {
    (0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32) / 255.0
}

fn ramp(colors: &[Color32], t: f32) -> Color32 {
    let at = t.clamp(0.0, 1.0) * (colors.len() - 1) as f32;
    let i = (at as usize).min(colors.len() - 2);
    mix(colors[i], colors[i + 1], at - i as f32)
}

fn outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.01);
    let n = (r * 0.7).clamp(3.0, 16.0) as usize;
    let q = rect.shrink(r);
    [(q.right_top(), -1.0), (q.right_bottom(), 0.0), (q.left_bottom(), 1.0), (q.left_top(), 2.0)]
        .iter()
        .flat_map(|(c, start)| (0..=n).map(move |i| *c + Vec2::angled((start + i as f32 / n as f32) * FRAC_PI_2) * r))
        .collect()
}

fn sheet(points: &[Pos2], rect: Rect, colors: &[Color32]) -> Shape {
    let mut mesh = Mesh::default();
    let at = |p: Pos2| ramp(colors, (p.y - rect.top()) / rect.height());
    mesh.colored_vertex(rect.center(), at(rect.center()));
    for p in points {
        mesh.colored_vertex(*p, at(*p));
    }
    let n = points.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    Shape::mesh(mesh)
}

fn rim(points: Vec<Pos2>, width: f32, colors: [Color32; 4]) -> Shape {
    let color = move |r: Rect, p: Pos2| {
        let at = (p - r.min) / r.size().max(Vec2::splat(1.0));
        let t = (at.x * 0.7 + at.y) / 1.7;
        if t < 0.22 { mix(colors[0], colors[1], t.max(0.0) / 0.22) } else if t < 0.6 { mix(colors[1], colors[2], (t - 0.22) / 0.38) } else { mix(colors[2], colors[3], ((t - 0.6) / 0.4).min(1.0)) }
    };
    Shape::Path(PathShape::closed_line(points, PathStroke::new_uv(width, color)))
}

fn silver(l: &Look, base: Color32) -> [Color32; 4] {
    if l.dark || luma(base) < 0.72 {
        [mix(base, W, 0.62), mix(base, W, 0.24), mix(base, W, 0.07), mix(base, W, 0.38)]
    } else {
        [mix(l.plate, B, 0.12), mix(l.muted, W, 0.45), mix(l.plate, B, 0.16), mix(l.muted, W, 0.3)]
    }
}

pub fn shade(rect: Rect, radius: f32, by: f32) -> Shape {
    let alpha = if now().dark { 110.0 } else { 46.0 };
    let shadow = Shadow { offset: [0, (2.0 * by).round() as i8], blur: (8.0 * by) as u8, spread: 0, color: Color32::from_black_alpha((alpha * by.min(1.0)) as u8) };
    Shape::Rect(shadow.as_shape(rect, radius))
}

pub fn face(rect: Rect, radius: f32, base: Color32, down: bool) -> Shape {
    let l = now();
    let base = if down { mix(base, B, 0.12) } else { base };
    let (top, low) = if !l.dark && luma(base) > 0.72 { (mix(base, W, 0.8), mix(base, B, 0.045)) } else { (mix(base, W, 0.085), mix(base, B, 0.2)) };
    let points = outline(rect.shrink(0.5), radius);
    let y = rect.top() + 1.7;
    let gleam = Stroke::new(1.0, Color32::from_white_alpha(if l.dark { 30 } else { 200 }));
    let mut all = Vec::with_capacity(4);
    if !down {
        all.push(shade(rect, radius, 1.0));
    }
    all.push(sheet(&points, rect, &if down { [low, top] } else { [top, low] }));
    if !down && rect.width() > radius * 2.0 {
        all.push(Shape::line_segment([pos2(rect.left() + radius, y), pos2(rect.right() - radius, y)], gleam));
    }
    all.push(rim(points, 1.2, silver(&l, base)));
    Shape::Vec(all)
}

pub fn deep(rect: Rect, radius: f32, fill: Color32) -> Shape {
    let l = now();
    let big = rect.height() > 90.0;
    let base = mix(fill, B, if l.dark { if big { 0.2 } else { 0.38 } } else if big { 0.0 } else { 0.03 });
    let edge = if l.dark { [mix(fill, B, 0.8), mix(fill, B, 0.6), mix(fill, W, 0.07), mix(fill, W, 0.2)] } else { [mix(fill, B, 0.34), mix(fill, B, 0.22), mix(fill, B, 0.1), mix(fill, W, 0.7)] };
    let points = outline(rect.shrink(0.5), radius);
    Shape::Vec(vec![Shape::Rect(RectShape::filled(rect, radius, base)), rim(points, 1.2, edge)])
}

pub fn lit(rect: Rect, radius: f32, base: Color32, down: bool, power: f32) -> Shape {
    if power > 0.5 { pressed(rect, radius, base) } else { face(rect, radius, base, down) }
}

pub fn pressed(rect: Rect, radius: f32, base: Color32) -> Shape {
    let l = now();
    let points = outline(rect.shrink(0.5), radius);
    let (colors, edge) = if !l.dark && luma(base) > 0.72 {
        ([mix(base, B, 0.17), mix(base, B, 0.06)], [mix(base, B, 0.36), mix(base, B, 0.26), mix(base, B, 0.16), mix(base, B, 0.1)])
    } else {
        ([mix(base, B, 0.64), mix(base, B, 0.34)], [mix(base, B, 0.8), mix(base, B, 0.7), mix(base, W, 0.04), mix(base, W, 0.22)])
    };
    Shape::Vec(vec![sheet(&points, rect, &colors), rim(points, 1.2, edge)])
}

pub fn knob(c: Pos2, r: f32, hot: f32) -> Shape {
    let l = now();
    let rect = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    let colors = if l.dark {
        let k = mix(l.key, W, 0.08 * hot);
        [mix(k, W, 0.3), mix(k, W, 0.1), mix(k, B, 0.3)]
    } else {
        [W, mix(l.plate, B, 0.06 - 0.03 * hot), mix(l.plate, B, 0.16)]
    };
    let points = outline(rect, r);
    Shape::Vec(vec![shade(rect, r, if r > 20.0 { 1.8 } else { 0.8 }), sheet(&points, rect, &colors), rim(points, if r > 20.0 { 1.6 } else { 1.0 }, silver(&l, l.key))])
}

pub fn cap(rect: Rect, hot: f32) -> Shape {
    let l = now();
    let points = outline(rect.shrink(0.5), 3.0);
    let k = if l.dark { mix(l.key, W, 0.62 + 0.12 * hot) } else { mix(l.plate, W, 0.6 + 0.4 * hot) };
    let c = rect.center();
    let groove = Stroke::new(1.6, mix(k, B, 0.5));
    let half = rect.height() * 0.24;
    Shape::Vec(vec![
        shade(rect, 3.0, 0.5),
        sheet(&points, rect, &[mix(k, W, 0.45), mix(k, B, 0.2)]),
        rim(points, 1.0, [W, mix(k, W, 0.35), mix(k, B, 0.3), mix(k, B, 0.25)]),
        Shape::line_segment([c - vec2(0.0, half), c + vec2(0.0, half)], groove),
    ])
}

pub fn frame(p: &Painter, rect: Rect) {
    let l = now();
    let outer = rect.expand(7.0);
    let points = outline(rect.expand(3.5), 9.0);
    let k = l.key;
    let steel = if l.dark { [mix(k, W, 0.34), mix(k, W, 0.14), mix(k, W, 0.04), mix(k, W, 0.18)] } else { [W, mix(l.plate, W, 0.4), mix(l.plate, B, 0.08), mix(l.plate, B, 0.14)] };
    p.add(rim(points, 7.0, steel));
    p.add(rim(outline(outer, 12.0), 1.2, silver(&l, k)));
    p.add(Shape::Rect(RectShape::stroke(rect, 5.0, Stroke::new(1.5, Color32::from_black_alpha(if l.dark { 190 } else { 90 })), StrokeKind::Outside)));
}

pub fn ticks(p: &Painter, c: Pos2, from: f32, to: f32, count: usize, radii: (f32, f32), value: f32) {
    let l = now();
    let off = if l.dark { mix(l.key, W, 0.16) } else { mix(l.plate, B, 0.2) };
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let a = from + (to - from) * t;
        let d = vec2(a.sin(), -a.cos());
        let on = ((value - t) * (count - 1) as f32 + 1.0).clamp(0.0, 1.0) * if value > 0.002 { 1.0 } else { 0.0 };
        let span = [c + d * radii.0, c + d * radii.1];
        p.line_segment(span, Stroke::new(2.0, mix(off, l.accent, on)));
    }
}

pub fn turn(p: &Painter, c: Pos2, r: f32, shown: f32, hot: f32) {
    ticks(p, c, -2.356, 2.356, 28, (r + 6.0, r + 11.0), shown);
    p.add(knob(c, r, hot));
    let a = -2.356 + 4.712 * shown;
    let d = vec2(a.sin(), -a.cos());
    p.line_segment([c + d * (r * 0.56), c + d * (r * 0.84)], Stroke::new(3.0, now().accent));
}

pub fn toggle(p: &Painter, rect: Rect, t: f32, hot: f32) {
    let l = now();
    let well = if l.dark { l.well } else { mix(l.plate, B, 0.14) };
    p.add(deep(rect, 5.0, well));
    let mark = |x: f32, color: Color32| {
        p.rect_filled(Rect::from_center_size(pos2(x, rect.center().y), vec2(4.0, rect.height() * 0.46)), 1.0, color);
    };
    let dull = mix(well, if l.dark { W } else { B }, 0.2);
    let wide = rect.width() * 0.5 - 2.0;
    mark(rect.left() + rect.width() * 0.25, dull.lerp_to_gamma(l.accent, t));
    mark(rect.right() - rect.width() * 0.25, dull);
    let left = rect.left() + 2.0 + (rect.width() - 4.0 - wide) * t;
    p.add(cap(Rect::from_min_size(pos2(left, rect.top() + 2.0), vec2(wide, rect.height() - 4.0)), hot));
}

pub fn track(p: &Painter, rect: Rect, value: f32, color: Color32) {
    let l = now();
    let rect = Rect::from_center_size(rect.center(), vec2(rect.width(), rect.height().clamp(9.0, 14.0)));
    let off = if l.dark { mix(l.key, W, 0.1) } else { mix(l.plate, B, 0.17) };
    let count = ((rect.width() + 3.0) / 7.0).round().max(1.0) as usize;
    let step = (rect.width() + 3.0) / count as f32;
    for i in 0..count {
        let on = value > 0.0 && (i as f32) < value.clamp(0.0, 1.0) * count as f32;
        p.rect_filled(Rect::from_min_size(rect.min + vec2(i as f32 * step, 0.0), vec2(step - 3.0, rect.height())), 1.0, if on { color } else { off });
    }
}

pub fn trigger(p: &Painter, c: Pos2, r: f32, hover: f32, hot: f32, down: bool) {
    let l = now();
    let base = mix(l.accent, W, 0.08 * hover.max(hot));
    let whole = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    p.add(knob(c, r, 0.0));
    let q = whole.shrink(if down { 10.0 } else { 9.0 });
    let points = outline(q, r);
    p.add(sheet(&points, q, &if down { [mix(base, B, 0.12), base] } else { [mix(base, W, 0.2), mix(base, B, 0.12)] }));
    p.add(rim(points, 1.4, [mix(base, W, 0.7), mix(base, W, 0.3), mix(base, B, 0.15), mix(base, W, 0.3)]));
}
