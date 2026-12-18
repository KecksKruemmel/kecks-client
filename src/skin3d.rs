use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, pos2};
use std::f32::consts::PI;

pub struct Skin {
    px: Vec<Color32>,
    pub slim: bool,
}

pub const ANIMS: [(&str, &str); 6] =
    [("ruhig", "Ruhig"), ("winken", "Winken"), ("laufen", "Laufen"), ("tanzen", "Tanzen"), ("jubeln", "Jubeln"), ("keks", "Keks essen")];

const MIX_SECONDS: f64 = 7.0;
const BLEND: f32 = 0.45;

#[derive(Clone, Copy, Default)]
pub struct Pose {
    head: [f32; 2],
    r_arm: [f32; 2],
    l_arm: [f32; 2],
    r_leg: f32,
    l_leg: f32,
    lift: f32,
    spin: f32,
    tilt: f32,
}

impl Pose {
    fn lerp(a: Pose, b: Pose, t: f32) -> Pose {
        let l = |x: f32, y: f32| x + (y - x) * t;
        let l2 = |x: [f32; 2], y: [f32; 2]| [l(x[0], y[0]), l(x[1], y[1])];
        Pose {
            head: l2(a.head, b.head),
            r_arm: l2(a.r_arm, b.r_arm),
            l_arm: l2(a.l_arm, b.l_arm),
            r_leg: l(a.r_leg, b.r_leg),
            l_leg: l(a.l_leg, b.l_leg),
            lift: l(a.lift, b.lift),
            spin: l(a.spin, b.spin),
            tilt: l(a.tilt, b.tilt),
        }
    }
}

fn pose(anim: &str, t: f32) -> Pose {
    let s = |f: f32| (t * f).sin();
    let breath = s(1.6) * 0.04;
    let idle = Pose { head: [s(0.5) * 0.08, s(0.37) * 0.35], r_arm: [s(1.1) * 0.05, -0.06 - breath], l_arm: [-s(1.1) * 0.05, 0.06 + breath], ..Pose::default() };
    match anim {
        "winken" => Pose { head: [0.08, 0.0], r_arm: [0.35, -2.85 + s(8.0) * 0.28], spin: 0.45, tilt: s(8.0) * 0.02, ..idle },
        "laufen" => {
            let w = s(7.0);
            Pose { head: [-0.05, s(0.6) * 0.15], r_arm: [w * 0.7, -0.05], l_arm: [-w * 0.7, 0.05], r_leg: -w * 0.75, l_leg: w * 0.75, lift: (t * 14.0).cos().abs() * 0.6, ..Pose::default() }
        }
        "tanzen" => {
            let b = s(PI * 2.4);
            let up = (t * PI * 1.2).sin() > 0.0;
            let (r, l) = if up { ([0.0, -2.7 + b * 0.25], [0.2, 0.25]) } else { ([0.2, -0.25], [0.0, 2.7 - b * 0.25]) };
            Pose { head: [b.abs() * -0.18, b * 0.25], r_arm: r, l_arm: l, r_leg: b * 0.25, l_leg: -b * 0.25, lift: b.abs() * 0.8, spin: s(PI * 0.6) * 0.5, tilt: b * 0.08 }
        }
        "jubeln" => {
            let j = s(PI * 2.0).abs();
            let wave = s(PI * 4.0) * 0.2;
            Pose { head: [0.35, 0.0], r_arm: [0.0, -2.75 + wave], l_arm: [0.0, 2.75 + wave], r_leg: 0.0, l_leg: 0.0, lift: j * 4.0, ..Pose::default() }
        }
        "keks" => {
            let cycle = (t * 0.9).fract();
            let bite = if cycle < 0.55 { (cycle / 0.55 * PI).sin() } else { 0.0 };
            let chew = if cycle < 0.55 { (t * 22.0).sin() * 0.05 * bite } else { 0.0 };
            Pose { head: [-0.12 * bite + chew, 0.05], r_arm: [1.55 * bite + 0.05, -0.06 + 0.45 * bite], l_arm: idle.l_arm, ..idle }
        }
        _ => idle,
    }
}

pub fn current(anim: &str, t: f64, id_seed: f64) -> (Pose, &'static str) {
    if anim != "mix" {
        let name = ANIMS.iter().find(|a| a.0 == anim).map_or("ruhig", |a| a.0);
        return (pose(name, t as f32), name);
    }
    let slot = ((t + id_seed) / MIX_SECONDS).floor();
    let pick = |n: f64| ANIMS[(n.rem_euclid(ANIMS.len() as f64)) as usize].0;
    let (now, before) = (pick(slot), pick(slot - 1.0));
    let into = ((t + id_seed) - slot * MIX_SECONDS) as f32;
    let a = pose(before, t as f32);
    let b = pose(now, t as f32);
    let k = (into / BLEND).clamp(0.0, 1.0);
    (Pose::lerp(a, b, k * k * (3.0 - 2.0 * k)), now)
}

pub fn label(anim: &str) -> &'static str {
    ANIMS.iter().find(|a| a.0 == anim).map_or("Abwechselnd", |a| a.1)
}

type V3 = [f32; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn rx(v: V3, a: f32) -> V3 {
    let (s, c) = a.sin_cos();
    [v[0], v[1] * c + v[2] * s, -v[1] * s + v[2] * c]
}

fn ry(v: V3, a: f32) -> V3 {
    let (s, c) = a.sin_cos();
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

fn rz(v: V3, a: f32) -> V3 {
    let (s, c) = a.sin_cos();
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]]
}

struct Part {
    min: V3,
    size: [u8; 3],
    uv: [usize; 2],
    overlay: [usize; 2],
    inflate: f32,
    pivot: V3,
    rot: [f32; 3],
}

impl Skin {
    pub fn from_png(png: &[u8], slim: bool) -> Option<Skin> {
        let img = image::load_from_memory(png).ok()?.to_rgba8();
        if img.width() != 64 || !(img.height() == 64 || img.height() == 32) {
            return None;
        }
        let mut px = vec![Color32::TRANSPARENT; 64 * 64];
        for (x, y, p) in img.enumerate_pixels() {
            px[y as usize * 64 + x as usize] = Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]);
        }
        let mut skin = Skin { px, slim };
        if img.height() == 32 {
            skin.mirror_limb([0, 16], [16, 48]);
            skin.mirror_limb([40, 16], [32, 48]);
        }
        Some(skin)
    }

    pub fn keks() -> Skin {
        let mut skin = Skin { px: vec![Color32::TRANSPARENT; 64 * 64], slim: false };
        let tone = Color32::from_rgb(0xe8, 0xb7, 0x8e);
        let hair = Color32::from_rgb(0x4a, 0x2c, 0x1a);
        let dough = Color32::from_rgb(0xd9, 0x9a, 0x4e);
        let chip = Color32::from_rgb(0x3b, 0x22, 0x14);
        let pants = Color32::from_rgb(0x2b, 0x2f, 0x3a);
        let shoe = Color32::from_rgb(0x1c, 0x17, 0x14);
        skin.paint([0, 0], [8, 8, 8], |face, x, y| match face {
            Face::Top => hair,
            Face::Front if y < 2 || (y == 2 && (x < 1 || x > 6)) => hair,
            Face::Front if y == 4 && (x == 2 || x == 5) => Color32::WHITE,
            Face::Front if y == 4 && (x == 1 || x == 6) => Color32::from_rgb(0x2e, 0x5f, 0x8a),
            Face::Front if y == 6 && (3..5).contains(&x) => Color32::from_rgb(0xa8, 0x5a, 0x4a),
            Face::Back => if y < 7 { hair } else { tone },
            Face::Left | Face::Right if y < 3 || (y < 5 && (if face == Face::Right { x < 5 } else { x > 2 })) => hair,
            _ => tone,
        });
        let chips = |x: usize, y: usize| (x * 7 + y * 5) % 11 == 0;
        skin.paint([16, 16], [8, 12, 4], |_, x, y| if chips(x, y) { chip } else { dough });
        for uv in [[40, 16], [32, 48]] {
            skin.paint(uv, [4, 12, 4], |face, x, y| match face {
                Face::Bottom => tone,
                _ if y >= 9 => tone,
                _ if chips(x + 3, y) => chip,
                _ => dough,
            });
        }
        for uv in [[0, 16], [16, 48]] {
            skin.paint(uv, [4, 12, 4], |face, _, y| if face == Face::Bottom || y >= 10 { shoe } else { pants });
        }
        skin
    }

    fn paint(&mut self, uv: [usize; 2], size: [usize; 3], color: impl Fn(Face, usize, usize) -> Color32) {
        for face in Face::ALL {
            let (u, v, w, h) = face.region(uv, size);
            for y in 0..h {
                for x in 0..w {
                    self.px[(v + y) * 64 + u + x] = color(face, x, y);
                }
            }
        }
    }

    fn mirror_limb(&mut self, from: [usize; 2], to: [usize; 2]) {
        let size = [4, 12, 4];
        for face in Face::ALL {
            let source = match face {
                Face::Right => Face::Left,
                Face::Left => Face::Right,
                f => f,
            };
            let (su, sv, w, h) = source.region(from, size);
            let (du, dv, _, _) = face.region(to, size);
            for y in 0..h {
                for x in 0..w {
                    self.px[(dv + y) * 64 + du + x] = self.px[(sv + y) * 64 + su + w - 1 - x];
                }
            }
        }
    }

    fn parts(&self, p: &Pose) -> [Part; 6] {
        let arm = if self.slim { 3 } else { 4 };
        let shoulder = if self.slim { 5.5 } else { 6.0 };
        let part = |min: V3, size: [u8; 3], uv, overlay, inflate, pivot, rot| Part { min, size, uv, overlay, inflate, pivot, rot };
        [
            part([-4.0, 24.0, -4.0], [8, 8, 8], [0, 0], [32, 0], 0.5, [0.0, 24.0, 0.0], [p.head[0], p.head[1], 0.0]),
            part([-4.0, 12.0, -2.0], [8, 12, 4], [16, 16], [16, 32], 0.25, [0.0, 24.0, 0.0], [0.0; 3]),
            part([-4.0 - arm as f32, 12.0, -2.0], [arm, 12, 4], [40, 16], [40, 32], 0.25, [-shoulder, 22.0, 0.0], [p.r_arm[0], 0.0, p.r_arm[1]]),
            part([4.0, 12.0, -2.0], [arm, 12, 4], [32, 48], [48, 48], 0.25, [shoulder, 22.0, 0.0], [p.l_arm[0], 0.0, p.l_arm[1]]),
            part([-4.0, 0.0, -2.0], [4, 12, 4], [0, 16], [0, 32], 0.25, [-2.0, 12.0, 0.0], [p.r_leg, 0.0, 0.0]),
            part([0.0, 0.0, -2.0], [4, 12, 4], [16, 48], [0, 48], 0.25, [2.0, 12.0, 0.0], [p.l_leg, 0.0, 0.0]),
        ]
    }

    pub fn draw(&self, painter: &Painter, rect: Rect, pose: &Pose, yaw: f32, alpha: f32) {
        let scale = (rect.height() / 36.0).min(rect.width() / 20.0);
        let feet = pos2(rect.center().x, rect.bottom() - scale * 1.5);
        let ground = [feet.x - 6.5 * scale, feet.y - 1.2 * scale, 13.0 * scale, 2.4 * scale];
        let shadow = (70.0 * alpha / (1.0 + pose.lift * 0.15)) as u8;
        painter.add(egui_ellipse(ground, Color32::from_black_alpha(shadow)));

        let view = |v: V3| -> V3 {
            let v = rz(v, pose.tilt);
            let v = ry(v, yaw + pose.spin);
            let v = add(v, [0.0, pose.lift, 0.0]);
            rx(sub(v, [0.0, 16.0, 0.0]), -0.12)
        };
        let distance = 90.0;
        let project = |v: V3| -> Pos2 {
            let k = distance / (distance - v[2]);
            pos2(feet.x + v[0] * scale * k, feet.y - 16.0 * scale - v[1] * scale * k)
        };
        let light = {
            let l: V3 = [-0.35, 0.75, 0.55];
            let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
            mul(l, 1.0 / n)
        };

        let mut quads: Vec<(f32, [Pos2; 4], Color32)> = Vec::with_capacity(4096);
        for part in self.parts(pose) {
            let place = |v: V3| -> V3 {
                let local = sub(v, part.pivot);
                let local = rx(local, part.rot[0]);
                let local = ry(local, part.rot[1]);
                let local = rz(local, part.rot[2]);
                view(add(local, part.pivot))
            };
            for (uv, inflate, cutout) in [(part.uv, 0.0, false), (part.overlay, part.inflate, true)] {
                let [w, h, d] = part.size.map(|s| s as usize);
                let lo = sub(part.min, [inflate; 3]);
                let hi = add(part.min, add([w as f32, h as f32, d as f32], [inflate; 3]));
                for face in Face::ALL {
                    let (u0, v0, fw, fh) = face.region(uv, [w, h, d]);
                    let (origin, du, dv, normal) = face.frame(lo, hi, fw, fh);
                    let o = place(origin);
                    let eu = sub(place(add(origin, du)), o);
                    let ev = sub(place(add(origin, dv)), o);
                    let n = sub(place(add(origin, normal)), o);
                    let center = add(o, add(mul(eu, fw as f32 / 2.0), mul(ev, fh as f32 / 2.0)));
                    let to_eye = sub([0.0, 0.0, distance], center);
                    if n[0] * to_eye[0] + n[1] * to_eye[1] + n[2] * to_eye[2] <= 0.0 {
                        continue;
                    }
                    let shade = 0.62 + 0.38 * (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).max(0.0);
                    for y in 0..fh {
                        for x in 0..fw {
                            let c = self.px[(v0 + y) * 64 + u0 + x];
                            if cutout && c.a() < 128 {
                                continue;
                            }
                            let p = add(o, add(mul(eu, x as f32), mul(ev, y as f32)));
                            let corners = [p, add(p, eu), add(add(p, eu), ev), add(p, ev)];
                            let depth = p[2] + (eu[2] + ev[2]) * 0.5 + if cutout { 0.01 } else { 0.0 };
                            let lit = |ch: u8| (ch as f32 * shade) as u8;
                            let color = Color32::from_rgba_unmultiplied(lit(c.r()), lit(c.g()), lit(c.b()), (255.0 * alpha) as u8);
                            quads.push((depth, corners.map(project), color));
                        }
                    }
                }
            }
        }
        quads.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut mesh = Mesh::default();
        for (_, p, color) in quads {
            let i = mesh.vertices.len() as u32;
            for v in p {
                mesh.colored_vertex(v, color);
            }
            mesh.add_triangle(i, i + 1, i + 2);
            mesh.add_triangle(i, i + 2, i + 3);
        }
        painter.add(mesh);
    }
}

fn egui_ellipse(r: [f32; 4], color: Color32) -> eframe::egui::Shape {
    let center = pos2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    eframe::egui::Shape::ellipse_filled(center, eframe::egui::vec2(r[2] / 2.0, r[3] / 2.0), color)
}

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Top,
    Bottom,
    Right,
    Front,
    Left,
    Back,
}

impl Face {
    const ALL: [Face; 6] = [Face::Top, Face::Bottom, Face::Right, Face::Front, Face::Left, Face::Back];

    fn region(self, uv: [usize; 2], [w, h, d]: [usize; 3]) -> (usize, usize, usize, usize) {
        let [u, v] = uv;
        match self {
            Face::Top => (u + d, v, w, d),
            Face::Bottom => (u + d + w, v, w, d),
            Face::Right => (u, v + d, d, h),
            Face::Front => (u + d, v + d, w, h),
            Face::Left => (u + d + w, v + d, d, h),
            Face::Back => (u + 2 * d + w, v + d, w, h),
        }
    }

    fn frame(self, lo: V3, hi: V3, fw: usize, fh: usize) -> (V3, V3, V3, V3) {
        let size = sub(hi, lo);
        let (sx, sy, sz) = (size[0], size[1], size[2]);
        let (fw, fh) = (fw as f32, fh as f32);
        match self {
            Face::Front => ([lo[0], hi[1], hi[2]], [sx / fw, 0.0, 0.0], [0.0, -sy / fh, 0.0], [0.0, 0.0, 1.0]),
            Face::Back => ([hi[0], hi[1], lo[2]], [-sx / fw, 0.0, 0.0], [0.0, -sy / fh, 0.0], [0.0, 0.0, -1.0]),
            Face::Right => ([lo[0], hi[1], lo[2]], [0.0, 0.0, sz / fw], [0.0, -sy / fh, 0.0], [-1.0, 0.0, 0.0]),
            Face::Left => ([hi[0], hi[1], hi[2]], [0.0, 0.0, -sz / fw], [0.0, -sy / fh, 0.0], [1.0, 0.0, 0.0]),
            Face::Top => ([lo[0], hi[1], lo[2]], [sx / fw, 0.0, 0.0], [0.0, 0.0, sz / fh], [0.0, 1.0, 0.0]),
            Face::Bottom => ([lo[0], lo[1], hi[2]], [sx / fw, 0.0, 0.0], [0.0, 0.0, -sz / fh], [0.0, -1.0, 0.0]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_tile_the_head() {
        assert_eq!(Face::Front.region([0, 0], [8, 8, 8]), (8, 8, 8, 8));
        assert_eq!(Face::Back.region([0, 0], [8, 8, 8]), (24, 8, 8, 8));
        assert_eq!(Face::Bottom.region([40, 16], [3, 12, 4]), (47, 16, 3, 4));
    }

    #[test]
    fn mix_cycles_through_all() {
        let names: Vec<&str> = (0..ANIMS.len()).map(|i| current("mix", i as f64 * MIX_SECONDS + 3.0, 0.0).1).collect();
        assert_eq!(names, ANIMS.map(|a| a.0));
    }
}
