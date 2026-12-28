/** Relative luminance of a #rgb or #rrggbb color (WCAG 2). */
function luminance(hex: string): number {
  let h = hex.replace('#', '');
  if (h.length === 3) h = [...h].map((c) => c + c).join('');
  const [r, g, b] = [0, 2, 4].map((i) => {
    const c = parseInt(h.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** WCAG contrast ratio between two colors, from 1 to 21. */
export function contrastRatio(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** Backgrounds that brand icons sit on (`bg-background`, see App.css). */
const ICON_BACKGROUND = { light: '#ffffff', dark: '#1a1c1e' };

/** WCAG minimum contrast for icons and other graphics. */
const MIN_ICON_CONTRAST = 3;

/**
 * The brand color, if it stays visible on the current background; otherwise undefined,
 * so the icon uses the surrounding text color. Black logos (GitHub, X, Notion) vanish
 * in dark mode, and light ones (Snapchat, Hulu) in light mode.
 */
export function readableBrandColor(color: string, isDark: boolean): string | undefined {
  const background = isDark ? ICON_BACKGROUND.dark : ICON_BACKGROUND.light;
  return contrastRatio(color, background) >= MIN_ICON_CONTRAST ? color : undefined;
}
