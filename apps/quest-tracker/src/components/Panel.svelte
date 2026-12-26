<script lang="ts">
  // The expanded panel: header, the status line, the body the view's frame
  // names, and in edit mode the way back to play mode. Claude keeps its
  // cut-corner ring and edit accent; Exile uses only its custom art frame
  // (the steel/masonry kit's neutral steel nine-slice) over a masonry well.
  // Background opacity never fades text, icons or the visible frame.
  //
  // Exile keeps every painted line off the frame's artwork (`approved.css`):
  // the compact title bar and the footer sit between the corner knots in
  // the frame's top and bottom bands, and only the body scrolls, its clip
  // inside the rails. When the fixed chrome leaves the body too little room
  // (a small window, a large scale, enlarged text), the whole content scrolls
  // instead, in a well inset below and above the knots' reach.
  //
  // The panel fills the window inside its shadow margin, in both directions,
  // and its body scrolls: the player sizes the window, the scale only zooms
  // its content (0.1.1). The margin stays 12 window pixels at every scale
  // (the overlay divides it by the zoom), so the frame keeps its size on
  // screen while the scale changes. In edit mode its four edges and four corners are resize
  // handles, bands that straddle the border with the matching cursor and
  // nothing drawn; a left press starts the window's resize from that edge
  // (`resize`, the bridge's window resize), as the header's press moves it.
  // Play mode has none: the window is click-through there.
  import { RESIZE_DIRECTIONS, type ResizeDirection, type Send } from '../bridge';
  import type { QuestRow as Row, StatusKind, View, Worth } from '../ipc';
  import { WORTH_ICON, WORTH_LABEL } from '../labels';
  import ActSection from './ActSection.svelte';
  import CharacterPicker from './CharacterPicker.svelte';
  import EmptyState from './EmptyState.svelte';
  import Header from './Header.svelte';
  import Icon from './Icon.svelte';
  import MaterialFrame from './MaterialFrame.svelte';
  import masonry from '../../theme/materials/raster/masonry-charcoal.png';
  import QuestDetail from './QuestDetail.svelte';
  import QuestRow from './QuestRow.svelte';
  import Settings from './Settings.svelte';
  import { useTranslation } from '../i18n';

  const t = useTranslation();

  let {
    view,
    send,
    drag = () => {},
    resize = () => {},
  }: { view: View; send: Send; drag?: () => void; resize?: (direction: ResizeDirection) => void } = $props();

  const edit = $derived(view.mode === 'edit');
  // Modes change input and controls; only the saved theme chooses the material.
  const journal = $derived(view.settings.theme !== 'claude');
  let panelElement = $state<HTMLDivElement>();
  let wholeScroll = $state(false);
  // What the fixed-chrome layout spends besides the chrome and the body (the
  // content's insets): whole-content scrolling moves them into margins, and
  // the test below must not depend on the layout it chooses, or it would flip
  // back and forth. Measured as drawn, like every height here, so the units
  // agree under the preview's CSS zoom as under the app's webview zoom.
  let insets = 0;

  // Text enlargement can make the fixed chrome taller than the window.
  // Keep all content reachable in one scroll area in that case. This affects
  // presentation only; native bounds and the received view never change.
  // Exile also scrolls the whole content when the body would be shorter than
  // its tallest row or control, which it could then never show at once.
  $effect(() => {
    view.frame; view.mode; view.status; view.settings.theme; view.next_up; view.acts; view.detail; view.characters;
    if (!panelElement || typeof ResizeObserver === 'undefined') return;
    const panel = panelElement.querySelector<HTMLDivElement>(':scope > .panel-content') ?? panelElement;
    const measure = () => {
      const drawn = (element: Element | null) => element?.getBoundingClientRect().height ?? 0;
      const total = drawn(panelElement!);
      // Drawn pixels per CSS pixel: the preview's CSS zoom; 1 under the webview zoom.
      const ratio = panelElement!.offsetHeight > 0 ? total / panelElement!.offsetHeight : 1;
      const chrome = [...panel.children]
        .filter((child) => !child.classList.contains('body'))
        .reduce((height, child) => height + drawn(child), 0);
      if (!wholeScroll || panel === panelElement) insets = total - chrome - drawn(panel.querySelector(':scope > .body'));
      const remaining = total - insets - chrome;
      const tallest = items().reduce((height, item) => Math.max(height, drawn(item)), 0);
      wholeScroll = remaining < Math.max(72 * ratio, tallest + 8 * ratio);
    };
    const items = () => (journal ? [...panel.querySelectorAll(':scope > .body :is(button, .row, input, select)')] : []);
    const observer = new ResizeObserver(measure);
    observer.observe(panel);
    for (const child of panel.children) observer.observe(child);
    // A row grows when the web fonts arrive, inside a body whose own size stays.
    for (const item of items()) observer.observe(item);
    measure();
    return () => observer.disconnect();
  });

  function pressEdge(event: PointerEvent, direction: ResizeDirection): void {
    if (event.button !== 0) return;
    event.preventDefault();
    resize(direction);
  }

  function pressDragSurface(event: PointerEvent): void {
    if (!edit || event.button !== 0) return;
    if (event.target instanceof Element && event.target.closest('button, input, select, textarea, a, [role="button"]')) return;
    drag();
  }
  const STATUS_ICON = { ok: 'ui-check', info: null, warn: 'ui-warning', error: 'ui-warning' } as const;

  // Next up arrives sorted by worth (worth it, optional, not worth it). A
  // label goes above the first row of each run; the order stays the view's.
  // In Exile each run is a section its label names (`uid` keeps the ids
  // unique per panel).
  const uid = $props.id();

  function byWorth(rows: Row[]): Array<{ worth: Worth; rows: Row[] }> {
    const groups: Array<{ worth: Worth; rows: Row[] }> = [];
    for (const row of rows) {
      const last = groups[groups.length - 1];
      if (last && last.worth === row.worth) last.rows.push(row);
      else groups.push({ worth: row.worth, rows: [row] });
    }
    return groups;
  }

  const groups = $derived(byWorth(view.next_up));

  // The empty frames whose body already states the condition, and the status
  // kind the shell sends for it: the line over them would say it twice
  // (finish review F7). Any other kind there is another problem and shows.
  const STATED_BY_BODY: Partial<Record<View['frame'], StatusKind>> = {
    'empty-no-log': 'error',
    'empty-waiting': 'info',
  };
  const status = $derived(view.status && STATED_BY_BODY[view.frame] === view.status.kind ? null : view.status);
</script>

{#snippet panelContents()}
    <Header {view} {send} {drag} />
    {#if status}
      {@const icon = STATUS_ICON[status.kind]}
      <p class="status-line" role="status" data-kind={status.kind}>
        {#if icon}<Icon id={icon} size="14px" />{/if}
        <span>{t(status.text)}</span>
      </p>
    {/if}
    <div class="body">
      {#if view.frame === 'panel-campaign'}
        {#each view.acts as act (act.act)}
          <ActSection {act} {edit} {send} exile={journal} />
        {/each}
      {:else if view.frame === 'panel-next-up'}
        {#if view.game_goals && view.next_up.length}
          <section class="game-goals" aria-label={t('In-game objectives')}>
            <p class="journal-label"><span>{t('In-game objectives')}</span><span>{view.next_up.length}</span></p>
            {#each view.next_up as row (row.id)}
              <button type="button" class="live-goal" disabled={!edit}
                aria-label={[row.name, row.current_step, row.current_tip].filter(Boolean).join(' · ')}
                onclick={() => send('open_detail', { questId: row.id })}>
                <span class="objective-name">{row.name}</span>
                {#if row.current_step}<span class="objective-text">{row.current_step}</span>{/if}
                {#if row.current_tip}<span class="objective-tip">{row.current_tip}</span>{/if}
              </button>
            {/each}
          </section>
        {:else if view.next_up.length === 0}
          <p class="note">{t('Nothing available or in progress in this act.')}</p>
        {:else}
          {#each groups as group, i (i)}
            {#if journal}
              <!-- Exile: each worth group is a section, labelled by its heading,
                   with the kit divider above every heading but the first and
                   only a fine line between its own quests (owner, Live 3). -->
              <section class="worth-group" data-worth={group.worth} aria-labelledby="{uid}-group-{i}">
                {#if i > 0}<div class="section-break" aria-hidden="true"></div>{/if}
                <p class="group-label" id="{uid}-group-{i}"><Icon id={WORTH_ICON[group.worth]} size="16px" /><span>{t(WORTH_LABEL[group.worth])}</span></p>
                {#each group.rows as row, j (row.id)}
                  <QuestRow {row} {edit} {send} exile divider={j < group.rows.length - 1} />
                {/each}
              </section>
            {:else}
              <p class="group-label">{t(WORTH_LABEL[group.worth])}</p>
              {#each group.rows as row (row.id)}
                <QuestRow {row} {edit} {send} exile={journal} />
              {/each}
            {/if}
          {/each}
        {/if}
      {:else if view.frame === 'quest-detail' && view.detail}
        <QuestDetail detail={view.detail} {edit} {send} exile={journal} />
      {:else if view.frame === 'character-picker'}
        <CharacterPicker {view} {send} />
      {:else if view.frame === 'settings'}
        <Settings {view} {send} />
      {:else if view.frame.startsWith('empty-')}
        <EmptyState {view} {send} />
      {/if}
    </div>
    {#if journal}<div class="footer-rail" aria-hidden="true"></div>{/if}
    {#if edit}
      <button type="button" class="back-to-play" aria-label={journal ? `${view.settings.hotkey} ${t('returns to play mode (click-through)')}` : undefined} onclick={() => send('set_mode', { mode: 'play' })}>
        {#if journal}<span>{view.settings.hotkey} · {t('Play')}</span>{:else}
        <Icon id="ui-click-through" size="12px" />
        <span><span class="key">{view.settings.hotkey}</span> {t('returns to play mode (click-through)')}</span>
        {/if}
      </button>
    {:else if journal}
      <div class="play-footer">{view.settings.hotkey} · {t('Edit')}</div>
    {/if}
{/snippet}

<div class="panel-shadow" data-material={journal ? 'journal' : 'compact'}>
  {#if journal}<MaterialFrame />{/if}
  {#if edit && journal}
    <!-- Fixed inside the top rail, outside the scroll well and resize bands. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="frame-drag-region" aria-hidden="true" title="Drag to move Quest Tracker" onpointerdown={pressDragSurface}></div>
  {/if}
  <div bind:this={panelElement} class="panel cut" class:edit style:--well-image={journal ? `url("${masonry}")` : null} data-scroll={wholeScroll ? 'whole' : 'body'} data-material={view.settings.theme === 'claude' ? 'claude' : journal ? 'journal' : 'compact'}>
    {#if view.settings.theme !== 'claude'}
      <div class="panel-content">{@render panelContents()}</div>
    {:else}
      {@render panelContents()}
    {/if}
  </div>
  {#if edit}
    {#each RESIZE_DIRECTIONS as direction (direction)}
      <!-- A mouse gesture on the window's own frame, which the keyboard has
           no use for: the window keeps its size otherwise. -->
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="resize-edge" data-resize={direction} aria-hidden="true" onpointerdown={(e) => pressEdge(e, direction)}></div>
    {/each}
  {/if}
</div>

<style>
  .game-goals {
    margin: 0;
    text-align: left;
  }
  .journal-label {
    display: flex;
    justify-content: space-between;
    color: #cfb680;
    font-family: var(--font-family);
    margin: 4px 2px 0;
    font-weight: 600;
    letter-spacing: .06em;
    font-size: 12px;
  }
  .game-goals .live-goal {
    display: flex;
    align-items: stretch;
    flex-direction: column;
    text-align: left;
    white-space: normal;
    overflow-wrap: anywhere;
    width: 100%;
    box-sizing: border-box;
    padding: 6px 3px 7px 7px;
    margin: 0;
    border: 0;
    border-bottom: 1px solid #8f867579;
    border-radius: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    line-height: 1.23;
    opacity: 1;
    box-shadow: none;
  }
  .game-goals .live-goal:last-child {
    border-bottom: none;
  }
  .game-goals .live-goal:enabled {
    cursor: pointer;
  }
  .game-goals .live-goal:enabled:hover, .game-goals .live-goal:focus-visible {
    background: #9371412e;
    outline: 1px solid #ac936b;
    outline-offset: -1px;
  }
  .game-goals .live-goal:disabled {
    opacity: 1;
    color: inherit;
    cursor: default;
    filter: none;
  }
  .objective-name {
    color: #edcf92;
    font-family: Georgia,'Times New Roman',serif;
    font-size: 18px;
    line-height: 1.15;
  }
  .objective-text {
    margin-top: 3px;
    color: #f1f0ea;
    font-family: 'Segoe UI',sans-serif;
    font-size: 14px;
    font-weight: 500;
  }
  .objective-tip {
    margin-top: 2px;
    color: #c8d1d3;
    font-family: 'Segoe UI',sans-serif;
    font-size: 12px;
  }

  /* The window's height and width inside the overlay's margin, at every
     scale: the overlay is the viewport, which the webview zoom keeps equal
     to the window. */
  .panel-shadow {
    position: relative;
    display: flex;
    flex: 1 1 auto;
    align-self: stretch;
    min-height: 0;
    filter: var(--drop-panel);
  }

  .panel {
    --cut: var(--chamfer-panel);
    --ring-color: var(--color-panel-border);
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    box-sizing: border-box;
    width: 100%;
    min-height: 0;
    border-radius: var(--radius);
    /* The opacity setting fades the background only; text and icons stay opaque. */
    background:
      var(--gradient-panel),
      color-mix(in srgb, var(--color-panel-bg) calc(var(--panel-opacity, var(--opacity-default)) * 100%), transparent);
    /* The 1 px highlight along the top edge (white at 5%). */
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.05);
    color: var(--color-text-primary);
  }

  .panel.edit {
    --ring: var(--border-width-strong);
    --ring-color: var(--color-edit-accent);
  }

  .status-line {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    margin: 0;
    padding: var(--space-unit) var(--space-row-pad);
    border-bottom: var(--border-width) solid var(--color-panel-divider);
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
  }

  .status-line[data-kind='ok'] :global(.icon) {
    color: var(--color-status-available);
  }

  .status-line[data-kind='warn'],
  .status-line[data-kind='error'] {
    color: var(--color-warning);
  }

  .body {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding-bottom: var(--space-panel-pad);
    scrollbar-color: var(--color-panel-border) transparent;
    scrollbar-width: thin;
  }

  .note {
    margin: 0;
    padding: var(--space-section-gap) var(--space-row-pad);
    color: var(--color-text-muted);
    font-size: var(--size-step);
  }

  .back-to-play {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: var(--space-section-gap) var(--space-row-pad) 10px;
    border: 0;
    border-top: var(--border-width) solid var(--color-panel-divider);
    background: transparent;
    color: var(--color-edit-accent);
    font-family: var(--font-family);
    font-size: var(--size-caption);
    font-weight: var(--font-weight-row);
    line-height: var(--line-caption);
    letter-spacing: 0.2px;
    text-align: left;
    cursor: pointer;
  }

  .back-to-play:hover > span,
  .back-to-play:focus-visible > span {
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  .back-to-play:focus-visible {
    outline: none;
  }

  .key {
    font-weight: var(--font-weight-title);
  }

  /* Edit mode's resize handles: an 8 px band straddling each edge (half in
     the shadow margin, half over the border) and a 14 px square on each
     corner, above the edges. Nothing is drawn: the cursor is the affordance.
     Exile has no margin, so `approved.css` puts them wholly inside the
     window's edge instead. */
  .resize-edge {
    --band: 8px;
    --corner: 14px;
    position: absolute;
    z-index: 1;
  }

  .resize-edge[data-resize='North'],
  .resize-edge[data-resize='South'] {
    right: calc(var(--corner) / 2);
    left: calc(var(--corner) / 2);
    height: var(--band);
    cursor: ns-resize;
  }

  .resize-edge[data-resize='East'],
  .resize-edge[data-resize='West'] {
    top: calc(var(--corner) / 2);
    bottom: calc(var(--corner) / 2);
    width: var(--band);
    cursor: ew-resize;
  }

  .resize-edge[data-resize='North'] {
    top: calc(var(--band) / -2);
  }

  .resize-edge[data-resize='South'] {
    bottom: calc(var(--band) / -2);
  }

  .resize-edge[data-resize='East'] {
    right: calc(var(--band) / -2);
  }

  .resize-edge[data-resize='West'] {
    left: calc(var(--band) / -2);
  }

  .resize-edge[data-resize='NorthWest'],
  .resize-edge[data-resize='NorthEast'],
  .resize-edge[data-resize='SouthEast'],
  .resize-edge[data-resize='SouthWest'] {
    z-index: 2;
    width: var(--corner);
    height: var(--corner);
  }

  .resize-edge[data-resize='NorthWest'] {
    top: calc(var(--corner) / -2);
    left: calc(var(--corner) / -2);
    cursor: nwse-resize;
  }

  .resize-edge[data-resize='SouthEast'] {
    right: calc(var(--corner) / -2);
    bottom: calc(var(--corner) / -2);
    cursor: nwse-resize;
  }

  .resize-edge[data-resize='NorthEast'] {
    top: calc(var(--corner) / -2);
    right: calc(var(--corner) / -2);
    cursor: nesw-resize;
  }

  .resize-edge[data-resize='SouthWest'] {
    bottom: calc(var(--corner) / -2);
    left: calc(var(--corner) / -2);
    cursor: nesw-resize;
  }
</style>
