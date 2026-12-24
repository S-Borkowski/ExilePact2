<script lang="ts">
  // A class's base types as a filterable list (`ui-design.md` § "Mode none"
  // and § "Find a base on trade"): radios in *Plan without an item*, which
  // plans one, and checkboxes in the trade panel, which searches for several.
  // A class can have over a hundred names, so the list scrolls in its own
  // box under a filter field, and what is chosen is also written above it,
  // where neither the filter nor the scroll hides it. The filter is the
  // list's own and sends nothing. A box shows the caller's choice until the
  // caller says otherwise.
  let {
    names,
    chosen,
    single = false,
    canAdd = true,
    why = null,
    onpick,
  }: {
    /** The class's base types, in the view's order. */
    names: readonly string[];
    /** The ones chosen now, in the order chosen. */
    chosen: readonly string[];
    /** One at a time: radios. */
    single?: boolean;
    /** Another may be chosen; else the unchosen ones are disabled. */
    canAdd?: boolean;
    /** Why no other may be chosen, a sentence. */
    why?: string | null;
    /** A name was chosen (`true`) or, of checkboxes, dropped. */
    onpick: (name: string, on: boolean) => void;
  } = $props();

  const uid = $props.id();
  let filter = $state('');

  const needle = $derived(filter.trim().toLocaleLowerCase('en'));
  const shows = (name: string): boolean => needle === '' || name.toLocaleLowerCase('en').includes(needle);
  const picked = $derived(new Set(chosen));
  const anyShown = $derived(names.some(shows));

  function change(event: Event, name: string): void {
    const box = event.currentTarget as HTMLInputElement;
    const on = box.checked;
    if (!single) box.checked = picked.has(name);
    onpick(name, on);
  }
</script>

<div class="base-list">
  {#if chosen.length > 0}
    <p class="chosen-bases">Chosen: <span class="names">{chosen.join(', ')}</span></p>
  {/if}
  <input class="field filter" type="search" aria-label="Filter base types" placeholder="Filter base types" bind:value={filter} />
  {#if why}<p class="limit" id="{uid}-why">{why}</p>{/if}
  <div class="names-box">
    <ul>
      {#each names as name (name)}
        {@const on = picked.has(name)}
        <li hidden={!shows(name)}>
          <label>
            {#if single}
              <input type="radio" data-art-placeholder="ch-radio" name="{uid}-base" value={name} checked={on} onchange={(event) => change(event, name)} />
            {:else}
              <input
                type="checkbox"
                value={name}
                checked={on}
                disabled={!on && !canAdd}
                aria-describedby={!on && !canAdd && why ? `${uid}-why` : undefined}
                onchange={(event) => change(event, name)}
              />
            {/if}
            <span class="name">{name}</span>
          </label>
        </li>
      {/each}
    </ul>
    {#if !anyShown && needle !== ''}
      <p class="no-match">No base type matches “{filter.trim()}”.</p>
    {/if}
  </div>
</div>

<style>
  .base-list {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    min-width: 0;
  }

  .chosen-bases,
  .limit,
  .no-match {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .names {
    color: var(--color-text-primary);
    font-weight: 500;
    overflow-wrap: anywhere;
  }

  .filter {
    width: 100%;
  }

  /* Its own sunken box past about six names, as the currency picker's list
     is, so a long class never pushes the rest of the page away. */
  .names-box {
    max-height: 168px;
    overflow-y: auto;
    padding: var(--space-unit) calc(var(--space-unit) * 2);
    border: var(--border-width) solid var(--color-panel-border);
    background: var(--color-panel-sunken);
  }

  /* Exile draws every sunken list as a veil over the well (`steel.css`). */
  :global(:root[data-theme='exile']) .names-box {
    border-color: var(--color-panel-divider);
    background: var(--section-fill);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The shared checkbox row (`ui-design.md` § "Spacing and alignment"). */
  label {
    display: flex;
    align-items: center;
    gap: calc(var(--space-unit) * 2);
    min-height: var(--size-button);
    font-size: var(--size-step);
    line-height: var(--line-step);
    cursor: pointer;
  }

  label input {
    flex: none;
    margin: 0;
  }

  .name {
    min-width: 0;
    color: var(--color-text-primary);
    overflow-wrap: anywhere;
  }

  label:has(input:disabled),
  label input:disabled {
    cursor: not-allowed;
  }

  label:has(input:disabled) .name {
    color: var(--color-text-muted);
  }
</style>
