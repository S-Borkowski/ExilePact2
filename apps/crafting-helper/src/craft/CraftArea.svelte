<script lang="ts">
  // The craft area (`ui-design.md` § "Craft window", "Layout"): one of the
  // craft part's four modes, picked from `craft.mode` alone. From 880 px of
  // window width planning and guiding are two columns that scroll on their
  // own, the Start or End bar at its column's foot; below, one column that
  // scrolls as a whole, the bar fixed at the window's foot. When the mode
  // changes, the focus moves to the new mode's first heading, so a keyboard
  // user is not left on a control that is gone. Since 1.0.2, while guiding
  // shows a better route (`BetterRoute.svelte`), it sits above both columns
  // and across them from 880 px, and the craft area scrolls as one, the End
  // bar at the window's foot; below 880 px it is the one column's first
  // block. It never takes focus when it appears; after its Keep or Switch,
  // a view without it moves focus to the Current step's heading, and one
  // that still has it (a refused switch) leaves focus on the button. Since
  // 1.0.4 the offer to mark a missed modifier (`MarkOffer.svelte`), and since
  // 1.0.5 the one to mark a modifier as a last resort, takes the same place,
  // under a better route when both are shown, and the same focus.
  //
  // *Plan without an item* (`PlanBase.svelte`) stands under the grab steps in
  // modes none and refused, and while planning is folded away under the item.
  // On an item nobody holds the Start bar's main button is *Find a base on
  // trade*, and Start crafting is off with the app's reason beside it.
  import { tick } from 'svelte';
  import type { Send } from '../bridge';
  import type { CatalogueGroup, CraftMode, View } from '../ipc';
  import GrabPanel from '../components/GrabPanel.svelte';
  import BetterRoute from './BetterRoute.svelte';
  import BlockedForCraft from './BlockedForCraft.svelte';
  import CurrentStep from './CurrentStep.svelte';
  import EndBar from './EndBar.svelte';
  import History from './History.svelte';
  import ItemPanel from './ItemPanel.svelte';
  import MarkOffer from './MarkOffer.svelte';
  import PlanBase from './PlanBase.svelte';
  import Refused from './Refused.svelte';
  import RoutePreview from './RoutePreview.svelte';
  import Targets from './Targets.svelte';

  let {
    view,
    catalogue,
    send,
    findBase,
  }: {
    view: View;
    catalogue: CatalogueGroup[];
    send: Send;
    /** Opens the trade panel, as the header's button does. */
    findBase: () => void;
  } = $props();

  const uid = $props.id();

  const craft = $derived(view.craft);

  let area = $state<HTMLElement | null>(null);
  let shownMode: CraftMode | null = null;

  $effect(() => {
    const mode = craft.mode;
    if (shownMode !== null && mode !== shownMode) {
      void tick().then(() => area?.querySelector<HTMLElement>('[data-mode-heading]')?.focus());
    }
    shownMode = mode;
  });

  /** While guiding, the offer to mark a modifier: a missed one, or one as a last resort. Rust sends one at a time. */
  const markOffer = $derived(craft.guiding?.mark_offer ?? craft.guiding?.last_resort_offer);

  /** While guiding, a better route or the offer to mark a modifier stands above the columns. */
  const offered = $derived(
    craft.mode === 'guiding' && (craft.guiding?.proposal !== undefined || markOffer !== undefined),
  );

  /** A Keep or Switch was pressed and Rust's next view has not come yet. */
  let proposalChosen = false;

  /** The commands of either block above the columns: sent as any, remembered so the next view can place focus. */
  const proposalSend: Send = (name, args) => {
    proposalChosen = true;
    send(name, args);
  };

  $effect(() => {
    const gone = craft.mode === 'guiding' && !offered;
    if (!proposalChosen) return;
    proposalChosen = false;
    if (gone) {
      void tick().then(() => area?.querySelector<HTMLElement>('[data-mode-heading]')?.focus());
    }
  });

  /** Why Start crafting is disabled, said beside it; null while it is enabled. */
  const startWhy = $derived.by(() => {
    const planning = craft.planning;
    if (!planning || planning.can_accept) return null;
    if (planning.imaginary) return planning.imaginary.start_off;
    return planning.targets.length === 0 || planning.preview === null ? 'Pick a target first.' : 'No route to start.';
  });
</script>

{#snippet planWithout()}
  {#if craft.plan_base}
    <section class="plan-section" aria-labelledby="{uid}-plan">
      <h2 class="section-title caps" id="{uid}-plan">Plan without an item</h2>
      <PlanBase
        picker={craft.plan_base}
        help="Choose a base type to plan a craft on an item you do not hold yet, then look for that base on trade."
        main
        {send}
      />
    </section>
  {/if}
{/snippet}

<div
  class="craft"
  data-mode={craft.mode}
  data-proposal={offered ? 'true' : undefined}
  bind:this={area}
>
  {#if craft.mode === 'planning' && craft.planning}
    {@const planning = craft.planning}
    <div class="scroll">
      <div class="col left">
        <ItemPanel item={planning.item} grab={view.grab} imaginary={planning.imaginary} modeHeading />
        {#if craft.plan_base}
          <details class="plan-fold">
            <summary>{planning.imaginary ? 'Change the base or item level' : 'Plan without an item'}</summary>
            <PlanBase
              picker={craft.plan_base}
              help={planning.imaginary
                ? 'Targets that still fit are kept.'
                : 'Planning a base replaces the item above. Targets that still fit are kept.'}
              {send}
            />
          </details>
        {/if}
        <Targets {planning} {send} />
      </div>
      <div class="col right">
        <BlockedForCraft blocked={planning.blocked} preview={planning.preview} {catalogue} {send} />
        <RoutePreview {planning} prices={view.prices} {send} />
      </div>
    </div>
    <div class="bar start-bar" data-under="right">
      {#if planning.imaginary}
        <button type="button" class="btn primary" data-find-base onclick={findBase}>Find a base on trade</button>
      {/if}
      <button type="button" class="btn" class:primary={!planning.imaginary} disabled={!planning.can_accept} onclick={() => send('accept_craft', {})}>Start crafting</button>
      {#if startWhy}<p class="why">{startWhy}</p>{/if}
    </div>
  {:else if craft.mode === 'guiding' && craft.guiding}
    {@const guiding = craft.guiding}
    {#snippet guideColumns()}
      <div class="col left">
        <CurrentStep {guiding} hotkey={view.hotkey} />
      </div>
      <div class="col right">
        <div class="item-now"><ItemPanel item={guiding.item} grab={view.grab} /></div>
        <History history={guiding.history} />
      </div>
    {/snippet}
    <div class="scroll">
      {#if offered}
        <!-- What is offered and the columns under it, scrolling as one. -->
        <div class="whole">
          {#if guiding.proposal}
            <div class="proposal-slot">
              <BetterRoute proposal={guiding.proposal} prices={view.prices} send={proposalSend} />
            </div>
          {/if}
          {#if markOffer}
            <div class="proposal-slot">
              <MarkOffer offer={markOffer} prices={view.prices} send={proposalSend} />
            </div>
          {/if}
          {@render guideColumns()}
        </div>
      {:else}
        {@render guideColumns()}
      {/if}
    </div>
    <div class="bar" data-under="left">
      {#key guiding.status}
        <EndBar status={guiding.status} {send} />
      {/key}
    </div>
  {:else if craft.mode === 'refused'}
    <div class="scroll single">
      <Refused refusal={craft.refusal ?? ''} grab={view.grab} hotkey={view.hotkey}>{@render planWithout()}</Refused>
    </div>
  {:else}
    <div class="scroll single">
      <GrabPanel {view}>{@render planWithout()}</GrabPanel>
    </div>
  {/if}
</div>

<style>
  /* One column below 880 px: the columns scroll as a whole, the bar stays at
     the window's foot above the status line. */
  .craft {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    grid-template-areas:
      'scroll'
      'bar';
    min-height: 0;
  }

  .scroll {
    grid-area: scroll;
    min-height: 0;
    overflow-y: auto;
  }

  .single {
    grid-row: 1 / -1;
    padding: calc(var(--space-unit) * 4) calc(var(--space-unit) * 5);
  }

  .col {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-section-gap) * 2);
    padding: calc(var(--space-unit) * 4) calc(var(--space-unit) * 5);
    min-width: 0;
    min-height: 0;
  }

  .bar {
    grid-area: bar;
  }

  .plan-section {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    margin-top: calc(var(--space-unit) * 4);
  }

  .plan-fold summary {
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
    cursor: pointer;
  }

  .plan-fold[open] summary {
    margin-bottom: calc(var(--space-unit) * 2);
  }

  /* Below 880 px the one column's scroll holds the better route and the
     columns as it holds the columns alone. */
  .whole {
    display: contents;
  }

  /* The better route, and the offer to mark a modifier: padded as a
     column, set off from what is under it by the steps' divider. */
  .proposal-slot {
    padding: calc(var(--space-unit) * 4) calc(var(--space-unit) * 5);
    border-bottom: var(--border-width) solid var(--color-panel-divider);
  }

  /* Under Exile the columns are padded 14 px by 12 px (`steel.css`), so the
     better route takes the same, and its text keeps the columns' left edge
     (the build review, `design/review-1-0-2-fracture.md`). */
  :global(:root[data-theme='exile']) .proposal-slot {
    padding: 14px 12px;
  }

  .start-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-unit) * 3);
    padding: calc(var(--space-unit) * 3) calc(var(--space-unit) * 5);
    border-top: var(--border-width) solid var(--color-panel-divider);
    background: var(--color-panel-bg);
  }

  .why {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  /* From 880 px: two columns, about 45 % and 55 %, each scrolling on its
     own; the bar sits at the foot of the column it belongs to. */
  @media (min-width: 880px) {
    .craft[data-mode='planning'] {
      grid-template-columns: 45fr 55fr;
      grid-template-rows: minmax(0, 1fr) auto;
      grid-template-areas:
        'left right'
        'left bar';
    }

    .craft[data-mode='guiding'] {
      grid-template-columns: 45fr 55fr;
      grid-template-rows: minmax(0, 1fr) auto;
      grid-template-areas:
        'left right'
        'bar right';
    }

    .craft[data-mode='planning'] .scroll,
    .craft[data-mode='guiding'] .scroll {
      display: contents;
    }

    .left {
      grid-area: left;
      overflow-y: auto;
    }

    .right {
      grid-area: right;
      overflow-y: auto;
      border-left: var(--border-width) solid var(--color-panel-divider);
    }

    .craft[data-mode='planning'] .bar {
      border-left: var(--border-width) solid var(--color-panel-divider);
    }

    /* While guiding shows a better route: the block across both columns,
       the two columns side by side under it, all scrolling as one, and the
       End bar at the window's foot. When it goes, each column scrolls on
       its own again. The wrapper `.scroll` keeps no box, as without it; the
       one that scrolls is `.whole`, so the Exile theme's rule for the
       wrapper (`steel.css`, the panes scroll inside the rails) holds. */
    .craft[data-mode='guiding'][data-proposal='true'] {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas:
        'scroll'
        'bar';
    }

    .whole {
      grid-area: scroll;
      display: grid;
      grid-template-columns: 45fr 55fr;
      align-content: start;
      min-height: 0;
      overflow-y: auto;
    }

    .craft[data-proposal='true'] .proposal-slot {
      grid-column: 1 / -1;
    }

    /* Here the columns do not scroll on their own, so they lose the
       `min-height: 0` that lets a scrolling column shrink: with it, the row
       under the better route sized to the columns' padding alone, their
       content spilled out of it and `.whole` scrolled past its rows
       (`scripts/scroll-height.mjs`, 2026-12-21). */
    .craft[data-proposal='true'] .left,
    .craft[data-proposal='true'] .right {
      grid-area: auto;
      min-height: auto;
      overflow-y: visible;
    }
  }
</style>
