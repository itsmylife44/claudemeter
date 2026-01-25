use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime,
};
use tauri_plugin_positioner::{Position, WindowExt};

use crate::icon::{generate_icon, IconColor};

pub const MAIN_WINDOW_LABEL: &str = "main";

pub struct TrayManager {
    percentage: u8,
    color: IconColor,
}

impl TrayManager {
    pub fn new() -> Self {
        Self {
            percentage: 0,
            color: IconColor::Green,
        }
    }

    pub fn percentage(&self) -> u8 {
        self.percentage
    }

    pub fn color(&self) -> IconColor {
        self.color
    }

    pub fn update(&mut self, percentage: u8, color: IconColor) {
        self.percentage = percentage;
        self.color = color;
    }
}

impl Default for TrayManager {
    fn default() -> Self {
        Self::new()
    }
}

fn create_icon_image(percentage: u8, color: IconColor) -> Image<'static> {
    let png_bytes = generate_icon(percentage, color);
    let img = image::load_from_memory(&png_bytes).expect("Failed to decode PNG");
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    Image::new_owned(rgba.into_raw(), width, height)
}

pub fn create_tray<R: Runtime>(app: &AppHandle<R>) -> Result<TrayIcon<R>, tauri::Error> {
    let icon = create_icon_image(0, IconColor::Green);
    let menu = create_tray_menu(app)?;

    let tray = TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .icon_as_template(cfg!(target_os = "macos"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                toggle_popover(app);
            }
        })
        .on_menu_event(|app, event| {
            handle_menu_event(app, event.id.as_ref());
        })
        .build(app)?;

    Ok(tray)
}

fn create_tray_menu<R: Runtime>(app: &AppHandle<R>) -> Result<Menu<R>, tauri::Error> {
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", "Refresh Now", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    Menu::with_items(app, &[&open, &settings, &refresh, &quit])
}

fn toggle_popover<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.move_window(Position::TopRight);
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, menu_id: &str) {
    match menu_id {
        "open" => {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                let _ = window.move_window(Position::TopRight);
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        "settings" => {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                let _ = window.emit("navigate", "/settings");
                let _ = window.move_window(Position::TopRight);
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        "refresh" => {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                let _ = window.emit("refresh", ());
            }
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    }
}

pub fn update_tray_icon<R: Runtime>(
    tray: &TrayIcon<R>,
    percentage: u8,
    color: IconColor,
) -> Result<(), tauri::Error> {
    let icon = create_icon_image(percentage, color);
    tray.set_icon(Some(icon))?;
    Ok(())
}

pub fn show_popover<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri::Error> {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        if !window.is_visible().unwrap_or(false) {
            window.move_window(Position::TopRight)?;
        }
        window.show()?;
        window.set_focus()?;
    }
    Ok(())
}

pub fn hide_popover<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri::Error> {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        window.hide()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
