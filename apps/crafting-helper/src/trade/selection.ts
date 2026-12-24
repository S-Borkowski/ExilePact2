// The trade panel's selection as `set_trade_search` takes it, for the
// buttons that open and close the panel and for the panel's own controls.
import type { TradeSelection } from '../ipc';

/** The view's selection as plain objects, whole, ready to send with a field changed. */
export function plainSelection(sel: TradeSelection): TradeSelection {
  return {
    open: sel.open,
    class: sel.class,
    bases: [...sel.bases],
    any_base: sel.any_base,
    item_level: sel.item_level,
    picks: sel.picks.map((p) => ({ mod_id: p.mod_id, floor: p.floor })),
    both_slots: sel.both_slots,
    search_for: sel.search_for,
    strength: sel.strength,
  };
}
