<script lang="ts">
  // The *Find a base on trade* panel (`ui-design.md` § "Find a base on
  // trade"), in the craft area's place while the view's trade part is open.
  // Every change sends `set_trade_search` with the whole selection, as the
  // view holds it with one field changed; Rust validates it and sends the
  // next view, and a refusal leaves the selection as it was. The page holds
  // no address and builds no link: the link is Rust's, shown read-only as
  // text, and the Search button sends `open_trade_search` with nothing, so
  // the app opens what it built from its own state. With several base types
  // each has a search of its own: the Search bar holds a button for each,
  // which sends `open_trade_base` with the base type's name alone, and one
  // that cannot take the picks is greyed beside Rust's reason.
  //
  // Layout: from 880 px two columns, about 45 % and 55 %, each scrolling on
  // its own (Base, Search for, Match, League and the link left; Modifiers
  // right), the Search bar at the left column's foot; below, one column
  // scrolling as a whole (Base, Search for, Modifiers, Match, League and the
  // link), the bar at the window's foot.
  //
  // *Search for* (since 1.0.1): a magic base, a rare base with the one pick
  // fractured, or a base to finish the craft, whose own group (*It must
  // carry*) takes Match's place, with Rust's notes under its count line. In the fractured mode the Match group is left out (one
  // pick has no slots to match) and Rust's count line sits under Search for;
  // switching keeps every pick, and Rust says how many to remove.
  import type { Send } from '../bridge';
  import type { StartStrength, TradePickChoice, TradeSearchFor, TradeSelection, TradeView } from '../ipc';
  import BaseList from '../components/BaseList.svelte';
  import { parseLevel } from '../components/level';
  import { plainSelection } from './selection';
  import TradeModifiers from './TradeModifiers.svelte';

  let { trade, send }: { trade: TradeView; send: Send } = $props();

  const uid = $props.id();

  const sel = $derived(trade.selection);
  // The level the picked floors need, which the search uses while the field
  // is blank: the field's placeholder, and named by the help line.
  const suggested = $derived(trade.suggested_item_level);
  // Each base type has its own search and its own button: several of them,
  // or any jewel where some kinds alone fit, one of them included.
  const perBase = $derived(trade.searches.length > 1 || (sel.any_base && trade.searches.length > 0));
  const links = $derived(trade.searches.flatMap((s) => (s.link === null ? [] : [{ base: s.base, link: s.link }])));

  const SEARCH_FOR: Array<{ value: TradeSearchFor; name: string; hint: string }> = [
    { value: 'magic', name: 'A magic base', hint: 'Carries your picks; you craft it from magic.' },
    {
      value: 'fractured',
      name: 'A rare base with a fractured modifier',
      hint: 'Has your one pick fractured, so a Chaos reroll keeps it.',
    },
    {
      value: 'craft_start',
      name: 'A base to finish this craft',
      hint: 'Already carries one or more of your picks; you craft the rest.',
    },
  ];
  const STRENGTHS: Array<{ value: StartStrength; name: string; hint: string }> = [
    { value: 'at_least_one', name: 'At least one of them', hint: 'Any one of your picks, however common.' },
    {
      value: 'as_good_as_hardest',
      name: 'As good as the hardest one',
      hint: 'One of your picks or more, together worth your hardest one.',
    },
    { value: 'two_or_more', name: 'Two or more', hint: 'Two of your picks, together worth your hardest one.' },
  ];

  // The item level the player has typed but the view does not hold yet:
  // `typed`, the field's text since it was last committed; `sent`, the level
  // committed while `view` was the view on screen, until the next view
  // answers. Without them a pick made before Rust's answer was sent with the
  // view's old level and undid the one just typed (Live 2).
  let typed: string | null = null;
  let sent: { view: TradeView; level: number | null } | null = null;

  /** The level to send with any change: what was typed, else what was sent, else the view's. */
  function currentLevel(): number | null {
    const level = typed === null ? undefined : parseLevel(typed);
    if (level !== undefined) return level;
    if (sent !== null && sent.view === trade) return sent.level;
    return sel.item_level;
  }

  /** The view's selection as plain objects, with `change` applied: what `set_trade_search` sends. */
  function selectionWith(change: Partial<TradeSelection>): TradeSelection {
    return { ...plainSelection(sel), item_level: currentLevel(), ...change };
  }

  function setSearch(change: Partial<TradeSelection>): void {
    send('set_trade_search', { search: selectionWith(change) });
  }

  function chooseClass(event: Event): void {
    const select = event.currentTarget as HTMLSelectElement;
    const value = select.value === '' ? null : select.value;
    select.value = sel.class ?? '';
    // Rust clears the base and the picks for a new class, and says how many.
    setSearch({ class: value });
  }

  /** A base type checked joins the ones chosen, and takes the place of *Any base type*. */
  function pickBase(name: string, on: boolean): void {
    const others = sel.bases.filter((base) => base !== name);
    setSearch({ any_base: false, bases: on ? [...others, name] : others });
  }

  function setAnyBase(event: Event): void {
    const box = event.currentTarget as HTMLInputElement;
    const any = box.checked;
    box.checked = sel.any_base;
    setSearch({ any_base: any, bases: [] });
  }

  /**
   * The minimum item level, sent on change (Enter, or leaving the field):
   * empty is none. A whole number goes to Rust, which takes 1 to 100 and
   * says why it refuses anything else; what is not a whole number at all
   * cannot be sent as one, so the field shows the view's value again.
   */
  function setItemLevel(event: Event): void {
    const field = event.currentTarget as HTMLInputElement;
    const level = parseLevel(field.value);
    typed = null;
    field.value = sel.item_level === null ? '' : String(sel.item_level);
    if (level === undefined || (level === null && sel.item_level === null)) return;
    sent = { view: trade, level };
    setSearch({ item_level: level });
  }

  /** What is typed is kept, and goes with any change made before it is committed. */
  function typeItemLevel(event: Event): void {
    typed = (event.currentTarget as HTMLInputElement).value;
  }

  /** A radio group shows the view's choice, `value`, until the next view says otherwise. */
  function showChoice(event: Event, value: string): void {
    const group = (event.currentTarget as HTMLInputElement).closest('fieldset');
    for (const radio of group?.querySelectorAll<HTMLInputElement>('input[type="radio"]') ?? []) {
      radio.checked = radio.value === value;
    }
  }

  function setBothSlots(event: Event, both: boolean): void {
    showChoice(event, sel.both_slots ? 'both' : 'one');
    setSearch({ both_slots: both });
  }

  function setSearchFor(event: Event, search_for: TradeSearchFor): void {
    showChoice(event, sel.search_for);
    setSearch({ search_for });
  }

  function setStrength(event: Event, strength: StartStrength): void {
    showChoice(event, sel.strength);
    setSearch({ strength });
  }

  const pick = (picks: TradePickChoice[]): void => setSearch({ picks });
</script>

<!-- What the search asks for, Rust's words: under the choice they follow. -->
{#snippet asksFor()}
  {#if trade.count_line}
    <p class="count-line" id="{uid}-count">{trade.count_line}</p>
  {/if}
  {#if trade.search_notes.length > 0}
    <ul class="search-notes">
      {#each trade.search_notes as note (note)}<li>{note}</li>{/each}
    </ul>
  {/if}
  {#if trade.skip_line}
    <p class="skip-line">{trade.skip_line}</p>
  {/if}
{/snippet}

{#snippet outMark()}
  <svg class="out" viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false">
    <path d="M4.5 2.5h5v5M9.5 2.5 3 9" fill="none" stroke="currentColor" stroke-width="1.5" />
  </svg>
{/snippet}

<div class="trade" data-trade>
  <div class="head">
    <button type="button" class="btn back" onclick={() => setSearch({ open: false })}>
      <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true" focusable="false">
        <path d="M7.5 2.5 4 6l3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.5" />
      </svg>
      <span>Back to the craft</span>
    </button>
    <h2 class="title caps" tabindex="-1" data-mode-heading data-trade-heading>Find a base on trade</h2>
  </div>

  <div class="scroll">
    <div class="col left">
      <section class="group base" aria-labelledby="{uid}-base">
        <h3 class="section-title caps" id="{uid}-base">Base</h3>
        <div class="field-row">
          <label class="label" for="{uid}-class">Item class</label>
          <select id="{uid}-class" class="field" value={sel.class ?? ''} onchange={chooseClass}>
            <option value="" selected={sel.class === null}>Choose a class</option>
            {#each trade.classes as name (name)}
              <option value={name} selected={name === sel.class}>{name}</option>
            {/each}
          </select>
        </div>
        <fieldset class="base-types">
          <legend class="label">Base types</legend>
          {#if sel.class === null}
            <p class="prompt">Choose an item class to see its base types.</p>
          {:else}
            <label class="any-base">
              <input type="checkbox" checked={sel.any_base} onchange={setAnyBase} />
              <span>Any base type</span>
            </label>
            {#key sel.class}
              <BaseList names={trade.bases} chosen={sel.bases} canAdd={trade.can_add_base} why={trade.base_limit} onpick={pickBase} />
            {/key}
          {/if}
        </fieldset>
        <div class="field-row">
          <label class="label" for="{uid}-level">Minimum item level</label>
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
            placeholder={suggested === null ? undefined : String(suggested)}
            value={sel.item_level === null ? '' : String(sel.item_level)}
            oninput={typeItemLevel}
            onchange={setItemLevel}
          />
        </div>
        {#if suggested === null}
          <p class="help" id="{uid}-level-help">Optional. Empty searches any item level; a higher level reaches better tiers.</p>
        {:else}
          <p class="help" id="{uid}-level-help">
            Optional. Empty searches item level {suggested} and up, which your tier floors need; a higher level reaches better tiers.
          </p>
        {/if}
      </section>

      <fieldset
        class="group search-for"
        aria-describedby={sel.search_for === 'fractured' && trade.count_line ? `${uid}-count` : undefined}
      >
        <legend class="section-title caps">Search for</legend>
        {#each SEARCH_FOR as choice (choice.value)}
          <label class="choice">
            <input type="radio" data-art-placeholder="ch-radio" name="{uid}-search-for" value={choice.value} checked={sel.search_for === choice.value} onchange={(e) => setSearchFor(e, choice.value)} />
            <span class="choice-text">
              <span class="choice-name">{choice.name}</span>
              <span class="hint">{choice.hint}</span>
            </span>
          </label>
        {/each}
        {#if sel.search_for === 'fractured'}{@render asksFor()}{/if}
      </fieldset>

      {#if sel.search_for === 'craft_start'}
      <fieldset class="group strength" aria-describedby={trade.count_line ? `${uid}-count` : undefined}>
        <legend class="section-title caps">It must carry</legend>
        {#each STRENGTHS as choice (choice.value)}
          <label class="choice">
            <input type="radio" data-art-placeholder="ch-radio" name="{uid}-strength" value={choice.value} checked={sel.strength === choice.value} onchange={(e) => setStrength(e, choice.value)} />
            <span class="choice-text">
              <span class="choice-name">{choice.name}</span>
              <span class="hint">{choice.hint}</span>
            </span>
          </label>
        {/each}
        {@render asksFor()}
      </fieldset>
      {:else if sel.search_for === 'magic'}
      <fieldset class="group match" aria-describedby={trade.count_line ? `${uid}-count` : undefined}>
        <legend class="section-title caps">Match</legend>
        <label class="choice">
          <input type="radio" data-art-placeholder="ch-radio" name="{uid}-match" value="both" checked={sel.both_slots} onchange={(e) => setBothSlots(e, true)} />
          <span class="choice-text">
            <span class="choice-name">Both slots</span>
            <span class="hint">A prefix and a suffix from your picks.</span>
          </span>
        </label>
        <label class="choice">
          <input type="radio" data-art-placeholder="ch-radio" name="{uid}-match" value="one" checked={!sel.both_slots} onchange={(e) => setBothSlots(e, false)} />
          <span class="choice-text">
            <span class="choice-name">At least one</span>
            <span class="hint">Any one of your picks.</span>
          </span>
        </label>
        {@render asksFor()}
      </fieldset>
      {/if}

      <section class="group league-link" aria-label="League and trade link">
        <p class="league">
          <span class="league-label caps">League</span>
          <span class="league-name">{trade.league}</span>
          <button type="button" class="btn small" onclick={() => send('open_settings', {})}>Change</button>
          {#if trade.league_note}<span class="league-note">{trade.league_note}</span>{/if}
        </p>
        {#if perBase}
          {#if links.length > 0}
            <details class="links">
              <summary>Trade links: {links.length}</summary>
              <p class="help" id="{uid}-link-help">Select one and press Ctrl+C to copy it.</p>
              {#each links as { base, link }, i (base)}
                <label class="label" for="{uid}-link-{i}">Trade link for {base}</label>
                <textarea
                  id="{uid}-link-{i}"
                  class="field link"
                  readonly
                  rows="3"
                  spellcheck="false"
                  aria-describedby="{uid}-link-help"
                  value={link}
                ></textarea>
              {/each}
            </details>
          {/if}
        {:else if trade.link !== null}
          <label class="label" for="{uid}-link">Trade link</label>
          <textarea
            id="{uid}-link"
            class="field link"
            readonly
            rows="3"
            spellcheck="false"
            aria-describedby="{uid}-link-help"
            value={trade.link}
          ></textarea>
          <p class="help" id="{uid}-link-help">Select it and press Ctrl+C to copy it.</p>
        {/if}
      </section>
    </div>

    <div class="col right">
      <TradeModifiers {trade} {pick} />
    </div>
  </div>

  <div class="bar search-bar">
    <!-- Sends the command alone: the app opens the link it built from its
         own state in the default browser, and this page holds none. -->
    {#if perBase}
      <div class="base-searches" role="group" aria-labelledby="{uid}-each">
        <p class="each" id="{uid}-each">One search for each base type:</p>
        <ul>
          {#each trade.searches as search, i (search.base)}
            <li>
              <button
                type="button"
                class="btn search"
                aria-describedby={search.link === null ? `${uid}-search-${i}` : `${uid}-opens`}
                disabled={search.link === null}
                onclick={() => send('open_trade_base', { base: search.base })}
              >
                <span>Search {search.base}</span>
                {@render outMark()}
              </button>
              {#if search.link === null}
                <span class="reason" id="{uid}-search-{i}">{search.why_not}</span>
              {:else if search.asks}
                <span class="asks">{search.asks}</span>
              {/if}
            </li>
          {/each}
        </ul>
      </div>
    {:else}
      <button
        type="button"
        class="btn primary search"
        aria-describedby="{uid}-opens"
        disabled={!trade.can_search}
        onclick={() => send('open_trade_search', {})}
      >
        <span>Search on the trade site</span>
        {@render outMark()}
      </button>
    {/if}
    <span class="visually-hidden" id="{uid}-opens">Opens the trade site in your web browser</span>
    {#if trade.why_not}
      <p class="why" data-kind={trade.why_not.kind}>
        {#if trade.why_not.kind === 'error'}<span class="mark" aria-hidden="true">!</span>{/if}<span>{trade.why_not.text}</span>
      </p>
    {/if}
  </div>
</div>

<style>
  /* One column below 880 px: the head, the groups scrolling as a whole, the
     Search bar at the window's foot above the status line. */
  .trade {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    grid-template-areas:
      'head'
      'scroll'
      'bar';
    min-height: 0;
  }

  .head {
    grid-area: head;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-unit) * 2) calc(var(--space-unit) * 4);
    padding: calc(var(--space-unit) * 3) calc(var(--space-unit) * 5);
    border-bottom: var(--border-width) solid var(--color-panel-divider);
  }

  .title {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-act);
    line-height: var(--line-caption);
    letter-spacing: 0.03em;
  }

  .scroll {
    grid-area: scroll;
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-section-gap) * 2);
    min-height: 0;
    overflow-y: auto;
    padding: calc(var(--space-unit) * 4) calc(var(--space-unit) * 5);
  }

  /* In one column the two columns' groups are one list, in the order Base,
     Modifiers, Match, League and the link. */
  .col {
    display: contents;
  }

  .base,
  .search-for {
    order: 1;
  }

  .right :global(.modifiers) {
    order: 2;
  }

  .match,
  .strength {
    order: 3;
  }

  .league-link {
    order: 4;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    min-width: 0;
  }

  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }

  /* A rendered legend is no flex item, so the group's gap does not reach it:
     its padding gives it the same room a group's heading has. */
  legend {
    padding: 0 0 calc(var(--space-unit) * 2);
  }

  .field-row {
    display: grid;
    grid-template-columns: 9.5em minmax(0, 1fr);
    align-items: center;
    gap: calc(var(--space-unit) * 3);
  }

  .label {
    color: var(--color-text-primary);
    font-size: var(--size-label);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  .field-row .field {
    width: 100%;
    min-width: 0;
  }

  .level {
    max-width: 8em;
    font-variant-numeric: tabular-nums;
  }

  .base-types {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    min-width: 0;
  }

  /* Any base type stands on the column's edge, over the list it replaces. */
  .any-base {
    display: flex;
    align-items: center;
    gap: calc(var(--space-unit) * 2);
    min-height: var(--size-button);
    color: var(--color-text-primary);
    font-size: var(--size-step);
    line-height: var(--line-step);
    cursor: pointer;
  }

  .any-base input {
    flex: none;
    margin: 0;
  }

  .help,
  .prompt,
  .hint,
  .skip-line,
  .search-notes,
  .count-line {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .count-line,
  .skip-line,
  .search-notes {
    color: var(--color-text-secondary);
  }

  .search-notes,
  .base-searches ul {
    display: flex;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    padding: 0;
    list-style: none;
  }

  .choice {
    display: flex;
    align-items: baseline;
    gap: calc(var(--space-unit) * 2);
    cursor: pointer;
  }

  /* The radio in the middle of its name's line (the native box is 13 px),
     with no native side margins, so it starts at the column's edge. */
  .choice input {
    flex: none;
    align-self: flex-start;
    margin: calc((var(--line-step) - 13px) / 2) 0 0;
  }

  .choice-text {
    display: flex;
    flex-direction: column;
  }

  .choice-name {
    color: var(--color-text-primary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .hint {
    font-size: var(--size-label);
  }

  .league {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-unit) * 2) calc(var(--space-unit) * 3);
    margin: 0;
  }

  .league-label {
    color: var(--color-text-secondary);
    font-size: var(--size-act);
    line-height: var(--line-caption);
    letter-spacing: 0.03em;
  }

  .league-name {
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--color-text-primary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  /* On a line of its own under the league and Change. */
  .league-note {
    flex-basis: 100%;
    color: var(--color-text-muted);
    font-size: var(--size-label);
    line-height: var(--line-step);
  }

  /* A small button keeps the inner padding's minimum too: a 16 px line in
     it, 26 high. */
  .small {
    min-height: var(--size-control);
    padding: var(--space-unit) calc(var(--space-unit) * 2);
    line-height: var(--line-caption);
  }

  /* The link as text: a sunken read-only field in the system monospace,
     breaking anywhere, selectable so it can be copied by hand. */
  .link {
    width: 100%;
    min-height: auto;
    padding: var(--space-unit) calc(var(--space-unit) * 2);
    font-family: var(--mono);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
    word-break: break-all;
    overflow-wrap: anywhere;
    resize: none;
    user-select: text;
  }

  .bar {
    grid-area: bar;
  }

  .search-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-unit) * 3);
    padding: calc(var(--space-unit) * 3) calc(var(--space-unit) * 5);
    border-top: var(--border-width) solid var(--color-panel-divider);
    background: var(--color-panel-bg);
  }

  .out {
    flex: none;
  }

  /* The links of several base types, folded away: each is three lines of an
     address nobody reads unless the browser fails. */
  .links summary {
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
    cursor: pointer;
  }

  .links .label {
    display: block;
    padding: calc(var(--space-unit) * 2) 0 var(--space-unit);
  }

  /* A button for each base type with what is said of it beside it, side by
     side while they fit. Ten would take the pane over, so they scroll past
     four rows, and past two in one column, where the pane is short. */
  .base-searches {
    display: flex;
    flex: 1 1 100%;
    flex-direction: column;
    gap: calc(var(--space-unit) * 2);
    min-width: 0;
  }

  .each,
  .asks,
  .reason {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .base-searches ul {
    flex-flow: row wrap;
    gap: calc(var(--space-unit) * 2) calc(var(--space-unit) * 3);
    max-height: 72px;
    margin: 0;
    overflow-y: auto;
  }

  @media (min-width: 880px) {
    .base-searches ul {
      max-height: 148px;
    }
  }

  .base-searches li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-unit) calc(var(--space-unit) * 3);
    max-width: 100%;
  }

  .asks,
  .reason {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .why {
    display: flex;
    align-items: baseline;
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  /* An error's words in the primary ink, its "!" in the error colour (ui-design.md § "Emphasis"). */
  .why[data-kind='error'] {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .why[data-kind='error'] .mark {
    color: var(--error);
  }

  .mark {
    flex: none;
    margin-right: calc(var(--space-unit) * 1.5);
    font-weight: 700;
  }

  /* From 880 px: two columns, about 45 % and 55 %, each scrolling on its
     own; the Search bar at the left column's foot. */
  @media (min-width: 880px) {
    .trade {
      grid-template-columns: 45fr 55fr;
      grid-template-rows: auto minmax(0, 1fr) auto;
      grid-template-areas:
        'head head'
        'left right'
        'bar right';
    }

    .scroll {
      display: contents;
    }

    .col {
      display: flex;
      flex-direction: column;
      gap: calc(var(--space-section-gap) * 2);
      min-width: 0;
      min-height: 0;
      overflow-y: auto;
      padding: calc(var(--space-unit) * 4) calc(var(--space-unit) * 5);
    }

    .left {
      grid-area: left;
    }

    .right {
      grid-area: right;
      border-left: var(--border-width) solid var(--color-panel-divider);
    }
  }
</style>
