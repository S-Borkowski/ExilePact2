// The craft window's own words for the view's enums (`ui-design.md` §
// "UI-owned copy"): the guide's status, an outcome and where it came from,
// each said as a word so none is told by colour alone. The overlay uses the
// same words. Then how a cost amount names its orb, which the route's Cost
// line and the better route's columns share.
import type { CostAmountView, GuideStatus, OutcomeSource, OutcomeWord } from '../ipc';

export const STATUS_LABELS: Record<GuideStatus, string> = {
  active: 'Crafting',
  stuck: 'Stuck',
  replan: 'Replan',
  done: 'Done',
};

export const OUTCOME_LABELS: Record<OutcomeWord, string> = {
  hit: 'Hit',
  miss: 'Miss',
  unexpected: 'Unexpected',
};

export const SOURCE_LABELS: Record<OutcomeSource, string> = {
  grab: 'from a grab',
  screen: 'from the screen',
};

/** An amount's orb, as Rust's cost line writes it: singular for exactly `1`. */
export const unitWords = (a: CostAmountView): string => (a.amount === '1' ? a.unit.replace(/s$/, '') : a.unit);
/** The orb's first word, what a narrow total shows (`Exalted`, `Chaos`, `Divine`). */
export const firstWord = (a: CostAmountView): string => unitWords(a).split(' ')[0];
/** The rest of the orb's name with its leading space, kept in the text for a screen reader. */
export const restWords = (a: CostAmountView): string => unitWords(a).slice(firstWord(a).length);
