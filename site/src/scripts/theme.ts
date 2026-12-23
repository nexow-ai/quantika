// Light or dark: the button in the bar switches and remembers it (public/theme.js applies it before
// the first paint), and what draws on a canvas reads its colors here and redraws on "theme".

const root = document.documentElement;

/** A color of the theme's, as CSS has it: `tone('accent')` is --accent. */
export const tone = (name: string) => getComputedStyle(root).getPropertyValue(`--${name}`).trim();

/** A color of the theme's as its red, green and blue, from its #rrggbb. */
export const rgb = (name: string) => [1, 3, 5].map((i) => parseInt(tone(name).slice(i, i + 2), 16));

const meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
const button = document.querySelector<HTMLButtonElement>('#mode');
function show() {
  const light = root.dataset.theme === 'light';
  button?.setAttribute('aria-label', light ? 'Switch to the dark theme' : 'Switch to the light theme');
  button?.setAttribute('aria-pressed', String(light));
  if (meta) meta.content = tone('bg');
}
button?.addEventListener('click', () => {
  root.dataset.theme = root.dataset.theme === 'light' ? 'dark' : 'light';
  try {
    localStorage.setItem('quantika.theme', root.dataset.theme);
  } catch {}
  show();
  document.dispatchEvent(new Event('theme'));
});
show();
