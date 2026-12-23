# ch-item

The crafting helper's item text parser. A standalone, std-only Rust library
(`ch_item`) that turns the text Path of Exile 2 puts on the clipboard for an
item into a typed item model. It reads text it is given and nothing else: no
clipboard, hotkey, Windows API or game input (the app shell, M3, grabs the
text; the blueprint engine, M4, consumes the model).

## The two copy forms

- **The advanced form** is the primary input. Above each modifier it puts a
  header, `{ Prefix Modifier "Hale" (Tier: 4) — Life }`, and after each
  number the roll range, `+62(60-69)`. The parser takes the kind, affix
  name, tier, family tags and roll ranges from it. **Both `Ctrl+Alt+C` and
  plain `Ctrl+C` give it**: the owner copied one rare gloves both ways on
  2026-10-28 and the two texts were identical
  (`fixtures/real/gloves-rare-rune-desecrated-*.txt`).
- **The short form** shows the modifier lines alone. No copy has been seen
  to give it; the parser reads it anyway, in case one does. There is no
  prefix/suffix, affix name, tier or range in it, each line becomes its own
  modifier (grouping a hybrid modifier's lines needs the mod data), and a
  magic item's base type stays unknown (its affix names cannot be told from
  its base without the base list).

`Item::form` says which one a text was: `Advanced` (a header or a roll range
seen), `Short` (modifier lines, neither of those) or `Undetermined` (no
modifier line at all, such as a plain normal item).

## The model in brief

`ch_item::parse(text)` returns an `Item`, or `ParseError::NotItemText` when
the first non-blank line is not `Item Class: …`. The item holds:

- the item class (an enum of the 28 equipment classes in scope, or
  `Other(text)`; `Shields`, which patch 1.0 split into Tower Shields, Crest
  Shields and Targes, is `Other` now), rarity, the rare's name, the base type and the raw name
  lines;
- item level, quality (with its augmented flag), requirements (level and
  each attribute, which of them the text marks `(unmet)` or
  `(augmented)`, anything else kept as text), sockets (text and count),
  properties in order (`name`, value text, augmented) and description lines;
- every modifier in text order: kind (`Prefix`, `Suffix`, `Implicit`, `Rune`,
  `Enchant`, `Corruption` for a `{ Corruption Enhancement }` header,
  `Unknown`), affix name, tier, family tags, the flags
  fractured, desecrated, unrevealed and crafted, and its lines. Each line
  keeps its text, a template with every value replaced by `#` (markers and
  ` — Unscalable Value` removed, a leading `+` kept), its values with their
  roll ranges, the unscalable flag and its markers (`(implicit)`, `(rune)`,
  `(enchant)`, `(fractured)`, `(desecrated)`, `(crafted)`);
- for a mark not yet forged (below, § "Bloodmarks and Forgemarks"), one of
  `Modifier::bloodmark`, the vial's name from its line;
  `Modifier::forgemark`, the grade (`Forgemark::Plain`, `Greater`, `Perfect`
  or `Upgrading`); and `Modifier::unknown_mark`, the text of a mark in a
  wording the parser does not know;
- the item flags corrupted, mirrored and unidentified, and queries for M4:
  `has_fractured`, `has_desecrated`, `has_unrevealed`, `has_bench_mark`,
  `unknown_marks`, `prefix_count`, `suffix_count`.

## Bloodmarks and Forgemarks

A modifier is read as a Bloodmark only in the one form the game was seen to
copy (the owner's amulet, 2026-12-22): a suffix whose header quotes an empty
name, `""`, with no other flag, over one line with no value that reads
`Bloodmarked by`, the vial's name and ` — Unscalable Value`, with no part of
the header or the line left unread. Any vial's name is taken; only Rithva's
has been seen.

A modifier is read as a Forgemark in the same form on either side, a prefix or
a suffix, when the words before ` — Unscalable Value` are exactly one of these.
The side is the modifier's `kind`; the line names no currency.

| Words | Grade | Known as |
|---|---|---|
| `Forgemark` | plain | the copy is measured (the owner's sword, 2026-12-22, a prefix); that it is the plain grade's is inferred, since which currency was used was not said: the sword is item level 24, and by our reading of poe2db's minimums a Greater one cannot be put on an item below item level 35, nor a Perfect one below 50 |
| `Upgrading Forgemark` | Upgrading | measured (the same sword, a suffix); the text does not say which modifier it stands for |
| `Greater Forgemark` | Greater | assumed, not measured (the owner's decision, 2026-12-22) |
| `Perfect Forgemark` | Perfect | assumed, not measured (the same) |

**Any other modifier whose header quotes an empty name is an unknown mark**,
never a guessed one: a wording not in the table, a Bloodmark on a prefix, a
second line, a flag in the header, or a part left unread. An unknown mark keeps
its line as copied (`Modifier::unknown_mark`; the header when no line is under
it), `Item::unknown_marks` lists them, and a partial note on the header says
`empty affix name, not a known mark`. A recognised mark leaves no note. A
modifier whose header quotes a name, or no name at all, is an ordinary one
whatever its line says.

So a Greater or Perfect Forgemark that copies in words not in the table ends as
an unknown mark. One case this crate does not catch: a higher grade that copied
as the bare `Forgemark` would be read as plain, a wrong grade with no note. The
sword shows only that one mark, inferred to be a plain one, copies bare; it does
not show that the other two grades do not. The crate knows no currency, so it
says `Plain` at every item level. `ch-engine` (`unknown_grade`) takes a bare one
above item level 64, on any class but Jewels, to be of an unknown grade, because
the plain grade's currency does not work there. At item level 64 or below, or on
a Jewel, the case stays uncaught.

The rest of a mark (side, tier, lines) is read as for any other modifier, and
`Item::has_bench_mark` says whether the item holds one of the three kinds.
Forged, a mark is an ordinary fractured modifier with its own name, and no
mark.

A mark placed on a desecrated or a crafted suffix, the kind the helper marks,
has the same plain header: the mark replaces the modifier whole and keeps
nothing of what it was (the owner, 2026-12-22, from play; no copy of such an
item is kept). An empty-named header that does say `Desecrated` or `Crafted` is
therefore no known mark but an unknown one. A Forgemark on a Rare item, or on a
desecrated or crafted modifier, has not been copied; it is read by the same
form.

## Nothing is dropped: unparsed lines

Every non-blank, non-separator input line is either consumed into the model
or listed in `item.report.unparsed` with its line index, section index, text
and a short reason, exactly once. A line consumed only in part (an unknown
header word, an unknown trailing `(word)`, a `(` after a number that is not a
roll range, a header and line marker that disagree, an empty affix name on
what is no known mark) is listed in
`item.report.partial` with the part not understood. Every consumed element
keeps its input line index (`ch_item::split_lines` numbers the lines, the
same for CRLF and LF), and `Item::consumed_lines` collects them, which is how
`tests/accounting.rs` checks the rule over every fixture.

## Fixtures and which shapes are still guesses

- `fixtures/constructed/` holds item texts written by hand, one or more per
  item class, in the layout measured from real copied waystones plus guessed
  equipment shapes. They prove the parser is consistent, not that the
  shapes are right. `fixtures/README.md` lists each file and the guesses.
- `fixtures/real/` holds only texts the owner copied in the game, byte for
  byte, each recorded in `fixtures/real/README.md`. Every one must parse
  with no unparsed line.

Measured from copied waystones: the class/rarity/name block, `--------`
sections, `Key: value` properties with ` (augmented)`, `Item Level:`, the
`Prefix`/`Suffix` header with affix name and tier, roll ranges,
` — Unscalable Value`, the description and `Corrupted`.

Measured from the owner's six equipment pastes in `fixtures/real/`
(2026-10-28): the class strings `Gloves`, `Boots`, `Rings`, `Crossbows` and
`Jewels`; `Requires: Level 80, 101 Int` and its `108 (unmet) Dex` entry;
`Sockets: S `; a `(rune)` line in its own section; family tags after ` — `;
`{ Implicit Modifier }` (with or without tags) and the header word
`Desecrated`, neither with a marker on the line under it;
`{ Corruption Enhancement — tags }`; a hybrid two-line modifier, a two-value
line and a decimal range; and that plain `Ctrl+C` gives the advanced form.
Every one of the six parses with no unparsed and no partly understood line.

Measured from a later paste of the owner's (2026-12-22): an unrevealed
desecrated prefix is copied as `{ Prefix Modifier "Veiled" }` over the line
`Desecrated Prefix`, and `Crafted` is a header word. `Desecrated Suffix` is
read the same way. From two more the same day (`fixtures/real/`): a
Bloodmark is `{ Suffix Modifier "" (Tier: 1) }` over `Bloodmarked by Rithva`,
its empty name read as no name; a forged one has the header word `Fractured`
and the item a last line `Fractured Item`. And from three of one Magic Two
Hand Sword, the same day: the plain and the Upgrading Forgemark's copy (§
"Bloodmarks and Forgemarks"), the class string `Two Hand Swords`, the
requirement entry `50 (augmented) Str` (why it is marked is not established),
and that one forge turns both marks into fractured modifiers.

Assumed, not measured: the wording of a Greater and a Perfect Forgemark (the
same section).

Still guesses: the other class strings, the `Requirements:` block, the line
markers other than `(rune)`, the `Enchant` header kind, the header word
`Unrevealed`, the line `Unrevealed Desecrated Modifier`,
`Mirrored` and `Unidentified`, negative ranges, and the short form
as a whole. All of these live in one table, `src/vocab.rs`, so a correction
from a real paste changes one place; `fixtures/README.md` lists them.

## Commands

```
cargo test --manifest-path apps/crafting-helper/crates/ch-item/Cargo.toml
cargo clippy --manifest-path apps/crafting-helper/crates/ch-item/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path apps/crafting-helper/crates/ch-item/Cargo.toml --example parse -- apps/crafting-helper/crates/ch-item/fixtures/constructed/gloves-rare-fractured-desecrated.txt
```

The `parse` example prints the model, then every unparsed or partly
understood line, and last `unparsed lines: <n>`; it exits non-zero only when
the file cannot be read or is not item text.

The crate declares no `[workspace]` and no dependency, so it builds on its
own and, unchanged, as a member of the crafting helper's Cargo workspace.
