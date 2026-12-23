// *Plan without an item* (`ui-design.md` § "Mode none" and § "Mode
// planning"): the picker with nothing grabbed, on a refused grab and folded
// away while planning; the panel of an item nobody holds, marked in words;
// and its two buttons, *Find a base on trade* the main one and *Start
// crafting* off with the app's reason. The views are the `craft-imaginary`
// fixtures, written by `ch-app`'s fixtures test.

import { afterEach, describe, expect, it } from 'vitest';
import type { View } from '../ipc';
import { type Rendered, button, choose, click, fixtureView, renderView, setValue, text } from '../test-support';

let mounted: Rendered[] = [];

async function render(view: View) {
  const r = await renderView(view);
  mounted.push(r);
  return r;
}

afterEach(() => {
  for (const r of mounted) r.destroy();
  mounted = [];
});

const texts = (root: Element, selector: string): string[] => [...root.querySelectorAll(selector)].map((el) => text(el));
/** The control a visible `<label for>` reading `name` names. */
function field<E extends HTMLElement>(root: Element, name: string): E {
  const label = [...root.querySelectorAll<HTMLLabelElement>('label[for]')].find((l) => text(l) === name);
  if (!label) throw new Error(`no label "${name}"`);
  return document.getElementById(label.htmlFor) as E;
}
/** The base type's radio. */
const baseRadio = (root: Element, name: string): HTMLInputElement =>
  [...root.querySelectorAll<HTMLInputElement>('.plan-base input[type="radio"]')].find((r) => r.value === name)!;
/** Lets a focus move that waits for a tick happen. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

/** `empty` with Rings chosen, as Rust answers the class alone. */
function classChosen(from = 'empty'): View {
  const view = fixtureView(from);
  const rings = fixtureView('craft-imaginary').craft.plan_base!;
  view.craft.plan_base = { ...rings, base: null };
  return view;
}

describe('plan without an item', () => {
  it('grabbing_stays_as_it_was_baseline', async () => {
    // What the picker is added to: the grab prompt, the refusal and a held
    // item's planning keep their words, their heading and their main action.
    const empty = await render(fixtureView('empty'));
    expect(text(empty.root.querySelector('.craft [data-mode-heading]'))).toBe('Last grabbed item');
    expect(text(empty.root.querySelector('.howto p'))).toBe('Nothing grabbed yet. To grab an item:');
    const refused = await render(fixtureView('craft-refused'));
    expect(text(refused.root.querySelector('.craft [data-mode-heading]'))).toBe("Can't plan this item");
    expect(refused.root.querySelector<HTMLDetailsElement>('details.grabbed-text')!.open).toBe(true);
    const held = await render(fixtureView('craft-planning'));
    const start = button(held.root, 'Start crafting')!;
    expect(start.disabled).toBe(false);
    expect(start.classList.contains('primary')).toBe(true);
    expect(text(held.root.querySelector('.start-bar'))).toBe('Start crafting');
    expect(held.root.querySelector('.item-panel .not-held')).toBeNull();
  });

  it('shows_with_nothing_grabbed_on_a_refused_grab_and_while_planning', async () => {
    for (const name of ['empty', 'craft-refused', 'grab-unknown-mark']) {
      const view = fixtureView(name);
      const { root, bridge } = await render(view);
      const section = root.querySelector('.plan-section')!;
      expect(text(section.querySelector('h2')), name).toBe('Plan without an item');
      // The mode's own heading still takes the focus, not this one.
      expect(root.querySelectorAll('[data-mode-heading]'), name).toHaveLength(1);
      expect(section.querySelector('[data-mode-heading]'), name).toBeNull();
      const cls = field<HTMLSelectElement>(section, 'Item class');
      expect([...cls.options].map((o) => o.textContent), name).toEqual(['Choose a class', ...view.craft.plan_base!.classes]);
      expect(cls.value, name).toBe('');
      // No class: nothing further to fill in, and the button says why.
      expect(section.querySelector('.base-type'), name).toBeNull();
      const plan = button(section, 'Plan this base')!;
      expect(plan.disabled, name).toBe(true);
      expect(plan.classList.contains('primary'), name).toBe(true);
      expect(text(section.querySelector('.act .why')), name).toBe('Choose an item class first.');
      click(plan);
      expect(bridge.calls, name).toEqual([]);
    }
    // On a refused grab it stands above the grabbed text, which can be long.
    const refused = (await render(fixtureView('craft-refused'))).root;
    const order = [...refused.querySelectorAll('.plan-section, .grabbed-text')].map((el) => el.classList[0]);
    expect(order).toEqual(['plan-section', 'grabbed-text']);

    // While planning, folded away under the item and before the targets.
    for (const [name, summary, help] of [
      ['craft-planning', 'Plan without an item', 'Planning a base replaces the item above. Targets that still fit are kept.'],
      ['craft-imaginary', 'Change the base or item level', 'Targets that still fit are kept.'],
    ]) {
      const { root } = await render(fixtureView(name));
      const fold = root.querySelector<HTMLDetailsElement>('.col.left > details.plan-fold')!;
      expect(fold.open, name).toBe(false);
      expect(text(fold.querySelector('summary')), name).toBe(summary);
      expect(text(fold.querySelector('.help')), name).toBe(help);
      expect(fold.previousElementSibling!.classList.contains('item-panel'), name).toBe(true);
      expect(fold.nextElementSibling!.classList.contains('targets'), name).toBe(true);
      expect(button(fold, 'Plan this base')!.classList.contains('primary'), name).toBe(false);
    }
    // While guiding there is none: `plan_base` is refused then.
    const guiding = fixtureView('craft-guiding');
    expect(guiding.craft.plan_base).toBeNull();
    const g = (await render(guiding)).root;
    expect(g.querySelector('.plan-base')).toBeNull();
    expect(text(g)).not.toContain('Plan without an item');
  });

  it('a_class_then_a_base_and_a_level_then_one_press_sends_one_command', async () => {
    const { root, bridge } = await render(fixtureView('empty'));
    const cls = field<HTMLSelectElement>(root, 'Item class');
    choose(cls, 'Rings');
    expect(bridge.calls).toEqual([{ name: 'plan_base', args: { class: 'Rings', base: null, level: 82 } }]);
    // The select shows the view's class until the next view says otherwise.
    expect(cls.value).toBe('');
    bridge.pushView(classChosen());
    expect(cls.value).toBe('Rings');
    bridge.calls.length = 0;

    const names = classChosen().craft.plan_base!.bases;
    expect(texts(root, '.plan-base .names-box .name')).toEqual(names);
    expect(root.querySelectorAll('.plan-base input[type="radio"]:checked')).toHaveLength(0);
    expect(text(root.querySelector('.act .why'))).toBe('Choose a base type first.');

    // Marking bases and typing a level sends nothing on the way.
    click(baseRadio(root, 'Amethyst Ring'));
    click(baseRadio(root, 'Sapphire Ring'));
    expect(baseRadio(root, 'Sapphire Ring').checked).toBe(true);
    expect(text(root.querySelector('.chosen-bases'))).toBe('Chosen: Sapphire Ring');
    const level = field<HTMLInputElement>(root, 'Item level');
    expect(level.value).toBe('82');
    expect(text(document.getElementById(level.getAttribute('aria-describedby')!))).toBe('From 1 to 100. At 82 every tier can roll.');
    setValue(level, '75');
    expect(bridge.calls).toEqual([]);

    // A view that changes none of it (a price read, a status) keeps both.
    const same = classChosen();
    same.status = { kind: 'info', text: 'Something else.' };
    bridge.pushView(same);
    expect(baseRadio(root, 'Sapphire Ring').checked).toBe(true);
    expect(level.value).toBe('75');

    const plan = button(root, 'Plan this base')!;
    expect(plan.disabled).toBe(false);
    expect(root.querySelector('.act .why')).toBeNull();
    click(plan);
    expect(bridge.calls).toEqual([{ name: 'plan_base', args: { class: 'Rings', base: 'Sapphire Ring', level: 75 } }]);

    // Rust's answer: planning, the focus on the planned item's title.
    bridge.pushView(fixtureView('craft-imaginary'));
    await settle();
    expect(document.activeElement).toBe(root.querySelector('.item-title'));
    expect(bridge.calls).toHaveLength(1);
  });

  it('an_empty_level_is_the_default_and_a_broken_one_is_not_sent', async () => {
    const { root, bridge } = await render(classChosen());
    click(baseRadio(root, 'Sapphire Ring'));
    const level = field<HTMLInputElement>(root, 'Item level');
    setValue(level, '');
    expect(level.placeholder).toBe('82');
    click(button(root, 'Plan this base'));
    expect(bridge.calls).toEqual([{ name: 'plan_base', args: { class: 'Rings', base: 'Sapphire Ring', level: null } }]);
    setValue(level, '2.5');
    expect(button(root, 'Plan this base')!.disabled).toBe(true);
    expect(text(root.querySelector('.act .why'))).toBe('The item level is a whole number.');
    // Out of range goes to Rust, which refuses it in words.
    setValue(level, '101');
    click(button(root, 'Plan this base'));
    expect(bridge.calls.at(-1)).toEqual({ name: 'plan_base', args: { class: 'Rings', base: 'Sapphire Ring', level: 101 } });
  });

  it('the_filter_narrows_the_base_list_and_sends_nothing', async () => {
    // A class can have over a hundred names (Body Armours here).
    const view = classChosen();
    const many = Array.from({ length: 120 }, (_, i) => `Plate ${i + 1}`);
    view.craft.plan_base = { ...view.craft.plan_base!, class: 'Body Armours', bases: [...many, 'Sacramental Robe'] };
    const { root, bridge } = await render(view);
    const shown = () => [...root.querySelectorAll<HTMLLIElement>('.names-box li')].filter((li) => !li.hidden).map((li) => text(li));
    expect(shown()).toHaveLength(121);
    click(baseRadio(root, 'Plate 7'));
    const filter = root.querySelector<HTMLInputElement>('.plan-base input[aria-label="Filter base types"]')!;
    setValue(filter, 'ROBE');
    expect(shown()).toEqual(['Sacramental Robe']);
    // The base chosen before is still named, though its row is filtered out.
    expect(text(root.querySelector('.chosen-bases'))).toBe('Chosen: Plate 7');
    setValue(filter, 'zzz');
    expect(shown()).toEqual([]);
    expect(text(root.querySelector('.no-match'))).toBe('No base type matches “zzz”.');
    expect(bridge.calls).toEqual([]);
    // Another class starts with its own list, unfiltered.
    bridge.pushView(classChosen());
    expect(root.querySelector<HTMLInputElement>('.plan-base input[aria-label="Filter base types"]')!.value).toBe('');
    expect(root.querySelector('.chosen-bases')).toBeNull();
  });

  it('an_imaginary_item_is_marked_in_words', async () => {
    for (const name of ['craft-imaginary', 'craft-imaginary-targets']) {
      const view = fixtureView(name);
      const imaginary = view.craft.planning!.imaginary!;
      const { root } = await render(view);
      const panel = root.querySelector('.item-panel')!;
      expect(text(panel.querySelector('.item-title')), name).toBe('Sapphire Ring');
      expect(text(panel.querySelector('.facts')), name).toBe('Normal · Sapphire Ring · Rings · item level 82');
      expect(text(panel.querySelector('.not-held .tag')), name).toBe('Planned base');
      expect(text(panel.querySelector('.not-held .note')), name).toBe(imaginary.routes_note);
      expect(panel.querySelector('.grabbed-text'), name).toBeNull();
    }
    // The picker holds what is planned, so the level alone can be changed.
    const { root, bridge } = await render(fixtureView('craft-imaginary-targets'));
    expect(baseRadio(root, 'Sapphire Ring').checked).toBe(true);
    setValue(field<HTMLInputElement>(root, 'Item level'), '60');
    click(button(root, 'Plan this base'));
    expect(bridge.calls).toEqual([{ name: 'plan_base', args: { class: 'Rings', base: 'Sapphire Ring', level: 60 } }]);
    // Its route shows as any other's.
    expect(root.querySelectorAll('ol.steps > li').length).toBeGreaterThan(0);
  });

  it('finding_a_base_is_the_main_action_and_starting_is_off_with_the_reason', async () => {
    for (const name of ['craft-imaginary', 'craft-imaginary-targets']) {
      const view = fixtureView(name);
      const { root, bridge } = await render(view);
      const bar = root.querySelector('.start-bar')!;
      expect(texts(bar, 'button'), name).toEqual(['Find a base on trade', 'Start crafting']);
      const [find, start] = [...bar.querySelectorAll('button')];
      expect(find.classList.contains('primary'), name).toBe(true);
      expect(start.classList.contains('primary'), name).toBe(false);
      expect(start.disabled, name).toBe(true);
      expect(text(bar.querySelector('.why')), name).toBe(view.craft.planning!.imaginary!.start_off);
      click(start);
      expect(bridge.calls, name).toEqual([]);
      click(find);
      expect(bridge.calls, name).toEqual([
        { name: 'set_trade_search', args: { search: { ...view.trade.selection, open: true } } },
      ]);
    }
  });

  it('closing_the_trade_panel_returns_the_focus_to_the_button_that_opened_it', async () => {
    const { root, bridge } = await render(fixtureView('craft-imaginary-targets'));
    click(root.querySelector('.start-bar button.primary'));
    bridge.pushView(fixtureView('trade-craft-start'));
    await settle();
    expect(document.activeElement).toBe(root.querySelector('.trade h2'));
    bridge.pushView(fixtureView('craft-imaginary-targets'));
    await settle();
    expect(document.activeElement).toBe(root.querySelector('.start-bar button.primary'));

    // Opened from the header, it goes back there.
    click(root.querySelector('header .find'));
    bridge.pushView(fixtureView('trade-craft-start'));
    await settle();
    bridge.pushView(fixtureView('craft-imaginary-targets'));
    await settle();
    expect(document.activeElement).toBe(root.querySelector('header .find'));
  });
});
