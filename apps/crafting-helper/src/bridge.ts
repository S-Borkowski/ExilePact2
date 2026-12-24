// The one door between a page and the Rust shell. Rust decides, the page
// renders: the shell pushes a fresh `View` on `ch:view`, to the main window
// and the overlay, after every change; the page sends a command and waits
// for the next `ch:view`, never patching its copy of the view. A page's
// start-up commands are asked again while the shell has not finished its
// setup (`untilManaged`), so no window stays blank on a slow start.
//
// Outside Tauri (`npm run dev`), `previewBridge` renders one of the view
// fixtures under `fixtures/views/`, chosen by the query:
//
//   http://127.0.0.1:1422/?state=grabbed-item
//   http://127.0.0.1:1422/overlay.html?state=overlay-active&scene=bright
//   http://127.0.0.1:1422/?state=craft-planning&theme=claude
//
// `theme` (`exile` or `claude`) overrides the fixture's own theme, as the
// quest tracker's previews do.
//
// Commands are logged, not acted on: the preview has no app behind it, so a
// paste is not shown as a grab, a target change does not re-plan, and the
// Craft of Exile button and the trade panel's search open nothing. The currency pickers read the
// catalogue once, from `get_catalogue` in the app and from
// `fixtures/catalogue.json` in the preview. The fixtures are reached only
// behind `import.meta.env.DEV`, which is false in `vite build`, so the
// release bundle carries none of them.

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { type CatalogueGroup, type OverlayPosition, type Theme, type TradeSelection, type View, catalogueProblems, viewProblems } from './ipc';
import { previewTheme } from './theme';

export const VIEW_EVENT = 'ch:view';

/** Every command the main window sends, with its arguments. `get_view` is the bridge's own. */
export interface CommandArgs {
  /**
   * The text a paste into the main window carried, read from the paste
   * event itself; the app validates it as it does a hotkey grab, and reads
   * no clipboard for it.
   */
  grab_text: { text: string };
  /** The header's Settings button: opens the Settings window, or brings it up. */
  open_settings: Record<string, never>;
  /**
   * *Plan without an item*. With a `base`, a white item of it at item `level`
   * (a whole number from 1 to 100, or null for the default) is planned in
   * place of the item now, marked `imaginary`; the targets that still fit are
   * kept. With `base` null only the picker's class and level change, and the
   * next view lists that class's base types; the planned item stays. The app
   * refuses an unknown class or base, another level, or a craft in progress
   * whole, and the status line says why.
   */
  plan_base: { class: string; base: string | null; level: number | null };
  /**
   * The whole list of targets, in the order chosen; `floor` null is "as
   * high as possible". The app refuses the list whole when an id or a floor
   * does not fit the item, and drops repeats.
   */
  set_targets: { targets: TargetPick[] };
  /** The whole effective blocked list for this craft, catalogue ids only; Settings is never changed by it. */
  set_craft_blocked: { blocked: string[] };
  /**
   * The base price of the craft at hand, in Exalted Orbs (a number from 0
   * up), or null to clear it. Kept in memory for the craft, never saved;
   * counted once per finished item with *Show average cost* on.
   */
  set_base_price: { price: number | null };
  /** Previews another applicable route. */
  choose_route: { blueprint: string };
  /** Starts the guide on the previewed route. */
  accept_craft: Record<string, never>;
  /**
   * Since 1.0.2: takes a route the better-route proposal offers (its
   * `blueprint`), on the item as it is now, the history cleared; refused,
   * the craft is unchanged and the status line says why. Since 1.0.4, with
   * the offer to mark a missed modifier shown, its `blueprint` (the guide's
   * own) accepts it: the craft's marks switch goes on. Since 1.0.5 the same
   * accepts the last-resort offer, and the craft's last-resort switch goes on.
   */
  switch_route: { blueprint: string };
  /** Since 1.0.2: dismisses the better-route proposal, since 1.0.4 the offer to mark a missed modifier, and since 1.0.5 the last-resort offer; the route is kept. */
  keep_route: Record<string, never>;
  /** Back to planning on the latest item, targets and this craft's blocked changes kept, history cleared. */
  end_craft: Record<string, never>;
  /**
   * The header's Craft of Exile button. It takes nothing: the app holds the
   * one address it opens, and the page names none.
   */
  open_craft_of_exile: Record<string, never>;
  /**
   * The trade panel's whole selection (class, base types or any, item level,
   * picks with their floors, what to search for, open or closed); the app refuses it whole when
   * something does not fit, and keeps the last one. It names no address.
   */
  set_trade_search: { search: TradeSelection };
  /**
   * The trade panel's Search button. It takes nothing: the app builds the
   * link from its own state and the saved league, and opens it in the
   * default browser when it is the only one; the page names no address.
   */
  open_trade_search: Record<string, never>;
  /**
   * One base type's Search button: `base` is a `trade.searches` entry's. The
   * app opens the link it built for it, and nothing for any other value.
   */
  open_trade_base: { base: string };
}

/** One target as `set_targets` sends it. */
export interface TargetPick {
  mod_id: string;
  floor: number | null;
}
export type Command = keyof CommandArgs;
/** How a component sends a command: fire and forget, the next view answers. */
export type Send = <C extends Command>(name: C, args: CommandArgs[C]) => void;

/** What `update_settings` takes: any of these keys; the app refuses any other, and a position that is not one of the six. */
export interface SettingsPatch {
  check_updates?: boolean;
  /** The whole list, which replaces the saved one. */
  blocked_currencies?: string[];
  overlay_position?: OverlayPosition;
  screen_watch?: boolean;
  /** The league the trade search opens in; the app trims it and refuses an empty, overlong or control-character name. */
  trade_league?: string;
  /** The look every window draws; the app refuses anything but `exile` or `claude`. */
  theme?: Theme;
  /** *Show average cost*; turned on, nothing is sent until the next open. */
  show_cost?: boolean;
}

/**
 * The Settings window's commands, with their arguments; each answers with
 * the window's view (`SettingsView`, fixtures under `fixtures/app-settings/`),
 * and the shell also pushes it on `ch:app-settings` after every change.
 * `update_settings`, `set_hotkey` and `install_update` reject with a
 * one-line reason when refused. `install_update` is the only way an install
 * starts; no command opens a release page or a browser. `refresh_trade_leagues`
 * is the only one that asks GGG's exchange data anything (one ended hour,
 * read for league names only); no command asks for prices, which the app
 * asks for once at start with *Show average cost* on.
 */
export interface SettingsCommandArgs {
  get_app_settings: Record<string, never>;
  update_settings: { patch: SettingsPatch };
  /** The new global hotkey; the app refuses Ctrl+Alt+C in any spelling and keeps the old one. */
  set_hotkey: { hotkey: string };
  check_for_updates: Record<string, never>;
  install_update: Record<string, never>;
  cancel_update: Record<string, never>;
  /**
   * The Trade section's refresh icon: the app asks GGG's exchange data for
   * one ended hour on a thread of its own, reads its league names, and
   * answers at once, marked refreshing. It takes nothing, so the page names
   * no address.
   */
  refresh_trade_leagues: Record<string, never>;
}
export type SettingsCommand = keyof SettingsCommandArgs;

/** The event that carries the Settings window's view. */
export const APP_SETTINGS_EVENT = 'ch:app-settings';

export interface Bridge {
  /** `tauri` inside the app, `preview` in a browser over the dev server. */
  readonly kind: 'tauri' | 'preview';
  /** Subscribes to `ch:view`, then delivers the current view; resolves to an unsubscribe. */
  start(onView: (view: View) => void): Promise<() => void>;
  /** Sends one command. A failure is logged; the next `ch:view` shows the state either way. */
  command<C extends Command>(name: C, args: CommandArgs[C]): Promise<void>;
  /** The catalogue the currency pickers list, read once. */
  catalogue(): Promise<CatalogueGroup[]>;
}

function warnIfOff(what: string, problems: string[]): void {
  if (problems.length > 0) console.warn(`crafting-helper: ${what} differs from the IPC types`, problems);
}

/** How often, and for how long, a start-up command is asked again while the app's state is not ready. */
export interface RetryTiming {
  /** Milliseconds between tries. */
  every: number;
  /** Milliseconds after the first try at which the last rejection is passed on. */
  giveUpAfter: number;
}

const START_RETRY: RetryTiming = { every: 150, giveUpAfter: 10_000 };

/**
 * Tauri's rejection for a command called before the shell has managed the
 * state it takes (`state not managed for field ...`). The windows load while
 * the shell's setup still runs, so a page's first commands can meet it.
 */
function isNotManaged(error: unknown): boolean {
  return String(error).includes('state not managed');
}

/**
 * Runs a page's start-up command (`get_view`, `get_catalogue`,
 * `get_app_settings`), asking again while the app's state is not managed
 * yet, so a window that loaded before the shell finished its setup still
 * gets its first view. Any other rejection is passed on at once, and so is
 * that one after `giveUpAfter`.
 */
export async function untilManaged<T>(call: () => Promise<T>, timing: RetryTiming = START_RETRY): Promise<T> {
  const started = Date.now();
  for (;;) {
    try {
      return await call();
    } catch (error) {
      if (!isNotManaged(error) || Date.now() - started >= timing.giveUpAfter) throw error;
    }
    await new Promise((resolve) => setTimeout(resolve, timing.every));
  }
}

/**
 * The catalogue from the app (`get_catalogue`, which both windows may call):
 * every crafting item the blocked list may name, grouped by kind. The
 * Settings window's bridge reads it the same way.
 */
export async function readCatalogue(): Promise<CatalogueGroup[]> {
  const groups = await untilManaged(() => invoke<CatalogueGroup[]>('get_catalogue'));
  warnIfOff('get_catalogue', catalogueProblems(groups));
  return groups;
}

const PREVIEW_CATALOGUE: Record<string, () => Promise<unknown>> = import.meta.env.DEV
  ? import.meta.glob('../fixtures/catalogue.json', { import: 'default' })
  : {};

/** The catalogue in the preview: `fixtures/catalogue.json`, which `ch-app`'s fixtures test writes. */
export async function previewCatalogue(): Promise<CatalogueGroup[]> {
  const load = PREVIEW_CATALOGUE['../fixtures/catalogue.json'];
  if (!load) throw new Error('crafting-helper preview: no catalogue fixture (the preview runs on the dev server only)');
  return JSON.parse(JSON.stringify(await load())) as CatalogueGroup[];
}

/** The bridge inside the Tauri app, for the main window and the overlay alike. */
export function tauriBridge(): Bridge {
  return {
    kind: 'tauri',
    async start(onView) {
      const off = await listen<View>(VIEW_EVENT, (event) => {
        warnIfOff(`a ${VIEW_EVENT}`, viewProblems(event.payload));
        onView(event.payload);
      });
      // Subscribed first, so a view pushed while this call runs is not lost;
      // the later of the two simply wins.
      const view = await untilManaged(() => invoke<View>('get_view'));
      warnIfOff('get_view', viewProblems(view));
      onView(view);
      return off;
    },
    async command(name, args) {
      try {
        await invoke(name, args as unknown as Record<string, unknown>);
      } catch (error) {
        console.error(`crafting-helper: ${name} failed`, error);
      }
    },
    catalogue: readCatalogue,
  };
}

type Loader = () => Promise<unknown>;

const PREVIEW_FIXTURES: Record<string, Loader> = import.meta.env.DEV
  ? import.meta.glob('../fixtures/views/*.json', { import: 'default' })
  : {};

/** The fixture the main window's preview shows with no `state` in the query. */
export const DEFAULT_PREVIEW_VIEW = 'grabbed-item';
/** The fixture the overlay's preview shows with no `state` in the query. */
export const DEFAULT_OVERLAY_PREVIEW_VIEW = 'overlay-active';

/** The fixture a query's `state` names, or `fallback` for none or an unknown one. */
export function previewViewName(search: string, fallback: string = DEFAULT_PREVIEW_VIEW): string {
  const name = new URLSearchParams(search).get('state');
  return name && PREVIEW_FIXTURES[`../fixtures/views/${name}.json`] ? name : fallback;
}

/** The bridge in a browser: a fixture view from the URL query, commands logged. */
export function previewBridge(
  search: string,
  fallback: string = DEFAULT_PREVIEW_VIEW,
): Bridge & { readonly calls: Array<{ name: Command; args: unknown }> } {
  const calls: Array<{ name: Command; args: unknown }> = [];
  return {
    kind: 'preview',
    calls,
    async start(onView) {
      const load = PREVIEW_FIXTURES[`../fixtures/views/${previewViewName(search, fallback)}.json`];
      if (!load) throw new Error('crafting-helper preview: no view fixtures (the preview runs on the dev server only)');
      // A fresh copy, so nothing leaks into the module's cached JSON.
      const view = JSON.parse(JSON.stringify(await load())) as View;
      const theme = previewTheme(search);
      if (theme) view.theme = theme;
      onView(view);
      return () => {};
    },
    async command<C extends Command>(name: C, args: CommandArgs[C]) {
      calls.push({ name, args });
      console.info(`crafting-helper preview: ${name}`, args);
    },
    catalogue: previewCatalogue,
  };
}
