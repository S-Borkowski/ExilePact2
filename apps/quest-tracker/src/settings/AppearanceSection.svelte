<script lang="ts">
  import type { Language, Theme } from '../ipc';
  import type { SectionProps } from './sections';
  import { useTranslation } from '../i18n';

  const t = useTranslation();
  let { view, send }: SectionProps = $props();
</script>

<label class="theme-row">
  <span>{t('Theme')}</span>
  <select class="select" value={view.theme ?? 'exile'} onchange={(event) => send('update_settings', { patch: { theme: event.currentTarget.value as Theme } })}>
    <option value="exile">{t('Exile')}</option>
    <option value="claude">{t('Claude')}</option>
  </select>
</label>
<label class="theme-row language-choice">
  <span>{t('Language')}</span>
  <select
    class="select"
    data-language
    value={view.language ?? 'en'}
    onchange={(event) => send('update_settings', { patch: { language: event.currentTarget.value as Language } })}
  >
    <option value="en" lang="en">English</option>
    <option value="ru" lang="ru">Русский</option>
  </select>
</label>

<style>
  .theme-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; padding-bottom: 8px; }
</style>
