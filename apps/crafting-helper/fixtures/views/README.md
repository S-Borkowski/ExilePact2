# Serialised main window views

One file per state the main window and the overlay render, each a `View`
exactly as `ch-app` serialises it and the shell sends it as `ch:view`:

- `empty`: a first start, nothing grabbed (craft mode none).
- `grabbed-item`: the hotkey grabbed an item's text (invented for the
  tests, not copied from the game). It has no modifier headers, so the
  craft part is refused with that reason.
- `grab-refused`: a later hotkey press found an empty clipboard; the last
  grab is kept and the status says why.
- `grabbed-not-item`: a paste of text that does not look like an item; it
  is shown, with an error status, and the craft part is refused.
- `hotkey-taken`: another program holds Ctrl+Alt+X at the start.

The craft window's states use the whittled ring of `ch-engine`'s tests
(`crates/ch-engine/tests/items/gear/rings-resist-whittle/`, constructed
item texts), with fire, cold and lightning resistance at T3 or better as
the targets and the whittling route chosen:

- `craft-prefilled`: planning right after the grab of the ring's start,
  before any target is changed: the item's own two modifiers (mana and
  strength, each at T5) ticked as targets and met, and the route the
  engine previews for them.
- `craft-planning`: planning, the route previewed: the orbs' odds and the
  reveal's estimate known, each naming poe2db's pre-1.0 weights and Craft
  of Exile 2's for the five ring suffix tiers poe2db shows only its
  placeholder for and the 31 ring tiers the game's patch 1.0.1 changed (`36
  of 178 tier weights from Craft of Exile 2 read 2026-12-24`), and the desecration's `odds unknown: …`, pointing at the
  reveal. This is the view the pages' tests read `odds unknown` from:
  since the looked-up weights, no other route step of these views is
  unknown but a desecration's. Each step line
  carries the target modifiers a hit of it may place (`targets`) and
  an instruction composed from its data (the currency, its omens, the side
  and those modifiers); the route carries no blueprint notes. The
  whittle's desecration names Omen of Dextral Necromancy (all three
  targets are suffixes; 0.2.0). The preview's `routes` lists every
  applicable route with its `number` in the engine's order, and the
  whittling route chosen is `route_number` 2, where it stands, not first;
  `other_routes` is the same list without it, numbered the same.
- `craft-fallback`: as planning, with the Omen of Whittling blocked for
  this craft, so the whittle step falls back to a Perfect Exalted Orb and
  says why.
- `craft-no-route`: as planning, with Chaos Orbs and Orbs of Annulment
  blocked for this craft: no route (the state-ordered routes, which clean
  the suffix side with an annulment, included), one rejection per
  blueprint.
- `craft-refused`: the ring, corrupted: the engine's refusal in words.
- `craft-guiding`: the route started and one hit taken: on the whittle
  step, with its branch lines and one history entry.
- `craft-miss`: the first Chaos Orb rolled fire resistance below its
  floor: a miss, the same step on its second try.
- `craft-replan`: one Chaos Orb brought two targets at once: unexpected,
  plan again.
- `craft-done`: the hit path to the end: four hits, done.

Each history summary carries no outcome word (the pages show the result's
own beside it); the status line leads with it (`Miss: no target gained or
lost.`). No status line names the blueprint (`Route chosen.`, `Craft
started.`). The branch lines name the next step by its composed
instruction, never the blueprint's text.

Four craft states use the owner's 2P/1S belt (`crates/ch-app/tests/items/`,
constructed), with maximum Life T2, maximum Mana T2, Armour T2 (missing)
and Fire Resistance T3 as the targets and the state-ordered `close-a-side`
chosen:

- `craft-side-full`: planning on the belt right after those targets are
  set: Life and Mana on it and Armour chosen fill its three prefixes, so
  every other prefix choice (the desecrated ones included) carries
  `disabled`, `Prefixes full: 2 on the item + 1 chosen = 3 of 3`, the
  row's tooltip; the three chosen prefixes and every suffix choice carry
  `null`. `craft-close-side` and `craft-last-desecration` have the same
  choices. The ring's planning
  views (`craft-planning`, `craft-fallback`, `craft-no-route`) choose three
  suffixes, so their other suffix choices carry `Suffixes full: 0 on the
  item + 3 chosen = 3 of 3`; in `craft-prefilled` no side is full and every
  `disabled` is `null`. Its route is the one the engine previews first,
  not `close-a-side`: since 0.2.0 `fractured-essence-swap` plans on the
  belt too (its desecration and reveal; no swap, the belt has no
  fractured modifier) and takes route number 1, so in
  `craft-last-desecration` `close-a-side` is `route_number` 2.

- `craft-close-side`: planning on the belt with Omen of Sinistral
  Necromancy blocked for the craft (its `blocked` list), so the last
  prefix is slammed rather than desecrated: the route closes the finished
  suffix side first, `Exalted Orb with Omen of Greater Exaltation and Omen
  of Dextral Exaltation, for any modifier` (a fill step's instruction,
  composed from its data; since 0.3.0 an exalt or a bone step names no
  side, which its omen or the free slots already decide), then slams the
  one open prefix side with a Perfect Exalted Orb and no side omen,
  `Perfect Exalted Orb for +# to Armour`. No step offers an Exalted
  Orb that could land on the prefix side's reserved slot. Both steps were
  taken in place of the last target's desecration, so each carries a
  Fallback line, `<its currency, with its omens> instead of a desecration:
  Omen of Sinistral Necromancy blocked`. The route's source line carries
  no web address.
- `craft-last-desecration`: the same planning with nothing blocked:
  Armour is the last target missing on a rare with no desecrated
  modifier, so the route desecrates for it (issue #32): `Use Omen of
  Sinistral Necromancy, then apply the Preserved Collarbone; the
  desecrated modifier will be a prefix, for +# to Armour` (the wording
  since 0.2.0), then the reveal with Omen of Abyssal Echoes, neither with
  a Fallback line. The desecration's odds are `odds unknown: …`, its
  reason pointing at the reveal; the reveal's are an estimate, which names
  Craft of Exile 2's weights for the belt prefix tiers poe2db shows only
  its placeholder for.
- `craft-miss-clean`: the same craft started, the suffix side closed (a
  hit) and the slam on the prefix side missed (Flask Life Recovery): on
  `remove`, numbered as the craft's third step. Mana, a target, is the
  lowest modifier, so a whittle would take it: the engine takes the Orb of
  Annulment with Omen of Sinistral Annulment (the suffix side holds fire),
  naming the unwanted Flask Life Recovery and saying the orb takes one at
  random, with its odds and no fallback line (the engine passed the
  whittle over by its own rule). Both branch lines say the next step is
  picked from the item (no route's start fits the full belt, and a step
  missed). Since 1.0.5 its `last_resort_offer` stakes that modifier on the
  missing prefix instead: the removal may take a target.

Two craft states use the magic Heavy Belt of `ch-engine`'s relaxation
tests (`crates/ch-engine/tests/items/relax/belt-magic-life.txt`,
constructed: maximum Life T2, no suffix), with Fire, Cold and Lightning
Resistance as the targets:

- `craft-relaxation`: all three at T2: no route, and the preview's
  `relaxation` proposes lowering fire to T3, the tier Greater Essence of
  Insulation adds. The Regal Orbs are blocked for this craft: since 1.0.2 a
  Regal Orb finishes this belt.
- `craft-blocker`: the relaxation accepted (fire at T3) and
  `essence-desecrate-double-slam` chosen: the essence, the suffix
  desecration for cold, its reveal, then a Perfect Exalted Orb with Omen of
  Dextral Exaltation for lightning (`… for +#% to Lightning Resistance`, no
  side named). The reveal's line alone carries `blocker`: if cold is not
  offered, take `+# to Strength and Dexterity` or `+# to Strength and
  Intelligence`, which keep the ordinary `+# to Strength` out of the
  exalt's pool, and that exalt's chance of a target before and after.
  Every belt suffix has a real weight, so this view carries the known
  odds, and the reveal's estimate, the exalt's chance and the Blocker line
  all say the weights are poe2db's from before 1.0. The reveal's estimate
  also names the facts it rests on and the Echoes reroll (`~12% (an
  estimate: …, each a target 3.19% of the time (2000 of 62700 weight,
  pre-1.0 weights from poe2db fetched …); …; rests on the not-established
  reveal-exclusive-row, reveal-ordinary-exalt-weights, …)`); the exalt's
  chance is `~9.9% (2000 of 20150 weight, pre-1.0 weights from poe2db
  fetched …)`, and the Blocker line ends `from ~17% to ~20% (pre-1.0
  weights from poe2db fetched …)`.
  Every other step line of every view carries `blocker: null`.

One craft state uses the essence swap ring
(`crates/ch-app/tests/items/ring-essence-swap.txt`, constructed, copied
from `ch-engine`'s `tests/items/essence-swap/`): a rare Amethyst Ring at
item level 76 whose suffix side is full with a fractured Fire Resistance,
an unrevealed desecrated suffix and Dexterity, with maximum Mana T5,
Mana Regeneration Rate T2 and the desecrated Cold and Chaos Resistances
as the targets (0.2.0):

- `craft-essence-swap`: `fractured-essence-swap` chosen: the essence
  step's instruction names what Essence of Hysteria removes and what
  stays (`…; it removes the unrevealed desecrated suffix or +10(9-12) to
  Dexterity, one at random; +23(21-25)% to Fire Resistance is fractured
  and stays`), and its `survival` the unrevealed suffix's chance of
  surviving the swap (1 in 2), the reveal if it stays, and if it goes the
  annulment with Omen of Dextral Annulment, its chance of sparing the
  essence's modifier and the re-plan if it does not. Then the reveal of
  the desecrated target. Every other step line of every view carries
  `survival: null`.

Since 1.0.1 every preview carries the route's chance (`route.chance`), its
average uses (`route.uses`, null with the chance unknown), each select
option's short chance and whether it is recommended, the fractured notice
(set only in `craft-essence-swap`: `+23(21-25)% to Fire Resistance is
fractured and not a target: it holds a suffix slot for good. Your targets
still fit: 3 of the 3 suffixes.`) and the recommendation (null in the
views above), and each step line its
average tries, risk, note, reach and a split removal's outcomes (null or
empty above). A listed route's chance is `unknown: a listed route follows
its blueprint's transitions, …` and its options say `chance unknown`. Four
views show the Chaos reroll routes and a refused swap, on `ch-engine`'s
constructed items (`crates/ch-engine/tests/items/slots/` and
`conflicts/`):

- `craft-reroll-fractured`: the ring `reroll-fractured-start` (a fractured
  maximum Mana target) with maximum Mana T4 and Fire Resistance T4 on the
  Chaos reroll (`chaos-reroll`): two annulments, each naming the fractured
  Mana as staying, then the Perfect Chaos Orb with its average tries
  (`On average 24 tries.`); the route's chance (`certain that the craft
  finishes, misses and loops counted (weights from Craft of Exile 2 read
  …; pre-1.0 weights from poe2db fetched …)`) and its average uses. The
  four fluxes are blocked for this craft, so the route is the Chaos Orb
  loop (since 1.0.2 a flux would turn the Cold Resistance into the missing
  Fire one first).
- `craft-reroll-choice`: the belt `rare-no-target` (no fractured modifier)
  with Flask Mana Recovery T5, Armour T4 and maximum Life T4, on the
  annul-down route: both reroll routes in the select with their short
  chances, the fracture-first one `recommended`, the recommendation with
  both routes' numbers, and the third annulment's risk (`Takes a target 1
  in 2: #% increased Flask Mana Recovery rate. Route 5 keeps them.`). The
  Fracturing Orb's note is on the other route, which `tests/route_chance.rs`
  previews.
- `craft-reroll-split`: the ring `reroll-safe-swap` (a fractured Mana
  target, a lower Mana Regeneration Rate and a Lightning Resistance) with
  maximum Mana T4 and Mana Regeneration Rate T2 on the Chaos reroll: the
  annulment as step 1 and its two outcomes, `If 24(20-29)% increased Mana
  Regeneration Rate goes (1 in 2, ~50%):` with Essence of Hysteria as step
  2 and its reach (`Reached on ~50% of attempts.`), and `… stays (1 in 2,
  ~50%):` with the Perfect Chaos Orb as step 2 and its average tries.
- `craft-swap-refused`: the ring `ring-regen-t4` (a Mana Regeneration Rate
  T4, Essence of Hysteria's family) with maximum Mana T5, Cold Resistance
  T5 and Mana Regeneration Rate T2 on `fractured-essence-swap`: the
  essence step left out, the route's first step (the desecration, `odds
  unknown`) carrying the Fallback line `… instead of Essence of Hysteria:
  Essence of Hysteria is refused while 35(30-39)% increased Mana
  Regeneration Rate is on the item: they share a family. Remove that
  modifier first to use it. The refusal is a simulator reading (Craft of
  Exile 2), not measured in game.`; the route's chance unknown, as the
  engine says why.
- `craft-flexible` (since 1.0.2): the ring's start with its three
  resistances sent with no floor ("As high as possible"): each target's
  `floor` is `null`, its `best_tier` 2 and its `floor_in_force` 3, the
  tier the best usable essence adds, and the floor option's label reads
  `As high as possible (T2, T3 accepted)`.
- `craft-side-recovery` (since 1.0.2): `fractured-essence-swap` on
  `ch-engine`'s recovery ring: its suffixes a fractured Fire Resistance
  target, a revealed desecrated target and Dexterity, its prefixes three
  throwaways, Essence of Hysteria's Mana Regeneration Rate missing. The
  swap's removal may take the desecrated target, 1 in 2: the essence step
  carries its `risk`, and the route follows that miss (the side's
  annulment, then the bone), so its chance is known.
- `craft-essence-target` (since 1.0.2): `fractured-essence-swap` on the
  owner's Talisman with Perfect Essence of Ice's own modifier, a target
  only an essence adds, among its targets; its group holds the class's
  alloy modifiers too (1.0.7). The targets carry that
  essence's name in their `essence` group and on the chosen target; the
  route's first step uses Perfect Essence of Ice, and its chance follows
  both takes of the swap's removal (`essence-takes-desecrated`).
- `craft-better-route` (since 1.0.2): the Chaos reroll on the quiver
  `quiver-better-route` (`crates/ch-app/tests/items/`), its slam landing
  Accuracy, the harder of the two targets it aimed at: the guiding view's
  `proposal`, its text (`… landed: the harder of the targets this step
  aimed at (1 in <a>, against 1 in <b> for <other>; pre-1.0 weights from
  poe2db fetched <date>).`, the weights' source named), the current
  column (`Finish this route`, `~85%`) beside the one better alternative
  (`Another route from this item`, `More likely`, marked `Most likely`,
  its `chance_words`
  `always finishes (misses are retried)`), the lead line `Best: Another
  route from this item, always finishes, against ~85% to finish this
  route.`, each
  column's `average_uses` (`uses_basis` `to finish`), the current
  column's `current_line` `The route you are on.`, `cost_off` (the cost
  is off here: `Off. Turn on Show average cost in Settings to see the least it can cost and
  the average to finish.`, every column's Cost row), and the note; the
  status line ends `A better
  route is proposed in the helper's window.` The guide stays on its
  route. No fracture column: the quiver has a fractured modifier.

Three views (since 1.0.4) guide a constructed ring
(`crates/ch-app/tests/marks.rs`'s) on `rare-clean-then-slam`; no other view
carries `mark_offer`:

- `craft-mark-offer.json`: the Well of Souls missed the last target, and the
  guiding view's `mark_offer` offers to turn the missed desecrated suffix
  into a Forgemark (a Greater one: at item level 76 the plain grade's
  currency does not fit): what it frees, the step that uses the freed place,
  the one line that no later step can take the Forgemark if every step hits,
  the bench, the engine's final `warning`, `cost_off` (the cost is off here;
  the pages' tests set the two costs themselves) and the note. The guide
  stays on its step, and the status line ends `A Forgemark is offered in the
  helper's window.`
- `craft-mark-step.json`: the offer taken: the craft's marks switch on, the
  history cleared, the mark step (`Auric Gold on …, which becomes a Greater
  Forgemark; then grab the item`) the current one, with its `mark_warning`.
- `craft-forge.json`: a ring that holds its one target and a Bloodmark (the
  measured line's form, named by the item's `mark`): the forge step, its
  `forge` the final warning and one outcome, `odds unknown`.

Five views since 1.0.5, the first three on another constructed ring of
`marks.rs`'s, item level 82, on the same route:

- `craft-last-resort-offer.json`: two slams filled the prefixes with one
  target still missing, so the next step is an annulment that may take a
  target, and the guiding view's `last_resort_offer` stakes the unwanted
  prefix instead: Eternal Gold, the Perfect Forgemark it leaves, the forge's
  chance of the target, what a miss leaves, the final warning, `cost_off` and
  the note. The status line ends `A last-resort Forgemark is offered in the
  helper's window.`
- `craft-last-resort-step.json`: the offer taken: the last-resort switch on,
  the history cleared, the mark step the current one with its `last_resort`
  (the chance, its detail, the miss) and `mark_warning`.
- `craft-forge-awaited.json`: the Forgemark on the ring (the Perfect one's
  wording is assumed), named by its `mark`: the forge step, its target and
  the odds of it, the warning and the miss line saying a miss ends the craft.
- `craft-bloodforged-target.json`: planning a rare Jade Amulet with a mana
  prefix and a Bloodforged modifier (`Grants Skill: Unleash`) as targets: the
  `bloodforged` group with its note, every other row's reason, `odds unknown`
  on each and on the chosen target, and the route that marks the cold
  resistance suffix with a Bloodvial and forges, its chance unknown.
- `grab-unknown-mark.json`: the marks ring with a suffix line that names a
  mark in a wording the item reader does not know (`Grand Forgemark`, a made-up
  one): refused, the line quoted and where to report it.

Two views plan without an item (`plan_base`), nothing grabbed: a white
Sapphire Ring at the default item level, 82. They and `trade-craft-start`,
which opens the trade panel over such a craft, alone carry `imaginary`
(that nobody holds the item and its routes start from a white one, and why
*Start crafting* is off), and `can_accept` is false in all three:

- `craft-imaginary` (`craft-imaginary.json`): the base just planned, no target
  chosen.
- `craft-imaginary-targets` (`craft-imaginary-targets.json`): the three
  resistances of `craft-planning` as its targets, with the route, chance and
  tries a white ring has.

Every view but a guiding one carries the picker of *Plan without an item*
(`craft.plan_base`): every item class, the default level and, in those two
views and `trade-craft-start` alone, the class chosen, its base types and the
base planned. A guiding
view has `null` there.

A planning view of a class that has Bloodforged modifiers carries their
group; one of a class that has none (quivers, jewels) leaves it out.

Since 1.0.2 a planning view whose plan holds a route that begins with the
Fracturing Orb carries the preview's `fracture_offer`: the orb on the item
as a gamble (its odds of fracturing a target, each target's own share,
what a miss fractures instead, the detail labelling the equal picks a
simulator reading) and the routes that fracture first with their numbers
and short chances. `craft-reroll-choice` and `craft-swap-refused` (and the
`cost-*` views on the same items) carry one; no other view does, and a
view without it serialises as before.

`craft-planning` stays the view the pages' tests read a step's `odds
unknown` from (above).

Every guiding view carries the overlay's content (`overlay.guide`: the
current step, both branch lines, the last outcome and the screen watch's
line), and no other view does; each history entry carries its source
(`grab` or `screen`), and each guiding view the watch line (`watch`), the
same in the overlay's part. The views above have no screen backend, so
their watch line says the screen is not read. The overlay views below have
one; those with the game's window in front show the overlay:

- `overlay-active`: guiding after one hit (on the whittle step), the
  game's window in front: the overlay is visible at `top-center`, the
  watch reading and seeing no tooltip.
- `overlay-not-in-front`: the same craft with another window in front: the
  overlay is hidden, its content kept, the watch paused.

The screen watch's views: guiding from the ring's start with the game in
front, the fake backend's tooltip read set and the watch ticked by hand,
400 ms apart on its clock (the tooltips are built from the ring's texts:
the plain form, an assumption until the `locator` item reads the owner's
screenshots):

- `craft-watching`: reading, no tooltip: `Watching: after the step, hover
  the item in the game.`
- `craft-screen-hit`: the Chaos Orb's hit read twice alike: "Last:" and
  the history entry from the screen, the item now the read one, the next
  step.
- `craft-screen-unexpected`: two targets at once read twice alike: not
  applied, the step and the item kept, the status line and the watch line
  (warning) say to grab the item.
- `craft-watch-off`: `screen_watch` off: `Screen reading is off: …`; grabs
  drive the guide as in M5.
- `craft-watch-unavailable`: no English OCR: `Can't read the screen (no
  English OCR): …` (warning).

Every view carries the trade panel's part (`trade`), closed in all of them
but the `trade-*` ones (a closed part carries the selection and the league
with its note alone; `league_note` is `null` in every view, the league
being a shipped one). The trade views, but `trade-craft-start`, open the panel
over the ring's planning craft, which stays as `craft-planning` shows it, each through `set_trade_search`
as the page sends it (the whole selection), with the default league
`Conquerors of Wraeclast`:

- `trade-empty`: the panel just opened: no class chosen, every class
  offered, no rows, no link; the search disabled beside `Choose an item
  class.`
- `trade-picking`: Rings, Sapphire Ring, item level 75, `+# to maximum
  Life` (prefix) and `+#% to Fire Resistance` (suffix) picked at Any tier,
  Both slots: every row with its weight from the spawn weights (poe2db's,
  and Craft of Exile 2's for the ring suffix tiers poe2db shows only its
  placeholder for and the ring tiers the game's patch 1.0.1 changed), the
  hybrid
  in the not-searchable list, the count line asking for two, the link built
  and the search enabled.
- `trade-one-side`: the same base with two suffixes picked (fire and cold
  resistance): the count line says the search asks for one and why; the
  link built.
- `trade-default-weight`: a jewel base (Sapphire), whose page has no
  established spawn weights: every weight is the default (1.0) with its
  reason, the first prefix and the first suffix picked.
- `trade-floor`: Boots, Bangled Sandals, the item level left blank,
  `#% increased Movement Speed` picked at least T2: `suggested_item_level`
  is 65 (the tier's item level), the selection's `item_level` stays
  `null`, and the link's item-level filter is 65. Every other view's but
  `trade-from-craft`'s and `trade-craft-start`'s `suggested_item_level` is
  `null` (no floor picked, or the panel closed).
- `trade-fractured` (since 1.0.1): the jewel base of
  `trade-default-weight` with *Search for* on "A rare base with a fractured
  modifier" (`selection.search_for` `fractured`; every other view's is
  `magic`, but `trade-craft-start`'s) and
  its first prefix picked: the count line asks for a rare item with that
  modifier fractured, the link is built and the search enabled. The one
  suffix the trade site lists no fractured stat for (`Recover #% of maximum
  Mana on Kill`) carries `fractured_reason`, `no fractured stat for this
  modifier on the trade site`, for the page to disable; every other row's is
  `null`. Each real weight's row in the other trade views carries
  `weight_from` (`weight: pre-1.0, poe2db fetched 2026-12-24`, with `; Craft
  of Exile 2 read 2026-12-24` for a pool holding its weights); a default's
  is `null`.
- `trade-from-craft` (since 1.0.2): the panel opened over the planning
  ring craft, filled from it: class Rings, base Amethyst Ring, the three
  resistances picked at their floor in force (3), `craft_mods` holding
  those three, rarest first, and out of the Prefixes and Suffixes lists,
  `suggested_item_level` 60 (the floor tier's level), and the status line
  saying how many were filled. In every other trade view but
  `trade-craft-start` the selection was edited after the fill, so the fill's
  status line is gone (`null`).
- `trade-refused`: after `trade-picking`, a `set_trade_search` naming a
  base type Rings does not have (Iron Mitts): the error status line, the
  selection and the link as they were.
- `trade-craft-start` (`trade-craft-start.json`): the panel opened over a
  craft planned on an item nobody holds (a Sapphire Ring, four targets at
  T3; nothing grabbed), so *Search for* is a base to finish the craft
  (`selection.search_for` `craft_start`, `strength` `as_good_as_hardest`):
  the count line says in plain words what is asked for, the minimum sum, what
  "hardest" means and that results come cheapest first; the two prefixes are
  wanted below their two best tiers, and the engine does not make a magic base
  rare with such a prefix, so `search_notes` says magic bases are left out and
  which tier of which picks would include them, then what to look at before
  buying; the one entry of
  `searches` `asks` for rare bases and the sum, and the link leaves `:` and
  `,` literal.
- `trade-several-bases` (`trade-several-bases.json`): Gloves, three base
  types chosen (`selection.bases`), Life and increased Armour picked: two
  entries of `searches` with a link, and Barbed Bracers with none and
  `why_not`, `Cannot roll #% increased Armour.`; that row's `lacked_by`
  names the base too. `link` is `null`, `can_search` false and the panel's
  `why_not` `null`: each base type opens its own.
- `trade-any-base` (`trade-any-base.json`): the same picks with any base type
  (`selection.any_base`): one `link` by the class, no `searches`, and
  `skip_line` naming the kinds of base the site still shows that cannot roll
  every pick.
- `trade-any-none-fits` (`trade-any-none-fits.json`): any Gloves with
  increased Armour and increased Evasion Rating picked, which no kind of base
  rolls together: no link, and `why_not` says so.

The prices (`crafting-helper-1-0-cost`): every view above is made with
*Show average cost* off and carries no `prices` field at all (absent, not
`null`). The three `prices-*` views are a start with it saved on and
nothing grabbed, the fake shell answering the open's one request with a
hand-written hour (the default league traded the Chaos and Divine Orb
against the Exalted Orb) for the hour to 18:00 UTC on 2026-12-17:

- `prices-asking`: the request held in flight: `state` `asking`, the line
  naming the hour asked for, `league` the Settings league, `priced` 0.
- `prices-ready`: the answer read: `state` `ready`, the stamp `Prices:
  Conquerors of Wraeclast, the hour to 18:00 UTC, 2026-12-17.`, and the
  number of catalogue items priced.
- `prices-none`: the request failed (`the request timed out`): `state`
  `none`, `No prices: the request timed out. They are asked for again the
  next time the helper opens.`, `league` `null` (a failure names none).

The six `cost-*` views are the average cost (`crafting-helper-1-0-cost`):
a start with *Show average cost* saved on whose open read a hand-written
hour in which the default league traded every catalogue item with a feed
id against the Exalted Orb, the Chaos Orb at 8 Exalted Orbs, the Divine
Orb at 100 and every other at 3, 100 of each (none of it a market price),
then an item planned on a route. Only with the switch on
does a route carry `cost`, a step `cost`, the recommendation `by_cost` and
the planning view `base_price`; every other view lacks the fields
(absent, not `null`). Since 1.0.5 every cost is one amount carried between
the orbs (`1 Divine, 5 Chaos, 4 Exalted`), its `amounts` the parts shown.

- `cost-priced`: the ring with a fractured target on the Chaos reroll
  route, which always finishes: `9 Chaos, 5 Exalted per attempt`
  with the chance's label, each step's (`3 Exalted on average`), and the Perfect Chaos Orb (4 traded) marked thinly traded.
  The four fluxes are blocked for this craft, so the route is the Chaos
  Orb loop (since 1.0.2 a flux would turn the Cold Resistance into the
  missing Fire one first).
- `cost-compared`: the ring with no target on the annul-down route: both
  reroll routes priced, so the recommendation compares cost per finished
  item (`by_cost`), the base not counted.
- `cost-base-price`: the same ring on the fracture-first route with a base
  price of 5 typed: `11 Chaos, 5 Exalted per finished item` with the base
  in it, counted in the comparison too, and the planning
  view's `base_price` `5`.
- `cost-partial`: the blocker's belt and route with Omen of Abyssal Echoes
  and the Divine Orb in no market: `at least 1 Chaos, 5 Exalted per
  attempt`, the detail `Not counting 1.1 Omen of Abyssal Echoes (no price)
  and everything from step 4 (odds unknown).` and why the amount has no
  Divine Orb (`No Divine Orb amount: …`).
- `cost-no-trades`: the default league traded nothing that hour: no cost
  anywhere, the recommendation by uses as before, and `No prices: there
  were no trades in Conquerors of Wraeclast in the hour to …`.
- `cost-old-league`: the Settings league changed to Standard after the
  prices were read: the costs stay, and the stamp says `(prices from
  Conquerors of Wraeclast; the next open asks for Standard)`.
- `cost-fractured-base` (since 1.0.2): the belt on the fracture-first
  route, its cost as one carried amount (`10 Chaos, 6 Exalted per
  finished item`: `amounts` one per part shown, `basis`,
  `at_least` false, and the `breakdown` rows with their uses, price and
  share), and the planning preview's `fractured_base`: the headline target
  (the hardest, by its trade weight) with its route and cost from a base
  with it fractured at its floor, the other targets under `others`, and the
  note on what is not counted. Most other planning views with a route on
  an item with no fractured modifier carry a `fractured_base` too: its
  results are costs in the `cost-*` views and the short chance elsewhere.
- `cost-better-route` (since 1.0.2): `craft-better-route` with the cost
  on: each column of the proposal carries its cost with no base price
  (`current.cost`, every alternative's `cost`), and an alternative may be
  `Cheaper` or `More likely and cheaper` as well as `More likely`.
  Every column carries the Cost row's two lines, `least` and
  `to_finish`: the current route (~85%) `If every step lands first time:
  3 Exalted` and `On average, to finish: 3 Chaos, 1 Exalted`; the alternative, which always
  finishes, the same least and `On average, to finish: 3 Chaos, 2
  Exalted`, about one Exalted Orb dearer
  to finish, so the alternatives are ranked by chance and it is marked
  `Most likely`.
- `cost-better-route-fracture` (since 1.0.2): the proposal with a fracture
  column, the cost on. The Chaos reroll on `ch-engine`'s constructed
  Cavalry Boots (`crates/ch-engine/tests/items/fracture/boots-five.txt`,
  with Fire Resistance taken off for the item before the slam; the boots
  of `tests/better_route.rs` `a_cheaper_fracture_is_proposed_with_its_gamble`),
  every modifier on them a target at its tier and increased Evasion Rating
  missing: the slam landed Fire Resistance, the harder of its two aims.
  Both alternatives are `Cheaper` and ranked by cost, the cheapest
  first: another route (`3 Chaos, 1 Exalted` to finish), marked
  `Cheapest` and named by the lead line `Best: Another route from this
  item, 3 Chaos, 1 Exalted against 1 Divine, 7 Chaos, 1 Exalted per
  finished item.`, then
  `"kind": "fracture"` (fracture Fire Resistance, `9 Chaos`, with the
  gamble's `odds`, `text` and `detail`): three columns, every one always
  finishing (`chance` `certain`, `chance_words` `always finishes (misses
  are retried)`; the Fracturing Orb cannot miss here, every modifier it
  may pick being a target). Their least is `3 Exalted`, `1 Chaos,
  1 Exalted` and `6 Exalted`, each below its average to finish: every route has
  a step that can miss.
- `cost-better-route-destructive` (since 1.0.2): a step whose miss ends
  the attempt, the cost on. Fracturing first (`chaos-reroll-fracture-first`)
  on `ch-engine`'s constructed `fracture/boots-four.txt` (Movement Speed,
  Life; Fire Resistance, Dexterity), the targets Movement Speed and Fire
  Resistance at their tiers and increased Evasion Rating, maximum Mana,
  Cold and Lightning Resistance as high as possible, three a side. Its
  Chaos Orb took Life and added Cold Resistance (`Hit`, the two lines as
  `boots-five.txt` has them). Finishing the route now means another Chaos
  Orb on Dexterity and then the Fracturing Orb, and a fractured Dexterity
  leaves two suffix slots for three suffix targets: the current column's
  `chance` and `chance_words` are both `~78%`, never `always finishes`, its
  `average_uses` count the Fracturing Orb 1.3 times to finish, and its
  `least` (`4 Chaos`) is below its `to_finish`
  (`1 Divine, 8 Chaos, 4 Exalted`). The one alternative, another route
  from the item (`always finishes (misses are retried)`, at least
  `3 Chaos, 2 Exalted` and on average `1 Divine, 7 Chaos, 7 Exalted` to
  finish), is `More likely and
  cheaper`, marked `Cheapest` (the
  boots of `tests/better_route.rs`
  `a_fracture_that_can_miss_onto_a_non_target_never_always_finishes`).

Since 1.0.2 every planning preview's `route` carries `chance_words`
beside its short `chance`: the same words, but `always finishes (misses
are retried)` for a certain route (the Chance line shows it; the route
select's options keep `certain`). Only a certain chance says `always
finishes`; a chance short of certain that would round to `~100%` is
`over 99%` (none of these views has one).

Since 1.0.2 every step's `odds` and every route's `chance` in these views
is the short form (`~14%`, `certain`, `odds unknown`, `chance unknown`),
and what followed it is in the step's `odds_detail` and the route's
`chance_detail`.

Nothing else may be here: `fixtures_are_current` fails on any other JSON
file. The views are made by `crates/ch-app/tests/fixtures.rs` by driving the
app with a recording fake shell (and, for the overlay and screen watch
views, a fake screen backend whose watch thread is ticked by hand on a clock
the test moves, so they are deterministic),
and the test fails when a file differs
from what the Rust types serialise. The main view's types deny unknown
fields, so a field either side adds, drops or renames fails it too. After
a deliberate change, regenerate them and review the diff:

```sh
CH_FIXTURES=1 cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test fixtures
```

The page tests render them and hold each one against the TypeScript types.
