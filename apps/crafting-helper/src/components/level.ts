// An item level as a number field holds it, for the trade panel's minimum
// and for *Plan without an item*. Rust decides which levels it takes (1 to
// 100) and says why it refuses another; the page only tells a whole number
// from what cannot be sent as one.

/** A field's text as a level to send: empty is none, `undefined` is not a whole number. */
export function parseLevel(raw: string): number | null | undefined {
  const text = raw.trim();
  if (text === '') return null;
  const level = Number(text);
  return Number.isInteger(level) && level >= 0 && level <= 0xffff_ffff ? level : undefined;
}
