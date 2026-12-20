// The Settings window (`settings.html`): every Settings view the Rust side
// writes under `fixtures/app-settings/` renders and passes the strict
// checker, each control sends its command (the hotkey form `set_hotkey`, the
// blocked currencies' picker, which offers only the catalogue's names, the
// whole list), an install's progress and its failure are
// shown in words with no release page anywhere, and nothing on the page
// reaches the network. The Updates section and its tests are the waystone
// roller's.

import { flushSync, mount, unmount } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { emit } from '@tauri-apps/api/event';
import SettingsWindow from './SettingsWindow.svelte';
import {
  APP_SETTINGS_EVENT,
  type SettingsCommand,
  type SettingsCommandArgs,
  type SettingsWindowBridge,
  tauriSettingsBridge,
} from './bridge';
import { PREVIEW_STATES, parseSettingsPreviewQuery, previewSettingsBridge } from './preview';
import { SECTIONS } from './sections';
import { CATALOGUE, choose, click, setValue } from '../test-support';
import type { CatalogueGroup } from '../ipc';
import { type SettingsView, INSTALL_STATES, UPDATE_STATES, settingsProblems } from './view';

const RAW = import.meta.glob('../../fixtures/app-settings/*.json', { eager: true, import: 'default' }) as Record<string, unknown>;

/** Each fixture file by name (`idle`, `install-failed`, ...), as parsed JSON. */
const FIXTURES: Record<string, unknown> = Object.fromEntries(
  Object.entries(RAW).map(([path, json]) => [path.replace(/^.*\/([^/]+)\.json$/, '$1'), json]),
);

function fixture(name: string): SettingsView {
  const json = FIXTURES[name];
  if (json === undefined) throw new Error(`no fixture app-settings/${name}.json`);
  return JSON.parse(JSON.stringify(json)) as SettingsView;
}

interface FakeSettingsBridge extends SettingsWindowBridge {
  calls: Array<{ name: SettingsCommand; args: unknown }>;
  /** How many times the window asked for the catalogue. */
  catalogueCalls: number;
  push(view: SettingsView): void;
}

/**
 * A bridge that delivers views as the shell would, records every command
 * and answers the catalogue with `fixtures/catalogue.json`; `null` delivers
 * no view.
 */
function fakeBridge(initial: SettingsView | null): FakeSettingsBridge {
  let onView: ((view: SettingsView) => void) | null = null;
  const calls: Array<{ name: SettingsCommand; args: unknown }> = [];
  return {
    kind: 'tauri',
    calls,
    catalogueCalls: 0,
    async catalogue() {
      this.catalogueCalls += 1;
      return JSON.parse(JSON.stringify(CATALOGUE)) as CatalogueGroup[];
    },
    async start(v) {
      onView = v;
      if (initial) v(initial);
      return () => {
        onView = null;
      };
    },
    async command<C extends SettingsCommand>(name: C, args: SettingsCommandArgs[C]) {
      calls.push({ name, args });
    },
    push(view) {
      onView?.(view);
      flushSync();
    },
  };
}

let destroyers: Array<() => void> = [];

/** Mounts the window on `bridge` and lets it take its first view (if the bridge sends one) and the catalogue. */
async function render(bridge: SettingsWindowBridge, wait = true): Promise<HTMLElement> {
  const target = document.createElement('div');
  document.body.appendChild(target);
  const app = mount(SettingsWindow, { target, props: { bridge } });
  destroyers.push(() => {
    unmount(app);
    target.remove();
  });
  flushSync();
  const waiting = () =>
    target.querySelector('.window')?.getAttribute('data-state') === 'none' ||
    target.querySelector('section[aria-labelledby="section-blocked"] input[data-id]') === null;
  for (let i = 0; wait && i < 200 && waiting(); i++) {
    await new Promise((resolve) => setTimeout(resolve, 5));
    flushSync();
  }
  return target;
}

const text = (el: Element | null | undefined) => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();

const button = (root: HTMLElement, label: string): HTMLButtonElement | undefined =>
  [...root.querySelectorAll('button')].find((b) => text(b) === label);

/** The Updates section's switch (the Overlay section has its own). */
const toggle = (root: HTMLElement): HTMLInputElement =>
  root.querySelector('section[aria-labelledby="section-updates"] input[role="switch"]') as HTMLInputElement;
/** The Overlay section's region. */
const overlaySection = (root: HTMLElement): HTMLElement => root.querySelector('section[aria-labelledby="section-overlay"]') as HTMLElement;
/** The Trade section's region. */
const tradeSection = (root: HTMLElement): HTMLElement => root.querySelector('section[aria-labelledby="section-trade"]') as HTMLElement;
/** The Trade section's League select. */
const leagueSelect = (root: HTMLElement): HTMLSelectElement => tradeSection(root).querySelector('select') as HTMLSelectElement;
/** The Trade section's refresh icon, by its accessible name. */
const refreshButton = (root: HTMLElement): HTMLButtonElement =>
  tradeSection(root).querySelector(`button[aria-label="${REFRESH_NAME}"]`) as HTMLButtonElement;

/** The refresh icon's name and title since it asks GGG's exchange data. */
const REFRESH_NAME = "Refresh the league list from GGG's exchange data";

const costSection = (root: HTMLElement): HTMLElement => root.querySelector('section[aria-labelledby="section-cost"]') as HTMLElement;

const costSwitch = (root: HTMLElement): HTMLInputElement => costSection(root).querySelector('input[role="switch"]') as HTMLInputElement;

/** The order of the sections: Cost after Trade, Updates last. */
const SECTION_IDS = ['appearance', 'grab', 'overlay', 'blocked', 'trade', 'cost', 'updates'];

/**
 * The Trade section's help line: the host named is the one contacted, and
 * the hour is the one `ch-app`'s `hour_to_ask` picks (the hour before the
 * last ended one, the latest that ended at least an hour ago).
 */
const TRADE_HELP =
  "The league the trade search opens in, and the one prices are for. The refresh button asks GGG's public exchange data (web.poecdn.com) which leagues traded in a recent full hour, and adds them to the list; it reads league names, never prices. Nothing is sent until you click it, and the new list lasts until the app closes.";

/** The Cost section's help line, on the same two readings. */
const COST_HELP =
  "Off: the helper sends no price request and shows no cost. On: each time the helper opens, it asks GGG's public exchange data (web.poecdn.com) once for a recent full hour, and shows the average cost at your trade league's prices in that hour beside each step and the craft.";
/** The Trade section's note line. */
const leagueNote = (root: HTMLElement): HTMLElement => tradeSection(root).querySelector('[role="status"]') as HTMLElement;
/** The leagues the app shipped with, offered before any refresh (`SHIPPED_TRADE_LEAGUES`). */
const SHIPPED_LEAGUES = ['Conquerors of Wraeclast', 'HC Conquerors of Wraeclast', 'Standard', 'Hardcore'];

/** The install states that write their own status line (all but `none` and `ready`). */
const INSTALL_LINE_STATES = ['unsigned', 'downloading', 'verifying', 'restarting', 'failed'];
/** The install states in which an install runs: no check and no second install then. */
const INSTALL_BUSY_STATES = ['downloading', 'verifying', 'restarting'];

afterEach(() => {
  for (const destroy of destroyers) destroy();
  destroyers = [];
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  clearMocks();
  delete document.documentElement.dataset.previewScale;
});

describe('the Settings window', () => {
  // Measured at most 3377 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, this test timed out at
  // vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('renders_every_app_settings_fixture', { timeout: 20_000 }, async () => {
    // One fixture per check state and per install state, and nothing else;
    // the preview offers exactly these.
    expect(Object.keys(FIXTURES).sort()).toEqual([...PREVIEW_STATES].sort());
    const seenUpdate = new Set<string>();
    const seenInstall = new Set<string>();

    for (const name of PREVIEW_STATES) {
      const view = fixture(name);
      expect(settingsProblems(view), `${name}.json`).toEqual([]);
      seenUpdate.add(view.update.state);
      seenInstall.add(view.install.state);

      const root = await render(fakeBridge(view));
      const win = root.querySelector('.window')!;
      expect(win.getAttribute('data-state'), name).toBe(view.update.state);
      expect(win.getAttribute('data-install'), name).toBe(view.install.state);
      expect(text(root.querySelector('h1'))).toBe('Settings');

      // One region per section, in order, named by its heading.
      const regions = [...root.querySelectorAll('section')];
      expect(regions.map((r) => text(r.querySelector('h2')))).toEqual(SECTIONS.map((s) => s.title));
      for (const region of regions) {
        expect(region.getAttribute('aria-labelledby')).toBe(region.querySelector('h2')!.id);
      }

      // The switch shows the setting, named by its label and described by its help.
      const sw = toggle(root);
      expect(sw.checked, name).toBe(view.check_updates);
      expect(sw.closest('label')?.textContent).toContain('Automatically check for updates');
      const help = document.getElementById(sw.getAttribute('aria-describedby')!);
      expect(help?.textContent).toMatch(/downloads nothing/i);

      // The Grab section shows the hotkey, and the picker checks the saved ids.
      expect(text(root.querySelector('kbd.hotkey')), name).toBe(view.hotkey);
      const checked = [...root.querySelectorAll<HTMLInputElement>('section[aria-labelledby="section-blocked"] input[data-id]')]
        .filter((box) => box.checked)
        .map((box) => box.dataset.id);
      expect(checked.sort(), name).toEqual([...view.blocked_currencies].sort());

      // The update status is the app's text, in one polite live region: the
      // check's line, then the install's own line when it has one.
      const status = root.querySelector('section[aria-labelledby="section-updates"] [role="status"]')!;
      expect(status.getAttribute('aria-live')).toBe('polite');
      // A failed check starts with "!", not told by its colour alone.
      const mark = view.update.state === 'failed' ? '!' : '';
      expect(text(status.querySelector('.check-line')), name).toBe(`${mark}${view.update.text}`);
      const installLine = status.querySelector('.install-line');
      if (INSTALL_LINE_STATES.includes(view.install.state)) {
        expect(text(installLine), name).toContain(view.install.text);
      } else {
        expect(installLine, name).toBeNull();
      }

      // "Check now" is there in every state, disabled while a check or an install runs.
      const busy = view.update.state === 'checking' || INSTALL_BUSY_STATES.includes(view.install.state);
      expect(button(root, 'Check now')?.disabled, name).toBe(busy);

      // The version line.
      expect(text(root.querySelector('.version'))).toBe(`Version ${view.version}`);

      // The Overlay section shows the saved position and the screen watch.
      const overlay = overlaySection(root);
      expect(overlay.querySelector<HTMLSelectElement>('select')!.value, name).toBe(view.overlay_position);
      expect(overlay.querySelector<HTMLInputElement>('input[role="switch"]')!.checked, name).toBe(view.screen_watch);

      // The Trade section offers the view's leagues, the saved one selected,
      // the refresh icon disabled exactly while a refresh runs.
      const league = leagueSelect(root);
      expect([...league.options].map((o) => o.value), name).toEqual(view.trade_leagues);
      expect(league.value, name).toBe(view.trade_league);
      expect(refreshButton(root).disabled, name).toBe(view.trade_leagues_refreshing);

      // The Cost section's switch shows the setting, and its note only once
      // turned on in this run.
      expect(costSwitch(root).checked, name).toBe(view.show_cost);
      expect(text(costSection(root).querySelector('[role="status"]')), name).toBe(view.show_cost_note ?? '');
    }
    // The fixtures cover every state the types declare.
    expect([...seenUpdate].sort()).toEqual([...UPDATE_STATES].sort());
    expect([...seenInstall].sort()).toEqual([...INSTALL_STATES].sort());

    // A new view replaces the old one in place.
    const bridge = fakeBridge(fixture('idle'));
    const root = await render(bridge);
    bridge.push(fixture('checking'));
    expect(text(root.querySelector('.check-line'))).toBe(fixture('checking').update.text);
    expect(button(root, 'Check now')?.disabled).toBe(true);
  });

  it('toggle_sends_update_settings_with_check_updates', async () => {
    // Off -> sends on.
    const off = fixture('idle');
    expect(off.check_updates).toBe(false);
    const bridge = fakeBridge(off);
    const root = await render(bridge);
    toggle(root).click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { check_updates: true } } }]);

    // On -> sends off.
    const on = fixture('available');
    expect(on.check_updates).toBe(true);
    const bridge2 = fakeBridge(on);
    const root2 = await render(bridge2);
    toggle(root2).click();
    flushSync();
    expect(bridge2.calls).toEqual([{ name: 'update_settings', args: { patch: { check_updates: false } } }]);

    // The switch follows the next view, not its own click.
    bridge.push({ ...off, check_updates: true });
    expect(toggle(root).checked).toBe(true);
    bridge.push(off);
    expect(toggle(root).checked).toBe(false);

    // Two clicks before a view: the second sends what the switch now shows.
    const bridge3 = fakeBridge(off);
    const root3 = await render(bridge3);
    toggle(root3).click();
    flushSync();
    toggle(root3).click();
    flushSync();
    expect(bridge3.calls).toEqual([
      { name: 'update_settings', args: { patch: { check_updates: true } } },
      { name: 'update_settings', args: { patch: { check_updates: false } } },
    ]);
  });

  it('check_now_sends_check_for_updates', async () => {
    const bridge = fakeBridge(fixture('up-to-date'));
    const root = await render(bridge);
    button(root, 'Check now')!.click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'check_for_updates', args: {} }]);

    // Negative controls: while a check runs, or an install, the button is
    // disabled and a click sends nothing.
    for (const name of ['checking', 'install-downloading', 'install-verifying', 'install-restarting']) {
      const busy = fakeBridge(fixture(name));
      const busyRoot = await render(busy);
      button(busyRoot, 'Check now')!.click();
      flushSync();
      expect(busy.calls, name).toEqual([]);
    }

    // After a failed install or with an unsigned release it stays.
    for (const name of ['install-failed', 'install-unsigned']) {
      const b = fakeBridge(fixture(name));
      const r = await render(b);
      button(r, 'Check now')!.click();
      flushSync();
      expect(b.calls, name).toEqual([{ name: 'check_for_updates', args: {} }]);
    }
  });

  // Measured at most 1173 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, tests of this kind timed out
  // at vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('install_button_sends_install_update', { timeout: 10_000 }, async () => {
    // `ready`: one primary button, labelled by the app.
    const ready = fixture('available');
    expect(ready.install.state).toBe('ready');
    const bridge = fakeBridge(ready);
    const root = await render(bridge);
    const install = button(root, ready.install.text)!;
    expect(ready.install.text).toBe('Install 1.3.0 and restart');
    expect(install).toBeDefined();
    expect(install.classList.contains('primary')).toBe(true);
    expect(install.disabled).toBe(false);
    install.click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'install_update', args: {} }]);

    // A failed check keeps the newer version, and its install button.
    expect(fixture('failed').install.state).toBe('ready');
    const failedCheck = await render(fakeBridge(fixture('failed')));
    expect(button(failedCheck, 'Install 1.3.0 and restart')).toBeDefined();

    // While a check runs the install is refused, so the button is disabled.
    bridge.push({ ...ready, update: { ...ready.update, state: 'checking', text: 'Checking for updates…' } });
    expect(button(root, 'Install 1.3.0 and restart')!.disabled).toBe(true);

    // Negative control: in every other install state there is no install
    // button (the failed install's is "Try again").
    for (const name of PREVIEW_STATES) {
      const view = fixture(name);
      if (view.install.state === 'ready') continue;
      const r = await render(fakeBridge(view));
      expect(r.querySelector('button.install'), name).toBeNull();
      expect([...r.querySelectorAll('button')].filter((b) => /^Install/.test(text(b))), name).toEqual([]);
    }

    // The button goes when the next view has no newer version.
    bridge.push(fixture('up-to-date'));
    expect(root.querySelector('button.install')).toBeNull();
  });

  it('download_progress_is_shown_with_cancel', async () => {
    const view = fixture('install-downloading');
    expect(view.install.progress).toEqual({ bytes: 0, total: 40067 });
    const bridge = fakeBridge(view);
    const root = await render(bridge);

    // A determinate bar, its numbers in words beside it.
    const bar = root.querySelector('progress')!;
    expect(bar).not.toBeNull();
    expect(bar.getAttribute('max')).toBe('40067');
    expect(bar.getAttribute('value')).toBe('0');
    expect(bar.getAttribute('aria-label')).toBe('Download');
    expect(text(root.querySelector('.install-line'))).toContain('Downloading Crafting Helper 1.3.0…');
    expect(text(root.querySelector('.progress-text'))).toBe('0 KB of 39 KB');

    // The bar follows the next view.
    bridge.push({ ...view, install: { ...view.install, progress: { bytes: 20480, total: 40067 } } });
    expect(root.querySelector('progress')!.getAttribute('value')).toBe('20480');
    expect(text(root.querySelector('.progress-text'))).toBe('20 KB of 39 KB');

    // With no known total, the bar is indeterminate and the text says what came.
    bridge.push({ ...view, install: { ...view.install, progress: { bytes: 3 * 1048576 + 300000, total: null } } });
    expect(root.querySelector('progress')!.hasAttribute('value')).toBe(false);
    expect(text(root.querySelector('.progress-text'))).toBe('3.3 MB');

    // Cancel sends cancel_update; there is no install button and no Try again meanwhile.
    expect(button(root, 'Try again')).toBeUndefined();
    expect(root.querySelector('button.install')).toBeNull();
    button(root, 'Cancel')!.click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'cancel_update', args: {} }]);

    // Negative controls: verifying and restarting show their line, no bar and no Cancel.
    for (const name of ['install-verifying', 'install-restarting']) {
      const v = fixture(name);
      const r = await render(fakeBridge(v));
      expect(r.querySelector('progress'), name).toBeNull();
      expect(button(r, 'Cancel'), name).toBeUndefined();
      expect(text(r.querySelector('.install-line')), name).toContain(v.install.text);
    }
    // A cancel goes back to ready: the bar goes, the install button is back.
    bridge.push(fixture('available'));
    expect(root.querySelector('progress')).toBeNull();
    expect(button(root, 'Cancel')).toBeUndefined();
    expect(button(root, 'Install 1.3.0 and restart')).toBeDefined();
  });

  // Measured at most 1314 ms with the suite run alone (2026-12-18).
  // At the final gate, run beside other checks, tests of this kind timed out
  // at vitest's default 5000 ms. Its own limit: five times the measured maximum.
  it('failure_shows_the_reason_and_try_again_without_a_page', { timeout: 10_000 }, async () => {
    // A failed install: its one-line reason, marked in words, and Try again.
    const failed = fixture('install-failed');
    const bridge = fakeBridge(failed);
    const root = await render(bridge);
    const line = root.querySelector('.install-line')!;
    expect(line.getAttribute('data-install')).toBe('failed');
    expect(text(line)).toBe(`!${failed.install.text}`);
    expect(line.querySelector('.mark')?.getAttribute('aria-hidden')).toBe('true');
    expect(failed.install.text).toBe('Could not install Crafting Helper 1.3.0: the update is signed with another key.');
    button(root, 'Try again')!.click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'install_update', args: {} }]);

    // An unsigned release: its line, and neither an install button nor Try again.
    const unsigned = fixture('install-unsigned');
    const r = await render(fakeBridge(unsigned));
    expect(text(r.querySelector('.install-line'))).toBe(unsigned.install.text);
    expect(unsigned.install.text).toBe('1.3.0 is available but cannot be installed: the release is not signed.');
    expect(button(r, 'Try again')).toBeUndefined();
    expect(r.querySelector('button.install')).toBeNull();

    // Try again only after a failed install.
    for (const name of PREVIEW_STATES) {
      const view = fixture(name);
      const page = await render(fakeBridge(view));
      expect(button(page, 'Try again') !== undefined, name).toBe(view.install.state === 'failed');

      // In no state does anything point at a release page, a browser or a URL.
      expect(page.querySelectorAll('a'), name).toHaveLength(0);
      for (const b of page.querySelectorAll('button')) {
        expect(text(b), name).not.toMatch(/release page|browser|github|download page|open/i);
      }
      expect(page.innerHTML, name).not.toMatch(/https?:|www\./i);
      // The one domain named is GGG's exchange data's, the host the app
      // contacts, in plain words in the Trade and Cost help lines, which say
      // what the refresh icon and the switch ask: no link.
      expect(page.innerHTML.match(/[\w.-]+\.com\b/gi), name).toEqual(['web.poecdn.com', 'web.poecdn.com']);
      expect(page.querySelector('#trade-league-help')?.textContent, name).toContain('(web.poecdn.com)');
      expect(page.querySelector('#show-cost-help')?.textContent, name).toContain('(web.poecdn.com)');
    }
  });

  it('credit_reads_created_by_st4h', async () => {
    for (const name of ['idle', 'install-failed']) {
      // Claude: the window's own footer, as before the Exile theme.
      const root = await render(fakeBridge({ ...fixture(name), theme: 'claude' }));
      const footer = root.querySelector('footer')!;
      expect(text(footer)).toBe('Created by ST4H');
      expect(footer.querySelector('a')).toBeNull();
      // The credit is the window's footer, outside its main region.
      expect(root.querySelector('main footer')).toBeNull();
      expect(root.querySelector('.window > footer')).toBe(footer);
      // Exile: the same footer, inside the frame's content box, outside main.
      const exile = await render(fakeBridge(fixture(name)));
      const exileFooter = exile.querySelector('footer')!;
      expect(text(exileFooter)).toBe('Created by ST4H');
      expect(exile.querySelector('main footer')).toBeNull();
      expect(exile.querySelector('.window > .window-content > footer')).toBe(exileFooter);
    }

    // Before the first view arrives: the title and the credit, no section.
    const root = await render(fakeBridge(null), false);
    expect(text(root.querySelector('h1'))).toBe('Settings');
    expect(root.querySelector('section')).toBeNull();
    expect(text(root.querySelector('footer'))).toBe('Created by ST4H');
  });

  // The time is CPU spent rendering: 40 whole windows (every fixture, two
  // bridges), about half of it in the blocked currencies' picker drawing the
  // catalogue. Its waits are short: one to three 5 ms polls per window, under
  // load too. Measured 2026-12-20: 2.2 to 2.9 s run alone; 15306 ms at a
  // final gate with every check running beside it (the 15 s limit failed);
  // the same render steps took 3.8 times as long under a rerun of that load
  // as alone. Each window is now unmounted once it has been checked, so the
  // document no longer holds all 40 at once: 2.0 to 2.2 s alone after that
  // change against 2.5 to 2.9 s before, in the same session. Rendering scales
  // with the machine's load, so the limit is twice the worst time measured.
  it('makes_no_network_request', { timeout: 30_000 }, async () => {
    const requests: string[] = [];
    vi.stubGlobal('fetch', (...args: unknown[]) => {
      requests.push(`fetch ${String(args[0])}`);
      return Promise.reject(new Error('no network in this test'));
    });
    vi.stubGlobal(
      'XMLHttpRequest',
      class {
        open(method: string, url: string) {
          requests.push(`xhr ${method} ${url}`);
        }
        send() {
          requests.push('xhr send');
        }
      },
    );
    vi.stubGlobal(
      'WebSocket',
      class {
        constructor(url: string) {
          requests.push(`ws ${url}`);
        }
      },
    );
    const opened: string[] = [];
    vi.stubGlobal('open', (url: string) => {
      opened.push(String(url));
      return null;
    });

    // Positive control: the recorders do see a request made through each door.
    void fetch('probe').catch(() => {});
    new XMLHttpRequest().open('GET', 'probe');
    new WebSocket('probe');
    window.open('probe');
    expect(requests).toEqual(['fetch probe', 'xhr GET probe', 'ws probe']);
    expect(opened).toEqual(['probe']);
    requests.length = 0;
    opened.length = 0;

    // Every fixture rendered, through the app's bridge shape and the preview's,
    // and every control on it clicked. Each window is watched for one turn of
    // the event loop after its clicks, then unmounted.
    for (const name of PREVIEW_STATES) {
      for (const bridge of [fakeBridge(fixture(name)), previewSettingsBridge(`?state=${name}`)]) {
        vi.spyOn(console, 'info').mockImplementation(() => {});
        const root = await render(bridge);
        expect(root.querySelector('.window')?.getAttribute('data-install')).toBe(fixture(name).install.state);
        toggle(root).click();
        for (const b of root.querySelectorAll('button')) b.click();
        flushSync();
        await new Promise((resolve) => setTimeout(resolve, 0));
        destroyers.pop()?.();
      }
    }
    expect(requests).toEqual([]);
    expect(opened).toEqual([]);
  });

  it('settings_problems_catch_drift', () => {
    for (const name of PREVIEW_STATES) expect(settingsProblems(fixture(name)), name).toEqual([]);

    // An extra key, at the top, inside `update` and inside `install`.
    const extra = fixture('idle') as unknown as Record<string, unknown>;
    extra.channel = 'beta';
    expect(settingsProblems(extra)).toEqual(['app_settings.channel: not in the TypeScript types']);
    const extraInner = fixture('idle') as unknown as { update: Record<string, unknown> };
    extraInner.update.url = 'x';
    expect(settingsProblems(extraInner)).toEqual(['app_settings.update.url: not in the TypeScript types']);
    const extraInstall = fixture('install-failed') as unknown as { install: Record<string, unknown> };
    extraInstall.install.browser_url = 'x';
    expect(settingsProblems(extraInstall)).toEqual(['app_settings.install.browser_url: not in the TypeScript types']);

    // A missing key.
    const missing = fixture('idle') as unknown as Record<string, unknown>;
    delete missing.check_updates;
    expect(settingsProblems(missing)).toEqual(['app_settings.check_updates: missing']);
    const missingInner = fixture('available') as unknown as { update: Record<string, unknown> };
    delete missingInner.update.newer;
    expect(settingsProblems(missingInner)).toEqual(['app_settings.update.newer: missing']);
    const missingProgress = fixture('install-downloading') as unknown as { install: { progress: Record<string, unknown> } };
    delete missingProgress.install.progress.total;
    expect(settingsProblems(missingProgress)).toEqual(['app_settings.install.progress.total: missing']);

    // A bad state, and a wrong type.
    const badState = fixture('idle') as unknown as { update: { state: string } };
    badState.update.state = 'up_to_date';
    expect(settingsProblems(badState)).toEqual([
      `app_settings.update.state: "up_to_date" is not one of ${UPDATE_STATES.join('|')}`,
    ]);
    const badInstall = fixture('available') as unknown as { install: { state: string } };
    badInstall.install.state = 'open-page';
    expect(settingsProblems(badInstall)).toEqual([
      `app_settings.install.state: "open-page" is not one of ${INSTALL_STATES.join('|')}`,
    ]);
    const badType = fixture('idle') as unknown as Record<string, unknown>;
    badType.check_updates = 'false';
    expect(settingsProblems(badType)).toEqual(['app_settings.check_updates: expected a boolean']);
    const badBytes = fixture('install-downloading') as unknown as { install: { progress: { bytes: unknown } } };
    badBytes.install.progress.bytes = -1;
    expect(settingsProblems(badBytes)).toEqual(['app_settings.install.progress.bytes: expected a whole number']);
    expect(settingsProblems(null)).toEqual(['app_settings: expected an object']);

    // The app's own fields: the hotkey, its status and the blocked list.
    const noHotkey = fixture('idle') as unknown as Record<string, unknown>;
    delete noHotkey.hotkey;
    expect(settingsProblems(noHotkey)).toEqual(['app_settings.hotkey: missing']);
    const badHotkeyStatus = fixture('hotkey-refused') as unknown as { hotkey_status: Record<string, unknown> };
    badHotkeyStatus.hotkey_status.kind = 'warn';
    expect(settingsProblems(badHotkeyStatus)).toEqual(['app_settings.hotkey_status.kind: "warn" is not one of info|error']);
    const badList = fixture('blocked-currencies') as unknown as { blocked_currencies: unknown[] };
    badList.blocked_currencies[1] = 7;
    expect(settingsProblems(badList)).toEqual(['app_settings.blocked_currencies[1]: expected a string']);
    const notList = fixture('idle') as unknown as Record<string, unknown>;
    notList.blocked_currencies = 'divine';
    expect(settingsProblems(notList)).toEqual(['app_settings.blocked_currencies: expected a list']);

    // The overlay's position and the screen watch.
    const badPosition = fixture('overlay-settings') as unknown as Record<string, unknown>;
    badPosition.overlay_position = 'center';
    badPosition.screen_watch = 'off';
    expect(settingsProblems(badPosition)).toEqual([
      'app_settings.overlay_position: "center" is not one of top-left|top-center|top-right|bottom-left|bottom-center|bottom-right',
      'app_settings.screen_watch: expected a boolean',
    ]);
    const noWatch = fixture('idle') as unknown as Record<string, unknown>;
    delete noWatch.screen_watch;
    expect(settingsProblems(noWatch)).toEqual(['app_settings.screen_watch: missing']);

    // The trade league, the offered list, the refresh mark and the note.
    const badTrade = fixture('trade-league-refresh-refused') as unknown as Record<string, unknown>;
    badTrade.trade_league = null;
    (badTrade.trade_leagues as unknown[])[2] = 3;
    badTrade.trade_leagues_refreshing = 'no';
    (badTrade.trade_league_note as Record<string, unknown>).kind = 'warn';
    expect(settingsProblems(badTrade)).toEqual([
      'app_settings.trade_league: expected a string',
      'app_settings.trade_leagues[2]: expected a string',
      'app_settings.trade_leagues_refreshing: expected a boolean',
      'app_settings.trade_league_note.kind: "warn" is not one of info|error',
    ]);
    const noLeagues = fixture('trade-league') as unknown as Record<string, unknown>;
    delete noLeagues.trade_leagues;
    noLeagues.trade_league_url = 'x';
    expect(settingsProblems(noLeagues)).toEqual([
      'app_settings.trade_leagues: missing',
      'app_settings.trade_league_url: not in the TypeScript types',
    ]);
  });

  it('hotkey_form_sends_set_hotkey', async () => {
    const bridge = fakeBridge(fixture('idle'));
    const root = await render(bridge);
    const region = root.querySelector('section[aria-labelledby="section-grab"]')!;
    expect(text(region.querySelector('h2'))).toBe('Grab');
    expect(text(region.querySelector('kbd.hotkey'))).toBe('Ctrl+Alt+X');
    const field = region.querySelector<HTMLInputElement>('#hotkey-field')!;
    const set = button(region as HTMLElement, 'Set')!;
    expect(document.querySelector(`label[for="${field.id}"]`)?.textContent).toBe('New hotkey');

    // Empty or blank: Set is disabled and a submit sends nothing.
    expect(set.disabled).toBe(true);
    setValue(field, '   ');
    expect(set.disabled).toBe(true);
    field.form!.requestSubmit();
    flushSync();
    expect(bridge.calls).toEqual([]);

    // A key, trimmed, by the button and by Enter in the field (a form submit).
    setValue(field, ' Ctrl+Alt+G ');
    expect(set.disabled).toBe(false);
    set.click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'set_hotkey', args: { hotkey: 'Ctrl+Alt+G' } }]);
    expect(field.value).toBe('');
    setValue(field, 'Ctrl+Shift+F2');
    field.form!.requestSubmit();
    flushSync();
    expect(bridge.calls[1]).toEqual({ name: 'set_hotkey', args: { hotkey: 'Ctrl+Shift+F2' } });

    // The game's own Ctrl+Alt+C is sent too: the app refuses it, and the
    // section shows the refusal and the hotkey the app kept.
    setValue(field, 'ctrl+alt+c');
    set.click();
    flushSync();
    expect(bridge.calls[2]).toEqual({ name: 'set_hotkey', args: { hotkey: 'ctrl+alt+c' } });
    const refused = fixture('hotkey-refused');
    bridge.push(refused);
    const status = region.querySelector('#hotkey-status')!;
    expect(status.getAttribute('role')).toBe('status');
    expect(status.getAttribute('aria-live')).toBe('polite');
    expect(status.getAttribute('data-kind')).toBe('error');
    expect(text(status)).toBe(`!${refused.hotkey_status!.text}`);
    expect(text(region.querySelector('kbd.hotkey'))).toBe('Ctrl+Alt+X');
    expect(field.getAttribute('aria-describedby')).toContain('hotkey-status');

    // A changed hotkey shows once the next view carries it, and the status goes with it.
    bridge.push({ ...refused, hotkey: 'Ctrl+Alt+G', hotkey_status: { kind: 'info', text: 'Hotkey is now Ctrl+Alt+G.' } });
    expect(text(region.querySelector('kbd.hotkey'))).toBe('Ctrl+Alt+G');
    expect(text(status)).toBe('Hotkey is now Ctrl+Alt+G.');
    bridge.push(fixture('idle'));
    expect(text(status)).toBe('');
    expect(bridge.calls).toHaveLength(3);
  });

  it('settings_overlay_section_sends_position_and_watch', async () => {
    // Every other view has the defaults: top-center, the screen watch on.
    for (const name of PREVIEW_STATES.filter((n) => n !== 'overlay-settings')) {
      expect([fixture(name).overlay_position, fixture(name).screen_watch], name).toEqual(['top-center', true]);
    }
    const saved = fixture('overlay-settings');
    expect([saved.overlay_position, saved.screen_watch]).toEqual(['bottom-right', false]);
    const bridge = fakeBridge(saved);
    const root = await render(bridge);

    // After Grab, before the blocked list, Trade and Updates.
    expect(SECTIONS.map((s) => s.id)).toEqual(SECTION_IDS);
    const region = overlaySection(root);
    expect(text(region.querySelector('h2'))).toBe('Overlay');

    // Position: a native select, labelled, the six places in reading order, the saved one selected.
    const select = region.querySelector<HTMLSelectElement>('select')!;
    expect(text(document.querySelector(`label[for="${select.id}"]`))).toBe('Position');
    expect([...select.options].map((o) => [o.value, o.textContent])).toEqual([
      ['top-left', 'Top left'],
      ['top-center', 'Top center'],
      ['top-right', 'Top right'],
      ['bottom-left', 'Bottom left'],
      ['bottom-center', 'Bottom center'],
      ['bottom-right', 'Bottom right'],
    ]);
    expect(select.value).toBe('bottom-right');
    expect(text(document.getElementById(select.getAttribute('aria-describedby')!))).toBe(
      "Where the step panel sits in the game's window while a craft is guided.",
    );

    // The screen watch: a switch, named by its label, described by its help, off as saved.
    const watch = region.querySelector<HTMLInputElement>('input[role="switch"]')!;
    expect(text(watch.closest('label'))).toBe('Read the item from the screen');
    expect(watch.checked).toBe(false);
    expect(text(document.getElementById(watch.getAttribute('aria-describedby')!))).toBe(
      'After each step, hover the item in the game and the helper reads it. Copies of the screen stay in memory; nothing is saved or sent. Off: grab the item after each step.',
    );

    // Each control sends its one key.
    choose(select, 'top-left');
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { overlay_position: 'top-left' } } }]);
    watch.click();
    flushSync();
    expect(bridge.calls[1]).toEqual({ name: 'update_settings', args: { patch: { screen_watch: true } } });

    // Both follow the next view, not their own change.
    bridge.push(fixture('idle'));
    expect(select.value).toBe('top-center');
    expect(watch.checked).toBe(true);
    bridge.push(saved);
    expect(select.value).toBe('bottom-right');
    expect(watch.checked).toBe(false);
    watch.click();
    flushSync();
    expect(bridge.calls[2]).toEqual({ name: 'update_settings', args: { patch: { screen_watch: true } } });
    expect(bridge.calls).toHaveLength(3);

    // The Updates switch is a different control and sends its own key.
    toggle(root).click();
    flushSync();
    expect(bridge.calls[3]).toEqual({ name: 'update_settings', args: { patch: { check_updates: true } } });
  });

  it('blocked_currencies_picker_offers_only_catalogue_names', async () => {
    const saved = fixture('blocked-currencies');
    expect(saved.blocked_currencies).toEqual(['divine-orb', 'chaos-orb', 'exalted-orb']);
    const bridge = fakeBridge(saved);
    const root = await render(bridge);
    const region = root.querySelector<HTMLElement>('section[aria-labelledby="section-blocked"]')!;
    expect(text(region.querySelector('h2'))).toBe('Blocked currencies');
    expect(text(region.querySelector('.help'))).toBe('Currencies the helper never suggests. Pick them by name.');
    expect(text(region.querySelector('.count'))).toBe('3 blocked');

    // The window asked for the catalogue once.
    expect(bridge.catalogueCalls).toBe(1);

    // No field takes a typed id: the only text field is the picker's filter,
    // and there is no Add or Remove.
    expect(region.querySelector('#blocked-field')).toBeNull();
    expect([...region.querySelectorAll('input:not([type="checkbox"])')].map((el) => el.getAttribute('aria-label'))).toEqual([
      'Filter currencies',
    ]);
    expect(button(region, 'Add')).toBeUndefined();
    expect(region.querySelector('.remove')).toBeNull();

    // The picker offers the catalogue and nothing else, each entry by its
    // name, in its groups; with no tag in Settings.
    const boxes = () => [...region.querySelectorAll<HTMLInputElement>('input[type="checkbox"][data-id]')];
    const box = (id: string) => region.querySelector<HTMLInputElement>(`input[type="checkbox"][data-id="${id}"]`)!;
    const entries = CATALOGUE.flatMap((group) => group.entries);
    expect(entries.length).toBeGreaterThan(3);
    expect(boxes().map((b) => b.dataset.id)).toEqual(entries.map((entry) => entry.id));
    expect(boxes().map((b) => text(b.closest('label')))).toEqual(entries.map((entry) => entry.name));
    expect([...region.querySelectorAll('legend')].map((el) => text(el))).toEqual(CATALOGUE.map((group) => group.label));
    expect(region.querySelector('.tag')).toBeNull();

    // A saved id is shown by its name, checked; its id is not shown anywhere.
    const nameOf = (id: string) => entries.find((entry) => entry.id === id)!.name;
    const checkedNames = () => boxes().filter((b) => b.checked).map((b) => text(b.closest('label')));
    expect(checkedNames().sort()).toEqual(saved.blocked_currencies.map(nameOf).sort());
    for (const id of saved.blocked_currencies) expect(text(region)).not.toContain(id);

    // Picking sends the whole list with the new id last; the box shows the
    // view, so it stays unchecked until the next view carries the list.
    const fresh = entries.find((entry) => !saved.blocked_currencies.includes(entry.id))!;
    click(box(fresh.id));
    expect(bridge.calls).toEqual([
      { name: 'update_settings', args: { patch: { blocked_currencies: [...saved.blocked_currencies, fresh.id] } } },
    ]);
    expect(box(fresh.id).checked).toBe(false);
    bridge.push({ ...saved, blocked_currencies: [...saved.blocked_currencies, fresh.id] });
    expect(box(fresh.id).checked).toBe(true);
    expect(text(region.querySelector('.count'))).toBe('4 blocked');

    // Unpicking sends the whole list without that id.
    click(box('chaos-orb'));
    expect(bridge.calls[1]).toEqual({
      name: 'update_settings',
      args: { patch: { blocked_currencies: ['divine-orb', 'exalted-orb', fresh.id] } },
    });

    // The filter narrows the list by name; no match says so and sends nothing.
    const filter = region.querySelector<HTMLInputElement>('input[type="search"]')!;
    setValue(filter, 'orb');
    const shown = boxes().filter((b) => !b.closest('li')!.hidden);
    expect(shown.length).toBeGreaterThan(0);
    expect(shown.length).toBeLessThan(entries.length);
    for (const b of shown) expect(text(b.closest('label')).toLowerCase()).toContain('orb');
    setValue(filter, 'no such currency');
    expect(text(region.querySelector('.no-match'))).toBe('No currency matches “no such currency”.');
    expect(bridge.calls).toHaveLength(2);

    // Negative control: an id the catalogue does not hold is never offered,
    // even if a view carried one; only the catalogue's names are.
    bridge.push({ ...saved, blocked_currencies: ['not-a-currency', 'chaos-orb'] });
    expect(region.querySelector('input[data-id="not-a-currency"]')).toBeNull();
    expect(text(region)).not.toContain('not-a-currency');
    expect(boxes().map((b) => b.dataset.id)).toEqual(entries.map((entry) => entry.id));
    expect(bridge.catalogueCalls).toBe(1);

    // An empty list says so; the first pick sends a list of one, and
    // unpicking the last sends an empty list.
    const empty = fakeBridge(fixture('idle'));
    const emptyRoot = await render(empty);
    const emptyRegion = emptyRoot.querySelector<HTMLElement>('section[aria-labelledby="section-blocked"]')!;
    expect(text(emptyRegion.querySelector('.count'))).toBe('No currency is blocked.');
    click(emptyRegion.querySelector('input[data-id="chaos-orb"]'));
    expect(empty.calls).toEqual([{ name: 'update_settings', args: { patch: { blocked_currencies: ['chaos-orb'] } } }]);
    empty.push({ ...fixture('idle'), blocked_currencies: ['chaos-orb'] });
    expect(text(emptyRegion.querySelector('.count'))).toBe('1 blocked');
    click(emptyRegion.querySelector('input[data-id="chaos-orb"]'));
    expect(empty.calls[1]).toEqual({ name: 'update_settings', args: { patch: { blocked_currencies: [] } } });
  });

  it('trade_league_field_sends_update_settings', async () => {
    // Every view but the Trade section's own has the default league, the
    // shipped list, no refresh running and no note.
    for (const name of PREVIEW_STATES.filter((n) => !n.startsWith('trade-league'))) {
      const v = fixture(name);
      expect([v.trade_league, v.trade_leagues, v.trade_leagues_refreshing, v.trade_league_note], name).toEqual([
        'Conquerors of Wraeclast',
        SHIPPED_LEAGUES,
        false,
        null,
      ]);
    }
    const saved = fixture('trade-league');
    expect(saved.trade_league).toBe('HC Conquerors of Wraeclast');
    const bridge = fakeBridge(saved);
    const root = await render(bridge);

    // After the blocked list, before Updates, which stays last.
    expect(SECTIONS.map((s) => s.id)).toEqual(SECTION_IDS);
    const region = tradeSection(root);
    expect(text(region.querySelector('h2'))).toBe('Trade');

    // A native select, labelled "League", described by its help and the note line.
    const select = leagueSelect(root);
    expect(select.tagName).toBe('SELECT');
    expect(text(document.querySelector(`label[for="${select.id}"]`))).toBe('League');
    expect(select.value).toBe('HC Conquerors of Wraeclast');
    const describedBy = select.getAttribute('aria-describedby')!.split(' ');
    expect(text(document.getElementById(describedBy[0]))).toBe(
      TRADE_HELP,
    );
    expect(document.getElementById(describedBy[1])).toBe(leagueNote(root));

    // A change sends the one key, and the select shows the saved league until the next view.
    choose(select, 'Standard');
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { trade_league: 'Standard' } } }]);
    expect(select.value).toBe('HC Conquerors of Wraeclast');
    bridge.push({ ...saved, trade_league: 'Standard' });
    expect(select.value).toBe('Standard');

    // A refused name keeps the saved league selected and says why.
    bridge.push({ ...saved, trade_league_note: { kind: 'error', text: 'League not saved: the league name is empty.' } });
    expect(select.value).toBe('HC Conquerors of Wraeclast');
    expect(text(leagueNote(root))).toBe('!League not saved: the league name is empty.');
    expect(bridge.calls).toHaveLength(1);

    // Inside the app, the patch goes out as the bridge declares it.
    const asked: Array<[string, unknown]> = [];
    mockIPC((cmd, payload) => {
      asked.push([cmd, payload]);
      return undefined;
    });
    await tauriSettingsBridge().command('update_settings', { patch: { trade_league: 'Standard' } });
    expect(asked).toEqual([['update_settings', { patch: { trade_league: 'Standard' } }]]);
  });

  it('trade_league_dropdown_lists_the_offered_leagues', async () => {
    // Before any refresh: the shipped four, in the site's order, each option's
    // text and value the league's id.
    const view = fixture('trade-league');
    expect(view.trade_leagues).toEqual(SHIPPED_LEAGUES);
    const bridge = fakeBridge(view);
    const root = await render(bridge);
    const select = leagueSelect(root);
    expect([...select.options].map((o) => [o.value, o.textContent])).toEqual(SHIPPED_LEAGUES.map((l) => [l, l]));
    expect(select.selectedOptions[0].textContent).toBe('HC Conquerors of Wraeclast');

    // A saved league the list lacks is offered last, and selected.
    bridge.push({ ...view, trade_league: 'Settlers', trade_leagues: [...SHIPPED_LEAGUES, 'Settlers'] });
    expect([...select.options].map((o) => o.value)).toEqual([...SHIPPED_LEAGUES, 'Settlers']);
    expect(select.value).toBe('Settlers');

    // After a refresh: the list the view now offers replaces the old one.
    const refreshed = ['Dawn of the Hunt', 'HC Dawn of the Hunt', 'Standard', 'Hardcore', 'HC Conquerors of Wraeclast'];
    bridge.push({
      ...view,
      trade_leagues: refreshed,
      trade_league_note: { kind: 'info', text: "Refreshed: 5 leagues, 1 of them added from GGG's exchange data." },
    });
    expect([...select.options].map((o) => o.value)).toEqual(refreshed);
    expect(select.value).toBe('HC Conquerors of Wraeclast');
    choose(select, 'Dawn of the Hunt');
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { trade_league: 'Dawn of the Hunt' } } }]);
  });

  it('trade_league_refresh_icon_sends_its_command', async () => {
    const bridge = fakeBridge(fixture('trade-league'));
    const root = await render(bridge);
    const refresh = refreshButton(root);

    // An icon button beside the select: its name and title say what it does,
    // the mark is hidden from screen readers, there is no visible text.
    expect(refresh.tagName).toBe('BUTTON');
    expect(refresh.getAttribute('type')).toBe('button');
    expect(refresh.getAttribute('title')).toBe(REFRESH_NAME);
    expect(text(refresh)).toBe('');
    expect(refresh.querySelector('svg')?.getAttribute('aria-hidden')).toBe('true');
    expect(refresh.parentElement).toBe(leagueSelect(root).parentElement);
    expect(refresh.outerHTML).not.toMatch(/https?:|href|pathofexile|poecdn/i);
    expect(refresh.disabled).toBe(false);
    expect(refresh.getAttribute('aria-busy')).toBeNull();

    // A click sends the command with no arguments, and nothing else.
    click(refresh);
    expect(bridge.calls).toEqual([{ name: 'refresh_trade_leagues', args: {} }]);

    // Opening the window, changing a setting or a new view sends no refresh.
    const quiet = fakeBridge(fixture('idle'));
    const quietRoot = await render(quiet);
    choose(overlaySection(quietRoot).querySelector('select')!, 'top-left');
    quiet.push(fixture('trade-league'));
    expect(quiet.calls.map((c) => c.name)).toEqual(['update_settings']);

    // Inside the app, the command goes out with no argument at all.
    const asked: Array<[string, unknown]> = [];
    mockIPC((cmd, payload) => {
      asked.push([cmd, payload]);
      return undefined;
    });
    await tauriSettingsBridge().command('refresh_trade_leagues', {});
    expect(asked).toEqual([['refresh_trade_leagues', {}]]);
  });

  it('trade_league_refresh_is_busy_while_running', async () => {
    const running = fixture('trade-league-refreshing');
    expect(running.trade_leagues_refreshing).toBe(true);
    const bridge = fakeBridge(running);
    const root = await render(bridge);
    const refresh = refreshButton(root);

    // Disabled and busy, the mark still; the note says a refresh runs.
    expect(refresh.disabled).toBe(true);
    expect(refresh.getAttribute('aria-busy')).toBe('true');
    expect(text(leagueNote(root))).toBe('Refreshing the league list…');
    click(refresh);
    expect(bridge.calls).toEqual([]);

    // The select stays usable meanwhile, the list as it was.
    const select = leagueSelect(root);
    expect(select.disabled).toBe(false);
    expect([...select.options].map((o) => o.value)).toEqual(running.trade_leagues);
    choose(select, 'Standard');
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { trade_league: 'Standard' } } }]);

    // The answer's view ends it: the button usable again, the note Rust's.
    bridge.push({
      ...running,
      trade_leagues_refreshing: false,
      trade_league_note: { kind: 'info', text: "Refreshed: 6 leagues, 2 of them added from GGG's exchange data." },
    });
    expect(refresh.disabled).toBe(false);
    expect(refresh.getAttribute('aria-busy')).toBeNull();
    expect(text(leagueNote(root))).toBe("Refreshed: 6 leagues, 2 of them added from GGG's exchange data.");
    click(refresh);
    expect(bridge.calls.at(-1)).toEqual({ name: 'refresh_trade_leagues', args: {} });
  });

  it('trade_league_refresh_note_is_shown', async () => {
    // Empty until something happens this run; a polite live region.
    const bridge = fakeBridge(fixture('trade-league'));
    const root = await render(bridge);
    const note = leagueNote(root);
    expect(note.getAttribute('aria-live')).toBe('polite');
    expect(text(note)).toBe('');
    expect(note.getAttribute('data-kind')).toBe('none');

    // A refused refresh: Rust's reason marked "!", in the warning colour,
    // the list and the saved league kept.
    const refused = fixture('trade-league-refresh-refused');
    bridge.push(refused);
    expect(note.getAttribute('data-kind')).toBe('error');
    expect(text(note)).toBe(`!${refused.trade_league_note!.text}`);
    expect(note.querySelector('.mark')?.getAttribute('aria-hidden')).toBe('true');
    expect(leagueSelect(root).value).toBe(refused.trade_league);
    expect([...leagueSelect(root).options].map((o) => o.value)).toEqual(SHIPPED_LEAGUES);

    // A refresh that added nothing says so, as Rust words it, with no mark.
    bridge.push({ ...refused, trade_league_note: { kind: 'info', text: "Refreshed: 4 leagues from GGG's exchange data, none of them new." } });
    expect(note.getAttribute('data-kind')).toBe('info');
    expect(text(note)).toBe("Refreshed: 4 leagues from GGG's exchange data, none of them new.");
    expect(note.querySelector('.mark')).toBeNull();

    // A saved league neither list holds: Rust's line, from the start, with no mark.
    const ended = 'The saved league is not in the current list and may have ended.';
    bridge.push({
      ...fixture('idle'),
      trade_league: 'Settlers',
      trade_leagues: [...SHIPPED_LEAGUES, 'Settlers'],
      trade_league_note: { kind: 'info', text: ended },
    });
    expect(text(note)).toBe(ended);
    expect(note.querySelector('.mark')).toBeNull();
    expect(leagueSelect(root).value).toBe('Settlers');
    expect(bridge.calls).toEqual([]);
  });

  it('cost_section_sends_show_cost', async () => {
    // Off by default: every view but the Cost section's own has it off and no note.
    for (const name of PREVIEW_STATES.filter((n) => !n.startsWith('cost-'))) {
      expect([fixture(name).show_cost, fixture(name).show_cost_note], name).toEqual([false, null]);
    }
    const bridge = fakeBridge(fixture('idle'));
    const root = await render(bridge);

    // After Trade, before Updates, which stays last.
    expect(SECTIONS.map((s) => s.id)).toEqual(SECTION_IDS);
    const region = costSection(root);
    expect(text(region.querySelector('h2'))).toBe('Cost');

    // One switch, named by its label, described by its help, off.
    const sw = costSwitch(root);
    expect(region.querySelectorAll('input, select, button')).toHaveLength(1);
    expect(text(sw.closest('label'))).toBe('Show average cost');
    expect(sw.checked).toBe(false);
    expect(text(document.getElementById(sw.getAttribute('aria-describedby')!.split(' ')[0]))).toBe(COST_HELP);

    // A click sends its one key; the switch follows the next view, not the click.
    sw.click();
    flushSync();
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { show_cost: true } } }]);
    expect(sw.checked).toBe(false);

    // Turned on in this run: the note says when prices are asked for, in a
    // polite live region the switch is described by.
    const turnedOn = fixture('cost-turned-on');
    bridge.push(turnedOn);
    expect(sw.checked).toBe(true);
    const note = region.querySelector('[role="status"]')!;
    expect(note.getAttribute('aria-live')).toBe('polite');
    expect(text(note)).toBe('Prices are asked for the next time the helper opens.');
    expect(sw.getAttribute('aria-describedby')!.split(' ')).toContain(note.id);

    // Saved on: no note. Off again sends false.
    bridge.push(fixture('cost-on'));
    expect(sw.checked).toBe(true);
    expect(text(note)).toBe('');
    sw.click();
    flushSync();
    expect(bridge.calls[1]).toEqual({ name: 'update_settings', args: { patch: { show_cost: false } } });
    expect(bridge.calls).toHaveLength(2);

    // Chance has no row: the window's switches are the screen watch, the
    // cost and the update check.
    expect([...root.querySelectorAll('input[role="switch"]')].map((s) => text(s.closest('label')))).toEqual([
      'Read the item from the screen',
      'Show average cost',
      'Automatically check for updates',
    ]);

    // Inside the app, the patch goes out as the bridge declares it.
    const asked: Array<[string, unknown]> = [];
    mockIPC((cmd, payload) => {
      asked.push([cmd, payload]);
      return undefined;
    });
    await tauriSettingsBridge().command('update_settings', { patch: { show_cost: true } });
    expect(asked).toEqual([['update_settings', { patch: { show_cost: true } }]]);
  });

  it('tauri_bridge_subscribes_then_asks', async () => {
    const asked: string[] = [];
    mockIPC(
      (cmd, payload) => {
        asked.push(cmd);
        if (cmd === 'get_app_settings') return fixture('idle');
        if (cmd === 'get_catalogue') return CATALOGUE;
        if (cmd === 'install_update') {
          expect(payload).toEqual({});
          return fixture('install-downloading');
        }
        return undefined;
      },
      { shouldMockEvents: true },
    );
    const views: SettingsView[] = [];
    const bridge = tauriSettingsBridge();
    const off = await bridge.start((v) => views.push(v));
    expect(asked).toContain('get_app_settings');
    expect(views.map((v) => v.install.state)).toEqual(['none']);

    // A view the shell sends on `ch:app-settings` is rendered ...
    expect(APP_SETTINGS_EVENT).toBe('ch:app-settings');
    await emit(APP_SETTINGS_EVENT, fixture('available'));
    expect(views.map((v) => v.install.state)).toEqual(['none', 'ready']);

    // ... and a command's own answer is not (the events carry every change).
    await bridge.command('install_update', {});
    expect(asked).toContain('install_update');
    expect(views).toHaveLength(2);

    off();
    await emit(APP_SETTINGS_EVENT, fixture('install-failed'));
    expect(views).toHaveLength(2);

    // The catalogue the blocked list picks from is the app's `get_catalogue`.
    expect(await bridge.catalogue()).toEqual(CATALOGUE);
    expect(asked).toContain('get_catalogue');
  });

  it('settings_bridge_retries_until_the_app_state_is_ready', async () => {
    // The window can load while the shell's setup still runs: until the
    // app's state is managed, Tauri rejects every command with this message.
    const asked: string[] = [];
    mockIPC(
      (cmd) => {
        asked.push(cmd);
        const answer = cmd === 'get_app_settings' ? fixture('idle') : cmd === 'get_catalogue' ? CATALOGUE : undefined;
        if (answer !== undefined && asked.filter((c) => c === cmd).length <= 2) {
          throw `state not managed for field \`app\` on command \`${cmd}\`. You must call \`.manage()\` before using this command`;
        }
        return answer;
      },
      { shouldMockEvents: true },
    );
    const errors = vi.spyOn(console, 'error').mockImplementation(() => {});
    const root = await render(tauriSettingsBridge());
    expect(root.querySelector('.window')?.getAttribute('data-state')).toBe('idle');
    expect(root.querySelector('section[aria-labelledby="section-blocked"] input[data-id]')).not.toBeNull();
    expect(asked.filter((c) => c === 'get_app_settings')).toHaveLength(3);
    expect(asked.filter((c) => c === 'get_catalogue')).toHaveLength(3);
    expect(errors).not.toHaveBeenCalled();
  });

  it('preview_reads_the_state_from_the_query', async () => {
    expect(parseSettingsPreviewQuery('')).toEqual({ state: 'idle', scale: null });
    expect(parseSettingsPreviewQuery('?state=install-failed&scale=2')).toEqual({ state: 'install-failed', scale: '2' });
    expect(parseSettingsPreviewQuery('?state=sideways&scale=3')).toEqual({ state: 'idle', scale: null });

    const root = await render(previewSettingsBridge('?state=install-downloading&scale=2'));
    expect(root.querySelector('.window')?.getAttribute('data-install')).toBe('downloading');
    expect(document.documentElement.dataset.previewScale).toBe('2');

    // The preview's picker reads the catalogue fixture.
    expect(await previewSettingsBridge('').catalogue()).toEqual(CATALOGUE);
    expect(root.querySelectorAll('section[aria-labelledby="section-blocked"] input[data-id]')).toHaveLength(
      CATALOGUE.flatMap((group) => group.entries).length,
    );
  });
});

describe('the Theme setting', () => {
  afterEach(() => {
    delete document.documentElement.dataset.theme;
  });

  const appearance = (root: HTMLElement): HTMLElement => root.querySelector('section[aria-labelledby="section-appearance"]') as HTMLElement;
  const themeSelect = (root: HTMLElement): HTMLSelectElement => appearance(root).querySelector('select') as HTMLSelectElement;

  it('appearance_comes_first_with_one_theme_select', async () => {
    expect(SECTIONS[0]).toMatchObject({ id: 'appearance', title: 'Appearance' });
    const root = await render(fakeBridge(fixture('idle')));
    const region = appearance(root);
    expect(region).not.toBeNull();
    expect(text(region.querySelector('h2'))).toBe('Appearance');
    // The section itself carries the marker the legacy comparison removes,
    // heading and all; no other element does.
    expect(region.matches('[data-theme-setting]')).toBe(true);
    expect(root.querySelectorAll('[data-theme-setting]')).toHaveLength(1);
    const select = themeSelect(root);
    expect(select.closest('[data-theme-setting]')).toBe(region);
    // A labelled select: "Theme", with Exile then Claude.
    expect(text(select.closest('label')).startsWith('Theme')).toBe(true);
    expect([...select.options].map((o) => [o.text, o.value])).toEqual([
      ['Exile', 'exile'],
      ['Claude', 'claude'],
    ]);
    expect(select.value).toBe('exile');
  });

  it('theme_select_sends_update_settings_and_follows_the_view', async () => {
    const view = fixture('idle');
    expect(view.theme).toBe('exile');
    const bridge = fakeBridge(view);
    const root = await render(bridge);
    choose(themeSelect(root), 'claude');
    flushSync();
    // The same argument shape the Updates toggle uses, and nothing else.
    expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { theme: 'claude' } } }]);
    // The page follows the next view, not its own choice.
    expect(document.documentElement.dataset.theme).toBe('exile');
    bridge.push({ ...view, theme: 'claude' });
    expect(themeSelect(root).value).toBe('claude');
    expect(document.documentElement.dataset.theme).toBe('claude');
    expect(root.querySelector('.material-art')).toBeNull();
    bridge.push(view);
    expect(themeSelect(root).value).toBe('exile');
    expect(document.documentElement.dataset.theme).toBe('exile');
    expect(root.querySelectorAll('.material-art')).toHaveLength(1);
  });

  it('a_view_without_a_theme_is_exile', async () => {
    const view = fixture('idle') as Partial<SettingsView>;
    delete view.theme;
    expect(settingsProblems(view)).toEqual([]);
    const root = await render(fakeBridge(view as SettingsView));
    expect(document.documentElement.dataset.theme).toBe('exile');
    expect(themeSelect(root).value).toBe('exile');
    // An unknown theme is drift the checker reports.
    expect(settingsProblems({ ...fixture('idle'), theme: 'sepia' })).not.toEqual([]);
  });

  it('exile_until_the_first_view_arrives', async () => {
    document.documentElement.dataset.theme = 'claude';
    const root = await render(fakeBridge(null), false);
    expect(document.documentElement.dataset.theme).toBe('exile');
    expect(appearance(root)).toBeNull();
  });

  it('preview_takes_the_theme_from_the_query', async () => {
    const root = await render(previewSettingsBridge('?state=idle&theme=claude'));
    expect(document.documentElement.dataset.theme).toBe('claude');
    expect(themeSelect(root).value).toBe('claude');
    const root2 = await render(previewSettingsBridge('?state=idle&theme=sideways'));
    expect(themeSelect(root2).value).toBe('exile');
  });
});
