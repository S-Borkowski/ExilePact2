<script lang="ts">
  // The offer to mark a modifier (`ui-design.md` § "Mode guiding"): a missed
  // one (since 1.0.4, the slot spec's § "Marks as recovery"; the guide's
  // `mark_offer`) or, since 1.0.5, one as a last resort (its § "The
  // last-resort mark"; `last_resort_offer`). Drawn only when the guide's view
  // carries one. Rust decides all of it and writes every line; the page keeps
  // no state about it. One question, so a group of labelled lines, not the
  // better route's columns: what is marked; for a missed one what that
  // frees, the step that uses it, what could take the Forgemark (a chance in
  // the warning ink; its words carry it) and the bench last; for a last
  // resort the forge's chance of the target, its detail on demand, and what
  // a miss leaves; then what cannot be undone, in the warning ink; and with
  // *Show average cost* on both ways to finish, each with what it counts
  // opened on demand. Mark it and go on sends `switch_route` with the guide's
  // own blueprint, which turns that switch on for this craft; Keep this route
  // sends `keep_route`. Neither is the primary button: the app proposes, the
  // player chooses.
  import type { Send } from '../bridge';
  import type { LastResortOfferView, MarkOfferView, PricesView } from '../ipc';

  let {
    offer,
    prices,
    send,
  }: { offer: MarkOfferView | LastResortOfferView; prices: PricesView | undefined; send: Send } = $props();

  const uid = $props.id();
  const title = $derived('chance' in offer ? 'Mark a modifier as a last resort' : 'Mark the missed modifier');
  const costs = $derived([offer.marked, offer.kept].filter((c) => c !== undefined));
</script>

<div class="mark-offer" role="group" aria-labelledby="{uid}-title">
  <h2 class="mark-title" id="{uid}-title">{title}</h2>
  <p class="mark-lead">{offer.lead}</p>
  <div class="mark-facts">
    {#if 'chance' in offer}
      <div class="mark-fact">
        <span class="label caps">Chance</span>
        <div>
          <p class="line chance">{offer.chance}</p>
          <details>
            <summary>{offer.chance.startsWith('odds unknown') ? 'Why the odds are unknown' : 'How the odds are counted'}</summary>
            <p class="detail">{offer.chance_detail}</p>
          </details>
        </div>
      </div>
      <p class="mark-fact"><span class="label caps">Miss</span> <span class="line" data-warning="true">{offer.miss}</span></p>
    {:else}
      <p class="mark-fact"><span class="label caps">Frees</span> <span class="line">{offer.frees}</span></p>
      <p class="mark-fact"><span class="label caps">Then</span> <span class="line">{offer.retry}</span></p>
      <div class="mark-fact">
        <span class="label caps">Risk</span>
        <div class="lines">
          {#each offer.risks as risk (risk.text)}
            <p class="line" data-warning={risk.warning ? 'true' : undefined}>{risk.text}</p>
          {/each}
        </div>
      </div>
      <p class="mark-fact"><span class="label caps">Last</span> <span class="line">{offer.last}</span></p>
    {/if}
    <p class="mark-fact"><span class="label caps">Final</span> <span class="line" data-warning="true">{offer.warning}</span></p>
    {#if costs.length > 0}
      <div class="mark-fact mark-cost">
        <span class="label caps">Cost</span>
        <div class="lines">
          {#each costs as cost (cost.label)}
            <div>
              <p class="cost-entry"><span class="entry-label label">{cost.label}:</span> <span class="line cost-text">{cost.text}</span></p>
              {#if cost.detail.length > 0}
                <details>
                  <summary>What it counts</summary>
                  {#each cost.detail as line (line)}<p class="detail">{line}</p>{/each}
                </details>
              {/if}
            </div>
          {/each}
        </div>
      </div>
    {:else if offer.cost_off !== undefined || prices !== undefined}
      <!-- The cost off, or no prices read: Rust's line for either. -->
      <p class="mark-fact"><span class="label caps">Cost</span> <span class="line no-cost">{offer.cost_off ?? prices?.line}</span></p>
    {/if}
  </div>
  <div class="mark-actions">
    <button
      type="button"
      class="btn"
      aria-describedby="{uid}-title"
      onclick={() => send('switch_route', { blueprint: offer.blueprint })}>Mark it and go on</button
    >
    <button type="button" class="btn" aria-describedby="{uid}-title" onclick={() => send('keep_route', {})}>Keep this route</button>
  </div>
  <p class="mark-note">{offer.note}</p>
</div>

<style>
  .mark-offer {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 3);
  }

  p {
    margin: 0;
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  /* At the better route's heading's level and size. */
  .mark-title {
    margin: 0;
    color: var(--color-text-primary);
    font-size: var(--size-title);
    line-height: var(--line-title);
    font-weight: 700;
  }

  /* The answer first: what is marked, and with what. */
  .mark-lead {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .mark-facts {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
  }

  /* The labels in one column, so the lines share a left edge; a line no
     longer than reads well where the block spans both columns. */
  .mark-fact {
    display: grid;
    grid-template-columns: 3.5rem minmax(0, 75ch);
    align-items: baseline;
    column-gap: calc(var(--space-unit) * 2);
  }

  .label {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    letter-spacing: 0.03em;
  }

  .line {
    min-width: 0;
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
    text-wrap: pretty;
  }

  .lines {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    min-width: 0;
  }

  /* What the player weighs, at the costs' weight. */
  .chance {
    font-weight: 500;
  }

  /* A chance to lose the Forgemark, what a miss leaves and what cannot be
     undone are said in words; the colour only repeats it. */
  .line[data-warning='true'] {
    color: var(--color-warning);
  }

  /* Each way to finish: its label on a line of its own above its cost. */
  .mark-cost .lines {
    gap: calc(var(--space-unit) * 2);
  }

  .entry-label,
  .cost-text {
    display: block;
  }

  .cost-text {
    font-weight: 500;
  }

  /* No figure to compare: a label's grey. */
  .no-cost {
    color: var(--color-text-secondary);
  }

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

  .mark-actions {
    display: flex;
    flex-wrap: wrap;
    gap: calc(var(--space-unit) * 2);
  }

  .mark-note {
    max-width: 75ch;
    color: var(--color-text-secondary);
  }
</style>
