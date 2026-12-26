<script lang="ts">
  // The settings frame: one 40-high row per setting, label left and control
  // right, helper text under the opacity and "Read the screen" rows. Each
  // control
  // sends `update_settings` with the one field it changes and shows what the
  // next `qt:view` says; the UI keeps no copy of its own. Play mode lists the
  // values with no control.
  //
  // After Live 2 (owner): opacity runs from 0 (no background; text, icons,
  // the border and the edit accent stay opaque), scale is an Auto switch plus
  // a slider for a fixed factor (moving it turns Auto off), and the dock side
  // is gone (the window is dragged by its header in edit mode).
  //
  // After Live 3 (owner): both sliders apply while dragged (`../slider.ts`).
  // Each sends at most one `update_settings` per animation frame, the newest
  // value, and the release sends the final one. While a value is on its way
  // the slider shows the value the pointer set (`held`), not the older one
  // the next `qt:view` may still carry, so the thumb never steps back under
  // the pointer; the view's value takes over once it catches up. The scale
  // slider tracks the pointer itself: its value follows the pointer's travel
  // since the press in screen pixels, because each update re-zooms the page
  // under the pointer. The keyboard still steps it as a range.
  //
  // 0.1.1 (owner): the click-through switch is gone. It never was a setting:
  // play mode is click-through and edit mode takes clicks, and the edit
  // footer's hotkey returns to play mode.
  import { onDestroy } from 'svelte';
  import type { Send } from '../bridge';
  import { type Language, type Scale, type Theme, type View, SCALE_MAX, SCALE_MIN, SCALE_STEP } from '../ipc';
  import { THUMB_PX, frameSender, pressValue, screenScale, travelValue } from '../slider';
  import Icon from './Icon.svelte';
  import { useTranslation } from '../i18n';

  const t = useTranslation();

  let { view, send }: { view: View; send: Send } = $props();

  const s = $derived(view.settings);
  const edit = $derived(view.mode === 'edit');
  /** The factor the slider rests on while Auto is on, and where turning Auto off starts. */
  const AUTO_REST = 1;
  /** How long a released value is held when no view confirms it. */
  const HOLD_MS = 1000;
  const SCALE_RANGE = { min: SCALE_MIN, max: SCALE_MAX, step: SCALE_STEP };

  const percent = (v: number) => `${Math.round(v * 100)}%`;
  const factorText = (f: number) => `${Number(f.toFixed(2))}×`;
  const scaleText = (sc: Scale) => (sc === 'auto' ? t('Auto') : factorText(sc));

  // The value each slider shows: the pointer's while it is ahead of the view.
  let heldOpacity = $state<number | null>(null);
  let heldScale = $state<number | null>(null);
  const opacity = $derived(heldOpacity ?? s.opacity);
  const auto = $derived(s.scale === 'auto');
  const factor = $derived(heldScale ?? (s.scale === 'auto' ? AUTO_REST : s.scale));
  const opacityFill = $derived(percent(opacity));
  const scaleFill = $derived(percent((factor - SCALE_MIN) / (SCALE_MAX - SCALE_MIN)));

  const opacitySender = frameSender<number>((value) => send('update_settings', { patch: { opacity: value } }));
  const scaleSender = frameSender<number>((value) => send('update_settings', { patch: { scale: value } }));

  // A held value lets go when the view shows it, or `HOLD_MS` after the release.
  let opacityRelease: ReturnType<typeof setTimeout> | undefined;
  let scaleRelease: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    if (heldOpacity !== null && Math.abs(s.opacity - heldOpacity) < 1e-9) heldOpacity = null;
  });
  $effect(() => {
    if (heldScale !== null && s.scale !== 'auto' && Math.abs(s.scale - heldScale) < 1e-9) heldScale = null;
  });

  function moveOpacity(value: number): void {
    clearTimeout(opacityRelease);
    heldOpacity = value;
    opacitySender.push(value);
  }

  function releaseOpacity(value: number): void {
    heldOpacity = value;
    opacitySender.flush(value);
    clearTimeout(opacityRelease);
    opacityRelease = setTimeout(() => (heldOpacity = null), HOLD_MS);
  }

  function moveScale(value: number): void {
    clearTimeout(scaleRelease);
    heldScale = value;
    scaleSender.push(value);
  }

  function releaseScale(value?: number): void {
    if (value !== undefined) heldScale = value;
    scaleSender.flush(value);
    clearTimeout(scaleRelease);
    scaleRelease = setTimeout(() => (heldScale = null), HOLD_MS);
  }

  /** The scale drag in progress: where it started, in screen pixels, and the track's width then. */
  let drag: { pointer: number | undefined; startX: number; start: number; width: number } | null = null;

  function pressScale(e: PointerEvent & { currentTarget: HTMLInputElement }): void {
    if (e.button !== 0) return;
    // The range's own drag would map the pointer in CSS pixels, which the
    // zoom rescales: the slider tracks the pointer itself.
    e.preventDefault();
    const input = e.currentTarget;
    input.focus();
    const rect = input.getBoundingClientRect();
    const ratio = screenScale();
    const start = pressValue(factor, e.clientX, rect, SCALE_RANGE);
    drag = { pointer: e.pointerId, startX: e.clientX * ratio, start, width: (rect.width - THUMB_PX) * ratio };
    if (e.pointerId !== undefined) input.setPointerCapture?.(e.pointerId);
    // A press on the thumb sends nothing until it moves; one on the track jumps there.
    if (start !== factor) moveScale(start);
  }

  function dragScale(e: PointerEvent): void {
    if (!drag || e.pointerId !== drag.pointer) return;
    moveScale(travelValue(drag.start, e.clientX * screenScale() - drag.startX, drag.width, SCALE_RANGE));
  }

  function endScale(e: PointerEvent): void {
    if (!drag || e.pointerId !== drag.pointer) return;
    drag = null;
    releaseScale();
  }

  // Closing the frame mid-drag still delivers the last value moved to.
  onDestroy(() => {
    opacitySender.flush();
    scaleSender.flush();
    clearTimeout(opacityRelease);
    clearTimeout(scaleRelease);
  });
</script>

<div class="settings">
  <div class="frame-head">
    <h2 class="frame-title">{t('Settings')}</h2>
    {#if edit}
      <button type="button" class="icon-btn" aria-label={t('Close')} title={t('Close')} onclick={() => send('open_frame', { frame: null })}>
        <Icon id="ui-close" size="16px" />
      </button>
    {/if}
  </div>

  {#if edit}
    <label class="row theme-choice">
      <span class="label">{t('Theme')}</span>
      <select class="select" value={s.theme ?? 'exile'} onchange={(event) => send('update_settings', { patch: { theme: event.currentTarget.value as Theme } })}>
        <option value="exile">{t('Exile')}</option>
        <option value="claude">{t('Claude')}</option>
      </select>
    </label>
    <label class="row language-choice">
      <span class="label">{t('Language')}</span>
      <select
        class="select"
        data-language
        value={s.language ?? 'en'}
        onchange={(event) => send('update_settings', { patch: { language: event.currentTarget.value as Language } })}
      >
        <option value="en" lang="en">English</option>
        <option value="ru" lang="ru">Русский</option>
      </select>
    </label>
    <label class="row">
      <span class="label">{t('Background opacity')}</span>
      <input
        type="range"
        class="slider"
        min="0"
        max="1"
        step="0.05"
        value={opacity}
        aria-valuetext={percent(opacity)}
        style:--fill={opacityFill}
        oninput={(e) => moveOpacity(Number(e.currentTarget.value))}
        onchange={(e) => releaseOpacity(Number(e.currentTarget.value))}
      />
      <span class="value">{percent(opacity)}</span>
    </label>
    <p class="help">{t('Text, icons and the panel\'s border always stay fully opaque.')}</p>

    <label class="row">
      <span class="label">{t('Auto scale')}</span>
      <input
        type="checkbox"
        class="toggle"
        role="switch"
        checked={auto}
        onchange={() => {
          heldScale = null;
          send('update_settings', { patch: { scale: auto ? AUTO_REST : 'auto' } });
        }}
      />
    </label>
    <label class="row">
      <span class="label">{t('Scale')}</span>
      <input
        type="range"
        class="slider tracked"
        class:resting={auto}
        min={SCALE_MIN}
        max={SCALE_MAX}
        step={SCALE_STEP}
        value={factor}
        aria-valuetext={scaleText(heldScale ?? s.scale)}
        style:--fill={scaleFill}
        onpointerdown={pressScale}
        onpointermove={dragScale}
        onpointerup={endScale}
        onpointercancel={endScale}
        onlostpointercapture={endScale}
        onmousedown={(e) => e.preventDefault()}
        oninput={(e) => {
          if (!drag) moveScale(Number(e.currentTarget.value));
        }}
        onchange={(e) => {
          if (!drag) releaseScale(Number(e.currentTarget.value));
        }}
      />
      <span class="value">{scaleText(heldScale ?? s.scale)}</span>
    </label>
    <p class="help">{t('Moving the slider sets a fixed scale and turns Auto off.')}</p>
    <label class="row">
      <span class="label">{t('Show skipped quests')}</span>
      <input
        type="checkbox"
        class="toggle"
        role="switch"
        checked={s.show_skipped}
        onchange={() => send('update_settings', { patch: { show_skipped: !s.show_skipped } })}
      />
    </label>
    <label class="row">
      <span class="label">{t('Only worth-it quests')}</span>
      <input
        type="checkbox"
        class="toggle"
        role="switch"
        checked={s.only_worth_it}
        onchange={() => send('update_settings', { patch: { only_worth_it: !s.only_worth_it } })}
      />
    </label>
    <label class="row">
      <span class="label">{t('Read the screen')}</span>
      <input
        type="checkbox"
        class="toggle"
        role="switch"
        checked={s.screen_reading}
        onchange={() => send('update_settings', { patch: { screen_reading: !s.screen_reading } })}
      />
    </label>
    <p class="help">{t('Reads the game\'s window for boss bars and quest dialogue. Saves nothing it reads.')}</p>

    <div class="divider"></div>
    <label class="row">
      <span class="label">{t('Edit-mode hotkey')}</span>
      <input
        type="text"
        class="text-input hotkey"
        value={s.hotkey}
        spellcheck="false"
        onchange={(e) => send('update_settings', { patch: { hotkey: e.currentTarget.value.trim() } })}
      />
    </label>

    <div class="divider"></div>
    <label class="field">
      <span class="label">{t('Log file')}</span>
      <input
        type="text"
        class="text-input path-input"
        value={s.log_path ?? ''}
        title={s.log_path ?? undefined}
        placeholder={t('Client.txt path')}
        spellcheck="false"
        onchange={(e) => send('update_settings', { patch: { log_path: e.currentTarget.value.trim() || null } })}
      />
    </label>
    <p class="help">{t('Empty: found automatically, in the standalone folder and every Steam library. A change applies at once.')}</p>
  {:else}
    <dl class="values">
      <div class="row"><dt>{t('Theme')}</dt><dd>{t(s.theme === 'claude' ? 'Claude' : 'Exile')}</dd></div>
      <div class="row"><dt>{t('Language')}</dt><dd>{s.language === 'ru' ? 'Русский' : 'English'}</dd></div>
      <div class="row"><dt>{t('Background opacity')}</dt><dd>{percent(s.opacity)}</dd></div>
      <div class="row"><dt>{t('Scale')}</dt><dd>{scaleText(s.scale)}</dd></div>
      <div class="row"><dt>{t('Show skipped quests')}</dt><dd>{t(s.show_skipped ? 'On' : 'Off')}</dd></div>
      <div class="row"><dt>{t('Only worth-it quests')}</dt><dd>{t(s.only_worth_it ? 'On' : 'Off')}</dd></div>
      <div class="row"><dt>{t('Read the screen')}</dt><dd>{t(s.screen_reading ? 'On' : 'Off')}</dd></div>
      <div class="row"><dt>{t('Edit-mode hotkey')}</dt><dd><span class="keycap">{s.hotkey}</span></dd></div>
      <div class="field"><dt>{t('Log file')}</dt><dd class="path" title={s.log_path ?? undefined}>{s.log_path ?? t('found automatically')}</dd></div>
    </dl>
  {/if}
</div>

<style>
  .settings {
    display: flex;
    flex-direction: column;
  }

  .frame-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 40px;
    padding: 0 var(--space-section-gap) 0 var(--space-row-pad);
  }

  /* An `h2` for assistive technology; it looks like the span it replaced. */
  .frame-title {
    margin: 0;
    font-size: var(--size-title);
    font-weight: var(--font-weight-title);
    line-height: var(--line-title);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-row-pad);
    box-sizing: border-box;
    min-height: 40px;
    padding: 0 var(--space-row-pad);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: var(--space-section-gap) var(--space-row-pad) 0;
  }

  .label,
  dt {
    color: var(--color-text-primary);
    font-size: var(--size-label);
    font-weight: var(--font-weight-row);
    line-height: var(--line-caption);
  }

  .value {
    min-width: 32px;
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .help {
    margin: -6px 0 0;
    padding: 0 var(--space-row-pad) 6px;
    color: var(--color-text-muted);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
    letter-spacing: 0.2px;
  }

  /* Under a stacked field the help sits 4 px below the input, not on it. */
  .field + .help {
    margin-top: 4px;
  }

  /* A long path ends in an ellipsis; the whole path is in `title`. */
  .path-input {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .divider {
    height: var(--border-width);
    margin: var(--space-unit) 0;
    background: var(--color-panel-divider);
  }

  /* The scale slider tracks its own pointer: a touch drag must not turn into a pan. */
  .slider.tracked {
    touch-action: none;
  }

  /* Auto on: the slider rests at 1× and its thumb steps back, until moved. */
  .slider.resting::-webkit-slider-thumb {
    background: var(--color-text-muted);
  }

  .hotkey {
    width: 120px;
    height: var(--size-control);
    text-align: center;
  }

  .values {
    margin: 0;
  }

  dd {
    margin: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-label);
    line-height: var(--line-caption);
  }

  .path {
    overflow-wrap: anywhere;
  }
</style>
