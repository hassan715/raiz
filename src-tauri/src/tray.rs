//! The tray icon in the notification area.
//!
//! As in most desktop apps, a left click brings back a hidden window, and on a
//! showing window runs the action chosen in Settings ("Click the icon to": hide the
//! window, or lock the vault and hide it); a right click opens a menu. The setting
//! lives in the frontend, so that action is sent to it as an event; App.tsx handles it.
//!
//! On Linux, Tauri's tray draws through libappindicator, which opens the menu on
//! every click and never tells the app about it. So Linux uses ksni instead, which
//! speaks the StatusNotifierItem D-Bus protocol directly, as Qt and Electron apps
//! do: the desktop calls `Activate` on a left click and shows the menu on a right
//! click. Tauri's tray remains the fallback for desktops without a StatusNotifierItem
//! host, where libappindicator falls back to an XEmbed icon.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

/// Id of Tauri's tray icon, used to find it again.
const TRAY_ID: &str = "raiz-tray";
/// Sent to the frontend on a left click on a showing window; it runs the action
/// chosen in Settings.
const LEFT_CLICK_EVENT: &str = "tray-left-clicked";
/// Sent to the frontend when "Lock Raiz" is chosen in the menu.
const LOCK_EVENT: &str = "tray-lock-clicked";

/// Tray state kept between `set_tray_enabled` calls.
#[derive(Default)]
pub struct TrayState {
    #[cfg(target_os = "linux")]
    sni: std::sync::Mutex<sni::SniState>,
}

/// Shows the main window if it is hidden, hides it otherwise.
#[cfg(not(tarpaulin_include))]
fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

/// Left click. A hidden or minimized window is brought back here in Rust: the page
/// of a hidden window may be suspended (WebKitGTK on Wayland) and miss events.
/// When the window is showing, the page runs the "Click the icon to" action:
/// hide the window, or lock the vault and hide it.
#[cfg(not(tarpaulin_include))]
fn on_left_click(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let minimized = window.is_minimized().unwrap_or(false);
    if visible && !minimized {
        let _ = app.emit(LEFT_CLICK_EVENT, ());
    } else {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// "Lock Raiz" in the menu. The keys are wiped here right away, so the vault is
/// locked even if the hidden window's page is suspended; the page then switches
/// to the unlock screen when it gets the event.
#[cfg(not(tarpaulin_include))]
fn on_lock(app: &AppHandle) {
    crate::wipe_vault_keys(&app.state::<crate::AppState>());
    let _ = app.emit(LOCK_EVENT, ());
}

/// Builds Tauri's tray icon: the tray on Windows and macOS, and the fallback on Linux.
#[cfg(not(tarpaulin_include))]
fn build_tauri_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle_i = MenuItem::with_id(app, "toggle", "Show/Hide Raiz", true, None::<&str>)?;
    let lock_i = MenuItem::with_id(app, "lock", "Lock Raiz", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit Raiz", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle_i, &lock_i, &separator, &quit_i])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("Raiz")
        .menu(&menu)
        // The menu opens on a right click; a left click runs the chosen action.
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_main_window(app),
            "lock" => on_lock(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                on_left_click(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Shows or hides Tauri's tray icon, creating it the first time it is shown.
///
/// With the setting off at launch the icon is never created, so StatusNotifierItem
/// trays don't reserve an empty slot for it. Once created it is only hidden and
/// shown: removing it leaves its D-Bus object behind, and a new tray with the same
/// id then fails to register.
#[cfg(not(tarpaulin_include))]
fn set_tauri_tray_enabled(app: &AppHandle, enabled: bool) -> Result<(), String> {
    match app.tray_by_id(TRAY_ID) {
        Some(tray) => tray.set_visible(enabled).map_err(|e| e.to_string()),
        None if enabled => build_tauri_tray(app).map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// Shows or hides the tray icon to match the "Keep Raiz in the notification area"
/// setting, which lives in the frontend's localStorage (see src/utils/tray.ts).
/// The icon is not created at startup; this is also what first creates it.
#[cfg(not(tarpaulin_include))]
#[tauri::command]
pub fn set_tray_enabled(
    app: AppHandle,
    state: tauri::State<'_, TrayState>,
    enabled: bool,
) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if sni::set_enabled(&app, &state, enabled) {
        return Ok(());
    }
    #[cfg(not(target_os = "linux"))]
    let _ = state;
    set_tauri_tray_enabled(&app, enabled)
}

#[cfg(target_os = "linux")]
mod sni {
    use super::{on_left_click, on_lock, toggle_main_window};
    use ksni::TrayMethods;
    use tauri::AppHandle;

    /// Where the StatusNotifierItem tray stands.
    #[derive(Default)]
    pub enum SniState {
        /// Not started yet, or stopped because the setting was turned off.
        #[default]
        Stopped,
        Running(ksni::Handle<RaizTray>),
        /// No StatusNotifierItem host (or no D-Bus): Tauri's tray is used instead.
        Unavailable,
    }

    pub struct RaizTray {
        app: AppHandle,
        icon: Vec<ksni::Icon>,
    }

    /// Runs `f` on the main thread. ksni calls the tray from its own thread, and the
    /// window calls block on the main thread, which may itself be waiting for ksni
    /// in `set_enabled`.
    #[cfg(not(tarpaulin_include))]
    fn on_main_thread(app: &AppHandle, f: fn(&AppHandle)) {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || f(&handle));
    }

    #[cfg(not(tarpaulin_include))]
    impl ksni::Tray for RaizTray {
        // A left click calls `activate`; only a right click opens the menu.
        const MENU_ON_ACTIVATE: bool = false;

        fn id(&self) -> String {
            "raiz".into()
        }

        fn title(&self) -> String {
            "Raiz".into()
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            self.icon.clone()
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            on_main_thread(&self.app, on_left_click);
        }

        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::StandardItem;
            vec![
                StandardItem {
                    label: "Show/Hide Raiz".into(),
                    activate: Box::new(|tray: &mut Self| {
                        on_main_thread(&tray.app, toggle_main_window)
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Lock Raiz".into(),
                    activate: Box::new(|tray: &mut Self| on_main_thread(&tray.app, on_lock)),
                    ..Default::default()
                }
                .into(),
                ksni::MenuItem::Separator,
                StandardItem {
                    label: "Quit Raiz".into(),
                    activate: Box::new(|tray: &mut Self| tray.app.exit(0)),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    /// Converts RGBA pixels to the ARGB32 (network byte order) that
    /// StatusNotifierItem icons use.
    pub fn rgba_to_argb(rgba: &[u8]) -> Vec<u8> {
        let (pixels, _) = rgba.as_chunks::<4>();
        pixels
            .iter()
            .flat_map(|&[r, g, b, a]| [a, r, g, b])
            .collect()
    }

    #[cfg(not(tarpaulin_include))]
    fn app_icon(app: &AppHandle) -> Vec<ksni::Icon> {
        app.default_window_icon()
            .map(|icon| ksni::Icon {
                width: icon.width() as i32,
                height: icon.height() as i32,
                data: rgba_to_argb(icon.rgba()),
            })
            .into_iter()
            .collect()
    }

    /// Starts or stops the StatusNotifierItem tray. Returns false when it isn't
    /// available, so the caller uses Tauri's tray instead.
    ///
    /// Stopping closes the tray's D-Bus connection, so the desktop drops the item
    /// entirely instead of keeping an empty slot for it.
    #[cfg(not(tarpaulin_include))]
    pub fn set_enabled(app: &AppHandle, state: &super::TrayState, enabled: bool) -> bool {
        let mut sni = state.sni.lock().unwrap_or_else(|e| e.into_inner());
        match (&*sni, enabled) {
            (SniState::Unavailable, _) => false,
            (SniState::Running(_), true) | (SniState::Stopped, false) => true,
            (SniState::Running(handle), false) => {
                tauri::async_runtime::block_on(handle.shutdown());
                *sni = SniState::Stopped;
                true
            }
            (SniState::Stopped, true) => {
                let tray = RaizTray {
                    app: app.clone(),
                    icon: app_icon(app),
                };
                match tauri::async_runtime::block_on(tray.spawn()) {
                    Ok(handle) => {
                        *sni = SniState::Running(handle);
                        true
                    }
                    Err(error) => {
                        eprintln!(
                            "StatusNotifierItem tray unavailable, using the fallback: {error}"
                        );
                        *sni = SniState::Unavailable;
                        false
                    }
                }
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::sni::rgba_to_argb;

    #[test]
    fn rgba_pixels_become_argb() {
        let rgba = [1, 2, 3, 4, 10, 20, 30, 40];
        assert_eq!(rgba_to_argb(&rgba), vec![4, 1, 2, 3, 40, 10, 20, 30]);
    }

    #[test]
    fn incomplete_trailing_pixel_is_ignored() {
        assert_eq!(rgba_to_argb(&[1, 2, 3, 4, 5]), vec![4, 1, 2, 3]);
    }
}
