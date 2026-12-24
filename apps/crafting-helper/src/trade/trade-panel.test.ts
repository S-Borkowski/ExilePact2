// The *Find a base on trade* panel (`ui-design.md` § "Find a base on
// trade"): every `trade-*` view fixture renders in the craft area's place,
// each control sends `set_trade_search` with the whole selection, a default
// weight is labelled with Rust's reason, the help line and a picked row say
// where the weights come from, the fractured search (since 1.0.1) takes one
// pick and disables a row with no fractured stat, the link is read-only text
// and the Search button sends its command with no address. Several base types
// give a button each, any base type one, and a base to finish the craft is
// the third thing to search for, with its own strength. The Settings window's
// Trade section is tested beside the rest of that window
// (`../settings/settings-window.test.ts`).

import { afterEach, describe, expect, it, vi } from 'vitest';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { tauriBridge } from '../bridge';
import type { TradeView, View } from '../ipc';
import {
  type Rendered,
  TRADE_FIXTURE_NAMES,
  button,
  choose,
  click,
  fixtureView,
  readBytes,
  renderView,
  setValue,
  text,
} from '../test-support';

let mounted: Rendered[] = [];

async function render(view: View) {
  const r = await renderView(view);
  mounted.push(r);
  return r;
}

afterEach(() => {
  for (const r of mounted) r.destroy();
  mounted = [];
  vi.restoreAllMocks();
  clearMocks();
});

/** The text of each element `selector` finds under `root`. */
const texts = (root: Element, selector: string): string[] => [...root.querySelectorAll(selector)].map((el) => text(el));
/** The control a visible `<label for>` reading `name` names. */
function field<E extends HTMLElement>(root: Element, name: string): E {
  const label = [...root.querySelectorAll<HTMLLabelElement>('label[for]')].find((l) => text(l) === name);
  if (!label) throw new Error(`no label "${name}"`);
  return document.getElementById(label.htmlFor) as E;
}
/** A modifier row's checkbox, by the modifier's text. */
const modBox = (root: Element, modText: string): HTMLInputElement | undefined =>
  [...root.querySelectorAll<HTMLInputElement>('.mod-group input[type="checkbox"]')].find(
    (box) => text(box.closest('label')?.querySelector('.name')) === modText,
  );
/** The radio whose choice reads `name`. */
const radio = (root: Element, name: string): HTMLInputElement =>
  [...root.querySelectorAll<HTMLInputElement>('input[type="radio"]')].find(
    (r) => text(r.closest('label')?.querySelector('.choice-name')) === name,
  )!;
/** The base type's checkbox, or the one of any base type. */
const baseBox = (root: Element, name: string): HTMLInputElement =>
  [...root.querySelectorAll<HTMLInputElement>('.base-types input[type="checkbox"]')].find((box) => text(box.closest('label')) === name)!;
/** The third thing to search for. */
const START_CHOICE = 'A base to finish this craft';
/** The help line over the rows: what a weight means, and where the weights come from. */
const WEIGHT_HELP =
  "Weight: higher is rarer. 12.0 means about 1 in 12 modifiers added to that side of this base is this one, at the floor or better. The search ranks results by these weights. Most weights are poe2db's, from before 1.0 except on the classes 1.0 added. Where poe2db has none, or still shows one that patch 1.0.1 changed, they are Craft of Exile 2's. A picked modifier says which.";
/** The same in the search for a base to finish the craft, which comes cheapest first. */
const START_WEIGHT_HELP = WEIGHT_HELP.replace(
  'The search ranks results by these weights.',
  "The trade site shows a result's total of them as its Weighted Sum.",
);
/** The fractured choice's name, as a screen reader hears it (no tag since 1.0.2: the owner checked the search). */
const FRACTURED_CHOICE = 'A rare base with a fractured modifier';
/** Lets a focus move that waits for a tick happen. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

/** The trade part of a fixture, with the whole selection the page must send back. */
const tradeOf = (name: string): TradeView => fixtureView(name).trade;

describe('the trade panel', () => {
  // Measured at most 1739 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, tests of this kind timed out
  // at vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('trade_panel_renders_every_trade_fixture', { timeout: 10_000 }, async () => {
    for (const name of TRADE_FIXTURE_NAMES) {
      const view = fixtureView(name);
      const t = view.trade;
      const sel = t.selection;
      expect(sel.open, name).toBe(true);
      const { root, bridge } = await render(view);

      // The panel in the craft area's place, the craft untouched underneath.
      const panel = root.querySelector('.trade')!;
      expect(panel, name).not.toBeNull();
      expect(root.querySelector('.craft'), name).toBeNull();
      expect(root.querySelector('.app')!.getAttribute('data-mode'), name).toBe(view.craft.mode);
      expect(text(panel.querySelector('h2')), name).toBe('Find a base on trade');
      const head = panel.querySelector('.head')!;
      expect(text(head.querySelector('button')), name).toBe('Back to the craft');
      expect(head.querySelector('button svg')?.getAttribute('aria-hidden'), name).toBe('true');
      const find = button(root, 'Find a base on trade')!;
      expect(find.getAttribute('aria-pressed'), name).toBe('true');

      // Base: the class select and the base types' checkboxes with Rust's names, the level field.
      const cls = field<HTMLSelectElement>(panel, 'Item class');
      expect([...cls.options].map((o) => o.textContent), name).toEqual(['Choose a class', ...t.classes]);
      expect(cls.value, name).toBe(sel.class ?? '');
      const types = panel.querySelector('.base-types')!;
      if (sel.class === null) {
        expect(text(types.querySelector('.prompt')), name).toBe('Choose an item class to see its base types.');
        expect(types.querySelector('input'), name).toBeNull();
      } else {
        expect(baseBox(panel, 'Any base type').checked, name).toBe(sel.any_base);
        expect(texts(types, '.names-box .name'), name).toEqual(t.bases);
        const checked = [...types.querySelectorAll<HTMLInputElement>('.names-box input:checked')].map((b) => b.value);
        expect(new Set(checked), name).toEqual(new Set(sel.bases));
      }
      const level = field<HTMLInputElement>(panel, 'Minimum item level');
      expect(level.value, name).toBe(sel.item_level === null ? '' : String(sel.item_level));
      const suggested = t.suggested_item_level;
      expect(level.placeholder, name).toBe(suggested === null ? '' : String(suggested));
      expect(text(document.getElementById(level.getAttribute('aria-describedby')!)), name).toBe(
        suggested === null
          ? 'Optional. Empty searches any item level; a higher level reaches better tiers.'
          : `Optional. Empty searches item level ${suggested} and up, which your tier floors need; a higher level reaches better tiers.`,
      );

      // Modifiers: a prompt before a base, else each side's rows with their weights.
      const mods = panel.querySelector('.modifiers')!;
      expect(text(mods.querySelector('h3')), name).toBe('Modifiers');
      if (sel.class === null) {
        expect(text(mods.querySelector('.prompt')), name).toBe('Choose an item class to see its modifiers.');
      } else if (sel.bases.length === 0 && !sel.any_base) {
        expect(text(mods.querySelector('.prompt')), name).toBe('Choose a base type to see its modifiers.');
      } else {
        expect(mods.querySelector('.prompt'), name).toBeNull();
        expect(text(mods.querySelector('.help')), name).toBe(sel.search_for === 'craft_start' ? START_WEIGHT_HELP : WEIGHT_HELP);
        for (const [key, label, list] of [
          ['craft', 'From the craft', t.craft_mods],
          ['prefixes', 'Prefixes', t.prefixes],
          ['suffixes', 'Suffixes', t.suffixes],
        ] as const) {
          const group = mods.querySelector(`fieldset[data-group="${key}"]`)!;
          if (list.length === 0) {
            expect(group, `${name} ${key}`).toBeNull();
            continue;
          }
          expect(text(group.querySelector('legend')), `${name} ${key}`).toBe(
            `${label} · ${list.filter((m) => m.picked).length} picked`,
          );
          expect(texts(group, 'li .name'), `${name} ${key}`).toEqual(list.map((m) => m.text));
          expect(texts(group, 'li .weight'), `${name} ${key}`).toEqual(list.map((m) => m.weight));
          expect(
            [...group.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].map((b) => b.checked),
            `${name} ${key}`,
          ).toEqual(list.map((m) => m.picked));
          // A picked row's floor select carries Rust's labels, its floor selected.
          for (const m of list.filter((m) => m.picked)) {
            const floor = mods.querySelector<HTMLSelectElement>(`[aria-label="Floor for ${m.text}"]`)!;
            expect([...floor.options].map((o) => o.textContent), m.mod_id).toEqual(m.floors.map((f) => f.label));
            expect(floor.selectedOptions[0].textContent, m.mod_id).toBe(m.floors.find((f) => f.floor === m.floor)!.label);
          }
          expect(group.querySelectorAll('select').length, `${name} ${key}`).toBe(list.filter((m) => m.picked).length);
        }
        // Rows that cannot be searched sit in one closed disclosure, with no checkbox.
        const unsearchable = mods.querySelector<HTMLDetailsElement>('details.not-searchable');
        if (t.not_searchable.length === 0) {
          expect(unsearchable, name).toBeNull();
        } else {
          expect(unsearchable!.open, name).toBe(false);
          expect(text(unsearchable!.querySelector('summary')), name).toBe(`Not searchable on trade: ${t.not_searchable.length}`);
          expect(unsearchable!.querySelector('input'), name).toBeNull();
          expect([...unsearchable!.querySelectorAll('li')].map((li) => texts(li, 'span')), name).toEqual(
            t.not_searchable.map((m) => [m.text, m.side, m.reason]),
          );
        }
      }

      // Search for: a magic base, a rare base with a fractured modifier or a
      // base to finish the craft, as the view says.
      expect(text(panel.querySelector('.search-for legend')), name).toBe('Search for');
      expect(radio(panel, 'A magic base').checked, name).toBe(sel.search_for === 'magic');
      expect(radio(panel, FRACTURED_CHOICE).checked, name).toBe(sel.search_for === 'fractured');
      expect(radio(panel, START_CHOICE).checked, name).toBe(sel.search_for === 'craft_start');
      expect(texts(panel, '.search-for .hint'), name).toEqual([
        'Carries your picks; you craft it from magic.',
        'Has your one pick fractured, so a Chaos reroll keeps it.',
        'Already carries one or more of your picks; you craft the rest.',
      ]);
      // Match, in the magic search only: Both slots or At least one, as the
      // view says, and Rust's count line.
      expect(panel.querySelector('.strength') !== null, name).toBe(sel.search_for === 'craft_start');
      if (sel.search_for !== 'magic') {
        expect(panel.querySelector('.match'), name).toBeNull();
      } else {
        expect(radio(panel, 'Both slots').checked, name).toBe(sel.both_slots);
        expect(radio(panel, 'At least one').checked, name).toBe(!sel.both_slots);
        expect(texts(panel, '.match .hint'), name).toEqual(['A prefix and a suffix from your picks.', 'Any one of your picks.']);
      }
      expect(panel.querySelectorAll('.count-line').length, name).toBeLessThanOrEqual(1);
      const count = panel.querySelector('.count-line');
      if (t.count_line === null) expect(count, name).toBeNull();
      else expect(text(count), name).toBe(t.count_line);

      // League, and Change, which opens Settings.
      expect(text(panel.querySelector('.league-label')), name).toBe('League');
      expect(text(panel.querySelector('.league-name')), name).toBe(t.league);
      expect(t.league_note, name).toBeNull();
      expect(panel.querySelector('.league-note'), name).toBeNull();
      expect(button(panel, 'Change'), name).toBeDefined();

      // The link, only when the view carries one; with several base types, each one's.
      const link = panel.querySelector<HTMLTextAreaElement>('textarea');
      if (t.searches.length > 1) {
        expect([...panel.querySelectorAll('textarea')].map((a) => a.value), name).toEqual(
          t.searches.filter((s) => s.link !== null).map((s) => s.link),
        );
      } else if (t.link === null) expect(link, name).toBeNull();
      else expect(link!.value, name).toBe(t.link);

      // The Search bar: enabled as the view says, why beside it when not.
      if (t.searches.length > 1) expect(button(panel, 'Search on the trade site'), name).toBeUndefined();
      else expect(button(panel, 'Search on the trade site')!.disabled, name).toBe(!t.can_search);
      const why = panel.querySelector('.search-bar .why');
      if (t.why_not === null) expect(why, name).toBeNull();
      else expect(text(why), name).toBe(`${t.why_not.kind === 'error' ? '!' : ''}${t.why_not.text}`);

      // The status line is the app's, as in any mode.
      // Since 1.0.2 an edit after the fill clears the fill's line, so a
      // state may have none.
      const status = root.querySelector('[role="status"]');
      if (view.status === null) expect(text(status), name).toBe('');
      else expect(text(status), name).toBe(`${view.status.kind === 'error' ? '!' : ''}${view.status.text}`);
      expect(bridge.calls, name).toEqual([]);
    }

    // Each state's own words.
    const empty = await render(fixtureView('trade-empty'));
    expect(text(empty.root.querySelector('.search-bar .why'))).toBe('Choose an item class.');
    expect(empty.root.querySelector('.count-line')).toBeNull();
    const refused = await render(fixtureView('trade-refused'));
    expect(text(refused.root.querySelector('[role="status"]'))).toBe('!Trade search not changed: Rings has no base type Iron Mitts.');
    // A refusal keeps the selection and the link as they were.
    expect(tradeOf('trade-refused').selection).toEqual(tradeOf('trade-picking').selection);
    expect(refused.root.querySelector('textarea')!.value).toBe(tradeOf('trade-picking').link);

    // No base: no box checked, the prompt, Rust's reason.
    const noBase = fixtureView('trade-empty');
    noBase.trade.selection.class = 'Rings';
    noBase.trade.bases = tradeOf('trade-picking').bases;
    noBase.trade.why_not = { kind: 'info', text: 'Choose a base type.' };
    const nb = await render(noBase);
    expect(texts(nb.root, '.base-types .names-box .name')).toEqual(noBase.trade.bases);
    expect(nb.root.querySelectorAll('.base-types input:checked')).toHaveLength(0);
    expect(text(nb.root.querySelector('.modifiers .prompt'))).toBe('Choose a base type to see its modifiers.');
    expect(text(nb.root.querySelector('.search-bar .why'))).toBe('Choose a base type.');

    // A link Rust cannot make: no link, its reason marked "!", in the warning colour.
    const tooLong = fixtureView('trade-picking');
    tooLong.trade = { ...tooLong.trade, link: null, can_search: false, why_not: { kind: 'error', text: 'Too many modifiers for one link: remove one.' } };
    const tl = await render(tooLong);
    expect(tl.root.querySelector('textarea')).toBeNull();
    const why = tl.root.querySelector('.search-bar .why')!;
    expect(why.getAttribute('data-kind')).toBe('error');
    expect(text(why)).toBe('!Too many modifiers for one link: remove one.');
    expect(why.querySelector('.mark')?.getAttribute('aria-hidden')).toBe('true');

    // Eight picks: Rust's limit line, the unpicked rows disabled, the picked ones not.
    const full = fixtureView('trade-picking');
    full.trade = { ...full.trade, can_pick: false, pick_limit: 'At most 8 modifiers in one search.' };
    const f = await render(full);
    expect(text(f.root.querySelector('.modifiers .limit'))).toBe('At most 8 modifiers in one search.');
    const boxes = [...f.root.querySelectorAll<HTMLInputElement>('.mod-group input[type="checkbox"]')];
    expect(boxes.filter((b) => b.disabled).length).toBe(boxes.filter((b) => !b.checked).length);
    expect(boxes.filter((b) => b.checked).every((b) => !b.disabled)).toBe(true);
    expect(fixtureView('trade-picking').trade.pick_limit).toBeNull();

    // Closed (every other fixture): the craft area, the button not pressed, no panel.
    for (const name of ['empty', 'craft-planning', 'craft-guiding']) {
      const r = await render(fixtureView(name));
      expect(r.root.querySelector('.trade'), name).toBeNull();
      expect(r.root.querySelector('.craft'), name).not.toBeNull();
      expect(button(r.root, 'Find a base on trade')!.getAttribute('aria-pressed'), name).toBe('false');
    }
  });

  it('trade_pick_sends_set_trade_search', async () => {
    // The header's button opens the panel with the selection as the view holds it.
    const planning = fixtureView('craft-planning');
    const closed = planning.trade.selection;
    const { root, bridge } = await render(planning);
    const find = button(root, 'Find a base on trade')!;
    expect(find.querySelector('svg')).toBeNull();
    click(find);
    expect(bridge.calls).toEqual([{ name: 'set_trade_search', args: { search: { ...closed, open: true } } }]);
    // Nothing changes until the view says so; then the panel, focus on its heading.
    expect(root.querySelector('.trade')).toBeNull();
    bridge.pushView(fixtureView('trade-empty'));
    await settle();
    expect(document.activeElement).toBe(root.querySelector('.trade h2'));

    // A class: the whole selection with the class; Rust clears the rest.
    const empty = tradeOf('trade-empty').selection;
    const cls = field<HTMLSelectElement>(root, 'Item class');
    choose(cls, 'Rings');
    expect(bridge.calls[1]).toEqual({ name: 'set_trade_search', args: { search: { ...empty, class: 'Rings' } } });
    expect(cls.value).toBe('');

    // On a base with picks: each control sends the whole selection, one field changed.
    bridge.pushView(fixtureView('trade-picking'));
    const sel = tradeOf('trade-picking').selection;
    const t = tradeOf('trade-picking');
    bridge.calls.length = 0;

    const unpicked = t.prefixes.find((m) => !m.picked)!;
    const box = modBox(root, unpicked.text)!;
    click(box);
    expect(bridge.calls.at(-1)).toEqual({
      name: 'set_trade_search',
      args: { search: { ...sel, picks: [...sel.picks, { mod_id: unpicked.mod_id, floor: null }] } },
    });
    // The box shows the view's state until the next view says otherwise.
    expect(box.checked).toBe(false);

    const life = t.prefixes.find((m) => m.mod_id === 'prefix-to-maximum-life')!;
    expect(life.picked).toBe(true);
    click(modBox(root, life.text));
    expect(bridge.calls.at(-1)).toEqual({
      name: 'set_trade_search',
      args: { search: { ...sel, picks: sel.picks.filter((p) => p.mod_id !== life.mod_id) } },
    });
    expect(modBox(root, life.text)!.checked).toBe(true);

    const floor = root.querySelector<HTMLSelectElement>(`[aria-label="Floor for ${life.text}"]`)!;
    choose(floor, '1');
    expect(bridge.calls.at(-1)).toEqual({
      name: 'set_trade_search',
      args: { search: { ...sel, picks: sel.picks.map((p) => (p.mod_id === life.mod_id ? { mod_id: p.mod_id, floor: 1 } : p)) } },
    });
    expect(floor.value).toBe('');

    const other = t.bases.find((b) => !sel.bases.includes(b))!;
    click(baseBox(root, other));
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, bases: [...sel.bases, other] } } });
    expect(baseBox(root, other).checked).toBe(false);

    // The item level: a whole number, or empty for none; anything else is not sent.
    const level = field<HTMLInputElement>(root, 'Minimum item level');
    setValue(level, '82');
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, item_level: 82 } } });
    expect(level.value).toBe('75');
    setValue(level, '');
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, item_level: null } } });
    const sent = bridge.calls.length;
    setValue(level, '2.5');
    expect(bridge.calls).toHaveLength(sent);
    expect(level.value).toBe('75');
    // Out of range goes to Rust, which refuses it in words.
    setValue(level, '101');
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, item_level: 101 } } });
    // Rust's refusal is a view with the selection as it was.
    bridge.pushView(fixtureView('trade-picking'));

    // Match.
    click(radio(root, 'At least one'));
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, both_slots: false } } });
    expect(radio(root, 'Both slots').checked).toBe(true);

    // The filter is the page's own: it narrows the rows and sends nothing.
    const before = bridge.calls.length;
    const filter = root.querySelector<HTMLInputElement>('input[aria-label="Filter modifiers"]')!;
    setValue(filter, 'resistance');
    const shown = [...root.querySelectorAll<HTMLLIElement>('.mod-group li')].filter((li) => !li.hidden).map((li) => text(li.querySelector('.name')));
    expect(shown.length).toBeGreaterThan(0);
    expect(shown.every((s) => s.toLowerCase().includes('resistance'))).toBe(true);
    expect(root.querySelector<HTMLElement>('fieldset[data-group="prefixes"]')!.hidden).toBe(
      !t.prefixes.some((m) => m.text.toLowerCase().includes('resistance')),
    );
    setValue(filter, 'zzz');
    expect(text(root.querySelector('.no-match'))).toBe('No modifier matches “zzz”.');
    expect(bridge.calls).toHaveLength(before);

    // Change opens Settings, where the league is set.
    click(button(root, 'Change'));
    expect(bridge.calls.at(-1)).toEqual({ name: 'open_settings', args: {} });

    // Back to the craft, and the header's button while open, close the panel.
    click(button(root, 'Back to the craft'));
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, open: false } } });
    click(button(root, 'Find a base on trade'));
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, open: false } } });
    // Closed: the craft area back as it stands, focus on the header's button.
    bridge.pushView(fixtureView('craft-planning'));
    await settle();
    expect(root.querySelector('.trade')).toBeNull();
    expect(root.querySelector('.craft')).not.toBeNull();
    expect(document.activeElement).toBe(button(root, 'Find a base on trade'));
  });

  it('trade_item_level_typed_before_a_pick_is_kept', async () => {
    // Live 2: a level typed before picking was lost once a modifier was
    // picked, because the pick was sent with the view's level before Rust's
    // answer to the level had come back.
    const view = fixtureView('trade-picking');
    view.trade.selection.item_level = null;
    const sel = view.trade.selection;
    const unpicked = view.trade.prefixes.find((m) => !m.picked)!;
    const withPick = [...sel.picks, { mod_id: unpicked.mod_id, floor: null }];

    // Committed (the field left): the pick sent before the next view carries it.
    {
      const { root, bridge } = await render(view);
      const level = field<HTMLInputElement>(root, 'Minimum item level');
      setValue(level, '75');
      expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, item_level: 75 } } });
      click(modBox(root, unpicked.text));
      expect(bridge.calls.at(-1)).toEqual({
        name: 'set_trade_search',
        args: { search: { ...sel, item_level: 75, picks: withPick } },
      });
      // Once a view has answered, the view's level stands again.
      bridge.pushView(fixtureView('trade-picking'));
      bridge.calls.length = 0;
      click(radio(root, 'At least one'));
      expect(bridge.calls.at(-1)).toEqual({
        name: 'set_trade_search',
        args: { search: { ...tradeOf('trade-picking').selection, both_slots: false } },
      });
    }

    // Typed and not yet committed: a pick carries it, and a view does not wipe it.
    {
      const { root, bridge } = await render(view);
      const level = field<HTMLInputElement>(root, 'Minimum item level');
      level.value = '75';
      level.dispatchEvent(new Event('input', { bubbles: true }));
      bridge.pushView(view);
      expect(level.value).toBe('75');
      click(modBox(root, unpicked.text));
      expect(bridge.calls.at(-1)).toEqual({
        name: 'set_trade_search',
        args: { search: { ...sel, item_level: 75, picks: withPick } },
      });
      // Text that is not a whole number is not sent: the view's level goes.
      level.value = '2.5';
      level.dispatchEvent(new Event('input', { bubbles: true }));
      click(radio(root, 'At least one'));
      expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, both_slots: false } } });
    }
  });

  it('trade_item_level_suggestion_shows_in_the_blank_field', async () => {
    // Baseline: no floor picked, nothing suggested; the field is blank with
    // no placeholder and the help line says a blank field searches any level.
    const plain = fixtureView('trade-picking');
    plain.trade.selection.item_level = null;
    expect(plain.trade.suggested_item_level).toBeNull();
    {
      const { root } = await render(plain);
      const level = field<HTMLInputElement>(root, 'Minimum item level');
      expect(level.value).toBe('');
      expect(level.placeholder).toBe('');
      expect(text(document.getElementById(level.getAttribute('aria-describedby')!))).toBe(
        'Optional. Empty searches any item level; a higher level reaches better tiers.',
      );
    }

    // Target: movement speed at least T2 with the level blank. The field
    // shows 65 as its placeholder (not as a value, so nothing is sent), and
    // the help line says the search uses it, never that a blank field
    // searches any item level.
    const view = fixtureView('trade-floor');
    expect(view.trade.selection.item_level).toBeNull();
    expect(view.trade.suggested_item_level).toBe(65);
    const { root, bridge } = await render(view);
    const level = field<HTMLInputElement>(root, 'Minimum item level');
    expect(level.value).toBe('');
    expect(level.placeholder).toBe('65');
    const help = text(document.getElementById(level.getAttribute('aria-describedby')!));
    expect(help).toBe(
      'Optional. Empty searches item level 65 and up, which your tier floors need; a higher level reaches better tiers.',
    );
    expect(help).not.toContain('any item level');
    // The link shown is Rust's, with the suggested level as its minimum.
    expect(view.trade.link).toContain('%22ilvl%22%3A%7B%22min%22%3A65%7D');
    expect(bridge.calls.filter((c) => c.name === 'set_trade_search')).toEqual([]);

    // A typed level replaces it: sent as the level, the suggestion not sent.
    setValue(level, '70');
    expect(bridge.calls.at(-1)).toEqual({
      name: 'set_trade_search',
      args: { search: { ...view.trade.selection, item_level: 70 } },
    });
  });

  it('trade_league_line_says_the_league_may_have_ended', async () => {
    const view = fixtureView('trade-picking');
    view.trade.league = 'Settlers';
    view.trade.league_note = 'The saved league is not in the current list and may have ended.';
    const { root } = await render(view);
    const line = root.querySelector('.league-link .league')!;
    expect(text(line.querySelector('.league-name'))).toBe('Settlers');
    expect(text(line.querySelector('.league-note'))).toBe(view.trade.league_note);
    // Text alone: the line's one control is still Change, and the search works.
    expect(line.querySelectorAll('button, a, input, select')).toHaveLength(1);
    expect(button(root, 'Search on the trade site')!.disabled).toBe(false);
  });

  it('trade_default_weight_is_labelled_with_its_reason', async () => {
    const view = fixtureView('trade-default-weight');
    const t = view.trade;
    const all = [...t.prefixes, ...t.suffixes];
    expect(all.every((m) => m.weight_source === 'default' && m.default_reason !== null)).toBe(true);
    const { root } = await render(view);
    const mods = root.querySelector('.modifiers')!;

    // The word explained once, above the groups.
    expect(text(mods.querySelector('.legend'))).toBe('“default” marks a side where some modifier has no known weight, so all its modifiers count the same; a picked modifier says why.');
    for (const m of all) {
      const row = mods.querySelector(`li[data-mod="${m.mod_id}"]`)!;
      // The tag in words, inside the label, after the number; a screen reader
      // hears "<text>, weight 1.0, default".
      const label = row.querySelector('label')!;
      expect(text(label.querySelector('.tag')), m.mod_id).toBe('default');
      expect(text(label), m.mod_id).toBe(`${m.text}, weight ${m.weight}, default`);
      // A picked row says why, as Rust sends it; an unpicked one does not.
      const reason = row.querySelector('.picked .reason');
      if (m.picked) expect(text(reason), m.mod_id).toBe(`default: ${m.default_reason}`);
      else expect(reason, m.mod_id).toBeNull();
    }
    expect(mods.querySelectorAll('.picked .reason')).toHaveLength(all.filter((m) => m.picked).length);

    // A base that mixes the two (spawn weights on one side, a placeholder
    // left on the other, so that side has the default): only the rows whose
    // weight is the default carry the tag; a spawn weight is the number
    // alone. Since the looked-up weights no shipped base but a jewel has a
    // placeholder left, so the mix is made here: the ring's suffixes given
    // the jewel's default weight and reason.
    const jewelDefault = all[0];
    const mixedView = fixtureView('trade-picking');
    mixedView.trade.suffixes = mixedView.trade.suffixes.map((m) => ({
      ...m,
      weight: jewelDefault.weight,
      weight_source: jewelDefault.weight_source,
      default_reason: jewelDefault.default_reason,
    }));
    const ring = mixedView.trade;
    const ringMods = [...ring.prefixes, ...ring.suffixes];
    const defaults = ringMods.filter((m) => m.weight_source === 'default');
    expect(defaults.length).toBeGreaterThan(0);
    expect(defaults.length).toBeLessThan(ringMods.length);
    const picking = await render(mixedView);
    const mixed = picking.root.querySelector('.modifiers')!;
    expect(mixed.querySelector('.legend')).not.toBeNull();
    expect([...mixed.querySelectorAll('.mod-group li')].filter((li) => li.querySelector('.tag')).map((li) => li.getAttribute('data-mod'))).toEqual(
      defaults.map((m) => m.mod_id),
    );
    const life = ring.prefixes.find((m) => m.mod_id === 'prefix-to-maximum-life')!;
    expect(life.weight_source).toBe('spawn');
    expect(text(mixed.querySelector(`li[data-mod="${life.mod_id}"] label`))).toBe(`${life.text}, weight ${life.weight}`);
    expect(texts(mixed, '.picked .reason')).toEqual(defaults.filter((m) => m.picked).map((m) => `default: ${m.default_reason}`));

    // Spawn weights alone: no tag, no legend, no reason.
    const spawnOnly = fixtureView('trade-picking');
    spawnOnly.trade.prefixes = spawnOnly.trade.prefixes.filter((m) => m.weight_source === 'spawn');
    spawnOnly.trade.suffixes = spawnOnly.trade.suffixes.filter((m) => m.weight_source === 'spawn');
    const spawn = (await render(spawnOnly)).root.querySelector('.modifiers')!;
    expect(spawn.querySelector('.legend')).toBeNull();
    expect(spawn.querySelectorAll('.mod-group .tag')).toHaveLength(0);
  });

  it('trade weight help line says where the weights come from, and a picked row which', async () => {
    const view = fixtureView('trade-picking');
    const t = view.trade;
    const { root } = await render(view);
    const mods = root.querySelector('.modifiers')!;
    // The help line: poe2db's, from before 1.0 but for the classes 1.0
    // added; Craft of Exile 2's where poe2db has none or shows one the patch
    // changed; and a picked modifier says which.
    expect(text(mods.querySelector('.help'))).toBe(WEIGHT_HELP);
    // Each picked row with a real weight says where and when, as Rust sends it.
    const picked = [...t.craft_mods, ...t.prefixes, ...t.suffixes].filter((m) => m.picked);
    expect(picked.length).toBe(2);
    for (const m of picked) {
      expect(m.weight_source, m.mod_id).toBe('spawn');
      expect(m.weight_from, m.mod_id).toMatch(/^weight: pre-1\.0, poe2db fetched \d{4}-\d{2}-\d{2}/);
      expect(text(mods.querySelector(`li[data-mod="${m.mod_id}"] .picked .source`)), m.mod_id).toBe(m.weight_from);
    }
    // Fire resistance's side holds tiers Craft of Exile 2 weighed (a craft
    // target, so in the craft's own list since 1.0.2).
    const fire = t.craft_mods.find((m) => m.mod_id === 'suffix-to-fire-resistance')!;
    expect(fire.weight_from).toMatch(/; Craft of Exile 2 read \d{4}-\d{2}-\d{2}$/);
    // An unpicked row says nothing under its text; the source is not the
    // default's reason line.
    expect(mods.querySelectorAll('.source')).toHaveLength(2);
    expect(mods.querySelectorAll('.picked .reason')).toHaveLength(0);
    // A default weight says why instead, never a source.
    const jewel = fixtureView('trade-default-weight');
    expect([...jewel.trade.prefixes, ...jewel.trade.suffixes].every((m) => m.weight_from === null)).toBe(true);
    const j = (await render(jewel)).root.querySelector('.modifiers')!;
    expect(j.querySelectorAll('.source')).toHaveLength(0);
    expect(text(j.querySelector('.help'))).toBe(WEIGHT_HELP);
  });

  it('trade_fractured_search_takes_one_pick_and_disables_a_row_without_a_fractured_stat', async () => {
    const view = fixtureView('trade-fractured');
    const t = view.trade;
    expect(t.selection.search_for).toBe('fractured');
    expect(t.selection.picks).toHaveLength(1);
    const { root, bridge } = await render(view);
    const panel = root.querySelector('.trade')!;

    // The choice, described by Rust's count line.
    const choice = radio(panel, FRACTURED_CHOICE);
    expect(choice.checked).toBe(true);
    const described = (choice.closest('fieldset')!.getAttribute('aria-describedby') ?? '').split(' ');
    expect(described.map((id) => text(document.getElementById(id)))).toEqual([t.count_line]);
    // No Match group; Rust's count line under Search for.
    expect(panel.querySelector('.match')).toBeNull();
    expect(text(panel.querySelector('.search-for .count-line'))).toBe(t.count_line);
    expect(t.count_line).toMatch(/^The search asks for a rare item with .+ fractured\.$/);
    // The link and the button as in the magic search.
    expect(panel.querySelector<HTMLTextAreaElement>('textarea')!.value).toBe(t.link);
    expect(button(panel, 'Search on the trade site')!.disabled).toBe(false);

    // A row with no fractured stat: disabled, not hidden, its reason as
    // tooltip and description; every other row as it was.
    const rows = [...t.prefixes, ...t.suffixes];
    const without = rows.filter((m) => m.fractured_reason !== null);
    expect(without.map((m) => m.mod_id)).toEqual(['suffix-recover-of-maximum-mana-on-kill']);
    for (const m of rows) {
      const li = panel.querySelector<HTMLLIElement>(`li[data-mod="${m.mod_id}"]`)!;
      const box = li.querySelector<HTMLInputElement>('input[type="checkbox"]')!;
      expect(li.hidden, m.mod_id).toBe(false);
      if (m.fractured_reason === null) {
        expect(box.disabled, m.mod_id).toBe(false);
        expect(li.hasAttribute('data-no-fractured'), m.mod_id).toBe(false);
        expect(box.getAttribute('aria-describedby'), m.mod_id).toBeNull();
      } else {
        expect(box.disabled, m.mod_id).toBe(true);
        expect(li.title, m.mod_id).toBe('no fractured stat for this modifier on the trade site');
        expect(text(document.getElementById(box.getAttribute('aria-describedby')!)), m.mod_id).toBe(m.fractured_reason);
      }
    }

    // Negative control: in the magic search the same row is a plain row.
    const magic = fixtureView('trade-fractured');
    magic.trade.selection.search_for = 'magic';
    const m = (await render(magic)).root;
    const mana = m.querySelector<HTMLLIElement>('li[data-mod="suffix-recover-of-maximum-mana-on-kill"]')!;
    expect(mana.hasAttribute('data-no-fractured')).toBe(false);
    expect(mana.title).toBe('');
    expect(mana.querySelector<HTMLInputElement>('input')!.disabled).toBe(false);
    expect(m.querySelector('.match')).not.toBeNull();

    // A pick kept from the magic search stays uncheckable, so it can be removed.
    const kept = fixtureView('trade-fractured');
    kept.trade.suffixes = kept.trade.suffixes.map((r) => (r.fractured_reason === null ? r : { ...r, picked: true }));
    const k = (await render(kept)).root;
    expect(k.querySelector<HTMLInputElement>('li[data-mod="suffix-recover-of-maximum-mana-on-kill"] input')!.disabled).toBe(false);

    // Switching back to a magic base sends the whole selection, picks kept;
    // the radios show the view's choice until the next view.
    click(radio(panel, 'A magic base'));
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...t.selection, search_for: 'magic' } } });
    expect(radio(panel, FRACTURED_CHOICE).checked).toBe(true);
  });

  it('fractured_choice_has_no_unverified_tag', async () => {
    // The owner checked the fractured search on 2026-12-18, so 1.0.2 drops
    // 1.0.1's tag saying its results were unchecked, and its help line.
    const view = fixtureView('trade-fractured');
    const panel = (await render(view)).root.querySelector('.trade')!;
    const label = radio(panel, FRACTURED_CHOICE).closest('label')!;
    expect(label.querySelector('.tag')).toBeNull();
    expect(text(label)).toBe('A rare base with a fractured modifier Has your one pick fractured, so a Chaos reroll keeps it.');
    expect(text(panel)).not.toMatch(/verified/i);
    // Chosen, the group is described by the count line alone.
    const ids = (panel.querySelector('.search-for')!.getAttribute('aria-describedby') ?? '').split(' ');
    expect(ids.map((id) => text(document.getElementById(id)))).toEqual([view.trade.count_line]);
    // In the magic search the choice is the same, and the group has no description of its own.
    const magic = fixtureView('trade-picking');
    expect(magic.trade.selection.search_for).toBe('magic');
    const m = (await render(magic)).root.querySelector('.trade')!;
    expect(radio(m, FRACTURED_CHOICE).closest('label')!.querySelector('.tag')).toBeNull();
    expect(m.querySelector('.search-for')!.hasAttribute('aria-describedby')).toBe(false);
    expect(text(m)).not.toMatch(/verified/i);
    // Negative control: the same query finds the "default" tag a modifier row wears.
    const jewel = (await render(fixtureView('trade-default-weight'))).root;
    expect([...jewel.querySelectorAll('.tag')].map((t) => text(t))).toContain('default');
  });

  it('trade_fractured_search_with_several_picks_keeps_them_and_says_how_many_to_remove', async () => {
    // From the magic search with two picks, the switch sends them all.
    const picking = fixtureView('trade-picking');
    const sel = picking.trade.selection;
    expect(sel.search_for).toBe('magic');
    const { root, bridge } = await render(picking);
    click(radio(root, FRACTURED_CHOICE));
    expect(bridge.calls.at(-1)).toEqual({ name: 'set_trade_search', args: { search: { ...sel, search_for: 'fractured' } } });
    expect(radio(root, 'A magic base').checked).toBe(true);

    // Rust's answer: the picks kept, no link, why beside the disabled button.
    const several = fixtureView('trade-picking');
    several.trade = {
      ...several.trade,
      selection: { ...sel, search_for: 'fractured' },
      count_line: null,
      link: null,
      can_search: false,
      why_not: { kind: 'error', text: 'A fractured search takes one modifier: remove 1.' },
    };
    const r = (await render(several)).root;
    expect(r.querySelector('.match')).toBeNull();
    expect(r.querySelector('textarea')).toBeNull();
    expect(button(r, 'Search on the trade site')!.disabled).toBe(true);
    expect(text(r.querySelector('.search-bar .why'))).toBe('!A fractured search takes one modifier: remove 1.');
    expect(r.querySelectorAll('.mod-group input[type="checkbox"]:checked')).toHaveLength(2);
    expect(r.querySelector('.count-line')).toBeNull();
  });

  it('trade_link_is_shown_read_only', async () => {
    const view = fixtureView('trade-picking');
    const link = view.trade.link!;
    expect(link.startsWith('https://www.pathofexile.com/trade2/search/poe2/')).toBe(true);
    const { root } = await render(view);

    // A read-only multi-line field, labelled, focusable and selectable, never a link.
    const area = field<HTMLTextAreaElement>(root, 'Trade link');
    expect(area.tagName).toBe('TEXTAREA');
    expect(area.readOnly).toBe(true);
    expect(area.disabled).toBe(false);
    expect(area.getAttribute('rows')).toBe('3');
    expect(area.getAttribute('tabindex')).toBeNull();
    expect(area.value).toBe(link);
    expect(text(document.getElementById(area.getAttribute('aria-describedby')!))).toBe('Select it and press Ctrl+C to copy it.');
    area.focus();
    expect(document.activeElement).toBe(area);
    area.select();
    expect(area.value.slice(area.selectionStart!, area.selectionEnd!)).toBe(link);

    // No anchor, no address in the markup: the link is the field's value alone.
    expect(root.querySelectorAll('a, [href], [target]')).toHaveLength(0);
    expect(root.innerHTML).not.toMatch(/https?:\/\//i);
    expect(root.innerHTML).not.toContain('pathofexile');

    // Typing cannot change it; the next view can.
    expect(area.readOnly).toBe(true);
    const one = fixtureView('trade-one-side');
    const r2 = await render(one);
    expect(field<HTMLTextAreaElement>(r2.root, 'Trade link').value).toBe(one.trade.link);
    // No link, no field.
    const empty = await render(fixtureView('trade-empty'));
    expect(empty.root.querySelector('textarea')).toBeNull();
    expect([...empty.root.querySelectorAll('label')].some((l) => text(l) === 'Trade link')).toBe(false);
  });

  it('trade_search_button_sends_its_command_without_an_address', async () => {
    const open = vi.spyOn(window, 'open').mockImplementation(() => null);
    const before = window.location.href;

    // Disabled with nothing to search: a click sends nothing, the reason beside it.
    const empty = await render(fixtureView('trade-empty'));
    const off = button(empty.root, 'Search on the trade site')!;
    expect(off.disabled).toBe(true);
    click(off);
    expect(empty.bridge.calls).toEqual([]);

    for (const name of ['trade-picking', 'trade-one-side', 'trade-default-weight']) {
      const { root, bridge } = await render(fixtureView(name));
      const search = button(root, 'Search on the trade site')!;
      // A native button, the window's primary, said to open the web browser, holding no address.
      expect(search.tagName, name).toBe('BUTTON');
      expect(search.getAttribute('type'), name).toBe('button');
      expect(search.closest('a'), name).toBeNull();
      expect(search.classList.contains('primary'), name).toBe(true);
      expect(search.disabled, name).toBe(false);
      expect(text(document.getElementById(search.getAttribute('aria-describedby')!)), name).toBe(
        'Opens the trade site in your web browser',
      );
      expect(search.querySelector('svg')?.getAttribute('aria-hidden'), name).toBe('true');
      expect(search.outerHTML, name).not.toMatch(/https?:|href|pathofexile|trade2/i);
      // The craft's own primary button is not on the page while the panel is open.
      expect(button(root, 'Start crafting'), name).toBeUndefined();

      click(search);
      expect(bridge.calls, name).toEqual([{ name: 'open_trade_search', args: {} }]);
    }
    expect(open).not.toHaveBeenCalled();
    expect(window.location.href).toBe(before);

    // Inside the app, the commands go out as declared: the search with no
    // argument at all, the selection with no field that names an address.
    const asked: Array<[string, unknown]> = [];
    mockIPC((cmd, payload) => {
      asked.push([cmd, payload]);
      return undefined;
    });
    await tauriBridge().command('open_trade_search', {});
    const sel = tradeOf('trade-picking').selection;
    await tauriBridge().command('set_trade_search', { search: sel });
    expect(asked).toEqual([
      ['open_trade_search', {}],
      ['set_trade_search', { search: sel }],
    ]);
    expect(Object.keys(sel).sort()).toEqual([
      'any_base',
      'bases',
      'both_slots',
      'class',
      'item_level',
      'open',
      'picks',
      'search_for',
      'strength',
    ]);
    for (const key of [...Object.keys(sel), ...sel.picks.flatMap((p) => Object.keys(p))]) {
      expect(key).not.toMatch(/url|uri|href|link|address|path|file|dir|location/i);
    }
  });

  it('craft_modifiers_subsection_leads_by_weight', async () => {
    // Since 1.0.2, opened over a craft: the panel filled from it (Rust's
    // status line says so), and the craft's targets lead the modifiers as
    // their own group, in Rust's order: rarest first, a default weight last.
    const view = fixtureView('trade-from-craft');
    const t = view.trade;
    expect(view.status!.text).toMatch(/^Filled from the craft: \d+ modifiers? at their floors?\./);
    expect(t.craft_mods.length).toBeGreaterThan(0);
    const { root, bridge } = await render(view);
    expect(text(root.querySelector('[role="status"]'))).toBe(view.status!.text);
    const mods = root.querySelector('.modifiers')!;
    const groups = [...mods.querySelectorAll('fieldset.mod-group')].map((g) => g.getAttribute('data-group'));
    expect(groups[0]).toBe('craft');
    const craft = mods.querySelector('fieldset[data-group="craft"]')!;
    expect(text(craft.querySelector('legend'))).toBe(`From the craft · ${t.craft_mods.filter((m) => m.picked).length} picked`);
    expect([...craft.querySelectorAll('li')].map((li) => li.getAttribute('data-mod'))).toEqual(t.craft_mods.map((m) => m.mod_id));
    expect(texts(craft, 'li .weight')).toEqual(t.craft_mods.map((m) => m.weight));
    // Rust's order: real weights from the highest down, defaults after.
    const real = t.craft_mods.filter((m) => m.weight_source === 'spawn').map((m) => Number(m.weight));
    expect(real).toEqual([...real].sort((a, b) => b - a));
    const firstDefault = t.craft_mods.findIndex((m) => m.weight_source === 'default');
    if (firstDefault >= 0) expect(t.craft_mods.slice(firstDefault).every((m) => m.weight_source === 'default')).toBe(true);
    // Those rows are in neither side's group.
    const sides = texts(mods, 'fieldset[data-group="prefixes"] li, fieldset[data-group="suffixes"] li');
    for (const m of t.craft_mods) expect(sides.some((s) => s.startsWith(m.text)), m.mod_id).toBe(false);
    // Each filled pick shows its floor, Rust's label selected.
    for (const p of t.selection.picks) {
      const m = t.craft_mods.find((c) => c.mod_id === p.mod_id)!;
      const floor = craft.querySelector<HTMLSelectElement>(`[aria-label="Floor for ${m.text}"]`)!;
      expect(floor.selectedOptions[0].textContent, m.mod_id).toBe(m.floors.find((f) => f.floor === p.floor)!.label);
    }
    // A craft row unpicks as any row does: the whole selection, one pick less.
    const first = t.craft_mods[0];
    click(craft.querySelector<HTMLInputElement>(`li[data-mod="${first.mod_id}"] input[type="checkbox"]`)!);
    expect(bridge.calls.at(-1)).toEqual({
      name: 'set_trade_search',
      args: { search: { ...t.selection, picks: t.selection.picks.filter((p) => p.mod_id !== first.mod_id) } },
    });
    // No help line in the magic search; Rust's in the fractured one.
    expect(craft.querySelector('.craft-help')).toBeNull();
    const fractured = fixtureView('trade-from-craft');
    fractured.trade = {
      ...fractured.trade,
      selection: { ...fractured.trade.selection, search_for: 'fractured' },
      craft_mods_help: 'Fracture the rarest one: it leads this list, and every other target is easier to add.',
    };
    const f = (await render(fractured)).root;
    expect(text(f.querySelector('fieldset[data-group="craft"] .craft-help'))).toBe(
      'Fracture the rarest one: it leads this list, and every other target is easier to add.',
    );
  });

  it('essence_only_trade_row_has_no_search', async () => {
    // 1.0.2: a craft's essence-only target (Perfect Essence of Ice's own
    // modifier) comes as a `not_searchable` row with Rust's reason
    // (`ESSENCE_ONLY_NO_SEARCH_ID`): drawn among the rows the site cannot
    // search, with no checkbox and no floor, and in no pick group.
    const reason = "Only an essence adds it, and the trade site's stat list has no id for it.";
    const view = fixtureView('trade-from-craft');
    const ice = {
      mod_id: 'essence-prefix-perfect-essence-of-ice',
      side: 'prefix' as const,
      text: 'Gain #% of Damage as Extra Cold Damage',
      reason,
    };
    view.trade = { ...view.trade, not_searchable: [...view.trade.not_searchable, ice] };
    const { root } = await render(view);
    const details = root.querySelector('details.not-searchable')!;
    expect(text(details.querySelector('summary'))).toBe(`Not searchable on trade: ${view.trade.not_searchable.length}`);
    const row = details.querySelector(`li[data-mod="${ice.mod_id}"]`)!;
    expect(text(row.querySelector('.name'))).toBe(ice.text);
    expect(text(row.querySelector('.reason'))).toBe(reason);
    expect(row.querySelector('input, select')).toBeNull();
    expect(root.querySelector(`.mod-group li[data-mod="${ice.mod_id}"]`)).toBeNull();
    // The control: the fixture's own craft rows stay pick rows, none of them
    // in the list the site cannot search.
    for (const m of view.trade.craft_mods) {
      expect(details.querySelector(`li[data-mod="${m.mod_id}"]`), m.mod_id).toBeNull();
      expect(root.querySelector(`fieldset[data-group="craft"] li[data-mod="${m.mod_id}"] input[type="checkbox"]`), m.mod_id).not.toBeNull();
    }
  });

  it('no_craft_subsection_without_a_craft', async () => {
    // A view with no craft list draws no craft group, and every other trade
    // state's rows are where 1.0.1 put them.
    for (const name of TRADE_FIXTURE_NAMES) {
      const t = tradeOf(name);
      const { root } = await render(fixtureView(name));
      const group = root.querySelector('.modifiers fieldset[data-group="craft"]');
      if (t.craft_mods.length === 0) expect(group, name).toBeNull();
      else expect(group, name).not.toBeNull();
    }
    const other = fixtureView('trade-fractured');
    expect(other.trade.craft_mods).toEqual([]);
    expect(other.trade.craft_mods_help).toBeNull();
    const { root } = await render(other);
    expect(root.querySelector('.craft-help')).toBeNull();
    expect([...root.querySelectorAll('.modifiers fieldset.mod-group')].map((g) => g.getAttribute('data-group'))).toEqual(
      ['prefixes', 'suffixes'].filter((k) => (k === 'prefixes' ? other.trade.prefixes : other.trade.suffixes).length > 0),
    );
    // Negative control: the same view given a craft list draws the group first.
    other.trade = { ...other.trade, craft_mods: [other.trade.prefixes[0]], prefixes: other.trade.prefixes.slice(1) };
    const r = (await render(other)).root;
    expect(r.querySelector('.modifiers fieldset.mod-group')!.getAttribute('data-group')).toBe('craft');
  });
});

// Several base types, any base type, and a base to finish the craft
// (`crafting-helper-imaginary-base`), from the four views Rust writes of them.
describe('several bases, any base and a base to finish the craft', () => {
  /** The bar's row for a base type. */
  const row = (root: Element, base: string): HTMLElement =>
    [...root.querySelectorAll<HTMLElement>('.search-bar .base-searches li')].find((li) => text(li.querySelector('button')) === `Search ${base}`)!;

  it('several_bases_show_one_button_each_and_grey_one_that_cannot_take_the_picks', async () => {
    const view = fixtureView('trade-several-bases');
    const t = view.trade;
    expect(t.link).toBeNull();
    const { root, bridge } = await render(view);
    const bar = root.querySelector('.search-bar')!;
    expect(texts(bar, 'button')).toEqual(t.searches.map((s) => `Search ${s.base}`));
    const group = bar.querySelector('[role="group"]')!;
    expect(text(document.getElementById(group.getAttribute('aria-labelledby')!))).toBe('One search for each base type:');

    for (const s of t.searches) {
      const b = row(root, s.base).querySelector('button')!;
      expect(b.outerHTML, s.base).not.toMatch(/https?:|href|pathofexile|trade2/i);
      const described = b.getAttribute('aria-describedby')!.split(' ').map((id) => text(document.getElementById(id)));
      bridge.calls.length = 0;
      click(b);
      if (s.link !== null) {
        expect(b.disabled, s.base).toBe(false);
        expect(described, s.base).toEqual(['Opens the trade site in your web browser']);
        // One press, one command, naming the base alone.
        expect(bridge.calls, s.base).toEqual([{ name: 'open_trade_base', args: { base: s.base } }]);
      } else {
        // Greyed, not dropped, its reason in the row and read with the button.
        expect(b.disabled, s.base).toBe(true);
        expect(text(row(root, s.base).querySelector('.reason')), s.base).toBe(s.why_not);
        expect(described, s.base).toEqual([s.why_not]);
        expect(bridge.calls, s.base).toEqual([]);
      }
    }
    expect(t.searches.map((s) => s.why_not)).toEqual([null, null, 'Cannot roll #% increased Armour.']);

    // The links, one a base, folded away and read-only.
    const links = root.querySelector<HTMLDetailsElement>('details.links')!;
    expect(links.open).toBe(false);
    expect(text(links.querySelector('summary'))).toBe('Trade links: 2');
    for (const s of t.searches.filter((s) => s.link !== null)) {
      const area = field<HTMLTextAreaElement>(links, `Trade link for ${s.base}`);
      expect(area.readOnly).toBe(true);
      expect(area.value).toBe(s.link);
    }
    expect(root.querySelectorAll('a, [href], [target]')).toHaveLength(0);

    // A modifier not every base rolls names the ones that lack it, read with its box.
    const armour = t.prefixes.find((m) => m.mod_id === 'prefix-increased-armour')!;
    expect(armour.lacked_by).toEqual(['Barbed Bracers']);
    const li = root.querySelector(`li[data-mod="${armour.mod_id}"]`)!;
    expect(text(li.querySelector('.lacked'))).toBe('Not on Barbed Bracers');
    const ids = li.querySelector('input')!.getAttribute('aria-describedby')!.split(' ');
    expect(ids.map((id) => text(document.getElementById(id)))).toEqual(['Not on Barbed Bracers']);
    const life = t.prefixes.find((m) => m.mod_id === 'prefix-to-maximum-life')!;
    expect(life.lacked_by).toEqual([]);
    expect(root.querySelector(`li[data-mod="${life.mod_id}"] .lacked`)).toBeNull();
  });

  it('one_base_alone_keeps_the_one_search_button', async () => {
    // Baseline: one entry of `searches` is the search as it was.
    const view = fixtureView('trade-picking');
    expect(view.trade.searches).toHaveLength(1);
    const { root, bridge } = await render(view);
    expect(root.querySelector('.base-searches')).toBeNull();
    expect(root.querySelector('details.links')).toBeNull();
    click(button(root, 'Search on the trade site'));
    expect(bridge.calls).toEqual([{ name: 'open_trade_search', args: {} }]);
  });

  it('bases_are_checked_and_dropped_and_any_base_replaces_them', async () => {
    const view = fixtureView('trade-several-bases');
    const sel = view.trade.selection;
    const { root, bridge } = await render(view);
    const types = root.querySelector('.base-types')!;
    expect(text(types.querySelector('legend'))).toBe('Base types');
    expect(text(types.querySelector('.chosen-bases'))).toBe(`Chosen: ${sel.bases.join(', ')}`);
    const last = () => bridge.calls.at(-1);

    // Each a native checkbox the keyboard reaches; a check or an uncheck sends the whole selection once.
    const mitts = baseBox(root, 'Bolstered Mitts');
    mitts.focus();
    expect(document.activeElement).toBe(mitts);
    click(mitts);
    expect(bridge.calls).toHaveLength(1);
    expect(last()).toEqual({
      name: 'set_trade_search',
      args: { search: { ...sel, bases: ['Ancient Mitts', 'Barbed Bracers'] } },
    });
    expect(mitts.checked).toBe(true);

    const any = baseBox(root, 'Any base type');
    click(any);
    expect(last()).toEqual({ name: 'set_trade_search', args: { search: { ...sel, any_base: true, bases: [] } } });
    expect(any.checked).toBe(false);
    expect(bridge.calls).toHaveLength(2);

    // The filter is the page's own.
    const filter = types.querySelector<HTMLInputElement>('input[aria-label="Filter base types"]')!;
    setValue(filter, 'bracers');
    const shown = [...types.querySelectorAll<HTMLLIElement>('.names-box li')].filter((li) => !li.hidden).map((li) => text(li));
    expect(shown.length).toBeGreaterThan(0);
    expect(shown.every((s) => s.toLowerCase().includes('bracers'))).toBe(true);
    expect(bridge.calls).toHaveLength(2);

    // From any base type, checking one names it alone.
    const anyView = fixtureView('trade-any-base');
    const a = await render(anyView);
    expect(baseBox(a.root, 'Any base type').checked).toBe(true);
    click(baseBox(a.root, 'Ancient Mitts'));
    expect(a.bridge.calls).toEqual([
      { name: 'set_trade_search', args: { search: { ...anyView.trade.selection, any_base: false, bases: ['Ancient Mitts'] } } },
    ]);

    // Ten chosen: Rust's line, the others disabled and read with it, the chosen ones not.
    const full = fixtureView('trade-several-bases');
    full.trade = { ...full.trade, can_add_base: false, base_limit: 'At most 10 base types in one search.' };
    const f = (await render(full)).root;
    expect(text(f.querySelector('.base-types .limit'))).toBe('At most 10 base types in one search.');
    expect(baseBox(f, 'Ancient Mitts').disabled).toBe(false);
    const others = [...f.querySelectorAll<HTMLInputElement>('.names-box input:not(:checked)')];
    expect(others.every((b) => b.disabled)).toBe(true);
    expect(text(document.getElementById(others[0].getAttribute('aria-describedby')!))).toBe('At most 10 base types in one search.');
  });

  it('any_base_opens_one_search_and_names_what_to_skip', async () => {
    const view = fixtureView('trade-any-base');
    const { root, bridge } = await render(view);
    expect(text(root.querySelector('.match .skip-line'))).toBe(view.trade.skip_line);
    expect(root.querySelector('.base-types .chosen-bases')).toBeNull();
    // A row not every kind of base rolls names the kinds that lack it.
    const armour = view.trade.prefixes.find((m) => m.mod_id === 'prefix-increased-armour')!;
    expect(armour.lacked_by.length).toBeGreaterThan(1);
    expect(text(root.querySelector(`li[data-mod="${armour.mod_id}"] .lacked`))).toBe(
      `Not on these kinds of base: ${armour.lacked_by.join('; ')}`,
    );
    expect(root.querySelector('.modifiers .prompt')).toBeNull();
    click(button(root, 'Search on the trade site'));
    expect(bridge.calls).toEqual([{ name: 'open_trade_search', args: {} }]);

    // None fits: no link, the button off, Rust's reason beside it.
    const none = fixtureView('trade-any-none-fits');
    const n = await render(none);
    expect(button(n.root, 'Search on the trade site')!.disabled).toBe(true);
    expect(text(n.root.querySelector('.search-bar .why'))).toBe(`!${none.trade.why_not!.text}`);
    expect(n.root.querySelector('textarea')).toBeNull();

    // Any jewel where one kind alone fits: its own button, so the player reads which.
    const jewel = fixtureView('trade-any-base');
    const only = { base: 'Ruby', link: jewel.trade.link, why_not: null, asks: null };
    jewel.trade = { ...jewel.trade, searches: [only] };
    const j = await render(jewel);
    expect(texts(j.root, '.search-bar button')).toEqual(['Search Ruby']);
    click(j.root.querySelector('.search-bar button'));
    expect(j.bridge.calls).toEqual([{ name: 'open_trade_base', args: { base: 'Ruby' } }]);
  });

  it('a_base_to_finish_the_craft_shows_its_strength_and_what_the_search_asks_for', async () => {
    const view = fixtureView('trade-craft-start');
    const t = view.trade;
    const { root, bridge } = await render(view);
    expect(radio(root, START_CHOICE).checked).toBe(true);
    const strength = root.querySelector('.strength')!;
    expect(text(strength.querySelector('legend'))).toBe('It must carry');
    expect(texts(strength, '.choice-name')).toEqual(['At least one of them', 'As good as the hardest one', 'Two or more']);
    expect(radio(root, 'As good as the hardest one').checked).toBe(true);
    // What Rust says of the search, each line of it, under the choice it follows.
    expect(text(strength.querySelector('.count-line'))).toBe(t.count_line);
    expect(texts(strength, '.search-notes li')).toEqual(t.search_notes);
    expect(text(document.getElementById(strength.getAttribute('aria-describedby')!))).toBe(t.count_line);

    click(radio(root, 'Two or more'));
    expect(bridge.calls).toEqual([
      { name: 'set_trade_search', args: { search: { ...t.selection, strength: 'two_or_more' } } },
    ]);
    // The group shows the view's choice until the next view.
    expect(radio(root, 'As good as the hardest one').checked).toBe(true);

    // From the magic search, the choice sends its own value.
    const magic = fixtureView('trade-picking');
    const m = await render(magic);
    click(radio(m.root, START_CHOICE));
    expect(m.bridge.calls).toEqual([
      { name: 'set_trade_search', args: { search: { ...magic.trade.selection, search_for: 'craft_start' } } },
    ]);
    expect(radio(m.root, 'A magic base').checked).toBe(true);
    expect(m.root.querySelector('.strength')).toBeNull();

    // With several bases, each button says what its own link asks for.
    const several = fixtureView('trade-craft-start');
    const [one] = several.trade.searches;
    several.trade.searches = [one, { ...one, base: 'Ruby Ring', asks: 'Magic or rare, a sum of 190 or more' }];
    const s = (await render(several)).root;
    expect(texts(s, '.base-searches .asks')).toEqual(['Rare only, a sum of 257 or more', 'Magic or rare, a sum of 190 or more']);
  });
});

// jsdom applies no component stylesheet, so a computed style would read the
// same with the rule or without it: the test reads the component's source,
// as `../theme.test.ts` reads the theme's files. The live check
// `mod-centred` measures the rendered row.
describe('the modifier rows', () => {
  /** Each rule in a component's `<style>`, as its selectors and declarations (comments dropped). */
  function rules(source: string): Array<{ selectors: string[]; decls: Record<string, string> }> {
    const style = /<style>([\s\S]*?)<\/style>/.exec(source)?.[1] ?? '';
    const css = style.replace(/\/\*[\s\S]*?\*\//g, '');
    return [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => ({
      selectors: m[1].split(',').map((s) => s.trim().replace(/\s+/g, ' ')),
      decls: Object.fromEntries(
        m[2]
          .split(';')
          .map((d) => d.split(':').map((p) => p.trim()))
          .filter((p) => p.length === 2 && p[0] !== '')
          .map(([k, v]) => [k, v]),
      ),
    }));
  }
  /** The text-align a row's text gets: the last rule reaching `.name` inside the row's `label` that declares one. */
  function rowTextAlign(source: string): string | undefined {
    let align: string | undefined;
    for (const rule of rules(source)) {
      const reachesRow = rule.selectors.some((s) => /^(?:(?:\.mod-group|li|ul) )*(?:label )?\.name$/.test(s));
      if (reachesRow && rule.decls['text-align'] !== undefined) align = rule.decls['text-align'];
    }
    return align;
  }
  /** The text-align every `.name`, the not-searchable list's too, gets from a bare `.name` rule. */
  const bareNameAlign = (source: string): string | undefined =>
    rules(source)
      .filter((r) => r.selectors.includes('.name'))
      .map((r) => r.decls['text-align'])
      .filter((a) => a !== undefined)
      .pop();

  it('trade_modifier_text_is_centred_in_its_row', async () => {
    const source = new TextDecoder().decode(await readBytes('./trade/TradeModifiers.svelte'));
    expect(rowTextAlign(source)).toBe('center');
    // The not-searchable list keeps its left-aligned names.
    expect(bareNameAlign(source)).toBeUndefined();

    // Negative control: the rule as Live 1 saw it, the text left in its box.
    const before = `<style>
  label {
    display: flex;
  }

  .name {
    flex: 1;
    min-width: 0;
    color: var(--color-text-primary);
  }
</style>`;
    expect(rowTextAlign(before)).not.toBe('center');
  });

  /** A declaration as the last rule naming exactly `selector` gives it (a rule in `@media` counts too). */
  const decl = (source: string, selector: string, prop: string): string | undefined =>
    rules(source)
      .filter((r) => r.selectors.includes(selector))
      .map((r) => r.decls[prop])
      .filter((v) => v !== undefined)
      .pop();
  /** Every padding, margin and gap given as a bare length rather than through a theme token. */
  const bareLengths = (source: string): string[] =>
    rules(source).flatMap((r) =>
      Object.entries(r.decls)
        .filter(([k, v]) => /^(padding|margin|gap|row-gap|column-gap)(-|$)/.test(k) && /\d(px|em|rem)\b/.test(v) && !v.includes('var(--'))
        .map(([k, v]) => `${r.selectors.join(', ')} { ${k}: ${v} }`),
    );
  const onScale = (value: string | undefined): boolean => value !== undefined && value.includes('var(--space-');

  // The UI polish audit (owner, 2026-10-30): every box, row, field and
  // button of the panel and the League row has padding on the theme's
  // spacing scale, a row's text sits in the middle of its row, the weight
  // column keeps one right edge, and the controls on one row share a height.
  it('trade_panel_rows_have_padding_and_centred_text', async () => {
    const read = async (path: string) => new TextDecoder().decode(await readBytes(path));
    const mods = await read('./trade/TradeModifiers.svelte');
    const panel = await read('./trade/TradePanel.svelte');
    const league = await read('./settings/TradeSection.svelte');
    // The shared control looks, a plain stylesheet: wrapped so `rules` reads it as a component's block.
    const app = `<style>${await read('./app.css')}</style>`;

    // A modifier row: padding on the scale, its text centred across the row's height as well as its width.
    expect(onScale(decl(mods, '.mod-group li', 'padding'))).toBe(true);
    expect(decl(mods, 'label', 'align-items')).toBe('center');
    // The native box loses its default margins, so the text's column starts one gap after it.
    expect(decl(mods, 'label input', 'margin')).toBe('0');
    // The not-searchable rows are spaced as the searchable ones are.
    expect(decl(mods, '.not-searchable li', 'padding')).toBe(decl(mods, '.mod-group li', 'padding'));
    // A picked row's floor sits centred in the text's column: the row is a three-column grid
    // (checkbox, text, weight) the label shares, and the floor's box takes the middle one.
    expect(decl(mods, '.mod-group li', 'grid-template-columns')).toBe('auto minmax(0, 1fr) auto');
    expect(decl(mods, 'label', 'grid-template-columns')).toBe('subgrid');
    expect(decl(mods, 'label', 'grid-column')).toBe('1 / -1');
    expect(decl(mods, '.picked', 'grid-column')).toBe('2');
    expect(decl(mods, '.picked', 'align-items')).toBe('center');
    expect(decl(mods, '.picked', 'padding')).not.toMatch(/13px/);
    // The weight column: right-aligned tabular figures, and a row without the "default" tag keeps the tag's room
    // when the list has one, so every number ends on one right edge.
    expect(decl(mods, '.weight', 'text-align')).toBe('right');
    expect(decl(mods, '.weight', 'font-variant-numeric')).toBe('tabular-nums');
    const slot = rules(mods).find((r) => r.selectors.some((s) => /\.has-default li:not\(\[data-source='default'\]\) \.weight-cell::after$/.test(s)));
    expect(slot?.decls.visibility).toBe('hidden');
    expect(slot?.decls.content).toBe("'default'");
    expect(mods).toContain('class:has-default={anyDefault}');

    // The panel's boxes: the head, the scrolling area (both layouts), the Search bar, the small button, the link field.
    for (const box of ['.head', '.scroll', '.col', '.search-bar', '.small', '.link']) {
      expect(onScale(decl(panel, box, 'padding')), box).toBe(true);
    }
    // A group's legend sits as far above its first control as a heading does (the group's gap).
    expect(decl(panel, 'legend', 'padding')).toContain(decl(panel, '.group', 'gap'));

    // The League row: the theme's row height, and the select as tall as the refresh icon beside it.
    expect(decl(league, '.row', 'min-height')).toBe('var(--size-row-height)');
    expect(decl(league, '.pick', 'align-items')).toBe('stretch');
    expect(onScale(decl(league, '.pick', 'gap'))).toBe(true);

    // Buttons and fields centre their text and carry padding; no component overrides it.
    expect(decl(app, '.btn', 'justify-content')).toBe('center');
    expect(onScale(decl(app, '.btn', 'padding'))).toBe(true);
    expect(onScale(decl(app, '.field', 'padding'))).toBe(true);
    for (const source of [mods, panel, league]) {
      for (const button of ['.btn', '.back', '.search', '.small', '.icon']) {
        expect(decl(source, button, 'justify-content')).toBeUndefined();
        expect(decl(source, button, 'text-align')).toBeUndefined();
      }
      expect(bareLengths(source)).toEqual([]);
    }

    // Negative control: the rows as the audit found them, padded off the scale, text on the top line, the
    // radio's offset and the help line's pull in bare pixels.
    const before = `<style>
  .mod-group li {
    padding: 2px 0;
  }

  label {
    display: flex;
    align-items: baseline;
  }

  .choice input {
    margin-top: 4px;
  }

  .help {
    margin: -6px 0 0;
  }
</style>`;
    expect(onScale(decl(before, '.mod-group li', 'padding'))).toBe(false);
    expect(decl(before, 'label', 'align-items')).not.toBe('center');
    expect(bareLengths(before)).toEqual([
      '.mod-group li { padding: 2px 0 }',
      '.choice input { margin-top: 4px }',
      '.help { margin: -6px 0 0 }',
    ]);
  });
});
