import { afterEach, expect, it } from 'vitest';
import { fakeBridge, fixtureView, renderApp, type Rendered } from './test-support';
import { viewProblems } from './ipc';

let rendered: Rendered | undefined;
afterEach(() => rendered?.destroy());

it('switches languages on the next view without remounting or touching other settings', async () => {
  const en = fixtureView('settings', 'edit');
  const bridge = fakeBridge(en);
  rendered = await renderApp(bridge);
  const { root } = rendered;
  const chooser = root.querySelector<HTMLSelectElement>('select[data-language]')!;
  expect(chooser.value).toBe('en');
  expect(root.textContent).toContain('Background opacity');
  chooser.value = 'ru';
  chooser.dispatchEvent(new Event('change', { bubbles: true }));
  expect(bridge.calls).toEqual([{ name: 'update_settings', args: { patch: { language: 'ru' } } }]);
  const ru = { ...en, settings: { ...en.settings, language: 'ru' as const } };
  expect(viewProblems(ru)).toEqual([]);
  expect(viewProblems({ ...en, settings: { ...en.settings, language: 'xx' } }).length).toBeGreaterThan(0);
  bridge.pushView(ru);
  expect(root.querySelector('select[data-language]')).toBe(chooser);
  expect(chooser.value).toBe('ru');
  expect(root.textContent).toContain('Непрозрачность фона');
  expect(root.textContent).toContain('Читать экран');
  expect(root.textContent).not.toContain('Background opacity');
  bridge.pushView(en);
  expect(root.textContent).toContain('Background opacity');
  expect(chooser.value).toBe('en');
});

it('translates the visible frames and keeps the original action commands', async () => {
  const ru = (name: string) => {
    const view = fixtureView(name, 'edit');
    view.settings.language = 'ru';
    return view;
  };
  const bridge = fakeBridge(ru('empty-no-log'));
  rendered = await renderApp(bridge);
  const { root } = rendered;
  expect(root.textContent).toContain('Журнал Client.txt не найден');
  expect(root.textContent).toContain('Открыть настройки');
  bridge.pushView(ru('character-picker'));
  expect(root.textContent).toContain('Персонажи');
  expect(root.querySelector('[aria-label="Закрыть"]')).toBeTruthy();
  bridge.pushView(ru('panel-campaign'));
  expect(root.textContent).toContain('Журнал заданий');
  expect(root.textContent).toContain('Сейчас');
  expect(root.querySelector('[aria-label="Настройки"]')).toBeTruthy();
  bridge.pushView(ru('quest-detail'));
  expect(root.textContent).toContain('Этапы');
  expect(root.textContent).toContain('Открыть в PoE2DB');
  expect(root.textContent).toContain('Сбросить');
  const source = root.querySelector<HTMLButtonElement>('button.link')!;
  source.click();
  expect(bridge.calls).toEqual([{ name: 'open_source', args: { questId: ru('quest-detail').detail!.row.id } }]);
});

it('shows the in-game objective and count, opens its detail only in edit mode and clears the special list', async () => {
  const view = fixtureView('panel-next-up', 'play');
  view.settings.language = 'ru';
  view.settings.screen_reading = true;
  view.game_goals = true;
  const goal = {
    ...view.next_up[0],
    id: 'a-call-to-arms-act-2',
    name: 'Призыв к оружию',
    current_step: 'Припасы · 125/125',
    current_tip: 'Поговорите с Варриком, чтобы отправиться к Укреплённым воротам.',
  };
  view.next_up = [goal];
  expect(viewProblems(view)).toEqual([]);
  expect(viewProblems({ ...view, game_goals: 1 }).length).toBeGreaterThan(0);
  const bridge = fakeBridge(view);
  rendered = await renderApp(bridge);
  const { root } = rendered;
  const button = () => root.querySelector<HTMLButtonElement>('.live-goal')!;
  expect(root.querySelector('.journal-label')!.textContent).toContain('Цели из игры');
  expect(button().textContent).toContain('125/125');
  expect(button().textContent).toContain('Укреплённым воротам');
  expect(button().disabled).toBe(true);
  button().click();
  expect(bridge.calls).toEqual([]);
  bridge.pushView({ ...view, mode: 'edit' });
  button().click();
  expect(bridge.calls).toEqual([{ name: 'open_detail', args: { questId: goal.id } }]);
  bridge.pushView(fixtureView('panel-next-up', 'play'));
  expect(root.querySelector('.game-goals')).toBeNull();
});

it.each(['exile', 'claude'] as const)('translates every Next up group in the %s theme', async (theme) => {
  const view = fixtureView('panel-next-up', 'play');
  view.settings.theme = theme;
  view.settings.language = 'ru';
  view.next_up = (['yes', 'optional', 'no'] as const).map((worth) => ({
    ...view.next_up[0],
    id: 'group-' + worth,
    worth,
  }));
  const bridge = fakeBridge(view);
  rendered = await renderApp(bridge);
  const { root } = rendered;
  const headings = () => Array.from(root.querySelectorAll('.group-label'), (el) => el.textContent?.trim());
  expect(headings()).toEqual(['Важные', 'Дополнительные', 'Низкий приоритет']);
  bridge.pushView({ ...view, settings: { ...view.settings, language: 'en' } });
  expect(headings()).toEqual(['Worth it', 'Optional', 'Not worth it']);
});
