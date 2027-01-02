// Keyboard focus indicator for custom controls that hide the browser outline.
// `focus-visible` (and React Aria's data-focus-visible) only match when focus came from
// the keyboard, so clicking doesn't leave a ring behind. Color: --color-ring in App.css.
export const focusRing = 'outline-none focus-visible:ring-2 focus-visible:ring-ring';

// For controls inside a clipping container (overflow hidden), where an outer ring is cut off
export const focusRingInset = `${focusRing} focus-visible:ring-inset`;
