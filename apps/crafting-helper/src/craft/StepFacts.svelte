<script lang="ts">
  // A step's facts under its instruction, as the preview and the guide's
  // card show them: the "Targets" line (the target modifiers a hit of the
  // step may place, as Rust sent them; none for a step that places none),
  // the "Uses" line (currency, then omens), the odds as
  // Rust wrote them (`odds unknown: <reason>` kept whole, never a blank or a
  // dash), on an essence or alloy swap that may take an unrevealed desecrated
  // modifier the survival line under the odds (its chance, and what to do
  // if it stays and if it goes, as Rust wrote it), on a reveal before a
  // same-side exalt the blocker line under the
  // odds (which desecrated modifier to take if the target is not offered,
  // as Rust wrote it), and the fallback line when an earlier alternative
  // was passed over. A manual step has neither uses nor odds, so shows no
  // such line. Since 1.0.1 (`ui-design.md` § "Chance, tries and the reroll
  // routes"): under the odds, the average tries on a step the route repeats
  // and, on a swap inside a split removal's outcome, how often it is
  // reached; the risk line (warning colour: the words carry it) on a
  // removal or swap that may take a target; the note line on a step that
  // rests on a simulator reading. Every line is Rust's; none has a setting.
  // With *Show average cost* on (`crafting-helper-1-0-cost`, § "Average
  // cost"), after the average tries, the step's average cost as Rust wrote
  // it; a step Rust gave none draws nothing. Since 1.0.2 (§ "Short odds and
  // their detail") the odds are the short form alone (`~14%`, `odds
  // unknown`), and what Rust left out of it (the basis, the weights' sources
  // and dates, or why the odds are unknown) opens on demand under them, in a
  // disclosure the keyboard reaches. Since 1.0.4 (§ "Mode guiding", A step
  // beside a Forgemark or Bloodmark): a second risk line on a removal that
  // may take one, and on the forge step its final warning (the warning ink,
  // as the risks) and what each may become. Since 1.0.5 a step that leaves
  // one carries the same Final line, and a last-resort one before it the
  // forge's chance of its target, the detail on demand, and what a miss
  // leaves.
  import type { StepLineView } from '../ipc';

  let { step }: { step: StepLineView } = $props();

  const oddsKnown = $derived(step.odds !== null && !step.odds.endsWith('odds unknown'));
</script>

{#if step.targets.length > 0}
  <p class="step-targets">
    <span class="label">Targets</span>
    {#each step.targets as target, i (i)}{#if i > 0}<span class="sep" aria-hidden="true">{' · '}</span>{/if}<span class="target">{target}</span>{/each}
  </p>
{/if}
{#if step.uses.length > 0}
  <p class="uses"><span class="label">Uses</span> {step.uses.join(', ')}</p>
{/if}
{#if step.odds !== null}
  <p class="odds" data-known={oddsKnown ? 'true' : 'false'}>{step.odds}</p>
  {#if step.odds_detail !== null}
    <details class="odds-detail">
      <summary>{oddsKnown ? 'How the odds are counted' : 'Why the odds are unknown'}</summary>
      <p class="detail">{step.odds_detail}</p>
    </details>
  {/if}
{/if}
{#if step.tries !== null}
  <p class="tries">{step.tries}</p>
{/if}
{#if step.cost !== undefined}
  <p class="step-cost">{step.cost}</p>
{/if}
{#if step.reach !== null}
  <p class="reach">{step.reach}</p>
{/if}
{#if step.survival !== null}
  <p class="survival"><span class="label caps">Survival</span> <span class="line">{step.survival}</span></p>
{/if}
{#if step.blocker !== null}
  <p class="blocker"><span class="label caps">Blocker</span> <span class="line">{step.blocker}</span></p>
{/if}
{#if step.risk !== null}
  <p class="risk"><span class="label caps">Risk</span> <span class="line">{step.risk}</span></p>
{/if}
{#if step.mark_loss !== undefined}
  <p class="risk mark-loss"><span class="label caps">Risk</span> <span class="line">{step.mark_loss}</span></p>
{/if}
{#if step.last_resort !== undefined}
  <p class="last-chance"><span class="label caps">Chance</span> <span class="line">{step.last_resort.chance}</span></p>
  <details class="odds-detail last-chance-detail">
    <summary>{step.last_resort.chance.startsWith('odds unknown') ? 'Why the odds are unknown' : 'How the odds are counted'}</summary>
    <p class="detail">{step.last_resort.chance_detail}</p>
  </details>
  <p class="final"><span class="label caps">Miss</span> <span class="line">{step.last_resort.miss}</span></p>
{/if}
{#if step.mark_warning !== undefined}
  <p class="final"><span class="label caps">Final</span> <span class="line">{step.mark_warning}</span></p>
{/if}
{#if step.forge !== undefined}
  <p class="final"><span class="label caps">Final</span> <span class="line">{step.forge.warning}</span></p>
  <div class="forge-outcomes">
    <span class="label caps">Outcome</span>
    <ul>
      {#each step.forge.outcomes as outcome, i (i)}<li>{outcome}</li>{/each}
    </ul>
  </div>
{/if}
{#if step.note !== null}
  <p class="note"><span class="label caps">Note</span> <span class="line">{step.note}</span></p>
{/if}
{#if step.fallback !== null}
  <p class="fallback"><span class="label caps">Fallback</span> <span class="line">{step.fallback}</span></p>
{/if}

<style>
  p {
    margin: 0;
    font-size: var(--size-step);
    line-height: var(--line-step);
    color: var(--color-text-secondary);
  }

  .label {
    color: var(--color-text-secondary);
  }

  .step-targets .target {
    color: var(--color-text-primary);
  }

  .step-targets .sep {
    color: var(--color-text-muted);
  }

  .odds,
  .tries,
  .step-cost,
  .reach,
  .risk {
    font-variant-numeric: tabular-nums;
  }

  /* The numbers the player compares (ui-design.md § "Emphasis"): the
     primary ink at 500, while Uses, the reach and the labels stay grey. */
  .odds,
  .tries,
  .step-cost {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  /* The number a last resort is taken for, as the step's own odds. */
  .last-chance .line {
    color: var(--color-text-primary);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }

  /* Unknown odds are said in words; the plain weight sets them apart. */
  .odds[data-known='false'] {
    font-weight: 400;
  }

  /* The detail on demand: the control a label's grey, the words a meta
     line's (sources and dates), in the caption size so the short odds above
     stay the line the eye lands on. */
  .odds-detail summary {
    width: fit-content;
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
    cursor: pointer;
  }

  .odds-detail .detail {
    padding-top: 2px;
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  .fallback .label,
  .survival .label,
  .blocker .label,
  .risk .label,
  .last-chance .label,
  .final .label,
  .forge-outcomes .label,
  .note .label {
    font-size: var(--size-caption);
    letter-spacing: 0.03em;
  }

  .fallback .line {
    color: var(--color-status-in-progress);
  }

  /* The risk is said in words; the warning colour only repeats it. */
  .risk .line,
  .final .line {
    color: var(--color-warning);
  }

  /* What each Forgemark or Bloodmark may become, one a line. */
  .forge-outcomes {
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .forge-outcomes ul {
    margin: 0;
    padding: 0;
    list-style: none;
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }
</style>
