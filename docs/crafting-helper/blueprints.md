# Crafting Helper: writing a blueprint

A blueprint is one crafting technique written down as a short TOML file:
which items it starts from, which steps it takes, which currencies each step
may use, and where to go after a step lands or misses. The crafting helper's
engine (`ch-engine`) reads every blueprint under
[`apps/crafting-helper/blueprints/`](../../apps/crafting-helper/blueprints/),
picks the ones that fit an item and the modifiers you want on it, and guides
you through one step at a time.

The crafting helper's craft window previews a route from a blueprint and
guides a craft through it ([`README.md`](README.md) § "Overview"). A
blueprint is checked with `check_blueprints` (below) and walked in
`ch-engine`'s tests.

A blueprint runs in one of two orders. A **listed** blueprint (the
default) takes its steps in file order and moves between them by
transitions. A **state-ordered** blueprint (`order = "state"`, since
0.1.1) takes, after every change, the first step whose `guard` holds on the
item as it stands, so an item already part-way through the craft (a rare
with mods, a fractured mod, a magic item with one good mod) starts where it
is; § "State-ordered blueprints" below.

- What each currency, omen and bone does:
  [`crafting-mechanics.md`](crafting-mechanics.md)
- The rules a state-ordered route follows on an item's free slots, and the
  facts they rest on with their labels:
  [`docs/models/crafting-slots-spec.md`](../models/crafting-slots-spec.md);
  why routes are planned that way:
  [ADR 0001](../adr/0001-crafting-helper-route-design.md); which crafting
  items reach which classes and routes, and the route order since 1.0.2:
  [ADR 0005](../adr/0005-crafting-helper-no-limit-without-a-game-fact.md)
- The guide, the crates and their tests: [`README.md`](README.md)

## A short example

One file per blueprint, named `<id>.toml`. A ring brute-forced with Chaos
Orbs and whittling, then desecrated for the last target (the shipped
`rings-resist-whittle`, shortened):

```toml
id = "rings-resist-whittle"                      # the file name without .toml
name = "Rings: resistances by whittling"        # the title; the app does not show it
classes = ["Rings"]                             # data class strings
source = "Discord post 10, owner's paste, 2026-10-28"
notes = "Whether a Chaos Orb can take off a desecrated modifier is not established."

[[start]]                                       # any one start alternative suffices
rarity = ["rare"]

[[step]]
id = "whittle"
say = "Whittle (Omen of Whittling with a Chaos Orb) until one target is left"
goal = "add-wanted"
bind = "any-remaining"
until = { wanted_remaining_at_most = 1 }        # on a hit, repeat until this holds

[[step.action]]                                 # alternatives, preferred first
currency = "chaos-orb"
omens = ["omen-of-whittling"]

[[step.action]]
currency = "perfect-exalted-orb"

[[step]]
id = "desecrate"
say = "Desecrate for the last target"
goal = "desecrate"
bind = "last-remaining"
when = "bound"

[[step.action]]
currency = "desecrate"                          # the bones that fit the item
omens = ["side-omen"]                           # Necromancy of the last target's side

[[step.action]]
currency = "desecrate"                          # the plain bone, if that omen is blocked

[[step]]
id = "reveal"
say = "Reveal it at the Well of Souls"
goal = "reveal"
bind = "last-remaining"
when = "bound"
on_miss = "goto:whittle"

[[step.action]]
currency = "reveal"
```

Keys are snake case (`wanted_at_least`); the values the format enumerates
(goals, bindings, rarities, sides) are kebab case (`add-wanted`). Every
table refuses a key it does not know, so a typo is an error, not a key
silently ignored. A `[[step.action]]` list may also be written inline,
`action = [{ currency = "essence-of-haste" }, { currency = "greater-essence-of-haste" }]`.

## The top-level keys

| Key | Required | What it holds |
|---|---|---|
| `id` | yes | The file name without `.toml`, in lower kebab case. Two files may not share one. |
| `name` | yes | The blueprint's title, for this guide and the people writing blueprints. The craft window does not show it: the route is the app's to follow, and other routes are offered as `Route 1`, `Route 2` and so on. Not empty. |
| `classes` | yes | The item classes the blueprint is for, as the data spells them: `Gloves`, `Boots`, `Helmets`, `Body Armours`, `Tower Shields`, `Crest Shields`, `Targes`, `Quivers`, `Bucklers`, `Foci`, `Wands`, `One Hand Maces`, `One Hand Swords`, `Sceptres`, `Spears`, `Daggers`, `Traps`, `Bows`, `Staves`, `Two Hand Maces`, `Two Hand Swords`, `Quarterstaves`, `Crossbows`, `Talismans`, `Belts`, `Amulets`, `Rings`, `Jewels`. At least one. The one shield class from before 1.0 is refused with the three names that took its place. |
| `source` | yes | Where the technique came from: `"Discord post 10, owner's paste, 2026-10-28"`, or `"roadmap"` for the owner's own description. Not empty. |
| `notes` | no | Free text: caveats, and every mechanic the route rests on that the docs mark not established. The craft window does not show it, so these caveats live in the blueprint file and in this guide (§ "The seed blueprints"). |
| `order` | no | `"listed"` (the default) or `"state"` (§ "State-ordered blueprints"). A blueprint without it reads and runs as before 0.1.1. |
| `relies_on` | when `order = "state"` | The not-established facts the route relies on, by their id in the spec's facts table ([`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "Facts"), such as `greater-with-side-omen`. Required, possibly `[]`, in a state-ordered blueprint; allowed, and checked, in a listed one. An id that is not a not-established fact of that table, or one named twice, is an error. Like `notes`, the craft window does not show it. |
| `[[start]]` | at least one | A start alternative (below). |
| `[[step]]` | at least one | The steps: in order for a listed blueprint, in priority order for a state-ordered one (below). |

A blueprint whose classes name one class is offered before one naming many;
among equals, file order (the file name) decides.

## Start alternatives and conditions

A `[[start]]` table is a predicate on the item; the route may start when any
one of them holds. Every key left out holds. A step's `requires`, `until`
and `guard` take the same keys plus the step-only ones.

| Key | Where | Holds when |
|---|---|---|
| `rarity` | start, step | The item's rarity is one of the list: `normal`, `magic`, `rare`. |
| `wanted_at_least` | start, step | At least n targets are on the item at their floor. |
| `wanted_prefixes_at_least`, `wanted_suffixes_at_least` | start, step | At least n of them are prefixes (suffixes). |
| `fractured_wanted` | start, step | `true`: a fractured modifier is present and every fractured one is a target. `false`: none is fractured. |
| `unwanted_at_most` | start, step | At most n modifiers on the item are not targets. |
| `essence_binds` | start, step | An unblocked essence, alloy or liquid emotion adds one of the targets at its floor on this item. |
| `blocked_side` | start, step | `true`: some side is blocked (below). `false`: none is. |
| `closable_side` | start, step | `true`: some side is closable. |
| `one_side_open` | start, step | `true`: exactly one side is open. |
| `desecrated_unwanted` | start, step | `true`: a revealed desecrated modifier on the item is not a target. |
| `modifiers_at_least`, `modifiers_at_most` | start, step | At least (at most) n explicit modifiers are on the item, fractured, desecrated and unrevealed ones counted (since 0.1.4; `fracture-first` starts from exactly four). A Fracturing Orb counts differently: only modifiers it can fracture (§ "Outcomes: hit, miss and unexpected"). |
| `fractured` | start, step; state order only | `true`: a fractured modifier is on the item, a target or not. `false`: none is. |
| `fracture_fits` | start, step; state order only | `true`: a Fracturing Orb fits the item (a rare with no fractured modifier and at least four it can fracture) and a target is among the modifiers it may pick. `false`: it does not. |
| `free_prefixes_at_least`, `free_suffixes_at_least` | step only | At least n open prefix (suffix) slots. |
| `no_desecrated` | step only | `true`: no desecrated modifier, revealed or not. |
| `unrevealed` | step only | `true`: an unrevealed desecrated modifier is present. |
| `wanted_remaining_at_most`, `wanted_remaining_exactly` | step only | At most (exactly) n targets are still missing. |

Typical starts: "Rare with two targets", `rarity = ["rare"]` and
`wanted_at_least = 2`; "Rare with three, one fractured", adding
`fractured_wanted = true`; "Magic, and an essence binds",
`rarity = ["magic"]` and `essence_binds = true`. A step-only key in a
`[[start]]` is an error.

Slots: a Magic item has 1 prefix and 1 suffix, a Rare 3 and 3, a Rare jewel
2 and 2; a Contempt liquid emotion's modifier adds one slot on the other
side. The Magic and Rare limits are documented (poe2db's item text; the
spec's facts `magic-slots` and `rare-slots`); the jewel and Contempt ones
are the owner's; none is measured.

The four slot keys read the spec's slot accounting
([`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "Slot
accounting"), per side: its **free** slots, the targets it still
**needs** (a target waiting on an unrevealed modifier there not counted),
and spare = free - need. A side is **blocked** when it has fewer free
slots than missing targets and holds a modifier a removal may take (a
non-target that is not fractured, desecrated or unrevealed); **reserved**
when every free slot is needed; **closable** when it has a free slot and
needs nothing while the other side needs something; **open** when it has a
free slot. They work in listed blueprints too.

## Steps

| Key | Required | What it holds |
|---|---|---|
| `id` | yes | Unique in the blueprint; `goto:` names it. |
| `say` | yes | The blueprint's own short instruction. The player sees it only where the app does not compose the instruction from the step's data: a `fill`, `remove-desecrated`, `manual` or (since 1.0.4) `forge` step (the last with `; then grab the item` after it), a step that places a target when no target is left for it, and a branch line naming a step the route left out. Everywhere else the craft window names the currency, its omens and the modifiers the step places or removes, and for a step that may whittle or annul, which of the two the modifier levels call for ([`README.md`](README.md) § "Overview"; in a state-ordered blueprint, the alternative the engine's removal rule took). Whatever omen the text promises, an action of the step must carry (§ "Actions, ids and placeholders"). |
| `goal` | yes | What the step is for, and so what the engine checks after it (below). |
| `side` | no | `prefix` or `suffix`: the side an add or remove goal is about. A state-ordered step may give a side rule instead: `target`, `close`, `blocked`, on a `remove-down` step only `unwanted`, since 1.0.5 on a `fill` step only `to-mark` or, since 1.0.7 on an `add-wanted` step of swap currencies only, `safe` (§ "State-ordered blueprints"). |
| `bind` | no | Which target the step aims at (below). A `reveal` or `convert` step needs one. |
| `requires` | no, listed only | A condition that must hold before the step is taken. When it does not, the guide says which part failed and stops ("stuck"); it never picks another step by itself. |
| `guard` | no, state-ordered only | A condition: the step is a candidate only while it holds (`guard = { one_side_open = true }`). |
| `when` | no | `"bound"`: the step is part of the route only when its binding resolved (an essence step with no essence for any target is skipped). Needs `bind`. |
| `until` | no, listed only | On a hit, repeat the step until this condition holds (`{ wanted_remaining_at_most = 2 }`: fill until two targets are left). |
| `[[step.action]]` | yes, but a `manual` step may have none | The ways to take the step, preferred first. |
| `on_hit` | no, listed only | Where to go on a hit. Default: `next`, or `repeat` while `until` does not hold. |
| `on_miss` | no, listed only | Where to go on a miss. Default: `repeat`. A step that places a crafted modifier (an essence, alloy or liquid emotion) and is not `manual` must give one other than `repeat` (§ "One crafted modifier"). |

A key the blueprint's order does not take is an error at its own line and
column: `requires`, `until`, `on_hit` and `on_miss` in a state-ordered
blueprint; `guard` and the side rules in a listed one.

In a listed blueprint, a step whose goal is already met on the item, or
whose `when` did not resolve, is skipped, and the guide says so.

### Goals

| Goal | Hit when |
|---|---|
| `add-wanted` | A target the step aims at (on `side`, when given) is now on the item at its floor. |
| `remove-unwanted` | A modifier that is not a target went (from `side`, when given). |
| `fill` | Any modifier was added. |
| `desecrate` | An unrevealed desecrated modifier appeared. |
| `reveal` | The unrevealed modifier was revealed as the bound target at its floor. |
| `remove-desecrated` | The desecrated modifier went. |
| `convert` | A flux turned one modifier into the bound target. |
| `fracture` | A target became fractured (since 0.1.4). Another modifier fractured is a miss. Its actions must fracture: a Fracturing Orb (`fracturing-orb`). |
| `manual` | Always: the player does the step and confirms. No check, no odds. Quality, rune sockets, a listed route's catalysts and anything the engine cannot read are manual. A manual step right before a slam with Omen of Catalysing Exaltation says the catalyst by name instead of its `say`, where one favours the slam's target (since 1.0.7). |
| `remove-down` | State order only: a modifier that is not a target went. An Orb of Annulment brings the item down to one unfractured modifier, beside the fractured one when it has one (§ "State-ordered blueprints", "The chaos reroll"). Its actions are Orbs of Annulment. |
| `reroll` | State order only: a missing target landed. A Chaos Orb of any grade, with no omen, replaces the item's one unfractured modifier until it is a target. |
| `mark` | State order only (since 1.0.4): the missed desecrated or crafted modifier the step marks became a Forgemark or Bloodmark on its side. Its action names the placeholder `mark` or a mark currency. It takes no `side` and no `bind`: the missed modifier decides both (§ "State-ordered blueprints", "Marks as recovery"). |
| `last-resort` | State order only (since 1.0.5): a modifier no safe removal is left for became a Forgemark, for the forge to turn into a missing target, or a suffix became a Bloodmark for a Bloodforged target. Its action names the placeholder `mark` or a mark currency. No `side` and no `bind`: the modifier it marks decides both (§ "State-ordered blueprints", "The last-resort mark"). |
| `forge` | State order only (since 1.0.4): the Forgemaster's Bench turned every Forgemark and Bloodmark on the item into a fractured modifier, side for side. Its action names the placeholder `forge`. No `side` and no `bind`. |

No goal is a hit when a target that was on the item is gone.

### Bindings

Resolved once, when the engine picks the route (a state-ordered
blueprint makes them differently, § "State-ordered blueprints"):

| Binding | The step aims at |
|---|---|
| `essence` | The target an unblocked essence, alloy or liquid among the step's actions adds at its floor or better. Lesser, plain and Greater essences fit a Magic item (they make it Rare); Perfect and the special ones fit a Rare (they remove one modifier first). |
| `hardest` | The target with the lowest odds of being added; unknown odds count as hardest, ties go to the order the targets were given. |
| `any-remaining` | Any target not yet on the item. |
| `last-remaining` | The one target not yet on the item; with two or more missing, whichever comes, as `any-remaining`. In state order it is different: made afresh on every item, only when exactly one target is missing (with two or more, none), and never kept. |

A target from the desecrated pool can only be placed by a `desecrate` or
`reveal` step; a blueprint that has none for it is rejected for that item.

### Transitions

`on_hit` and `on_miss` take one of `next` (the following step), `repeat`
(this step again), `restart` (the first step), `abandon` (give the item
up), `done` (the craft is finished), or `goto:<step id>`. A go-to to a step
the blueprint does not have is an error. An unexpected outcome (below)
never takes a transition: it stops the guide and asks for a re-plan. A
state-ordered blueprint has no transitions: after a hit or a miss the
guide picks the next step from the item again.

## Actions, ids and placeholders

Each `[[step.action]]` is a `currency` id and an optional list of `omens`
ids, to have in the inventory when using it. The route takes the first
action none of whose ids is on the player's blocked list; when every action
of a step is blocked, the blueprint is rejected for that item with that
reason.

**Ids are the English name in lower kebab case, apostrophes dropped**:
`Orb of Annulment` is `orb-of-annulment`, `Hinekora's Lock` is
`hinekoras-lock`, `Perfect Exalted Orb` is `perfect-exalted-orb`. The
blocked list in Settings stores the same ids.

- **Static ids** (currencies, Greater and Perfect currencies, omens, bones,
  fluxes, catalysts), each with what it does: `ch-blueprint`'s
  [`catalogue.rs`](../../apps/crafting-helper/crates/ch-blueprint/src/catalogue.rs),
  built from [`crafting-mechanics.md`](crafting-mechanics.md).
- **Data-backed ids** (essences, alloys included, and liquid emotions) come
  from the modifier data's `name`: `essence-of-haste`,
  `greater-essence-of-the-body`, `essence-of-horror`, `transcendent-alloy`,
  `ancient-potent-liquid-contempt`. One must exist for
  at least one of the blueprint's classes. The full list, static and
  data-backed together, is `ch_engine::catalogue()`.
- **The Forgemark and Bloodmark currencies of 1.0** are all in the
  catalogue, so each has a name and can be blocked. Since 1.0.4 an action of
  a `mark` step may name one of the 14 whose result is known: Crimson,
  Sanguine and Sovereign Iron, Scarlet, Incurable and Undying Hide,
  Vermilion, Auric and Eternal Gold, Raw Bloodstone, and the Bloodvials of
  Komaki, Eldra, Rithva and Sevira, and since 1.0.5 so may one of a
  `last-resort` step. On any other goal the check refuses
  them. Sanguar Resin, Thread and Oil are refused
  on every goal, each with its reason. No route uses them: what
  one leaves is raised by one tier at the forge, but its text does not say
  which modifier that is.

An omen must modify the action's currency (Whittling goes with a Chaos Orb,
not an Exalted Orb), and one action may not carry both a Sinistral and a
Dextral omen. A goal the action cannot produce is an error (an Orb of
Annulment, which only removes, for an `add-wanted` step).

**The `say` and omen check**, in every blueprint: a step's `say` that names
an omen (by its English name, or by the name without "Omen of" when two or
more words are left, such as "Dextral Exaltation") needs an action of the
step that carries that omen, and a `say` that mentions an omen at all (the
word "omen" too) needs an action that carries one. `side-omen` counts as
its currency's Sinistral and Dextral omens, `greater-omen` as Omen of
Greater Exaltation, `lord-omen` as each of the three lord omens. It catches a step whose text says "with an Exaltation
omen" while its action has none, which is how the retired
`fill-desecrate-exalt` came to offer a plain Exalted Orb.

**A sided desecration names its Necromancy omen** (since 0.2.0): a
`desecrate` step with a `side`, a side rule or a `bind` needs `side-omen`,
or a Necromancy omen by name, on its first `[[step.action]]`, so the
desecrated modifier lands on the side the step means and the instruction
can say which (`Use Omen of Dextral Necromancy, then apply the Preserved
Collarbone; the desecrated modifier will be a suffix, for …`). A later
alternative may be the plain bone, taken when the omen is blocked, with a
fallback line naming it (it may carry `lord-omen` alone, § "Placeholders"). A desecration tied to neither (a blocker on any
side) needs no omen. `rings-resist-whittle`'s desecration was the one
shipped step this refused.

### One crafted modifier

Since 0.5 an item holds at most one crafted modifier
([`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "Facts",
`one-crafted-one-desecrated`, documented). Every essence grade, the
special essences (Hysteria, Horror, the Abyss, the Breach and the rest),
every liquid emotion and every alloy places one; an alloy counts too
(`alloy-counts-as-crafted`, documented in the 0.5.0 patch notes). A step
places one when an action of it names such a currency; a `manual` step
with no action does not. Since 0.1.4 the check holds every blueprint to
it, in either order:

- **Two crafted steps need a removal between them**: a second step that
  places a crafted modifier, with no step between the two in file order
  whose actions include an Orb of Annulment or a Chaos Orb of any grade,
  is an error at the second step's currency. This is a plausibility rule,
  not a proof: the removal between them may take another modifier and
  leave the first crafted one where it is. One exception (1.0.2): in
  state order, a crafted step bound to `essence` that follows a crafted
  step bound to `essence` is no second crafted modifier, so
  `fractured-essence-swap`'s `essence-crystallised` loads after its
  `essence` step. Both share the
  one essence binding and aim at the same target, and a state-ordered step
  whose target is on the item is not a candidate, so the second runs only
  while the first one's modifier is gone. Listed order, any other binding,
  a step with no `bind` and a permanent crafted modifier get no exception.
- **Nothing crafted follows a permanent one** (since 1.0). The modifiers of
  Essence of the Breach, Potent Liquid Contempt and Ancient Potent Liquid
  Contempt are fractured as well as crafted
  (`breach-contempt-fractured-crafted`, documented), so no removal takes
  them off: a later step that places a crafted modifier, or a Fracturing
  Orb, is an error with or without a removal between, and so is a later
  step with no action whose `say` names a crafted currency.
- **A crafted step does not repeat** (listed order): a step that places a
  crafted modifier and is not `manual` may not have `until`, and its miss
  may not go to `repeat`, written or by default. So a listed essence step
  says where a miss goes (`on_miss = "next"`, `"abandon"`, a `goto:`): the
  second use would find the first one's modifier on the item.

The rule is checked on the blueprints, not on the item, with one
exception: on an item that has a Breach or Contempt modifier (told by its
line, or by a header that reads both fractured and crafted) the engine
offers no crafted currency, skips a step whose own modifier that is, and
never counts it among what a removal may take. Any other crafted modifier
from before the craft is told by the word `Crafted` in its header (measured
from the owner's paste of 2026-12-22) or by lines only a crafted currency
adds, and then only a swap currency is refused beside it
(`crafted-second-refused`); an essence on a Magic item is not checked
against it. Essence of the Breach is not offered either when the
targets need every prefix slot, since its modifier keeps one for good.

### Jewels and Greater or Perfect currencies

A jewel's modifiers have one level each, so a currency with a Minimum
Modifier Level (the Greater and Perfect orbs) only costs more on one.
Since 0.1.4 a blueprint whose every class is `Jewels` may not name one (an
error at the currency), and on any blueprint the route never offers one
on a jewel: the step takes its next alternative, the reason in words
(`` `perfect-exalted-orb` has a minimum modifier level, which only adds
cost on a jewel ``). A blueprint for rings and jewels keeps the Perfect
Exalted Orb on a ring and offers the plain one on a jewel.

### Placeholders

Eight placeholders stand for a choice the engine makes on the item:

| Placeholder | Where | Means |
|---|---|---|
| `desecrate` | `currency` | The bones that fit the item's class and level, tried Preserved, Ancient, Gnawed (Gnawed only up to item level 64). |
| `reveal` | `currency` | The reveal at the Well of Souls. It names no crafting item, so nothing blocks it. |
| `swap` | `currency` | State order only, on an `add-wanted` step, never with a `bind`, as its one alternative or (since 1.0.7) as two: `swap` alone, then `swap` with `side-omen` on a step with `side = "safe"`, the Crystallisation omen of the side that rule picks. It is the swap currency (a Perfect or corrupted essence, an alloy or a liquid emotion) of the first missing target, in target order, that one aims at and the player did not block. A currency aims at a target only when the data matches it to that target's modifier at its floor or better and its value ranges equal that tier's. The data tool already pairs a currency with a tier only when their ranges are equal, so the second half holds for the shipped data and guards a later refresh; Celestial Alloy, whose hybrid modifier no maximum Mana tier has, is paired on Staves and Wands with its own modifier alone. Since 1.0.7 the target may be one only an essence or an alloy adds (its currency is then the only one that aims at it), and while such a target is missing and its currency is not blocked, the step aims at it before any other, whatever the target order, because the item holds one crafted modifier. Of the alternatives that fit, the step takes the first whose removal is certain, else the first, so the omen is named only where it alone keeps the removal off the targets; a liquid emotion, which the omens do not name, takes none. The step is placed where its removal is safe, not by file order (§ "State-ordered blueprints", "The chaos reroll"): on a blueprint with a `reroll` step at its lowest loss when no state is certain, on any other only where its removal is certain. Since 1.0.2 every state-ordered shipped blueprint but `fractured-essence-swap` has one: `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `rare-clean-then-slam`, `essence-desecrate-double-slam`, `magic-augment-essence`, `body-armours-single-prefix` and `weapons-physical-generic`. It counts as a crafted step (§ "One crafted modifier"), so each lists it after its `remove` step (after `light-last` in `weapons-physical-generic`). |
| `mark` | `currency` | State order only, on a `mark` step (since 1.0.4) or a `last-resort` step (since 1.0.5): a mark currency that fits the modifier and the player did not block. What fits is decided by the item's class, its item level (the plain Crimson Iron, Scarlet Hide and Vermilion Gold up to 64, a Greater currency from 35, a Perfect one from 50, a Bloodvial from 65), the modifier's side (a Bloodvial replaces a suffix only) and whether the item already holds a Bloodmark. On a `mark` step it is the first that fits with the lowest Forgemark grade first (plain, Greater, Perfect; Perfect first until 1.0.5) and the Bloodvials last, since what a missed modifier becomes does not matter; no Bloodvial is taken while a Bloodforged target is missing. On a `last-resort` step it is the highest Forgemark grade whose pool holds the target, or for a Bloodforged target the Bloodvial that gives it. |
| `forge` | `currency` | State order only, on a `forge` step (since 1.0.4): the Forgemaster's Bench. It names no crafting item, so nothing blocks it and no cost is counted for it; whether the bench charges anything is not established. |
| `side-omen` | `omens` | The Sinistral or Dextral omen of the action's currency for the bound target's side (or the step's `side`, or the side its side rule resolved): Sinistral for a prefix, Dextral for a suffix. Needs a `bind` or a `side`, and a currency that has side omens. On an Exalted Orb of any grade, a Sinistral or Dextral Exaltation omen (resolved here or written literally) is left out when the other side has no free slot, since 0.2.1 (§ "State-ordered blueprints", "No side Exaltation omen beside a full side"; `open-side-landing`). A listed step with `when = "bound"`, `bind = "last-remaining"` and no `side`, planned while several targets are missing, takes the side they all share; with targets on both sides its omen waits for the last target's side (the preview names both omens, and either one blocked passes the alternative over), and the guide names the one omen once a single target is left. |
| `greater-omen` | `omens` | Omen of Greater Exaltation, on an Exalted Orb of any grade only, where the step's side (the item, with no side) has two free slots and the step can use two (an add: two missing targets it can place there; a fill: always), and the omen is not blocked; otherwise nothing, with no fallback line. It may sit beside `side-omen`, and is an error beside an explicit `omen-of-greater-exaltation`. Whether Greater with a side omen adds both to that side, and whether Greater needs two free slots, are not established (`greater-with-side-omen`, `greater-needs-two-free`). |
| `lord-omen` | `omens` | Since 0.2.0 (issue #40): the lord omen of the desecration's bound target, on the `desecrate` placeholder only: Omen of the Sovereign for an Ulaman modifier, the Liege for Amanamu, the Blackblooded for Kurgal, where the target is a desecrated modifier every tier of which names that one lord (`Ulaman's`, `of Ulaman`), the class is a weapon (a jawbone class but Quivers; since 1.0.7 One Hand Swords, Two Hand Swords, Daggers and Traps too), an Amulet or a Ring, and the omen is not blocked; otherwise nothing, with no fallback line (an ordinary target never takes one: the omen would rule it out of the offer). The instruction names it beside the Necromancy omen, both before the bone. It needs no `side-omen` beside it: the plain bone `rings-resist-whittle` and `essence-desecrate-double-slam` fall back to when the Necromancy omen is blocked carries `lord-omen` alone, and names the lord's omen alone. On a listed `last-remaining` desecration planned while several targets are missing, it waits for the last one with the side omen, and the preview names which target would take which lord omen. It is an error on any other currency and beside an explicit lord omen. That a lord omen and a Necromancy omen both apply, and which classes count, are not established (`lord-with-side-omen`, `lord-omen-classes`). |

Blocking applies to what a placeholder resolves to: block
`preserved-jawbone` and the next bones that fit are offered.

## State-ordered blueprints

A blueprint with `order = "state"` lists its steps in priority order, each
with an optional `guard`, and has no transitions. The rules are the spec's
([`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "Route
rules"); the stdlib model and `ch-engine` both follow them, held together
by one case file (`apps/crafting-helper/crates/ch-engine/tests/items/slots/cases.json`).

**The next step** is the first step, in file order, that is a candidate on
the item as it stands: its `guard` holds, its `when` resolves, its goal is
not yet met, its side rule finds a side, an alternative fits, and there is
room for it (a free slot where an add, a fill or an essence lands; a free
slot on a desecration's side, so a bone never takes a random modifier off a
full item). With no candidate the craft is done when no target is missing,
and otherwise stuck, with every step's reason. The guide picks again after
every hit and every miss, so the same step may come several times.
Bindings (`essence`, `hardest`) are made once, as soon as the item allows,
and kept for the craft; an `any-remaining` add leaves out the target the
route's essence binding claims. `last-remaining` (since 0.1.2) is made
afresh on every item: the one missing target when exactly one is missing,
otherwise none, so a `when = "bound"` step on it is no candidate. Kept like
`hardest`, a miss that left a second target missing would keep a
desecration bound to a target that is no longer the last. An unrevealed
modifier on the item waits for the target of the route's desecration that
is still missing, `hardest` or `last-remaining`, in file order.

**The last-target desecration** (since 0.1.2, issue #32; the spec's
§ "The last-target desecration"). On a rare with no desecrated modifier
(an unrevealed one included) and exactly one target missing, each
state-ordered blueprint places that target by a desecration on its side
and a reveal, not an exalt or an essence. It is three ordinary steps, all bound to
`last-remaining` with `when = "bound"`, so the guide, outcomes and step ids
work as for any step:

- `reveal-last` (goal `reveal`): the reveal with Omen of Abyssal Echoes,
  then a plain reveal;
- `light-last` (goal `remove-desecrated`, guard `desecrated_unwanted =
  true`): Omen of Light with an Orb of Annulment, for a reveal that
  offered no target;
- `desecrate-last` (goal `desecrate`, `side = "target"`, guard rarity
  rare): one alternative, the bone with `side-omen` (Sinistral or Dextral
  Necromancy). A plain bone without the omen could land on the other
  side, so it is never the fallback.

`reveal-last` and `light-last` come before the `remove` step and
`desecrate-last` right after it, before `close`, `slam-open-side` and
`side-slam`; in `magic-augment-essence` and `weapons-physical-generic`
they are in the rare phase. `essence-desecrate-double-slam` adds only
`desecrate-last`, after its own `desecrate`: its `reveal` and `light`
already serve it, and its `hardest` desecration is unchanged (a route that
desecrated for the hardest target has its one desecrated modifier, so the
rule cannot apply after it). `body-armours-single-prefix` (0.1.4) has
only `desecrate-last` too, after its `remove` step, with its own `reveal`
and `light` earlier in the file. An
item with a revealed unwanted desecrated modifier and one target missing
gets `light-last`, then `desecrate-last`.

**The pool condition.** `desecrate-last` is a candidate only when the
item's class has at least one desecrated-section modifier on the target's
side at the item's level, the list the craft window's Desecrated group
shows. Any target on that side then qualifies, normal-pool ones included,
since a reveal may offer ordinary modifiers (`reveal-offers-base`). In the
shipped data every equipment desecrated modifier is level 65; body
armours, boots, gloves, helmets, shields and bucklers have no desecrated
prefix, sceptres none; jewels' are level 1. So the rule passes over an
armour prefix, any sceptre target and any item below level 65, and never
relies on `necromancy-without-pool`.

**Its Fallback line.** When the rule's conditions hold but
`desecrate-last` is no candidate, the step the engine takes after it
carries why (`StepView::instead_of_desecration`), and the app shows it as
that step's Fallback line, `<used, with its omens> instead of a
desecration: <reason>`: `no desecrated <side> modifier on <class> at item
level <n>`, `<names> blocked` (the class's bones, the Necromancy omen), or
the engine's own reason ([`ui-design.md`](ui-design.md) § "Rust-produced
copy"). The steps before it (a reveal, Omen of Light, a removal) clear the
way for it and carry no such line. The desecration's odds are "odds
unknown": it only adds an unrevealed modifier, and whether that becomes a
target is the reveal's chance. Since 0.3.0 the reveal's odds are an
estimate (§ "Odds" below).

**Side rules** (`side = ...`):

| Rule | The side |
|---|---|
| `target` | The bound target's side; unbound, the open side with the most missing targets the step can place there, ties to the side of the first such target in the target list. |
| `close` | The closable side. |
| `blocked` | The blocked side; with two, the larger shortfall first, ties as for `target`. |
| `unwanted` | A `remove-down` step's: a side holding a removable non-target; one whose unfractured modifiers are all non-targets first, then the one with more removable non-targets, then the prefix side. |
| `to-mark` | A `fill` step's (since 1.0.5): the suffix side, where a Bloodforged target needs a suffix to mark, the item has none to give and a slot is free; otherwise none. |
| `safe` | A swap currency's Crystallisation omen (since 1.0.7): the target's side when a removal kept to it takes something and can take no target, else the other side when that one is so, holds no unrevealed modifier the removal could take, and the target's side has a free slot, else the target's side. It names the omen's side alone; the modifier lands on the target's side either way. |

**No unrestricted exalt next to a reserved side.** While both sides are
open and one is reserved, an Exalted Orb of any grade with no side omen
does not fit: it could take the slot the reserved side's target needs, so
the step falls to its next alternative.

**No side Exaltation omen beside a full side** (since 0.2.1, issue #42;
the spec's § "A side Exaltation omen with the other side full"). On an
Exalted Orb of any grade, Omen of Sinistral or Dextral Exaltation,
written literally or resolved from `side-omen`, is left out of the chosen
action when the side it names has a free slot and the other side has
none on the item as the step finds it: the exalt can only land on the
open side, so the omen would be spent for nothing (`open-side-landing`).
A left-out omen is never checked against the blocked list, so a blocked
one passes nothing over, and it gets no fallback line. The landing side,
`greater-omen`, Catalysing and the step's odds are unchanged. This holds
in listed blueprints too; an omen naming the full side itself is kept,
and that exalt does not fit.

**Removals.** A `remove-unwanted` step (usually `side = "blocked"`) tries
its alternatives in order: Chaos Orb with Omen of Whittling only when the
whittle is certain to take a non-target on that side (exactly one
modifier at the lowest modifier level, every level known, a fractured
modifier left out of the count since 1.0.7) and the
annulment it would otherwise take could take a target; since 1.0.7, under
the same condition, the same with `side-omen` (Omen of Sinistral or Dextral
Erasure), which looks at that side's modifiers alone and so is taken only
where the plain whittle is not certain; an Orb of
Annulment with `side-omen` (Sinistral or Dextral Annulment) only when the
other side holds a target; otherwise a plain annulment. A Magic item's
removal has no whittle. A `side = "blocked"` removal is a hit when a
non-target went from a side that was blocked.

**Certain removals first** (since 0.1.4; the spec's § "Certain removals
first"). The next step is the first candidate in file order, unless that
candidate is not a certain removal and a later candidate is a
`remove-unwanted` step whose chosen alternative is certain: every
modifier it may take is a non-target, or its whittle is certain. Then the
first such later candidate goes first, so a removal that cannot cost a
target is never left behind a gamble. Only removals reorder: the
certainty of an add stays in its odds. The preview takes the same pick.
One exception since 1.0.2: a certain flux taken as the first candidate is
not passed over for a later certain removal (below).

**Fluxes in state order** (since 1.0.2; the spec's § "A flux in state
order"). A `convert` step with `bind = "any-remaining"` lists the four
fluxes, Blazing, Chilling, Crackling, Void, and the shipped state-ordered
blueprints whose classes hold resistances carry one before their
`remove` (or `remove-down`) step. Its goal is open while a missing target
it can place is a plain fire, cold, lightning or chaos resistance one of
its fluxes makes. A flux fits when the item holds no modifier of its own
type (it cannot make a second, `flux-one-random`), a missing target is of
that type, and the item holds a plain resistance it converts that is not a
target and not fractured (a fractured one is not altered). Its odds are the
flux's (below): certain with one match or none of the matches a target,
k in n otherwise, unknown beside a fractured match or a modifier of
several resistances. Since 1.0.3 a Void Flux whose spare matches are all
cold resistances of a known tier counts the chaos tier each becomes
(`void-flux-cold-tiers`, simulator): the hits are those at the target's
floor or better, and with none the flux does not fit, the reason naming
the tier it makes and the floor; for every other flux the tier is left
out. Its hit turns the first such match (for that Void Flux, the first
that reaches the floor), in the item's order, into the target at its
floor, in its own slot. A certain flux taken first is not passed over for a certain removal,
which could take the very modifier it would turn. One that may turn a
target names it in the removal's risk form (`Takes a target 1 in 2`), and
the route chance does not follow that miss: the route's chance is unknown,
naming the step. `weapons-physical-generic` has no flux step (no weapon
class holds a resistance in the data), and `fractured-essence-swap` none
either.

**Regal, Alchemy and Chaos in state order** (since 1.0.2; the spec's §
"Regal, Alchemy and Chaos in state order"). Each is listed after the step
it stands in for, so it is taken only where that step is no candidate.
`magic-augment-essence`, `weapons-physical-generic` and
`body-armours-single-prefix` carry a `regal` step right after `essence`
(guarded to a magic item; Perfect, Greater, then plain Regal Orb, no
omen) and an `alchemy` step right after `transmute` (`fill`, guarded to a
normal item). `rare-clean-then-slam` and `close-a-side` end with a
`chaos` step (`add-wanted`, guarded to a rare item; Perfect, Greater,
then plain Chaos Orb, no omen).

- A Regal Orb fits a magic item where a missing target it can place lands
  under the rare caps (`regal-adds-one`), like an exalt. Its odds are the
  add odds a listed route computes for it; its hit makes the item rare
  with that target, and its miss, a non-target, is not followed by the
  route chance.
- An Orb of Alchemy fits a normal item only: what it keeps on a magic one
  is not stated, so there it is refused with that reason. Its odds are
  unknown ("an Orb of Alchemy adds four modifiers at once"); its hit makes
  the item rare with four non-target fillers, two on each side
  (`alchemy-two-two`, not established).
- A plain Chaos Orb fits a rare item when every modifier its removal may
  take (any that is not fractured) is a non-target, and a missing target
  can be added whichever it takes: a free slot on the target's side once
  that modifier is gone, and no family shared with one that stays
  (`chaos-replacement-family`, `chaos-replacement-side`,
  `family-excludes`); a grade with a Minimum Modifier Level only where one
  of those targets reaches it, as for the reroll. Its odds are the listed
  Chaos Orb add odds times its removal's, which is certain; its hit takes
  the first modifier in the safe swap's removal order (fillers last,
  prefixes first) and places the first target it aims at; its miss is
  not followed. Since 1.0.3, on a rare whose only modifier is fractured,
  a Chaos Orb adds one modifier and removes none
  (`chaos-only-fractured-adds`, a simulator reading): it fits for a
  missing target outside the fractured modifier's family whose side has a
  free slot, its odds are the add's alone on the item as it stands, and
  its hit removes nothing. A rare with two or more modifiers, all
  fractured, is still refused ("nothing its removal could take"). A Chaos
  Orb with Omen of Whittling stays a removal, and the reroll's stays the
  reroll.
- A Divine Orb has no state-ordered rule: it serves only a `manual` step,
  and a state-ordered route refuses every `manual` step with "a
  state-ordered route has no rule for a `manual` step".

**Essence swaps** (since 0.1.4, engine-only: the slot model has no step
bound to an essence that swaps; the `swap` step below is its own). A Perfect or special essence
(Hysteria, Delirium, Horror, Insanity, the Abyss, the Breach, the Sanguar and
the Bloodbound Essence) on a rare
removes a modifier, like a Chaos Orb, and adds its own. An `add-wanted`
step whose chosen alternative is one fits when its `essence` binding
names a missing target the essence adds at its floor (the binding is made
on a rare as on a magic item for such a step), the removal's side holds a
modifier a removal may take, and the target's side has room once it has.
The removal's side is the Crystallisation omen's; with none, the side the
essence's modifier belongs to when that side is full
(`essence-full-side-removal`, simulator (Craft of Exile 2), not measured
in game); otherwise either side.
The preview takes the first removable non-target on that side and places
the target, and a swap whose removal is certain counts as a certain
removal above. The engine's `tests/rules.rs` pins the rule over test
blueprints; since 0.2.0 the shipped `fractured-essence-swap` takes one
(`tests/essence_swap.rs`). When the removal may take an unrevealed
desecrated modifier (simulator (Craft of Exile 2), not measured in game,
tried with Essence of Hysteria and Swift Alloy), the step also
carries that modifier's survival, (n-1) in n over the n modifiers the
removal may take, and the step the route takes next if it stays and if it
goes (spec, "The essence swap and an unrevealed modifier"). Its
`essence-crystallised` step, which adds a lost essence modifier back, takes
`side = "safe"` since 1.0.7: the omen of the target's side where a throwaway
and no other target can go there, else the other side's. Alloys and liquid
emotions swap too, on the `swap` step below or in listed order.

**The preview** is the route the craft takes if each step hits, from the
item as it stands: an add places its target (two with Greater), a fill
adds fillers to its side, an essence makes the Magic item Rare with its
target, a desecration leaves an unrevealed modifier waiting for its
target, a reveal places it, and a removal takes the non-target its action
would (a whittle's added modifier is not projected). It stops when no
target is missing. A step may appear twice. The first step's odds are read
off the item; a later step's off the projected item, saying "if the
earlier steps hit".

**Rejections**, after the class and the start: a side whose targets
alone exceed the item's limit as a rare, three unless a line on the item
changes it (`TargetsExceedSlots`), a desecrated target and
no desecrate step, and a route whose hit path cannot finish
(`RouteCannotFinish`: no candidate, a step whose hit changes nothing, or
16 steps without finishing). Last, in either order since 0.1.4,
**`weak-magic-start`** (`WeakMagicStart`): the item is magic, its prefix
is a target (at any tier), a step of the route makes it rare while it is
magic (a Regal Orb of any grade, or a Lesser, plain or Greater essence),
and the prefix's tier is worse than the second-best tier its modifier
rolls on this base at the item's level. The guides send such an item back
for a new base rather than spend an upgrade on it, and the rejection says
so, naming the modifier by its data id: ``the magic item's prefix
`prefix-increased-movement-speed` is T3, below its top tiers at item
level 82 (T1 and T2): a new base is worth more than an upgrade`` (boots'
movement speed reaches T1 at item level 82 and T2 at 65). It does not
apply with no item level, an unknown tier, or a prefix that is not a
target; with one reachable tier, that tier is the top two.

**What the guide does.** The craft window numbers a state-ordered route's
steps in the order this craft takes them; its hit line names the next step
of the preview (or says the craft is done, or, with no preview to read,
that the next step is picked from the item), and its miss line always says
the next step is picked from the item ([`ui-design.md`](ui-design.md)
§ "Rust-produced copy"). The engine's pick is final: the app does not re-decide a whittle or
an annulment by the modifier levels, as it does for a listed blueprint.
Outcomes (hit, miss, unexpected) classify as in listed order.

**The chaos reroll** (the spec's §§ "Chaos reroll" and "Safe swaps"). Two
goals, a side rule, a placeholder and two conditions serve it, each
refused outside state order:

- `remove-down` is a candidate while the item holds at least two
  unfractured modifiers, one of them a removable non-target. Its side rule
  is `unwanted`, its alternatives Orbs of Annulment (with `side-omen`,
  then plain), which fit as `remove-unwanted`'s do; it is certain, and
  goes first, as a removal does.
- `reroll` is a candidate while the item holds exactly one unfractured
  modifier, neither a target nor unrevealed, and a target is missing. Its
  alternatives are Chaos Orbs, best grade first, with no omen (Omen of
  Whittling makes the orb a removal). One fits when it can add a missing
  base-pool target that shares no family with a modifier that stays, on a
  side with a free slot once its removal is made; the removed modifier's
  family may come back (`chaos-replacement-family`,
  `chaos-replacement-side`). A grade with a Minimum Modifier Level fits
  only where one of those targets has a tier at or above its floor at or
  above that level (the engine's floor check), and never on Jewels. Its
  odds are one add onto the item without that modifier, its family
  counted as rollable; a hit places the first such target in target
  order.
- `fracture` in state order is a candidate while no modifier is
  fractured; its Fracturing Orb fits as `fracture_fits` says, and a hit
  fractures the first target it may pick, in the item's order.
- The `swap` step (§ "Placeholders") is not picked by file order. Before
  each pick the route is projected without it, each removal split by what
  it leaves behind, and the swap is the next step when it fits on the
  item as it stands with a certain removal; it waits while a later state
  on any outcome has that, and with none it goes at the fitting state
  with the lowest chance of losing a target, the earliest on a tie. A
  certain swap at the reroll state replaces the Chaos Orb loop there.
  Since 1.0.2 the six other state-ordered blueprints that carry the step
  (§ "Placeholders") have no lowest-loss fallback: with no state where
  its removal is certain, they never take it, and a state where an
  unrevealed modifier waits for the swap's target is no swap state
  (the spec's "Safe swaps", "Only where it is certain").
  Its odds are its removal's (`removal-equally-likely`); under a `forced`
  conflict it takes the conflicting modifier.
  Since 1.0.7 the step has a second alternative, the same currency with the
  Crystallisation omen of the safe side, so a state is certain too where one
  side holds something to take and no target that can go. The plain swap goes
  first wherever its own removal is certain, and with a target that can go on
  both sides no omen is named: it never only lowers a risk. The swap does not
  fit with an omen for the other side while the target's side is full, nor
  with nothing its removal may take. This step leaves an unrevealed modifier
  alone, on every blueprint and whichever target it waits for: the swap does
  not fit where its removal has only one to take, nor with an omen that would
  keep the removal to a side with one. Beside another modifier the plain swap
  may still take it; an essence's or alloy's step says so, with its chance of
  surviving. With the omen blocked, or on a step
  that lists the plain alternative alone, the route is the one from before.
  Since 1.0.7 it also places a target only an essence or an alloy adds, and
  while one is missing the crafted place is kept for it: the step aims at
  nothing else, and an `essence` binding claims no ordinary target (the spec's
  "A target only an essence or alloy adds").
- **A split removal.** An Orb of Annulment of a removal step (not with
  Omen of Light, not a whittle) or a swap's random removal, whose
  possible takes leave different things behind (a modifier sharing a
  family with a missing target's swap currency, or, after a reroll, with
  a missing target a later add must bring), is previewed as one step
  with `outcomes`: each with its `share` (given that it took a
  non-target), what it `leaves`, whether it is `complete`, and the
  steps from there, or its rejection. It is the last step of its list,
  and a swap inside an outcome carries its `reach`, the product of the
  shares on the way to it. Takes that leave the same thing behind keep
  the one fixed take of § "The preview" above.
- Every step of a state-ordered preview says what its hit and its miss
  lead to (`hit`: `next`, `done` or `split`; `miss`: `none`,
  `target-lost`, `repeat`, `filler`, `fractured-non-target` or
  `wrong-reveal`), and the route whether every outcome finishes
  (`complete`). A route of a blueprint with a `reroll` step names the side
  a fractured non-target holds for good (`fractured_slot`), and is
  rejected **`fractured-slot-used`** (`FracturedSlotUsed`) when that
  modifier leaves the targets no room: on its side the targets and it
  exceed the rare limit, or a target shares its family.

After a split removal the guide reads the item again and takes the step
it calls for: the swap where the conflicting modifier went, the Chaos Orb
where it stayed.

**Marks as recovery** (since 1.0.4; the spec's § "Marks as recovery"). A
Forgemark or Bloodmark put in place of a modifier frees the desecrated or
crafted place it held and keeps its slot, so a missed reveal or essence can
be tried again without being removed first. Seven state-ordered blueprints
carry two steps for it (and since 1.0.5 the two of "The last-resort mark"
below; a blueprint has all four or none): `body-armours-single-prefix`, `chaos-reroll`,
`close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`,
`rare-clean-then-slam` and `weapons-physical-generic`.
`fractured-essence-swap` and `chaos-reroll-fracture-first` carry none,
since no mark goes on an item with a fractured modifier
(`bench-mark-limits`), and a listed blueprint may have none.

- **`mark-missed`** (goal `mark`, currency `mark`), directly before the
  `remove-desecrated` step. It is a candidate only while the craft's marks
  switch is on, which is off when a craft starts and which the player turns
  on by taking the offer in the guide; no blueprint key sets it. The item
  must hold no fractured modifier and a missed modifier: a revealed
  desecrated one that is no target, or else a crafted one that is no target
  (never the one Essence of the Abyss adds). A mark currency must fit it,
  its side must keep room for the targets still missing there, and a step of
  the route must be able to add a missing target through the freed place. It
  waits for a same-side exalt as Omen of Light does. Its hit is certain.
- **`forge`** (goal `forge`, currency `forge`), the last step. It is a
  candidate once no target is missing and the item holds a Forgemark or
  Bloodmark, whatever the switch says, and a craft on such an item is done
  only after it. Its hit is certain and final: the item then holds a
  fractured modifier, so nothing on it can be marked again. Since 1.0.5 it
  is a candidate too when every missing target is one a mark on the item may
  become and no other step is left; its odds are then the forge's chance of
  that target, and a miss ends the craft.

**The last-resort mark** (since 1.0.5; the spec's § "The last-resort mark"
and § "A Bloodforged target"). On an ordinary modifier a Forgemark frees no
slot, so all it buys is the forge's random roll there, and a miss leaves a
fractured modifier in it for good. It is therefore a last resort, taken only
where every other way out is blocked or may take a target. Two steps,
directly before `forge`:

- **`mark-last-resort`** (goal `last-resort`, currency `mark`). It is asked
  last, over the step every other rule gives, never by its place in the file,
  and only while the craft's last-resort switch is on. That switch is
  separate from the marks switch, off when a craft starts, and turned on by
  the player taking the offer or choosing a Bloodforged target; no blueprint
  key sets it. It takes the next step's place where a side is blocked and no
  step is left, or where that step is a removal or a swap that may take a
  target. No modifier may be fractured, no missing target may fit a free slot
  of that side, and the side must hold a modifier that is not wanted: never a
  target at its floor, an unrevealed modifier, another mark or the one
  Essence of the Abyss adds. The one that shares a family with the target
  goes first. The target is then *awaited*: still missing, but no slot is
  freed for it, since the mark holds its slot.
- **`fill-to-mark`** (goal `fill`, `side = "to-mark"`), an Exalted Orb of any
  grade with `side-omen`, or an Orb of Augmentation on a Magic item: any
  suffix, for a Bloodvial to replace. Only for a Bloodforged target, when it
  is the one still missing and the item has no suffix to mark.

A **Bloodforged target** is marked for last, by `mark-last-resort` with a
Bloodvial, once every other target is on the item or awaited: from item level
65, one per item, a suffix. No other step places it and no binding names it.
Its forge odds are unknown (`bloodforged-pool`: no weight is known), and on an
amulet the vial follows from the target (`bloodforged-vial-split`). A
modifier of its family on the item keeps the forge from giving it, so such a
suffix is the one marked, and where one stays nothing is marked. A blueprint
without the steps offers no route to a Bloodforged target.

While the item holds one, an annulment, a plain Chaos Orb and a swap's
removal may take it: the step carries that chance (`mark_loss`), it is no
miss, and the route goes on with the slot free. No whittle is taken beside
one (`whittling-beside-mark`), `remove-down` and `reroll` are closed, and a
Fracturing Orb neither counts nor picks it (`bench-mark-unfracturable`). A
Forgemark or Bloodmark the item came with is read as one a step left, but a
bare `Forgemark` above item level 64, except on a Jewel, has an unknown grade:
its forge odds are unknown and no target awaits it. A mark in a wording the
item reader does not know refuses the item.

## Checking a blueprint: `check_blueprints`

```sh
cargo run --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --example check_blueprints -- apps/crafting-helper/blueprints
```

It takes files or folders (a folder means its `.toml` files, sorted by
name), runs the format's checks (`ch-blueprint`) and the data-backed ones
(`ch-engine`: every essence, alloy and liquid id exists for one of the
blueprint's classes), and refuses two files with one `id`. It prints one
`<path>: ok` line per valid file and one line per error, every error in a
file and not just the first:

```text
<path>:<line>:<col>: <message>
```

Line and column count from 1 and point at the value at fault (a syntax
error at the parser's position). For example:

```text
.../many-errors.toml:1:6: id `not-the-stem` is not the file name `many-errors`
.../many-errors.toml:20:6: duplicate step id `slam` (first on line 10)
.../omen-must-fit.toml:17:10: step `slam`: `omen-of-whittling` does not modify `exalted-orb` (it modifies chaos-orb, greater-chaos-orb, perfect-chaos-orb)
```

Since 0.1.4 it also refuses, each at the value at fault:

- **crafted-twice**: a second step that places a crafted modifier with no
  annulment or Chaos Orb step between (§ "One crafted modifier"), at its
  currency: ``step `<id>`: `<currency>` places a second crafted modifier
  after step `<id>`, with no annulment or Chaos Orb between them; an item
  holds one crafted modifier``. Not drawn, in state order, by a step bound
  to `essence` after another step bound to `essence`
  (`fractured-essence-swap`'s `essence-crystallised`);
- **crafted-repeat**: a listed crafted step that is not `manual` with an
  `until`, or whose miss repeats (at its `on_miss`, or at its currency
  when the repeat is the default): ``step `<id>`: a miss repeats by
  default a step that places a crafted modifier; an item holds one, so
  say where a miss goes (`on_miss`)``;
- **jewel-grades**: a Greater or Perfect currency on a blueprint for
  `Jewels` alone (§ "Jewels and Greater or Perfect currencies");
- a `fracture` step whose action cannot fracture, through the existing
  check of a goal the action cannot produce;
- a `relies_on` id outside the spec's table, which since 0.1.4 also
  holds `abyss-mark-unfracturable`, `full-desecration-same-side` and
  `essence-full-side-removal`, since 0.2.0 `lord-with-side-omen`,
  `lord-omen-classes` and `catalysing-with-side-omen`, and since 1.0
  `unrevealed-unfracturable` (a simulator reading, not measured in game) and
  `fracture-count-excludes-unfracturable` (§ "The seed blueprints"). Since
  1.0.3 `abyss-mark-unfracturable` is refuted and no longer an id
  `relies_on` may name; `abyss-mark-fracturable` (a simulator reading)
  took its place, and `chaos-only-fractured-adds` and
  `void-flux-cold-tiers` (both simulator readings) joined it. Since 1.0.7 it
  holds `whittling-skips-fractured`, `whittling-tied-level`,
  `whittling-with-erasure`, `catalysing-favour` and
  `catalyst-quality-per-use` too (all simulator).

Since 1.0 it also refuses, each with its reason:

- a class the game no longer has (the old shield class), and a currency no
  route may use: Sanguar Resin, Thread and Oil on
  any goal, and any other Forgemark or Bloodmark currency on a goal but
  `mark` (until 1.0.4, on that one too) and `last-resort` (since 1.0.5);
- **permanent-crafted**: a crafted currency or a Fracturing Orb after a
  Breach or Contempt step (§ "One crafted modifier");
- an `essence` binding that can never bind: a step whose essences add, on
  every class of the blueprint, a modifier no target can name.

Since 1.0.4 it also refuses a `mark` or `forge` step in a listed blueprint,
and one with a `side` or a `bind`; since 1.0.5 a `last-resort` step the same
way, and `side = "to-mark"` on any goal but `fill`.

Since 1.0.7 it also refuses `side = "safe"` on any goal but `add-wanted`,
beside a currency that is no swap currency, and on a step that names no
`side-omen`; and on a `swap` step, an omen by its own name, `side-omen` on the
first alternative, `side-omen` without `side = "safe"`, and any alternative
beside the plain one but `swap` with `side-omen`.

Since 0.2.0 (issue #40) it also refuses **lord-omen**: `lord-omen` on a
currency other than the `desecrate` placeholder, at the omen
(``step `<id>`: `lord-omen` on `<currency>`; it is for `desecrate` ``),
or beside an explicit lord omen on one action, at the action's currency
(``step `<id>`: `lord-omen` beside `omen-of-the-sovereign` on one
action``).

The test blueprints under `ch-blueprint`'s `tests/fixtures/invalid/`
(`crafted-twice.toml`, `crafted-repeat.toml`, `jewel-grades.toml`,
`fracture-currency.toml`, `lord-omen.toml`) pin each line and column.

It exits 0 when every file is valid, 1 on any error and 2 with no argument.
The shipped blueprints are embedded in the app at build time, so a new or
changed file also needs `cargo test --manifest-path
apps/crafting-helper/Cargo.toml --locked -p ch-engine --test shipped`
(`every_shipped_blueprint_validates_and_resolves`).

## Outcomes: hit, miss and unexpected

After each step you copy the item again; the engine compares the item
before and after, on their modifiers joined to the data, and says one of:

- **Hit**: the step's goal is met (table above) and no target was lost. The
  guide takes `on_hit`.
- **Miss**: the change fits what the currency does, but the goal is not
  met. A target that came in below its floor is a miss, and counts as
  unwanted for a later removal. The guide takes `on_miss`.
- **Unexpected**: the change is not one the step's currency can make. The
  guide stops and asks you to plan again. That is when the item's class,
  base type or item level changed; it became corrupted, mirrored or
  unidentified; a fractured modifier changed; a new modifier does not join
  the data (an essence's, alloy's or liquid's own modifier excepted, and a
  Breach or Contempt one may arrive fractured); the
  number of modifiers added and removed, or the rarity change, does not fit
  the currency (an Exalted Orb adds one, two with Omen of Greater
  Exaltation; a Chaos Orb, Perfect essence, liquid or flux removes one and
  adds one; an annulment removes one, two with Omen of Greater Annulment;
  a Regal Orb or a Lesser, plain or Greater essence makes a Magic item Rare
  with one more; a desecration adds one unrevealed modifier; a reveal turns
  the unrevealed one into a desecrated one on the same side; a Fracturing
  Orb fractures one modifier and changes nothing else; since 1.0.4 a `mark`
  step takes the planned modifier and leaves one mark on its side, and a
  `forge` step turns every mark into a fractured modifier, side for side,
  where one that does not join the data is accepted only in a Bloodmark's
  place, and since 1.0.5 a miss when a target the forge was asked for did not
  come); or a side
  omen's side is not the side that changed. After a `manual` step only the
  first group counts (class, base type, item level, corrupted, mirrored,
  unidentified): any change to the modifiers fits it.

Every outcome lists the targets gained, the targets lost, and the targets
that came in below their floor.

**Odds** are one step's rough chance, never a simulation: a known percent
with its basis ("9000 of 63700 weight"), or `unknown` with the reason.
Unknown for every jewel (no spawn weights), for a desecration (it only
adds an unrevealed modifier), and for a whittle when two modifiers tie for
the lowest level. An essence, alloy or liquid's add is certain.

**Where the weights come from** (since 1.0). poe2db still shows its numbers
from before 1.0, so a basis that counts them says `pre-1.0 weights from
poe2db` with the fetch date; whether they still hold is not established. On a
class 1.0 added it says `weights from poe2db` without the "pre-1.0"; Daggers
are the only one poe2db weighs, since 2026-12-24. A
new or moved modifier has only the site's placeholder 1 there, which is no
weight. An add's chance divides by the whole pool, so one modifier without a
weight leaves every chance in that pool unknown, and the reason names one.
In poe2db's data of 2026-12-24 both sides are fully weighted on boots, helmets,
bucklers, daggers and the body armours without energy shield; the prefixes alone also
on rings, amulets, gloves, quivers, the other body armours but the
three-stat one, and the martial weapons from before 1.0; the suffixes alone on belts and foci.
On the other six new classes nothing is. Craft of Exile 2's weights fill every
one of these gaps, row by row, and replace 41 of poe2db's on rings and amulets
that the notes of the game's patch 1.0.1 show to be out of date (`weight-overrides.json`,
[ADR 0002](../adr/0002-crafting-helper-weight-sources.md)), so today only a
jewel's or a desecrated pool is without weights. `hardest` counts an unknown
chance as the hardest and takes the first such target in the order given, so
where the chances are unknown the order you list the targets in decides.

**A flux** (since 1.0) converts one matching resistance, picked at random
(`flux-one-random`, documented), so its odds are known: 100% where every
resistance it may take gives the target (one that matches, or several and
none of them wanted); the share of unwanted ones where a wanted one matches
too, each taken as equally likely (simulator (Craft of Exile 2), not measured
in game). The step is skipped when the flux's own resistance is on the item,
since it cannot make a second one. Unknown with a desecrated or other
modifier of several resistances, or a fractured matching one, on the item:
whether the flux counts those is not established. Since 1.0.3 a Void Flux
on cold resistances of a known tier counts the chaos tier each becomes
(`void-flux-cold-tiers`, simulator (Craft of Exile 2), not measured in
game): one below the target's floor is no hit, and the basis names each
cold tier and the chaos tier it becomes. Every other basis says which
mapping is not recorded, so the tier it lands at is not counted.

Since 0.3.0 (issue #49) a reveal's odds are an **estimate**, from the
spec's § "Reveal odds": on the side of the unrevealed modifier (in a
listed preview, the one side every aim is on), one option is one of the
class's exclusive modifiers there at the item's level, each taken as
equally likely, and the other two are drawn like an Exalted Orb over the
side's ordinary pool; with no exclusive modifier on that side, all three
are; Omen of Abyssal Echoes counts as one reroll. The odds are known, with
a basis that says `an estimate` and names the not-established facts it
`rests on` (`reveal-exclusive-row` always; `reveal-ordinary-exalt-weights`,
`exclusive-weights-unknown` and `necromancy-without-pool` where they
apply; since 1.0.2 `ancient-bone-reveal-level` when the bone the route
names for the desecration is an Ancient one and an ordinary aim counted,
its draws then at level 40 or above). They stay unknown where an ordinary aim's Exalted Orb odds are (a
jewel, or a side with a modifier that has no real weight), and when the side is not known before the desecration. Routing
does not use the estimate: `hardest` still counts a desecrated-pool target
as unknown.

Since 0.1.4:

- **A certain add shows as certain, weights or not.** When an add's
  exclusions (the family already on the item, the side omen, the Minimum
  Modifier Level) leave the target alone in the pool and every one of its
  tiers counts at the floor, the step is certain to hit; when they leave
  the target out and a weight is missing, it is certain not to. So an
  isolation reads 100% on a jewel or a placeholder weight too.
- **An essence swap's odds** (a Perfect or special essence on a rare) are
  its certain add times its removal's share of non-targets, over the
  removal's side (§ "State-ordered blueprints", "Essence swaps"), and
  100% when every modifier the removal may take is a non-target.
- **A Fracturing Orb** works, since 1.0, on an item with no fractured
  modifier and at least four it can fracture (`fracture-four-mods`,
  documented). A desecrated modifier cannot be fractured (documented); an
  unrevealed one cannot either (`unrevealed-unfracturable`, simulator (Craft
  of Exile 2), not measured in game); that neither counts towards the four
  is how the routes count, not established
  (`fracture-count-excludes-unfracturable`). The Mark of the Abyssal Lord
  (Essence of the Abyss's modifier) counts and may be picked like any other
  modifier (`abyss-mark-fracturable`, simulator (Craft of Exile 2), not
  measured in game; since 1.0.3). With fewer than four the step does not
  fit, and the reason names what was left out. Its **odds** are the share
  of targets among those modifiers, each as likely, the mark included: one
  target among four is one in four.
- **A desecration on a full side** (listed order; state order never takes
  one) shows the odds of its removal: the share of non-targets among the
  side's modifiers a removal may take, resting on
  `full-desecration-same-side` and `removal-equally-likely`, and not
  counting the reveal's own chance.

## The seed blueprints

Nineteen blueprints ship, each a paraphrase in our own words of the
source it names, never a sentence of it:

- four state-ordered ones from published 0.5 crafting guides (their URLs
  and "fetched 2026-10-29" are in each `source`);
- seven listed ones from the owner's Discord paste of 2026-10-28
  (`gloves-crit-melee` retired with 1.0 and shipped again since 1.0.2); see
  [`crafting-mechanics.md`](crafting-mechanics.md) § "Crafting patterns
  seen";
- since 0.1.4 (issue #35), four from the Mobalytics and maxroll crafting
  guides: two state-ordered, `weapons-physical-generic` and
  `body-armours-single-prefix`, which start from a normal or magic item,
  and two listed, `fracture-first` and `full-rare-desecration-rescue`,
  which start from a rare. The Mobalytics pages' URLs and "fetched
  2026-10-30" are in each `source`; maxroll's page is "reviewed
  2026-10-30 (issue #35)";
- since 0.2.0, one state-ordered from the owner's statement of 2026-10-30,
  `fractured-essence-swap`, which starts from a rare whose full side holds
  a fractured modifier;
- since 0.2.0 (issue #40), one listed from the domistae PoE2 Crafting
  Codex, `jewellery-catalyst-exalt`, for rings and amulets (Jewels too
  since 1.0.2, with the Refined catalysts) (its URL with
  `#tricks` and "fetched 2026-10-30" are in its `source`);
- since 1.0, two state-ordered from the slot model's spec
  (docs/models/crafting-slots-spec.md, "Chaos reroll"), after the
  Mobalytics Fracturing Orbs guide's annul-and-Chaos loop:
  `chaos-reroll` and `chaos-reroll-fracture-first`, for all 28 classes the
  data holds, the new weapon classes and Jewels included. They rank after
  every other route of the same item, though since 1.0.2 the six bone
  routes name every class too: routes sort by whether the blueprint has a
  `reroll` step (those last), then by whether it adds targets only by an
  essence and no essence step of its runs on the item (those before the
  reroll routes, after the rest), then by the number of classes it names
  (fewest first), then by load order (file name).

Since 0.2.0 every shipped desecration that carries `side-omen`, on a
blueprint with a weapon class, Amulets or Rings, carries `lord-omen` too
(§ "Placeholders"), and those blueprints rely on `lord-with-side-omen` and
`lord-omen-classes`. So does the plain-bone alternative after it, in
`rings-resist-whittle` and `essence-desecrate-double-slam`, alone: with
the Necromancy omen blocked, a lord's target still gets its lord's omen.

Since 1.0.4 seven of the state-ordered ones carry `mark-missed` and `forge`
(§ "State-ordered blueprints", "Marks as recovery"), and since 1.0.5
`mark-last-resort` and `fill-to-mark` ("The last-resort mark"), which the
table below leaves out; `ch-engine`'s `tests/mark_routes.rs`,
`tests/last_resort.rs` and `tests/bloodforged.rs` walk them, and
`tests/slots.rs` holds five of the seven to the slot model's
`marks-cases.json` and `last-resort-cases.json`.

Each is walked on a hit path and a miss path in `ch-engine`'s tests
(`tests/seeds_v2.rs` for the first state-ordered four,
`tests/seeds_guides.rs` for the four from the guides, with a third walk
each, `<id>_start_refuses`, for the item it turns away;
`tests/seeds_codex.rs` for `jewellery-catalyst-exalt`, also with its
`_start_refuses`; `tests/seeds_gear.rs` and `tests/seeds_jewels_weapons.rs`
for the rest). `tests/lord_omen.rs` pins `lord-omen` on the shipped
desecrations.
The first four state-ordered ones are also held to the slot model on the
spec's representative crafts by the parity test (`tests/slots.rs`, over
`tests/items/slots/cases.json`). The two state-ordered guide blueprints
are not in the model's cases: they use only rules the cases already pin,
and `tests/seeds_guides.rs` pins them (the spec's § "Not covered");
`fractured-essence-swap` is not in them either, and `tests/essence_swap.rs`
plans it on a ring, a quiver and a Dusk Ring. The two chaos reroll
blueprints are held to the model on its reroll cases by their own parity
test (`tests/reroll.rs`, over `tests/items/slots/reroll-cases.json`), at
every depth of a split removal's outcomes.

The first state-ordered four cover every equipment class from before 1.0
(not jewels). None names a Homogenising omen, Omen of Greater
Annulment or a Fracturing Orb. An Erasure omen goes only beside Omen of
Whittling, as the second alternative of their `remove` step (since 1.0.7),
and a Perfect essence or an alloy only as their `swap` step's currency, for a
target nothing else adds. Since 0.1.2 each state-ordered blueprint also places
the last missing target on a rare with no desecrated modifier by a desecration
and a reveal (§ "State-ordered blueprints", "The last-target desecration"),
which the table below leaves out.

Every shipped blueprint places at most one crafted modifier
(§ "One crafted modifier"). The audit of 2026-10-30 found two that did
not: `boots-runic-ward` lost its Essence of Horror step (below) and
`weapons-alloy-budget` was retired.

**What 1.0 changed.** Every blueprint that named the old shield class names
`Tower Shields`, `Crest Shields` and `Targes` now ("every equipment class
from before 1.0" below counts them). The new weapon classes, `One Hand
Swords`, `Two Hand Swords`, `Daggers` and `Traps`, were in no blueprint but
the Chaos reroll's until 1.0.2: every blueprint for weapons desecrates, and
which bones cover the new weapons was not established. Since 1.0.2 the six
bone routes name them, and Jewels. That a jawbone desecrates them
(`jawbone-new-weapons`) was the owner's word then and is documented since the
game's patch 1.0.1, whose notes say that the lord omens work on them; the lord
omens cover them since 1.0.7 (`lord-omen-classes`). `fracture-first`,
`jewels-three-one-side` and `rings-flat-attack` were reworked and two
blueprints retired (both below).

| id | source | classes | the route |
|---|---|---|---|
| `close-a-side` | maxroll's "How to Craft", method 3; the domistae codex | all 28 classes of the data (since 1.0.2; every equipment class from before 1.0 until then) | From a rare with a closable side, or with one side open: remove a blocker (a certain whittle, since 1.0.7 with an Erasure omen where only that makes it certain, else an annulment, side-restricted when the other side holds a target); close the finished side with cheap side-restricted exalts (two at a time with Greater Exaltation where two slots are free); slam the one open side with no side omen; otherwise a side-restricted slam per target. Since 1.0.2 a target's swap currency, only where its removal is certain. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. Since 1.0.2 a plain Chaos Orb, last, where every modifier it may remove is no target. |
| `essence-desecrate-double-slam` | timesaver's 0.5 guide; the domistae codex; maxroll and Mobalytics (methods 2 and 4) | all 28 classes of the data (since 1.0.2; every equipment class from before 1.0 until then) | From a magic item an essence binds on, or a rare: the essence; a desecration for the hardest target on its side (Sinistral or Dextral Necromancy), revealed with Abyssal Echoes; a wrong reveal taken off with Omen of Light; a removal when a side is blocked; then side-restricted Perfect exalts, with Greater Exaltation where two fit. Since 1.0.2 a target's swap currency, only where its removal is certain. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. |
| `magic-augment-essence` | maxroll's "How to Craft", method 1 | all 28 classes of the data (since 1.0.2; every equipment class from before 1.0 until then) | From a normal or magic item: transmute; annul a wrong modifier on the magic item (side-restricted when the other side holds a target); augment; an essence that makes it rare with a third target; then removals and side-restricted slams. Since 1.0.2 a target's swap currency once rare, only where its removal is certain. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. Since 1.0.2 an Orb of Alchemy where no transmutation fits (its four modifiers projected as two a side, `alchemy-two-two`), and a Regal Orb where no essence adds a target. |
| `rare-clean-then-slam` | issue #28; maxroll and the domistae codex (method 2's clean-up, method 3's side restriction) | all 28 classes of the data (since 1.0.2; every equipment class from before 1.0 until then) | From a rare with any number of targets, a dropped one included: clean the blocked side (a certain whittle, since 1.0.7 with an Erasure omen where only that makes it certain, else an annulment, side-restricted when the other side holds a target) until each side has a free slot per missing target, then side-restricted slams. Since 1.0.2 a target's swap currency, only where its removal is certain. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. Since 1.0.2 a plain Chaos Orb, last, where every modifier it may remove is no target. |
| `rings-resist-whittle` | post 10 | Rings | Chaos Orbs, then whittling until one target is left, then a desecration for the last, with the Necromancy omen of its side (since 0.2.0; the plain bone when that omen is blocked, with the lord's omen alone for a lord's target). |
| `rings-flat-attack` | post 11 | Rings | Attack quality raised first (manual: Essence of the Breach, then catalysts up to the ring's cap), Chaos Orbs until two flat attack damage prefixes are on, then whittling for the resistance suffixes. Reworked for 1.0: the Breach modifier is permanent and keeps the third prefix slot, so a third flat target is refused and the post's last slam is left out. |
| `weapons-physical-generic` | Mobalytics' SSF crafting guide, "Generic Phys Weapon" | Bows, Crossbows, One Hand Maces, Quarterstaves, Spears, Talismans, Two Hand Maces (the classes with both increased Physical Damage and a Greater Essence of Abrasion for flat physical damage) | State-ordered, from a normal or magic weapon: transmute and augment (Perfect first), annulling a wrong modifier, until the increased Physical Damage prefix is a top-two tier (a weaker one is sent back, `weak-magic-start`); Greater Essence of Abrasion as it turns rare, its one crafted modifier; a Greater, then plain, Exalted Orb with Omen of Greater Exaltation and the side omen for two suffixes; the last target by desecration. The guide's closing Perfect Essence of Battle would be a second crafted modifier and is left out. A weapon whose targets give Abrasion nothing to add cannot finish here; `magic-augment-essence` takes any essence. Since 1.0.2 a target's swap currency, only where its removal is certain. Since 1.0.2 an Orb of Alchemy where no transmutation fits (its four modifiers projected as two a side, `alchemy-two-two`), and a Regal Orb where no essence adds a target. |
| `body-armours-single-prefix` | Mobalytics' Lightning Arrow crafting guide, the body armour, without Homogenising | Body Armours | State-ordered, from a normal or magic armour: a top single-stat defence prefix by transmute and augment (a weaker one is sent back, `weak-magic-start`); a Greater Essence of Insulation, Thawing or Grounding; a desecration on the hardest target's side (the suffixes), left unrevealed; with only the prefixes open, a Greater, then plain, Exalted Orb with Omen of Greater Exaltation and no side omen lands two prefixes (the isolation); the reveal, Omen of Light for a wrong one, a removal, the last target's desecration and side slams. Since 1.0.2 a target's swap currency, only where its removal is certain. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. Since 1.0.2 an Orb of Alchemy where no transmutation fits (its four modifiers projected as two a side, `alchemy-two-two`), and a Regal Orb where no essence adds a target. |
| `fractured-essence-swap` | the owner's statement of 2026-10-30 | Amulets, Belts, Body Armours, Boots, Bucklers, Foci, Helmets, Quivers, Rings, Tower Shields, Crest Shields, Targes (the classes where a target can be what Essence of Hysteria adds), and since 1.0.2 Gloves, Wands, One Hand Maces, One Hand Swords, Daggers, Sceptres, Spears, Bows, Staves, Two Hand Maces, Two Hand Swords, Quarterstaves, Crossbows, Talismans and Traps (27 in all: the classes where a target can be what Essence of Hysteria, Essence of Horror or a Perfect essence adds, an essence-only target among them) | State-ordered, from a rare whose side is full and holds a fractured modifier: the essence that adds the target (Essence of Hysteria; since 1.0.2 also Essence of Horror and sixteen Perfect essences, each aimed at a modifier only it adds) adds its target to that side, removing one of the side's other modifiers (never the fractured one), so the add is certain when only throwaways are left to take; a Dusk or Gloam Ring needs only one. When an unrevealed desecrated modifier is there, the step gives its survival ((n-1) in n) and the next step on each outcome: if it stays, the reveal (Abyssal Echoes; Omen of Light for a wrong one); if it goes, an annulment confined to the full side (Sinistral or Dextral Annulment; it may take the essence's modifier, and since 1.0.2 the step `essence-crystallised` then adds it back with the same essence and a Crystallisation omen (since 1.0.7 `side = "safe"`: the target's side where a throwaway and no other target can go there, else the other side where that is so and no unrevealed modifier can go), which removes only from the omen's side; it is listed before the annulment, since the first certain removal in file order is taken), the last target's desecration with its side's Necromancy omen, and the reveal. Since 1.0.2 the route's chance follows a miss through the side-only recovery: a removal that takes a target is followed by an annulment of that side only and the step that adds the target again, and a removal may also take a revealed desecrated non-target (`essence-takes-desecrated`), both counted in the chance and the uses. |
| `jewellery-catalyst-exalt` | the domistae PoE2 Crafting Codex (its catalyst section, workflow note and fourth trick) | Amulets, Rings, and since 1.0.2 Jewels (the Refined catalysts; not Belts, which a plain catalyst does not fit by the documented reading) | Listed, from a rare whose every modifier is a target, no side blocked: the catalysts of the kind the hardest missing target is, up to the quality cap (manual: the helper reads no quality; since 1.0.7 the step names the catalyst and how many it takes on average); a Greater Exalted Orb with Omen of Catalysing Exaltation and that target's side Exaltation omen (the plain Exalted Orb the same way when the Greater is blocked, the Greater with the side omen alone when Catalysing is); a miss is annulled on its side (Sinistral or Dextral Annulment) and the catalysts come again. It ends when that target lands; plan again for the next. Since 1.0.7 its odds count the catalyst's favour at 20% quality, on a ring or an amulet; on a jewel, and for a target no catalyst favours, they are the plain slam's with a note that says why. On a jewel the Greater orb is never offered, so the slam is the plain Exalted Orb with Catalysing. As a three-class blueprint it is offered before the many-class routes. |
| `fracture-first` | Mobalytics' SSF crafting guide (Fracturing Orb with Essence of the Abyss) and its Fracturing Orbs guide | all 28 classes of the data (since 1.0.2; every equipment class from before 1.0 until then) | Listed, from a rare with exactly four modifiers, none fractured, at least one a target: the Fracturing Orb, one in four for a single target (fracturing anything else gives the item up); annulments down to the fractured target and one more; Chaos Orbs until a second target; a desecration for the hardest target on its side, revealed with Abyssal Echoes, a wrong reveal lit off and the bone used again; side-restricted Perfect exalts (since 1.0.2 a plain Exalted Orb as each slam's second alternative, which a jewel takes). Reworked for 1.0: the guides' Essence of the Abyss before the orb is gone; since 1.0.3 its mark counts and is picked like any other modifier (`abyss-mark-fracturable`), so the essence gains nothing: one target among four is one in four with or without it. The guides' Crystallisation omen to guard the target, and their closing filler and Perfect essence, are left out too (§ "What a blueprint cannot say"). |
| `full-rare-desecration-rescue` | maxroll's "How to Craft", its rescue of boots with no movement speed | all 28 classes of the data (since 1.0.2; every equipment class from before 1.0 until then) | Listed, from a rare with six modifiers and exactly one target missing, no desecrated modifier: a bone with the missing target's side Necromancy omen takes a random modifier off that full side (losing a target gives the item up); the reveal with Abyssal Echoes; a wrong reveal taken off with Omen of Light and the bone used again. |
| `gloves-crit-melee` | post 9 | Gloves | Critical damage from Essence of Hysteria, used once (a miss goes on: an item holds one crafted modifier), a desecrated prefix that blocks a common family while the prefixes are slammed, then desecrated suffixes until attack speed. Since 1.0 critical damage no longer rolls on gloves, so the target is the modifier only Essence of Hysteria adds there, an essence-only target (1.0.2; retired with 1.0, shipped again). |
| `amulets-resist-spirit` | post 14 | Amulets | Resistances turned into the wanted elements with fluxes, each used while only one resistance can match, a desecrated blocker suffix for two Perfect Exalted Orbs, then a desecrated Spirit modifier. |
| `chaos-reroll` | the slot model's spec, "Chaos reroll" and "Safe swaps"; the Mobalytics Fracturing Orbs guide's annul-and-Chaos loop | all 28 classes of the data | State-ordered, from any rare (a bought base with a fractured target, say): annul down to one unfractured modifier beside the fractured one (the side holding only non-targets first, side-restricted when the other side holds a target); Chaos Orbs, best grade first, until that one is a target; a target's swap currency where its removal can take no target, in place of the Chaos Orb loop there, the preview split into each outcome where an annulment may leave the swap's conflict behind; then `rare-clean-then-slam`'s removals, side slams and last-target desecration. A fractured non-target's side is named, and the route refused (`fractured-slot-used`) when it leaves the targets no room. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. |
| `chaos-reroll-fracture-first` | the same | all 28 classes of the data | State-ordered, from a rare with no fractured modifier where a Fracturing Orb fits and a target is among what it may pick: the orb first (one in the number it can pick per target; a miss fractures a non-target, `chaos-reroll`'s third start), then as `chaos-reroll`. Since 1.0.2 a flux (Blazing, Chilling, Crackling or Void) turns a resistance that is no target into a missing resistance target, listed before the removals. |
| `jewels-three-one-side` | post 6 (post 5's note in `notes`) | Jewels | A Contempt liquid for one more slot, three targets on that side, the third from a desecration, then one target on the other side. Reworked for 1.0: the Contempt modifier is permanent, so the post's removal of it and its final liquid are left out. |
| `caster-cast-speed` | post 13 | Wands, Staves, Foci | Cast speed from the Transcendent Alloy, a desecration holding a slot while a Perfect Exalted Orb adds two, then the last desecration. |
| `boots-runic-ward` | post 8 | Boots | From fractured movement speed: Runic Ward (the Sovereign Alloy over a filler prefix, manual), both attributes by Chaos Orb and desecration, the runes (manual). Since 0.1.4 without the post's Essence of Horror (augment effect) and its filler: the alloy is the item's one crafted modifier. |

Since 1.0.7 the slams of six of them (`side-slam` in `close-a-side`,
`essence-desecrate-double-slam`, `magic-augment-essence`,
`rare-clean-then-slam`, `chaos-reroll` and `chaos-reroll-fracture-first`, and
`slam-open-side` in `close-a-side`) list three alternatives first: a Perfect, a
Greater and a plain Exalted Orb with Omen of Catalysing Exaltation. They are
read only on a ring or an amulet, only while the craft is planned for that
orb, and only with a usable catalyst for a target the slam can place; anywhere
else the step reads its other alternatives as if the three were not there. Which
orb, if any, is a choice by price, made per route when it is planned
([`crafting-slots-spec.md`](../models/crafting-slots-spec.md) § "Catalysing
Exaltation in state order").

Steps that rest on a mechanic the docs mark not established (how a flux
other than a Void Flux on a cold resistance maps a tier, rune sockets, which
side a Contempt modifier
lands on) are kept, and their catalyst and rune steps are `manual`. Each
blueprint's `notes` names what it rests on, but the craft window does not
show `notes`: the caveats live in the blueprint file and in this guide.

What each blueprint relies on (`relies_on`; each fact is labelled in the
spec's facts table, which names its source: not established, or since
1.0 a simulator reading where Craft of Exile 2 answered it, which the
owner's rule of 2026-12-21 counts as the game's behaviour; its
§ "Which blueprint relies on which not-established fact" is the same
list). "The first four" are `close-a-side`,
`essence-desecrate-double-slam`, `magic-augment-essence` and
`rare-clean-then-slam`:

| Fact | What the route assumes | Relied on by |
|---|---|---|
| `greater-with-side-omen` | Greater Exaltation with a Sinistral or Dextral Exaltation omen adds two modifiers, both on that side. | the first four, `weapons-physical-generic` |
| `greater-needs-two-free` | Greater Exaltation needs two free slots (on the restricted side, with a side omen). | the first four, `weapons-physical-generic`, `body-armours-single-prefix` |
| `open-side-landing` | An exalt or augment with no side omen, on an item whose other side is full, lands on the open side; since 0.2.1 (issue #42) the engine leaves a side Exaltation omen out of an exalt whose other side is full, so every blueprint with a side-omened exalt relies on it. | the first four, `weapons-physical-generic` (its augment, and its side-omened exalts), `body-armours-single-prefix` (its isolating Greater exalt), and the listed `amulets-resist-spirit`, `boots-runic-ward`, `caster-cast-speed`, `fracture-first`, `gloves-crit-melee`, `jewellery-catalyst-exalt`, `rings-flat-attack` |
| `whittling-mod-level` | Whittling takes the modifier with the lowest modifier level: simulator (Craft of Exile 2), not measured in game (since 1.0.7). | the first four, `chaos-reroll` and `chaos-reroll-fracture-first` |
| `omens-active-before-use` | A Necromancy omen must be active before the bone, Abyssal Echoes before the reveal. | all four state-ordered ones of 0.1.1 (the other three since 0.1.2's last-target desecration), the four of 0.1.4, `fractured-essence-swap`, and `jewellery-catalyst-exalt` (its Catalysing and side omens before each slam) |
| `necromancy-without-pool` | What Sinistral Necromancy does on a class with no desecrated prefixes: a reveal of ordinary prefixes, by the wiki's observation (reviewed 2026-10-31), untested here. | `essence-desecrate-double-slam`, `full-rare-desecration-rescue` |
| `removal-equally-likely` | Each modifier a random removal may take is equally likely to go. | `full-rare-desecration-rescue`, `fractured-essence-swap` (the unrevealed modifier's survival and the annulment's odds); since 1.0.2 the first four, `weapons-physical-generic` and `body-armours-single-prefix` (the removals split before their safe swap) |
| `abyss-mark-fracturable` | The Mark of the Abyssal Lord (Essence of the Abyss's modifier) counts towards the four modifiers a Fracturing Orb needs and may be picked like any other (simulator (Craft of Exile 2), not measured in game). | `fracture-first`, `chaos-reroll-fracture-first` |
| `unrevealed-unfracturable` | A Fracturing Orb cannot pick an unrevealed modifier: simulator (Craft of Exile 2), not measured in game. | `fracture-first` |
| `fracture-count-excludes-unfracturable` | A modifier the orb cannot fracture does not count towards its four. | `fracture-first` |
| `full-desecration-same-side` | A desecration with a side's Necromancy omen, on an item whose side is full, removes its random modifier from that side: simulator (Craft of Exile 2), not measured in game (since 1.0.3). | `full-rare-desecration-rescue` |
| `essence-full-side-removal` | A Perfect or corrupted essence with no Crystallisation omen, whose modifier's side is full, removes from that side: simulator (Craft of Exile 2), not measured in game. | `fractured-essence-swap`; since 1.0.2 the first four, `weapons-physical-generic` and `body-armours-single-prefix` (their safe swap) |
| `essence-takes-desecrated` | An essence swap's removal may take a revealed desecrated modifier on its side, as it may take an ordinary one (the owner's account of 2026-12-18, not established); the route chance follows both takes, while the preview shows one. | `fractured-essence-swap` |
| `crystallisation-special-essences` | Omen of Sinistral or Dextral Crystallisation keeps the removal of Essence of Hysteria, Delirium, Horror, Insanity or the Breach on the omen's side, as it does for a Perfect essence: simulator (Craft of Exile 2), not measured in game (since 1.0.7); for Essence of the Sanguar and Bloodbound Essence, not tried, it is our reading. | `fractured-essence-swap` (its `essence-crystallised` step with Essence of Hysteria or Horror), `gloves-crit-melee` (its `hysteria` step); since 1.0.7 the first four, `weapons-physical-generic`, `body-armours-single-prefix`, `chaos-reroll` and `chaos-reroll-fracture-first` (their safe swap with an omen) |
| `lord-with-side-omen` | A lord omen and a Necromancy omen on one desecration both apply: the modifier is that lord's, on that side. | every blueprint whose desecration carries `lord-omen`: the first four, `amulets-resist-spirit`, `caster-cast-speed`, `fracture-first`, `fractured-essence-swap`, `full-rare-desecration-rescue`, `rings-resist-whittle`, `weapons-physical-generic` |
| `lord-omen-classes` | The lord omens work on the jawbone classes but Quivers, Amulets and Rings; Belts and Quivers take none. For the swords, Daggers and Traps the notes of the game's patch 1.0.1 say so; open is whether a Belt or a Quiver takes one. | the same eleven |
| `catalysing-with-side-omen` | Omen of Catalysing Exaltation and a side Exaltation omen on one exalt both apply: simulator (Craft of Exile 2), not measured in game (since 1.0.7). | `jewellery-catalyst-exalt`, and since 1.0.7 `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam` |
| `fracture-equally-likely` | A Fracturing Orb picks each modifier it can fracture with equal chance: simulator (Craft of Exile 2), not measured in game. | `fracture-first` (since 1.0.2), `chaos-reroll-fracture-first` |
| `fracture-any-class` | No class the helper covers is unfracturable: simulator (Craft of Exile 2), not measured in game. | `fracture-first` (since 1.0.2, when it names every class), `chaos-reroll-fracture-first` |
| `rare-jewel-two-two` | A rare jewel holds at most two prefixes and two suffixes. | every route that names Jewels: the first four, `fracture-first`, `full-rare-desecration-rescue`, `jewellery-catalyst-exalt` (since 1.0.2), and the two chaos reroll blueprints |
| `alchemy-two-two` | An Orb of Alchemy's four modifiers on a normal item are two prefixes and two suffixes; the game picks them by weight and the split is not stated. | `magic-augment-essence`, `weapons-physical-generic` and `body-armours-single-prefix` (their `alchemy` step, since 1.0.2) |
| `chaos-only-fractured-adds` | On a rare whose only modifier is fractured, a Chaos Orb adds one modifier and removes none (simulator (Craft of Exile 2), not measured in game, 200 of 200 tries on boots; since 1.0.3). | `close-a-side`, `rare-clean-then-slam` (their plain Chaos Orb step) |
| `void-flux-cold-tiers` | A Void Flux makes of a cold resistance the chaos tier the simulator gave: cold T8 becomes chaos T6, T7 T5, T6 T4, T5 and T4 T3, T3 and T2 T2, T1 T1 (simulator (Craft of Exile 2), not measured in game, 20 tries per tier; since 1.0.3). | the eight blueprints with a flux step: the first four, `body-armours-single-prefix`, `chaos-reroll`, `chaos-reroll-fracture-first` and `amulets-resist-spirit` |
| `bench-mark-frees-place`, `bench-mark-fills-slot`, `bench-mark-removable`, `forge-marks-fractured` | A Forgemark or Bloodmark frees the desecrated or crafted place at once, keeps its slot with no family, can be lost to an annulment or a Chaos Orb, and is finished with every other at the bench as a fractured modifier (simulator (Craft of Exile 2), not measured in game; since 1.0.4). Which kind of mark the counted tries used, and how the simulator showed that a mark has no family, are not recorded. | the seven with `mark-missed`: the first four, `body-armours-single-prefix`, `chaos-reroll`, `weapons-physical-generic` |
| `bench-mark-limits` | None beside a fractured modifier, one Bloodmark per item, on a suffix (documented); a plain Forgemark currency up to item level 64, a Bloodvial from 65 (simulator (Craft of Exile 2), not measured in game; since 1.0.4). The lowest item level of a Greater currency (35) and of a Perfect one (50) is not this fact's: it is poe2db's rule for a Minimum Modifier Level, read by us to hold for them (since 1.0.5). | the same seven |
| `swap-removal-takes-mark`, `whittling-beside-mark` | A swap currency's removal may take a mark; which modifier a whittle takes beside one is not known (both not established; since 1.0.4). | the same seven |
| `bench-mark-unfracturable` | A Fracturing Orb never picks a mark (simulator (Craft of Exile 2), not measured in game; which kind of mark was tried is not recorded); that it is not counted towards the four is GGG's text over the simulator (since 1.0.4). | `fracture-first`, `chaos-reroll-fracture-first` |
| `forgemark-ordinary-pool` | A Forgemark becomes a modifier of its side's ordinary pool, by its ordinary weights, at its grade's level or above (simulator (Craft of Exile 2), not measured in game; since 1.0.4). It decides whether a last-resort mark can become the target, and its chance. | the same seven (since 1.0.5; none until then) |
| `forgemark-grade-wording` | A Greater and a Perfect Forgemark copy as `Greater Forgemark` and `Perfect Forgemark` in the plain one's form: assumed, not measured (not established; since 1.0.5). A mark in another wording is reported, never read as a grade. | the same seven |
| `bloodforged-vial-split` | On an amulet two of the nine Bloodforged modifiers come from Rithva's vial only, two from Sevira's only, five from either (simulator (Craft of Exile 2), not measured in game, 2026-12-22; since 1.0.5). | the same seven |
| `whittling-skips-fractured`, `whittling-tied-level` | Whittling passes a fractured lowest modifier over for the next lowest, and picks at random between modifiers that tie for the lowest level (simulator (Craft of Exile 2), not measured in game; since 1.0.7). | the first: `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `chaos-reroll`, `chaos-reroll-fracture-first`; the second: none (a tie is never certain) |
| `whittling-with-erasure` | Whittling and an Erasure omen on one Chaos Orb both apply: the lowest-level prefix goes with the Sinistral one, the lowest-level suffix with the Dextral one (simulator (Craft of Exile 2), not measured in game; since 1.0.7). | the same six as `whittling-skips-fractured` |
| `catalysing-favour` | At 20% catalyst quality, Omen of Catalysing Exaltation multiplies the weight of a modifier with the catalyst's tag by five; the quality is spent, hit or miss (simulator (Craft of Exile 2), not measured in game; since 1.0.7). | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `jewellery-catalyst-exalt` |
| `catalyst-quality-per-use` | How much quality one catalyst adds falls as the item level rises, to 1% (sometimes 2%) at the top (simulator (Craft of Exile 2), not measured in game; since 1.0.7). | `chaos-reroll`, `chaos-reroll-fracture-first`, `close-a-side`, `essence-desecrate-double-slam`, `magic-augment-essence`, `rare-clean-then-slam`, `jewellery-catalyst-exalt` |
| `reveal-exclusive-row` | One option of a reveal is always an exclusive (desecrated-section) modifier while the class has one on that side at the item's level; more than one can be. | none (since 0.3.0, issue #49: every reveal's estimated odds name it) |
| `reveal-ordinary-exalt-weights` | A reveal's other options are drawn like an Exalted Orb, by spawn weight over the side's ordinary pool; the estimate draws them independently and leaves exclusive modifiers out. | none (a reveal's estimate names it when an ordinary target counted) |
| `exclusive-weights-unknown` | The exclusive modifiers' weights are unknown and uneven; the estimate takes them as equal. | none (a reveal's estimate names it when an exclusive target counted) |
| `ancient-bone-reveal-level` | An Ancient bone's Minimum Modifier Level of 40 carries to the options the Well of Souls offers for its modifier, so each ordinary option is drawn at level 40 or above (the owner's decision of 2026-12-20; no source, no count). | none (since 1.0.2 a reveal's estimate names it when the route's desecration takes an Ancient bone and an ordinary target counted) |

The last four are the facts a Well of Souls reveal's estimated odds rest
on (the first three since 0.3.0, `ancient-bone-reveal-level` since
1.0.2); no route decision rests on them, so no blueprint names
them in `relies_on`, and `hardest` still counts a desecrated-pool target's
odds as unknown.

`ch-blueprint`'s list of these ids is read against the spec's table by a
test, so a fact relabelled there means editing the list, and a blueprint
naming an id that is no longer not established fails its check.

**Retired in 0.1.1**: the roadmap's fill, desecrate, slam route
(`fill-desecrate-exalt`) no longer ships. Its fill step's text promised a
side omen its action did not carry, so on a rare with two target prefixes
and one target suffix it offered a plain Exalted Orb that could take the
prefix slot the last target needed, and it refused a rare with one target
(issue #28). `close-a-side` and `rare-clean-then-slam` cover those crafts.
Its file stays in `ch-engine`'s tests
(`tests/items/gear/fill-desecrate-exalt/`) as the listed-order baseline.

**Retired in 0.1.4**: post 12's alloy budget for weapons
(`weapons-alloy-budget`) no longer ships. Its premise was two alloys on
one weapon, the Celestial and the Transcendent, with no removal between
them, and since 0.5 an item holds one crafted modifier, an alloy's
included. `weapons-physical-generic` and `caster-cast-speed` cover its
classes. Its file, walks and items were deleted; nothing tests its
shape.

**Retired with 1.0**: one of the owner's posts describes a craft the game
no longer allows. Its file, and `fracture-first` as it was, are kept in
`ch-engine`'s `tests/items/retired-1-0/`, and
`retired_blueprints_are_refused_with_their_reason` checks that the loader
refuses each and prints why. `gloves-crit-melee` (post 9) was retired with
1.0 too, since critical damage no longer rolls on gloves; it ships again
since 1.0.2, because the modifier only Essence of Hysteria adds there can
now be a target.

- `time-lost-jewel-radius` (post 3): the Contempt modifier cannot be removed
  any more, and while it is on the jewel the radius liquid, a second crafted
  modifier, cannot be used.

Posts not made into a blueprint:

- **Post 1**: names no item kind; it is a cost-saving trick, not a route.
- **Post 2**: its goal is catalyst quality, which the engine cannot read.
- **Post 4**: no steps; a corruption gamble, out of scope.
- **Post 5**: folded into `jewels-three-one-side` (its prefix-side note is
  in that blueprint's `notes`).
- **Post 7**: no craft.

## What a blueprint cannot say

- Branching into another blueprint: a route that should change technique
  stops and plans again.
- Corruption, uniques, rune and soul-core socketing and quality currencies,
  except as a `manual` step. Catalysts have a place of their own only on a
  slam: an Exalted Orb with Omen of Catalysing Exaltation in a state-ordered
  blueprint (§ "The seed blueprints", the six with a side slam).
- Costs, or a chance of its own. The engine works out the chance of the
  whole route, with misses and loops counted, each step's average tries
  and the expected uses of every currency and omen from the route on the
  item (docs/models/crafting-slots-spec.md, "Route chance and expected
  uses"); a blueprint cannot state or change any of them. That chain
  follows a state-ordered route's next-step pick, so a listed route's
  chance is unknown, and so is any route that can reach a step whose odds
  are unknown (a jewel's pools, or a slam beside the desecrated modifier a
  missed reveal leaves, which nobody knows before the reveal).
- A rarity skip in listed order: a listed step is skipped only when its
  goal is met or its `when = "bound"` binding did not resolve, never
  because the item is already magic or rare (`guard` is state order's).
  A route that starts from a normal or magic item is state-ordered for
  that reason, as `weapons-physical-generic` and
  `body-armours-single-prefix` are.
- A side taken from another step's binding: `side-omen` resolves only
  from the step's own bound target, its own `side`, or (a bound-only
  `last-remaining` step) the targets it may itself place, and every
  binding aims at a missing target. So no step can name the side of a target
  already on the item, which is how the guides keep a Perfect essence off
  the target they want to fracture (the other side's Crystallisation
  omen); `fracture-first` goes without it. `side = "safe"` (1.0.7) picks an
  omen's side by what is on the item, in state order only.
- A Perfect essence on a pool modifier: in the shipped data no Perfect
  essence matches one, so it can only be aimed at a modifier that it alone
  adds (by an `essence` binding, or since 1.0.7 the `swap` step). Of the
  special essences only Essence of Hysteria matches one, in 12 classes.
- The Celestial Alloy for a maximum Mana target. The alloy adds a hybrid
  modifier (maximum Mana with one level of all Spell Skills) whose values
  no maximum Mana tier on Staves or Wands has, and the data tool pairs a
  currency with a tier only when their value ranges are equal, so the
  alloy is paired with nothing. A step of your own with `bind =
  "essence"` that names only `celestial-alloy` never binds, and the
  blueprint is refused when it loads, with that reason (§ "Checking a
  blueprint: `check_blueprints`").
- An item's crafted modifier from before the craft, a Breach or Contempt
  one excepted (§ "One crafted modifier"): one crafted modifier per item is
  checked on the blueprint's steps; read from the item, one only refuses a
  swap currency.
