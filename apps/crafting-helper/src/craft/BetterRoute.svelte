<script lang="ts">
  // A better route (since 1.0.2, `ui-design.md` § "Mode guiding", A better
  // route; the rule is the slot spec's § "A better route while guiding"):
  // drawn only when the guide's view carries `proposal`, after a hit or a
  // miss gained a target the step was not aiming at (or the harder of those
  // it aimed at) and a route from the item now is more likely or cheaper
  // than finishing this one. Rust decides all of it; the page keeps no
  // state about it and judges nothing. The heading, Rust's sentence, then
  // the current route and each alternative side by side, every column the
  // same rows in the same order (a grid whose rows the columns share), so
  // the eye compares along a row: the title, why it is better (in words,
  // never by colour), the chance and how it is counted, the cost total on
  // its own line with *Show average cost* on, the average uses on demand,
  // the first step, a fracture column's gamble, then Keep this route or
  // Switch to this route, each described by its column's title. Neither is
  // the primary button and nothing takes the accent: the app proposes, the
  // player chooses. Then Rust's note.
  import type { Send } from '../bridge';
  import type { PricesView, ProposalAlternativeView, ProposalColumnView, RouteProposalView } from '../ipc';
  import { firstWord, restWords } from './words';

  let { proposal, prices, send }: { proposal: RouteProposalView; prices: PricesView | undefined; send: Send } = $props();

  const uid = $props.id();
  /** The columns in Rust's order, the current route first; `alt` is null for it. */
  const columns = $derived<{ column: ProposalColumnView; alt: ProposalAlternativeView | null }[]>([
    { column: proposal.current, alt: null },
    ...proposal.alternatives.map((alt) => ({ column: alt, alt })),
  ]);
  /** Every column gains the Fracture row when one alternative fractures, so the rows stay in line. */
  const hasFracture = $derived(proposal.alternatives.some((alt) => alt.kind === 'fracture'));
  const costOn = $derived(prices !== undefined);
  /** How many rows each column spans: title, better, chance, uses, first step, the button, and the optional two. */
  const rows = $derived(6 + (costOn ? 1 : 0) + (hasFracture ? 1 : 0));
</script>

<div class="proposal" role="group" aria-labelledby="{uid}-title">
  <h2 class="proposal-title" id="{uid}-title">A better route</h2>
  <p class="proposal-text">{proposal.text}</p>
  <div class="proposal-columns" style:--rows={rows}>
    {#each columns as { column, alt }, i (column.blueprint)}
      {@const chanceKnown = column.chance !== 'chance unknown'}
      <div class="proposal-column" data-kind={alt ? alt.kind : 'current'}>
        <h3 class="column-title" id="{uid}-column-{i}">{column.title}</h3>
        <p class="column-better">{alt ? alt.better : ''}</p>
        <div class="column-chance">
          <p class="chance-line" data-known={chanceKnown ? 'true' : 'false'}>
            <span class="label caps">Chance</span>
            <span class="line">{column.chance}</span>
          </p>
          <details class="chance-detail">
            <summary>{chanceKnown ? 'How the chance is counted' : 'Why the chance is unknown'}</summary>
            <p class="detail">{column.chance_detail}</p>
          </details>
        </div>
        {#if prices !== undefined}
          {@const cost = column.cost}
          {@const shown = cost ? cost.amounts.filter((a) => a.amount !== null) : []}
          <div class="column-cost">
            <p class="cost-line">
              <span class="label caps">Cost</span>
              {#if cost && shown.length > 0}
                <!-- As the route's Cost line: the label, the total and the
                     basis each on a line of their own, the total never
                     wrapping; a narrow column shows each orb's first word,
                     the rest hidden from sight only. -->
                <span class="line"
                  ><span class="cost-total"
                    ><span class="qualifier">{cost.at_least ? 'at least' : 'about'}</span>
                    {#each shown as amount, j (amount.unit)}{#if j > 0}{' '}{/if}<span class="amount" data-unit={amount.unit}
                        >{#if j > 0}<span class="sep">{'· '}</span>{/if}<span class="value">{amount.amount}</span>
                        <span class="unit">{firstWord(amount)}<span class="unit-rest">{restWords(amount)}</span></span></span
                      >{/each}</span
                  >
                  {#if cost.basis !== null}<span class="basis">{cost.basis}</span>{/if}</span
                >
              {:else}
                <span class="line prose">{cost ? cost.text : prices.line}</span>
              {/if}
            </p>
          </div>
        {/if}
        <div class="column-uses">
          {#if column.uses !== null}
            <details class="uses-detail">
              <summary>Average uses</summary>
              <p class="detail">{column.uses}</p>
            </details>
          {/if}
        </div>
        <p class="column-first-step">
          <span class="label caps">First step</span>
          <span class="line">{column.first_step}</span>
        </p>
        {#if hasFracture}
          <div class="column-fracture">
            {#if alt !== null && alt.kind === 'fracture' && alt.odds !== null}
              <p class="gamble-line" data-known={alt.odds !== 'odds unknown' ? 'true' : 'false'}>
                <span class="label caps">Fracture</span>
                <span class="gamble-odds">{alt.odds}</span>
                <span class="gamble-text">{alt.text}</span>
              </p>
              {#if alt.detail !== null}
                <details class="gamble-detail">
                  <summary>{alt.odds !== 'odds unknown' ? 'How the odds are counted' : 'Why the odds are unknown'}</summary>
                  <p class="detail">{alt.detail}</p>
                </details>
              {/if}
            {/if}
          </div>
        {/if}
        <div class="column-action">
          {#if alt === null}
            <button type="button" class="btn" aria-describedby="{uid}-column-{i}" onclick={() => send('keep_route', {})}>Keep this route</button>
          {:else}
            {@const blueprint = alt.blueprint}
            <button type="button" class="btn" aria-describedby="{uid}-column-{i}" onclick={() => send('switch_route', { blueprint })}
              >Switch to this route</button
            >
          {/if}
        </div>
      </div>
    {/each}
  </div>
  <p class="proposal-note">{proposal.note}</p>
</div>

<style>
  .proposal {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 3);
  }

  p {
    margin: 0;
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  /* At the Current step heading's level and size; each column's heading
     one level below. */
  .proposal-title {
    margin: 0;
    color: var(--color-text-primary);
    font-size: var(--size-title);
    line-height: var(--line-title);
    font-weight: 700;
  }

  .proposal-text {
    color: var(--color-text-primary);
  }

  /* The columns side by side, none narrower than 20.5rem (328 px), which
     holds the stress total with the short orb names (316.9 px in headless
     Edge in both themes on 2026-12-20, against 401.8 px written out), so a
     total never overflows its column; when they do not fit they wrap onto rows, in the
     same order, and nothing scrolls sideways. Each column spans the rows it
     holds and shares them (a subgrid), so a row lines up across columns. */
  .proposal-columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20.5rem), 1fr));
    column-gap: calc(var(--space-unit) * 4);
    row-gap: calc(var(--space-unit) * 2);
  }

  .proposal-column {
    display: grid;
    grid-row: span var(--rows);
    grid-template-rows: subgrid;
    align-content: start;
    min-width: 0;
    padding-top: calc(var(--space-unit) * 2);
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  .column-title {
    margin: 0;
    color: var(--color-text-primary);
    font-size: var(--size-row);
    line-height: var(--line-row);
    font-weight: 700;
  }

  /* Why it is better, in words: the line the eye lands on in an
     alternative. */
  .column-better {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .label {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    letter-spacing: 0.03em;
  }

  .column-chance,
  .column-cost,
  .column-fracture {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    min-width: 0;
  }

  .chance-line,
  .gamble-line {
    font-variant-numeric: tabular-nums;
  }

  /* The figures compared: the primary ink at 600. */
  .chance-line .line,
  .gamble-odds {
    color: var(--color-text-primary);
    font-weight: 600;
  }

  /* An unknown chance or odds is said in words; the plain weight sets it apart. */
  .chance-line[data-known='false'] .line,
  .gamble-line[data-known='false'] .gamble-odds {
    font-weight: 400;
  }

  .gamble-text {
    color: var(--color-text-primary);
  }

  /* The cost, as the route's Cost line: the label, the total and the basis
     each a line of their own; the total never wraps. */
  .column-cost {
    position: relative;
    container: column-cost / inline-size;
  }

  .cost-line {
    font-variant-numeric: tabular-nums;
  }

  .cost-line .label,
  .cost-line .line,
  .cost-line .basis {
    display: block;
  }

  .cost-line .line {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .cost-line .cost-total {
    display: block;
    white-space: nowrap;
  }

  .cost-line .amount {
    color: var(--color-text-primary);
    white-space: nowrap;
  }

  .cost-line .value {
    font-weight: 600;
  }

  .cost-line .qualifier,
  .cost-line .sep,
  .cost-line .basis {
    font-weight: 400;
  }

  .cost-line .basis {
    color: var(--color-text-secondary);
  }

  /* A column narrower than the written-out stress total shows each orb's
     first word, at the route's Cost block's own switch; the rest of the name
     is hidden from sight only, pinned to the block's top left corner. */
  @container column-cost (width < 408px) {
    .unit-rest {
      position: absolute;
      top: 0;
      left: 0;
      width: 1px;
      height: 1px;
      margin: -1px;
      padding: 0;
      overflow: hidden;
      clip: rect(0 0 0 0);
      white-space: nowrap;
    }
  }

  .column-first-step .label {
    display: block;
  }

  .column-first-step .line {
    color: var(--color-text-primary);
  }

  /* A disclosure's control: a label's grey in the caption size, so the
     value above stays the line the eye lands on. */
  summary {
    width: fit-content;
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
    cursor: pointer;
  }

  .detail {
    padding-top: 2px;
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  .uses-detail .detail {
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }

  .column-action {
    padding-top: var(--space-unit);
  }

  .proposal-note {
    color: var(--color-text-secondary);
  }
</style>
