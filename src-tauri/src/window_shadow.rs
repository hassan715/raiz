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

#[cfg(not(tarpaulin_include))]
pub fn enable(window: &tauri::WebviewWindow) {
    let Ok(gtk_window) = window.gtk_window() else {
        return;
    };
    // Empty and zero-height: nothing is drawn above Raiz's own title bar.
    let titlebar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    titlebar.set_size_request(-1, 0);
    gtk_window.set_titlebar(Some(&titlebar));
    gtk_window.set_decorated(true);
}
