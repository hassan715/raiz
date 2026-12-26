import { useEffect, useMemo, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';

/** Linux desktops draw no shadow or border around windows without native decorations. */
const isLinux = /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent);

/**
 * A 1px outline around the main window on Linux, so it has a clear edge against other
 * windows and the wallpaper. Raiz draws its own title bar, and on Linux such a window
 * gets no shadow or border from the desktop (Windows and macOS add one). Hidden while
 * maximized or fullscreen.
 *
 * It is a border on the app's outer frame (`.app-frame`, see App.css), toggled with a
 * class on <html>, rather than an element on top of the page: a full-window overlay
 * gets its own compositing layer, which froze WebKit on the GPU on Fedora with an
 * AMD card. The content sits inside the border, so nothing can cover it.
 */
export default function WindowOutline() {
  const appWindow = useMemo(() => getCurrentWindow(), []);
  const [isFilling, setIsFilling] = useState(false);

  useEffect(() => {
    if (!isLinux) return;
    let isMounted = true;
    let unlisten: (() => void) | undefined;

    const update = async () => {
      const filling = (await appWindow.isMaximized()) || (await appWindow.isFullscreen());
      if (isMounted) setIsFilling(filling);
    };
    update();
    appWindow.onResized(update).then((fn) => {
      if (isMounted) unlisten = fn;
      else fn();
    });

    return () => {
      isMounted = false;
      unlisten?.();
    };
  }, [appWindow]);

  const showOutline = isLinux && !isFilling;
  useEffect(() => {
    document.documentElement.classList.toggle('window-outline', showOutline);
    return () => document.documentElement.classList.remove('window-outline');
  }, [showOutline]);

  return null;
}
