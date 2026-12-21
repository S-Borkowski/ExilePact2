<script lang="ts">
  // A better route (since 1.0.2, `ui-design.md` § "Mode guiding", A better
  // route; the rule is the slot spec's § "A better route while guiding"):
  // drawn only when the guide's view carries `proposal`, after a hit or a
  // miss gained a target the step was not aiming at (or the harder of those
  // it aimed at) and a route from the item now is more likely or cheaper
  // than finishing this one. Rust decides all of it, the order and which
  // alternative is best too; the page keeps no state about it and judges
  // nothing. The heading, Rust's lead line naming the best alternative (the
  // answer first), Rust's sentence on what was gained, then the current
  // route and each alternative side by side, the best alternative first,
  // every column the same rows in the same order (a grid whose rows the
  // columns share), so the eye compares along a row: the title (the best
  // one's with Rust's mark beside it, a word tag), why it is better (in
  // words, never by colour; the current column Rust's neutral line), the
  // chance in Rust's words and how it is counted, the cost (with *Show
  // average cost* on two labelled lines, If every step lands first time
  // (the least it can cost) then On average, to finish, each in the three
  // units; off, Rust's line saying so), the average
  // uses folded (closed, its summary naming Rust's basis; opened, one
  // currency or omen a line), the first step, a fracture column's
  // gamble, then Keep this route or Switch to this route, each described by
  // its column's title and mark. Neither is the primary button and nothing
  // takes the accent: the app proposes, the player chooses. Then Rust's note.
  import type { Send } from '../bridge';
  import type { PricesView, ProposalAlternativeView, ProposalColumnView, ProposalCostLineView, RouteProposalView } from '../ipc';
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
  /** The Cost row: the amounts with *Show average cost* on, else Rust's line saying it is off. */
  const costRow = $derived(prices !== undefined || proposal.cost_off !== undefined);
  /** How many rows each column spans: title, better, chance, uses, first step, the button, and the optional two. */
  const rows = $derived(6 + (costRow ? 1 : 0) + (hasFracture ? 1 : 0));
</script>

<!-- One labelled line of the Cost row: Rust's label and a colon in the
     row labels' style, then the total, as the route's Cost line has it (the
     total never wrapping, and a narrow column shows each orb's first word,
     the rest hidden from sight only), or Rust's words in its place. -->
{#snippet costEntry(line: ProposalCostLineView)}
  {@const shown = line.amounts.filter((a) => a.amount !== null)}
  <span class="cost-entry"
    ><span class="entry-label label caps">{line.label}:</span>
    {#if line.words !== null}<span class="cost-words">{line.words}</span
      >{:else}<span class="cost-total"
        ><span class="qualifier">{line.at_least ? 'at least' : 'about'}</span>
        {#each shown as amount, j (amount.unit)}{#if j > 0}{' '}{/if}<span class="amount" data-unit={amount.unit}
            >{#if j > 0}<span class="sep">{'· '}</span>{/if}<span class="value">{amount.amount}</span>
            <span class="unit">{firstWord(amount)}<span class="unit-rest">{restWords(amount)}</span></span></span
          >{/each}</span
      >{/if}</span
  >
{/snippet}

<div class="proposal" role="group" aria-labelledby="{uid}-title">
  <h2 class="proposal-title" id="{uid}-title">A better route</h2>
  <p class="proposal-lead">{proposal.lead}</p>
  <p class="proposal-text">{proposal.text}</p>
  <div class="proposal-columns" style:--rows={rows}>
    {#each columns as { column, alt }, i (column.blueprint)}
      {@const chanceKnown = column.chance !== 'chance unknown'}
      {@const mark = alt ? alt.mark : null}
      <div class="proposal-column" data-kind={alt ? alt.kind : 'current'} data-best={mark !== null ? 'true' : undefined}>
        <div class="column-title">
          <h3 class="column-heading" id="{uid}-column-{i}">{column.title}</h3>
          {#if mark !== null}<span class="tag column-mark" id="{uid}-mark-{i}">{mark}</span>{/if}
        </div>
        <!-- An alternative's why-better; the current column's row holds
             Rust's neutral line, so no gap opens under its title. -->
        <p class="column-better" data-current={alt ? undefined : 'true'}>{alt ? alt.better : proposal.current_line}</p>
        <div class="column-chance">
          <p class="chance-line" data-known={chanceKnown ? 'true' : 'false'}>
            <span class="label caps">Chance</span>
            <span class="line">{column.chance_words}</span>
          </p>
          <details class="chance-detail">
            <summary>{chanceKnown ? 'How the chance is counted' : 'Why the chance is unknown'}</summary>
            <p class="detail">{column.chance_detail}</p>
          </details>
        </div>
        {#if prices !== undefined}
          {@const cost = column.cost}
          <div class="column-cost">
            <p class="cost-line">
              <span class="label caps">Cost</span>
              {#if column.to_finish}
                <!-- Two labelled lines, each label on a line of its own above
                     its total: the least (If every step lands first time),
                     then On average, to finish; the least left out when
                     nothing on its path has a price. -->
                <span class="line">{#if column.least}{@render costEntry(column.least)}{' '}{/if}{@render costEntry(column.to_finish)}</span>
              {:else}
                <span class="line prose">{cost ? cost.text : prices.line}</span>
              {/if}
            </p>
          </div>
        {:else if proposal.cost_off !== undefined}
          <!-- The cost off: the row stays in every column, Rust's line in
               the labels' style saying so and which setting turns it on. -->
          <div class="column-cost">
            <p class="cost-off">
              <span class="label caps">Cost</span>{' '}<span class="off-line">{proposal.cost_off}</span>
            </p>
          </div>
        {/if}
        <div class="column-uses">
          {#if column.average_uses.length > 0}
            <!-- Folded, closed until asked for (the list can run long): the
                 summary names the basis Rust gives, and opened, each
                 currency and omen is on a line of its own, the count first. -->
            <details class="uses-detail">
              <summary>Average uses{column.uses_basis !== null ? `, ${column.uses_basis}` : ''}</summary>
              <ul class="uses-list">
                {#each column.average_uses as use (use.name)}
                  <li><span class="value">{use.count}</span> {use.name}</li>
                {/each}
              </ul>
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
            <button
              type="button"
              class="btn"
              aria-describedby={mark !== null ? `${uid}-column-${i} ${uid}-mark-${i}` : `${uid}-column-${i}`}
              onclick={() => send('switch_route', { blueprint })}>Switch to this route</button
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

  /* The answer first: which alternative is best, and by what, in the
     primary ink at the weight of an alternative's why. */
  .proposal-lead {
    color: var(--color-text-primary);
    font-weight: 500;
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

  /* The title, and on the best alternative Rust's mark after it: a word
     tag (the app's `.tag`), never a colour. */
  .column-title {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    column-gap: calc(var(--space-unit) * 2);
    row-gap: var(--space-unit);
    min-width: 0;
  }

  .column-heading {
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

  /* The current column's line: neutral, nothing to compare. */
  .column-better[data-current] {
    color: var(--color-text-secondary);
    font-weight: 400;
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

  /* The cost: the row's label, then two labelled lines, each line's label
     (the row labels' style, with a colon) on a line of its own above its
     total; the total never wraps. */
  .column-cost {
    position: relative;
    container: column-cost / inline-size;
  }

  .cost-line {
    font-variant-numeric: tabular-nums;
  }

  .cost-line .label,
  .cost-line .line,
  .cost-line .cost-entry,
  .cost-off .label,
  .cost-off .off-line {
    display: block;
  }

  /* With the cost off: a label's grey in the caption size, no figure to
     compare. */
  .cost-off .off-line {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
  }

  .cost-line .line {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .cost-line .cost-total {
    display: block;
    white-space: nowrap;
  }

  /* The least, then a step below it On average, to finish. */
  .cost-line .cost-entry + .cost-entry {
    margin-top: var(--space-unit);
  }

  .cost-line .cost-words {
    display: block;
    font-weight: 400;
  }

  .cost-line .amount {
    color: var(--color-text-primary);
    white-space: nowrap;
  }

  .cost-line .value {
    font-weight: 600;
  }

  .cost-line .qualifier,
  .cost-line .sep {
    font-weight: 400;
  }

  /* The average uses, folded: the summary with its basis, then, opened,
     each currency or omen on a line of its own, its count at the figures'
     weight. */
  .column-uses {
    min-width: 0;
  }

  .uses-detail .uses-list {
    margin: 0;
    padding: 2px 0 0;
    list-style: none;
    color: var(--color-text-primary);
    font-size: var(--size-step);
    line-height: var(--line-step);
    font-variant-numeric: tabular-nums;
  }

  .uses-list .value {
    font-weight: 600;
  }

  /* A column narrower than the written-out stress total shows each orb's
     first word, at the route's Cost block's own switch; the rest of the name
     is hidden from sight only, pinned to the block's top left corner. Its em
     form moves the switch with the text size, as there. */
  @container column-cost (width < 408px) or (width < 25.5em) {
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

  .column-action {
    padding-top: var(--space-unit);
  }

  .proposal-note {
    color: var(--color-text-secondary);
  }
</style>
