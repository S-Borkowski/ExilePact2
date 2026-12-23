<script lang="ts">
  // *Plan without an item* (`ui-design.md` § "Mode none"): an item class,
  // one of its base types and an item level, for a craft on an item nobody
  // holds. Choosing a class sends `plan_base` with no base, since Rust then
  // lists that class's base types; the base and the level are the page's own
  // until *Plan this base* sends the three together. So an arrow key moving
  // through the base types plans nothing on its way, and one press sends one
  // command. Shown with nothing grabbed and on a refused grab; while planning
  // the caller folds it away under the item.
  import type { Send } from '../bridge';
  import type { PlanBaseView } from '../ipc';
  import BaseList from '../components/BaseList.svelte';
  import { parseLevel } from '../components/level';

  let {
    picker,
    help,
    main = false,
    send,
  }: {
    picker: PlanBaseView;
    /** What planning a base does here, a sentence or two. */
    help: string;
    /** *Plan this base* is the page's main action. */
    main?: boolean;
    send: Send;
  } = $props();

  const uid = $props.id();

  // What the view holds, each as its own value: a view that changes none of
  // them (the prices arriving, say) leaves what the player has set alone.
  const viewClass = $derived(picker.class);
  const viewBase = $derived(picker.base);
  const viewLevel = $derived(picker.item_level);

  /** The base type marked in the list: the view's, until the player marks another. */
  let base = $derived.by<string | null>(() => {
    void viewClass;
    return viewBase;
  });
  /** The level field's text: the view's level, until the player types. */
  let levelText = $derived(String(viewLevel));

  const level = $derived(parseLevel(levelText));
  /** Why the base cannot be planned yet, said beside the button. */
  const why = $derived(
    viewClass === null
      ? 'Choose an item class first.'
      : base === null
        ? 'Choose a base type first.'
        : level === undefined
          ? 'The item level is a whole number.'
          : null,
  );

  function chooseClass(event: Event): void {
    const select = event.currentTarget as HTMLSelectElement;
    const value = select.value;
    // The select shows the view's class until the next view says otherwise.
    select.value = viewClass ?? '';
    if (value === '' || value === viewClass) return;
    send('plan_base', { class: value, base: null, level: level ?? null });
  }

  function plan(): void {
    if (viewClass === null || base === null || level === undefined) return;
    send('plan_base', { class: viewClass, base, level });
  }
</script>

<div class="plan-base">
  <p class="help">{help}</p>
  <div class="field-row">
    <label class="label" for="{uid}-class">Item class</label>
    <select id="{uid}-class" class="field" value={viewClass ?? ''} onchange={chooseClass}>
      <option value="" disabled selected={viewClass === null}>Choose a class</option>
      {#each picker.classes as name (name)}
        <option value={name} selected={name === viewClass}>{name}</option>
      {/each}
    </select>
  </div>
  {#if viewClass !== null}
    <fieldset class="base-type">
      <legend class="label">Base type</legend>
      {#key viewClass}
        <BaseList names={picker.bases} chosen={base === null ? [] : [base]} single onpick={(name) => (base = name)} />
      {/key}
    </fieldset>
    <div class="field-row">
      <label class="label" for="{uid}-level">Item level</label>
      <input
        id="{uid}-level"
        class="field level"
        type="number"
        inputmode="numeric"
        min="1"
        max="100"
        step="1"
        autocomplete="off"
        aria-describedby="{uid}-level-help"
        placeholder={String(picker.default_item_level)}
        value={levelText}
        oninput={(event) => (levelText = event.currentTarget.value)}
      />
    </div>
    <p class="help" id="{uid}-level-help">From 1 to 100. At {picker.default_item_level} every tier can roll.</p>
  {/if}
  <div class="act">
    <button type="button" class="btn" class:primary={main} disabled={why !== null} onclick={plan}>Plan this base</button>
    {#if why}<p class="why">{why}</p>{/if}
  </div>
</div>

<style>
  .plan-base {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    max-width: 560px;
    min-width: 0;
  }

  .help {
    max-width: 75ch;
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .field-row {
    display: grid;
    grid-template-columns: 9.5em minmax(0, 1fr);
    align-items: center;
    gap: calc(var(--space-unit) * 3);
  }

  .field-row .field {
    width: 100%;
    min-width: 0;
  }

  .field-row .level {
    max-width: 8em;
    font-variant-numeric: tabular-nums;
  }

  .label {
    color: var(--color-text-primary);
    font-size: var(--size-label);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  /* A rendered legend is no flex item: its padding gives it the group's gap. */
  legend {
    padding: 0 0 calc(var(--space-unit) * 2);
  }

  .act {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-unit) * 2) calc(var(--space-unit) * 3);
  }

  .why {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }
</style>
