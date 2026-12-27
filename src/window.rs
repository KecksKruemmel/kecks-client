use eframe::egui::{self, CursorIcon, ResizeDirection, Sense, ViewportCommand, pos2, vec2};
use crate::lang::tr;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow, WM_CLOSE,
};
use windows_sys::core::BOOL;

const EDGE: f32 = 5.0;

pub fn round_corners(frame: &eframe::Frame) {
    let Ok(handle) = frame.window_handle() else { return };
    let RawWindowHandle::Win32(h) = handle.as_raw() else { return };
    let pref = DWMWCP_ROUND;
    unsafe {
        DwmSetWindowAttribute(h.hwnd.get() as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const _ as *const _, size_of_val(&pref) as u32);
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn first_instance() -> bool {
    let root = crate::net::sha1_hex(crate::store::ROOT.as_os_str().as_encoded_bytes());
    let name = wide(&format!("Local\\KecksClient-{root}"));
    let (class, title) = (wide("Window Class"), wide("Kecks Client"));
    unsafe {
        CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        let other = FindWindowW(class.as_ptr(), title.as_ptr());
        if !other.is_null() {
            if IsIconic(other) != 0 {
                ShowWindow(other, SW_RESTORE);
            }
            SetForegroundWindow(other);
        }
    }
    false
}

pub fn close_windows(pid: u32) -> bool {
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        let mut owner = 0;
        unsafe {
            let (pid, found) = &mut *(data as *mut (u32, bool));
            GetWindowThreadProcessId(hwnd, &mut owner);
            if owner == *pid && IsWindowVisible(hwnd) != 0 {
                *found |= PostMessageW(hwnd, WM_CLOSE, 0, 0) != 0;
            }
        }
        1
    }
    let mut state = (pid, false);
    unsafe { EnumWindows(Some(each), &mut state as *mut (u32, bool) as LPARAM) };
    state.1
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
        let c = pos2(top_right.x - 18.0 - 34.0 * (2 - n) as f32, top_right.y + 32.0);
        let rect = egui::Rect::from_center_size(c, vec2(32.0, 32.0));
        let resp = ui.interact(rect, ui.scope_id().with(("knopf", n)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, names[n]));
        crate::kit::round_button(ui, ui.painter(), c, ["klein", "gross", "zu"][n], resp.hovered() || resp.has_focus());
        if resp.clicked() {
            ctx.send_viewport_cmd(command);
        }
    }
}
