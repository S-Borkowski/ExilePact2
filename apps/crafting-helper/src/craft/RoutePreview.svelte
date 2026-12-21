<script lang="ts">
  // The route preview (`ui-design.md` § "Mode planning"): nothing but a
  // prompt with no target; with a route, its source, the route select when
  // other routes apply (every route as `Route <n>`, its number from Rust,
  // in Rust's order, the previewed one selected where it stands, so a
  // route keeps its number when chosen), the chosen targets with their floors, and the
  // numbered steps, each naming its target modifiers; with no route, Rust's
  // tier relaxation when it has one (Lower to T<b> sends `set_targets` with
  // that one floor changed; Keep T<a> hides it until the view proposes
  // something else), then one reason per rejected blueprint in Rust's
  // order. No blueprint's name: the route is the app's recipe, not the
  // player's. What the craft targets and what to do, never the reasoning
  // behind the technique. The route the engine previews, the floor labels,
  // the relaxation's words, and why a route does not apply, are Rust's.
  // Since 1.0.1 (`ui-design.md` § "Chance, tries and the reroll routes"),
  // above the route: the fractured notice (warning colour when the targets
  // no longer fit) and the reroll recommendation; each option of the select
  // carries the route's short chance and the recommended one says so; under
  // the source, the route's chance and its average uses. A split removal's
  // outcomes sit under its step (§ "A split removal"), each its own list
  // numbered on from the split, labelled by its line. Chance has no setting.
  // With *Show average cost* on (`crafting-helper-1-0-cost`, § "Average
  // cost"; the view then carries `prices`, and with it off no element of the
  // cost is drawn): under the average uses, "Cost" and Rust's line (the
  // route's cost, or, with no number, the line saying why or the hour being
  // asked for), the thin mark, the stamp of where the prices are from, and
  // the Base price field, which sends `set_base_price` and shows the view's
  // value. The words are Rust's; the labels and the field's help are ours.
  // Since 1.0.2: the chance is the short form alone (Rust's `chance_words`:
  // a certain route says it always finishes), its detail on demand
  // under it (§ "Short odds and their detail"); the cost is one line in
  // Exalted, Chaos and Divine Orbs side by side, its breakdown, its detail
  // and the thin mark on demand under it (§ "The cost in three units"); and
  // under the cost (or under the chance with the cost off), the
  // fractured-base note: the hardest target's base first, the others on
  // demand, and what it does not count (§ "The fractured-base note").
  // Above that note, when the view carries it, the fracture offer
  // (`FractureOffer.svelte`): its Preview sends `choose_route`, as the select
  // does, and moves focus to the select.
  import type { Send } from '../bridge';
  import type { ChosenTarget, PlanningView, PricesView, RelaxationView, StepLineView } from '../ipc';
  import FractureOffer from './FractureOffer.svelte';
  import StepFacts from './StepFacts.svelte';
  import { firstWord, restWords } from './words';

  let { planning, prices, send }: { planning: PlanningView; prices: PricesView | undefined; send: Send } = $props();

  const uid = $props.id();
  const preview = $derived(planning.preview);
  /** Each choice's floor options, to say a target's floor in Rust's words. */
  const floorsOf = $derived(
    new Map(
      [...planning.choices.prefixes, ...planning.choices.suffixes, ...planning.choices.desecrated].map((c) => [c.mod_id, c.floors]),
    ),
  );
  const floorLabel = (target: ChosenTarget): string | null =>
    floorsOf.get(target.mod_id)?.find((option) => option.floor === target.floor)?.label ?? null;

  function chooseRoute(event: Event, current: string): void {
    const select = event.currentTarget as HTMLSelectElement;
    const blueprint = select.value;
    select.value = current;
    if (blueprint !== current) send('choose_route', { blueprint });
  }

  const relaxation = $derived(preview?.relaxation ?? null);
  /** The proposal Keep dismissed, by what it proposes; a different one shows again. */
  let kept = $state<string | null>(null);
  const relaxationKey = (r: RelaxationView): string => `${r.mod_id}:${r.from}:${r.to}:${r.currency}`;

  function lower(r: RelaxationView): void {
    const targets = planning.targets.map((t) => ({ mod_id: t.mod_id, floor: t.mod_id === r.mod_id ? r.to : t.floor }));
    send('set_targets', { targets });
  }

  /** The route select, where focus goes after the fracture offer's Preview. */
  let routeSelect = $state<HTMLSelectElement | null>(null);

  /** The fracture offer's Preview: the select's own command, then focus on the select, which the next view sets to that route. */
  function previewRoute(blueprint: string): void {
    send('choose_route', { blueprint });
    routeSelect?.focus();
  }

  /** What the Base price field holds as a price: null when empty, undefined when it is no number from 0 up. */
  function parsePrice(raw: string): number | null | undefined {
    const typed = raw.trim();
    if (typed === '') return null;
    if (!/^(?:\d+\.?\d*|\.\d+)$/.test(typed)) return undefined;
    return Number(typed);
  }

  function setBasePrice(event: Event): void {
    // The field shows the view's value until the next view says otherwise.
    const field = event.currentTarget as HTMLInputElement;
    const price = parsePrice(field.value);
    const current = planning.base_price === undefined ? null : Number(planning.base_price);
    field.value = planning.base_price ?? '';
    if (price === undefined || price === current) return;
    send('set_base_price', { price });
  }
</script>

{#snippet stepList(steps: StepLineView[], label: string | null)}
  <ol class="steps" start={steps[0]?.number ?? 1} aria-label={label}>
    {#each steps as step (step.number)}
      <li>
        <span class="number" aria-hidden="true" data-art-placeholder="ch-step-marker">{step.number}</span>
        <div class="step-body">
          <p class="instruction">{step.instruction}</p>
          <StepFacts {step} />
          {#each step.outcomes as outcome, i (i)}
            <div class="outcome">
              <p class="outcome-line">{outcome.text}</p>
              {#if outcome.rejected !== null}
                <p class="outcome-rejected">{outcome.rejected}</p>
              {:else}
                {@render stepList(outcome.steps, outcome.text)}
              {/if}
            </div>
          {/each}
        </div>
      </li>
    {/each}
  </ol>
{/snippet}

<section class="route" aria-labelledby="{uid}-title">
  <h2 class="section-title caps" id="{uid}-title">Route</h2>
  {#if preview !== null && preview.fractured !== null}
    <p class="fractured" data-warning={preview.fractured.warning ? 'true' : 'false'}>{preview.fractured.text}</p>
  {/if}
  {#if preview === null}
    <p class="no-target">Pick a target to see a route.</p>
  {:else if preview.route}
    {@const route = preview.route}
    {#if preview.recommendation !== null}
      <p class="recommendation">
        <span class="label caps">{preview.recommendation.route !== null ? 'Recommended' : 'No recommendation'}</span>
        <span class="line">{preview.recommendation.text}</span>
      </p>
    {/if}
    {#if preview.routes.length > 1}
      <div class="head">
        <select
          class="field"
          aria-label="Route"
          value={route.blueprint}
          bind:this={routeSelect}
          onchange={(event) => chooseRoute(event, route.blueprint)}
        >
          {#each preview.routes as choice (choice.blueprint)}
            <option value={choice.blueprint}>Route {choice.number} · {choice.chance}{choice.recommended ? ' · recommended' : ''}</option>
          {/each}
        </select>
      </div>
    {/if}
    <p class="route-source">{route.source}</p>
    {@const chanceKnown = route.chance !== 'chance unknown'}
    <p class="chance" data-known={chanceKnown ? 'true' : 'false'}>
      <span class="label caps">Chance</span>
      <span class="line">{route.chance_words}</span>
    </p>
    <details class="chance-detail">
      <summary>{chanceKnown ? 'How the chance is counted' : 'Why the chance is unknown'}</summary>
      <p class="detail">{route.chance_detail}</p>
    </details>
    {#if route.uses !== null}
      <p class="average-uses">{route.uses}</p>
    {/if}
    {#if prices !== undefined}
      {@const cost = route.cost}
      {@const shown = cost ? cost.amounts.filter((a) => a.amount !== null) : []}
      <div class="cost">
        <p class="cost-line" data-complete={cost?.complete ? 'true' : 'false'} data-at-least={cost?.at_least ? 'true' : 'false'}>
          <span class="label caps">Cost</span>
          {#if cost && shown.length > 0}
            <!-- Rust's headline, its amounts side by side: the text reads as
                 `cost.text` does, word for word. The label, the total and
                 the basis each on a line of their own, the total never
                 wrapping (since 1.0.2); each separator rides with the amount
                 after it. A narrow block shows each orb's first word, the
                 rest of the name hidden from sight only. -->
            <span class="line"
              ><span class="cost-total"
                ><span class="qualifier">{cost.at_least ? 'at least' : 'about'}</span>
                {#each shown as amount, i (amount.unit)}{#if i > 0}{' '}{/if}<span class="amount" data-unit={amount.unit}
                    >{#if i > 0}<span class="sep">{'· '}</span>{/if}<span class="value">{amount.amount}</span>
                    <span class="unit">{firstWord(amount)}<span class="unit-rest">{restWords(amount)}</span></span></span
                  >{/each}</span
              >
              {#if cost.basis !== null}<span class="basis">{cost.basis}</span>{/if}</span
            >
          {:else}
            <span class="line">{cost ? cost.text : prices.line}</span>
          {/if}
        </p>
        {#if cost}
          {#if cost.breakdown.length > 0 || cost.detail.length > 0 || cost.thin !== null}
            <details class="cost-breakdown">
              <summary>Breakdown</summary>
              {#if cost.breakdown.length > 0}
                <table class="breakdown">
                  <thead>
                    <tr>
                      <th scope="col">Currency</th><th scope="col" class="num">Uses</th><th scope="col" class="num">Price</th><th
                        scope="col"
                        class="num">Share</th
                      >
                    </tr>
                  </thead>
                  <tbody>
                    {#each cost.breakdown as share (share.name)}
                      <tr>
                        <th scope="row">{share.name}</th>
                        <td>{share.uses ?? ''}</td>
                        <td>{share.price}</td>
                        <td class="share">{share.share}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              {/if}
              {#each cost.detail as line, i (i)}
                <p class="cost-detail">{line}</p>
              {/each}
              {#if cost.thin !== null}
                <p class="cost-thin">{cost.thin}</p>
              {/if}
            </details>
          {/if}
          <p class="prices-line" data-state={prices.state} data-league-changed={String(prices.league_changed)}>{prices.line}</p>
        {/if}
        {#if route.cost || prices.state === 'asking'}
          <div class="base-price">
            <label class="base-label" for="{uid}-base">Base price (Exalted Orbs)</label>
            <input
              id="{uid}-base"
              class="field"
              type="text"
              inputmode="decimal"
              autocomplete="off"
              spellcheck="false"
              aria-describedby="{uid}-base-help"
              value={planning.base_price ?? ''}
              onchange={setBasePrice}
            />
            <p class="base-help" id="{uid}-base-help">What you paid for the base. Counted once per finished item.</p>
          </div>
        {/if}
      </div>
    {/if}
    {#if preview.fracture_offer}
      <FractureOffer offer={preview.fracture_offer} preview={previewRoute} />
    {/if}
    {#if preview.fractured_base !== null}
      {@const fb = preview.fractured_base}
      <div class="fractured-base" role="group" aria-labelledby="{uid}-fb">
        <p class="fb-head"><span class="label caps" id="{uid}-fb">From a fractured base</span></p>
        {#if fb.headline !== null}
          <p class="fb-headline" data-mod={fb.headline.mod_id}>
            <span class="fb-text">{fb.headline.text}</span><span class="fb-sep">{': '}</span><span class="fb-result">{fb.headline.result}</span>
          </p>
        {/if}
        {#if fb.others.length > 0}
          <details class="fb-others">
            <summary>{fb.headline !== null ? 'The other targets' : 'Each target'}: {fb.others.length}</summary>
            <ul>
              {#each fb.others as entry (entry.mod_id)}
                <li data-mod={entry.mod_id}>
                  <span class="fb-text">{entry.text}</span><span class="fb-sep">{': '}</span><span class="fb-result">{entry.result}</span>
                </li>
              {/each}
            </ul>
          </details>
        {/if}
        <p class="fb-note">{fb.note}</p>
      </div>
    {/if}
    {#if planning.targets.length > 0}
      <h3 class="section-title caps" id="{uid}-targets">Targets</h3>
      <ul class="route-targets" aria-labelledby="{uid}-targets">
        {#each planning.targets as target (target.mod_id)}
          {@const floor = floorLabel(target)}
          <li><span class="target-text">{target.text}</span>{#if floor !== null}<span class="floor">{floor}</span>{/if}</li>
        {/each}
      </ul>
    {/if}
    {@render stepList(route.steps, null)}
  {:else}
    <p class="no-route">No route reaches these targets.</p>
    {#if relaxation !== null && relaxationKey(relaxation) !== kept}
      {@const relax = relaxation}
      <div class="relaxation">
        <p class="relaxation-text">{relax.text}</p>
        <div class="relaxation-actions">
          <button type="button" class="btn primary" onclick={() => lower(relax)}>Lower to T{relax.to}</button>
          <button type="button" class="btn" onclick={() => (kept = relaxationKey(relax))}>Keep T{relax.from}</button>
        </div>
      </div>
    {/if}
    <ul class="rejected">
      {#each preview.rejected as line (line.blueprint)}
        <li>{line.reason}</li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .route {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
  }

  p {
    margin: 0;
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .no-target {
    color: var(--color-text-muted);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: calc(var(--space-unit) * 2);
  }

  .route-source {
    color: var(--color-text-muted);
  }

  .route-targets li {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 calc(var(--space-unit) * 3);
    padding: var(--space-unit) 0;
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .route-targets .target-text {
    color: var(--color-text-primary);
  }

  .route-targets .floor {
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }

  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .steps li {
    display: flex;
    gap: calc(var(--space-unit) * 3);
    padding: calc(var(--space-unit) * 2) 0;
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  /* The step's number, from the view; the ordered list says it to a screen reader. */
  .number {
    flex: none;
    width: 22px;
    height: 22px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: var(--border-width) solid var(--color-panel-border);
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    font-variant-numeric: tabular-nums;
  }

  .step-body {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .instruction {
    color: var(--color-text-primary);
  }

  .fractured {
    color: var(--color-text-secondary);
  }

  /* Said in words (the line starts with `!`); the colour repeats it. */
  .fractured[data-warning='true'] {
    color: var(--color-warning);
  }

  .label {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    letter-spacing: 0.03em;
  }

  .recommendation .line,
  .chance .line {
    color: var(--color-text-primary);
  }

  .recommendation,
  .chance,
  .average-uses {
    font-variant-numeric: tabular-nums;
  }

  /* The chance and the average uses are what the player compares between
     routes (ui-design.md § "Emphasis"): the primary ink at 500. */
  .chance .line,
  .average-uses {
    font-weight: 500;
  }

  /* An unknown chance is said in words; the plain weight sets it apart. */
  .chance[data-known='false'] .line {
    font-weight: 400;
  }

  .average-uses {
    color: var(--color-text-primary);
  }

  /* The average cost, under the average uses: the line, the thin mark, the
     stamp in muted text, then the Base price field and its help. */
  .cost {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    container: cost / inline-size;
  }

  .cost-line,
  .cost-thin,
  .prices-line {
    font-variant-numeric: tabular-nums;
  }

  /* A partial total, or why there is none, is said in words, in the same
     primary ink as a full one: the amount is what the player acts on. */
  .cost-line .line {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  /* The three amounts side by side: the numbers at 600, so they lead the
     line the way the chance's figure does. */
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

  /* Since 1.0.2 the label, the total and the basis each sit on a line of
     their own, and the total never wraps (`scripts/cost-line.mjs` measures
     it in both themes at 960 x 680, 880 x 680 and 600 x 480). A line with no
     amount is prose and wraps as before. */
  .cost-line .label,
  .cost-line .line,
  .cost-line .basis {
    display: block;
  }

  .cost-line .cost-total {
    display: block;
    white-space: nowrap;
  }

  .cost-line .basis {
    color: var(--color-text-secondary);
  }

  /* A cost block narrower than the stress total written out (`at least
     1,250,000 Exalted Orbs · 12,500,000 Chaos Orbs · 5,100 Divine Orbs`;
     `scripts/cost-line.mjs` measured 401.8 px in both themes on 2026-12-20,
     taken up to 408 px for font rasterising) shows each orb's first word;
     the rest of the name is hidden from sight only, as `.visually-hidden`
     hides (`app.css`), pinned to the block's top left corner. The same
     switch in the block's own em (16 px: 25.5em is 408 px) moves with the
     text size, so at text 200 % the short names come in at twice the width
     and the total still fits (`corner-safety`, 2026-12-21); the px form is
     the one `cost-line.mjs` reads. */
  @container cost (width < 408px) or (width < 25.5em) {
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

  /* A disclosure's control: a label's grey in the caption size, so the
     value above stays the line the eye lands on; its words, sources and
     dates, are meta lines. */
  .chance-detail summary,
  .cost-breakdown summary,
  .fb-others summary {
    width: fit-content;
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
    cursor: pointer;
  }

  .chance-detail .detail,
  .cost-detail {
    padding-top: 2px;
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  .chance-detail {
    margin-top: calc(var(--space-unit) * -1);
  }

  .cost-breakdown {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
  }

  /* Each currency the headline counts: its uses, price and share, figures
     in tabular columns so the shares line up. */
  .breakdown {
    margin-top: var(--space-unit);
    border-collapse: collapse;
    font-size: var(--size-step);
    line-height: var(--line-step);
    font-variant-numeric: tabular-nums;
  }

  .breakdown th,
  .breakdown td {
    padding: 2px calc(var(--space-unit) * 3) 2px 0;
    text-align: left;
    vertical-align: baseline;
  }

  .breakdown thead th {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    font-weight: 400;
  }

  /* The figures' headers sit flush with their right-aligned figures. */
  .breakdown th.num,
  .breakdown td {
    text-align: right;
  }

  .breakdown tbody th {
    color: var(--color-text-primary);
    font-weight: 400;
  }

  /* The share is the figure the breakdown answers with: the primary ink at
     500. The uses and the price explain it, in a label's grey. */
  .breakdown td {
    color: var(--color-text-secondary);
  }

  .breakdown .share {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .cost-thin {
    color: var(--color-text-secondary);
  }

  .prices-line {
    color: var(--color-text-muted);
  }

  /* The fractured-base note: a section of its own under the cost, the
     hardest target's base first in the primary ink, its result at 500, the
     others on demand, then what it does not count. */
  .fractured-base {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    padding-top: calc(var(--space-unit) * 2);
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  .fb-text {
    color: var(--color-text-primary);
  }

  .fb-sep {
    color: var(--color-text-secondary);
  }

  .fb-result {
    color: var(--color-text-primary);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }

  .fb-others ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    padding-top: var(--space-unit);
  }

  .fb-others li {
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .fb-note {
    color: var(--color-text-secondary);
  }

  .base-price {
    display: grid;
    grid-template-columns: auto minmax(0, 8em);
    align-items: center;
    justify-content: start;
    gap: var(--space-unit) calc(var(--space-unit) * 3);
    margin-top: var(--space-unit);
  }

  .base-label {
    color: var(--color-text-primary);
    font-size: var(--size-label);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  .base-price .field {
    width: 100%;
    min-width: 0;
    font-variant-numeric: tabular-nums;
  }

  .base-help {
    grid-column: 1 / -1;
    color: var(--color-text-muted);
    font-size: var(--size-label);
  }

  /* A split removal's outcome: under its step, indented by the step
     marker's width, a rule beside every step it holds. */
  .outcome {
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
    margin-top: calc(var(--space-unit) * 2);
    padding-left: calc(var(--space-unit) * 3);
    border-left: var(--border-width) solid var(--color-panel-divider);
  }

  .outcome-line {
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }

  /* The outcome's line heads its steps: no divider between them. */
  .outcome > .steps > li:first-child {
    border-top: 0;
  }

  /* The attempt ends here: said in words, the colour repeats it. */
  .outcome-rejected {
    color: var(--color-warning);
  }

  .no-route {
    color: var(--color-text-primary);
    font-weight: 700;
  }

  .relaxation {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    padding: calc(var(--space-unit) * 2) 0;
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  .relaxation-text {
    color: var(--color-text-primary);
  }

  .relaxation-actions {
    display: flex;
    flex-wrap: wrap;
    gap: calc(var(--space-unit) * 2);
  }

  .rejected li {
    padding: var(--space-unit) 0;
    border-top: var(--border-width) solid var(--color-panel-divider);
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }
</style>
