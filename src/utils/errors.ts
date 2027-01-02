// Turns an error from a Tauri command into a message for people.
//
// The backend's own messages that are written for people are shown (some reworded);
// anything else (OS errors such as "Permission denied (os error 13)", encryption or
// file-format errors) is logged for debugging and replaced by the caller's fallback.

const KNOWN: [RegExp, string | null][] = [
  // Shown as they are (null)
  [/^A vault named '.*' already exists\.$/, null],
  [/^Vault name cannot be empty\.$/, null],
  [/^A vault already exists on this machine\.$/, null],
  // Reworded
  [/^Invalid Password\b/, 'Incorrect password. Try again.'],
  [/^Incorrect current Master Password\b/, 'Current password is incorrect.'],
  [/^Invalid recovery phrase\b/, 'Invalid recovery phrase. Check spelling and spacing.'],
  [/^Cannot delete the default Personal vault\b/, "The Personal vault can't be deleted."],
  [/^Cannot edit the default Personal vault\b/, "The Personal vault can't be changed."],
  [/^Vault is (currently )?locked\b/, 'Raiz is locked. Unlock it and try again.'],
  [/^Account not found\b/, 'This item no longer exists.'],
  [/^Vault not found\.$/, 'This vault no longer exists.'],
];

export function friendlyError(error: unknown, fallback: string): string {
  const raw = (error instanceof Error ? error.message : String(error ?? '')).trim();
  for (const [pattern, message] of KNOWN) {
    if (pattern.test(raw)) return message ?? raw;
  }
  console.error(fallback, raw);
  return fallback;
}

/** Errors about the vault name itself, shown under the name field. */
export const isVaultNameError = (message: string) =>
  /^A vault named '.*' already exists\.$|^Vault name cannot be empty\.$/.test(message);
