// The main window (`index.html`): every view fixture renders, a grab shows
// its raw text and line count, a paste becomes `grab_text` (and a paste into
// a field does not), the Settings button names an update, the Tauri bridge
// subscribes before it asks, and the preview reads its fixture from the
// query. Then the craft window (`ui-design.md` § "Craft window"): each
// `craft-*` fixture renders its mode, every control sends its command with
// the whole list, the page's own filters send nothing, and no page holds an
// outside address.

import { afterEach, describe, expect, it, vi } from 'vitest';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { emit } from '@tauri-apps/api/event';
import {
  DEFAULT_PREVIEW_VIEW,
  VIEW_EVENT,
  previewBridge,
  previewViewName,
  tauriBridge,
  untilManaged,
} from './bridge';
import type { View } from './ipc';
import {
  CATALOGUE,
  COST_FIXTURE_NAMES,
  CRAFT_FIXTURE_NAMES,
  FIXTURE_NAMES,
  type Rendered,
  button,
  choose,
  click,
  fakeBridge,
  fixtureView,
  paste,
  renderComponent,
  renderView,
  setValue,
  text,
} from './test-support';
import App from './App.svelte';
import { OUTCOME_LABELS } from './craft/words';
import Overlay from './overlay/Overlay.svelte';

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

/** Tauri's rejection for a command whose `State` is not managed yet, word for word as the release exe logged it. */
const notManaged = (cmd: string): string =>
  `state not managed for field \`app\` on command \`${cmd}\`. You must call \`.manage()\` before using this command`;

/**
 * Mocks the shell as it answers before `.manage()`: each command in
 * `answers` rejects twice with Tauri's own message, then answers; the rest
 * answer nothing. Returns every command asked, in order.
 */
function notManagedTwice(answers: Record<string, () => unknown>): string[] {
  const asked: string[] = [];
  mockIPC(
    (cmd) => {
      asked.push(cmd);
      const answer = answers[cmd];
      if (!answer) return undefined;
      if (asked.filter((c) => c === cmd).length <= 2) throw notManaged(cmd);
      return answer();
    },
    { shouldMockEvents: true },
  );
  return asked;
}

describe('the main window', () => {
  // Measured at most 3697 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, this test timed out at
  // vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('placeholder_shows_raw_text_and_line_count', { timeout: 20_000 }, async () => {
    // No grab: how to grab, with the current hotkey, and no text block.
    const empty = fixtureView('empty');
    const { root, bridge } = await render(empty);
    expect(root.querySelector('.app')?.getAttribute('data-state')).toBe('empty');
    expect(text(root.querySelector('h1'))).toBe('Crafting Helper');
    expect(text(root.querySelector('h2'))).toBe('Last grabbed item');
    expect(root.querySelector('pre')).toBeNull();
    const howto = text(root.querySelector('.howto'));
    expect(howto).toContain('Ctrl+Alt+C');
    expect(howto).toContain('Ctrl+V');
    expect(text(root.querySelector('kbd.hotkey'))).toBe('Ctrl+Alt+X');
    expect(text(root.querySelector('[role="status"]'))).toBe('');

    // A grab: its line count, where it came from, the raw text exactly as sent.
    const grabbed = fixtureView('grabbed-item');
    bridge.pushView(grabbed);
    expect(root.querySelector('.app')?.getAttribute('data-state')).toBe('grabbed');
    expect(root.querySelector('.howto')).toBeNull();
    expect(text(root.querySelector('.count'))).toBe('10 lines');
    expect(text(root.querySelector('.source'))).toBe('from the hotkey');
    const raw = root.querySelector('pre.raw')!;
    expect(raw.textContent).toBe(grabbed.grab!.text);
    expect(raw.textContent!.split('\n')).toHaveLength(grabbed.grab!.line_count);
    expect(text(root.querySelector('[role="status"]'))).toBe('Grabbed an item: 10 lines.');
    expect(root.querySelector('.status')?.getAttribute('data-kind')).toBe('info');

    // A paste that is not an item: shown all the same, with its error marked "!".
    const notItem = fixtureView('grabbed-not-item');
    bridge.pushView(notItem);
    expect(text(root.querySelector('.count'))).toBe('3 lines');
    expect(text(root.querySelector('.source'))).toBe('from a paste');
    expect(root.querySelector('pre.raw')!.textContent).toBe('a shopping list\nmilk\neggs');
    const status = root.querySelector('[role="status"]')!;
    expect(status.getAttribute('aria-live')).toBe('polite');
    expect(text(status)).toBe(`!${notItem.status!.text}`);
    expect(status.querySelector('.mark')?.getAttribute('aria-hidden')).toBe('true');

    // One line is "1 line".
    bridge.pushView({ ...notItem, grab: { ...notItem.grab!, text: 'milk', line_count: 1 } });
    expect(text(root.querySelector('.count'))).toBe('1 line');

    // A refused grab keeps the last one and says why; a taken hotkey says so with no grab.
    const refused = await render(fixtureView('grab-refused'));
    expect(refused.root.querySelector('pre.raw')!.textContent).toBe(fixtureView('grab-refused').grab!.text);
    expect(text(refused.root.querySelector('[role="status"]'))).toBe('!Not grabbed: the clipboard is empty.');
    const taken = await render(fixtureView('hotkey-taken'));
    expect(taken.root.querySelector('pre')).toBeNull();
    expect(text(taken.root.querySelector('[role="status"]'))).toContain('taken by another program');

    // Every fixture renders, and none sends a command on its own.
    for (const name of FIXTURE_NAMES) {
      const r = await render(fixtureView(name));
      expect(r.root.querySelector('.app')?.getAttribute('data-state'), name).toBe(fixtureView(name).grab ? 'grabbed' : 'empty');
      expect(r.bridge.calls, name).toEqual([]);
    }
  });

  it('paste_sends_grab_text', async () => {
    const { root, bridge } = await render(fixtureView('empty'));
    const item = 'Item Class: Gloves\r\nRarity: Rare\r\n';

    // A paste anywhere in the window sends its text, as pasted: the app
    // normalises and validates it.
    const event = paste(root.querySelector('h2')!, item);
    expect(bridge.calls).toEqual([{ name: 'grab_text', args: { text: item } }]);
    expect(event.defaultPrevented).toBe(true);
    paste(document.body, 'second');
    expect(bridge.calls[1]).toEqual({ name: 'grab_text', args: { text: 'second' } });

    // A paste with no text still goes to the app, which refuses it in words.
    paste(document.body, null);
    paste(document.body, '');
    expect(bridge.calls.slice(2)).toEqual([
      { name: 'grab_text', args: { text: '' } },
      { name: 'grab_text', args: { text: '' } },
    ]);

    // Negative controls: a paste into an editable field is the field's.
    bridge.calls.length = 0;
    for (const html of ['<input type="text">', '<textarea></textarea>', '<div contenteditable="true"><span>x</span></div>']) {
      const host = document.createElement('div');
      host.innerHTML = html;
      root.querySelector('.app')!.appendChild(host);
      const field = host.querySelector('span') ?? host.firstElementChild!;
      const e = paste(field, item);
      expect(e.defaultPrevented, html).toBe(false);
      host.remove();
    }
    expect(bridge.calls).toEqual([]);

    // Nothing reads the clipboard but the paste event: no paste, no command.
    const readText = vi.fn();
    Object.defineProperty(navigator, 'clipboard', { value: { readText }, configurable: true });
    const fresh = await render(fixtureView('grabbed-item'));
    click(button(fresh.root, 'Settings'));
    window.dispatchEvent(new Event('focus'));
    expect(fresh.bridge.calls).toEqual([{ name: 'open_settings', args: {} }]);
    expect(readText).not.toHaveBeenCalled();
    delete (navigator as unknown as Record<string, unknown>).clipboard;

    // Once unmounted, the window no longer listens.
    const gone = await renderView(fixtureView('empty'));
    gone.destroy();
    paste(document.body, item);
    expect(gone.bridge.calls).toEqual([]);
  });

  it('settings_button_names_an_update', async () => {
    const { root, bridge } = await render(fixtureView('empty'));
    const settings = button(root, 'Settings')!;
    expect(settings.getAttribute('aria-label')).toBeNull();
    expect(root.querySelector('.update-mark')).toBeNull();
    click(settings);
    expect(bridge.calls).toEqual([{ name: 'open_settings', args: {} }]);

    bridge.pushView({ ...fixtureView('empty'), update_available: '1.3.0' });
    expect(text(root.querySelector('.update-mark'))).toBe('Update 1.3.0');
    expect(root.querySelector('button.settings')?.getAttribute('aria-label')).toBe('Settings, update 1.3.0 available');
  });

  it('tauri_bridge_subscribes_then_asks', async () => {
    const asked: string[] = [];
    mockIPC(
      (cmd, payload) => {
        asked.push(cmd);
        if (cmd === 'get_view') return fixtureView('empty');
        if (cmd === 'grab_text') {
          expect(payload).toEqual({ text: 'Item Class: Rings' });
          return fixtureView('grabbed-not-item');
        }
        return undefined;
      },
      { shouldMockEvents: true },
    );
    const views: View[] = [];
    const bridge = tauriBridge();
    const off = await bridge.start((v) => views.push(v));
    expect(asked).toContain('get_view');
    expect(views.map((v) => v.grab)).toEqual([null]);

    // A view the shell pushes on `ch:view` is delivered ...
    expect(VIEW_EVENT).toBe('ch:view');
    await emit(VIEW_EVENT, fixtureView('grabbed-item'));
    expect(views).toHaveLength(2);

    // ... and a command's own answer is not (the event carries the change).
    await bridge.command('grab_text', { text: 'Item Class: Rings' });
    expect(asked).toContain('grab_text');
    expect(views).toHaveLength(2);

    off();
    await emit(VIEW_EVENT, fixtureView('overlay-active'));
    expect(views).toHaveLength(2);
  });

  it('bridge_retries_until_the_app_state_is_ready', async () => {
    // The windows load while the shell's setup still runs: until the app's
    // state is managed, Tauri rejects every command with this message.
    const asked = notManagedTwice({ get_view: () => fixtureView('empty'), get_catalogue: () => CATALOGUE });
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {});
    const r = await renderComponent(App, { bridge: tauriBridge() }, (root) => text(root).includes('Nothing grabbed yet'));
    mounted.push(r);
    expect(r.root.querySelector('.app')?.getAttribute('data-state')).toBe('empty');
    expect(text(r.root)).toContain('Nothing grabbed yet');
    expect(asked.filter((c) => c === 'get_view')).toHaveLength(3);
    expect(errors).not.toHaveBeenCalled();
  });

  it('catalogue_retries_until_the_app_state_is_ready', async () => {
    const asked = notManagedTwice({ get_catalogue: () => CATALOGUE });
    expect(await tauriBridge().catalogue()).toEqual(CATALOGUE);
    expect(asked.filter((c) => c === 'get_catalogue')).toHaveLength(3);
  });

  it('overlay_bridge_retries_until_the_app_state_is_ready', async () => {
    const asked = notManagedTwice({ get_view: () => fixtureView('overlay-active') });
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {});
    const r = await renderComponent(
      Overlay,
      { bridge: tauriBridge() },
      (root) => root.querySelector('.overlay')?.getAttribute('data-visible') === 'true',
    );
    mounted.push(r);
    expect(r.root.querySelector('.overlay')?.getAttribute('data-visible')).toBe('true');
    expect(asked.filter((c) => c === 'get_view')).toHaveLength(3);
    expect(errors).not.toHaveBeenCalled();
  });

  it('bridge_does_not_retry_any_other_error', async () => {
    const asked: string[] = [];
    mockIPC(
      (cmd) => {
        asked.push(cmd);
        throw 'the view could not be built';
      },
      { shouldMockEvents: true },
    );
    await expect(tauriBridge().start(() => {})).rejects.toBe('the view could not be built');
    await expect(tauriBridge().catalogue()).rejects.toBe('the view could not be built');
    expect(asked).toEqual(['get_view', 'get_catalogue']);
  });

  it('bridge_gives_up_on_an_app_state_that_never_comes', async () => {
    let tries = 0;
    const call = async () => {
      tries++;
      throw notManaged('get_view');
    };
    await expect(untilManaged(call, { every: 5, giveUpAfter: 30 })).rejects.toBe(notManaged('get_view'));
    expect(tries).toBeGreaterThan(1);
  });

  it('preview_reads_the_state_from_the_query', async () => {
    expect(previewViewName('')).toBe(DEFAULT_PREVIEW_VIEW);
    expect(previewViewName('?state=hotkey-taken')).toBe('hotkey-taken');
    expect(previewViewName('?state=sideways')).toBe(DEFAULT_PREVIEW_VIEW);
    expect(previewViewName('?state=sideways', 'overlay-active')).toBe('overlay-active');
    for (const name of FIXTURE_NAMES) expect(previewViewName(`?state=${name}`)).toBe(name);

    vi.spyOn(console, 'info').mockImplementation(() => {});
    const bridge = previewBridge('?state=grabbed-not-item');
    const r = await renderComponent(App, { bridge }, (root) => root.querySelector('.app[data-state]') !== null);
    mounted.push(r);
    expect(text(r.root.querySelector('.count'))).toBe('3 lines');
    // A paste in the preview is logged, not acted on: the view stays the fixture's.
    paste(document.body, 'anything');
    expect(bridge.calls).toEqual([{ name: 'grab_text', args: { text: 'anything' } }]);
    expect(text(r.root.querySelector('.count'))).toBe('3 lines');
  });
});

/** The text of each element `selector` finds under `root`. */
const texts = (root: Element, selector: string): string[] => [...root.querySelectorAll(selector)].map((el) => text(el));
/** The checkbox whose label's name reads `name` (the label's text before any tag or hint). */
const checkbox = (root: Element, name: string): HTMLInputElement | undefined =>
  [...root.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].find(
    (box) => text(box.closest('label')?.querySelector('.name')) === name,
  );
/** The element whose `aria-label` is `name`. */
const labelled = <E extends Element = HTMLElement>(root: Element, name: string): E | null =>
  root.querySelector<E>(`[aria-label="${name}"]`);
/** Lets a focus move or a `toggle` event that waits a task happen. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

/** Mounts the main window on the preview bridge, opened on the fixture `name` as `?state=` opens it. */
async function renderPreview(name: string) {
  vi.spyOn(console, 'info').mockImplementation(() => {});
  const bridge = previewBridge(`?state=${name}`);
  const r = await renderComponent(App, { bridge }, (root) => root.querySelector('.app[data-state]') !== null);
  mounted.push(r);
  return { ...r, bridge };
}

/** The fixtures in mode guiding. */
const GUIDING_FIXTURES = FIXTURE_NAMES.filter((name) => fixtureView(name).craft.mode === 'guiding');

/**
 * Every blueprint name a fixture's view carries: the guide's and the
 * overlay's, the previewed route's, the other routes' and the rejected
 * ones'. Rust keeps them for its own lines; the pages draw none.
 */
const BLUEPRINT_NAMES = [
  ...new Set(
    FIXTURE_NAMES.flatMap((name) => {
      const view = fixtureView(name);
      const preview = view.craft.planning?.preview ?? null;
      return [
        view.craft.guiding?.route_name,
        view.overlay.guide?.route_name,
        preview?.route?.name,
        ...(preview?.routes ?? []).map((choice) => choice.name),
        ...(preview?.other_routes ?? []).map((other) => other.name),
        ...(preview?.rejected ?? []).map((line) => line.name),
      ].filter((n): n is string => typeof n === 'string' && n !== '');
    }),
  ),
];

/** How many times an outcome's word (hit, miss, unexpected) is said in `line`. */
const outcomeWords = (line: string): number => line.match(/\b(hit|miss|unexpected)\b/gi)?.length ?? 0;

describe('the craft window', () => {
  // Measured at most 2457 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, tests of this kind timed out
  // at vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('renders_every_craft_fixture', { timeout: 15_000 }, async () => {
    // Every fixture renders its mode, with the mode's first heading marked
    // (the trade panel's own while it is open in the craft area's place),
    // the header's three buttons, and sends nothing on its own.
    const headings: Record<string, string> = {};
    for (const name of FIXTURE_NAMES) {
      const view = fixtureView(name);
      const r = await render(view);
      expect(r.root.querySelector('.app')!.getAttribute('data-mode'), name).toBe(view.craft.mode);
      expect(r.root.querySelectorAll('[data-mode-heading]'), name).toHaveLength(1);
      headings[name] = text(r.root.querySelector(view.trade.selection.open ? '.trade [data-mode-heading]' : '.craft [data-mode-heading]'));
      expect(r.bridge.calls, name).toEqual([]);
      expect(button(r.root, 'Find a base on trade'), name).toBeDefined();
      expect(button(r.root, 'Explore more crafting on Craft of Exile'), name).toBeDefined();
      expect(r.root.querySelector('button.settings'), name).not.toBeNull();
    }
    expect(headings).toEqual({
      empty: 'Last grabbed item',
      'grabbed-item': "Can't plan this item",
      'grabbed-not-item': "Can't plan this item",
      'grab-refused': "Can't plan this item",
      'hotkey-taken': 'Last grabbed item',
      'overlay-active': 'Doom Loop',
      'overlay-not-in-front': 'Doom Loop',
      'prices-asking': 'Last grabbed item',
      'prices-ready': 'Last grabbed item',
      'prices-none': 'Last grabbed item',
      'craft-prefilled': 'Doom Loop',
      'craft-planning': 'Doom Loop',
      'craft-fallback': 'Doom Loop',
      'craft-no-route': 'Doom Loop',
      'craft-relaxation': 'Heavy Belt',
      'craft-blocker': 'Heavy Belt',
      'craft-essence-swap': 'Doom Loop',
      'craft-reroll-fractured': 'Doom Loop',
      'craft-reroll-choice': 'Cord Snare',
      'craft-reroll-split': 'Doom Loop',
      'craft-swap-refused': 'Doom Loop',
      'craft-close-side': 'Cord Snare',
      'craft-last-desecration': 'Cord Snare',
      'craft-side-full': 'Cord Snare',
      'craft-refused': "Can't plan this item",
      'craft-guiding': 'Doom Loop',
      'craft-miss': 'Doom Loop',
      'craft-miss-clean': 'Cord Snare',
      'craft-replan': 'Doom Loop',
      'craft-done': 'Doom Loop',
      'craft-watching': 'Doom Loop',
      'craft-screen-hit': 'Doom Loop',
      'craft-screen-unexpected': 'Doom Loop',
      'craft-watch-off': 'Doom Loop',
      'craft-watch-unavailable': 'Doom Loop',
      'craft-flexible': 'Doom Loop',
      'craft-side-recovery': 'Doom Loop',
      'craft-essence-target': 'Ghoul Ruin',
      'craft-better-route': 'Grim Flight',
      'craft-mark-offer': 'Doom Loop',
      'craft-mark-step': 'Doom Loop',
      'craft-forge': 'Doom Loop',
      'craft-last-resort-offer': 'Doom Loop',
      'craft-last-resort-step': 'Doom Loop',
      'craft-forge-awaited': 'Doom Loop',
      'craft-bloodforged-target': 'Doom Loop',
      'craft-imaginary': 'Sapphire Ring',
      'craft-imaginary-targets': 'Sapphire Ring',
      'grab-unknown-mark': "Can't plan this item",
      'trade-empty': 'Find a base on trade',
      'trade-picking': 'Find a base on trade',
      'trade-one-side': 'Find a base on trade',
      'trade-default-weight': 'Find a base on trade',
      'trade-refused': 'Find a base on trade',
      'trade-floor': 'Find a base on trade',
      'trade-fractured': 'Find a base on trade',
      'trade-from-craft': 'Find a base on trade',
      'trade-craft-start': 'Find a base on trade',
      'trade-several-bases': 'Find a base on trade',
      'trade-any-base': 'Find a base on trade',
      'trade-any-none-fits': 'Find a base on trade',
      'cost-priced': 'Doom Loop',
      'cost-compared': 'Cord Snare',
      'cost-base-price': 'Cord Snare',
      'cost-partial': 'Heavy Belt',
      'cost-no-trades': 'Cord Snare',
      'cost-old-league': 'Cord Snare',
      'cost-fractured-base': 'Cord Snare',
      'cost-better-route': 'Grim Flight',
      'cost-better-route-fracture': 'Storm Trail',
      'cost-better-route-destructive': 'Storm Trail',
    });

    // Refused: the reason as sent, how to grab another, the grabbed text open.
    const refusedView = fixtureView('craft-refused');
    const refused = await render(refusedView);
    expect(text(refused.root.querySelector('.refusal'))).toBe('the item is corrupted');
    // A mark in a wording the helper does not know (`grab-unknown-mark`,
    // 1.0.5): Rust's whole reason, the line quoted and where to report it,
    // over the grabbed text it stands in.
    const unknown = fixtureView('grab-unknown-mark');
    const mark = await render(unknown);
    const said = text(mark.root.querySelector('.refusal'));
    expect(said).toBe(unknown.craft.refusal);
    expect(said).toMatch(/`Grand Forgemark — Unscalable Value`.+Nothing is planned on this item.+report that line/);
    expect(mark.root.querySelector<HTMLDetailsElement>('details.grabbed-text')!.open).toBe(true);
    expect(text(refused.root.querySelector('.grab-again p'))).toBe('Grab another item:');
    expect(texts(refused.root, '.grab-again li')).toEqual([
      'In the game, hover the item and press Ctrl+Alt+C.',
      `Press ${refusedView.hotkey}, or press Ctrl+V in this window.`,
    ]);
    const shown = refused.root.querySelector<HTMLDetailsElement>('details.grabbed-text')!;
    expect(shown.open).toBe(true);
    expect(text(shown.querySelector('summary'))).toBe('Grabbed text');
    expect(text(shown.querySelector('.grab-meta'))).toBe('18 lines, from a paste');
    expect(shown.querySelector('pre.raw')!.textContent).toBe(refusedView.grab!.text);
    expect(shown.querySelector('pre.raw')!.getAttribute('tabindex')).toBe('0');

    // Planning: the item, its modifiers by side with tier and tags, the
    // targets chosen, the choices grouped, the route and the Start bar.
    const planningView = fixtureView('craft-planning');
    const p = planningView.craft.planning!;
    const { root } = await render(planningView);
    const item = root.querySelector('.item-panel')!;
    expect(text(item.querySelector('.facts'))).toBe('Rare · Amethyst Ring · Rings · item level 76');
    for (const [side, label] of [
      ['prefix', 'Prefixes'],
      ['suffix', 'Suffixes'],
    ] as const) {
      const ofSide = p.item.modifiers.filter((m) => m.side === side);
      const list = item.querySelector(`ul.mods[data-side="${side}"]`);
      if (ofSide.length === 0) {
        expect(list, side).toBeNull();
        continue;
      }
      expect(text(item.querySelector(`#${list!.getAttribute('aria-labelledby')}`)), side).toBe(label);
      expect([...list!.querySelectorAll('li')].map((li) => texts(li, '.line')), side).toEqual(ofSide.map((m) => m.lines));
      expect(texts(list!, 'li .tier'), side).toEqual(ofSide.map((m) => (m.tier === null ? '—' : `T${m.tier}`)));
    }
    const closedText = item.querySelector<HTMLDetailsElement>('details.grabbed-text')!;
    expect(closedText.open).toBe(false);
    expect(closedText.querySelector('pre.raw')!.textContent).toBe(planningView.grab!.text);

    const targets = root.querySelector('.targets')!;
    expect(texts(targets, '.chosen li .target-text')).toEqual(p.targets.map((t) => t.text));
    expect(texts(targets, 'fieldset.choices > legend')).toEqual([
      'Prefixes · 0 chosen',
      'Suffixes · 3 chosen',
      'Desecrated · 0 chosen',
      'Added only by an essence or alloy · 0 chosen',
      'Bloodforged · 0 chosen',
    ]);
    expect(targets.querySelectorAll('fieldset.choices[data-group="prefixes"] input[type="checkbox"]')).toHaveLength(
      p.choices.prefixes.length,
    );
    const fire = checkbox(targets, '+#% to Fire Resistance')!;
    expect(fire.checked).toBe(true);
    expect(text(fire.closest('label')!.querySelector('.best'))).toBe('best T2');
    // A chosen target's floor select carries Rust's labels, the chosen floor selected.
    const floor = labelled<HTMLSelectElement>(targets.querySelector('.chosen')!, 'Floor for +#% to Fire Resistance')!;
    const fireChoice = p.choices.suffixes.find((c) => c.mod_id === 'suffix-to-fire-resistance')!;
    expect([...floor.options].map((o) => o.textContent)).toEqual(fireChoice.floors.map((f) => f.label));
    expect(floor.selectedOptions[0].textContent).toBe('At least T3');
    expect(labelled(targets, 'Remove +#% to Fire Resistance')?.tagName).toBe('BUTTON');

    const route = root.querySelector('.route')!;
    const previewed = p.preview!.route!;
    expect(text(route.querySelector('h2'))).toBe('Route');
    expect(route.querySelector('.route-name')).toBeNull();
    expect(text(route.querySelector('.route-source'))).toBe(previewed.source);
    expect(route.querySelector('.route-notes')).toBeNull();
    const routeSelect = labelled<HTMLSelectElement>(route, 'Route')!;
    expect([...routeSelect.options].map((o) => o.textContent)).toEqual(p.preview!.routes.map((r) => `Route ${r.number} · ${r.chance}`));
    expect(p.preview!.routes.map((r) => r.number)).toEqual([1, 2, 3, 4, 5, 6]);
    expect(texts(route, 'ol.steps > li .instruction')).toEqual(previewed.steps.map((s) => s.instruction));
    expect(texts(route, 'ol.steps > li .uses')).toEqual(previewed.steps.map((s) => `Uses ${s.uses.join(', ')}`));
    expect(route.querySelector('.fallback')).toBeNull();
    const blocked = root.querySelector<HTMLDetailsElement>('details.blocked')!;
    expect(text(blocked.querySelector('summary'))).toBe('Blocked for this craft: 0');
    expect(blocked.open).toBe(false);
    const start = button(root, 'Start crafting')!;
    expect(start.disabled).toBe(false);
    expect(start.classList.contains('primary')).toBe(true);
    expect(root.querySelector('.start-bar .why')).toBeNull();

    // Fallback: the line under its label, the disclosure open, the entry tagged.
    const fallback = await render(fixtureView('craft-fallback'));
    const whittle = fallback.root.querySelectorAll('ol.steps > li')[1];
    expect(text(whittle.querySelector('.fallback .label'))).toBe('Fallback');
    expect(text(whittle.querySelector('.fallback .line'))).toBe('Perfect Exalted Orb instead of Chaos Orb: Omen of Whittling blocked');
    const fbBlocked = fallback.root.querySelector<HTMLDetailsElement>('details.blocked')!;
    expect(fbBlocked.open).toBe(true);
    expect(text(fbBlocked.querySelector('summary'))).toBe('Blocked for this craft: 1');
    expect(text(fbBlocked.querySelector('.help'))).toBe('Changes here apply to this craft only; Settings keeps your usual list.');
    const omen = checkbox(fbBlocked, 'Omen of Whittling')!;
    expect(omen.checked).toBe(true);
    expect(text(omen.closest('label')!.querySelector('.tag'))).toBe('this craft');

    // No route: one line per rejection in Rust's order; Start disabled and why.
    const noRouteView = fixtureView('craft-no-route');
    const noRoute = await render(noRouteView);
    expect(text(noRoute.root.querySelector('.no-route'))).toBe('No route reaches these targets.');
    expect(texts(noRoute.root, 'ul.rejected li')).toEqual(
      noRouteView.craft.planning!.preview!.rejected.map((r) => r.reason),
    );
    expect(noRoute.root.querySelector<HTMLDetailsElement>('details.blocked')!.open).toBe(true);
    expect(button(noRoute.root, 'Start crafting')!.disabled).toBe(true);
    expect(text(noRoute.root.querySelector('.start-bar .why'))).toBe('No route to start.');

    // No target: no preview, and the empty prompts say so.
    const bare = fixtureView('craft-planning');
    bare.craft.planning = { ...bare.craft.planning!, targets: [], preview: null, can_accept: false };
    const none = await render(bare);
    expect(text(none.root.querySelector('.route .no-target'))).toBe('Pick a target to see a route.');
    expect(none.root.querySelector('ol.steps')).toBeNull();
    expect(text(none.root.querySelector('.chosen-empty'))).toBe('Pick the modifiers you want from the list below.');
    expect(button(none.root, 'Clear targets')!.disabled).toBe(true);
    expect(text(none.root.querySelector('.start-bar .why'))).toBe('Pick a target first.');

    // No explicit modifier, and a modifier with no tier, said in words.
    const plain = fixtureView('craft-planning');
    plain.craft.planning!.item.modifiers = [];
    const empty = await render(plain);
    expect(text(empty.root.querySelector('.item-panel .no-mods'))).toBe('No explicit modifiers.');
    const tagged = fixtureView('craft-planning');
    const mod0 = tagged.craft.planning!.item.modifiers[0];
    tagged.craft.planning!.item.modifiers[0] = { ...mod0, tier: null, fractured: true, meets_target: true };
    const tags = await render(tagged);
    const first = tags.root.querySelector('ul.mods li')!;
    expect(text(first.querySelector('.tier'))).toBe('—');
    expect(first.querySelector('.tier')!.getAttribute('aria-label')).toBe('no tier');
    expect(texts(first, '.tag')).toEqual(['fractured', 'target']);
  });

  it('planning_shows_the_items_own_mods_ticked', async () => {
    // Right after a grab (`craft-prefilled`): the item's own explicit
    // modifiers are the chosen targets, each at the tier it has, ticked in
    // their group and marked met on the item. The page sent nothing for it:
    // the list is Rust's.
    const view = fixtureView('craft-prefilled');
    const p = view.craft.planning!;
    expect(p.targets.map((t) => [t.text, t.side, t.floor])).toEqual([
      ['+# to maximum Mana', 'prefix', 5],
      ['+# to Strength', 'suffix', 5],
    ]);
    expect(p.item.modifiers.map((m) => [m.side, m.tier, m.meets_target])).toEqual([
      ['prefix', 5, true],
      ['suffix', 5, true],
    ]);
    const { root, bridge } = await render(view);
    const targets = root.querySelector('.targets')!;
    expect(texts(targets, '.chosen li .target-text')).toEqual(['+# to maximum Mana', '+# to Strength']);
    expect(texts(targets, 'fieldset.choices > legend')).toEqual([
      'Prefixes · 1 chosen',
      'Suffixes · 1 chosen',
      'Desecrated · 0 chosen',
      'Added only by an essence or alloy · 0 chosen',
      'Bloodforged · 0 chosen',
    ]);
    for (const name of ['+# to maximum Mana', '+# to Strength']) {
      expect(checkbox(targets, name)!.checked, name).toBe(true);
      const floor = labelled<HTMLSelectElement>(targets.querySelector('.chosen')!, `Floor for ${name}`)!;
      expect(floor.selectedOptions[0].textContent, name).toBe('At least T5');
    }
    for (const li of root.querySelectorAll('.item-panel ul.mods li')) {
      expect(texts(li, '.tag')).toContain('target');
    }
    expect(button(root, 'Clear targets')!.disabled).toBe(false);
    expect(bridge.calls).toEqual([]);

    // Negative control: with the player's own list (resistances), the
    // item's modifiers are neither ticked nor marked as targets.
    const planning = await render(fixtureView('craft-planning'));
    const other = planning.root.querySelector('.targets')!;
    expect(checkbox(other, '+# to maximum Mana')!.checked).toBe(false);
    expect(checkbox(other, '+# to Strength')!.checked).toBe(false);
    for (const li of planning.root.querySelectorAll('.item-panel ul.mods li')) {
      expect(texts(li, '.tag')).not.toContain('target');
    }
  });

  it('a_full_side_greys_its_other_choices_with_the_reason', async () => {
    // `craft-side-full`: Life and Mana on the belt and Armour chosen fill
    // its three prefixes. Every other prefix choice stays listed, greyed,
    // its checkbox disabled, Rust's reason its tooltip and its accessible
    // description; the chosen prefixes and every suffix stay selectable.
    const reason = 'Prefixes full: 2 on the item + 1 chosen = 3 of 3';
    const view = fixtureView('craft-side-full');
    const p = view.craft.planning!;
    const chosenIds = new Set(p.targets.map((t) => t.mod_id));
    const { root, bridge } = await render(view);
    const targets = root.querySelector('.targets')!;
    const prefixes = targets.querySelector('fieldset[data-group="prefixes"]')!;
    expect(prefixes.querySelectorAll('li').length).toBe(p.choices.prefixes.length);
    let greyed = 0;
    for (const choice of [...p.choices.prefixes, ...p.choices.desecrated.filter((c) => c.side === 'prefix')]) {
      const box = checkbox(targets, choice.text)!;
      const li = box.closest('li')!;
      expect(li.hidden, choice.text).toBe(false);
      if (chosenIds.has(choice.mod_id)) {
        expect(box.disabled, choice.text).toBe(false);
        expect(li.classList.contains('disabled'), choice.text).toBe(false);
        expect(li.getAttribute('title'), choice.text).toBeNull();
        continue;
      }
      greyed += 1;
      expect(box.disabled, choice.text).toBe(true);
      expect(li.classList.contains('disabled'), choice.text).toBe(true);
      expect(li.getAttribute('title'), choice.text).toBe(reason);
      const described = box.getAttribute('aria-describedby')!;
      expect(text(root.querySelector(`[id="${described}"]`)), choice.text).toBe(reason);
    }
    expect(greyed).toBeGreaterThan(0);
    for (const choice of [...p.choices.suffixes, ...p.choices.desecrated.filter((c) => c.side === 'suffix')]) {
      const box = checkbox(targets, choice.text)!;
      expect(box.disabled, choice.text).toBe(false);
      expect(box.closest('li')!.getAttribute('title'), choice.text).toBeNull();
      expect(box.hasAttribute('aria-describedby'), choice.text).toBe(false);
    }
    expect(bridge.calls).toEqual([]);

    // Unticking a chosen prefix sends the shorter list; the next view
    // (Rust's) re-enables the side.
    click(checkbox(targets, '+# to Armour'));
    expect(bridge.calls).toEqual([
      {
        name: 'set_targets',
        args: {
          targets: p.targets.filter((t) => t.mod_id !== 'prefix-to-armour').map((t) => ({ mod_id: t.mod_id, floor: t.floor })),
        },
      },
    ]);
    // Negative control: in `craft-prefilled` no side is full.
    const free = await render(fixtureView('craft-prefilled'));
    for (const box of free.root.querySelectorAll<HTMLInputElement>('.targets input[type="checkbox"]')) {
      expect(box.disabled).toBe(false);
    }
  });

  it('the_last_target_is_desecrated_or_the_fallback_says_why', async () => {
    // `craft-last-desecration`: the belt's last target missing (Armour) on
    // a rare with no desecrated modifier: the route's steps are Omen of
    // Sinistral Necromancy then the bone, the desecrated modifier a prefix,
    // then the reveal with Omen of Abyssal Echoes, and no Fallback line.
    // The desecration's odds are unknown, in words; the reveal's are an
    // estimate, naming Craft of Exile 2's weights for the belt prefix tiers
    // poe2db shows only its placeholder for.
    const view = fixtureView('craft-last-desecration');
    const previewed = view.craft.planning!.preview!.route!;
    const { root } = await render(view);
    const steps = [...root.querySelectorAll('.route ol.steps > li')];
    expect(steps).toHaveLength(2);
    const [desecrate, reveal] = steps;
    expect(text(desecrate.querySelector('.instruction'))).toBe(previewed.steps[0].instruction);
    expect(text(desecrate.querySelector('.instruction'))).toMatch(
      /^Use Omen of Sinistral Necromancy, then apply the .*Collarbone; the desecrated modifier will be a prefix, for /,
    );
    expect(text(desecrate.querySelector('.uses'))).toMatch(/^Uses .*Collarbone, Omen of Sinistral Necromancy$/);
    expect(text(reveal.querySelector('.uses'))).toBe('Uses Reveal at the Well of Souls, Omen of Abyssal Echoes');
    // Since 1.0.2 the odds are the short form, the rest in the detail.
    const desecrateOdds = desecrate.querySelector('.odds')!;
    expect(text(desecrateOdds)).toBe('odds unknown');
    expect(text(desecrate.querySelector('.odds-detail .detail'))).not.toContain('no established weights');
    expect(desecrateOdds.getAttribute('data-known')).toBe('false');
    const revealOdds = reveal.querySelector('.odds')!;
    expect(text(revealOdds)).toBe(previewed.steps[1].odds);
    expect(text(revealOdds)).toMatch(/^~\d+%$/);
    const revealDetail = text(reveal.querySelector('.odds-detail .detail'));
    expect(revealDetail).toMatch(/^an estimate: /);
    expect(revealDetail).toContain('tier weights from Craft of Exile 2 read ');
    expect(revealOdds.getAttribute('data-known')).toBe('true');
    expect(root.querySelector('.route .fallback')).toBeNull();

    // `craft-blocker`: every belt suffix has a real weight, so the reveal of
    // one has an estimate that names the not-established facts it rests on.
    const suffix = await render(fixtureView('craft-blocker'));
    const estimatedStep = suffix.root.querySelectorAll('.route ol.steps > li')[2];
    const estimated = estimatedStep.querySelector('.odds')!;
    expect(text(estimated)).toMatch(/^~\d+%$/);
    expect(text(estimatedStep.querySelector('.odds-detail .detail'))).toMatch(
      /^an estimate: .*; rests on the not-established reveal-exclusive-row, /,
    );
    expect(estimated.getAttribute('data-known')).toBe('true');

    // `craft-close-side`: Omen of Sinistral Necromancy blocked, the close
    // and the slam taken in the desecration's place, each saying why under
    // its Fallback label; the blocked-list disclosure open.
    const close = await render(fixtureView('craft-close-side'));
    const closeSteps = [...close.root.querySelectorAll('.route ol.steps > li')];
    expect(closeSteps).toHaveLength(2);
    for (const li of closeSteps) {
      expect(text(li.querySelector('.fallback .label'))).toBe('Fallback');
      const line = text(li.querySelector('.fallback .line'));
      expect(line).toContain('instead of a desecration');
      expect(line).toMatch(/: Omen of Sinistral Necromancy blocked$/);
    }
    expect(text(closeSteps[0].querySelector('.fallback .line'))).toBe(
      'Exalted Orb with Omen of Greater Exaltation and Omen of Dextral Exaltation instead of a desecration: Omen of Sinistral Necromancy blocked',
    );
    expect(close.root.querySelector<HTMLDetailsElement>('details.blocked')!.open).toBe(true);
  });

  it('route_preview_lists_targets_and_the_craft_not_the_notes', async () => {
    // The Route panel says what is targeted and what to do: the chosen
    // targets with their floors (Rust's labels) above the steps, the route's
    // source; never the blueprint's name or notes, which the view no longer
    // carries for the page.
    for (const name of ['craft-planning', 'craft-prefilled', 'craft-fallback']) {
      const view = fixtureView(name);
      const p = view.craft.planning!;
      const previewed = p.preview!.route!;
      expect(Object.keys(previewed).sort(), name).toEqual(['blueprint', 'chance', 'chance_detail', 'chance_words', 'name', 'source', 'steps', 'uses']);
      const { root } = await render(view);
      const route = root.querySelector('.route')!;
      expect(route.querySelector('.route-name'), name).toBeNull();
      expect(text(route.querySelector('.route-source')), name).toBe(previewed.source);
      expect(route.querySelector('.route-notes'), name).toBeNull();

      const list = route.querySelector('ul.route-targets')!;
      expect(text(route.querySelector(`#${list.getAttribute('aria-labelledby')}`)), name).toBe('Targets');
      expect(texts(list, 'li .target-text'), name).toEqual(p.targets.map((t) => t.text));
      const floors = new Map(
        [...p.choices.prefixes, ...p.choices.suffixes, ...p.choices.desecrated].map((c) => [c.mod_id, c.floors]),
      );
      expect(texts(list, 'li .floor'), name).toEqual(
        p.targets.map((t) => floors.get(t.mod_id)!.find((f) => f.floor === t.floor)!.label),
      );
      // The targets come before the steps.
      const steps = route.querySelector('ol.steps')!;
      expect(list.compareDocumentPosition(steps) & Node.DOCUMENT_POSITION_FOLLOWING, name).toBeTruthy();
      expect(texts(steps, ':scope > li .instruction'), name).toEqual(previewed.steps.map((s) => s.instruction));
    }
    expect(texts((await render(fixtureView('craft-planning'))).root, '.route-targets .floor')).toEqual([
      'At least T3',
      'At least T3',
      'At least T3',
    ]);

    // No target: no preview, so no target list either.
    const bare = fixtureView('craft-planning');
    bare.craft.planning = { ...bare.craft.planning!, targets: [], preview: null, can_accept: false };
    const none = await render(bare);
    expect(none.root.querySelector('.route-targets')).toBeNull();
    expect(text(none.root.querySelector('.route .no-target'))).toBe('Pick a target to see a route.');
  });

  it('route_preview_does_not_name_the_blueprint', async () => {
    // The blueprint's name is the app's recipe, not the player's: the Route
    // panel has no route-name line, its chooser labels the routes `Route 1`,
    // `Route 2`, ... with Rust's numbers in Rust's order (the previewed one
    // selected where it stands) with the blueprint id as each option's
    // value, and a rejection is its reason alone.
    expect(BLUEPRINT_NAMES.length).toBeGreaterThan(2);
    for (const name of ['craft-prefilled', 'craft-planning', 'craft-fallback', 'craft-no-route']) {
      const { root } = await renderPreview(name);
      const route = root.querySelector('.route')!;
      expect(route, name).not.toBeNull();
      expect(route.querySelector('.route-name'), name).toBeNull();
      for (const blueprintName of BLUEPRINT_NAMES) expect(route.textContent, `${name}: ${blueprintName}`).not.toContain(blueprintName);
    }

    // The chooser, shown only with other routes.
    const p = fixtureView('craft-planning').craft.planning!.preview!;
    expect(p.routes.length).toBeGreaterThan(1);
    const planning = await renderPreview('craft-planning');
    const select = labelled<HTMLSelectElement>(planning.root.querySelector('.route')!, 'Route')!;
    expect([...select.options].map((o) => o.textContent)).toEqual(p.routes.map((r) => `Route ${r.number} · ${r.chance}`));
    expect([...select.options].map((o) => o.value)).toEqual(p.routes.map((o) => o.blueprint));
    expect(select.value).toBe(p.route!.blueprint);
    // A route with no other (every fixture's item now has several): the
    // chooser is left out.
    const alone = fixtureView('craft-fallback');
    const fallbackPreview = alone.craft.planning!.preview!;
    fallbackPreview.routes = fallbackPreview.routes.filter((r) => r.blueprint === fallbackPreview.route!.blueprint);
    fallbackPreview.other_routes = [];
    const single = await render(alone);
    expect(labelled(single.root.querySelector('.route')!, 'Route')).toBeNull();

    // No route: each rejection is its reason, in Rust's order.
    const rejected = fixtureView('craft-no-route').craft.planning!.preview!.rejected;
    expect(rejected.length).toBeGreaterThan(0);
    const noRoute = await renderPreview('craft-no-route');
    expect(texts(noRoute.root, 'ul.rejected li')).toEqual(rejected.map((r) => r.reason));
  });

  it('relaxation_proposal_offers_lower_and_keep', async () => {
    // Negative control: a no-route view without a proposal shows none.
    expect(fixtureView('craft-no-route').craft.planning!.preview!.relaxation).toBeNull();
    const plain = await render(fixtureView('craft-no-route'));
    expect(plain.root.querySelector('.relaxation')).toBeNull();
    expect(button(plain.root, 'Keep T2')).toBeUndefined();

    // With one: Rust's words, below the no-route line and above the
    // rejections, and its two buttons.
    const view = fixtureView('craft-relaxation');
    const planning = view.craft.planning!;
    const relax = planning.preview!.relaxation!;
    expect(relax.text.startsWith('Lower +#% to Fire Resistance from T2 to T3')).toBe(true);
    expect(relax.text).toContain('Greater Essence of Insulation');
    const { root, bridge } = await render(view);
    const route = root.querySelector('.route')!;
    const proposal = route.querySelector('.relaxation')!;
    expect(text(proposal.querySelector('.relaxation-text'))).toBe(relax.text);
    const order = [...route.querySelectorAll('.no-route, .relaxation, ul.rejected')].map((el) => el.className.split(' ')[0]);
    expect(order).toEqual(['no-route', 'relaxation', 'rejected']);
    expect(button(root, 'Start crafting')!.disabled).toBe(true);

    // Lower sends the whole list with that one floor changed.
    click(button(proposal, 'Lower to T3'));
    expect(bridge.calls).toEqual([
      {
        name: 'set_targets',
        args: {
          targets: planning.targets.map((t) => ({ mod_id: t.mod_id, floor: t.mod_id === relax.mod_id ? relax.to : t.floor })),
        },
      },
    ]);
    expect(bridge.calls[0].args).toEqual({
      targets: [
        { mod_id: 'suffix-to-fire-resistance', floor: 3 },
        { mod_id: 'suffix-to-cold-resistance', floor: 2 },
        { mod_id: 'suffix-to-lightning-resistance', floor: 2 },
      ],
    });

    // Keep sends nothing and hides it, while the view's proposal stays the same.
    bridge.calls.length = 0;
    click(button(root, 'Keep T2'));
    expect(bridge.calls).toEqual([]);
    expect(root.querySelector('.relaxation')).toBeNull();
    expect(text(root.querySelector('.no-route'))).toBe('No route reaches these targets.');
    bridge.pushView(fixtureView('craft-relaxation'));
    await settle();
    expect(root.querySelector('.relaxation')).toBeNull();

    // A different proposal shows again.
    const changed = fixtureView('craft-relaxation');
    changed.craft.planning!.preview!.relaxation = {
      ...relax,
      mod_id: 'suffix-to-cold-resistance',
      text: 'Lower +#% to Cold Resistance from T2 to T3: Greater Essence of Thawing adds it at T3, which unlocks a route.',
      currency: 'Greater Essence of Thawing',
    };
    bridge.pushView(changed);
    await settle();
    expect(text(root.querySelector('.relaxation-text'))).toContain('Cold Resistance');
    expect(button(root, 'Lower to T3')).toBeDefined();
  });

  it('route_select_keeps_each_routes_number', async () => {
    // Each route keeps its number when chosen: the options, their labels
    // and their values are the same before and after route 2 is previewed,
    // and the selected one is `Route 2`. `craft-planning` is Rust's view
    // after the whittling route, route 2, was chosen; before it, the same
    // view previewing route 1.
    const after = fixtureView('craft-planning');
    const q = after.craft.planning!.preview!;
    expect(q.routes.length).toBeGreaterThan(2);
    expect(q.route_number).toBe(2);
    const second = q.routes[1];
    expect(q.route!.blueprint).toBe(second.blueprint);
    expect(q.other_routes).toEqual(q.routes.filter((r) => r.number !== 2));
    const before = fixtureView('craft-planning');
    const p = before.craft.planning!.preview!;
    p.route!.blueprint = p.routes[0].blueprint;
    p.route_number = 1;
    p.other_routes = p.routes.slice(1);

    const { root, bridge } = await render(before);
    const select = () => labelled<HTMLSelectElement>(root.querySelector('.route')!, 'Route')!;
    const options = () => [...select().options].map((o) => [o.value, o.textContent]);
    // Each option carries Rust's short chance after the number (a listed
    // route's is `chance unknown`), and ` · recommended` on the one the
    // reroll recommendation names (none here).
    const expected = q.routes.map((r) => [r.blueprint, `Route ${r.number} · ${r.chance}`]);
    expect(q.routes.every((r) => !r.recommended)).toBe(true);
    expect(expected.map(([, label]) => label.split(' · ')[0])).toEqual(q.routes.map((_, i) => `Route ${i + 1}`));
    expect(options()).toEqual(expected);
    expect(select().selectedOptions[0].textContent).toBe(`Route 1 · ${q.routes[0].chance}`);

    // Choosing route 2 sends its blueprint; Rust's next view previews it.
    choose(select(), second.blueprint);
    expect(bridge.calls).toEqual([{ name: 'choose_route', args: { blueprint: second.blueprint } }]);
    bridge.pushView(after);
    await settle();
    expect(options()).toEqual(expected);
    expect(select().value).toBe(second.blueprint);
    expect(select().selectedOptions[0].textContent).toBe(`Route 2 · ${second.chance}`);
  });

  it('route_part_shows_the_chance_average_uses_and_tries', async () => {
    // The fractured target's reroll: under the source, the route's chance
    // labelled "Chance" and its average uses, as Rust wrote them; the Chaos
    // Orb step's average tries under its odds, and no other step's. There is
    // no setting for any of it.
    const view = fixtureView('craft-reroll-fractured');
    const route = view.craft.planning!.preview!.route!;
    expect(route.chance).toBe('certain');
    expect(route.chance_words).toBe('always finishes (misses are retried)');
    expect(route.chance_detail.startsWith('That the craft finishes, misses and loops counted (')).toBe(true);
    expect(route.uses).toMatch(/^On average per attempt: 2 Orb of Annulment, \d+ Perfect Chaos Orb\.$/);
    const { root } = await render(view);
    const part = root.querySelector('.route')!;
    expect(text(part.querySelector('.chance .label'))).toBe('Chance');
    expect(text(part.querySelector('.chance .line'))).toBe(route.chance_words);
    expect(part.querySelector('.chance')!.getAttribute('data-known')).toBe('true');
    expect(text(part.querySelector('.average-uses'))).toBe(route.uses);
    const steps = [...part.querySelectorAll('ol.steps > li')];
    expect(steps).toHaveLength(3);
    expect(steps.map((li) => li.querySelector('.tries')).map((el) => (el ? text(el) : null))).toEqual([null, null, route.steps[2].tries]);
    expect(route.steps[2].tries).toMatch(/^On average \d+ tries\.$/);
    const facts = [...steps[2].querySelectorAll('.odds, .tries')].map((el) => el.className.split(' ')[0]);
    expect(facts).toEqual(['odds', 'tries']);
    // The annulments say the fractured target stays.
    for (const li of steps.slice(0, 2)) expect(text(li.querySelector('.instruction'))).toContain('to maximum Mana is fractured and stays');

    // Negative control: a listed route's chance is unknown, in words and
    // muted, with no average uses and no tries.
    const listed = await render(fixtureView('craft-planning'));
    const chance = listed.root.querySelector('.route .chance')!;
    expect(chance.getAttribute('data-known')).toBe('false');
    expect(text(chance.querySelector('.line'))).toBe('chance unknown');
    expect(text(listed.root.querySelector('.route .chance-detail .detail'))).toMatch(/^A listed route follows/);
    expect(listed.root.querySelector('.route .average-uses')).toBeNull();
    expect(listed.root.querySelector('.route .tries')).toBeNull();
  });

  it('reroll_routes_show_the_recommendation_and_the_risk', async () => {
    // No fractured modifier: the recommendation above the source, labelled
    // "Recommended", Rust's sentence with both routes' numbers; the select
    // marks the recommended route; the annulment that may take a target
    // carries the Risk line in the warning colour; no other step does.
    const view = fixtureView('craft-reroll-choice');
    const preview = view.craft.planning!.preview!;
    const rec = preview.recommendation!;
    expect(rec.route).not.toBeNull();
    expect(rec.text).toMatch(/^Route \d+, fracture a target first: on average \d+ currency uses per finished item, against \d+ for Route \d+, annul down to one modifier\. /);
    const { root } = await render(view);
    const part = root.querySelector('.route')!;
    expect(text(part.querySelector('.recommendation .label'))).toBe('Recommended');
    expect(text(part.querySelector('.recommendation .line'))).toBe(rec.text);
    const children = [...part.children].map((el) => el.className.split(' ')[0]);
    expect(children.indexOf('recommendation')).toBeLessThan(children.indexOf('route-source'));
    expect(children.indexOf('route-source')).toBeLessThan(children.indexOf('chance'));
    const select = labelled<HTMLSelectElement>(part, 'Route')!;
    const marked = [...select.options].filter((o) => o.textContent!.endsWith(' · recommended'));
    expect(marked.map((o) => o.textContent)).toEqual([`Route ${rec.route} · ${preview.routes[rec.route! - 1].chance} · recommended`]);
    const risky = preview.route!.steps.filter((s) => s.risk !== null);
    expect(risky).toHaveLength(1);
    expect(risky[0].risk).toMatch(/^Takes a target 1 in 2: .+\. Route \d+ keeps them\.$/);
    const risks = [...part.querySelectorAll('.risk')];
    expect(risks).toHaveLength(1);
    expect(text(risks[0].querySelector('.label'))).toBe('Risk');
    expect(text(risks[0].querySelector('.line'))).toBe(risky[0].risk);

    // With a number missing, the label is "No recommendation" and no option
    // is marked.
    const missing = fixtureView('craft-reroll-choice');
    const m = missing.craft.planning!.preview!;
    m.recommendation = { route: null, text: "Route 5's chance is unknown (why). Route 6: on average 36 currency uses per finished item." };
    m.routes = m.routes.map((r) => ({ ...r, recommended: false }));
    const none = await render(missing);
    expect(text(none.root.querySelector('.route .recommendation .label'))).toBe('No recommendation');
    expect([...labelled<HTMLSelectElement>(none.root.querySelector('.route')!, 'Route')!.options].some((o) => o.textContent!.includes('recommended'))).toBe(false);

    // A step's note, labelled "Note", as Rust wrote it.
    const noted = fixtureView('craft-reroll-choice');
    const note = 'That every class can be fractured is a simulator reading (Craft of Exile 2), not measured in game.';
    noted.craft.planning!.preview!.route!.steps[0].note = note;
    const n = await render(noted);
    expect(text(n.root.querySelector('.route .note .label'))).toBe('Note');
    expect(text(n.root.querySelector('.route .note .line'))).toBe(note);

    // Negative control: the fractured target's route has neither.
    const plain = await render(fixtureView('craft-reroll-fractured'));
    expect(plain.root.querySelector('.recommendation, .risk, .note')).toBeNull();
  });

  it('split_removal_shows_each_outcome_under_its_step', async () => {
    // The annulment that may take or leave the lower Mana Regeneration Rate
    // ends the list; under it, each outcome's line with its share, then its
    // own list numbered on from the split and labelled by that line; the
    // swap in one says how often it is reached, the Chaos Orb in the other
    // its average tries.
    const view = fixtureView('craft-reroll-split');
    const steps = view.craft.planning!.preview!.route!.steps;
    expect(steps).toHaveLength(1);
    const outcomes = steps[0].outcomes;
    expect(outcomes.map((o) => o.text)).toEqual([
      'If 24(20-29)% increased Mana Regeneration Rate goes (1 in 2, ~50%):',
      'If 24(20-29)% increased Mana Regeneration Rate stays (1 in 2, ~50%):',
    ]);
    const { root } = await render(view);
    const top = root.querySelector('.route > ol.steps')!;
    expect(top.querySelectorAll(':scope > li')).toHaveLength(1);
    const blocks = [...top.querySelectorAll('.outcome')];
    expect(blocks).toHaveLength(2);
    blocks.forEach((block, i) => {
      expect(text(block.querySelector('.outcome-line'))).toBe(outcomes[i].text);
      const list = block.querySelector('ol.steps')!;
      expect(list.getAttribute('start')).toBe('2');
      expect(list.getAttribute('aria-label')).toBe(outcomes[i].text);
      expect(text(list.querySelector('.number'))).toBe('2');
    });
    expect(text(blocks[0].querySelector('.instruction'))).toMatch(/^Essence of Hysteria /);
    expect(text(blocks[0].querySelector('.reach'))).toBe('Reached on ~50% of attempts.');
    expect(blocks[0].querySelector('.tries')).toBeNull();
    expect(text(blocks[1].querySelector('.tries'))).toBe(outcomes[1].steps[0].tries);
    expect(blocks[1].querySelector('.reach')).toBeNull();

    // An outcome the route cannot finish from says why, in place of steps.
    const failed = fixtureView('craft-reroll-split');
    const o = failed.craft.planning!.preview!.route!.steps[0].outcomes[1];
    o.steps = [];
    o.rejected = 'no step can be taken from this item';
    const f = await render(failed);
    const last = [...f.root.querySelectorAll('.route .outcome')][1];
    expect(text(last.querySelector('.outcome-rejected'))).toBe('no step can be taken from this item');
    expect(last.querySelector('ol.steps')).toBeNull();

    // Negative control: a route with no split draws no outcome.
    const plain = await render(fixtureView('craft-reroll-fractured'));
    expect(plain.root.querySelector('.outcome')).toBeNull();
  });

  it('refused_swap_and_fractured_notice_are_said_in_words', async () => {
    // Essence of Hysteria refused: the step taken instead carries the
    // Fallback line with Rust's reason, what would make it usable and the
    // simulator label.
    const refused = fixtureView('craft-swap-refused');
    const first = refused.craft.planning!.preview!.route!.steps[0];
    expect(first.fallback).toContain('instead of Essence of Hysteria: Essence of Hysteria is refused while ');
    expect(first.fallback).toContain('Remove that modifier first to use it. The refusal is a simulator reading (Craft of Exile 2), not measured in game.');
    const r = await render(refused);
    expect(text(r.root.querySelector('.route ol.steps > li .fallback .line'))).toBe(first.fallback);

    // The fractured Fire Resistance that is not a target: the notice at the
    // top of the route part, secondary while the targets fit, warning when
    // Rust says they do not.
    const swap = fixtureView('craft-essence-swap');
    const notice = swap.craft.planning!.preview!.fractured!;
    expect(notice.warning).toBe(false);
    expect(notice.text).toMatch(/is fractured and not a target: it holds a suffix slot for good\. Your targets still fit: 3 of the 3 suffixes\.$/);
    const s = await render(swap);
    const shown = s.root.querySelector('.route .fractured')!;
    expect(text(shown)).toBe(notice.text);
    expect(shown.getAttribute('data-warning')).toBe('false');
    const part = [...s.root.querySelector('.route')!.children].map((el) => el.className.split(' ')[0]);
    expect(part.indexOf('fractured')).toBeLessThan(part.indexOf('route-source'));
    const warned = fixtureView('craft-essence-swap');
    warned.craft.planning!.preview!.fractured = { text: `! ${notice.text}`, warning: true };
    const w = await render(warned);
    expect(w.root.querySelector('.route .fractured')!.getAttribute('data-warning')).toBe('true');

    // Negative control: no fractured non-target, no notice.
    const plain = await render(fixtureView('craft-planning'));
    expect(plain.root.querySelector('.route .fractured')).toBeNull();
  });

  it('step_lines_name_their_target_mods', async () => {
    // Each step that places a target names its target modifiers: in the
    // route's step list and on the current step's card, as Rust sent them,
    // under an instruction Rust composed that names them too.
    const view = fixtureView('craft-planning');
    const steps = view.craft.planning!.preview!.route!.steps;
    expect(steps.every((s) => s.targets.length > 0)).toBe(true);
    const { root } = await render(view);
    const shown = [...root.querySelectorAll('.route ol.steps > li')];
    expect(shown).toHaveLength(steps.length);
    steps.forEach((step, i) => {
      expect(text(shown[i].querySelector('.step-targets .label')), step.id).toBe('Targets');
      expect(texts(shown[i], '.step-targets .target'), step.id).toEqual(step.targets);
      for (const target of step.targets) expect(text(shown[i].querySelector('.instruction')), step.id).toContain(target);
    });

    // A step that places none (the quality steps of `craft-prefilled`'s
    // route) shows its blueprint text and no Targets line.
    const prefilled = fixtureView('craft-prefilled');
    const plain = prefilled.craft.planning!.preview!.route!.steps;
    expect(plain.every((s) => s.targets.length === 0)).toBe(true);
    const pr = await render(prefilled);
    expect(texts(pr.root, '.route ol.steps > li .instruction')).toEqual(plain.map((s) => s.instruction));
    expect(pr.root.querySelector('.route .step-targets')).toBeNull();

    // The current step's card.
    const guiding = fixtureView('craft-guiding');
    const current = guiding.craft.guiding!.step!.step;
    expect(current.targets).toEqual(['+#% to Cold Resistance', '+#% to Lightning Resistance']);
    const gr = await render(guiding);
    const card = gr.root.querySelector('.guide .card')!;
    expect(text(card.querySelector('.instruction'))).toBe(current.instruction);
    expect(texts(card, '.step-targets .target')).toEqual(current.targets);
    for (const target of current.targets) expect(text(card.querySelector('.instruction'))).toContain(target);
  });

  it('target_filter_hides_rows_without_changing_targets', async () => {
    const view = fixtureView('craft-planning');
    const choices = view.craft.planning!.choices;
    const { root, bridge } = await render(view);
    const targets = root.querySelector('.targets')!;
    const visible = () =>
      [...targets.querySelectorAll<HTMLElement>('fieldset.choices li')]
        .filter((li) => !li.hidden && !li.closest('fieldset')!.hidden)
        .map((li) => text(li.querySelector('.name')));
    const all = visible();
    expect(all).toHaveLength(
      choices.prefixes.length + choices.suffixes.length + choices.desecrated.length + choices.essence.length + choices.bloodforged!.choices.length,
    );

    const filter = labelled<HTMLInputElement>(targets, 'Filter modifiers')!;
    expect(filter.tagName).toBe('INPUT');
    setValue(filter, 'RESISTANCE');
    const narrowed = visible();
    expect(narrowed.length).toBeGreaterThan(2);
    expect(narrowed.length).toBeLessThan(all.length);
    for (const row of narrowed) expect(row.toLowerCase()).toContain('resistance');

    // The chosen targets and their checks stay as the view says; nothing is sent.
    expect(texts(targets, '.chosen li .target-text')).toEqual(view.craft.planning!.targets.map((t) => t.text));
    expect(checkbox(targets, '+#% to Cold Resistance')!.checked).toBe(true);
    expect(bridge.calls).toEqual([]);

    // No match says so with the text typed, and hides every group; clearing
    // brings every row back.
    setValue(filter, 'zzz');
    expect(visible()).toEqual([]);
    expect([...targets.querySelectorAll<HTMLElement>('fieldset.choices')].every((f) => f.hidden)).toBe(true);
    expect(text(targets.querySelector('.no-match'))).toBe('No modifier matches “zzz”.');
    setValue(filter, '');
    expect(visible()).toEqual(all);
    expect(targets.querySelector('.no-match')).toBeNull();

    // A paste into the filter is the field's, not a grab.
    const event = paste(filter, 'Item Class: Rings');
    expect(event.defaultPrevented).toBe(false);
    expect(bridge.calls).toEqual([]);

    // A new view keeps the filter text: it is the page's own.
    setValue(filter, 'cold');
    bridge.pushView(fixtureView('craft-fallback'));
    expect(labelled<HTMLInputElement>(root, 'Filter modifiers')!.value).toBe('cold');
    expect(visible().length).toBeGreaterThan(0);
    expect(visible().every((row) => row.toLowerCase().includes('cold'))).toBe(true);
    expect(bridge.calls).toEqual([]);
  });

  it('floor_choice_sends_set_targets', async () => {
    const { root, bridge } = await render(fixtureView('craft-planning'));
    const whole = (fire: number | null) => [
      { mod_id: 'suffix-to-fire-resistance', floor: fire },
      { mod_id: 'suffix-to-cold-resistance', floor: 3 },
      { mod_id: 'suffix-to-lightning-resistance', floor: 3 },
    ];

    // A floor from the chosen list: the whole list, that floor changed;
    // "as high as possible" sends no floor; the same select beside the
    // checked choice does the same.
    const chosen = root.querySelector('.targets .chosen')!;
    const group = root.querySelector('fieldset.choices[data-group="suffixes"]')!;
    choose(labelled<HTMLSelectElement>(chosen, 'Floor for +#% to Fire Resistance')!, '4');
    choose(labelled<HTMLSelectElement>(chosen, 'Floor for +#% to Fire Resistance')!, '');
    choose(labelled<HTMLSelectElement>(group, 'Floor for +#% to Fire Resistance')!, '2');
    expect(bridge.calls).toEqual([
      { name: 'set_targets', args: { targets: whole(4) } },
      { name: 'set_targets', args: { targets: whole(null) } },
      { name: 'set_targets', args: { targets: whole(2) } },
    ]);
    // The page shows the view's floor until the next view says otherwise.
    expect(labelled<HTMLSelectElement>(chosen, 'Floor for +#% to Fire Resistance')!.selectedOptions[0].textContent).toBe('At least T3');

    // Checking a choice adds it with the default floor; unchecking removes
    // it; Remove and Clear targets. Each sends the whole list.
    // The three suffixes fill their side, so a suffix choice is disabled and
    // a click on it sends nothing; a prefix is taken.
    bridge.calls.length = 0;
    const regen = checkbox(root, '# Life Regeneration per second')!;
    expect(regen.disabled).toBe(true);
    click(regen);
    expect(bridge.calls).toEqual([]);
    const life = checkbox(root, '+# to maximum Life')!;
    const prefixes = root.querySelector('fieldset.choices[data-group="prefixes"]')!;
    expect(life.checked).toBe(false);
    expect(labelled(prefixes, 'Floor for +# to maximum Life')).toBeNull();
    click(life);
    expect(life.checked).toBe(false);
    click(checkbox(root, '+#% to Cold Resistance'));
    click(labelled(root, 'Remove +#% to Lightning Resistance'));
    click(button(root, 'Clear targets'));
    expect(bridge.calls).toEqual([
      { name: 'set_targets', args: { targets: [...whole(3), { mod_id: 'prefix-to-maximum-life', floor: null }] } },
      { name: 'set_targets', args: { targets: [whole(3)[0], whole(3)[2]] } },
      { name: 'set_targets', args: { targets: whole(3).slice(0, 2) } },
      { name: 'set_targets', args: { targets: [] } },
    ]);

    // The next view is what the page shows.
    const lowered = fixtureView('craft-planning');
    lowered.craft.planning!.targets[0] = { ...lowered.craft.planning!.targets[0], floor: null, floor_in_force: 2 };
    bridge.pushView(lowered);
    // Since 1.0.2 Rust's label names the tier an essence accepts.
    expect(labelled<HTMLSelectElement>(chosen, 'Floor for +#% to Fire Resistance')!.selectedOptions[0].textContent).toBe(
      'As high as possible (T2, T3 accepted)',
    );
  });

  it('flexible_floor_label_is_rusts', async () => {
    // `craft-flexible`: every target with no floor, each planned at the tier
    // the best usable essence gives; the floor select and the Route panel's
    // target list show Rust's label, which names that tier.
    const view = fixtureView('craft-flexible');
    const p = view.craft.planning!;
    expect(p.targets.length).toBeGreaterThan(0);
    const { root } = await render(view);
    const floors = new Map([...p.choices.prefixes, ...p.choices.suffixes].map((c) => [c.mod_id, c.floors]));
    for (const target of p.targets) {
      expect(target.floor, target.mod_id).toBeNull();
      const label = floors.get(target.mod_id)!.find((o) => o.floor === null)!.label;
      expect(label, target.mod_id).toBe(
        target.floor_in_force === target.best_tier
          ? `As high as possible (T${target.best_tier})`
          : `As high as possible (T${target.best_tier}, T${target.floor_in_force} accepted)`,
      );
      expect(labelled<HTMLSelectElement>(root, `Floor for ${target.text}`)!.selectedOptions[0].textContent).toBe(label);
    }
    expect(p.targets.some((t) => t.floor_in_force !== t.best_tier)).toBe(true);
    expect(texts(root, '.route .route-targets .floor')).toEqual(
      p.targets.map((t) => floors.get(t.mod_id)!.find((o) => o.floor === null)!.label),
    );
  });

  it('essence_only_group_names_its_essence', async () => {
    // `craft-essence-target` (1.0.2): the modifiers only an essence or an
    // alloy adds are a group of their own, after the desecrated one; each row
    // names it, Rust's words, and the chosen Ice target names it too. A
    // second one is disabled with Rust's reason while Ice's is chosen.
    const view = fixtureView('craft-essence-target');
    const p = view.craft.planning!;
    expect(p.choices.essence.length).toBeGreaterThan(1);
    expect(p.choices.essence.some((c) => c.essence?.endsWith(' Alloy'))).toBe(true);
    const { root } = await render(view);
    const targets = root.querySelector('.targets')!;
    const groups = [...targets.querySelectorAll('fieldset.choices')].map((g) => g.getAttribute('data-group'));
    expect(groups.filter((g) => g !== 'bloodforged').at(-1)).toBe('essence');
    const group = targets.querySelector('fieldset.choices[data-group="essence"]')!;
    expect(text(group.querySelector('legend'))).toBe('Added only by an essence or alloy · 1 chosen');
    const rows = [...group.querySelectorAll('li')];
    expect(rows).toHaveLength(p.choices.essence.length);
    p.choices.essence.forEach((c, i) => {
      expect(c.essence, c.mod_id).not.toBeNull();
      expect(text(rows[i].querySelector('.name')), c.mod_id).toBe(c.text);
      expect(text(rows[i].querySelector('.essence')), c.mod_id).toBe(c.essence);
      const box = rows[i].querySelector<HTMLInputElement>('input[type="checkbox"]')!;
      const chosen = p.targets.some((t) => t.mod_id === c.mod_id);
      expect(box.checked, c.mod_id).toBe(chosen);
      expect(box.disabled, c.mod_id).toBe(c.disabled !== null && !chosen);
      if (!chosen) expect(rows[i].getAttribute('title'), c.mod_id).toBe(c.disabled);
    });
    const ice = p.targets.find((t) => t.essence !== null)!;
    expect(ice.essence).toBe('Perfect Essence of Ice');
    const chosen = [...targets.querySelectorAll('.chosen li')].find((li) => text(li).startsWith(ice.text))!;
    expect(text(chosen.querySelector('.essence'))).toBe(`· ${ice.essence}`);
    // The filter finds a row by its essence's name.
    setValue(targets.querySelector<HTMLInputElement>('input.filter')!, 'perfect essence of ice');
    await settle();
    const shown = rows.filter((li) => !li.hidden);
    expect(shown.map((li) => text(li.querySelector('.essence')))).toEqual(['Perfect Essence of Ice']);

    // The control: no other group's row names an essence, and a view with
    // no essence-only choice draws no such group.
    for (const key of ['prefixes', 'suffixes', 'desecrated']) {
      expect(targets.querySelector(`fieldset[data-group="${key}"] .essence`), key).toBeNull();
    }
    const none = fixtureView('craft-planning');
    none.craft.planning!.choices.essence = [];
    const plain = await render(none);
    expect(plain.root.querySelector('fieldset.choices[data-group="essence"]')).toBeNull();
    expect(plain.root.querySelectorAll('fieldset.choices').length).toBeGreaterThan(0);
  });

  it('bloodforged_group_says_how_one_is_made_and_that_its_odds_are_unknown', async () => {
    // `craft-bloodforged-target` (1.0.5): the class's Bloodforged modifiers
    // are the last group, under Rust's note; a row has Rust's `odds unknown`
    // where another has its best tier, and no floor to choose.
    const view = fixtureView('craft-bloodforged-target');
    const p = view.craft.planning!;
    const group = p.choices.bloodforged!;
    const { root, bridge } = await render(view);
    const targets = root.querySelector('.targets')!;
    const all = [...targets.querySelectorAll('fieldset.choices')];
    const drawn = all.at(-1)!;
    expect(drawn.getAttribute('data-group')).toBe('bloodforged');
    expect(text(drawn.querySelector('legend'))).toBe('Bloodforged · 1 chosen');
    expect(text(drawn.querySelector('.group-note'))).toBe(group.note);
    expect(targets.querySelectorAll('.group-note')).toHaveLength(1);
    const rows = [...drawn.querySelectorAll('li')];
    expect(rows).toHaveLength(group.choices.length);
    const second = group.choices.filter((c) => c.disabled !== null);
    expect(second.length).toBe(group.choices.length - 1);
    group.choices.forEach((c, i) => {
      const box = rows[i].querySelector<HTMLInputElement>('input[type="checkbox"]')!;
      expect(text(rows[i].querySelector('.name')), c.mod_id).toBe(c.text);
      expect(text(rows[i].querySelector('.best')), c.mod_id).toBe('odds unknown');
      expect(rows[i].querySelector('select'), c.mod_id).toBeNull();
      expect([box.checked, box.disabled], c.mod_id).toEqual([c.disabled === null, c.disabled !== null]);
      expect(rows[i].getAttribute('title'), c.mod_id).toBe(c.disabled);
      if (c.disabled !== null) {
        expect(text(document.getElementById(box.getAttribute('aria-describedby')!)), c.mod_id).toBe(c.disabled);
      }
    });

    // Chosen, and in the route's own list: its odds where a floor stands.
    const forged = p.targets.find((t) => t.odds !== undefined)!;
    const row = [...targets.querySelectorAll('.chosen li')].find((li) => text(li).startsWith(forged.text))!;
    expect(text(row.querySelector('.target-odds'))).toBe('odds unknown');
    expect(row.querySelector('select')).toBeNull();
    const listed = [...root.querySelectorAll('.route .route-targets li')].find((li) => text(li).startsWith(forged.text))!;
    expect(text(listed.querySelector('.floor'))).toBe('odds unknown');
    // The other target keeps its floor select.
    expect(targets.querySelectorAll('.chosen li select')).toHaveLength(p.targets.length - 1);

    // Removed as any other, and chosen again with no floor.
    click(labelled(targets, `Remove ${forged.text}`)!);
    const rest = p.targets.filter((t) => t !== forged).map((t) => ({ mod_id: t.mod_id, floor: t.floor }));
    expect(bridge.calls).toEqual([{ name: 'set_targets', args: { targets: rest } }]);
    const none = fixtureView('craft-bloodforged-target');
    none.craft.planning!.targets = none.craft.planning!.targets.filter((t) => t.odds === undefined);
    for (const c of none.craft.planning!.choices.bloodforged!.choices) c.disabled = null;
    const again = await render(none);
    click(checkbox(again.root.querySelector('.targets')!, forged.text)!);
    expect(again.bridge.calls).toEqual([
      { name: 'set_targets', args: { targets: [...rest, { mod_id: forged.mod_id, floor: null }] } },
    ]);

    // The filter narrows it; a class with none draws no group and no note.
    setValue(targets.querySelector<HTMLInputElement>('input.filter')!, 'unleash');
    await settle();
    expect(rows.filter((li) => !li.hidden).map((li) => text(li.querySelector('.name')))).toEqual([forged.text]);
    const bare = fixtureView('craft-planning');
    delete bare.craft.planning!.choices.bloodforged;
    const plain = await render(bare);
    expect(plain.root.querySelector('[data-group="bloodforged"], .group-note')).toBeNull();
  });

  it('a_marked_modifier_is_shown_by_what_it_is', async () => {
    // `craft-forge-awaited` (1.0.5): the Forgemark by its grade as a tag,
    // and what the forge does with it, Rust's words; no other row has either.
    const view = fixtureView('craft-forge-awaited');
    const mods = view.craft.guiding!.item.modifiers;
    const marked = mods.filter((m) => m.mark !== undefined);
    expect(marked.map((m) => m.mark!.name)).toEqual(['Perfect Forgemark']);
    const { root } = await render(view);
    const rows = [...root.querySelectorAll('.item-now .item-panel ul.mods li')];
    expect(rows).toHaveLength(mods.length);
    const row = rows.filter((li) => li.querySelector('.mark-does') !== null);
    expect(row).toHaveLength(1);
    expect(texts(row[0], '.tag')).toEqual(['Perfect Forgemark']);
    expect(text(row[0].querySelector('.mark-does'))).toBe(marked[0].mark!.text);
  });

  it('craft_blocked_change_sends_set_craft_blocked', async () => {
    const { root, bridge } = await render(fixtureView('craft-fallback'));
    const blocked = root.querySelector<HTMLDetailsElement>('details.blocked')!;

    // The picker lists the catalogue by name in its groups; there is no id field.
    expect(texts(blocked, 'fieldset.picker-group > legend')).toEqual(CATALOGUE.map((g) => g.label));
    expect(blocked.querySelectorAll('input[type="checkbox"][data-id]')).toHaveLength(
      CATALOGUE.reduce((n, g) => n + g.entries.length, 0),
    );
    expect(blocked.querySelectorAll('input[type="text"], input:not([type]), textarea')).toHaveLength(0);

    // Blocking one more, then unblocking this craft's own: the whole effective list each time.
    click(checkbox(blocked, 'Chaos Orb'));
    click(checkbox(blocked, 'Omen of Whittling'));
    expect(bridge.calls).toEqual([
      { name: 'set_craft_blocked', args: { blocked: ['omen-of-whittling', 'chaos-orb'] } },
      { name: 'set_craft_blocked', args: { blocked: [] } },
    ]);
    // The page shows the view's list until the next view says otherwise.
    expect(checkbox(blocked, 'Chaos Orb')!.checked).toBe(false);
    expect(checkbox(blocked, 'Omen of Whittling')!.checked).toBe(true);

    // A Settings entry is tagged so; one allowed for this craft is listed
    // unchecked with its tag, and checking it blocks it again.
    const mixed = fixtureView('craft-fallback');
    mixed.craft.planning!.blocked = {
      blocked: [
        { id: 'divine-orb', name: 'Divine Orb', from: 'settings' },
        { id: 'omen-of-whittling', name: 'Omen of Whittling', from: 'craft' },
      ],
      allowed: [{ id: 'exalted-orb', name: 'Exalted Orb' }],
    };
    bridge.calls.length = 0;
    bridge.pushView(mixed);
    expect(text(blocked.querySelector('summary'))).toBe('Blocked for this craft: 2');
    const divine = checkbox(blocked, 'Divine Orb')!;
    expect(divine.checked).toBe(true);
    expect(text(divine.closest('label')!.querySelector('.tag'))).toBe('Settings');
    const exalted = checkbox(blocked, 'Exalted Orb')!;
    expect(exalted.checked).toBe(false);
    expect(text(exalted.closest('label')!.querySelector('.tag'))).toBe('allowed for this craft');
    expect(checkbox(blocked, 'Chaos Orb')!.closest('label')!.querySelector('.tag')).toBeNull();
    click(exalted);
    expect(bridge.calls).toEqual([
      { name: 'set_craft_blocked', args: { blocked: ['divine-orb', 'omen-of-whittling', 'exalted-orb'] } },
    ]);

    // The picker's own filters send nothing.
    bridge.calls.length = 0;
    const shownNames = () =>
      [...blocked.querySelectorAll<HTMLElement>('li.entry')]
        .filter((li) => !li.hidden && !li.closest('fieldset')!.hidden)
        .map((li) => text(li.querySelector('.name')));
    setValue(labelled<HTMLInputElement>(blocked, 'Filter currencies')!, 'orb');
    expect(shownNames().length).toBeGreaterThan(3);
    for (const name of shownNames()) expect(name.toLowerCase()).toContain('orb');
    click(blocked.querySelector('.blocked-only input'));
    expect(shownNames()).toEqual(['Divine Orb']);
    setValue(labelled<HTMLInputElement>(blocked, 'Filter currencies')!, 'qqq');
    expect(shownNames()).toEqual([]);
    expect(text(blocked.querySelector('.no-match'))).toBe('No currency matches “qqq”.');
    expect(bridge.calls).toEqual([]);

    // The player's own closing holds while the mode stays planning.
    blocked.open = false;
    blocked.dispatchEvent(new Event('toggle'));
    await settle();
    bridge.pushView(fixtureView('craft-fallback'));
    expect(root.querySelector<HTMLDetailsElement>('details.blocked')!.open).toBe(false);
  });

  it('accept_sends_accept_craft', async () => {
    const { root, bridge } = await render(fixtureView('craft-planning'));
    click(button(root, 'Start crafting'));
    expect(bridge.calls).toEqual([{ name: 'accept_craft', args: {} }]);

    // Another applicable route is chosen through the route select.
    bridge.calls.length = 0;
    choose(labelled<HTMLSelectElement>(root.querySelector('.route')!, 'Route')!, 'rings-flat-attack');
    expect(bridge.calls).toEqual([{ name: 'choose_route', args: { blueprint: 'rings-flat-attack' } }]);

    // Negative control: a disabled Start sends nothing, and with no other
    // route there is no route select.
    const noRoute = await render(fixtureView('craft-no-route'));
    click(button(noRoute.root, 'Start crafting'));
    expect(noRoute.bridge.calls).toEqual([]);
    expect(labelled(noRoute.root, 'Route')).toBeNull();

    // The view that starts the guide moves focus to the new mode's first heading.
    bridge.pushView(fixtureView('craft-guiding'));
    await settle();
    expect(document.activeElement).toBe(root.querySelector('.craft [data-mode-heading]'));
    expect(text(document.activeElement)).toBe('Doom Loop');
  });

  it('guide_shows_branches_and_history', async () => {
    const guidingView = fixtureView('craft-guiding');
    const g = guidingView.craft.guiding!;
    const { root, bridge } = await render(guidingView);
    const guide = root.querySelector('.guide')!;
    expect(text(guide.querySelector('.guide-status'))).toBe('Crafting');
    expect(text(guide.querySelector('.last'))).toBe(`Last: Hit from a grab ${g.history[0].summary}`);
    const card = guide.querySelector('.card')!;
    expect(text(card.querySelector('.step-no'))).toBe('Step 2');
    expect(text(card.querySelector('.try'))).toBe('try 1');
    expect(text(card.querySelector('.instruction'))).toBe(g.step!.step.instruction);
    expect(text(card.querySelector('.uses'))).toBe('Uses Chaos Orb, Omen of Whittling');
    expect(text(card.querySelector('.odds'))).toBe(g.step!.step.odds);
    expect(texts(card, '.branch')).toEqual([g.step!.on_hit, g.step!.on_miss]);
    expect(text(card.querySelector('.prompt'))).toBe(
      `Take this step in the game, copy the item with Ctrl+Alt+C, then press ${guidingView.hotkey} or Ctrl+V here.`,
    );
    const history = root.querySelector('.history')!;
    expect(text(history.querySelector('h2'))).toBe('History');
    expect(texts(history, 'ol > li')).toEqual([`Step 1 ${g.history[0].instruction} Hit from a grab ${g.history[0].summary}`]);
    expect(root.querySelector('.item-now .item-panel')).not.toBeNull();

    // End craft asks first while a craft is in progress; Keep crafting
    // closes the question and gives the focus back.
    const end = button(root.querySelector('.end-bar')!, 'End craft')!;
    expect(end.classList.contains('primary')).toBe(false);
    click(end);
    await settle();
    const question = root.querySelector('.end-bar [role="group"]')!;
    expect(text(question.querySelector(`#${question.getAttribute('aria-labelledby')}`))).toBe('End this craft? Its history is cleared.');
    expect(document.activeElement).toBe(button(question, 'Keep crafting'));
    expect(bridge.calls).toEqual([]);
    click(button(question, 'Keep crafting'));
    await settle();
    expect(root.querySelector('.end-bar [role="group"]')).toBeNull();
    expect(document.activeElement).toBe(button(root.querySelector('.end-bar')!, 'End craft'));
    click(button(root.querySelector('.end-bar')!, 'End craft'));
    click(button(root.querySelector('.end-bar [role="group"]')!, 'End craft'));
    expect(bridge.calls).toEqual([{ name: 'end_craft', args: {} }]);

    // A miss: the Last line, the step on its second try, the Miss entry.
    const missView = fixtureView('craft-miss');
    const m = missView.craft.guiding!;
    const miss = await render(missView);
    expect(text(miss.root.querySelector('.last'))).toBe(`Last: Miss from a grab ${m.history[0].summary}`);
    expect(miss.root.querySelector('.last .result')!.getAttribute('data-result')).toBe('miss');
    expect(text(miss.root.querySelector('.card .try'))).toBe('try 2');
    expect(texts(miss.root, '.card .branch')).toEqual([m.step!.on_hit, 'On a miss: this step again']);
    expect(miss.root.querySelector('.history li .result')!.getAttribute('data-result')).toBe('miss');

    // Replan: the reasons under "Why:", the hint, End craft primary and at once.
    const replanView = fixtureView('craft-replan');
    const replan = await render(replanView);
    expect(text(replan.root.querySelector('.guide-status'))).toBe('Replan');
    expect(replan.root.querySelector('.card')).toBeNull();
    expect(text(replan.root.querySelector('.why-title'))).toBe('Why:');
    expect(texts(replan.root, '.why-list li')).toEqual(replanView.craft.guiding!.reasons);
    expect(text(replan.root.querySelector('.replan-hint'))).toBe('End the craft to plan again from this item.');
    const replanEnd = button(replan.root.querySelector('.end-bar')!, 'End craft')!;
    expect(replanEnd.classList.contains('primary')).toBe(true);
    click(replanEnd);
    expect(replan.bridge.calls).toEqual([{ name: 'end_craft', args: {} }]);

    // Done: the card replaced, the whole history in order.
    const doneView = fixtureView('craft-done');
    const d = doneView.craft.guiding!;
    const done = await render(doneView);
    expect(text(done.root.querySelector('.guide-status'))).toBe('Done');
    expect(texts(done.root, '.done p')).toEqual(['The craft is done.', d.history[d.history.length - 1].summary]);
    expect(done.root.querySelector('.card')).toBeNull();
    expect(texts(done.root, '.history .summary')).toEqual(d.history.map((h) => h.summary));
    expect(texts(done.root, '.history .step-no')).toEqual(['Step 1', 'Step 2', 'Step 3', 'Step 4']);
    expect(button(done.root.querySelector('.end-bar')!, 'End craft')!.classList.contains('primary')).toBe(true);

    // No history yet, and a stuck guide's reasons with its card.
    const fresh = fixtureView('craft-guiding');
    fresh.craft.guiding = { ...fresh.craft.guiding!, status: 'stuck', reasons: ['no alternative of this step is usable'], history: [] };
    const stuck = await render(fresh);
    expect(text(stuck.root.querySelector('.history .empty'))).toBe('No step taken yet.');
    expect(stuck.root.querySelector('.last')).toBeNull();
    expect(text(stuck.root.querySelector('.guide-status'))).toBe('Stuck');
    expect(stuck.root.querySelector('.card')).not.toBeNull();
    expect(texts(stuck.root, '.why-list li')).toEqual(['no alternative of this step is usable']);
    expect(stuck.root.querySelector('.replan-hint')).toBeNull();
  });

  it('history_marks_outcomes_read_from_the_screen', async () => {
    // A hit the screen watch read: the Last line and History's entry name
    // the source in words, as a grab's do; the page maps the source alone.
    const hitView = fixtureView('craft-screen-hit');
    const h = hitView.craft.guiding!;
    expect(h.history.map((e) => e.source)).toEqual(['screen']);
    const hit = await render(hitView);
    expect(text(hit.root.querySelector('.last'))).toBe(`Last: Hit from the screen ${h.history[0].summary}`);
    expect(text(hit.root.querySelector('.last .source'))).toBe('from the screen');
    const entry = hit.root.querySelector('.history ol > li')!;
    expect(text(entry)).toBe(`Step 1 ${h.history[0].instruction} Hit from the screen ${h.history[0].summary}`);
    expect(text(entry.querySelector('.source'))).toBe('from the screen');
    // The item now is the read one, and the guide moved to the next step.
    expect(text(hit.root.querySelector('.card .step-no'))).toBe('Step 2');

    // A grab's entry says so; a history of both keeps each entry's own.
    const mixed = fixtureView('craft-done');
    const d = mixed.craft.guiding!;
    d.history = d.history.map((e, i) => ({ ...e, source: i % 2 === 0 ? 'grab' : 'screen' }));
    const done = await render(mixed);
    expect(texts(done.root, '.history .source')).toEqual(['from a grab', 'from the screen', 'from a grab', 'from the screen']);

    // An unexpected change read from the screen is not kept: no entry, no Last line.
    const unexpected = await render(fixtureView('craft-screen-unexpected'));
    expect(unexpected.root.querySelector('.last')).toBeNull();
    expect(text(unexpected.root.querySelector('.history .empty'))).toBe('No step taken yet.');
    expect(unexpected.bridge.calls).toEqual([]);
  });

  it('guiding_heading_does_not_name_the_blueprint', async () => {
    // The guide's heading is the item's title as the Item panel says it
    // (its name, else its base type); the status word beside it says
    // "Crafting". No blueprint name is drawn anywhere in the window.
    expect(GUIDING_FIXTURES).toContain('craft-miss-clean');
    for (const name of GUIDING_FIXTURES) {
      const g = fixtureView(name).craft.guiding!;
      expect(g.route_name, name).not.toBe('');
      const { root } = await renderPreview(name);
      const heading = root.querySelector('.guide [data-mode-heading]');
      expect(heading?.tagName, name).toBe('H2');
      expect(text(heading), name).toBe(g.item.name ?? g.item.base_type ?? g.item.class);
      expect(text(heading), name).toBe(text(root.querySelector('.item-now .item-title')));
      for (const blueprintName of BLUEPRINT_NAMES) expect(root.textContent, `${name}: ${blueprintName}`).not.toContain(blueprintName);
    }

    // An item with no name is titled by its base type.
    const unnamed = fixtureView('craft-guiding');
    unnamed.craft.guiding!.item.name = null;
    const { root } = await render(unnamed);
    expect(text(root.querySelector('.guide [data-mode-heading]'))).toBe(unnamed.craft.guiding!.item.base_type);
  });

  it('last_line_says_the_outcome_word_once', async () => {
    // The page says the outcome's word (bold, by its result) and Rust's
    // summary, which carries no word of its own: once in the Last line,
    // once in each History entry.
    let seen = 0;
    for (const name of GUIDING_FIXTURES) {
      const g = fixtureView(name).craft.guiding!;
      const { root } = await renderPreview(name);
      const entries = [...root.querySelectorAll('.history ol > li .outcome')];
      expect(entries, name).toHaveLength(g.history.length);
      g.history.forEach((entry, i) => {
        expect(entry.summary, name).not.toMatch(/^(hit|miss|unexpected)\b/i);
        expect(outcomeWords(text(entries[i])), `${name} #${i}`).toBe(1);
        expect(text(entries[i].querySelector('.result')), `${name} #${i}`).toBe(OUTCOME_LABELS[entry.result]);
        seen++;
      });
      const last = root.querySelector('.guide .last');
      if (g.history.length === 0 || g.status === 'done') {
        expect(last, name).toBeNull();
        continue;
      }
      const newest = g.history[g.history.length - 1];
      expect(outcomeWords(text(last)), name).toBe(1);
      expect(text(last!.querySelector('.result')), name).toBe(OUTCOME_LABELS[newest.result]);
    }
    expect(seen).toBeGreaterThan(3);

    // Control: a summary that starts with its word is said twice, and the count says so.
    const doubled = fixtureView('craft-miss');
    const entry = doubled.craft.guiding!.history[0];
    entry.summary = `Miss: ${entry.summary}`;
    const { root } = await render(doubled);
    expect(outcomeWords(text(root.querySelector('.guide .last')))).toBe(2);
    expect(outcomeWords(text(root.querySelector('.history .outcome')))).toBe(2);
  });

  it('guiding_shows_the_watch_line', async () => {
    // The card's Screen line is the view's watch line, as sent, in the
    // warning colour exactly when Rust marks it; the grab prompt stays in
    // every watch state, since the grab is the fallback each line points to.
    const marks: Record<string, string> = {};
    for (const name of [
      'craft-guiding',
      'craft-watching',
      'craft-screen-hit',
      'craft-screen-unexpected',
      'craft-watch-off',
      'craft-watch-unavailable',
      'overlay-active',
      'overlay-not-in-front',
    ]) {
      const view = fixtureView(name);
      const watch = view.craft.guiding!.watch!;
      const r = await render(view);
      const line = r.root.querySelector('.card .watch')!;
      expect(text(line.querySelector('.label')), name).toBe('Screen');
      expect(text(line.querySelector('.watch-text')), name).toBe(watch.text);
      marks[name] = line.getAttribute('data-warning')!;
      expect(text(r.root.querySelector('.card .prompt')), name).toMatch(/^Take this step in the game/);
    }
    expect(marks).toEqual({
      'craft-guiding': 'false',
      'craft-watching': 'false',
      'craft-screen-hit': 'false',
      'craft-screen-unexpected': 'true',
      'craft-watch-off': 'false',
      'craft-watch-unavailable': 'true',
      'overlay-active': 'false',
      'overlay-not-in-front': 'false',
    });

    // Stuck: the card and its watch line stay.
    const stuckView = fixtureView('craft-watching');
    stuckView.craft.guiding = {
      ...stuckView.craft.guiding!,
      status: 'stuck',
      reasons: ['no alternative of this step is usable'],
      watch: { text: 'Paused: the guide is stuck.', warning: false },
    };
    const stuck = await render(stuckView);
    expect(text(stuck.root.querySelector('.card .watch .watch-text'))).toBe('Paused: the guide is stuck.');

    // Replan and done: no card, no watch line (Rust sends none).
    for (const name of ['craft-replan', 'craft-done']) {
      const view = fixtureView(name);
      expect(view.craft.guiding!.watch, name).toBeNull();
      const r = await render(view);
      expect(r.root.querySelector('.watch'), name).toBeNull();
    }
  });

  it('reveal_step_shows_the_blocker_line', async () => {
    // The reveal before the suffix exalt: Rust's blocker line under the
    // odds, labelled; no other step shows one.
    const view = fixtureView('craft-blocker');
    const steps = view.craft.planning!.preview!.route!.steps;
    expect(steps.map((s) => s.id)).toEqual(['essence', 'desecrate', 'reveal', 'side-slam']);
    const blocker = steps[2].blocker!;
    expect(blocker.startsWith('If +#% to Cold Resistance is not offered, take +# to Strength and Dexterity or +# to Strength and Intelligence (keeps out +# to Strength)')).toBe(true);
    expect(blocker).toMatch(/goes from ~\d+(\.\d)?% to ~\d+(\.\d)?% \(pre-1\.0 weights from poe2db fetched \d{4}-\d{2}-\d{2}\)$/);
    expect(steps.filter((s) => s.blocker !== null)).toHaveLength(1);
    const { root } = await render(view);
    const shown = [...root.querySelectorAll('.route ol.steps > li')];
    expect(shown).toHaveLength(steps.length);
    const reveal = shown[2];
    expect(text(reveal.querySelector('.blocker .label'))).toBe('Blocker');
    expect(text(reveal.querySelector('.blocker .line'))).toBe(blocker);
    const facts = [...reveal.querySelectorAll('.odds, .blocker')].map((el) => el.className.split(' ')[0]);
    expect(facts).toEqual(['odds', 'blocker']);
    shown.forEach((li, i) => {
      if (i !== 2) expect(li.querySelector('.blocker'), steps[i].id).toBeNull();
    });

    // Negative control: a route whose steps carry none shows none.
    const plain = await render(fixtureView('craft-planning'));
    expect(plain.root.querySelector('.blocker')).toBeNull();

    // The guide's card draws the current step's line the same way.
    const guiding = fixtureView('craft-guiding');
    expect(guiding.craft.guiding!.step!.step.blocker).toBeNull();
    guiding.craft.guiding!.step!.step.blocker = blocker;
    const gr = await render(guiding);
    const card = gr.root.querySelector('.guide .card')!;
    expect(text(card.querySelector('.blocker .line'))).toBe(blocker);
  });

  it('essence_swap_step_shows_the_survival_line', async () => {
    // The fractured essence swap: the essence step's instruction names what
    // it removes and the fractured suffix it leaves; Rust's survival line
    // sits under its odds, labelled; no other step shows one.
    const view = fixtureView('craft-essence-swap');
    const steps = view.craft.planning!.preview!.route!.steps;
    expect(steps.map((s) => s.id)).toEqual(['essence', 'reveal-last']);
    expect(steps[0].instruction).toContain('it removes the unrevealed desecrated suffix or +10(9-12) to Dexterity, one at random');
    expect(steps[0].instruction).toContain('+23(21-25)% to Fire Resistance is fractured and stays');
    const survival = steps[0].survival!;
    expect(survival.startsWith('The unrevealed desecrated suffix survives the swap 1 in 2')).toBe(true);
    expect(survival).toContain('If it stays, ');
    expect(survival).toContain('If it goes, Orb of Annulment with Omen of Dextral Annulment');
    expect(steps.filter((s) => s.survival !== null)).toHaveLength(1);
    const { root } = await render(view);
    const shown = [...root.querySelectorAll('.route ol.steps > li')];
    expect(shown).toHaveLength(steps.length);
    const essence = shown[0];
    expect(text(essence.querySelector('.survival .label'))).toBe('Survival');
    expect(text(essence.querySelector('.survival .line'))).toBe(survival);
    const facts = [...essence.querySelectorAll('.odds, .survival')].map((el) => el.className.split(' ')[0]);
    expect(facts).toEqual(['odds', 'survival']);
    expect(shown[1].querySelector('.survival')).toBeNull();

    // Negative control: a route whose steps carry none shows none.
    const plain = await render(fixtureView('craft-planning'));
    expect(plain.root.querySelector('.survival')).toBeNull();

    // The guide's card draws the current step's line the same way.
    const guiding = fixtureView('craft-guiding');
    expect(guiding.craft.guiding!.step!.step.survival).toBeNull();
    guiding.craft.guiding!.step!.step.survival = survival;
    const gr = await render(guiding);
    const card = gr.root.querySelector('.guide .card')!;
    expect(text(card.querySelector('.survival .line'))).toBe(survival);
  });

  it('unknown_odds_are_said_in_words', async () => {
    // Known odds and unknown ones, each as sent; never a blank or a dash. On
    // the ring only the desecration's are unknown; the orbs' and the
    // reveal's count Craft of Exile 2's weights for the ring suffix tiers
    // poe2db shows only its placeholder for, and say so. On the belt the
    // reveal's estimate and the exalt's chance are known, and both say their
    // weights are from before 1.0.
    // Since 1.0.2 the words are the short form's and the reason and the
    // weights' sources are the detail's.
    const shown: Record<string, string[]> = {};
    const details: Record<string, string[]> = {};
    for (const name of ['craft-planning', 'craft-blocker']) {
      const view = fixtureView(name);
      const steps = view.craft.planning!.preview!.route!.steps;
      const { root } = await render(view);
      shown[name] = texts(root, 'ol.steps > li .odds');
      details[name] = texts(root, 'ol.steps > li .odds-detail .detail');
      expect(shown[name], name).toEqual(steps.map((s) => s.odds));
      expect(details[name], name).toEqual(steps.map((s) => s.odds_detail));
      for (const odds of shown[name]) {
        expect(odds.trim(), name).not.toBe('');
        expect(odds, name).not.toMatch(/^[-—–]$/);
      }
    }
    const ring = shown['craft-planning'];
    expect(ring.filter((o) => o === 'odds unknown')).toHaveLength(1);
    expect(details['craft-planning'].filter((o) => o.includes('tier weights from Craft of Exile 2 read '))).toHaveLength(3);
    const belt = shown['craft-blocker'];
    expect(belt.filter((o) => o.startsWith('~'))).toHaveLength(2);
    expect(belt.filter((o) => o === 'odds unknown')).toHaveLength(1);
    expect(details['craft-blocker'][2]).toContain('pre-1.0 weights from poe2db fetched ');
    expect(details['craft-blocker'][3]).toContain('pre-1.0 weights from poe2db fetched ');

    // A manual step (no odds, no currency) shows no odds or Uses line rather than an empty one.
    const manual = fixtureView('craft-planning');
    const route = manual.craft.planning!.preview!.route!;
    route.steps[3] = { ...route.steps[3], odds: null, uses: [] };
    const r = await render(manual);
    const last = r.root.querySelectorAll('ol.steps > li')[3];
    expect(last.querySelector('.odds')).toBeNull();
    expect(last.querySelector('.uses')).toBeNull();

    // The guide says unknown odds the same way.
    const guiding = fixtureView('craft-guiding');
    const why = "a desecration only adds an unrevealed modifier: whether it becomes a target is the reveal's chance";
    guiding.craft.guiding!.step!.step.odds = 'odds unknown';
    guiding.craft.guiding!.step!.step.odds_detail = why;
    const gr = await render(guiding);
    expect(text(gr.root.querySelector('.card .odds'))).toBe('odds unknown');
    expect(gr.root.querySelector('.card .odds')!.getAttribute('data-known')).toBe('false');
    expect(text(gr.root.querySelector('.card .odds-detail summary'))).toBe('Why the odds are unknown');
    expect(text(gr.root.querySelector('.card .odds-detail .detail'))).toBe(why);
  });

  // These two render the whole window over every craft and cost fixture,
  // about 30 renders: they pass alone, but beside the cargo suites (the
  // join's criteria run) they ran past vitest's 5 s default.
  const EVERY_FIXTURE_MS = 30_000;

  it('step_odds_show_the_short_form_only', async () => {
    // Every step's odds line, in the preview and the guide's card, is the
    // short form alone: a percent or a word, a removal's risk before it.
    const short = /^(takes a target \d+ in \d+; )?(~\d+(\.\d)?%|under 1%|certain|no chance|odds unknown)$/;
    let seen = 0;
    for (const name of [...CRAFT_FIXTURE_NAMES, ...COST_FIXTURE_NAMES]) {
      const view = fixtureView(name);
      const { root } = await render(view);
      for (const el of root.querySelectorAll('.odds')) {
        expect(text(el), name).toMatch(short);
        expect(text(el), name).not.toContain('(');
        seen++;
      }
    }
    expect(seen).toBeGreaterThan(40);
    // Negative control: the 1.0.1 form, the basis after the percent, fails.
    expect('~2.9% ((4000 of 138350 weight, pre-1.0 weights from poe2db fetched 2026-12-17))').not.toMatch(short);
  }, EVERY_FIXTURE_MS);

  it('odds_detail_opens_on_demand', async () => {
    // The detail is in a closed disclosure under the odds: its control is a
    // native summary the keyboard reaches, its words Rust's, shown only
    // when opened. A step with no detail has no disclosure.
    const view = fixtureView('craft-guiding');
    const step = view.craft.guiding!.step!.step;
    expect(step.odds_detail).not.toBeNull();
    const { root } = await render(view);
    const card = root.querySelector('.guide .card')!;
    const details = card.querySelector<HTMLDetailsElement>('details.odds-detail')!;
    expect(details.open).toBe(false);
    expect(details.previousElementSibling!.classList.contains('odds')).toBe(true);
    const summary = details.querySelector('summary')!;
    expect(text(summary)).toBe('How the odds are counted');
    expect(summary.tabIndex === 0 || summary.tagName === 'SUMMARY').toBe(true);
    expect(text(details.querySelector('.detail'))).toBe(step.odds_detail);
    summary.click();
    expect(details.open).toBe(true);

    // In the preview, one disclosure per step with a detail, each Rust's.
    const planning = fixtureView('craft-planning');
    const steps = planning.craft.planning!.preview!.route!.steps;
    const p = await render(planning);
    const items = [...p.root.querySelectorAll('.route ol.steps > li')];
    expect(items.map((li) => li.querySelector('details.odds-detail') !== null)).toEqual(steps.map((s) => s.odds_detail !== null));
    expect([...p.root.querySelectorAll<HTMLDetailsElement>('details.odds-detail')].every((d) => !d.open)).toBe(true);

    // Negative control: no detail, no disclosure.
    const none = fixtureView('craft-guiding');
    none.craft.guiding!.step!.step.odds_detail = null;
    const n = await render(none);
    expect(n.root.querySelector('.guide .card details.odds-detail')).toBeNull();
  });

  it('route_chance_shows_the_short_form_only', async () => {
    // The route's chance line is the short form, the same words the route
    // select carries for it, but a certain route says it always finishes
    // (Rust's `chance_words`); the rest is the closed disclosure under it.
    let seen = 0;
    for (const name of [...CRAFT_FIXTURE_NAMES, ...COST_FIXTURE_NAMES]) {
      const view = fixtureView(name);
      const preview = view.craft.planning?.preview;
      if (!preview?.route) continue;
      const { root } = await render(view);
      const line = text(root.querySelector('.route .chance .line'));
      expect(line, name).toBe(preview.route.chance_words);
      const short = preview.route.chance;
      expect(short, name).toMatch(/^(~\d+(\.\d)?%|under 1%|certain|no chance|chance unknown)$/);
      expect(line, name).toBe(short === 'certain' ? line : short);
      if (short === 'certain') expect(line, name).toMatch(/^always finishes( \(misses are retried\))?$/);
      const number = preview.route_number;
      if (number !== null && preview.routes.length > 0) {
        expect(preview.routes.find((r) => r.number === number)!.chance, name).toBe(short);
      }
      const details = root.querySelector<HTMLDetailsElement>('.route details.chance-detail')!;
      expect(details.open, name).toBe(false);
      expect(text(details.querySelector('.detail')), name).toBe(preview.route.chance_detail);
      expect(text(details.querySelector('summary')), name).toBe(
        line === 'chance unknown' ? 'Why the chance is unknown' : 'How the chance is counted',
      );
      seen++;
    }
    expect(seen).toBeGreaterThan(10);
  }, EVERY_FIXTURE_MS);

  it('craft_of_exile_link_sends_its_command_without_a_url', async () => {
    for (const name of ['empty', 'craft-planning', 'craft-guiding']) {
      const { root, bridge } = await render(fixtureView(name));
      const link = button(root, 'Explore more crafting on Craft of Exile')!;
      // A native button, said to open the web browser, holding no address.
      expect(link.tagName, name).toBe('BUTTON');
      expect(link.getAttribute('type'), name).toBe('button');
      expect(link.closest('a'), name).toBeNull();
      expect(text(root.querySelector(`#${link.getAttribute('aria-describedby')}`)), name).toBe(
        'Opens Craft of Exile in your web browser',
      );
      expect(link.querySelector('svg')?.getAttribute('aria-hidden'), name).toBe('true');
      expect(link.outerHTML, name).not.toMatch(/https?:|href|craftofexile/i);
      expect(link.classList.contains('primary'), name).toBe(false);

      const open = vi.spyOn(window, 'open').mockImplementation(() => null);
      const before = window.location.href;
      click(link);
      expect(bridge.calls, name).toEqual([{ name: 'open_craft_of_exile', args: {} }]);
      expect(open, name).not.toHaveBeenCalled();
      expect(window.location.href, name).toBe(before);
      open.mockRestore();
    }

    // Inside the app, the command goes out with no argument at all.
    const asked: Array<[string, unknown]> = [];
    mockIPC((cmd, payload) => {
      asked.push([cmd, payload]);
      return undefined;
    });
    await tauriBridge().command('open_craft_of_exile', {});
    expect(asked).toEqual([['open_craft_of_exile', {}]]);
  });

  // Measured at most 4181 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, tests of this kind timed out
  // at vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('no_page_renders_an_external_link', { timeout: 25_000 }, async () => {
    const outside = /^(?:[a-z][a-z0-9+.-]*:|\/\/)/i;
    const check = (root: Element, name: string) => {
      for (const el of root.querySelectorAll('[href], [src], [action], [formaction]')) {
        for (const attr of ['href', 'src', 'action', 'formaction']) {
          const value = el.getAttribute(attr);
          if (value !== null) expect(value, `${name}: ${el.tagName} ${attr}`).not.toMatch(outside);
        }
      }
      expect(root.querySelectorAll('a[href], [target], form, iframe').length, name).toBe(0);
      expect(root.innerHTML, name).not.toMatch(/https?:\/\//i);
    };
    const open = vi.spyOn(window, 'open').mockImplementation(() => null);
    const before = window.location.href;

    // The main window in every state, every disclosure opened, every button pressed.
    for (const name of FIXTURE_NAMES) {
      const r = await render(fixtureView(name));
      check(r.root, name);
      for (const details of r.root.querySelectorAll('details')) details.open = true;
      check(r.root, `${name} opened`);
      for (const b of r.root.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')) click(b);
      check(r.root, `${name} pressed`);
    }
    // The overlay, over the states a craft goes through.
    for (const name of ['overlay-active', ...CRAFT_FIXTURE_NAMES]) {
      const r = await renderComponent(Overlay, { bridge: fakeBridge(fixtureView(name)) }, () => true);
      mounted.push(r);
      check(r.root, `overlay ${name}`);
    }
    expect(open).not.toHaveBeenCalled();
    expect(window.location.href).toBe(before);
  });
});

// Since 1.0.2 (`crafting-helper-1-0-2-fracture`): the fracture offer in the
// Route part (`ui-design.md` § "Short odds, the cost and the
// fractured base", the fracture offer) and the better route above the
// guiding card (§ "Mode guiding", A better route). Every word is Rust's; the
// page draws them only when the view carries them, and keeps no state.

/** Every part the fracture offer draws, by class. */
const OFFER_PARTS = '.fracture-offer, .offer-odds, .offer-targets, .offer-miss, .offer-detail, .offer-routes';
/** Every part the better route draws, by class. */
const PROPOSAL_PARTS = '.proposal, .proposal-column, .proposal-note';

/** Every part an offer to mark a modifier draws, by class. */
const MARK_PARTS = '.mark-offer, .mark-fact, .mark-note';

/** The fixtures in mode planning. */
const PLANNING_FIXTURES = FIXTURE_NAMES.filter((name) => fixtureView(name).craft.mode === 'planning');

describe('the fracture offer and the better route', () => {
  it('no_fracture_offer_draws_nothing_baseline', { timeout: 30_000 }, async () => {
    // A preview without `fracture_offer` draws nothing of it: no block, no
    // label, no Preview button. The ring of `craft-planning` (two or three
    // modifiers, a listed route) is one of them.
    const without = PLANNING_FIXTURES.filter((name) => fixtureView(name).craft.planning!.preview?.fracture_offer === undefined);
    expect(without).toContain('craft-planning');
    expect(without.length).toBeGreaterThan(10);
    const check = (root: Element, name: string) => {
      expect(root.querySelectorAll(OFFER_PARTS), name).toHaveLength(0);
      expect(text(root), name).not.toContain('Fracture this item');
      expect([...root.querySelectorAll('button')].filter((b) => text(b).startsWith('Preview Route')), name).toEqual([]);
    };
    for (const name of without) check((await render(fixtureView(name))).root, name);

    // The same preview with and without the key: taking it out leaves the
    // route select, the recommendation and the route as they are.
    const view = fixtureView('craft-reroll-choice');
    delete view.craft.planning!.preview!.fracture_offer;
    const { root } = await render(view);
    check(root, 'craft-reroll-choice without the offer');
    const p = view.craft.planning!.preview!;
    const select = labelled<HTMLSelectElement>(root.querySelector('.route')!, 'Route')!;
    expect(select.value).toBe(p.route!.blueprint);
    expect([...select.options].map((o) => o.value)).toEqual(p.routes.map((r) => r.blueprint));
  });

  it('no_proposal_draws_nothing_baseline', { timeout: 30_000 }, async () => {
    // A guide without `proposal` draws nothing of it: no block, no heading,
    // no Keep or Switch button, and the guiding layout as before (the
    // Current step first, the mode's heading the item's title).
    // The offers to mark a modifier have a Keep of their own and the same
    // layout (their own tests below).
    const without = GUIDING_FIXTURES.filter((name) => {
      const g = fixtureView(name).craft.guiding!;
      return g.proposal === undefined && g.mark_offer === undefined && g.last_resort_offer === undefined;
    });
    expect(without).toContain('craft-guiding');
    expect(without.length).toBeGreaterThan(5);
    const check = (root: Element, name: string) => {
      expect(root.querySelectorAll(PROPOSAL_PARTS), name).toHaveLength(0);
      // In the craft area: the status line of a view that raised one says it.
      expect(text(root.querySelector('.craft')), name).not.toContain('A better route');
      expect(button(root, 'Keep this route'), name).toBeUndefined();
      expect(button(root, 'Switch to this route'), name).toBeUndefined();
      expect(root.querySelector('.craft[data-proposal="true"]'), name).toBeNull();
      expect(root.querySelector('.craft .scroll')!.firstElementChild!.classList.contains('left'), name).toBe(true);
    };
    for (const name of without) check((await render(fixtureView(name))).root, name);

    // The better route's own fixture with the key taken out: the guide as it
    // would be without the proposal.
    const view = fixtureView('craft-better-route');
    delete view.craft.guiding!.proposal;
    const { root } = await render(view);
    check(root, 'craft-better-route without the proposal');
    expect(text(root.querySelector('.craft [data-mode-heading]'))).toBe('Grim Flight');
  });

  it('fracture_offer_shows_the_gamble_and_its_odds', { timeout: 15_000 }, async () => {
    // `craft-reroll-choice`: a rare with four modifiers the orb can fracture,
    // one of them a target, the cost off. The offer sits under the chance
    // and average uses, above From a fractured base and the route's
    // targets, and reads as a gamble: the label, Rust's odds and sentence,
    // each target with its own share, what a miss leaves, how the odds are
    // counted on demand, then one row per route that begins with the
    // fracture, in route-number order.
    const view = fixtureView('craft-reroll-choice');
    const offer = view.craft.planning!.preview!.fracture_offer!;
    expect(offer.routes.length).toBeGreaterThan(1);
    const { root } = await render(view);
    const part = root.querySelector('.route')!;
    const block = part.querySelector('.fracture-offer')!;
    expect(block.getAttribute('role')).toBe('group');
    expect(text(document.getElementById(block.getAttribute('aria-labelledby')!))).toBe('Fracture this item');
    expect(text(block.querySelector('.offer-answer'))).toBe(`${offer.odds} ${offer.text}`);
    expect(text(block.querySelector('.offer-odds'))).toBe(offer.odds);
    expect(block.querySelector('.offer-answer')!.getAttribute('data-known')).toBe('true');
    expect(texts(block, '.offer-target')).toEqual(offer.targets.map((t, i) => `${i > 0 ? '· ' : ''}${t.text} ${t.odds}`));
    expect(offer.miss).not.toBeNull();
    expect(text(block.querySelector('.offer-miss'))).toBe(offer.miss);
    const details = block.querySelector<HTMLDetailsElement>('details.offer-detail')!;
    expect(details.open).toBe(false);
    expect(text(details.querySelector('summary'))).toBe('How the odds are counted');
    expect(text(details.querySelector('.detail'))).toBe(offer.detail);
    expect(offer.detail).toContain('simulator (Craft of Exile 2), not measured in game');
    // Each route row in the route select's own words, then its Preview button.
    expect(texts(block, '.offer-route')).toEqual(offer.routes.map((r) => `Route ${r.number} · ${r.chance} Preview Route ${r.number}`));
    const options = [...labelled<HTMLSelectElement>(part, 'Route')!.options].map((o) => text(o));
    // (the select adds ` · recommended` after the recommended one's chance)
    for (const r of offer.routes) {
      const words = `Route ${r.number} · ${r.chance}`;
      expect(options.filter((o) => o === words || o === `${words} · recommended`), words).toHaveLength(1);
    }
    // A gamble, not our recommendation: no accent, no recommended mark.
    expect(block.querySelectorAll('.btn.primary')).toHaveLength(0);
    expect(text(block)).not.toContain('recommended');
    // The keyboard reaches its disclosure, then each Preview button.
    expect([...block.querySelectorAll('summary, button')].map((el) => el.tagName)).toEqual(['SUMMARY', ...offer.routes.map(() => 'BUTTON')]);
    // Where it sits: under the chance, above the fractured base, the targets and the steps.
    const at = (sel: string) => part.querySelector(sel)!;
    const before = (a: Element, b: Element) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;
    expect(before(at('.average-uses'), block)).toBe(true);
    for (const sel of ['.fractured-base', '.route-targets', 'ol.steps']) expect(before(block, at(sel)), sel).toBe(true);
    // The cost on (`cost-compared`): under the cost block, above the fractured base.
    const compared = await render(fixtureView('cost-compared'));
    const order = [...compared.root.querySelectorAll('.route .cost, .route .fracture-offer, .route .fractured-base')].map((el) => el.classList[0]);
    expect(order).toEqual(['cost', 'fracture-offer', 'fractured-base']);

    // Rust's other forms: the route already previewed says so in place of
    // its button; no miss line when every modifier it can fracture is a
    // target; where Rust gives the odds as unknown, its reason in words.
    const other = fixtureView('craft-reroll-choice');
    const o = other.craft.planning!.preview!.fracture_offer!;
    o.routes[1].previewed = true;
    o.miss = null;
    o.odds = 'odds unknown';
    o.text = 'whether a Fracturing Orb fractures a target: no modifier the orb can fracture.';
    const r = await render(other);
    const b = r.root.querySelector('.fracture-offer')!;
    const rows = [...b.querySelectorAll('.offer-route')];
    expect(text(rows[1])).toBe(`Route ${o.routes[1].number} · ${o.routes[1].chance} previewed`);
    expect(rows[1].querySelector('button')).toBeNull();
    expect(button(b, `Preview Route ${o.routes[0].number}`)).toBeDefined();
    expect(b.querySelector('.offer-miss')).toBeNull();
    expect(b.querySelector('.offer-answer')!.getAttribute('data-known')).toBe('false');
    expect(text(b.querySelector('.offer-detail summary'))).toBe('Why the odds are unknown');
  });

  it('fracture_offer_button_sends_choose_route', { timeout: 15_000 }, async () => {
    // A Preview button sends the route select's own command with that
    // route's blueprint, and nothing else; focus moves to the route select,
    // which Rust's next view sets to that route, whose row then says
    // "previewed".
    const view = fixtureView('craft-reroll-choice');
    const p = view.craft.planning!.preview!;
    const chosen = p.fracture_offer!.routes.find((r) => !r.previewed && r.blueprint !== p.route!.blueprint)!;
    const { root, bridge } = await render(view);
    const preview = button(root.querySelector('.fracture-offer')!, `Preview Route ${chosen.number}`)!;
    expect(preview.classList.contains('primary')).toBe(false);
    click(preview);
    expect(bridge.calls).toEqual([{ name: 'choose_route', args: { blueprint: chosen.blueprint } }]);
    await settle();
    const select = labelled<HTMLSelectElement>(root.querySelector('.route')!, 'Route')!;
    expect(document.activeElement).toBe(select);

    const next = fixtureView('craft-reroll-choice');
    const q = next.craft.planning!.preview!;
    q.route!.blueprint = chosen.blueprint;
    q.route_number = chosen.number;
    for (const r of q.fracture_offer!.routes) r.previewed = r.blueprint === chosen.blueprint;
    bridge.pushView(next);
    await settle();
    expect(select.value).toBe(chosen.blueprint);
    const row = [...root.querySelectorAll('.fracture-offer .offer-route')].find((li) => text(li).startsWith(`Route ${chosen.number} `))!;
    expect(text(row.querySelector('.previewed'))).toBe('previewed');
    expect(button(root.querySelector('.fracture-offer')!, `Preview Route ${chosen.number}`)).toBeUndefined();
    expect(bridge.calls).toHaveLength(1);
  });

  /**
   * `craft-better-route`'s proposal with a fracture alternative put first, as
   * Rust would send one: three columns, the fracture as likely as the other
   * route and first by the engine's order, so it alone carries the mark.
   */
  function withFracture(name: string): View {
    const view = fixtureView(name);
    const p = view.craft.guiding!.proposal!;
    const gained = p.gained[0].text;
    const mark = p.alternatives[0].mark;
    p.alternatives[0].mark = null;
    p.alternatives.unshift({
      ...p.alternatives[0],
      blueprint: 'fracture-first',
      kind: 'fracture',
      title: `Fracture ${gained}`,
      mark,
      better: 'More likely',
      chance: 'certain',
      first_step: `Fracturing Orb: fracture ${gained}`,
      odds: '~25%',
      text: `that a Fracturing Orb fractures ${gained}; ~50% that it fractures a target.`,
      detail: 'Each modifier it can fracture is taken as equally likely: simulator (Craft of Exile 2), not measured in game.',
    });
    p.lead = `Best: Fracture ${gained}, always finishes, against ${p.current.chance} to finish this route.`;
    return view;
  }

  /** Each element child's first class, in order: a column's rows. */
  const rowsOf = (el: Element): string[] => [...el.children].map((child) => child.classList[0]);

  it('proposal_shows_the_routes_side_by_side', { timeout: 15_000 }, async () => {
    // `craft-better-route`: a hit gained the harder of the two targets it
    // aimed at, and another route from the item now is more likely than
    // finishing this one. Above the Current step and Item now, a group
    // headed "A better route": Rust's sentence, then the current route and
    // each alternative side by side, each column the same rows in the same
    // order, then Rust's note.
    const view = fixtureView('craft-better-route');
    const p = view.craft.guiding!.proposal!;
    const { root } = await render(view);
    const craft = root.querySelector('.craft')!;
    expect(craft.getAttribute('data-proposal')).toBe('true');
    const block = craft.querySelector('.proposal')!;
    expect(block.getAttribute('role')).toBe('group');
    const heading = document.getElementById(block.getAttribute('aria-labelledby')!)!;
    expect(heading.tagName).toBe('H2');
    expect(text(heading)).toBe('A better route');
    expect(text(block.querySelector('.proposal-text'))).toBe(p.text);
    expect(text(block.querySelector('.proposal-note'))).toBe(p.note);
    // First in the craft area's scroll, before both columns.
    const scroll = craft.querySelector('.scroll')!;
    expect(scroll.firstElementChild!.contains(block)).toBe(true);
    expect(block.compareDocumentPosition(craft.querySelector('.guide')!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // It does not take focus when it appears.
    expect(block.contains(document.activeElement)).toBe(false);

    const data = [p.current, ...p.alternatives];
    const columns = [...block.querySelectorAll('.proposal-column')];
    expect(columns).toHaveLength(data.length);
    expect(columns.map((c) => c.getAttribute('data-kind'))).toEqual(['current', ...p.alternatives.map((a) => a.kind)]);
    for (const [i, column] of columns.entries()) {
      const c = data[i];
      expect(column.querySelector('h3')!.id).toBeTruthy();
      expect(text(column.querySelector('h3'))).toBe(c.title);
      // The cost off: the Cost row stays, saying so (Rust's `cost_off`).
      expect(rowsOf(column)).toEqual(['column-title', 'column-better', 'column-chance', 'column-cost', 'column-uses', 'column-first-step', 'column-action']);
      expect(text(column.querySelector('.column-chance .label'))).toBe('Chance');
      // The Chance row in Rust's words: a certain route says it always
      // finishes; the short form stays the sentences'.
      expect(text(column.querySelector('.column-chance .line'))).toBe(c.chance_words);
      expect(c.chance_words).toBe(c.chance === 'certain' ? 'always finishes (misses are retried)' : c.chance);
      const chance = column.querySelector<HTMLDetailsElement>('.column-chance details')!;
      expect(chance.open).toBe(false);
      expect(text(chance.querySelector('summary'))).toBe('How the chance is counted');
      expect(text(chance.querySelector('.detail'))).toBe(c.chance_detail);
      // The average uses folded, closed (the list can run long): the
      // summary names Rust's basis; opened, one line a currency or omen,
      // as Rust listed them.
      const uses = column.querySelector<HTMLDetailsElement>('.column-uses details')!;
      expect(uses.open).toBe(false);
      expect(c.uses_basis).toBe('to finish');
      expect(text(uses.querySelector('summary'))).toBe(`Average uses, ${c.uses_basis}`);
      expect(c.average_uses.length).toBeGreaterThan(1);
      expect(texts(uses, '.uses-list li')).toEqual(c.average_uses.map((u) => `${u.count} ${u.name}`));
      expect(text(column.querySelector('.column-first-step'))).toBe(`First step ${c.first_step}`);
      // With the cost off, no amounts: the label and Rust's line saying
      // the cost is off and which setting turns it on.
      expect(column.querySelector('.cost-line')).toBeNull();
      expect(p.cost_off).toBe('Off. Turn on Show average cost in Settings to see the least it can cost and the average to finish.');
      const off = column.querySelector('.column-cost .cost-off')!;
      expect(text(off)).toBe(`Cost ${p.cost_off}`);
      expect(text(off.querySelector('.label'))).toBe('Cost');
    }

    // Three columns, a fracture alternative among them: every column gains
    // the Fracture row, filled in the fracture column alone, with the gamble
    // and how its odds are counted on demand.
    const three = withFracture('craft-better-route');
    const q = three.craft.guiding!.proposal!;
    const r = await render(three);
    const cols = [...r.root.querySelectorAll('.proposal .proposal-column')];
    expect(cols).toHaveLength(3);
    expect(cols.map((c) => text(c.querySelector('h3')))).toEqual([q.current.title, ...q.alternatives.map((a) => a.title)]);
    const rowSets = new Set(cols.map((c) => rowsOf(c).join(' ')));
    expect([...rowSets]).toEqual(['column-title column-better column-chance column-cost column-uses column-first-step column-fracture column-action']);
    const fracture = q.alternatives[0];
    expect(text(cols[1].querySelector('.column-fracture .label'))).toBe('Fracture');
    expect(text(cols[1].querySelector('.gamble-odds'))).toBe(fracture.odds);
    expect(text(cols[1].querySelector('.gamble-line'))).toBe(`Fracture ${fracture.odds} ${fracture.text}`);
    const gamble = cols[1].querySelector<HTMLDetailsElement>('.column-fracture details')!;
    expect(gamble.open).toBe(false);
    expect(text(gamble.querySelector('summary'))).toBe('How the odds are counted');
    expect(text(gamble.querySelector('.detail'))).toBe(fracture.detail);
    for (const i of [0, 2]) expect(text(cols[i].querySelector('.column-fracture')), `column ${i}`).toBe('');
    // The keyboard order is the reading order, column by column, current
    // first: each column's disclosures (the chance, the average uses, a
    // fracture column's odds), then its button.
    const order = [...r.root.querySelectorAll('.proposal summary, .proposal button')].map(
      (el) => `${cols.findIndex((c) => c.contains(el))} ${text(el)}`,
    );
    expect(order).toEqual([
      '0 How the chance is counted',
      '0 Average uses, to finish',
      '0 Keep this route',
      '1 How the chance is counted',
      '1 Average uses, to finish',
      '1 How the odds are counted',
      '1 Switch to this route',
      '2 How the chance is counted',
      '2 Average uses, to finish',
      '2 Switch to this route',
    ]);
  });

  it('proposal_says_better_in_words', { timeout: 15_000 }, async () => {
    // Each alternative says why it is better in Rust's words, in the row
    // under its title; the current column's row holds Rust's neutral
    // `current_line` (the owner, 2026-12-21: an empty row read as a gap).
    // Nothing in the block takes the accent: the app proposes, the player
    // chooses.
    for (const name of ['craft-better-route', 'cost-better-route']) {
      const view = withFracture(name);
      const p = view.craft.guiding!.proposal!;
      const { root } = await render(view);
      const block = root.querySelector('.proposal')!;
      const columns = [...block.querySelectorAll('.proposal-column')];
      expect(p.current_line, name).toBe('The route you are on.');
      expect(text(columns[0].querySelector('.column-better')), name).toBe(p.current_line);
      expect(columns[0].querySelector('.column-better')!.getAttribute('data-current'), name).toBe('true');
      for (const [i, alt] of p.alternatives.entries()) {
        // The verdict alone, no colon, nothing after it.
        expect(alt.better, name).toMatch(/^(More likely|Cheaper|More likely and cheaper)$/);
        expect(text(columns[i + 1].querySelector('.column-better')), name).toBe(alt.better);
      }
      expect(block.querySelectorAll('.btn.primary'), name).toHaveLength(0);
      expect(text(block), name).not.toContain('recommended');
    }
    // Negative control: Rust's better words, not the page's, so a changed
    // sentence shows as sent.
    const view = fixtureView('craft-better-route');
    view.craft.guiding!.proposal!.alternatives[0].better = 'Cheaper';
    const { root } = await render(view);
    expect(text(root.querySelectorAll('.proposal .column-better')[1])).toBe('Cheaper');
  });

  it('proposal_names_and_marks_the_best', { timeout: 15_000 }, async () => {
    // Rust's lead line under the heading names the best alternative, before
    // the sentence on what was gained; the best alternative comes first
    // after the current route, its mark a word tag beside its title (not in
    // the heading), and its Switch is described by both. One column alone
    // is marked. `cost-better-route-fracture`: the other route, some 25
    // Exalted Orbs per finished item, before fracturing first (some 144).
    for (const [name, mark] of [
      ['cost-better-route-fracture', 'Cheapest'],
      ['cost-better-route', 'Most likely'],
      ['craft-better-route', 'Most likely'],
    ] as const) {
      const view = fixtureView(name);
      const p = view.craft.guiding!.proposal!;
      expect(p.lead, name).toMatch(/^Best: /);
      const { root } = await render(view);
      const block = root.querySelector('.proposal')!;
      const lead = block.querySelector('.proposal-lead')!;
      expect(text(lead), name).toBe(p.lead);
      expect(lead.previousElementSibling!.tagName, name).toBe('H2');
      expect(lead.nextElementSibling!.classList.contains('proposal-text'), name).toBe(true);
      const columns = [...block.querySelectorAll('.proposal-column')];
      expect(p.alternatives[0].mark, name).toBe(mark);
      expect(p.alternatives.slice(1).every((a) => a.mark === null), name).toBe(true);
      expect(p.lead.startsWith(`Best: ${p.alternatives[0].title}, `), name).toBe(true);
      const marks = [...block.querySelectorAll('.column-mark')];
      expect(marks.map((m) => text(m)), name).toEqual([mark]);
      expect(columns[1].contains(marks[0]), name).toBe(true);
      expect(columns[1].getAttribute('data-best'), name).toBe('true');
      expect(marks[0].classList.contains('tag'), name).toBe(true);
      expect(text(columns[1].querySelector('h3')), name).toBe(p.alternatives[0].title);
      expect(columns[1].querySelector('h3')!.contains(marks[0]), name).toBe(false);
      const ids = button(columns[1], 'Switch to this route')!.getAttribute('aria-describedby')!.split(' ');
      expect(ids.map((id) => text(document.getElementById(id))), name).toEqual([p.alternatives[0].title, mark]);
      for (const i of [0, 2]) {
        if (columns[i] === undefined) continue;
        expect(columns[i].querySelector('.column-mark'), `${name} column ${i}`).toBeNull();
        expect(columns[i].getAttribute('data-best'), `${name} column ${i}`).toBeNull();
      }
    }
    const fracture = fixtureView('cost-better-route-fracture').craft.guiding!.proposal!;
    expect(fracture.alternatives.map((a) => a.kind)).toEqual(['route', 'fracture']);
    expect(fracture.lead).toMatch(/^Best: Another route from this item, 3 Chaos, \d Exalted against 1 Divine, [\w, ]+ per finished item\.$/);
    // Negative control: Rust's mark and lead, not the page's, shown as sent.
    const view = fixtureView('cost-better-route-fracture');
    const p = view.craft.guiding!.proposal!;
    p.alternatives[0].mark = 'Cheapest, less likely';
    p.lead = 'Best: a lead Rust wrote.';
    const { root } = await render(view);
    expect(texts(root, '.proposal .column-mark')).toEqual(['Cheapest, less likely']);
    expect(text(root.querySelector('.proposal-lead'))).toBe('Best: a lead Rust wrote.');
  });

  it('proposal_switch_sends_switch_route', { timeout: 15_000 }, async () => {
    // Each alternative's Switch sends `switch_route` with its own
    // blueprint, described by its column's title (and the best one's mark
    // after it, `proposal_names_and_marks_the_best`). The block stays as it is
    // until Rust's next view: refused, the view keeps it and focus stays on
    // the button; switched, it is gone and focus moves to the Current
    // step's heading.
    const view = withFracture('craft-better-route');
    const p = view.craft.guiding!.proposal!;
    const { root, bridge } = await render(view);
    const columns = () => [...root.querySelectorAll('.proposal .proposal-column')];
    for (const [i, alt] of p.alternatives.entries()) {
      const sw = button(columns()[i + 1], 'Switch to this route')!;
      expect(sw.classList.contains('primary')).toBe(false);
      const described = sw.getAttribute('aria-describedby')!.split(' ').map((id) => text(document.getElementById(id)));
      expect(described).toEqual(alt.mark === null ? [alt.title] : [alt.title, alt.mark]);
      click(sw);
      expect(bridge.calls.at(-1)).toEqual({ name: 'switch_route', args: { blueprint: alt.blueprint } });
    }
    expect(bridge.calls).toHaveLength(p.alternatives.length);
    expect(root.querySelector('.proposal')).not.toBeNull();

    // Refused: Rust's view keeps the proposal and says why in the status line.
    const sw = button(columns()[1], 'Switch to this route')!;
    sw.focus();
    click(sw);
    const refused = withFracture('craft-better-route');
    refused.status = { kind: 'error', text: "! Can't switch route: the engine cannot start it on this item." };
    bridge.pushView(refused);
    await settle();
    expect(root.querySelector('.proposal')).not.toBeNull();
    expect(document.activeElement).toBe(button(columns()[1], 'Switch to this route'));

    // Switched: the guide on the new route, the history cleared, no proposal.
    const again = button(columns()[1], 'Switch to this route')!;
    again.focus();
    click(again);
    const switched = fixtureView('craft-better-route');
    delete switched.craft.guiding!.proposal;
    switched.craft.guiding!.history = [];
    bridge.pushView(switched);
    await settle();
    expect(root.querySelector('.proposal')).toBeNull();
    expect(root.querySelector('.craft')!.getAttribute('data-proposal')).toBeNull();
    expect(document.activeElement).toBe(root.querySelector('.craft [data-mode-heading]'));
  });

  it('proposal_keep_sends_keep_route', { timeout: 15_000 }, async () => {
    // Keep this route, in the current column, sends `keep_route {}`; Rust's
    // next view has no proposal, and focus moves to the Current step's
    // heading.
    const view = fixtureView('craft-better-route');
    const p = view.craft.guiding!.proposal!;
    const { root, bridge } = await render(view);
    const current = root.querySelector('.proposal .proposal-column')!;
    const keep = button(current, 'Keep this route')!;
    expect(keep.classList.contains('primary')).toBe(false);
    expect(text(document.getElementById(keep.getAttribute('aria-describedby')!))).toBe(p.current.title);
    keep.focus();
    click(keep);
    expect(bridge.calls).toEqual([{ name: 'keep_route', args: {} }]);
    expect(root.querySelector('.proposal')).not.toBeNull();
    const kept = fixtureView('craft-better-route');
    delete kept.craft.guiding!.proposal;
    kept.status = { kind: 'info', text: 'Kept the current route.' };
    bridge.pushView(kept);
    await settle();
    expect(root.querySelector('.proposal')).toBeNull();
    expect(document.activeElement).toBe(root.querySelector('.craft [data-mode-heading]'));

    // Negative control: the next outcome clearing it, with no button
    // pressed, moves no focus.
    const other = await render(fixtureView('craft-better-route'));
    const end = button(other.root.querySelector('.end-bar')!, 'End craft')!;
    end.focus();
    const cleared = fixtureView('craft-better-route');
    delete cleared.craft.guiding!.proposal;
    other.bridge.pushView(cleared);
    await settle();
    expect(other.root.querySelector('.proposal')).toBeNull();
    expect(document.activeElement).toBe(end);
  });

  it('mark_offer_shows_what_it_frees_the_risk_and_the_cost', { timeout: 30_000 }, async () => {
    // Baseline: a guide without `mark_offer` draws nothing of it.
    const offers = (name: string) => {
      const g = fixtureView(name).craft.guiding!;
      return [g.mark_offer, g.last_resort_offer].filter((o) => o !== undefined).length;
    };
    const bare = GUIDING_FIXTURES.filter((name) => offers(name) === 0);
    expect(bare.length).toBeGreaterThan(5);
    for (const name of bare) {
      const { root } = await render(fixtureView(name));
      expect(root.querySelectorAll(MARK_PARTS), name).toHaveLength(0);
      expect(button(root, 'Mark it and go on'), name).toBeUndefined();
    }

    // `craft-mark-offer`: the cost off. Every line is Rust's, in its order,
    // the block above the columns, scrolling as one with them.
    const view = fixtureView('craft-mark-offer');
    const o = view.craft.guiding!.mark_offer!;
    const { root } = await render(view);
    const block = root.querySelector('.mark-offer')!;
    expect(block.getAttribute('role')).toBe('group');
    expect(text(document.getElementById(block.getAttribute('aria-labelledby')!))).toBe('Mark the missed modifier');
    expect(text(block.querySelector('.mark-lead'))).toBe(o.lead);
    const facts = (b: Element) =>
      [...b.querySelectorAll('.mark-fact')].map((f) => [text(f.querySelector('.label')), texts(f, '.line')]);
    expect(facts(block)).toEqual([
      ['Frees', [o.frees]],
      ['Then', [o.retry]],
      ['Risk', o.risks.map((r) => r.text)],
      ['Last', [o.last]],
      ['Final', [o.warning]],
      ['Cost', [o.cost_off]],
    ]);
    // Since 1.0.5 what cannot be undone is in the warning ink, alone here.
    expect(texts(block, '[data-warning="true"]')).toEqual([o.warning]);
    expect(text(block.querySelector('.mark-note'))).toBe(o.note);
    expect(root.querySelector('.craft')!.getAttribute('data-proposal')).toBe('true');
    expect(root.querySelector('.whole')!.firstElementChild!.contains(block)).toBe(true);
    // Never a bare "the mark" the player could take for another one.
    expect(text(block)).not.toMatch(/\bthe mark\b/i);

    // The cost on: both ways to finish, what each counts opened on demand; a
    // chance to lose the Forgemark in the warning ink, as the final warning.
    const costed = fixtureView('craft-mark-offer');
    costed.prices = fixtureView('prices-ready').prices;
    const c = costed.craft.guiding!.mark_offer!;
    delete c.cost_off;
    c.marked = { label: 'With the Forgemark', text: 'at least 1 Chaos, 1 Exalted per finished item', detail: ['Not counting 1 Auric Gold (no price).'] };
    c.kept = { label: 'This route without it', text: '1 Chaos, 4 Exalted per finished item', detail: [] };
    c.risks = [{ text: 'Orb of Annulment may take the Forgemark 1 in 4 (~25%): it.', warning: true }];
    const on = (await render(costed)).root.querySelector('.mark-offer')!;
    expect(texts(on, '.mark-cost .cost-entry')).toEqual([
      'With the Forgemark: at least 1 Chaos, 1 Exalted per finished item',
      'This route without it: 1 Chaos, 4 Exalted per finished item',
    ]);
    const counted = [...on.querySelectorAll<HTMLDetailsElement>('.mark-cost details')];
    expect(counted).toHaveLength(1);
    expect(counted[0].open).toBe(false);
    expect(text(counted[0].querySelector('summary'))).toBe('What it counts');
    expect(texts(counted[0], 'p')).toEqual(c.marked.detail);
    expect(texts(on, '[data-warning="true"]')).toEqual([c.risks[0].text, c.warning]);

    // The cost on and the prices not read: the prices' own line.
    const unread = fixtureView('craft-mark-offer');
    unread.prices = fixtureView('prices-none').prices;
    delete unread.craft.guiding!.mark_offer!.cost_off;
    const none = (await render(unread)).root.querySelector('.mark-offer')!;
    expect(facts(none).at(-1)).toEqual(['Cost', [unread.prices!.line]]);

    // With a better route too: it comes first, in the same scroll.
    const both = fixtureView('craft-better-route');
    both.craft.guiding!.mark_offer = o;
    const slots = (await render(both)).root.querySelectorAll('.whole > .proposal-slot');
    expect([...slots].map((s) => s.firstElementChild!.className.split(' ')[0])).toEqual(['proposal', 'mark-offer']);
  });

  it('mark_offer_sends_its_choice_and_places_focus', { timeout: 15_000 }, async () => {
    const view = fixtureView('craft-mark-offer');
    const { root, bridge } = await render(view);
    const title = root.querySelector('.mark-offer h2')!;
    const [mark, keep] = [...root.querySelectorAll<HTMLButtonElement>('.mark-offer button')];
    expect([text(mark), text(keep)]).toEqual(['Mark it and go on', 'Keep this route']);
    for (const b of [mark, keep]) {
      expect(b.classList.contains('primary')).toBe(false);
      expect(b.getAttribute('aria-describedby')).toBe(title.id);
    }

    // Refused: everything stays, focus on the button.
    mark.focus();
    click(mark);
    expect(bridge.calls).toEqual([
      { name: 'switch_route', args: { blueprint: view.craft.guiding!.mark_offer!.blueprint } },
    ]);
    const refused = fixtureView('craft-mark-offer');
    refused.status = { kind: 'error', text: "! Can't switch route: the engine cannot start it on this item." };
    bridge.pushView(refused);
    await settle();
    expect(document.activeElement).toBe(button(root, 'Mark it and go on'));

    // Taken: the mark step, the focus on its heading; its instruction names
    // the currency and asks for a grab.
    click(button(root, 'Mark it and go on')!);
    const taken = fixtureView('craft-mark-step');
    bridge.pushView(taken);
    await settle();
    expect(root.querySelector('.mark-offer')).toBeNull();
    expect(document.activeElement).toBe(root.querySelector('.craft [data-mode-heading]'));
    const said = text(root.querySelector('.card .instruction'));
    expect(said).toBe(taken.craft.guiding!.step!.step.instruction);
    expect(said).toMatch(/^Auric Gold on .+ which becomes a Greater Forgemark; then grab the item$/);

    // Kept.
    const other = await render(fixtureView('craft-mark-offer'));
    const k = button(other.root, 'Keep this route')!;
    k.focus();
    click(k);
    expect(other.bridge.calls).toEqual([{ name: 'keep_route', args: {} }]);
    const kept = fixtureView('craft-mark-offer');
    delete kept.craft.guiding!.mark_offer;
    other.bridge.pushView(kept);
    await settle();
    expect(document.activeElement).toBe(other.root.querySelector('.craft [data-mode-heading]'));

    // Negative control: cleared with no button pressed, it moves no focus.
    const idle = await render(fixtureView('craft-mark-offer'));
    const end = button(idle.root.querySelector('.end-bar')!, 'End craft')!;
    end.focus();
    idle.bridge.pushView(kept);
    await settle();
    expect(document.activeElement).toBe(end);
  });

  it('last_resort_offer_names_the_chance_the_miss_and_what_is_final', { timeout: 15_000 }, async () => {
    // `craft-last-resort-offer` (1.0.5): the same block and place as the
    // offer to mark a missed modifier, its lines Rust's in its order; what a
    // miss leaves and what cannot be undone in the warning ink.
    const view = fixtureView('craft-last-resort-offer');
    const o = view.craft.guiding!.last_resort_offer!;
    const { root, bridge } = await render(view);
    const block = root.querySelector('.whole > .proposal-slot > .mark-offer')!;
    expect(root.querySelectorAll('.mark-offer')).toHaveLength(1);
    expect(block.getAttribute('role')).toBe('group');
    expect(text(document.getElementById(block.getAttribute('aria-labelledby')!))).toBe('Mark a modifier as a last resort');
    expect(text(block.querySelector('.mark-lead'))).toBe(o.lead);
    const facts = (b: Element) =>
      [...b.querySelectorAll('.mark-fact')].map((f) => [text(f.querySelector('.label')), texts(f, '.line')]);
    expect(facts(block)).toEqual([
      ['Chance', [o.chance]],
      ['Miss', [o.miss]],
      ['Final', [o.warning]],
      ['Cost', [o.cost_off]],
    ]);
    expect(texts(block, '[data-warning="true"]')).toEqual([o.miss, o.warning]);
    // What the chance counts opens on demand.
    const counted = block.querySelector<HTMLDetailsElement>('.mark-fact details')!;
    expect(counted.open).toBe(false);
    expect(text(counted.querySelector('summary'))).toBe('How the odds are counted');
    expect(text(counted.querySelector('p'))).toBe(o.chance_detail);
    expect(text(block.querySelector('.mark-note'))).toBe(o.note);
    expect(text(block)).not.toMatch(/\bthe mark\b/i);

    // The cost on: both ways to finish, each Rust's one carried amount.
    const costed = fixtureView('craft-last-resort-offer');
    const c = costed.craft.guiding!.last_resort_offer!;
    delete c.cost_off;
    c.marked = { label: 'With the Forgemark', text: '1 Divine, 3 Chaos, 15 Exalted per finished item', detail: [] };
    c.kept = { label: 'This route without it', text: 'at least a fraction of 1 Exalted per attempt', detail: [] };
    expect(texts((await render(costed)).root, '.mark-offer .cost-entry')).toEqual([
      'With the Forgemark: 1 Divine, 3 Chaos, 15 Exalted per finished item',
      'This route without it: at least a fraction of 1 Exalted per attempt',
    ]);

    // One control accepts it, the other keeps the route; neither is primary.
    const [mark, keep] = [...block.querySelectorAll<HTMLButtonElement>('button')];
    expect([text(mark), text(keep)]).toEqual(['Mark it and go on', 'Keep this route']);
    expect([mark, keep].some((b) => b.classList.contains('primary'))).toBe(false);
    click(mark);
    expect(bridge.calls).toEqual([{ name: 'switch_route', args: { blueprint: o.blueprint } }]);
    bridge.pushView(fixtureView('craft-last-resort-step'));
    await settle();
    expect(root.querySelector('.mark-offer')).toBeNull();
    expect(document.activeElement).toBe(root.querySelector('.craft [data-mode-heading]'));
    const other = await render(fixtureView('craft-last-resort-offer'));
    click(button(other.root, 'Keep this route')!);
    expect(other.bridge.calls).toEqual([{ name: 'keep_route', args: {} }]);

    // The overlay shows the guide's own step and nothing of the offer.
    const over = await renderComponent(Overlay, { bridge: fakeBridge(view) }, () => true);
    mounted.push(over);
    expect(text(over.root)).not.toMatch(/last resort|Forgemark|Eternal Gold/i);
  });

  it('mark_steps_carry_the_final_warning', { timeout: 15_000 }, async () => {
    // `craft-last-resort-step`: the chance, what a miss leaves, and the
    // final warning, in the warning ink's class; `craft-mark-step` the
    // warning alone.
    const view = fixtureView('craft-last-resort-step');
    const step = view.craft.guiding!.step!.step;
    const card = (await render(view)).root.querySelector('.card')!;
    expect(text(card.querySelector('.last-chance'))).toBe(`Chance ${step.last_resort!.chance}`);
    const detail = card.querySelector<HTMLDetailsElement>('.last-chance-detail')!;
    expect([detail.open, text(detail.querySelector('p'))]).toEqual([false, step.last_resort!.chance_detail]);
    expect(texts(card, '.final')).toEqual([`Miss ${step.last_resort!.miss}`, `Final ${step.mark_warning}`]);

    const missed = fixtureView('craft-mark-step');
    const own = missed.craft.guiding!.step!.step;
    const at = (await render(missed)).root.querySelector('.card')!;
    expect(texts(at, '.final')).toEqual([`Final ${own.mark_warning}`]);
    expect(at.querySelector('.last-chance')).toBeNull();

    // The forge a target waits for: its own odds, and the same Final line.
    const awaited = fixtureView('craft-forge-awaited');
    const forge = awaited.craft.guiding!.step!.step;
    const end = (await render(awaited)).root.querySelector('.card')!;
    expect(text(end.querySelector('.odds'))).toBe(forge.odds);
    expect(texts(end, '.step-targets .target')).toEqual(forge.targets);
    expect(texts(end, '.final')).toEqual([`Final ${forge.forge!.warning}`]);
    expect(forge.forge!.warning).toContain('the craft has failed');

    // In a Bloodforged target's route the chance says it is unknown.
    const planned = fixtureView('craft-bloodforged-target');
    const steps = (await render(planned)).root.querySelector('.route')!;
    expect(text(steps.querySelector('.last-chance'))).toContain('odds unknown whether');
    expect(text(steps.querySelector('.last-chance-detail summary'))).toBe('Why the odds are unknown');
  });

  it('forge_and_mark_loss_lines_are_the_steps_own', { timeout: 15_000 }, async () => {
    const view = fixtureView('craft-forge');
    const step = view.craft.guiding!.step!.step;
    const { root } = await render(view);
    const card = root.querySelector('.card')!;
    expect(text(card.querySelector('.final .label'))).toBe('Final');
    expect(text(card.querySelector('.final .line'))).toBe(step.forge!.warning);
    expect(text(card.querySelector('.forge-outcomes .label'))).toBe('Outcome');
    expect(texts(card, '.forge-outcomes li')).toEqual(step.forge!.outcomes);
    expect(card.querySelector('.mark-loss')).toBeNull();

    // A step before the forge that may take a Forgemark, a target too: two
    // Risk lines, this one second.
    const lossy = fixtureView('craft-guiding');
    const s = lossy.craft.guiding!.step!.step;
    s.risk = 'Takes a target 1 in 2: it.';
    s.mark_loss = 'May take the Forgemark 1 in 4 (~25%): it.';
    const at = (await render(lossy)).root.querySelector('.card')!;
    expect(texts(at, '.risk')).toEqual([`Risk ${s.risk}`, `Risk ${s.mark_loss}`]);
    expect(at.querySelector('.final, .forge-outcomes')).toBeNull();
    // The overlay shows the step and none of these lines.
    for (const v of [view, lossy, fixtureView('craft-mark-offer')]) {
      const o = await renderComponent(Overlay, { bridge: fakeBridge(v) }, () => true);
      mounted.push(o);
      expect(text(o.root)).not.toMatch(/Forging is final|May take|Mark the missed/);
    }
  });
});
