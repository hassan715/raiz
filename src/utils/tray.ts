import { TrayIcon } from '@tauri-apps/api/tray';

// Must match TRAY_ID in src-tauri/src/lib.rs
const TRAY_ID = 'raiz-tray';

export const isKeepInTrayEnabled = () => localStorage.getItem('raiz_keep_tray') !== 'false';

/** Shows or hides the tray icon to match the "Keep Raiz in the notification area" setting. */
export async function syncTrayVisibility(): Promise<void> {
  try {
    const tray = await TrayIcon.getById(TRAY_ID);
    await tray?.setVisible(isKeepInTrayEnabled());
  } catch (error) {
    console.error('Failed to update tray icon visibility:', error);
  }
}
