<script lang="ts">
  // The main window's root: renders the last `View` the bridge delivered and
  // turns a paste into the window into `grab_text`. The shell answers every
  // command with a new view; nothing here changes the view itself. The
  // catalogue the currency picker lists is read once, at the start. While
  // the view's trade part is open, the trade panel takes the craft area's
  // place; the craft goes on underneath, untouched.
  //
  // The view's theme marks the document (`theme.ts`); Exile also draws the
  // steel/masonry kit's frame over the window and the kit's masonry in the
  // well behind the content (`steel.css`), and Claude draws neither. Under
  // Exile the header, the craft area and the status line sit in one box
  // inside the frame (`.app-body`); when the text is so large that the
  // panes would keep under `MIN_PANE` px, that box scrolls as a whole
  // instead (`data-scroll="whole"`), inside the frame's clear interior.
  // Claude renders today's markup, with no such box.
  import { onDestroy, onMount, tick } from 'svelte';
  import type { Bridge, Command, CommandArgs } from './bridge';
  import type { CatalogueGroup, View } from './ipc';
  import { pastedText } from './paste';
  import CraftArea from './craft/CraftArea.svelte';
  import StatusLine from './components/StatusLine.svelte';
  import TradePanel from './trade/TradePanel.svelte';
  import { plainSelection } from './trade/selection';
  import MaterialFrame from './components/MaterialFrame.svelte';
  import masonry from '../theme/materials/raster/masonry-charcoal.png';
  import { applyTheme } from './theme';

  let { bridge }: { bridge: Bridge } = $props();

  const uid = $props.id();

  let view = $state<View | null>(null);
  let catalogue = $state<CatalogueGroup[]>([]);
  let stop: (() => void) | null = null;
  let page = $state<HTMLElement | null>(null);
  let body = $state<HTMLElement | null>(null);
  let whole = $state(false);
  let findButton = $state<HTMLButtonElement | null>(null);

  const tradeOpen = $derived(view?.trade.selection.open ?? false);
  const exile = $derived(view?.theme !== 'claude');

  $effect(() => {
    applyTheme(document.documentElement, view?.theme);
  });

  /** Under this many px left for the panes, Exile scrolls the window's whole content. */
  const MIN_PANE = 160;

  // The fixed parts' heights (the header, the status line, the trade
  // panel's head and the bars) do not depend on the mode, so the choice
  // never flips back and forth.
  $effect(() => {
    const el = body;
    void view;
    if (!el || typeof ResizeObserver === 'undefined') return;
    const fixedParts = () => [
      ...el.querySelectorAll<HTMLElement>(':scope > .top, :scope > .status, :scope > .craft > .bar, :scope > .trade > .head, :scope > .trade > .bar'),
    ];
    const measure = () => {
      const fixed = fixedParts().reduce((sum, part) => sum + part.offsetHeight, 0);
      whole = el.clientHeight - fixed < MIN_PANE;
    };
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    for (const part of fixedParts()) observer.observe(part);
    measure();
    return () => observer.disconnect();
  });
  let shownOpen: boolean | null = null;
  /** The panel was opened from the craft area's own button, not the header's. */
  let fromBar = false;

  // Opening the panel moves focus to its heading; closing it, either way,
  // moves focus back to the button that opened it: the header's, or the one
  // beside Start crafting on an item nobody holds, while that is still
  // there. The first view moves nothing.
  $effect(() => {
    const open = tradeOpen;
    if (view !== null && shownOpen !== null && open !== shownOpen) {
      void tick().then(() => {
        if (open) page?.querySelector<HTMLElement>('[data-trade-heading]')?.focus();
        else ((fromBar ? page?.querySelector<HTMLElement>('[data-find-base]') : null) ?? findButton)?.focus();
        if (!open) fromBar = false;
      });
    }
    if (view !== null) shownOpen = open;
  });

  /** Opens the panel, or closes it while open, with the selection as the view holds it: the header's button, and the craft area's. */
  function toggleTrade(): void {
    if (!view) return;
    const sel = view.trade.selection;
    send('set_trade_search', { search: { ...plainSelection(sel), open: !sel.open } });
  }

  /** The craft area's Find a base on trade, the main action on an item nobody holds. */
  function findBase(): void {
    fromBar = true;
    toggleTrade();
  }

  function send<C extends Command>(name: C, args: CommandArgs[C]): void {
    void bridge.command(name, args);
  }

  /** Ctrl+V anywhere in the window but an editable field: the pasted text is the grab. */
  function onPaste(event: Event): void {
    const text = pastedText(event);
    if (text === null) return;
    event.preventDefault();
    send('grab_text', { text });
  }

  onMount(() => {
    let live = true;
    bridge
      .start((next) => {
        view = next;
      })
      .then(
        (unsubscribe) => {
          if (live) stop = unsubscribe;
          else unsubscribe();
        },
        (error) => console.error('crafting-helper: the bridge did not start', error),
      );
    bridge.catalogue().then(
      (groups) => {
        if (live) catalogue = groups;
      },
      (error) => console.error('crafting-helper: the catalogue did not load', error),
    );
    return () => {
      live = false;
    };
  });

  onDestroy(() => {
    stop?.();
  });
</script>

<svelte:window onpaste={onPaste} />

{#snippet appContents(view: View)}
  <header class="top">
    <h1 class="caps">Crafting Helper</h1>
    <!-- Opens a panel in this window, not the browser: no outward mark. -->
    <button
      type="button"
      class="btn find"
      aria-pressed={tradeOpen ? 'true' : 'false'}
      bind:this={findButton}
      onclick={() => {
        fromBar = false;
        toggleTrade();
      }}>Find a base on trade</button
    >
    <!-- Sends the command alone: the app holds the one address it opens
         in the default browser, and this page holds none. -->
    <button type="button" class="btn coe" aria-describedby="{uid}-coe" onclick={() => send('open_craft_of_exile', {})}>
      <span>Explore more crafting on Craft of Exile</span>
      <svg class="out" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false">
        <path d="M4.5 2.5h5v5M9.5 2.5 3 9" fill="none" stroke="currentColor" stroke-width="1.5" />
      </svg>
    </button>
    <span class="visually-hidden" id="{uid}-coe">Opens Craft of Exile in your web browser</span>
    <!-- Opens the Settings window; names a newer version a check found, in words. -->
    <button
      type="button"
      class="btn settings"
      aria-label={view.update_available ? `Settings, update ${view.update_available} available` : undefined}
      onclick={() => send('open_settings', {})}
    >
      <span>Settings</span>
      {#if view.update_available}
        <span class="update-mark"><span class="dot" aria-hidden="true" data-art-placeholder="ch-update-dot"></span>Update {view.update_available}</span>
      {/if}
    </button>
  </header>
  {#if tradeOpen}
    <TradePanel trade={view.trade} {send} />
  {:else}
    <CraftArea {view} {catalogue} {send} {findBase} />
  {/if}
  <StatusLine status={view.status} />
{/snippet}

{#if view}
  <div
    class="app"
    data-state={view.grab ? 'grabbed' : 'empty'}
    data-mode={view.craft.mode}
    style:--well-image={exile ? `url("${masonry}")` : null}
    bind:this={page}
  >
    {#if exile}
      <MaterialFrame />
      <div class="app-body" data-scroll={whole ? 'whole' : 'panes'} bind:this={body}>{@render appContents(view)}</div>
    {:else}
      {@render appContents(view)}
    {/if}
  </div>
{:else}
  <div class="app loading" aria-busy="true"></div>
{/if}

<style>
  /* The header, the craft area taking the rest, the status line last. */
  .app {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    height: 100%;
    min-width: 0;
  }

  /* From 760 px: title, then the three buttons at the right end. Below, the
     Find a base on trade and Craft of Exile buttons take their own row under
     the title, in that order. */
  .top {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto;
    grid-template-areas: 'title find coe settings';
    align-items: center;
    gap: calc(var(--space-unit) * 2) calc(var(--space-unit) * 3);
    padding: calc(var(--space-unit) * 4) calc(var(--space-unit) * 5) calc(var(--space-unit) * 3);
    border-bottom: var(--border-width) solid var(--color-panel-divider);
  }

  h1 {
    grid-area: title;
    margin: 0;
    font-size: 22px;
    line-height: 28px;
    color: var(--color-text-primary);
  }

  .find {
    grid-area: find;
  }

  .find[aria-pressed='true'] {
    border-color: var(--color-edit-accent);
    background: var(--color-select-active-bg);
  }

  .coe {
    grid-area: coe;
  }

  .settings {
    grid-area: settings;
  }

  .out {
    flex: none;
  }

  @media (max-width: 759px) {
    .top {
      grid-template-columns: auto auto minmax(0, 1fr) auto;
      grid-template-areas:
        'title title title settings'
        'find coe . .';
    }

    .find,
    .coe {
      justify-self: start;
    }
  }

  /* An available update: its version in words, a green dot beside it. */
  .update-mark {
    display: inline-flex;
    align-items: center;
    gap: calc(var(--space-unit) * 1.5);
    padding-left: calc(var(--space-unit) * 2);
    border-left: var(--border-width) solid var(--color-panel-divider);
    color: var(--want);
    font-weight: 700;
  }

  .dot {
    width: 6px;
    height: 6px;
    background: var(--want);
  }
</style>
