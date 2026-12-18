<script lang="ts">
  // The Cost section (`ui-design.md` § "Settings window"): one switch, *Show
  // average cost*, off by default, saving itself with one `update_settings`
  // key and showing what the next `ch:app-settings` carries. Off, the app
  // sends no price request and the pages show no cost; on, it asks once each
  // time the helper opens, so turned on in this run Rust's note says the
  // prices come at the next open. A failed price request is said beside the
  // costs, not here. Chance has no row: it is always shown.
  import type { SectionProps } from './sections';

  let { view, send }: SectionProps = $props();
</script>

<label class="row switch-row">
  <span class="label">Show average cost</span>
  <input
    type="checkbox"
    class="toggle"
    role="switch"
    checked={view.show_cost}
    aria-describedby="show-cost-help show-cost-note"
    onchange={(e) => {
      const on = e.currentTarget.checked;
      e.currentTarget.checked = view.show_cost;
      send('update_settings', { patch: { show_cost: on } });
    }}
  />
</label>
<p class="help" id="show-cost-help">
  Off: the helper sends no price request and shows no cost. On: each time the helper opens, it asks GGG's public exchange data
  (web.poecdn.com) once for the last full hour that ended at least 10 minutes ago, and shows the average cost at your trade league's prices
  in that hour beside each step and the craft.
</p>
<p class="status" id="show-cost-note" role="status" aria-live="polite">
  {#if view.show_cost_note}<span>{view.show_cost_note}</span>{/if}
</p>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-row-pad);
    min-height: 40px;
  }

  .switch-row {
    cursor: pointer;
  }

  .label {
    color: var(--color-text-primary);
    font-size: var(--size-label);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  .help {
    margin: -6px 0 0;
    color: var(--color-text-muted);
    font-size: var(--size-label);
    line-height: var(--line-step);
    letter-spacing: 0.2px;
  }

  /* As the Trade section's note line: a polite live region, empty until
     the switch is turned on in this run. */
  .status {
    min-height: var(--line-step);
    margin: 0;
    padding: var(--space-unit) 0 calc(var(--space-unit) * 3);
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }
</style>
