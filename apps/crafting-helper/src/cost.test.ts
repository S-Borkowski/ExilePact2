// The average cost on the pages (`ui-design.md` § "Average cost"): with
// *Show average cost* off no element of it is drawn, not even an empty one,
// in the main window or the overlay; with it on, under the route's average
// uses, the "Cost" line, the thin mark, the stamp of where the prices are
// from (or the "No prices" line), the Base price field and its help line,
// and each step's cost after its average tries, all Rust's words but the
// labels. The overlay shows no cost in any state.

import { afterEach, describe, expect, it, vi } from 'vitest';
import type { View } from './ipc';
import {
  COST_FIXTURE_NAMES,
  FIXTURE_NAMES,
  type Rendered,
  fakeBridge,
  fixtureView,
  readBytes,
  renderComponent,
  renderView,
  setValue,
  text,
} from './test-support';
import Overlay from './overlay/Overlay.svelte';

let mounted: Rendered[] = [];

async function render(view: View) {
  const r = await renderView(view);
  mounted.push(r);
  return r;
}

async function renderOverlay(view: View) {
  const r = await renderComponent(Overlay, { bridge: fakeBridge(view) }, () => true);
  mounted.push(r);
  return r;
}

afterEach(() => {
  for (const r of mounted) r.destroy();
  mounted = [];
  vi.restoreAllMocks();
});

const texts = (root: Element, selector: string): string[] => [...root.querySelectorAll(selector)].map((el) => text(el));

/** Every element the cost adds, by class. */
const COST_PARTS = '.cost, .cost-line, .cost-breakdown, .cost-thin, .prices-line, .base-price, .step-cost';
/**
 * Words only the cost's lines and labels carry ("per finished item" alone is
 * not one: the recommendation by uses says it).
 */
const COST_WORDS = /Base price|No prices:|Prices:|Exalted Orbs (?:per|on average)|Thinly traded/;

describe('the average cost', () => {
  // Measured at most 3302 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, tests of this kind timed out
  // at vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('cost_switch_off_draws_no_cost_baseline', { timeout: 20_000 }, async () => {
    // With the switch off a view carries no `prices`, and the main window
    // draws what it drew before the cost: no element of it, no word of it.
    const off = FIXTURE_NAMES.filter((n) => fixtureView(n).prices === undefined);
    expect(off.length).toBeGreaterThan(30);
    for (const name of off) {
      const view = fixtureView(name);
      expect(view.craft.planning?.base_price, name).toBeUndefined();
      expect(view.craft.planning?.preview?.route?.cost, name).toBeUndefined();
      const { root } = await render(view);
      expect(root.querySelectorAll(COST_PARTS).length, name).toBe(0);
      expect(text(root), name).not.toMatch(COST_WORDS);
    }
    // The overlay shows no cost in any state, the cost's own included.
    for (const name of FIXTURE_NAMES) {
      const { root } = await renderOverlay(fixtureView(name));
      expect(root.querySelectorAll(COST_PARTS).length, name).toBe(0);
      expect(text(root), name).not.toMatch(COST_WORDS);
    }
    // Positive control: the words do occur in the views the cost draws from.
    expect(JSON.stringify(COST_FIXTURE_NAMES.map((n) => fixtureView(n)))).toMatch(COST_WORDS);
  });

  it('cost_line_stamp_and_step_costs_follow_the_average_uses', async () => {
    const view = fixtureView('cost-priced');
    const route = view.craft.planning!.preview!.route!;
    const cost = route.cost!;
    expect(cost.text).toMatch(/^about \d+ Exalted Orbs · [\d.]+ Chaos Orbs · [\d.]+ Divine Orbs per attempt$/);
    const { root } = await render(view);
    const part = root.querySelector('.route')!;

    // Under the average uses, before the targets: labelled "Cost", Rust's
    // line, the thin mark in the breakdown's disclosure, then the stamp of
    // where the prices are from.
    const block = part.querySelector('.cost')!;
    const children = [...part.children].map((el) => el.className.split(' ')[0]);
    expect(children.indexOf('average-uses')).toBe(children.indexOf('cost') - 1);
    expect(text(block.querySelector('.cost-line .label'))).toBe('Cost');
    expect(text(block.querySelector('.cost-line .line'))).toBe(cost.text);
    expect(block.querySelector('.cost-line')!.getAttribute('data-complete')).toBe('true');
    expect(text(block.querySelector('details.cost-breakdown .cost-thin'))).toBe('Thinly traded in the hour: Perfect Chaos Orb (4 traded).');
    expect(text(block.querySelector('.prices-line'))).toBe('Prices: Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17.');
    expect(block.querySelector('.prices-line')!.getAttribute('data-state')).toBe('ready');
    expect(block.querySelector('.prices-line')!.getAttribute('data-league-changed')).toBe('false');

    // Each step's cost after its average tries, as Rust wrote it.
    const steps = [...part.querySelectorAll('ol.steps > li')];
    expect(steps.map((li) => text(li.querySelector('.step-cost')))).toEqual(route.steps.map((s) => s.cost));
    expect(route.steps.map((s) => s.cost)).toEqual([
      'about 3 Exalted Orbs on average',
      'about 3 Exalted Orbs on average',
      'about 68 Exalted Orbs on average',
    ]);
    const facts = [...steps[2].querySelectorAll('.odds, .tries, .step-cost')].map((el) => el.className.split(' ')[0]);
    expect(facts).toEqual(['odds', 'tries', 'step-cost']);

    // The route is certain to finish: no per-item line, but the Base price
    // field is there, empty, labelled, described by its help line.
    const field = block.querySelector<HTMLInputElement>('.base-price input')!;
    expect(text(root.querySelector(`label[for="${field.id}"]`))).toBe('Base price (Exalted Orbs)');
    expect(field.value).toBe('');
    expect(text(document.getElementById(field.getAttribute('aria-describedby')!))).toBe(
      'What you paid for the base. Counted once per finished item.',
    );
  });

  it('base_price_field_sends_set_base_price_and_shows_the_view', async () => {
    const view = fixtureView('cost-base-price');
    expect(view.craft.planning!.base_price).toBe('5');
    const cost = view.craft.planning!.preview!.route!.cost!;
    expect(cost.text).toMatch(/^about \d+ Exalted Orbs · \d+ Chaos Orbs · \d+ Divine Orbs per finished item$/);
    expect(cost.detail[0]).toBe('The base at 5 Exalted Orbs is counted once per attempt.');
    expect(cost.breakdown.at(-1)!.name).toBe('The base');
    const { root, bridge } = await render(view);
    expect(text(root.querySelector('.route .cost-line .line'))).toBe(cost.text);
    expect(text(root.querySelector('.route .cost-breakdown .cost-detail'))).toBe(cost.detail[0]);
    const field = root.querySelector<HTMLInputElement>('.route .base-price input')!;
    expect(field.value).toBe('5');

    // A number is sent as one; empty clears it; the field shows the view's
    // value until the next view says otherwise.
    setValue(field, '7.5');
    expect(bridge.calls).toEqual([{ name: 'set_base_price', args: { price: 7.5 } }]);
    expect(field.value).toBe('5');
    setValue(field, ' ');
    expect(bridge.calls[1]).toEqual({ name: 'set_base_price', args: { price: null } });
    expect(field.value).toBe('5');

    // Negative controls: the same value, a negative one or no number sends nothing.
    for (const typed of ['5', '5.0', '-1', 'abc']) setValue(field, typed);
    expect(bridge.calls).toHaveLength(2);
    expect(field.value).toBe('5');

    // The next view's value is shown, and with none typed the per-item line
    // says it leaves the base out.
    const cleared = fixtureView('cost-old-league');
    expect(cleared.craft.planning!.base_price).toBeUndefined();
    bridge.pushView(cleared);
    expect(field.value).toBe('');
    expect(text(root.querySelector('.route .cost-line .line'))).toBe(cleared.craft.planning!.preview!.route!.cost!.text);
    expect(text(root.querySelector('.route .cost-breakdown .cost-detail'))).toBe('The base is not counted.');
    setValue(field, '');
    expect(bridge.calls).toHaveLength(2);
  });

  it('partial_total_names_what_it_leaves_out', async () => {
    const view = fixtureView('cost-partial');
    const route = view.craft.planning!.preview!.route!;
    const { root } = await render(view);
    const line = root.querySelector('.route .cost-line')!;
    expect(line.getAttribute('data-complete')).toBe('false');
    expect(line.getAttribute('data-at-least')).toBe('true');
    expect(text(line.querySelector('.line'))).toBe('at least 13 Exalted Orbs · 4.3 Chaos Orbs · 4.3 Divine Orbs per attempt');
    // What it leaves out is in the detail, on demand.
    expect(texts(root, '.route .cost-breakdown .cost-detail')).toContain(
      'Not counting 1.1 Omen of Abyssal Echoes (no price) and everything from step 4 (odds unknown).',
    );
    // With the chance unknown there is no average uses line: the cost
    // follows the chance and its detail.
    const children = [...root.querySelector('.route')!.children].map((el) => el.className.split(' ')[0]);
    expect(children).not.toContain('average-uses');
    expect(children.indexOf('chance-detail')).toBe(children.indexOf('cost') - 1);
    // A step Rust gave no cost draws none: never an empty line.
    const costs = [...root.querySelectorAll('.route ol.steps > li')].map((li) => li.querySelector('.step-cost'));
    expect(costs.map((el) => (el ? text(el) : null))).toEqual(route.steps.map((s) => s.cost ?? null));
    expect(costs.filter((el) => el === null)).toHaveLength(2);
  });

  it('no_prices_gives_one_line_and_no_number', async () => {
    const view = fixtureView('cost-no-trades');
    const line = view.prices!.line;
    expect(line).toMatch(/^No prices: there were no trades in Conquerors of Wraeclast in the hour to .+\. They are asked for again the next time the helper opens\.$/);
    const { root } = await render(view);
    const block = root.querySelector('.route .cost')!;
    // Labelled "Cost", the one line Rust wrote, no number, no field, no step's cost.
    expect(text(block.querySelector('.cost-line .label'))).toBe('Cost');
    expect(text(block.querySelector('.cost-line .line'))).toBe(line);
    expect(block.querySelector('.cost-line')!.getAttribute('data-complete')).toBe('false');
    expect(block.querySelector('.prices-line, .cost-thin, .base-price')).toBeNull();
    expect(root.querySelector('.step-cost')).toBeNull();
    expect(text(root.querySelector('.route .recommendation .line'))).toMatch(/currency uses per finished item/);

    // A failed request says so the same way.
    const failed = fixtureView('cost-no-trades');
    failed.prices = { ...fixtureView('prices-none').prices! };
    const f = await render(failed);
    expect(text(f.root.querySelector('.route .cost-line .line'))).toBe(
      'No prices: the request timed out. They are asked for again the next time the helper opens.',
    );
    expect(f.root.querySelector('.route .base-price')).toBeNull();

    // While the request runs: the hour asked for, and the field to type the
    // base price into before the prices come.
    const asking = fixtureView('cost-no-trades');
    asking.prices = { ...fixtureView('prices-asking').prices! };
    const a = await render(asking);
    expect(text(a.root.querySelector('.route .cost-line .line'))).toBe(
      "Prices: asking GGG's exchange data for the hour to 18:00 UTC, 2026-12-17.",
    );
    expect(a.root.querySelector('.route .prices-line')).toBeNull();
    expect(a.root.querySelector('.route .base-price input')).not.toBeNull();
  });

  it('old_league_stamp_says_whose_prices_they_are', async () => {
    const view = fixtureView('cost-old-league');
    const { root } = await render(view);
    const stamp = root.querySelector('.route .prices-line')!;
    expect(stamp.getAttribute('data-league-changed')).toBe('true');
    expect(text(stamp)).toBe(
      'Prices: Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17 (prices from Conquerors of Wraeclast; the next open asks for Standard).',
    );
    // The costs stay.
    expect(text(root.querySelector('.route .cost-line .line'))).toBe(view.craft.planning!.preview!.route!.cost!.text);
  });

  it('recommendation_by_cost_is_rusts_sentence', async () => {
    const view = fixtureView('cost-compared');
    const rec = view.craft.planning!.preview!.recommendation!;
    expect(rec.by_cost).toBe(true);
    const { root } = await render(view);
    expect(text(root.querySelector('.route .recommendation .line'))).toBe(rec.text);
    expect(rec.text).toMatch(/about \d+ Exalted Orbs per finished item, against about \d+ Exalted Orbs for Route \d+/);
  });

  it('guiding_card_shows_the_steps_cost', async () => {
    // The guide's card shows the current step's cost as the preview does.
    const view = fixtureView('craft-guiding');
    view.prices = { ...fixtureView('prices-ready').prices! };
    view.craft.guiding!.step!.step.cost ='about 12.5 Exalted Orbs on average';
    const { root } = await render(view);
    expect(text(root.querySelector('.guide .step-cost'))).toBe('about 12.5 Exalted Orbs on average');
    // The stamp and the Cost line are planning's.
    expect(root.querySelector('.guide .cost, .guide .prices-line, .guide .base-price')).toBeNull();
  });

  it('route_cost_shows_three_units_side_by_side', async () => {
    // Since 1.0.2: one line, "Cost" then Rust's headline, the Exalted,
    // Chaos and Divine amounts side by side in that order, each its own
    // element, the line reading word for word as Rust wrote it.
    for (const name of ['cost-priced', 'cost-compared', 'cost-base-price', 'cost-partial', 'cost-old-league', 'cost-fractured-base']) {
      const view = fixtureView(name);
      const cost = view.craft.planning!.preview!.route!.cost!;
      expect(cost.amounts.map((a) => a.unit), name).toEqual(['Exalted Orbs', 'Chaos Orbs', 'Divine Orbs']);
      const { root } = await render(view);
      const line = root.querySelector('.route .cost-line')!;
      expect(text(line.querySelector('.line')), name).toBe(cost.text);
      const amounts = [...line.querySelectorAll('.amount')];
      expect(amounts.map((el) => el.getAttribute('data-unit')), name).toEqual(cost.amounts.filter((a) => a.amount !== null).map((a) => a.unit));
      expect(amounts.map((el) => text(el.querySelector('.value'))), name).toEqual(cost.amounts.filter((a) => a.amount !== null).map((a) => a.amount));
      expect(text(line.querySelector('.basis')), name).toBe(cost.basis);
      expect(text(line.querySelector('.qualifier')), name).toBe(cost.at_least ? 'at least' : 'about');
    }

    // An orb with no price that hour is left out of the line; its reason is
    // in the detail Rust sends, and the other units still show.
    const partial = fixtureView('cost-priced');
    const cost = partial.craft.planning!.preview!.route!.cost!;
    cost.amounts[2] = { unit: 'Divine Orbs', amount: null, missing: 'No Divine Orb amount: no price that hour.' };
    cost.text = cost.text.replace(/ · [\d.,]+ Divine Orbs/, '');
    cost.detail = [...cost.detail, 'No Divine Orb amount: no price that hour.'];
    const p = await render(partial);
    const line = p.root.querySelector('.route .cost-line')!;
    expect(text(line.querySelector('.line'))).toBe(cost.text);
    expect([...line.querySelectorAll('.amount')].map((el) => el.getAttribute('data-unit'))).toEqual(['Exalted Orbs', 'Chaos Orbs']);
    expect(texts(p.root, '.route .cost-breakdown .cost-detail')).toContain('No Divine Orb amount: no price that hour.');

    // An amount of exactly 1 names its orb in the singular, as Rust does.
    const one = fixtureView('cost-priced');
    const c1 = one.craft.planning!.preview!.route!.cost!;
    c1.amounts[2] = { ...c1.amounts[2], amount: '1' };
    const o = await render(one);
    expect(text(o.root.querySelector('.route .cost-line .amount[data-unit="Divine Orbs"]'))).toBe('· 1 Divine Orb');
    // The separator rides with the amount after it, so a wrapped line never
    // ends on it; the first amount has none.
    expect(o.root.querySelector('.route .cost-line .amount[data-unit="Exalted Orbs"] .sep')).toBeNull();

    // With no number Rust's sentence is the line, and no amount is drawn.
    const none = fixtureView('cost-priced');
    const c2 = none.craft.planning!.preview!.route!.cost!;
    none.craft.planning!.preview!.route!.cost = {
      ...c2,
      text: 'No average cost: no price for Perfect Chaos Orb.',
      basis: null,
      amounts: [],
      breakdown: [],
      detail: [],
      complete: false,
      thin: null,
    };
    const n = await render(none);
    expect(text(n.root.querySelector('.route .cost-line .line'))).toBe('No average cost: no price for Perfect Chaos Orb.');
    expect(n.root.querySelector('.route .cost-line .amount')).toBeNull();
    expect(n.root.querySelector('.route .cost-breakdown')).toBeNull();
  });

  it('cost_breakdown_opens_on_demand', async () => {
    // Under the line, a closed disclosure: each currency and omen the
    // headline counts with its uses, price and share, then the detail's
    // sentences and the thin mark, all Rust's; the column heads are ours.
    const view = fixtureView('cost-base-price');
    const cost = view.craft.planning!.preview!.route!.cost!;
    const { root } = await render(view);
    const details = root.querySelector<HTMLDetailsElement>('.route .cost details.cost-breakdown')!;
    expect(details.open).toBe(false);
    const summary = details.querySelector('summary')!;
    expect(text(summary)).toBe('Breakdown');
    expect(texts(details, 'thead th')).toEqual(['Currency', 'Uses', 'Price', 'Share']);
    const rows = [...details.querySelectorAll('tbody tr')].map((tr) => [...tr.children].map((c) => text(c)));
    expect(rows).toEqual(cost.breakdown.map((s) => [s.name, s.uses ?? '', s.price, s.share]));
    expect(rows.at(-1)![0]).toBe('The base');
    expect(texts(details, '.cost-detail')).toEqual(cost.detail);
    summary.click();
    expect(details.open).toBe(true);
    // The disclosure follows the line, before the stamp.
    const block = [...root.querySelector('.route .cost')!.children].map((el) => el.className.split(' ')[0]);
    expect(block.slice(0, 3)).toEqual(['cost-line', 'cost-breakdown', 'prices-line']);
  });

  it('fractured_base_note_shows_the_hardest_target', async () => {
    // Under the cost: the hardest target's base first with its cost in the
    // three units, the other targets in a closed disclosure, and what the
    // note does not count, all Rust's words.
    const view = fixtureView('cost-fractured-base');
    const preview = view.craft.planning!.preview!;
    const fb = preview.fractured_base!;
    expect(fb.headline).not.toBeNull();
    expect(fb.others.length).toBeGreaterThan(0);
    const { root } = await render(view);
    const route = root.querySelector('.route')!;
    const note = route.querySelector('.fractured-base')!;
    const children = [...route.children].map((el) => el.className.split(' ')[0]);
    // Since 1.0.2 the fracture offer, when the view carries it, sits between
    // them: the item in hand before a base the player would have to buy.
    expect(preview.fracture_offer).toBeDefined();
    expect(children.indexOf('fracture-offer')).toBe(children.indexOf('cost') + 1);
    expect(children.indexOf('fractured-base')).toBe(children.indexOf('cost') + 2);
    expect(text(note.querySelector(`#${note.getAttribute('aria-labelledby')}`))).toBe('From a fractured base');
    const headline = note.querySelector('.fb-headline')!;
    expect(headline.getAttribute('data-mod')).toBe(fb.headline!.mod_id);
    expect(text(headline.querySelector('.fb-text'))).toBe(fb.headline!.text);
    expect(text(headline.querySelector('.fb-result'))).toBe(fb.headline!.result);
    expect(fb.headline!.result).toMatch(/Exalted Orbs · .* Chaos Orbs · .* Divine Orbs per /);
    const others = note.querySelector<HTMLDetailsElement>('details.fb-others')!;
    expect(others.open).toBe(false);
    expect(text(others.querySelector('summary'))).toBe(`The other targets: ${fb.others.length}`);
    expect([...others.querySelectorAll('li')].map((li) => li.getAttribute('data-mod'))).toEqual(fb.others.map((e) => e.mod_id));
    expect(texts(others, 'li .fb-result')).toEqual(fb.others.map((e) => e.result));
    expect(text(note.querySelector('.fb-note'))).toBe(fb.note);
    // The headline is not among the others.
    expect(fb.others.map((e) => e.mod_id)).not.toContain(fb.headline!.mod_id);

    // With the cost off the note still shows, each base with its chance.
    const off = fixtureView('craft-planning');
    const offNote = off.craft.planning!.preview!.fractured_base!;
    const o = await render(off);
    expect(text(o.root.querySelector('.route .fractured-base .fb-result'))).toBe(offNote.headline!.result);
    expect(offNote.headline!.result).toMatch(/^(~\d+(\.\d)?%|under 1%|certain|no chance|chance unknown|no route)$/);

    // Negative control: no note in the view, none on the page.
    const none = fixtureView('cost-fractured-base');
    none.craft.planning!.preview!.fractured_base = null;
    const n = await render(none);
    expect(n.root.querySelector('.fractured-base')).toBeNull();
  });
});

// Since 1.0.2 (`crafting-helper-1-0-2-fracture`, `ui-design.md` § "Short
// odds, the cost in three units and the fractured base", the Cost line): the
// label, the total and the basis each on a line of their own, the total
// never wrapping. jsdom does no layout, so these pin the structure and the
// styles that ship; `scripts/cost-line.mjs` measures the lines in Edge.

/** The cost fixtures whose route cost has an amount to show. */
const WITH_AMOUNTS = COST_FIXTURE_NAMES.filter((n) =>
  (fixtureView(n).craft.planning?.preview?.route?.cost?.amounts ?? []).some((a) => a.amount !== null),
);

/** Whether `words` appear in `within`, in order, each a whole word. */
function inOrder(within: string, words: string[]): boolean {
  const have = within.split(' ');
  let at = 0;
  for (const word of words) {
    while (at < have.length && have[at] !== word) at += 1;
    if (at === have.length) return false;
    at += 1;
  }
  return true;
}

/** The route's cost with no number: Rust's sentence alone, as `route_cost_shows_three_units_side_by_side` builds it. */
function withoutAmounts(name: string): View {
  const view = fixtureView(name);
  const cost = view.craft.planning!.preview!.route!.cost!;
  view.craft.planning!.preview!.route!.cost = {
    ...cost,
    text: 'No average cost: no price for Perfect Chaos Orb, and no route can be priced without it.',
    basis: null,
    amounts: [],
    breakdown: [],
    detail: [],
    complete: false,
    thin: null,
  };
  return view;
}

describe('the cost total on its own line', () => {
  it('cost_line_reads_rusts_words_baseline', { timeout: 20_000 }, async () => {
    // Read in order, the Cost block still says what Rust's line says, word
    // for word, whatever lines its parts sit on: with amounts, with none,
    // and with no prices at all.
    expect(WITH_AMOUNTS.length).toBeGreaterThanOrEqual(6);
    const cases: [string, View, string][] = [];
    // The route's Cost block is planning's; a guiding fixture's costs are
    // the better route's columns (`proposal_cost_totals_sit_on_their_own_lines`).
    for (const name of COST_FIXTURE_NAMES.filter((n) => fixtureView(n).craft.mode === 'planning')) {
      const view = fixtureView(name);
      cases.push([name, view, view.craft.planning!.preview!.route!.cost?.text ?? view.prices!.line]);
    }
    const none = withoutAmounts('cost-priced');
    cases.push(['no number', none, none.craft.planning!.preview!.route!.cost!.text]);
    for (const [name, view, line] of cases) {
      const { root } = await render(view);
      const block = text(root.querySelector('.route .cost-line'));
      expect(block.startsWith('Cost '), name).toBe(true);
      expect(inOrder(block, line.split(' ')), `${name}: "${block}" reads "${line}"`).toBe(true);
    }
    // Negative control: the words out of order are caught.
    expect(inOrder('Cost about 3 Exalted Orbs per attempt', ['per', 'attempt', 'about'])).toBe(false);
  });

  it('cost_total_sits_on_its_own_line', async () => {
    const source = new TextDecoder().decode(await readBytes('./craft/RoutePreview.svelte'));
    for (const name of WITH_AMOUNTS) {
      const view = fixtureView(name);
      const cost = view.craft.planning!.preview!.route!.cost!;
      const { root } = await render(view);
      const line = root.querySelector('.route .cost-line')!;
      const totals = line.querySelectorAll('.cost-total');
      expect(totals.length, name).toBe(1);
      const total = totals[0];
      // The qualifier and the amounts, nothing else: Rust's line without the basis.
      expect(text(total), name).toBe(cost.text.slice(0, -` ${cost.basis}`.length));
      expect(cost.text.endsWith(` ${cost.basis}`), name).toBe(true);
      expect(text(total.querySelector('.qualifier')), name).toBe(cost.at_least ? 'at least' : 'about');
      expect([...total.querySelectorAll('.amount')].map((el) => el.getAttribute('data-unit')), name).toEqual(
        cost.amounts.filter((a) => a.amount !== null).map((a) => a.unit),
      );
      // A block of its own that never wraps.
      const style = getComputedStyle(total);
      expect(style.display, name).toBe('block');
      expect(style.whiteSpace, name).toBe('nowrap');
      // Each orb's first word shows; the rest of its name stays in the text
      // for a screen reader, in an element of its own the narrow total hides
      // from sight only.
      for (const unit of total.querySelectorAll('.unit')) {
        const [first, ...rest] = text(unit).split(' ');
        expect(['Exalted', 'Chaos', 'Divine'], name).toContain(first);
        expect(text(unit.querySelector('.unit-rest')), name).toBe(rest.join(' '));
        expect(unit.firstChild?.textContent, name).toBe(first);
      }
    }

    // The short names are switched by the cost block's own width, a
    // container query that hides the rest of each name as `.visually-hidden`
    // does (`app.css`), never by the window's width.
    const style = source.slice(source.indexOf('<style>'));
    expect(style).toMatch(/\.cost\s*\{[^}]*container:\s*cost\s*\/\s*inline-size;/);
    // The same width in the block's own em (its 16 px), so the switch moves
    // with the text size (text 200 %, `corner-safety`).
    const rule = style.match(/@container cost \(width < (\d+)px\) or \(width < ([\d.]+)em\)\s*\{\s*\.unit-rest\s*\{([^}]*)\}/);
    expect(rule, 'the container query that shortens the names').not.toBeNull();
    expect(Number(rule![2]) * 16).toBe(Number(rule![1]));
    for (const declaration of ['position: absolute', 'top: 0', 'left: 0', 'width: 1px', 'height: 1px', 'overflow: hidden', 'clip: rect(0 0 0 0)']) {
      expect(rule![3]).toContain(declaration);
    }

    // Negative control: a line with no amount is prose and may wrap.
    const none = await render(withoutAmounts('cost-priced'));
    const prose = none.root.querySelector('.route .cost-line')!;
    expect(prose.querySelector('.cost-total')).toBeNull();
    expect(getComputedStyle(prose.querySelector('.line')!).whiteSpace).not.toBe('nowrap');
  });

  it('cost_label_and_basis_stay_off_the_total_line', async () => {
    for (const name of WITH_AMOUNTS) {
      const view = fixtureView(name);
      const cost = view.craft.planning!.preview!.route!.cost!;
      const { root } = await render(view);
      const line = root.querySelector('.route .cost-line')!;
      const label = line.querySelector('.label')!;
      const total = line.querySelector('.cost-total')!;
      const basis = line.querySelector('.basis')!;
      expect(text(label), name).toBe('Cost');
      expect(text(basis), name).toBe(cost.basis);
      // Neither is inside the total; each is a block of its own, the label
      // above the total and the basis under it.
      expect(total.contains(label) || total.contains(basis), name).toBe(false);
      expect(getComputedStyle(label).display, name).toBe('block');
      expect(getComputedStyle(basis).display, name).toBe('block');
      expect(label.compareDocumentPosition(total) & Node.DOCUMENT_POSITION_FOLLOWING, name).toBeTruthy();
      expect(total.compareDocumentPosition(basis) & Node.DOCUMENT_POSITION_FOLLOWING, name).toBeTruthy();
    }
    // With no number the label still sits on a line of its own above the prose.
    const none = await render(withoutAmounts('cost-priced'));
    expect(getComputedStyle(none.root.querySelector('.route .cost-line .label')!).display).toBe('block');
    expect(none.root.querySelector('.route .cost-line .basis')).toBeNull();
  });

  it('proposal_cost_totals_sit_on_their_own_lines', async () => {
    // The better route's columns (`ui-design.md` § "Mode guiding", A better
    // route): each column's Cost row is the label "Cost", then two labelled
    // lines, If every step lands first time (the least it can cost, one
    // lucky pass down the route) and On average, to finish, each line's label (a row
    // label, with a colon) on a line of its own above its total, the total
    // never wrapping, the short orb names by the column's own width. Both
    // lines always in amounts. No trailing basis and no Breakdown there.
    // `scripts/cost-line.mjs` measures these totals in Edge too.
    const view = fixtureView('cost-better-route');
    const p = view.craft.guiding!.proposal!;
    const data = [p.current, ...p.alternatives];
    expect(data.every((c) => c.cost !== undefined && c.cost.amounts.some((a) => a.amount !== null))).toBe(true);
    // Every column has a step that can miss, the certain alternative too:
    // the least is below the average to finish in each.
    const exalted = (line: { amounts: { amount: string | null }[] }) => Number(line.amounts[0].amount);
    for (const c of data) {
      expect([c.least?.words, c.to_finish?.words]).toEqual([null, null]);
      expect(exalted(c.least!)).toBeLessThan(exalted(c.to_finish!));
    }
    const { root } = await render(view);
    const columns = [...root.querySelectorAll('.proposal .proposal-column')];
    expect(columns).toHaveLength(data.length);
    for (const [i, column] of columns.entries()) {
      const lines = [data[i].least!, data[i].to_finish!];
      expect(lines.map((l) => l.label)).toEqual(['If every step lands first time', 'On average, to finish']);
      const where = `column ${i}`;
      const line = column.querySelector('.column-cost .cost-line')!;
      const block = text(line);
      const words = lines.flatMap((c) => c.text.split(' '));
      expect(inOrder(block, ['Cost', ...words]), `${where}: "${block}" reads "${lines.map((c) => c.text).join(' / ')}"`).toBe(true);
      expect(line.querySelector('.basis'), where).toBeNull();
      const label = line.querySelector('.label')!;
      expect(text(label), where).toBe('Cost');
      expect(getComputedStyle(label).display, where).toBe('block');
      const entries = [...line.querySelectorAll('.cost-entry')];
      expect(entries.length, where).toBe(2);
      for (const [k, cost] of lines.entries()) {
        const entry = entries[k];
        // The label in the row labels' style, with its colon, first.
        const head = entry.querySelector('.entry-label')!;
        expect(head.classList.contains('label') && head.classList.contains('caps'), where).toBe(true);
        expect(text(head), where).toBe(`${cost.label}:`);
        expect(entry.firstElementChild, where).toBe(head);
        expect(getComputedStyle(head).display, where).toBe('block');
        expect(text(entry), where).toBe(cost.text);
        const total = entry.querySelector('.cost-total');
        if (cost.words !== null) {
          expect(total, where).toBeNull();
          expect(text(entry.querySelector('.cost-words')), where).toBe(cost.words);
          continue;
        }
        expect(total, where).not.toBeNull();
        expect(text(total), where).toBe(cost.text.slice(`${cost.label}: `.length));
        expect(text(total!.querySelector('.qualifier')), where).toBe(cost.at_least ? 'at least' : 'about');
        expect(getComputedStyle(total!).display, where).toBe('block');
        expect(getComputedStyle(total!).whiteSpace, where).toBe('nowrap');
        expect(total!.querySelectorAll('.amount').length, where).toBe(3);
        for (const unit of total!.querySelectorAll('.unit')) {
          const [first, ...rest] = text(unit).split(' ');
          expect(['Exalted', 'Chaos', 'Divine'], where).toContain(first);
          expect(text(unit.querySelector('.unit-rest')), where).toBe(rest.join(' '));
        }
      }
      // No Breakdown in a column: the note says what is left out.
      expect(column.querySelector('.cost-breakdown'), where).toBeNull();
      expect(texts(column, 'summary'), where).not.toContain('Breakdown');
    }

    // The short names switch by the column cost's own width, at the same
    // width as the route's Cost block.
    const source = new TextDecoder().decode(await readBytes('./craft/BetterRoute.svelte'));
    const style = source.slice(source.indexOf('<style>'));
    expect(style).toMatch(/\.column-cost\s*\{[^}]*container:\s*column-cost\s*\/\s*inline-size;/);
    const rule = style.match(/@container column-cost \(width < (\d+)px\) or \(width < ([\d.]+)em\)\s*\{\s*\.unit-rest\s*\{([^}]*)\}/);
    expect(rule, 'the container query that shortens the names').not.toBeNull();
    const route = new TextDecoder()
      .decode(await readBytes('./craft/RoutePreview.svelte'))
      .match(/@container cost \(width < (\d+)px\) or \(width < ([\d.]+)em\)/);
    expect(rule![1]).toBe(route![1]);
    expect(rule![2]).toBe(route![2]);
    for (const declaration of ['position: absolute', 'top: 0', 'left: 0', 'width: 1px', 'height: 1px', 'overflow: hidden', 'clip: rect(0 0 0 0)']) {
      expect(rule![3]).toContain(declaration);
    }

    // Negative control: with the cost off (`craft-better-route`) the columns
    // draw no amount at all, only the Cost row saying it is off; with it on
    // no column says that.
    const off = await render(fixtureView('craft-better-route'));
    const offColumns = off.root.querySelectorAll('.proposal-column');
    expect(offColumns.length).toBeGreaterThan(1);
    const inProposal = COST_PARTS.split(', ').map((part) => `.proposal ${part}`).join(', ');
    expect(off.root.querySelectorAll(inProposal)).toHaveLength(0);
    expect(off.root.querySelectorAll('.proposal .column-cost .cost-off')).toHaveLength(offColumns.length);
    expect(text(off.root.querySelector('.proposal'))).not.toMatch(COST_WORDS);
    expect(root.querySelectorAll('.proposal .cost-off')).toHaveLength(0);
    expect(p.cost_off).toBeUndefined();
  });

  it('proposal_destructive_step_shows_its_chance_and_both_costs', async () => {
    // `cost-better-route-destructive`: finishing the route still needs a
    // Fracturing Orb that can fracture a non-target leaving the targets no
    // room, so that column's Chance row is Rust's percent, never "always
    // finishes", and the least it can cost is below its average to finish.
    const view = fixtureView('cost-better-route-destructive');
    const p = view.craft.guiding!.proposal!;
    expect(p.current.chance_words).toBe(p.current.chance);
    expect(p.current.chance_words).toMatch(/^~\d+%$/);
    const { root } = await render(view);
    const column = root.querySelector('.proposal .proposal-column')!;
    expect(text(column.querySelector('.column-chance .line'))).toBe(p.current.chance);
    expect(text(column.querySelector('.column-chance'))).not.toContain('always finishes');
    const totals = [...column.querySelectorAll('.cost-entry .cost-total')].map((t) => text(t));
    expect(totals).toEqual([p.current.least!.text, p.current.to_finish!.text].map((t) => t.slice(t.indexOf(': ') + 2)));
    expect(totals[0]).not.toBe(totals[1]);
    const exalted = (line: { amounts: { amount: string | null }[] }) => Number(line.amounts[0].amount);
    expect(exalted(p.current.least!)).toBeLessThan(exalted(p.current.to_finish!));
  });
});
