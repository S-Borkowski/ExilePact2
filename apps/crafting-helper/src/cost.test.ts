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

/** Every element the cost adds, by class. */
const COST_PARTS = '.cost, .cost-line, .cost-thin, .prices-line, .base-price, .step-cost';
/**
 * Words only the cost's lines and labels carry ("per finished item" alone is
 * not one: the recommendation by uses says it).
 */
const COST_WORDS = /Base price|No prices:|Prices:|Exalted Orbs (?:per|on average)|Thinly traded/;

describe('the average cost', () => {
  // Measured at most 3302 ms with the suite run alone (2026-12-18); the final
  // gate, running other checks beside the suite, timed tests of this kind out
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
  }, 60_000);

  it('cost_line_stamp_and_step_costs_follow_the_average_uses', async () => {
    const view = fixtureView('cost-priced');
    const route = view.craft.planning!.preview!.route!;
    const cost = route.cost!;
    expect(cost.text).toMatch(/^about \d+ Exalted Orbs per attempt \(/);
    const { root } = await render(view);
    const part = root.querySelector('.route')!;

    // Under the average uses, before the targets: labelled "Cost", Rust's
    // line, the thin mark, then the stamp of where the prices are from.
    const block = part.querySelector('.cost')!;
    const children = [...part.children].map((el) => el.className.split(' ')[0]);
    expect(children.indexOf('average-uses')).toBe(children.indexOf('cost') - 1);
    expect(text(block.querySelector('.cost-line .label'))).toBe('Cost');
    expect(text(block.querySelector('.cost-line .line'))).toBe(cost.text);
    expect(block.querySelector('.cost-line')!.getAttribute('data-complete')).toBe('true');
    expect(text(block.querySelector('.cost-thin'))).toBe('Thinly traded in the hour: Perfect Chaos Orb (4 traded).');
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
    expect(cost.text).toMatch(/^about \d+ Exalted Orbs per attempt; about \d+ Exalted Orbs per finished item with the base at 5 Exalted Orbs \(/);
    const { root, bridge } = await render(view);
    expect(text(root.querySelector('.route .cost-line .line'))).toBe(cost.text);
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
    expect(text(root.querySelector('.route .cost-line .line'))).toContain('per finished item, the base not counted');
    setValue(field, '');
    expect(bridge.calls).toHaveLength(2);
  });

  it('partial_total_names_what_it_leaves_out', async () => {
    const view = fixtureView('cost-partial');
    const route = view.craft.planning!.preview!.route!;
    const { root } = await render(view);
    const line = root.querySelector('.route .cost-line')!;
    expect(line.getAttribute('data-complete')).toBe('false');
    expect(text(line.querySelector('.line'))).toBe(
      'about 13 Exalted Orbs, not counting 1.1 Omen of Abyssal Echoes (no price) and everything from step 4 (odds unknown)',
    );
    // With the chance unknown there is no average uses line: the cost
    // follows the chance.
    const children = [...root.querySelector('.route')!.children].map((el) => el.className.split(' ')[0]);
    expect(children).not.toContain('average-uses');
    expect(children.indexOf('chance')).toBe(children.indexOf('cost') - 1);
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
});
