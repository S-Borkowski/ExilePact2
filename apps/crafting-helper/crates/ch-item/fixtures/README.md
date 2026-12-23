# ch-item fixtures

Every file under `constructed/` is **constructed, not copied from the game**:
it was written by hand for the parser's tests, in the item-text layout measured
from real copied waystones (waystone roller Live 1, 2026-10-28;
`docs/RUNTIME_DATA_MODELS.md` § "Item search box (stash and vendor)") plus the
guessed shapes listed below. The item names, affix names, tiers and values are
invented. A constructed fixture's expectations come from the same hand as the
parser, so it proves the parser is consistent with these shapes, not that the
shapes are true. Texts the owner copies in the game go to `real/` instead
(`real/README.md`).

## Constructed files

| File | Covers |
|---|---|
| `gloves-rare-fractured-desecrated.txt` | Gloves, rare, quality (augmented), single-line requirements, one rune socket, an implicit by header, a rune line, a fractured prefix, a hybrid two-line prefix, a revealed desecrated suffix, an unrevealed desecrated suffix, family tags in headers |
| `gloves-rare-short-form.txt` | the same gloves in a short form: no headers, tiers or roll ranges (measured: plain `Ctrl+C` does **not** give this form, see below) |
| `boots-magic.txt` | Boots, magic, prefix and suffix affix names around the base type |
| `body-armours-rare-requirements-block.txt` | Body Armours, rare, the block form of requirements (`Requirements:` then `Level:` and `Str:`), two sockets, armour property |
| `body-armours-rare-revealed-desecrated.txt` | Body Armours, rare, single-line requirements, an implicit by header, a revealed desecrated Life prefix beside a plain Armour prefix, a plain suffix and a crafted suffix, family tags in headers (constructed from the owner's item, 2026-12-21) |
| `body-armours-rare-hybrid-evasion-life.txt` | Body Armours, rare, an unmet requirement, three sockets, an Evasion and Life hybrid prefix whose values also fit the two plain prefixes, a plain and a crafted suffix (constructed from the owner's item, 2026-12-22) |
| `body-armours-rare-veiled-prefix.txt` | The same item with an unrevealed desecrated prefix, `{ Prefix Modifier "Veiled" }` over `Desecrated Prefix`, as the game copied it (the owner's item, 2026-12-22) |
| `helmets-normal.txt` | Helmets, normal, no modifier at all (form undetermined) |
| `quivers-magic-enchant.txt` | Quivers, magic with a suffix only, an enchant with header and marker, a two-value implicit |
| `tower-shields-rare-corrupted.txt` | Tower Shields (new in patch 1.0), rare, `Corrupted` flag, an implicit with no number |
| `crest-shields-rare.txt` | Crest Shields (new in 1.0), rare, two defence properties |
| `targes-rare.txt` | Targes (new in 1.0), rare, two defence properties |
| `one-hand-swords-rare.txt` | One Hand Swords (new in 1.0), rare, a two-value line |
| `two-hand-swords-rare.txt` | Two Hand Swords (new in 1.0), rare, no implicit, two prefixes |
| `daggers-rare.txt` | Daggers (new in 1.0), rare, an implicit that is a sentence, two suffixes |
| `traps-rare.txt` | Traps (new in 1.0), rare, two implicits, a decimal value and range |
| `bucklers-magic.txt` | Bucklers, magic with a prefix only |
| `foci-rare-unidentified.txt` | Foci, unidentified rare: one name line, which is the base type |
| `wands-rare-crafted.txt` | Wands, rare, a crafted suffix by header and marker, a number inside an implicit |
| `one-hand-maces-rare-two-value.txt` | One Hand Maces, rare, weapon properties, a two-value line (`Adds 3(2-4) to 7(6-9)`) |
| `sceptres-rare.txt` | Sceptres, rare, three-entry requirements |
| `spears-magic.txt` | Spears, magic with a suffix only, weapon properties |
| `bows-rare-decimal.txt` | Bows, rare, decimal values and ranges |
| `staves-normal.txt` | Staves, normal with an implicit only |
| `two-hand-maces-rare-mirrored.txt` | Two Hand Maces, rare, `Mirrored` flag |
| `quarterstaves-rare.txt` | Quarterstaves, rare, a two-value elemental line |
| `crossbows-magic.txt` | Crossbows, magic, a decimal augmented property |
| `crossbows-rare-hybrid-physical.txt` | Crossbows, rare, a hybrid prefix (`#% increased Physical Damage` with Accuracy, two lines under one header) beside the plain `#% increased Physical Damage` prefix and a flat physical one: two modifiers of different families with the same line, three prefixes in all. The values sit in the tier ranges of `data/classes/crossbows.json`; the plain value plus the hybrid's (120%) lands in another plain tier, and the hybrid's Accuracy alone in a tier of the plain Accuracy prefix |
| `talismans-rare.txt` | Talismans, rare, three explicit modifiers |
| `jewels-rare.txt` | Jewels, rare, no requirements, a description section |
| `belts-rare-unscalable.txt` | Belts, rare, an implicit ending ` — Unscalable Value` |
| `amulets-rare-enchant.txt` | Amulets, rare, an enchant by marker alone (no header) |
| `rings-magic-unidentified.txt` | Rings, unidentified magic: the name line is the base type |

The seven files of the classes new in patch 1.0 are constructed like the
rest. Of these classes only a Two Hand Sword has been copied from the game
(`real/two-hand-swords-magic-*.txt`). Their base
names, affix names, tiers and ranges are poe2db's (`data/classes/`, fetched
2026-12-17), so that they also join the data; their properties, requirements
and rare names are invented, and their class strings are poe2db's plural
names.

## Shapes that are guesses

Measured from waystones (2026-10-28): `Item Class:`, `Rarity:`, the name
lines, `--------` separators, `Key: value` properties with ` (augmented)`,
`Item Level:`, explicit headers `{ Prefix Modifier "<name>" (Tier: N) }` and
`Suffix`, roll ranges written straight after the number (`12(10-14)%`),
` — Unscalable Value`, a line with no number, a description section and a
final `Corrupted`.

Measured from the owner's equipment pastes in `real/` (2026-10-28):

- the class strings `Gloves`, `Boots`, `Rings`, `Crossbows` and `Jewels`;
- `Requires: Level 80, 101 Int` on one line, and an entry the character
  does not meet written `108 (unmet) Dex`;
- `Sockets: S ` (with a trailing space), and a rune line ending `(rune)` in
  its own section;
- family tags after ` — ` inside a header, and a header with none;
- `{ Implicit Modifier }`, with or without tags, no name and no tier, in its
  own section; the line under it carries **no** `(implicit)` marker;
- the header word `Desecrated` before `Prefix` or `Suffix` for a revealed
  desecrated modifier; the line under it carries **no** `(desecrated)`
  marker;
- `{ Corruption Enhancement — tags }`, a header with no `Modifier` word, in
  its own section;
- a two-line modifier under one header, a two-value `Adds … to …` line, and
  a decimal roll range `3.33(3.11-3.8)`;
- a property value ending in a damage-type word, `Fire Damage: 59-104 (fire)`
  (kept in the value text);
- plain `Ctrl+C` gives the same advanced text as `Ctrl+Alt+C` (one item).

Measured from the owner's amulet, copied before and after forging
(2026-12-22, `real/amulets-magic-bloodmark-advanced.txt` and
`real/amulets-magic-bloodforged-advanced.txt`): a Bloodmark is a suffix header
with an empty name, `""`, over a line naming the vial that ends
` — Unscalable Value`, and is read as a Bloodmark; the forged one is a named
`Fractured Suffix Modifier` and is not. The other vials (Komaki, Eldra,
Sevira) have not been copied; they are read by the same form, with any name.
A mark placed on a desecrated or a crafted suffix keeps nothing of what it
replaced, so its header is the same plain one (the owner, 2026-12-22, from
play; no copy of such an item is kept). The tests pin that a header with
`Desecrated` or `Crafted` is no Bloodmark and is noted.

Measured from the owner's Magic Two Hand Sword, copied three times
(2026-12-22, `real/two-hand-swords-magic-*.txt`): an Upgrading Forgemark on a
suffix, then a Forgemark of the bare wording on the prefix beside it, then both
forged. That the bare wording is the plain grade's is inferred, not measured:
which currency was used was not said, and the sword's item level, 24, is below
the minimums of a Greater (35) and a Perfect one (50), under which, by our
reading of poe2db, their currencies cannot be used. A Forgemark is an
empty-named header over `Forgemark` or `Upgrading Forgemark`
and ` — Unscalable Value`. The same texts mark a requirement entry
`50 (augmented) Str`. Assumed, not measured: a Greater and a Perfect one
read `Greater Forgemark` and `Perfect Forgemark` in the same form; no fixture
holds one, and the tests build them by hand. Any other text under an
empty-named header is an unknown mark: kept as copied and noted, never guessed.

Corrected after the real pastes: every `{ Implicit Modifier }` line in the
advanced constructed files had an `(implicit)` marker, and the revealed
desecrated suffix in `gloves-rare-fractured-desecrated.txt` a
`(desecrated)` marker. The real texts show neither, so both were removed;
the kind and the flag now come from the header alone, as in the game.

Still guessed, because no real text has shown them yet:

- the class strings of the other classes (`Body Armours`, `Foci` and the
  rest), six of the seven of patch 1.0 included (`Tower Shields`, `Crest
  Shields`, `Targes`, `One Hand Swords`, `Daggers`, `Traps`; `Two Hand Swords`
  is measured). Each is one string in `src/model.rs` (`ItemClass::as_str`), so
  a real copy that differs changes one line;
- the `Requirements:` block form;
- the line markers `(implicit)`, `(enchant)`, `(fractured)`,
  `(desecrated)`, `(crafted)` anywhere (the short form uses them);
- the header kind `Enchant Modifier`, and the header word `Unrevealed`
  (`Fractured` and `Crafted` are measured since 2026-12-22, and the line
  under them carries no marker; the constructed files still have one);
- another form of an unrevealed desecrated modifier than the measured
  `"Veiled"` header over `Desecrated Prefix` (here a header
  `{ Unrevealed Desecrated Suffix Modifier }` and the line
  `Unrevealed Desecrated Modifier`);
- a hybrid modifier beside a plain one that shares its line
  (`crossbows-rare-hybrid-physical.txt`): the advanced copy here keeps the
  two under their own headers, each line with its own value and range, and
  that is a guess; no real copy of such an item has been seen. What the
  plain tooltip shows (one summed `#% increased Physical Damage` line, as
  the `ch-watch` matcher test assumes) is not measured either;
- the flag lines `Mirrored` and `Unidentified`;
- negative roll ranges, and the order of an implicit and a rune section on
  one item;
- the short form as a whole: plain `Ctrl+C` does not give it, and which
  copy, if any, does is not established. `gloves-rare-short-form.txt` keeps
  the parser able to read one.
