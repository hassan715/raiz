import { useEffect, useMemo, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';

/** Linux desktops draw no shadow or border around windows without native decorations. */
const isLinux = /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent);

/**
 * A 1px outline around the main window on Linux, so it has a clear edge against other
 * windows and the wallpaper. Raiz draws its own title bar, and on Linux such a window
 * gets no shadow or border from the desktop (Windows and macOS add one). Hidden while
 * maximized or fullscreen, and it never takes mouse input.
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

  if (!isLinux || isFilling) return null;
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-[9999] border border-window-outline"
    />
  );
}
