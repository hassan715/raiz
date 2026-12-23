import { invoke } from '@tauri-apps/api/core';

export const isKeepInTrayEnabled = () => localStorage.getItem('raiz_keep_tray') !== 'false';

/**
 * Shows or hides the tray icon to match the "Keep Raiz in the notification area" setting.
 * The tray is not created at startup, so this is also what first creates it.
 */
export async function syncTrayVisibility(): Promise<void> {
  try {
    await invoke('set_tray_enabled', { enabled: isKeepInTrayEnabled() });
  } catch (error) {
    console.error('Failed to update the tray icon:', error);
  }
}
