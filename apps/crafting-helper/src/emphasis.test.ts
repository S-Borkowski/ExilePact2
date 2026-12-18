// The emphasis rule (`ui-design.md` § "Accessibility" › "Emphasis"): text
// the player acts on or compares is drawn in the primary text token, and
// that token reads at 4.5:1 or more on the ground it sits on, in both
// themes. The table in that section is the list; this file reads it, the
// components' `<style>` blocks and the two token files from disk, so it
// checks the source that ships, not a copy. jsdom does no layout, and the
// Exile ground is a texture, so the surfaces are the tokens the table names;
// `npm run corner-safety` stays the rendered check.

import { describe, expect, it } from 'vitest';
import { readBytes } from './test-support';

const decode = (bytes: Uint8Array) => new TextDecoder().decode(bytes).replace(/\r/g, '');

/** One row of the Emphasis table. */
interface Row {
  file: string;
  selector: string;
  token: string;
  surfaces: string[];
}

/** One style rule: its selector list, split and normalised, and its colour values in order. */
interface Rule {
  selectors: string[];
  colors: string[];
}

const norm = (s: string) => s.replace(/\s+/g, ' ').replace(/"/g, "'").trim();

/** The `### Emphasis` section's table rows, header and divider left out. */
function emphasisRows(doc: string): Row[] {
  const start = doc.indexOf('\n### Emphasis\n');
  if (start < 0) return [];
  const ends = [doc.indexOf('\n## ', start + 1), doc.indexOf('\n### ', start + 1)].filter((i) => i > 0);
  const section = doc.slice(start, ends.length ? Math.min(...ends) : doc.length);
  const rows: Row[] = [];
  for (const line of section.split('\n')) {
    if (!line.startsWith('|') || line.includes('---')) continue;
    const cells = line.split('|').slice(1, -1).map((c) => c.trim());
    if (cells.length !== 4 || cells[0] === 'Component') continue;
    const ticks = (cell: string) => [...cell.matchAll(/`([^`]+)`/g)].map((m) => m[1]);
    rows.push({ file: ticks(cells[0])[0], selector: norm(ticks(cells[1])[0]), token: ticks(cells[2])[0], surfaces: ticks(cells[3]) });
  }
  return rows;
}

/** The plain rules of a stylesheet (comments dropped, `@media` blocks left out, as jsdom has no viewport). */
function rules(css: string): Rule[] {
  const text = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out: Rule[] = [];
  let depth = 0;
  let head = '';
  let body = '';
  let skip = -1;
  for (const ch of text) {
    if (ch === '{') {
      depth++;
      if (depth === 1 && head.trim().startsWith('@')) skip = 1;
      if (depth === 1) body = '';
      if (depth > 1 && skip < 0) skip = depth;
      continue;
    }
    if (ch === '}') {
      if (depth === 1 && skip < 0) {
        const colors = [...body.matchAll(/(?:^|[;\s])color\s*:\s*([^;]+);/g)].map((m) => m[1].trim());
        out.push({ selectors: head.split(',').map(norm), colors });
      }
      if (depth === skip) skip = -1;
      depth--;
      if (depth === 0) {
        head = '';
        skip = -1;
      }
      continue;
    }
    if (depth === 0) head += ch;
    else if (depth === 1) body += ch;
  }
  return out;
}

/** A component's `<style>` block, or the whole file for a stylesheet. */
function styleOf(source: string, file: string): string {
  if (file.endsWith('.css')) return source;
  return source.match(/<style[^>]*>([\s\S]*?)<\/style>/)?.[1] ?? '';
}

/**
 * What is wrong with one row against the component's rules and the Exile
 * overrides: no rule for the selector, a last colour other than the row's
 * token, or an Exile rule that draws it in another colour. Empty when right.
 */
function colorProblems(row: Row, component: Rule[], steel: Rule[]): string[] {
  const want = `var(${row.token})`;
  const own = component.filter((r) => r.selectors.includes(row.selector) && r.colors.length > 0);
  if (own.length === 0) return [`${row.file} ${row.selector}: no rule sets its colour`];
  const problems: string[] = [];
  const last = own[own.length - 1].colors.at(-1);
  if (last !== want) problems.push(`${row.file} ${row.selector}: color is ${last}, not ${want}`);
  const exile = `:root[data-theme='exile'] ${row.selector}`;
  for (const r of steel) {
    if (!r.selectors.includes(exile)) continue;
    for (const c of r.colors) if (c !== want) problems.push(`steel.css ${exile}: color is ${c}, not ${want}`);
  }
  return problems;
}

/** A theme's `--color-*` hex values: the Claude theme is `tokens.css`; Exile is `exile.css` over it. */
function palette(...files: string[]): Map<string, string> {
  const out = new Map<string, string>();
  for (const text of files) for (const m of text.matchAll(/(--color-[a-z0-9-]+)\s*:\s*(#[0-9a-f]{6})\s*;/gi)) out.set(m[1], m[2]);
  return out;
}

/** WCAG 2 contrast of two `#rrggbb` colours. */
function contrast(a: string, b: string): number {
  const lum = (hex: string) => {
    const [r, g, bl] = [1, 3, 5].map((i) => {
      const c = parseInt(hex.slice(i, i + 2), 16) / 255;
      return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

/** Each row's token on each of its surfaces under each theme, below 4.5:1 or unresolved. */
function contrastProblems(rows: Row[], themes: Record<string, Map<string, string>>): string[] {
  const problems: string[] = [];
  for (const [name, colours] of Object.entries(themes)) {
    for (const row of rows) {
      for (const surface of row.surfaces) {
        const fg = colours.get(row.token);
        const bg = colours.get(surface);
        if (!fg || !bg) {
          problems.push(`${name}: ${row.token} on ${surface} has no value`);
          continue;
        }
        const ratio = contrast(fg, bg);
        if (ratio < 4.5) problems.push(`${name}: ${row.token} on ${surface} is ${ratio.toFixed(2)}:1`);
      }
    }
  }
  return problems;
}

async function load() {
  const doc = decode(await readBytes('../../../docs/crafting-helper/ui-design.md'));
  const rows = emphasisRows(doc);
  const steel = rules(decode(await readBytes('./steel.css')));
  const components = new Map<string, Rule[]>();
  for (const file of new Set(rows.map((r) => r.file))) components.set(file, rules(styleOf(decode(await readBytes(`./${file}`)), file)));
  const tokens = decode(await readBytes('../theme/tokens.css'));
  const exile = decode(await readBytes('../theme/exile.css'));
  return { rows, steel, components, themes: { claude: palette(tokens), exile: palette(tokens, exile) } };
}

describe('emphasis', () => {
  it('emphasised_text_uses_the_primary_token', async () => {
    const { rows, steel, components } = await load();
    // The table is there and lists every kind of value the rule names.
    expect(rows.length).toBeGreaterThanOrEqual(12);
    for (const sel of ['.odds', '.chance .line', '.cost-line .line', '.weight', '.instruction', ".status[data-kind='error']"]) {
      expect(rows.some((r) => r.selector === sel), `the table lists ${sel}`).toBe(true);
    }
    for (const row of rows) expect(row.token, `${row.file} ${row.selector}`).toBe('--color-text-primary');
    const problems = rows.flatMap((row) => colorProblems(row, components.get(row.file)!, steel));
    expect(problems).toEqual([]);
  });

  it('text_tokens_meet_4_5_to_1_on_their_surfaces', async () => {
    const { rows, themes } = await load();
    expect(rows.every((r) => r.surfaces.length > 0)).toBe(true);
    expect(contrastProblems(rows, themes)).toEqual([]);
    // Labels sit on the same grounds; the secondary token reads there too.
    const labels = rows.map((r) => ({ ...r, token: '--color-text-secondary' }));
    expect(contrastProblems(labels, themes)).toEqual([]);
  });

  it('a_muted_emphasis_rule_is_caught', async () => {
    const { rows, steel, themes } = await load();
    const row = rows.find((r) => r.selector === '.odds')!;
    // A component that draws the odds in the muted grey after the right rule.
    const muted = rules(`.odds { color: var(--color-text-primary); }\n.odds,\n.tries { color: var(--color-text-muted); }`);
    expect(colorProblems(row, muted, steel)).toEqual([`${row.file} .odds: color is var(--color-text-muted), not var(--color-text-primary)`]);
    // A rule inside `@media` is not the one that draws it.
    expect(colorProblems(row, rules('@media (min-width: 1px) { .odds { color: var(--color-text-primary); } }'), steel)).toHaveLength(1);
    // An Exile override in the grey is caught too.
    const override = rules(`:root[data-theme='exile'] .odds { color: var(--color-text-secondary); }`);
    expect(colorProblems(row, rules('.odds { color: var(--color-text-primary); }'), override)).toHaveLength(1);
    // And the right rule passes, so the check is not always failing.
    expect(colorProblems(row, rules('.odds { color: var(--color-text-primary); }'), steel)).toEqual([]);
    // The muted grey on Exile's stone is 4.3:1, which the contrast check reports.
    const stone = [{ ...row, token: '--color-text-muted', surfaces: ['--color-material-stone'] }];
    expect(contrastProblems(stone, { exile: themes.exile })).toEqual(['exile: --color-text-muted on --color-material-stone is 4.29:1']);
  });
});
