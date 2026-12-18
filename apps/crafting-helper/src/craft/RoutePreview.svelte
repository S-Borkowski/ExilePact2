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
  import type { Send } from '../bridge';
  import type { ChosenTarget, PlanningView, PricesView, RelaxationView, StepLineView } from '../ipc';
  import StepFacts from './StepFacts.svelte';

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
        <select class="field" aria-label="Route" value={route.blueprint} onchange={(event) => chooseRoute(event, route.blueprint)}>
          {#each preview.routes as choice (choice.blueprint)}
            <option value={choice.blueprint}>Route {choice.number} · {choice.chance}{choice.recommended ? ' · recommended' : ''}</option>
          {/each}
        </select>
      </div>
    {/if}
    <p class="route-source">{route.source}</p>
    <p class="chance" data-known={route.chance.startsWith('unknown') ? 'false' : 'true'}>
      <span class="label caps">Chance</span>
      <span class="line">{route.chance}</span>
    </p>
    {#if route.uses !== null}
      <p class="average-uses">{route.uses}</p>
    {/if}
    {#if prices !== undefined}
      <div class="cost">
        <p class="cost-line" data-complete={route.cost?.complete ? 'true' : 'false'}>
          <span class="label caps">Cost</span>
          <span class="line">{route.cost ? route.cost.text : prices.line}</span>
        </p>
        {#if route.cost}
          {#if route.cost.thin !== null}
            <p class="cost-thin">{route.cost.thin}</p>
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
    display: flex;
    flex-direction: column;
    gap: var(--space-unit);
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

  .cost-thin {
    color: var(--color-text-secondary);
  }

  .prices-line {
    color: var(--color-text-muted);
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
