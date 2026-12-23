// The theme before the first paint, so a light page never flashes dark: the visitor's choice,
// else their system's. A file, not inline, as the CSP runs only the site's own scripts. The
// button that changes it is in src/scripts/theme.ts.
try {
  document.documentElement.dataset.theme =
    localStorage.getItem('quantika.theme') || (matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark');
} catch {}
