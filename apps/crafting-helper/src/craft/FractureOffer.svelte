<script lang="ts">
  // The fracture offer (since 1.0.2, `ui-design.md` § "Short odds, the cost
  // in three units and the fractured base", the fracture offer): in the
  // Route part, under the cost (under the chance and average uses with the
  // cost off) and above From a fractured base, drawn only when the view
  // carries `fracture_offer`, which Rust sends exactly when the plan holds a
  // route whose first step is the Fracturing Orb. The page never works that
  // out itself. It reads as a gamble, top to bottom: the label, Rust's odds
  // and its sentence, each target the orb can fracture with its own share,
  // what a miss leaves (the warning colour repeats the words), how the odds
  // are counted on demand, then one row per route that begins with the
  // fracture, each with a Preview button that sends the existing
  // `choose_route` (the route already previewed says so instead). No accent
  // and no "recommended" mark: it is a gamble, not our recommendation.
  import type { FractureOfferView } from '../ipc';

  let { offer, preview }: { offer: FractureOfferView; preview: (blueprint: string) => void } = $props();

  const uid = $props.id();
  const known = $derived(offer.odds !== 'odds unknown');
</script>

<div class="fracture-offer" role="group" aria-labelledby="{uid}-offer">
  <p class="offer-head"><span class="label caps" id="{uid}-offer">Fracture this item</span></p>
  <p class="offer-answer" data-known={known ? 'true' : 'false'}>
    <span class="offer-odds">{offer.odds}</span>
    <span class="offer-text">{offer.text}</span>
  </p>
  {#if offer.targets.length > 0}
    <!-- One run that wraps between entries, never inside one; each
         separator rides with the entry after it, as the cost amounts' do. -->
    <p class="offer-targets">
      {#each offer.targets as target, i (target.mod_id)}{#if i > 0}{' '}{/if}<span class="offer-target" data-mod={target.mod_id}
          >{#if i > 0}<span class="sep">{'· '}</span>{/if}<span class="target-text">{target.text}</span>
          <span class="target-odds">{target.odds}</span></span
        >{/each}
    </p>
  {/if}
  {#if offer.miss !== null}
    <p class="offer-miss">{offer.miss}</p>
  {/if}
  <details class="offer-detail">
    <summary>{known ? 'How the odds are counted' : 'Why the odds are unknown'}</summary>
    <p class="detail">{offer.detail}</p>
  </details>
  <ul class="offer-routes">
    {#each offer.routes as route (route.blueprint)}
      <li class="offer-route" data-previewed={route.previewed ? 'true' : 'false'}>
        <span class="offer-route-name">Route {route.number} · {route.chance}</span>
        {#if route.previewed}
          <span class="previewed">previewed</span>
        {:else}
          <button type="button" class="btn" onclick={() => preview(route.blueprint)}>Preview Route {route.number}</button>
        {/if}
      </li>
    {/each}
  </ul>
</div>

<style>
  /* A section of its own, ruled off by the steps' divider as the
     fractured-base note under it is. */
  .fracture-offer {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    padding-top: calc(var(--space-unit) * 2);
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  p {
    margin: 0;
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .label {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    letter-spacing: 0.03em;
  }

  /* The answer: the odds lead the line in the primary ink at 600, the
     sentence after them in the same ink at 400. */
  .offer-answer {
    color: var(--color-text-primary);
  }

  .offer-odds {
    color: var(--color-text-primary);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* Unknown odds are said in words; the plain weight sets them apart. */
  .offer-answer[data-known='false'] .offer-odds {
    font-weight: 400;
  }

  .offer-text {
    color: var(--color-text-primary);
  }

  /* Each entry is one box that keeps to one line while the pane holds it;
     only an entry wider than the whole pane (a long modifier at text
     200 %, `corner-safety`, 2026-12-21) wraps inside, its share never
     split, rather than running out of the pane. */
  .offer-target {
    display: inline-block;
    max-width: 100%;
  }

  .offer-targets .target-text {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .offer-targets .target-odds {
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .offer-targets .sep {
    color: var(--color-text-secondary);
  }

  /* A miss cannot be undone: said in words, the colour repeats it, as the
     Risk line's. */
  .offer-miss {
    color: var(--color-warning);
  }

  .offer-detail summary {
    width: fit-content;
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
    cursor: pointer;
  }

  .offer-detail .detail {
    padding-top: 2px;
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  /* The routes' rows share two columns (each row a subgrid), so every
     Preview button starts on one left edge whatever its route's chance
     reads (the build review, `design/review-1-0-2-fracture.md`); a name too
     long for its column wraps inside it, never past the pane. */
  .offer-routes {
    display: grid;
    grid-template-columns: minmax(0, max-content) max-content;
    justify-content: start;
    gap: var(--space-unit) calc(var(--space-unit) * 3);
    margin-top: var(--space-unit);
  }

  .offer-route {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .offer-route > :first-child {
    overflow-wrap: anywhere;
  }

  .offer-route > :last-child {
    justify-self: start;
  }

  .offer-route-name {
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }

  .previewed {
    color: var(--color-text-muted);
  }
</style>
