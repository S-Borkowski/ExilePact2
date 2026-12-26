// Each WebView owns its language through the latest shell snapshot. Reading
// the getter inside t() makes markup and $derived values track live changes.
import { getContext, setContext } from 'svelte';
import type { Language } from './ipc';
import { messages, translateStatus } from './locales/ru';

type Fields = Record<string, string | number>;
type ReadLanguage = () => Language;
const languageKey = Symbol('quest-tracker-language');

export function provideLanguage(read: ReadLanguage): void {
  setContext(languageKey, read);
}

export function useTranslation() {
  const read = getContext<ReadLanguage | undefined>(languageKey);
  return (key: string, fields?: Fields): string => {
    let text = key;
    if (read?.() === 'ru') {
      text = Object.prototype.hasOwnProperty.call(messages, key) ? messages[key] : translateStatus(key);
    }
    return fields
      ? text.replace(/\{(\w+)\}/g, (token, name) => fields[name] == null ? token : String(fields[name]))
      : text;
  };
}
