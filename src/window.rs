use eframe::egui::{self, CursorIcon, ResizeDirection, Sense, Stroke, ViewportCommand, pos2, vec2};
use crate::lang::tr;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};

use crate::theme;

const EDGE: f32 = 5.0;

pub fn round_corners(frame: &eframe::Frame) {
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::Win32(h) = handle.as_raw() else { return };
    let pref = DWMWCP_ROUND;
    unsafe {
        DwmSetWindowAttribute(h.hwnd.get() as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const _ as *const _, size_of_val(&pref) as u32);
    }
}

fn maximized(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

pub fn resize_edges(ctx: &egui::Context) {
    if maximized(ctx) {
        return;
    }
    let (pos, pressed, rect) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed(), i.content_rect()));
    let Some(p) = pos else { return };
    let (l, r) = (p.x - rect.left() < EDGE, rect.right() - p.x < EDGE);
    let (t, b) = (p.y - rect.top() < EDGE, rect.bottom() - p.y < EDGE);
    let (dir, cursor) = match (l, r, t, b) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        (true, ..) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, true, ..) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if pressed {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

pub fn drag_area(ui: &mut egui::Ui, rect: egui::Rect) {
    let ctx = ui.ctx().clone();
    let drag = ui.interact(rect, ui.scope_id().with("drag"), Sense::click_and_drag());
    if drag.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized(&ctx)));
    } else if drag.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

pub const CONTROLS_WIDTH: f32 = 138.0;

pub fn controls(ui: &mut egui::Ui, top_right: egui::Pos2) {
    let ctx = ui.ctx().clone();
    let max = maximized(&ctx);
    let commands = [ViewportCommand::Minimized(true), ViewportCommand::Maximized(!max), ViewportCommand::Close];
    let names = [tr("Minimieren"), tr("Maximieren"), tr("Schließen")];
    for (n, command) in commands.into_iter().enumerate() {
        if theme::device() {
            let c = pos2(top_right.x - 18.0 - 34.0 * (2 - n) as f32, top_right.y + 32.0);
            let rect = egui::Rect::from_center_size(c, vec2(32.0, 32.0));
            let resp = ui.interact(rect, ui.scope_id().with(("knopf", n)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, names[n]));
            crate::kit::round_button(ui, ui.painter(), c, ["klein", "gross", "zu"][n], resp.hovered() || resp.has_focus());
            if resp.clicked() {
                ctx.send_viewport_cmd(command);
            }
            continue;
        }
        let rect = egui::Rect::from_min_size(pos2(top_right.x - CONTROLS_WIDTH + 46.0 * n as f32, top_right.y), vec2(46.0, 34.0));
        let resp = ui.interact(rect, ui.scope_id().with(("control", n)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, names[n]));
        if resp.hovered() {
            ui.painter().rect_filled(rect.shrink(3.0), 6.0, if n == 2 { theme::DANGER() } else { theme::HOVER() });
        }
        let c = rect.center();
        let line = Stroke::new(1.0, if resp.hovered() { theme::TEXT() } else { theme::MUTED() });
        let p = ui.painter();
        match n {
            0 => {
                p.line_segment([c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)], line);
            }
            1 => {
                p.rect_stroke(egui::Rect::from_center_size(c, vec2(9.0, 9.0)), 1.0, line, egui::StrokeKind::Middle);
            }
            _ => {
                p.line_segment([c + vec2(-4.5, -4.5), c + vec2(4.5, 4.5)], line);
                p.line_segment([c + vec2(4.5, -4.5), c + vec2(-4.5, 4.5)], line);
            }
        }
        if resp.clicked() {
            ctx.send_viewport_cmd(command);
        }
    }
}
