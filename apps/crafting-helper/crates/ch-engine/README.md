# ch-engine

The crafting helper's engine. A Rust library (`ch_engine`, on `ch-data`,
`ch-blueprint`, `ch-item`, `serde` and `serde_json`) that, for a parsed
item, the target modifiers with their tier floors and the player's blocked
currencies, picks a blueprint route, then classifies each next item state as
hit, miss or unexpected and gives the next step with its rough odds. No UI:
`ch-app` re-exports it for M5.

The blueprint format is `ch-blueprint`'s
([README](../ch-blueprint/README.md),
[docs/crafting-helper/blueprints.md](../../../../docs/crafting-helper/blueprints.md));
the data, the join and the add and removal odds are `ch-data`'s
([README](../ch-data/README.md)).

## The API

- **`Engine`**: the blueprints. `Engine::shipped()` loads the ones embedded
  from `apps/crafting-helper/blueprints/`; `Engine::new(checked)` and
  `Engine::load(paths)` take others. Each is structurally checked by
  `ch-blueprint`, then resolved here (`resolve`): an essence, alloy or
  liquid emotion id must exist in the data of at least one of the
  blueprint's classes, refused at its line and column otherwise. Two
  blueprints with one id are refused.
- **`Engine::plan(item, targets, blocked) -> Result<Plan, Refusal>`**: every
  applicable `Route` and every `Rejected` blueprint with its `Rejection`.
  A `Target` is a data modifier id and an optional floor (1 is the best
  tier; no floor means the best tier the item level reaches). Since 1.0.2
  a target made with `Target::flexible` ("As high as possible", the app's
  target with no floor chosen) has a floor that accepts what a guaranteed
  currency gives: `flexible_floor(data, variant, item_level, mod_id, best,
  blocked)`, the best tier or, when lower, the best tier of the essences,
  alloys and liquid emotions that add it at the item level and are not
  blocked. An explicit floor is never lowered, and a desecrated target is
  never flexible. The plan's `TargetInfo` says `flexible` and the floor in
  force. Since 1.0.5 a Bloodforged modifier's id is a target too, with no
  tier and so no floor (`floor` and `best_tier` 0, `section` `None`,
  `TargetInfo::is_bloodforged`); see "A Bloodforged target" under "State
  order in brief".
- **`bloodforged_choices(item, targets) -> Vec<BloodforgedChoice>`** (1.0.5):
  the Bloodforged modifiers the item's class and variant list, for a target
  picker, each with its lines and why it cannot be chosen beside `targets`,
  `None` when it can. `plan` refuses the same (`Refusal::TargetNotValid`), but
  for another fractured modifier on the item, which only the picker and the
  route's rejection name. **`needs_last_resort(item, targets)`**: whether one
  of the targets is Bloodforged, so that the caller turns the last-resort
  switch on; the engine takes the switch as it is given.
- **`Engine::relax(item, targets, blocked) -> Result<Option<Relaxation>,
  Refusal>`** (0.2.0): the one-target tier relaxation, `None` when the
  targets already route or no single lowered floor makes a route. See
  "Tier relaxation in brief" below.
- **`Engine::blocker_advice(item, targets, blocked, blueprint) ->
  Result<Option<BlockerAdvice>, Refusal>`** (0.2.0): for a state-ordered
  route whose reveal is followed by an exalt on the same side, the
  desecrated modifiers to take if the target is not offered, with that
  exalt's chance of a target before and after. See "Blocker advice in
  brief" below.
- **`StepView::swap: Option<EssenceSwap>`** (0.2.0; an alloy's swap too
  since 1.0.7, never a liquid emotion's): on a state-ordered
  essence swap step, what its removal may take, the fractured modifiers it
  leaves and, when it may take an unrevealed desecrated modifier, that
  modifier's survival (`Survival`) with the step taken next on each
  outcome. See "The essence swap's survival in brief" below.
- **`StepView::mark_loss: Option<MarkLoss>`** (1.0.4, either order): on a
  step whose removal may take a Forgemark or Bloodmark the item holds, those
  marks (`BenchMark`: kind, side and, where known, currency), out of how
  many modifiers, and the chance. See "A Forgemark or Bloodmark" under
  "Odds in brief" below.
- **`Engine::plan_with_marks`, `Engine::start_with_marks` and
  `Guide::marks`** (1.0.4): the craft's marks switch, one boolean beside the
  blocked list, kept by the guide and read by `current`, `observe` and
  `remainder`. `plan` and `start` are the switch off, and so is a guide
  saved without it. See "Marks as recovery" under "State order in brief"
  below.
- **`Engine::mark_offer(guide, item) -> Result<Option<MarkOffer>,
  GuideError>`** (1.0.4): for a guide whose switch is off, what turning it
  on gives when a mark step would then be next: that step, the retry that
  uses the freed place, and the remainder planned with the switch on (its
  chance's uses are what a cost is read from). `None` otherwise.
- **`Engine::plan_with`, `Engine::start_with`, `Switches` and
  `Guide::last_resort`** (1.0.5): all of the craft's switches at once.
  `Switches::marks` is the one above; `Switches::last_resort` lets the route
  mark a modifier no safe way is left to remove; `Switches::catalysing`
  (1.0.7) names the orb grade the slams may use with catalysts, or none. Each
  is off by default and changes nothing about the others; `Guide::switches`
  gives all three, and a guide saved without one loads with it off. See "The
  last-resort mark" under "State order in brief" below, and
  `src/catalysing.rs` further down.
- **`Engine::last_resort_offer(guide, item) ->
  Result<Option<LastResortOffer>, GuideError>`** (1.0.5): for a guide whose
  last-resort switch is off, the last-resort mark that turning it on would
  make the next step, and the remainder planned with it on, for the chance
  and the cost beside `remainder`'s without it. Where there is none to show,
  `LastResortOffer::no_remainder` says why (`NoRemainder`, with the words for
  a log): `CannotFinish` with the route's rejection, or `BeginsElsewhere`,
  the route finishes but, its bindings made afresh, begins with another step
  than this mark. The offer is `None` when the switch is on already or
  another step comes first.
- **`StepView::last_resort` and `StepView::awaits`** (1.0.5, state order): on
  a last-resort mark step what it marks, the target, the chance the forge
  gives it, what a miss leaves and the warning (`LastResort`; such a step has
  no `marking`, since it frees no place); on that step and on the forge step
  the targets left to the forge. Left out where they do not apply.
- **`StepView::marking` and `StepView::forge`** (1.0.4, state order): what a
  mark step marks (`Marking`: the mark, the side, the lines, the place it
  frees and, since 1.0.5, the `warning`: the modifier is gone the moment it
  is marked, what it becomes, and that the forge ends all marking), what a
  forge step does (`ForgeStep`: that it is final and, where a target is left
  to it, that a miss ends the craft, and per mark its pool's
  size and its three most likely modifiers with their chances, or why they
  are unknown). Left out of the serialised view where they do not apply.
- **`Engine::start(blueprint, item, targets, blocked) -> Started`**: the
  route, the `Guide` and the first `Next` step.
- **`Engine::observe(&mut guide, before, after) -> Outcome`**: the verdict on
  one change and the next step. **`Engine::current(guide, item)`**: the
  guide's step on an item.
- **`Engine::fractured_bases(item, targets, blocked) ->
  Result<Vec<FracturedBase>, Refusal>`** (1.0.2): for an item with no
  fractured modifier, each normal-section target fractured alone at its
  floor in force on the item's class, base, item level and implicits, made
  Rare (`fractured_base_item`, built as item text and parsed), with the
  route the engine plans for the same targets and blocked list (the
  recommended one, or the first) and the target's start weight, or the
  reason the base could not be built or planned (`refusal`);
  `headline(bases, cost)` picks the entry with the best route (the lowest
  cost when every routed entry has one, otherwise the highest chance; a
  refused entry never), ties to `hardest(bases)`, the highest known
  weight, a default weight never, ties to the first.
  `fractured_bases_with` takes the base builder as a parameter, so a test
  can make one refuse. See `src/fractured_base.rs`.
- **`planned_item(class, base, item_level, rarity, carried) ->
  Result<Item, String>`**: an item the player does not hold, from a class, a
  base type, an item level (1 to 100), Normal, Magic or Rare, and the
  ordinary modifiers it carries (`CarriedMod`: a data modifier id and a tier,
  or the worst tier the base has). It is item text with the base's implicits,
  each rolling value at its low end, parsed by `ch-item`, so it plans as a
  grabbed item does; `fractured_base_item` shares the text building. Refused
  with a reason when no such item can exist or the parse does not give back
  exactly that item. A base name with several entries (`Two-Stone Ring`)
  takes the first. `default_item_level()` is the highest modifier level of
  any tier in the shipped data (82), so that every tier can be chosen; the
  first call reads every class file. See `src/planned_item.rs`.
- **`Engine::start_kinds(base, targets, blocked, switches, picks) ->
  Result<StartRoutes, String>`**: which kinds of base a trade search should
  ask for to finish a craft. For Magic and for Rare it builds the base with
  one pick at a time, at the pick's own tier, and plans the targets on it; a
  kind counts only when every one of those starts has a route (`kinds`:
  `Both`, `Magic`, `Rare`, or `NoneFound`). A kind with no room for a pick (a
  magic `Gloam Ring` holds no prefix) does not count. A magic start can also
  be turned down by `Rejection::WeakMagicStart`: a judgement that its prefix
  is not worth an upgrade, not that no route exists, since the same base with
  that prefix at a better tier can have one. `weak_magic` names each such pick
  (`WeakMagicPick`: its id, its tier and the `top` tiers that would do), and
  `magic_otherwise` says whether any magic start failed for another reason or
  for want of room. No picks, a pick the base cannot have and a craft
  the engine refuses are errors, not `NoneFound`. It plans up to twice per
  pick: ask when the craft or the picks change, not on every view.
- **`Engine::fracture_gamble(item, targets, blocked) ->
  Result<Option<FractureGamble>, Refusal>`** (1.0.2): a Fracturing Orb on
  the item as it stands, read as a gamble, when it fits (a rare with no
  fractured modifier, at least four it can fracture and a target among
  them; `None` otherwise): the pool's size, each target in it as a
  `GambleTarget` (data modifier id, the modifier as the item shows it,
  its own share of the pick), the other modifiers a miss would fracture,
  the chance it fractures a target (certain when every one is a target;
  the Mark of the Abyssal Lord is in the pool like any other modifier) and
  what the pool leaves out, each with how that is known. Its odds rest on
  `fracture-equally-likely`, a simulator reading. It reads the orb alone:
  whether a route begins with it (the orb not blocked, the targets
  fitting their side) is the plan's to say. See `src/fracture.rs`.
- **`Engine::remainder(guide, item) -> Result<Route, GuideError>`**
  (1.0.2): the rest of the guide's own blueprint from the item as it now
  is, planned with its `[[start]]` conditions skipped (a route in progress
  often no longer meets them) and every other check about the item and
  the targets kept; a state-ordered route gets its projection, chance and
  expected uses, a listed route's chance stays unknown. At a guide's
  start it equals the planned route. **`Engine::windfalls(...)`** and its
  pure rule **`windfalls_of(gained, aims, missing) -> Vec<Windfall>`**:
  after a hit or a miss, each gained target the step was not aiming at
  (`WindfallWhy::Unaimed`) or that it aimed at beside another target still
  missing whose known start weight is lower (`WindfallWhy::Harder`); a
  `Weighed` target's weight is its 1-in-N start weight at the floor in
  force, `None` for a default or unknown weight, which is never harder
  (the rule `hardest` reads). An unexpected change has no windfall.
  Neither moves the guide: what to propose, and whether to change route,
  is the app's and the player's (docs/models/crafting-slots-spec.md § "A
  better route while guiding"). See `src/better_route.rs`.
- **`cost::route_cost`, `cost::compare` and `cost::three_units`**: the
  average cost of `docs/models/crafting-cost-spec.md`. `three_units`
  (1.0.2) is the headline per finished item when the chance is known and
  below certain, per attempt otherwise, in Exalted Orbs and converted to
  Chaos and Divine Orbs by the hour's prices of `chaos-orb` and
  `divine-orb` (a unit with no price is `None`), "at least" for a partial
  total, with the per-currency breakdown and the base's share.
- **`cost::carried(exalted, chaos, divine) -> Option<Carried>`** (1.0.5; the
  cost spec's "The cost as one carried amount"): an unrounded amount in
  Exalted Orbs, with the hour's Chaos and Divine Orb prices, as one amount
  carried between the three orbs. `Carried` holds the whole Divine, Chaos and
  Exalted Orbs and `left_out`, each orb with no part and why (`NoPart`: no
  price, or a price not above the orb below); its `Display` is the text shown
  (`1 Divine, 3 Chaos, 15 Exalted`, or `less than 1 Exalted`), and `shown`
  the parts that are not 0. `None` for an amount not above 0. It is the only
  place a cost is rounded.
- **`cost::least_spend(steps, prices)`** (1.0.2): the least one finished
  item can cost along a route's projection: one pass down the hit path,
  each step's currency and omens once, no miss, retry or restart counted;
  at a split removal the outcome whose pass costs least. A currency with
  no price is named with its uses (docs/models/crafting-slots-spec.md §
  "A better route while guiding").
- **`cost::forges(steps)` and `cost::BENCH_NOT_COUNTED`** (1.0.4): whether a
  route ends at the Forgemaster's Bench, and what its cost line then says:
  the bench is not counted, as whether it charges anything is not
  established. A mark currency is counted like any other.
- **`catalogue()`**: every crafting item the blocked list may name, the
  static part (`ch-blueprint`) then the data-backed essences, alloys and
  liquid emotions (one id per English name, with the classes it exists
  for).

Every type M5 renders derives `Serialize`; `Guide` (with `Target` and
`Status`) derives `Deserialize` too, and names its blueprint by id, so the
engine looks the blueprint up again on every call. `Odds` is
`ch_data::Odds`: known (a percent and its basis, `5000 of 133355 weight`) or
unknown with the reason.

## Route choice in brief

- **Refused up front** (`Refusal`): a class outside the 22, an unknown
  variant, a corrupted, mirrored or unidentified item, the short form (no
  tiers), a mark in a wording the item reader does not know
  (`Refusal::UnknownMark`, with its line as copied; 1.0.5), a rarity other than Normal, Magic or Rare, no item level, no
  target, or a target the item cannot roll at its floor (or two targets of
  one family).
- **Start**: the first `[[start]]` alternative that holds; none, and the
  blueprint is rejected with what each failed. `essence_binds` asks whether
  any unblocked essence or liquid emotion of the class adds a remaining
  target at its floor (a Normal item counts as Magic here, before the
  blueprint's own steps).
- **Bindings**, made once per route and kept by the guide: `essence` binds
  the first remaining target an unblocked essence among the step's actions
  adds at the floor or better, its grade fitting the rarity (Lesser, plain,
  Greater on Magic; Perfect, special, alloys and liquids on Rare);
  `hardest` the remaining target with the lowest add odds on its side
  (unknown counts as hardest, ties go to target order), a desecrated-section
  target first for a desecrate or reveal step, and a reveal step takes the
  desecrate step's target. `any-remaining` aims at every remaining target;
  `last-remaining` at the one left, or at every one while several remain.
  A desecrated-section target binds only to a desecrate or reveal step; a
  blueprint that cannot place one is rejected.
- **Skipped steps**: a `when = "bound"` step whose binding did not resolve,
  and a step whose goal is already met (the target is there, nothing
  unwanted to remove, no free slot to fill, an unrevealed modifier already
  there).
- **Actions**: the first alternative none of whose ids is blocked, with
  `desecrate` resolved to the bones that fit the class and item level
  (Preserved, Ancient, Gnawed), `side-omen` to the Sinistral or Dextral
  omen of the bound target's side (or the step's `side`), and
  `greater-omen` to Omen of Greater Exaltation where two fit (below) or to
  nothing. Since 0.2.1 (issue #42), on an Exalted Orb of any grade a
  Sinistral or Dextral Exaltation omen, resolved from `side-omen` or
  written literally, is left out when its side has a free slot and the
  other side has none (`lands_there_anyway`): it goes to
  `ChosenAction::omens_left_out`, not to the action's omens, and is never
  checked against the blocked list, in both orders. Since 0.2.0, a listed step with `when = "bound"` and
  `bind = "last-remaining"` and no `side` (the whittle's desecration),
  planned while several targets are still missing, resolves `side-omen`
  to the side they all share; when they lie on both sides, the
  alternative is taken with its omen waiting for the last target's side
  (no omen id, `ChosenAction::side_omen_waits` set) and counts as blocked
  when either of its currency's two side omens is. The guide picks the
  step again once one target is left and names that side's omen. A
  `last-remaining` step without `when` (the rescue, which requires one
  target missing) keeps an unbound `side-omen` unfit, so it is still
  rejected with two targets missing. Since 0.2.0 (issue #40), `lord-omen`
  on a desecration resolves to the bound target's lord omen (Sovereign for
  Ulaman, Liege for Amanamu, Blackblooded for Kurgal) where the target is
  a desecrated modifier every tier of which, on the item's variant, names
  that one lord in its name (`Ulaman's`, `of Ulaman`), the class is in
  `LORD_CLASSES` and the omen is not blocked; otherwise to nothing, with
  no fallback line (`LordOmen`). It needs no `side-omen` beside it: the
  plain bone the whittle and `essence-desecrate-double-slam` fall back to
  when the Necromancy omen is blocked carries `lord-omen` alone and names
  the lord omen alone. On the whittle's desecration, unbound
  while several targets are missing, it waits too:
  `ChosenAction::lord_omens_waiting` lists each remaining target that
  would take one, with its omen. Every alternative blocked rejects the blueprint
  (`EveryAlternativeBlocked`); none usable, `NoAlternativeFits`. On class
  `Jewels`, a currency with a Minimum Modifier Level (the Greater and
  Perfect orbs) is unfit in either order (since 0.1.4: a jewel's modifiers
  have one level each, so it only adds cost), and the step takes its next
  alternative.
- **`weak-magic-start`** (since 0.1.4, either order, checked last on a
  planned route): `Rejection::WeakMagicStart` when the item is Magic, its
  prefix is a target at any tier, a step of the route makes it Rare while
  Magic (a Regal Orb of any grade, or a Lesser, plain or Greater
  essence), and the prefix's tier is worse than the second best its
  modifier rolls on the base's variant at the item level. It names the
  modifier, its tier, the item level and the top two tiers. No item level,
  an unknown tier or one reachable tier (the top two are that one) never
  rejects. Engine-only: the slot model has no tiers.
- **Order**: a blueprint with a `reroll` step last; before those, a
  blueprint whose every target-adding step binds the essence when no
  essence step runs on this item; then fewer classes first, then load order
  (since 1.0.2, when the six bone routes came to name all 28 classes as
  the reroll routes do). So `fractured-essence-swap` comes before the
  all-class routes only where its essence adds a target. No cost, no
  expected number of tries. Since 0.2.0 `jewellery-catalyst-exalt`
  (Amulets, Rings, and Jewels since 1.0.2) is offered before the
  many-class routes on a clean rare ring or amulet, which renumbers their
  routes.

That is listed order, what a blueprint without `order` keeps. A
state-ordered blueprint (`order = "state"`) is planned and guided by the
rules below instead.

## State order in brief

The mechanism is written down in
[docs/models/crafting-slots-spec.md](../../../../docs/models/crafting-slots-spec.md)
and modelled in stdlib Python (`tools/crafting_helper/slot_model.py`); the
engine computes the same numbers and picks the same steps.

- **Slot accounting** (`src/slots.rs`, the one module the conditions, the
  side rules, the placeholders and the projection all read): per side its
  cap for the rarity (`ch-data`'s affix limits), its modifiers, `free`, the
  targets it still `need`s (less one an unrevealed modifier there waits
  for; on a Magic item at most the cap less the targets there) and
  `spare = free - need`. A side is **blocked** when spare < 0 and it holds
  a removable non-target (never fractured, unrevealed or desecrated),
  **reserved** when every free slot is needed, **closable** when it needs
  nothing and the other side does, **open** with a free slot. The
  conditions `blocked_side`, `closable_side`, `one_side_open` and
  `desecrated_unwanted` read these (in listed blueprints too).
- **Next step**: the first step in file order that is a candidate on the
  item as it stands: its `guard` holds, its binding is made, its goal is not
  met, its side rule (`target`, `close`, `blocked`) finds a side and an
  alternative fits (a free slot where an add, fill or essence lands, one on
  a desecration's side). `essence` and `hardest` are made once, as soon as
  the item allows (`essence` on a Magic item, `hardest` while a target is
  missing), shared by every step with that binding and kept by the guide.
  `last-remaining` is made afresh on every item, to the one missing target
  when exactly one is missing and to nothing otherwise, and never kept: kept
  like `hardest`, a miss that leaves a second target missing would leave a
  desecration bound to a target that is no longer the last. No transitions:
  the guide picks again after every change (`Outcome::transition` is
  `picked`), is done when no target is missing (and no Forgemark or
  Bloodmark waits for the route's forge step), and stuck with every step's
  reason otherwise, or with its own after a forge that missed.
- **Certain removals first** (since 0.1.4; the spec's "Certain removals
  first"): when the first candidate is not a certain removal and a later
  one is a `remove-unwanted` step whose chosen alternative is certain
  (every modifier it may take a non-target, or a certain whittle), or an
  essence swap whose removal is, the first such later candidate is next
  (`certain_removal`). The projection takes the same pick. Add certainty
  stays in the odds and never reorders.
- **A wrong reveal waits for the same-side exalt** (since 0.2.0; the
  spec's section of that name): a `remove-desecrated` step guarded by
  `desecrated_unwanted = true` (`light`, `light-last`) is passed over while
  an `add-wanted` step is a candidate on the side of the revealed
  desecrated non-target with a free slot there (`light_waits`); its
  reason, and the projection's skipped reason, say it waits for that
  step. The modifier stays through the exalt, keeping its families out of
  the pool; Light comes once the side is full or nothing more can be
  added there. A mark step waits the same way.
- **Marks as recovery** (since 1.0.4; the spec's section of that name;
  `src/marks.rs`). With the craft's marks switch on, a `mark` step marks the
  missed modifier, a revealed desecrated one before a crafted one: its slot
  stays taken and its desecrated or crafted place is free. It is a candidate
  only where a mark currency fits (class, item level, a Greater currency's
  lowest being 35 and a Perfect one's 50, side, one Bloodmark,
  not blocked; the first of `MARK_CURRENCIES`, so the lowest Forgemark grade
  that fits and a Bloodvial last), no modifier is fractured, the side keeps room, and a step of
  the route could then place a missing target through the freed place. A
  `forge` step is one while the item holds a mark and every target is placed
  or, with last resort on, awaited (below), whatever the marks switch says;
  it ends the craft. While a mark is on the item
  nothing is annulled down or rerolled. A preview's removal takes a mark
  only where nothing else may go, and the route chance follows each mark it
  may take as its own outcome, not as a miss. A mark step of
  either kind whose own switch is off is not even named among the skipped
  ones, nor is a forge step with both switches off and no mark on the item,
  so a craft without marks reads as before. While a Bloodforged target is
  missing, `mark-last-resort` and `fill-to-mark` do give their reasons,
  whatever the switch says: there is no route without them.
- **The last-resort mark** (since 1.0.5; the spec's section of that name;
  `src/last_resort.rs`). With the craft's last-resort switch on, a
  `last-resort` step puts a Forgemark on a modifier in a missing target's
  way, for the forge to turn into that target or not. It is asked last, over
  the step every other rule gives, and takes its place only where a side is
  blocked and no step is left, or where that step is a removal of a wrong
  modifier, or a safe swap, that may take a target. An add, a desecration or
  a reveal that fits a free slot of the side comes first, a fractured
  modifier rules it out, and a target already hit is never marked. The
  modifier that shares its target's family goes first, then the item's
  order; the highest Forgemark grade that fits and whose pool holds the
  target is taken, never a Bloodvial (that is a Bloodforged target's, below).
  - **An awaited target** is one a mark on its side can become, marks
    matched to targets one to one: a Forgemark whose pool holds it, or, for a
    Bloodforged target, a Bloodmark whose vial gives it with nothing of its
    family on the item. It is still missing, but asks for no slot, and no
    removal is made to give it one. Two rules of the route go with that. A
    safe swap aims at it only where the swap's removal is certain, never at
    the lowest loss. And with every missing target awaited or Bloodforged, a
    `remove-desecrated` step is a candidate only where a wrong revealed
    desecrated modifier sits on the side of an awaited one: taking it is
    certain, and frees a slot to try that target in before the forge.
  - **The forge's results.** With every missing target awaited and no other
    step left, the forge is next, and it has three. It hits when each awaited
    target came. A miss ends the craft (`StepMiss::Failed`, the guide stuck
    with the reason), since what came is fractured and nothing beside it can
    be marked. And a result can be one that could not be read: a Bloodmark
    left to a Bloodforged target became a fractured modifier that joins no
    data, which may be the target in a wording the data lacks. That target is
    not called missed. The outcome is `Unexpected`, and its reason gives the
    modifier's affix name and lines, the target's beside them, and asks for a
    report. Where another awaited target was missed as well, the craft has
    failed, and that reason stands second.
  - **The chance** is the target's share of its mark's pool, as if forged
    alone. A limit: with two Forgemarks on one side and one target missing,
    it is the chance of the first mark in the item's order that can become
    the target. The other mark's own chance is not counted, so the number can
    be a lower grade's while a higher one sits beside it. With two targets
    awaited it is unknown, how marks forged together exclude each other not
    being established, and the route's uses are the partial total, its mark
    currencies counted.
- **A Bloodforged target** (since 1.0.5; the spec's section of that name;
  `src/bloodforged.rs`). Only a Bloodmark and the forge place it, never an
  add, a desecration, an essence or a swap: no binding names it, and a listed
  blueprint is rejected (`BloodforgedTargetUnplaced`). An item that holds it,
  forged, has it hit.
  - **When.** The item is level 65 or higher, no other Bloodforged target is
    chosen, and no other target shares its family; a target that fails one is
    refused with the reason.
  - **The mark** is the `last-resort` step's, once every other target is in
    place or awaited and no other step is one: the suffix of its family where
    there is one, else the first in the item's order. With no suffix to mark
    and a free slot, `fill-to-mark` adds any suffix first. A second modifier
    of its family, or one that cannot be marked, keeps the forge from giving
    it (`family-excludes`, simulator), so nothing is marked and the reason
    names it. While it is missing a recovery mark takes no Bloodvial.
  - **The vial.** One names the class, but for the amulets, which two do.
    There `AMULET_VIALS` decides, our own table of `bloodforged-vial-split`
    (simulator (Craft of Exile 2), not measured in game), which the step's
    basis names: two targets are Rithva's alone, two Sevira's alone, five
    either's, the one poe2db's tag points to first. A row the table lacks is
    given by no vial.
  - **The forge's odds are unknown.** The reason says that the data has no
    weights for Bloodforged modifiers, how many the class has and, on an
    amulet, how many the vial may give (7 of 9); a count is no chance. The
    route's uses are the partial total up to the forge.
- **Forgemarks are planned** (since 1.0.5) with the same switch as a
  Bloodmark. After a mark step the guide reads the mark back: a Forgemark of
  another grade than the step's currency leaves is unexpected, and one in a
  wording the item reader does not know is refused with its line
  (`Refusal::UnknownMark`), the guide left where it was. That catches a
  Greater or a Perfect Forgemark that copies otherwise than assumed
  (`forgemark-grade-wording`, not established).
- **Essence swaps** (since 0.1.4, engine-only): an `add-wanted` step whose
  chosen alternative is a Perfect or special essence (`Effect::Swap`)
  fits on a Rare when its `essence` binding (made on a Rare for such a
  step) names a missing target the essence adds at its floor, the
  removal's side holds a modifier it may take (none is no swap, since
  1.0.7), and the target's side has room once it is gone: an omen for the
  other side does not fit while the target's side is full. The removal's side is the Crystallisation omen's;
  with none, the essence modifier's side when it is full
  (`essence-full-side-removal`); otherwise either. Its projection takes
  the first removable non-target on that side, fillers last (`swap_takes`),
  and places the target. A state-ordered `swap` step offers every swap
  currency, alloys and liquid emotions too.
- **A target only an essence or an alloy adds** (since 1.0.7 on the general
  routes; the spec's section of that name). `reroll::swap_aim` aims the
  `swap` step at it before any other target, and
  `reroll::crafted_place_kept_for` keeps the crafted place for it while it is
  missing and its currency is not blocked: no `essence` binding claims an
  ordinary target, and an earlier claim on a missing one is dropped. The odds
  basis says it is the only way the modifier is added.
- **The safe side** (`side = "safe"`, since 1.0.7): `reroll::safe_side`
  picks the side a Crystallisation omen keeps the removal to, the target's
  when that takes something and can take no target, else the other one's when
  that does and the target's side has a free slot, else the target's. It is
  the omen's side alone (`ChosenAction.side`); the modifier lands on the
  target's (`StepView.side`). A `swap` step lists the plain currency, then
  the same one with `side-omen`, and takes the first whose removal is
  certain, else the first that fits; an omen that leaves a target at risk is
  so never chosen over the plain swap. An unrevealed modifier is left alone:
  `state_order::omen_side` keeps the target's side where `safe_side` would
  turn to the other one and the removal could take an unrevealed modifier
  there, and `swap_on_unrevealed` refuses a `swap` step's alternative whose
  omen would keep the removal to a side with one, or whose removal has only
  one to take. Beside another modifier the plain swap may take it, and the
  step's `swap` says so (below). The odds basis names
  `crystallisation-special-essences` when a special essence goes with an
  omen.
- **Fitting**: an Exalted Orb without a side omen is passed over while both
  sides are open and one is reserved; a side Exaltation omen on an exalt
  whose other side is full is left out rather than named (above), so a
  blocked one passes nothing over; `greater-omen` resolves to Omen of
  Greater Exaltation only where the side has two free slots the step can
  use (two placeable targets, or a fill) and the omen is not blocked; a
  removal takes Omen of Whittling only when the whittle is certain (one
  lowest-level modifier, fractured ones not counted since 1.0.7, a removable
  non-target on its side, every level known) and the first annulment that
  would otherwise fit could take a target; the second whittle (1.0.7), with
  `side-omen` for the step's side, is certain by that side's modifiers alone
  (`slots::whittle_certain`) and comes after the plain one in file order; and
  a Sinistral or Dextral Annulment only when the other side
  holds a target. A `last-remaining` desecration does not fit when the
  class has no desecrated modifier on the target's side at the item level
  (`no desecrated <side> modifier on <class> at item level <n>`). The
  engine's pick is final.
- **The last-target desecration** (spec, "The last-target desecration"):
  on a rare with no desecrated modifier (unrevealed ones included) and
  exactly one target missing, each state-ordered blueprint places it
  with a `desecrate-last` step bound to `last-remaining` (a bone
  and the side's Necromancy omen, nothing else) and a reveal with Omen of
  Abyssal Echoes; a wrong reveal is taken off with Omen of Light and an
  Orb of Annulment (once its side is done, above) and the bone used
  again. When that desecration
  is not a candidate and a later step is picked in its place, the picked
  step's `StepView::instead_of_desecration` says why in words (no pool on
  the side, the bone or the Necromancy omen blocked, or the engine's own
  reason); the app shows it as the step's Fallback line. `None` otherwise,
  and on the steps before it, which clear the way rather than replace it.
- **The projection** (`Route::steps`): the steps the craft takes if each
  one hits, from the item: an add places its targets (two with Greater), a
  fill adds fillers (non-targets of unknown level), an essence makes the
  item Rare with its target, a desecration leaves an unrevealed modifier
  waiting for its target, a reveal places it, a removal takes the
  non-target its action would. A step may come twice. The first step's
  odds are read off the item as in listed order; a later one's off the
  projected item, saying "if the earlier steps hit".
- **Rejections**, in order after the class and the start:
  `TargetsExceedSlots` (a side's targets alone exceed its Rare cap),
  `DesecratedTargetUnplaced` (no desecrate step), and `RouteCannotFinish`
  with `why` = `no-candidate` (with each step's reason), `no-change` (a
  step's hit changes nothing) or `step-cap` (the projection reaches
  `STEP_CAP`, 16 steps), then `WeakMagicStart` (above). In listed order
  the first check after the start, before any step is picked, is
  `BloodforgedTargetUnplaced`: a Bloodforged target is missing, and no
  listed blueprint has a mark and a forge step.
- **Hit, miss, unexpected** as in listed order; a `side = "blocked"`
  removal hits when a non-target went from a side that was blocked before
  it.

## Outcomes in brief

Given the item before and after the step:

- **Unexpected**: the class, base type or item level changed; the item
  became corrupted, mirrored or unidentified; a fractured modifier changed;
  a new revealed modifier does not join the data (an essence's own lines
  excepted); the change does not fit the action's effect (an exalt adds
  one, two with Greater Exaltation; a chaos, Perfect essence, alloy, liquid
  or flux swaps one; an annulment removes one, two with Greater Annulment;
  a regal or Lesser, plain or Greater essence makes Magic Rare with one
  more; a desecration adds one unrevealed; a reveal turns it into a
  desecrated one; a Fracturing Orb fractures one modifier; a manual step
  accepts anything); or a side omen's side
  was not the side that changed. The guide stops (`Status::Replan`).
- **Hit**: the goal is met (the bound or a remaining target is now there at
  its floor; an unwanted modifier went; a slot filled; an unrevealed
  modifier appeared; the desecrated one went; a target became fractured)
  and no wanted modifier was
  lost. **Miss**: the change fits and the goal is not met; a target below
  its floor is a miss, and counts as unwanted for removal.
- Every outcome lists the targets gained, lost and rolled below their
  floor. The next step follows the blueprint's transition (left out: a hit
  goes on, or repeats while `until` fails; a miss repeats), skipping steps
  the route would skip. A step whose `requires` fails stops the guide as
  stuck, naming what failed; it never picks another step.

## Odds in brief

One step, never a simulation: an add is the targets' counting weight
(tiers at or better than the floor) over the pool of the sides it can land
on (`ch-data`'s pool, Minimum Modifier Level included); a removal is the
chance the removed modifier is not a wanted one (whittling: certain when
the lowest level, of the Erasure omen's side when one is beside it, is
unique; Omen of Light: the desecrated one); an essence
is certain, times the removal factor when it removes. Desecration and
every jewel are unknown, with the exceptions below, and so is any pool
holding a modifier with only poe2db's placeholder weight; a reveal is an
estimate since 0.3.0 (below).

Since 0.1.4: an add whose pool's exclusions leave only the target, every
tier counting, is certain, and one that leaves it out is certain not to
hit, weights or not (`ch-data`'s `Pool::certainty`), so an isolation
shows on a jewel too. An essence swap's removal factor is over its
removal's side (the Crystallisation omen's, or the full side of the
essence's modifier, above). A listed desecration with a
Necromancy omen on a full side is its removal's share of non-targets on
that side, not counting the reveal (`full-desecration-same-side`).

Since 1.0 (`src/fracture.rs`, `src/flux.rs`):

- **A Fracturing Orb** fits an item with no fractured modifier and at least
  four it can fracture: not desecrated, revealed or not. The Mark of the
  Abyssal Lord counts and may be picked like any other modifier
  (`abyss-mark-fracturable`, a simulator reading, since 1.0.3). With fewer
  it is unfit and the reason names what was left out and how that is
  known. Its odds are the targets' share of those modifiers.
- **A Forgemark or Bloodmark** on the item (1.0.4; the spec's "Slot
  accounting" and "Marks as recovery") fills its slot like any modifier and
  is a non-target a removal may aim at. It has no family, so it keeps
  nothing out of an add's pool (`bench-mark-fills-slot`, a simulator
  reading the basis names), and it is neither desecrated nor crafted, so
  that place is free. A Fracturing Orb neither counts nor picks it
  (`bench-mark-unfracturable`). Omen of Whittling is never certain beside
  it, and its odds there are unknown (`whittling-beside-mark`). An
  annulment, a Chaos Orb, a swap currency and a bone on a full side may
  take it: the step's `mark_loss` is the marks over what the removal may
  take, resting on `removal-equally-likely` (not established) with
  `bench-mark-removable` (simulator) or, for a swap,
  `swap-removal-takes-mark` (labelled not established; the simulator's tries
  with two currencies are in the spec's row). Which kind of mark the
  simulator's tries used is not recorded, so for a Forgemark the basis says
  the counts are taken to hold.
- **A mark read from an item** (Forgemarks since 1.0.5) is the same as one a
  step left. A Bloodmark's line names its vial. A Forgemark's names its
  grade, and `BenchMark::currency` is the class's currency of that grade: the
  copy is measured, that the bare line is the plain grade's is inferred, and
  the Greater and the Perfect wording is assumed. An Upgrading Forgemark has
  no currency, is no target, and its forge outcome is unknown, since its text
  does not say which modifier it raises. A bare Forgemark above the item level
  the class's plain currency works at (64, on every class but Jewels) has no
  currency either: its grade is not known, no target awaits it, and its forge
  outcome is unknown with a reason that quotes the line and names both levels.
  `unknown_grade` gives that reason for a modifier of an item, which is how
  the app knows to ask for a report. The item is not refused. At item level 64
  or below, or on a Jewel, a higher grade that copied bare is read as plain.
- **The Forgemaster's Bench** (1.0.4) is certain, every mark finished at
  once (`forge-marks-fractured`, simulator), unless a target is left to it
  (1.0.5, "The last-resort mark" above): its odds are then that target's.
  What each becomes is in `StepView::forge`: a Forgemark one modifier of the pool an Exalted Orb of
  its grade draws from on its side with the item as it stands
  (`forgemark-ordinary-pool`, simulator; the basis names the two things that
  are not established, the pool's exception for a modifier whose every tier
  is below the minimum level and how marks forged together exclude each
  other, and says how the mark's grade is known), a Bloodmark unknown (the data has no weights for Bloodforged
  modifiers; since 1.0.5 its `pool` and the reason say how many there are).
  A Bloodforged modifier on the item joins the data since 1.0.5; what it
  keeps out of an add's or a Forgemark's pool is not established, so those
  odds are unknown beside one.
- **A flux** converts one matching resistance at random: certain where each
  one it may take gives the target, a share where a wanted one matches too
  (simulator (Craft of Exile 2), not measured in game), unknown where a
  modifier of several resistances or a fractured one matches (a flux leaves
  a fractured resistance unchanged, a simulator reading; whether its pick
  can fall there is not established). With its own resistance on the item
  the step is skipped. Since 1.0.3 a Void Flux whose matches are all cold
  resistances of a known tier counts the chaos tier each becomes
  (`void-flux-cold-tiers`, a simulator reading): a match landing below the
  target's floor is no hit, and with no hit the flux does not fit. Every
  other flux and source keeps its odds, with a basis saying the tier is not
  counted. Since 1.0.2 a state-ordered
  route plans one too (`src/state_order.rs`, the spec's "A flux in state
  order"): a `convert` step listed before `remove` fits where a missing
  target is a plain resistance of the flux's type, none of that type is on
  the item and a match that is no target and not fractured is; its hit
  turns that match into the target in place, a certain one is not passed
  over for a certain removal, and one that may turn a target carries the
  removal's risk form while the route chance does not follow its miss.
- **The Breach and Contempt modifiers** arrive fractured and crafted: the
  guide accepts one from its own currency, no removal counts it, its step is
  done when it is on the item, and no other crafted currency is offered
  beside it. Essence of the Breach is unfit when the targets need every
  prefix slot.
- **`resolve`** refuses an `essence` step none of whose essences adds, on any
  class of the blueprint, a modifier a target can name.

Since 1.0.2 (`src/state_order.rs`, the spec's "Regal, Alchemy and Chaos in
state order"), a state-ordered route plans three more currencies, each on
the step listed after the one it stands in for:

- **A Regal Orb** (`add-wanted`) fits a magic item where a missing target
  lands under the rare caps on its side, like an exalt; its odds are the
  add odds a listed route computes for it, and its hit makes the item rare
  with that target (`regal-adds-one`).
- **An Orb of Alchemy** (`fill`) fits a normal item only, since what it
  keeps on a magic one is not stated. Its odds are unknown; its hit makes
  the item rare with four non-target fillers, two on each side
  (`alchemy-four-modifiers`; the split is `alchemy-two-two`, not
  established).
- **A plain Chaos Orb** (`add-wanted`, no omen) fits a rare item where
  every modifier its removal may take is a non-target and a missing target
  can be added whichever it takes, by the reroll's add rules
  (`chaos-replacement-family`, `chaos-replacement-side`, `family-excludes`,
  the minimum modifier level). Its hit removes the first of those in the
  safe swap's order and places the first target. Since 1.0.3, on a rare
  whose only modifier is fractured, it adds one and removes none
  (`chaos-only-fractured-adds`, a simulator reading): it fits where a
  missing target outside the fractured modifier's family has a free slot
  on its side, its odds are the add's alone and
  its hit removes nothing; with two or more modifiers, all fractured, it
  stays unfit. A listed Chaos Orb's odds on such an item are the add's too.
  A whittle stays a removal
  and the reroll keeps its own arm. A Regal's or Chaos Orb's miss is not
  followed by the route chance.
- **A Divine Orb** has no state-ordered rule: it serves only a `manual`
  step, which a state-ordered route refuses.

Since 1.0.7 (`src/catalysing.rs`; the slots spec's § "Catalysing Exaltation
in state order"): an exalt with Omen of Catalysing Exaltation counts the
favour of a catalyst at 20% quality, every modifier with the catalyst's tag
weighing `CATALYST_FAVOUR` (5) times (`catalysing-favour`, a simulator
reading). `ch-data`'s `Pool::favouring` applies it, so the odds shown and the
draw the route chance follows read one pool.

- **State order.** The six blueprints with a side slam list three such
  alternatives first, one per orb grade. `Switches::catalysing`, an
  `ExaltGrade` or `None` (off, the default), says which one a craft may take;
  an alternative it does not name, that does not fit, or that no unblocked
  catalyst helps is read as not listed, so with the switch off every plan is
  as before, but that `ChosenAction::alternative`, a place in the blueprint's
  own list, is three higher on those slams. The step's
  `ChosenAction::catalyst` (`CatalystUse`) holds the catalyst with the highest
  chance, its average count (`catalyst_count`) and the item level that count
  is from; `RouteChance::uses` and `cost::least_spend` spend the count for
  every use.
- **The choice.** `Engine::plan_priced` plans with the switch off and on each
  grade, and keeps per route the plan with the lowest cost per finished item
  (`cheapest`), its grade in `Route::catalysing`. With no prices it is
  `plan_with`. Start the guide with that grade
  (`Engine::start_with`): `Guide::catalysing` keeps it to the craft's end.
  `fractured_bases_priced` and `blocker_advice_with` follow the same choice.
- **Listed order** has no switch. `jewellery-catalyst-exalt`'s slam counts the
  favour of its bound target's best catalyst, and the manual step before it
  names that catalyst. On a jewel, or with no usable catalyst for the target,
  the odds are the plain slam's and their basis (or the reason they are
  unknown) holds `CATALYST_NOTE` and why.

The engine does not read the quality an item already has.

Since 0.3.0 (issue #49): a reveal's odds are an estimate from the slot
spec's § "Reveal odds", the same in both orders. On the side of the
unrevealed modifier on the item as the step finds it (with none, the one
side every aim is on; aims on both sides leave it unknown), n is the
class's desecrated-section modifiers of that side at the item's level not
sharing a family with one on the item (the list `has_desecration_pool`
reads), h the aimed ones among them (each its share of reachable tiers at
the floor), q the side's plain exalt chance for the ordinary aims
(`add_chance`). One set is `1 - (1 - h/n)(1 - q)^2` with a pool and
`1 - (1 - q)^3` without; Omen of Abyssal Echoes makes it `1 - (1 - p)^2`.
`reveal_chance` is that pure formula, the slot model's twin;
`EXCLUSIVE_EQUAL_WEIGHT` is the switch that takes exclusive modifiers as
equally likely (off, an exclusive aim is unknown). The result is
`ch_data::Odds::estimate`, known, its basis saying `an estimate`, what it
counted, for an ordinary aim that exalt draw's weight count and its source
(`pre-1.0 weights` from poe2db, or an override's), and the not-established
facts it `rests on`:
`reveal-exclusive-row` always, `reveal-ordinary-exalt-weights` when an
ordinary aim counted, `exclusive-weights-unknown` when an exclusive one
did, `necromancy-without-pool` when the class has no exclusive modifier on
that side at any level. Unknown when q is and an ordinary aim is on the
side. A desecration's own odds stay unknown (its reason: it only adds an
unrevealed modifier), and `hardest` still counts a desecrated-pool target
as unknown, so no route changes.

Since 1.0.2 q is drawn at the reveal's draw level: the reveal assumes the
bone the route's desecration takes (`desecration_bone` in `route.rs`, the
one resolver both use: the first of Preserved, Ancient and Gnawed that
fits and is not blocked), and `reveal_draw_level`, exported beside
`reveal_chance` and the slot model's twin through `reveal-odds.json`'s
`draw_levels`, reads that bone's Minimum Modifier Level from its catalogue
entry: 40 for an Ancient bone, none for any other. At 40 `add_chance`
keeps the tiers of level 40 or above (a family whose every tier is below
keeps its best) and is unknown below item level 40. When the level counted
on an ordinary aim, the basis names the bone and `level 40`, and
`ancient-bone-reveal-level` after `reveal-ordinary-exalt-weights`; that
the level reaches the reveal's options is not established. With nothing
blocked the Preserved bone is taken, so no estimate changes.

## Tier relaxation in brief

Since 0.2.0. An essence binds a target only at its floor or better, and a
class's best essence for a modifier is often a tier short of what the
player asks for: on belts the Greater resistance essences add tier 3, so
Fire, Cold and Lightning Resistance at T2 on a magic belt plan no route.
`Engine::relax` looks for the one floor to lower, and only when
`Engine::plan` finds no route. For each target in target order, each
data-backed currency of the class (essences, Perfect essences, alloys,
liquid emotions: the only things here that guarantee a modifier) that adds
that target's modifier at a tier worse than its floor, is not blocked and
fits the item level is a candidate. A candidate holds when re-planning
with that one floor moved to the currency's tier gives some route a step
whose chosen action uses the currency. The smallest tier drop wins, then
target order, then data order. The `Relaxation` names the target, its
modifier lines, the old and new floor, the currency (catalogue id and
English name), the target list to plan with and the blueprints that route
through the currency. Accepting it is an ordinary plan with that target
list. It never lowers two floors, never raises one and proposes nothing
when a route exists.

## Blocker advice in brief

Since 0.2.0. The app never reads the Well of Souls' offers
(`desecrate-adds-unrevealed`), so a reveal step says up front which
desecrated modifier to take if no target is offered. `Engine::blocker_advice`
projects the route (state order only; `None` for a listed route, an
unknown blueprint or a rejected one) and finds its first reveal; the
desecration's side is the side of the modifier it reveals. The advice
needs a later add on that side with an Exalted Orb of any grade; the last
one is scored. On the item as that exalt finds it, the reveal's slot is
taken first by a modifier that keeps nothing out (`before`), then by each
of the class variant's desecrated modifiers on that side that the item
level reaches and that are not targets (`after`), and the exalt's chance of
a missing target on that side is read as `add_chance` reads every add: the
families of every revealed modifier on the item, desecrated ones included,
leave the pool. Only modifiers that raise the chance are named, at most
`BLOCKER_LIMIT` (three), best first; equal chances share one
`BlockerPick`, with the ordinary modifiers they keep out (`keeps_out`).
Ordinary modifiers a reveal may offer (`reveal-offers-base`) are left out.
On the relaxed magic belt (Fire Resistance T3, Cold and Lightning T2) the
double slam's reveal names `desecrated-suffix-to-strength-and-dexterity`
and `desecrated-suffix-to-strength-and-intelligence`, keeping
`suffix-to-strength` out of the suffix exalt's pool.

## The essence swap's survival in brief

Since 0.2.0 (the shipped `fractured-essence-swap`; spec, "The essence swap
and an unrevealed modifier"). A state-ordered step whose action is a
Perfect or special essence, or since 1.0.7 an alloy, carries `StepView::swap`, an `EssenceSwap`: the
side its removal takes from (the Crystallisation omen's, else the target's
side when it is full, else either), the modifiers it may take (`removes`,
every one there that is not fractured) and the fractured ones it leaves.
When one it may take is unrevealed, `survival` gives that modifier's
survival chance as known odds, (n-1) in n over the n modifiers it may take
(`removal-equally-likely`; that an unrevealed modifier is in the pool is a
simulator result for Essence of Hysteria and Swift Alloy, not measured in
game),
and for each outcome the step state order takes next on the item that outcome
leaves, by its own `next_step` (no rule of its own): `stays` on the
projection's own hit (where a `swap` step's hit takes the unrevealed modifier
itself, on the item without the next one in its order), `goes` on the
item with the unrevealed modifier removed and the swap's modifier added.
The step's own odds and its place under Certain removals first are not
changed. On the test ring (fractured, unrevealed and ordinary suffixes, all
three slots taken) the survival is 1 in 2; if it stays the reveal is next, and
if it goes the suffixes are full again, so `remove` annuls with Omen of
Dextral Annulment at 1 in 2 (it may take the essence's modifier), then
`desecrate-last` with Dextral Necromancy and `reveal-last`. Since 1.0.2 the
chain also follows the swap's miss (the spec's "The side-only recovery loop"):
a removal that takes a target leaves the item without it and with the
essence's modifier, crafted, and the route's own next picks recover on that
side (the side's annulment, Omen of Light for a wrong desecrated modifier,
then the step that adds the target again), counted in the route's chance and
expected uses; a lost target that no step adds again is a failed state. An
annulment that took the essence's modifier brings the essence step back, bound
to that modifier. A full side is never desecrated: the route frees the slot
first. Since 1.0.2 the chain also follows both takes of the swap's removal
(`essence-takes-desecrated`, not established): where its side holds a revealed
desecrated non-target beside another non-target, the hit splits, 1 in k to
that desecrated modifier and the rest to the projection's take; the preview,
the Risk line and the next step keep the one take, and the step's basis names
the fact. The listed order sets no `swap`.

## The CLI

```text
cargo run --quiet --locked --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --example check_blueprints -- apps/crafting-helper/blueprints
```

Takes files or folders (a folder's `.toml` files, sorted), runs the
structural and the data-backed checks, prints one
`<path>:<line>:<col>: <message>` line per error and one `<path>: ok` line
per valid file, and exits 1 on any error (2 with no argument).

## Tests

```text
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test engine
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test state_order
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test last_desecration
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test rules
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test fracture
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test rules_1_0
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test crystallised_swap
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test essence_general
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test whittle_erasure
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test catalysing
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test seeds_guides
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test relax
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test blocker
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test essence_swap
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test lord_omen
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test seeds_codex
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test reveal_odds
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test flexible_floor
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test fractured_base
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test planned_item
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test cost
cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine
cargo clippy --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --all-targets -- -D warnings
```

`tests/engine.rs` covers route choice and outcomes over the test
blueprints and constructed items in `tests/items/engine/` (its README lists
them) and `ch-item`'s real fixtures, and holds the listed-order baseline:
the listed `fill-desecrate-exalt` (retired from the shipped set in 0.1.1),
kept as a test copy in
`tests/items/gear/fill-desecrate-exalt/`, still names a plain Exalted Orb on
two prefixes and a suffix and still rejects a rare with one target.
`tests/state_order.rs` covers state order over the `test-state-*`
blueprints and `ring-state-*` items there: the guide's pick, the
projection, the passed-over exalt, `greater-omen`, the removals, the
desecration's free slot and the rejections, and on the shipped blueprints
a wrong reveal kept through the same-side exalt, Light coming once the
side is full (`a_wrong_reveal_waits_for_the_same_side_exalt`).
`tests/last_desecration.rs`
covers the last-target desecration over the shipped blueprints and the
owner's two-prefix, one-suffix belt and its later states in
`tests/items/last-desecration/` (constructed; its README lists them): the
desecration and reveal on an undesecrated rare, an item with a desecrated
target keeping its route, the fallback reason with no pool or a blocked
Necromancy omen, two missing targets left alone, and a wrong reveal lit
off and desecrated again. `tests/rules.rs` (0.1.4) holds the guides'
route rules over the test blueprints and constructed items in
`tests/items/rules/` (its README lists them), each beside its baseline:
a jewel takes the plain Exalted Orb while a ring keeps the Perfect one
(`a_jewel_route_takes_the_plain_exalted_orb`,
`a_ring_route_keeps_the_perfect_exalted_orb_baseline`),
`weak-magic-start` on magic boots with movement speed T3 at item level 82
and not with T2 (`a_weak_magic_prefix_rejects_a_route_that_spends_an_upgrade`,
`a_top_two_magic_prefix_keeps_its_route_baseline`), a certain removal
before an uncertain step (`a_certain_removal_goes_before_an_uncertain_step`,
`an_uncertain_removal_keeps_file_order_baseline`), and the essence swap's
odds, side and order (`an_essence_swap_shows_its_removal_odds`,
`an_essence_swap_on_a_full_side_removes_from_that_side`,
`a_certain_essence_swap_goes_before_an_uncertain_step`,
`an_essence_swap_with_a_target_on_its_side_keeps_file_order_baseline`).
`tests/fracture.rs` (0.1.4) covers the `fracture` goal and the count
conditions over constructed boots in `tests/items/fracture/`: the
Fracturing Orb's 1.0 rules beside the rule before them
(`fracture_four_modifiers_of_any_kind_baseline`,
`fracture_needs_four_fracturable_modifiers` and the three after it), a fractured
target is a hit and another fractured modifier a miss, the counts take
every explicit modifier, and a desecration on a full side shows its
removal's odds (`a_desecration_on_a_full_side_shows_the_removal_odds`).
Since 1.0.2 it also reads the orb as a gamble (`fracture_gamble`): none
where the plan offers no fracture first
(`fracture_gamble_is_none_below_four_fracturable_baseline`), each target
one in the pool (`fracture_gamble_counts_each_target_one_in_the_pool`),
desecrated and unrevealed modifiers left out of the pool
(`fracture_gamble_leaves_out_desecrated_and_unrevealed`, with the
constructed `boots-five-unrevealed.txt`) and, since 1.0.3, the Mark of the
Abyssal Lord counted in the pool (`fracture_gamble_counts_the_abyss_mark`,
and `fracture_counts_the_abyss_mark` for the step).
`tests/better_route.rs` (1.0.2) covers a better route while guiding over
the test blueprints and constructed rings in `tests/items/better-route/`
(its README lists them) and `tests/items/engine/`: the remainder equals
the planned route at a guide's start
(`remainder_at_the_start_equals_the_planned_route_baseline`), skips the
start conditions once the route is under way (and plans
`chaos-reroll-fracture-first` past its fracture,
`remainder_ignores_the_start_conditions`) and leaves a listed route's
chance unknown (`a_listed_routes_remainder_has_no_chance`); the aimed gain
is no windfall (`the_aimed_gain_is_no_windfall_baseline`), an unaimed one
is, a harder gain than an aim still missing is, and a default weight is
never harder (`a_default_weight_is_never_harder`).
`tests/seeds_guides.rs` (0.1.4) walks the four blueprints from the guides,
`fracture-first`, `full-rare-desecration-rescue`,
`weapons-physical-generic` and `body-armours-single-prefix`, each through
`<id>_hit_path`, `<id>_miss_path` and `<id>_start_refuses`, over the
constructed items under `tests/items/guides/<id>/` (a README each): the
weapon and the armour refuse a weak magic prefix (`weak-magic-start`), and
fracture first and the rescue a rare with the wrong modifier count; the
two state-ordered ones are not in the slot model, so these walks pin
them. `tests/relax.rs` (0.2.0) covers the tier relaxation over the
shipped blueprints and the constructed Heavy Belts in `tests/items/relax/`
(its README lists them): the magic belt with three T2 resistances plans no
route (`belt_t2_resistances_have_no_route_baseline`) and is offered Fire
Resistance T2 to T3 by Greater Essence of Insulation
(`belt_t2_resistances_propose_greater_insulation`), the normal belt is
offered Cold Resistance by Greater Essence of Thawing through
`magic-augment-essence` (`a_normal_belt_proposes_greater_thawing`) and
nothing with the transmutation orbs blocked
(`a_normal_belt_gets_no_relaxation`), and a selection that routes gets
nothing (`a_routed_selection_gets_no_relaxation`). `tests/blocker.rs`
(0.2.0) covers the blocker advice over the shipped blueprints and the
relaxed magic belt in `tests/items/blocker/`: the double slam's reveal
names both Strength-sharing desecrated suffixes, after above before
(`blocker_advice_ranks_the_strength_blockers`), and
`magic-augment-essence`, whose desecration is its last add, gets none
(`no_blocker_advice_for_a_last_desecration`). `tests/essence_swap.rs`
(0.2.0) covers the essence swap's survival over the shipped
`fractured-essence-swap` and the constructed items in
`tests/items/essence-swap/` (its README lists them): the issue #28 ring
with the listed test swap keeps 2 in 4 and carries no survival
(`no_survival_without_an_unrevealed_modifier_baseline`); the ring with a
fractured, an unrevealed and an ordinary suffix gets a certain add and a
survival of 1 in 2, the reveal if it stays and the Dextral annulment at
1 in 2 if it goes (`a_ring_swap_gives_the_unrevealed_suffix_one_in_two`);
that ring after "goes" annuls, desecrates and reveals
(`a_ring_swap_goes_annuls_then_desecrates`); after an annulment that took
the essence's modifier it re-plans with the essence again
(`a_ring_swap_annulment_miss_replans`); the quiver is the prefix case with
Sinistral Annulment
(`a_quiver_swap_gives_the_unrevealed_prefix_one_in_two`); and a Dusk Ring's
one ordinary suffix goes for certain with no survival
(`a_dusk_ring_swap_removes_its_one_throwaway`).
`tests/lord_omen.rs` (0.2.0, issue #40) covers `lord-omen` over the
shipped blueprints and the constructed items in `tests/items/lord-omen/`
(its README lists them): an ordinary target takes the Necromancy omen
alone (`a_base_pool_target_takes_no_lord_omen_baseline`), a ring's
Ulaman prefix takes Omen of the Sovereign beside it
(`a_ring_desecration_for_an_ulaman_target_takes_the_sovereign_omen`), a
body armour and a belt take none (`an_armour_desecration_takes_no_lord_omen`,
`a_belt_desecration_takes_no_lord_omen`), a blocked lord omen leaves the
Necromancy omen and no fallback
(`a_blocked_lord_omen_keeps_the_necromancy_omen`), both Necromancy omens
blocked leave an ordinary target the plain bone with no omen
(`a_blocked_necromancy_omen_takes_the_plain_bone_baseline`) and a lord's
target the plain bone with its lord omen alone, in the whittle and in
`essence-desecrate-double-slam`
(`a_blocked_necromancy_omen_keeps_the_lord_omen`), a Bow's Ulaman prefix
takes the Sovereign in `weapons-physical-generic`'s preview
(`a_bow_desecration_for_an_ulaman_target_takes_the_sovereign_omen`),
and the whittle's waiting desecration lists which target would take which lord omen
(`a_waiting_whittle_desecration_waits_for_its_lord_omen`); `route.rs`'s
unit tests read a lord from tier names, two lords or none giving nothing, and
hold every desecrated modifier the data has on a lord class to one lord
(`every_desecrated_modifier_of_a_lord_class_names_one_lord`).
`tests/seeds_codex.rs` (0.2.0) walks `jewellery-catalyst-exalt` through
`jewellery_catalyst_exalt_hit_path`, `_miss_path` (a missed suffix
annulled with Dextral Annulment, then the catalysts again) and
`_start_refuses` (a modifier that is not a target, a magic item) over the
constructed ring in `tests/items/codex/` (its README lists them), and its
slam's odds: on a prefix five times the target's weight, with the plain
slam's numbers and the catalyst note where its catalyst is blocked
(`a_catalysing_slam_counts_its_targets_catalyst`), and no note on a
slam without Catalysing (`a_plain_slam_carries_no_catalyst_note_baseline`).
`tests/catalysing.rs` (1.0.7) holds the rule on the general routes: the
positive control holds the engine's favour to what Craft of Exile 2's
simulator counted on an empty ring on 2026-12-23, counts that also rule out a
favour of four or six (`the_favour_matches_the_simulators_counts`), and the
favour is exactly five in today's pool
(`a_catalyst_makes_its_tag_weigh_five_times`). Today's life chances are held to
the simulator's counts of 2026-12-24, 4,000 tries a side
(`todays_life_chance_matches_the_simulators_counts`), and to the chances
computed from the site's weights of that day
(`todays_life_chance_matches_the_sites_weights`). The
baseline compares
the shipped blueprints with copies without the three alternatives
(`the_switch_off_plans_as_before_baseline`), and the rest cover the count by
item level, the catalysts of every try, the choice by price, a jewel and a
blocked omen, catalyst or orb. `tests/slots.rs` holds the picks to the slot
model over `tests/items/slots/catalysing-cases.json`.
`tests/reveal_odds.rs` (0.3.0) runs the slot model's reveal cases,
`tests/items/slots/reveal-odds.json`, through `reveal_chance`
(`reveal_chance_matches_the_model_cases`, with the equal-weight switch on
and off), keeps a desecration's own odds unknown and its binding as
before (`baseline_desecration_odds_stay_unknown`), and plans over the
owner's belt, a ring, boots and the constructed items and test blueprints in
`tests/items/reveal-odds/` (its README lists them): an ordinary target's
two exalt draws and reroll, an exclusive target's one in the side's pool,
three draws with no pool on the side or below its level, no reroll
without Omen of Abyssal Echoes, a jewel's ordinary target and one beside a
modifier with no real weight unknown, and a
listed reveal before its desecration taking its aims' side. Since 1.0.2 it
also holds `reveal_draw_level` to the parity file's `draw_levels`, with
every catalogued bone required to have an entry
(`reveal_draw_level_matches_the_model_cases`). An Ancient bone's level 40
moves q on a ring, with a pool and without one, in listed and state order
(`reveal_after_an_ancient_bone_draws_at_level_40` and its siblings). Below
item level 40 that reveal is unknown
(`reveal_after_an_ancient_bone_below_level_40_is_unknown`, over
`ring-unrevealed-prefix-level-30.txt`). After a Preserved or Gnawed bone,
and for an exclusive target, the estimate is unchanged (the `_baseline`
tests). Two unit tests
in `src/odds.rs` hold what the estimate says of its weights:
`a_reveal_of_an_ordinary_target_says_where_its_weights_come_from` and
`a_reveal_of_an_exclusive_target_names_no_weights`.
`tests/rules_1_0.rs` (1.0) covers a flux on one, two and unclear matching
resistances, the Breach and Contempt modifiers that nothing removes, and a
Crystallisation omen with an alloy. `tests/shipped.rs` also holds the
shipped class lists to the 28 classes and checks that the blueprints 1.0
retired, kept in `tests/items/retired-1-0/`, are refused with their reason.
`tests/flexible_floor.rs` (1.0.2) holds "As high as possible" on the
magic belt of `tests/items/relax/`: the floor-less flexible target takes
Greater Essence of Insulation's tier
(`as_high_as_possible_takes_the_essence_tier`), the best essence tier wins
(`the_best_essence_tier_wins`), a blocked essence does not lower it
(`a_blocked_essence_does_not_lower_the_floor`), and the baselines: a
modifier no essence adds keeps the best tier
(`as_high_as_possible_without_an_essence_keeps_the_best_tier_baseline`)
and an explicit floor is not lowered
(`an_explicit_floor_is_not_lowered_baseline`).
`tests/fractured_base.rs` (1.0.2) builds the fractured base of the
`reroll-bought-fractured-base` dagger's two targets on a cleared base,
plans a route for each, and skips an item already fractured; it builds
every normal modifier's fractured base at every tier on every shipped
class and variant and parses it back
(`fractured_base_item_parses_back_for_every_shipped_class`), keeps a
refusal's reason (`fractured_base_keeps_the_refusal_reason`) and leads with
the better route (`fractured_base_headline_prefers_the_better_route`).
`tests/planned_item.rs` builds every base entry of the data as a white, a
magic and a rare item (`every_base_in_the_data_builds_a_planned_item`), plans
a planned Sapphire Ring like a grabbed one
(`a_planned_item_plans_like_a_grabbed_white_one`), and holds the kinds of
start on it: rare only with maximum Life and added Physical Damage wanted at
T3 (`a_kind_with_a_start_without_a_route_is_not_asked_for`), both with Life at
T2 (`both_kinds_with_routes_are_asked_for`). The cause is the
`weak-magic-start` rule, not how many targets there are: with the same three
targets, Life at T3 gives rare only, naming Life and the tiers T1 and T2, and
Life at T2 gives both (`the_prefix_tier_alone_leaves_magic_out`), and a magic
ring with Life at T1 or T2 has a route for the four T3 targets
(`a_better_magic_start_has_a_route`). No room on a magic base and a route
missing for another reason are kept apart from it
(`other_reasons_are_told_apart_from_a_weak_magic_start`). Its baseline pins the text
`fractured_base_item` parses (`fractured_base_text_is_unchanged_baseline`).
`tests/side_recovery.rs` (1.0.2) covers the side-only recovery loop over
the constructed items in `tests/items/side-recovery/` (its README lists
them) and the test blueprints `test-swap-then-desecrate` and
`test-swap-state`: the essence swap's miss followed by the side's
annulment and the bone (`an_essence_swap_miss_is_recovered_on_its_side`),
the annulment that frees a full side before the desecration
(`a_full_side_desecration_miss_is_recovered`), the side omen it names, a
lost target no step adds again as a failed state, the swap before the
repeatable desecration, the loop counted in the expected uses, and the
owner's Talisman rolling its desecration last, each beside its baselines.
`tests/limits_classes.rs` (1.0.2) covers the bone routes on One Hand
Swords, Two Hand Swords, Daggers, Traps and Jewels over the constructed
items in `tests/items/limits/` (its README lists them): a jawbone on a
sword, a dagger's, a sword's and a trap's lord omen (since 1.0.7), the Cranium on a jewel, `fracture-first`
on a two hand sword and, with a plain Exalted Orb, on a jewel, the
catalyst route on a jewel but not on a belt, and the route order (the
essence swap first on the owner's Talisman, after the bone routes on a
belt where no essence adds a target, the ring's and the amulet's
unchanged), each beside its baselines.
`tests/limits_swap.rs` (1.0.2) covers the safe swap on every state-ordered
route but `fractured-essence-swap`, over constructed rings in
`tests/items/limits/` and two test copies of shipped blueprints with the
`swap` step: a rare route takes Essence of Hysteria first where its
removal is certain, an adding route (`rare-clean-then-slam`, and
`magic-augment-essence` once the essence made the ring rare) takes no
swap that may remove a target, the chaos reroll keeps its lowest-loss
swap with both Crystallisation omens blocked or a target on both sides, and
no swap is taken beside a crafted modifier, each beside its baselines.
`tests/crystallised_swap.rs` (1.0.7) covers the swap with a
Crystallisation omen over `tests/items/crystallised/` and the reroll cases'
rings: the omen on the target's side and on the other one, its uses and
cost, the unproven fact in the odds basis, `fractured-essence-swap` with a
Perfect essence, and what must not change: both omens blocked, a blueprint
copy with the plain alternative alone, and a target on both sides.
`tests/essence_general.rs` (1.0.7) covers a target only an essence or an
alloy adds on the general routes, over `tests/items/essence-general/`: placed
by each with its own currency, the crafted place kept for it, the
Crystallisation omen where only that is safe, and ordinary targets planned as
before. Bloodbound Essence's modifier on a spear and a bow and Essence of the
Sanguar's on a wand go the same way, on items built in the test
(`the_general_routes_place_bloodbound_essences_modifier`).
`tests/whittle_erasure.rs` (1.0.7) covers the whittle over
`tests/items/whittle-erasure/`: with an Erasure omen where only that makes it
certain, past a fractured lowest level, at a tie, beside a mark, and as
before against blueprint copies without the second alternative, with the omen
blocked too.
`tests/limits_flux.rs` (1.0.2) covers the fluxes in state order over
constructed rings in `tests/items/limits/` and a test copy of
`rare-clean-then-slam` with the `flux` step: a certain Blazing Flux on one
match, one in two beside a cold resistance target (with its risk, and an
unknown route chance), refused beside a fire resistance of its own type,
unknown odds beside a fractured resistance, a certain flux before a
certain removal, Chilling, Crackling and Void Flux on the shipped rare
routes, a refusal that names a modifier the projection placed by its id,
beside the listed `amulets-resist-spirit` and a route with no resistance
target, both unchanged. Since 1.0.3 it also covers a flux beside a
fractured resistance, whose reason says the flux leaves it unchanged
(`a_flux_leaves_a_fractured_resistance_unchanged`), and the Void Flux's
cold tiers: a mapped tier at the floor counts
(`a_void_flux_counts_the_cold_tier_it_maps`), one below it does not fit
(`a_void_flux_below_the_floor_does_not_fit`), and a flux with no recorded
mapping keeps its odds
(`a_flux_tier_without_a_recorded_mapping_is_not_counted_baseline`).
`tests/limits_currencies.rs` (1.0.2) covers a Regal Orb, an Orb of
Alchemy and a plain Chaos Orb in state order over constructed rings in
`tests/items/limits/` and test copies of `magic-augment-essence` and
`rare-clean-then-slam` with the new steps: a Regal Orb makes a magic ring
rare with a target no essence adds and needs a magic item, an Orb of
Alchemy makes a normal ring rare with two fillers a side and refuses a
magic one, a plain Chaos Orb fits only where every modifier it may remove
is a non-target and adds a target on a side with room, and the shipped
routes regal, alchemise and chaos where the step before is no candidate,
beside its baselines: the essence before the regal, the transmutation
first, a whittling Chaos Orb still a removal, and a Divine Orb refused in
state order. Since 1.0.3 it covers a Chaos Orb beside a fractured
modifier: beside one other it takes only the other
(`a_state_chaos_beside_a_fractured_modifier_takes_only_the_other_baseline`),
on an only fractured modifier it adds and removes nothing, with two
fractured modifiers as the refused control
(`a_state_chaos_on_an_only_fractured_modifier_adds_without_removing`), and
a listed Chaos Orb there counts the add alone
(`a_listed_chaos_orb_on_an_only_fractured_modifier_counts_the_add_alone`).
`tests/essence_target.rs` (1.0.2) covers essence-only targets on
`fractured-essence-swap` over the
items in `tests/items/essence-target/` (its README lists them): added by
their essence alone, one tier, refused two at a time, no fractured-base
entry, `gloves-crit-melee` shipped again, and the owner's Talisman running
the Perfect essence swap at 3 in 4, its chance and uses half of each
take's route (`the_talisman_after_the_ordinary_take_baseline`,
`the_talisman_after_the_desecrated_take_baseline`,
`an_essence_swap_may_take_the_revealed_desecrated_modifier`).
`tests/marks.rs` (1.0.4) covers what a mark on the item is to the
engine, over the owner's amulet (`ch-item`'s real fixture) and rings built
in the test: its slot, no family, the freed desecrated and crafted place,
the chance each removal takes it (the simulator's two shapes, 1 in 4 and 1
in 6, among them), the Fracturing Orb, the whittle, and the Bloodvials'
classes against the data's lists of Bloodforged modifiers per variant; since 1.0.5 a
grabbed Forgemark's slot and grade
(`a_grabbed_forgemark_holds_its_slot_and_its_grade`), and the refusal of an
unknown mark (`an_item_with_an_unknown_mark_is_refused_with_its_line`).
`tests/mark_routes.rs` (1.0.4) covers the routes: the mark step and what
keeps it out, the forge last, the switch off
(`marks_off_never_plans_a_mark_step_baseline`), the guide through the
owner's amulet and what it refuses, the offer, and since 1.0.5 the
Forgemarks: the grade a recovery mark takes, the item levels each grade works
at, a bare Forgemark whose grade is not known
(`a_bare_forgemark_above_item_level_64_has_an_unknown_grade`), the forge's
odds, and the owner's sword with its two marks through the forge
(`the_sword_with_two_forgemarks_ends_at_the_forge`).
`marks_cases_match_the_model_file` (`tests/slots.rs`) runs every case of
`tests/items/slots/marks-cases.json`, its items built in the test.
`tests/last_resort.rs` (1.0.5) covers the last-resort mark: what a craft
with the switch off plans and shows, held to a recording made before the
step existed (`last_resort_off_plans_as_before_baseline`,
`tests/items/last-resort/off-baseline.txt`; ten lines recorded anew when the
game's patch 1.0.1 moved the weights, see its README), each case with an offer and
each without one, why an offer has no route to show, the grade, the forge's chance and its two outcomes, the
words that say it is final, and the mark currency in the route's uses.
`last_resort_cases_match_the_engine` (`tests/slots.rs`) runs every case of
`tests/items/slots/last-resort-cases.json`: the routes, what each step marks
and awaits, and the offers. Two of its `bloodforged-` cases name a target
that cannot be chosen, which the engine refuses where the model finds no
route. No modifier of a ring shares a family with one of its Bloodforged
ones, so four of the five family cases stand on an amulet and one on a trap.
`tests/bloodforged.rs` (1.0.5) covers a Bloodforged target: when it can be
chosen, the mark put last and the guide through the forge either way, each
amulet vial against the four targets one gives and the five both give, the
unknown odds and the partial cost, the suffix added first, and the owner's
forged amulet, which holds its target. Since the game's patch 1.0.1 it also
covers one on a targe, a focus and a sceptre, the maximum Block chance
refused beside Ulaman's desecrated one, and that a granted skill excludes no
other modifier. `src/guide.rs`'s own tests cover the
forge's third result, a Bloodmark that became what the data cannot read.
`tests/cost.rs` runs every case of `tests/items/cost/cost-cases.json`
against `cost_model.py`'s expectations, the three units among them
(`three_units_convert_the_exalted_total`,
`a_unit_without_a_rate_is_left_out`), runs every case of
`tests/items/cost/carry-cases.json` beside it through `cost::carried`
(`carry_cases_match_the_engine`), and counts a Bloodvial and not the
bench (`a_route_with_a_mark_counts_the_vial`).
`tests/common/` holds the helpers every engine test file shares. A `-p` build does not need the npm
build.

`tests/items/slots/cases.json` is the contract between the model and the
engine: each case's abstract item and targets and what each of the four
modelled state-ordered blueprints (`V2`; not the two from the guides)
must preview on it. 0.1.4 added two cases, `rare-certain-removal-first`
and `rare-uncertain-removal-keeps-order`, for Certain removals first.
0.2.0 gave each desecrated-pool target its `lord` (issue #40, the
`lord-omen` rule), which `tests/slots.rs` checks against the tier names of
the real modifier behind its alias; `magic-two-good`'s desecrations now
record Omen of the Liege, from the model's side. The model owns it
(`tests/test_crafting_helper_slot_model.py`); the engine's parity test,
`tests/slots.rs`, builds a constructed item per case and asserts every
expectation. A disagreement is settled by the spec, never by editing the
case file from the engine's side. `tests/items/slots/reveal-odds.json`
(0.3.0) is the same kind of contract for a reveal's estimate: each case's
n, h, q and reroll and the chance the model gives, and since 1.0.2 each
bone's `draw_levels` entry, which `tests/reveal_odds.rs` checks against
`reveal_chance` and `reveal_draw_level`.
