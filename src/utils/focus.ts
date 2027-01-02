// Keyboard focus indicator.
//
// Rings show only while the keyboard is being used: any key (not a lone modifier) switches
// the page to keyboard mode, a mouse/touch press switches it back. This is tracked here,
// instead of relying on the browser's :focus-visible, because WebKit (Tauri on Linux/macOS)
// doesn't count focus moved by script as keyboard focus, and React Aria moves focus by script
// to keep Tab inside dialogs: there :focus-visible never matched and no ring was drawn.
// App.css turns the attribute into the `keyboard-focus:` variant and the default outline.

const MODIFIERS = new Set(['Shift', 'Control', 'Alt', 'Meta', 'AltGraph', 'CapsLock']);

export function trackKeyboardFocus() {
  const root = document.documentElement;
  window.addEventListener(
    'keydown',
    (e) => {
      if (!MODIFIERS.has(e.key)) root.setAttribute('data-keyboard', '');
    },
    true
  );
  window.addEventListener('pointerdown', () => root.removeAttribute('data-keyboard'), true);
}

// For custom controls that hide the default outline
export const focusRing = 'outline-none keyboard-focus:ring-2 keyboard-focus:ring-ring';

// For controls inside a clipping container (overflow hidden), where an outer ring is cut off
export const focusRingInset = `${focusRing} keyboard-focus:ring-inset`;
