// What the site says about Quantika, read from the code at build time so the two can't drift
// apart. Each read is checked: a change the site can't follow fails the build with what to fix.

import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

const REPO = join(process.cwd(), '..');
export const read = (path: string) => readFileSync(join(REPO, path), 'utf8');

export const GITHUB = 'https://github.com/nexow-ai/quantika';
export const INSTALL = 'curl -fsSL https://quantika.trade/install.sh | sh';

/** Where GitHub keeps the newest release's `file`. */
export const download = (file: string) => `${GITHUB}/releases/latest/download/${file}`;

const between = (text: string, from: string, to = '\n];') => {
  const at = text.indexOf(from);
  return at < 0 ? '' : text.slice(at, text.indexOf(to, at));
};

function load() {
  const version = read('Cargo.toml').match(/^version = "(.+)"/m)?.[1] ?? '';
  const venues = [...between(read('crates/cli/src/panes/data.rs'), 'const VENUE_ROWS').matchAll(/\(\s*"([^"]+)",\s*"([^"]*)",\s*"([^"]+)",\s*(true|false),?\s*\)/g)].map(
    ([, name, prefix, does, here]) => ({ name, prefix, does, here: here === 'true' }),
  );
  const keymap = read('crates/cli/src/keymap.rs');
  const footer = [...(keymap.match(/pub const FOOTER[^=]*= \[([\s\S]*?)\];/)?.[1] ?? '').matchAll(/\("([^"]+)", "([^"]+)"\)/g)].map(([, label]) => label);
  const claude = read('crates/cli/src/claude.rs');
  const agents = [
    { label: 'Terminal', program: '$SHELL', menu: '' },
    { label: 'Claude Code', program: 'claude', menu: '1' },
    ...[...between(claude, 'pub static AGENTS').matchAll(/(?:agent_row\(\s*|label: )"([^"]+)",\s*(?:program: )?"([^"]+)"/g)].map(([, label, program], i) => ({ label, program, menu: '23456789abc'[i] })),
  ].map((a, i) => ({ ...a, key: '123456789abcdefgh'[i] }));
  const metrics = [...between(read('crates/engine/src/stats.rs'), 'vec![', '\n    ]').matchAll(/\(\s*"(\w+)",/g)].map((m) => m[1]);
  const strategies = readdirSync(join(REPO, 'crates/strategies/src'))
    .map((file) => read(`crates/strategies/src/${file}`).match(/^\s*name: "(\w+)",\s*\n\s*about: "([^"]+)"/m))
    .filter((m) => !!m)
    .map(([, name, about]) => ({ name, about }));
  const skills = Object.keys(JSON.parse(read('skills-lock.json')).skills ?? {});
  const rows = read('crates/data/src/library.tsv').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));
  const library = { markets: rows.length, categories: new Set(rows.map((r) => r[0])).size, regions: new Set(rows.map((r) => r[1])).size };
  const made = [...read('.github/workflows/installers.yml').matchAll(/- name: (Quantika-\S+)/g)].map(([, name]) => name);
  const installer = (like: string) => made.find((name) => name.includes(like)) ?? '';
  const installers = { windows: installer('windows'), silicon: installer('apple-silicon'), intel: installer('intel'), linux: installer('linux') };
  const problems = [
    !version && 'no version in Cargo.toml',
    venues.length < 3 && 'unreadable VENUE_ROWS in crates/cli/src/panes/data.rs',
    footer.length < 5 && 'no FOOTER in crates/cli/src/keymap.rs',
    agents.length < 10 && `${agents.length} agents in crates/cli/src/claude.rs, expected 10 or more`,
    metrics.length < 10 && 'unreadable metrics in crates/engine/src/stats.rs',
    !strategies.some((s) => s.name === 'sma_cross') && 'no sma_cross in crates/strategies/src',
    Object.values(installers).includes('') && 'an installer missing in .github/workflows/installers.yml',
    !skills.length && 'no skills in skills-lock.json',
    (library.markets < 1000 || library.categories < 10) && `${library.markets} markets in ${library.categories} categories in crates/data/src/library.tsv, expected 1,000 in 10 or more`,
  ].filter(Boolean);
  if (problems.length) throw new Error(`site/src/lib/facts.ts can't read the code it describes: ${problems.join('; ')}`);
  return { version, venues, footer, agents, metrics, strategies, skills, library, installers };
}

export const facts = load();
