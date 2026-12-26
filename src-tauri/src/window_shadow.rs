//! A shadow for the main window on Linux.
//!
//! The main window has no decorations (`"decorations": false`), so Raiz can draw the
//! same title bar on every platform. Windows and macOS still give such a window a
//! shadow, but on Linux the shadow is part of the decorations, so the window had none.
//!
//! Giving the GTK window an empty title bar makes GTK draw the window frame itself
//! ("client-side decorations"), as GTK apps with their own title bar do: a shadow
//! outside the window, and none while maximized or tiled. GTK also tells the
//! compositor where the real window edge is, so snapping and resizing keep working.

use gtk::prelude::*;

/// Collapses the empty title bar whatever the GTK theme gives title bars (Breeze and
/// Adwaita set a minimum height and a background), and keeps the window corners
/// square like Raiz's content. Attached to these two widgets only.
const CSS: &str = "
    .raiz-titlebar {
        min-height: 0;
        margin: 0;
        padding: 0;
        border: none;
        background: none;
        box-shadow: none;
    }
    window.raiz-main decoration {
        border-radius: 0;
    }
";

#[cfg(not(tarpaulin_include))]
pub fn enable(window: &tauri::WebviewWindow) {
    let Ok(gtk_window) = window.gtk_window() else {
        return;
    };
    let css = gtk::CssProvider::new();
    if css.load_from_data(CSS.as_bytes()).is_err() {
        return;
    }
    let window_style = gtk_window.style_context();
    window_style.add_class("raiz-main");
    window_style.add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);

    // Empty and zero-height: nothing is drawn above Raiz's own title bar.
    let titlebar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let titlebar_style = titlebar.style_context();
    titlebar_style.add_class("raiz-titlebar");
    titlebar_style.add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    titlebar.set_size_request(-1, 0);
    gtk_window.set_titlebar(Some(&titlebar));
    gtk_window.set_decorated(true);
}
