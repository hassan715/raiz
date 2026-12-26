import { useEffect } from 'react';

/** Linux desktops draw no shadow or border around windows without native decorations. */
const isLinux = /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent);

/**
 * A 1px outline around the main window on Linux, so it has a clear edge against other
 * windows and the wallpaper. Raiz draws its own title bar, and on Linux such a window
 * gets no shadow or border from the desktop (Windows and macOS add one).
 *
 * It is a border on the app's outer frame (`.app-frame`, see App.css), toggled with a
 * class on <html>.
 *
 * DIAGNOSTIC VERSION: always on, without watching the window state (maximized or
 * fullscreen), to find what freezes the window on Fedora KDE.
 */
export default function WindowOutline() {
  useEffect(() => {
    if (!isLinux) return;
    document.documentElement.classList.add('window-outline');
    return () => document.documentElement.classList.remove('window-outline');
  }, []);

  return null;
}
