# Crafting Helper

A small window for Path of Exile 2 that helps you craft items. You copy an
item in the game with the game's own `Ctrl+Alt+C`, then press the app's
hotkey (`Ctrl+Alt+X` by default) or `Ctrl+V` in its window, and the window
becomes the craft window: it shows the item and its modifiers, lets you pick
the modifiers you want as targets (each with a tier floor), and previews the
route a crafting blueprint takes to them, each step with its currency, its
omens and its rough odds, or "odds unknown" and why, and the route with
its chance of finishing, or "unknown" and the step that makes it so; on any
rare it can offer a Chaos reroll route that starts from the item as it
stands. *Start crafting* turns
it into a guide: you take the step in the game and hover the item, and the
app reads the item's tooltip from the game's window with Windows' own OCR
and says whether the step hit or missed and what to do next. A read it
cannot trust changes nothing and says to grab the item again, which always
works. While a craft is guided and the game is in front, a click-through
overlay over the game shows the current step, where a hit and a miss go
and the last outcome. The app reads the clipboard once per grab and never
watches it; copies of the game's window stay in memory. It uses no
keyboard hook, sends the game no keys, reads no game memory, moves no
mouse and clicks nothing. You can also plan a craft without an item: pick
a class, a base type and an item level, and see the routes, chances and
costs before you own the base. A button opens Craft of Exile in your web
browser for the crafting this app does not cover, and the *Find a base on
trade* panel opens a trade site search, in the same browser, for a magic
base that already carries the modifiers you want, a rare base with one of
them fractured, or a base to finish the craft you planned, so a craft can
start from a bought base.

- UI direction, windows and states: [`ui-design.md`](ui-design.md)
- The design reviews: the craft window's direction, before it was built
  ([`design/review-direction.md`](design/review-direction.md)), the built
  pages ([`design/review-craft-window.md`](design/review-craft-window.md)),
  and the overlay's direction, before it was built
  ([`design/review-overlay.md`](design/review-overlay.md))
- What each crafting item does to an item's modifiers:
  [`crafting-mechanics.md`](crafting-mechanics.md)
- What the game's patch 1.0.1 changed for crafting, each change with its
  source and date, and what is still open:
  [`patch-1-0-1.md`](patch-1-0-1.md); the same for the modifier data, tier by
  tier: [`patch-1-0-1-data-diff.md`](patch-1-0-1-data-diff.md)
- The same for Path of Exile 2 1.0: [`patch-1-0.md`](patch-1-0.md) and
  [`patch-1-0-data-diff.md`](patch-1-0-data-diff.md)
- Research note (poe2db's modifier pages, the data extractor, the data
  files, the trade site's stat ids, the item tooltip on screen):
  [`crafting-helper-research.md`](crafting-helper-research.md)
- Writing and checking a crafting blueprint: [`blueprints.md`](blueprints.md)
- How a state-ordered route uses an item's free slots, and the facts it
  rests on with their labels:
  [`docs/models/crafting-slots-spec.md`](../models/crafting-slots-spec.md);
  why routes are planned that way:
  [`docs/adr/0001-crafting-helper-route-design.md`](../adr/0001-crafting-helper-route-design.md);
  which crafting items reach which classes and routes, and the route order
  since 1.0.2:
  [ADR 0005](../adr/0005-crafting-helper-no-limit-without-a-game-fact.md);
  why the search for a base to finish a craft looks as it does:
  [ADR 0007](../adr/0007-crafting-helper-imaginary-base-search.md)
- The item text parser the app uses:
  [`apps/crafting-helper/crates/ch-item/README.md`](../../apps/crafting-helper/crates/ch-item/README.md)
- How the app updates itself, shared with the quest tracker and the
  waystone roller: [`docs/app-updates.md`](../app-updates.md)

## Overview

- **One window, `Crafting Helper.exe`** (since 0.2.0; `crafting-helper.exe`
  before, and a 0.1.x copy that updates itself keeps that old name: the
  update bullet below). A Tauri app: the app's logic
  (`ch-app`) is a Rust crate, and the UI is Svelte and TypeScript in an
  ordinary window titled "Crafting Helper", resizable and in the taskbar.
  Closing the window quits the app. Only one copy runs; starting a second
  brings the first to the front.
- **The game version and the item classes it knows.** The rules and the
  modifier data are Path of Exile 2 1.0.1's, read on 2026-12-24
  ([`patch-1-0-1.md`](patch-1-0-1.md), and [`patch-1-0.md`](patch-1-0.md) for
  1.0). In this guide "since 1.0.1" and the like name the helper's own
  versions; the game's patch of the same number is written "the game's patch
  1.0.1", and the helper follows it since its version 1.0.7. It knows 28
  classes: Gloves, Boots,
  Helmets, Body Armours, Tower Shields, Crest Shields, Targes, Bucklers,
  Foci, Quivers, Wands, Staves, Sceptres, One Hand Maces, Two Hand Maces,
  One Hand Swords, Two Hand Swords, Daggers, Spears, Quarterstaves, Bows,
  Crossbows, Talismans, Traps, Belts, Amulets, Rings and Jewels. Tower
  Shields, Crest Shields and Targes take the place of the old single shield
  class; they, the swords, Daggers and Traps are new in 1.0. Since 1.0.1
  the two Chaos reroll routes name all 28 classes, the swords, Daggers and
  Traps included (below); since 1.0.2 the six routes that desecrate with a
  bone do too, and the catalyst route covers Jewels.
- **Grabbing an item.** In the game, hover the item and press
  `Ctrl+Alt+C`, the game's own copy of the item's text. Then either:
  - press the app's **hotkey**, `Ctrl+Alt+X` by default, a global shortcut
    that works while the game is in front. Each press reads the clipboard's
    text once; or
  - press **`Ctrl+V` in the app's window**. The window takes the text the
    paste carries. A paste into a text field of the window is that field's,
    not a grab.
- **The craft window** is the main window's craft area, in one of four
  modes:
  - **Nothing grabbed**: how to grab, and *Plan without an item* (below).
  - **Can't plan this item**: the last grab is not an item a blueprint
    plans for (a text that is not an item copied with `Ctrl+Alt+C`, or the
    engine's refusal, such as a corrupted item), with the reason in words
    and the grabbed text shown.
  - **Planning**: the item (name, rarity, base, class, item level, and its
    prefixes and suffixes with their tiers), the **targets** (the
    modifiers this base can roll at its item level, as prefixes, suffixes
    and desecrated, filterable by text; each chosen one with a floor, "As
    high as possible" by default or "At least T<n>", "As high as possible"
    accepting since 1.0.2 the tier the best usable essence, alloy or liquid
    emotion gives (below); a choice that would
    take its side past the item's limit is greyed out, below), **Blocked for this
    craft** (the Settings list, which this craft can add to or allow
    from, without changing Settings), and the **route** the engine chose:
    the blueprint's source, the chosen targets with their floors, then
    each step's instruction, the target modifiers a hit of it may place,
    its currency and omens, its rough odds or "odds unknown" (since 1.0.2
    the short form alone, with the basis or the reason on demand under it),
    a fallback line where a blocked item made it take another,
    and, when more than one route applies, a select listing every one as
    `Route 1`, `Route 2` and so on in the engine's order, the previewed one
    selected. A route keeps its number whichever is previewed, so choosing
    `Route 2` shows route 2 and leaves it selected (since 0.2.0; before,
    the previewed route was always listed first as `Route 1`, so a second
    choice could flip back). The blueprint's name is not shown: the technique is the
    app's to follow, not the player's to read. A step that places a
    target says so in the app's own words, naming the currency, its omens,
    the side and the modifiers (`Chaos Orb for +#% to Fire Resistance
    (suffix) or +#% to Cold Resistance (suffix)`). An Exalted Orb of any
    grade names Omen of Sinistral or Dextral Exaltation only while the
    other side still has a free slot (since 0.2.1, issue #42): on an item
    whose other side is full the exalt can only land on the open side, so
    the omen would be spent for nothing, and the step reads as a plain
    exalt (`Perfect Exalted Orb with Omen of Greater Exaltation for …` on
    a ring whose prefixes are full), with the same odds; a blocked side
    Exaltation omen no longer passes that exalt over. This holds in the
    route preview, the guide's current step, the overlay and a fallback
    line. An Exalted Orb step of any grade and a desecration step do not
    say which side they land on (since 0.3.0, issue #49): the free slots
    or the side omen they name already decide it, so the text ends with
    its targets (`… for +# to Armour`) or `, for any modifier`, with no
    "on the prefix side" before them. The step still lands on the same
    side with the same odds, currency and omens; other currencies (a
    Chaos Orb, an Orb of Augmentation, an essence, an annulment) still
    name the side. A removal step names
    the currency with its omens and the modifier it removes, by its text
    on the item (`Orb of Annulment to remove +95(90-104) to maximum Mana
    or +200(168-236) to Accuracy Rating; it takes one modifier at
    random`). Where a listed blueprint lets a clean-up step either whittle
    (Chaos Orb with Omen of Whittling, which takes the lowest-level
    modifier) or annul (a plain Orb of Annulment, which takes one at
    random), the app decides from the modifier levels on the item: the
    whittle when the engine's whittle is a certain hit, every modifier at
    the lowest level being one you do not want (when several share that
    level, the step names each), otherwise the annulment, and the whittle after all when Orb of
    Annulment is blocked for the craft. A step that neither places nor
    removes a modifier (a fill, a quality or a manual step) keeps the
    blueprint's text. The blueprint's notes, the reasoning behind its
    technique, are not shown. With no route, one line per blueprint says
    why it does not apply, and above those lines the app may propose
    lowering one target's tier (below). *Start crafting* starts the guide.

    Nine of the nineteen blueprints are **state-ordered** (four since
    0.1.1, two more since 0.1.4, one since 0.2.0, two since 1.0.1): the
    engine plans them from each side's free slots rather than a fixed
    order, taking the first step whose condition holds on the item as it
    stands, so an item part-way through a craft (a rare with some of the
    targets, a fractured target, a magic item with one good modifier)
    starts where it is. Their route is the path the craft takes if each
    step hits, from this item, so a step may appear twice. On such a
    route no step offers an Exalted Orb without a side omen while a side's
    last free slots are kept for its missing targets and the other side
    has room (when the other side is full the exalt can only land on the
    open side, so the step names no side Exaltation omen, since 0.2.1);
    a step names Omen
    of Greater Exaltation where two free slots take two targets; a step
    that closes a finished side says so in the app's words (`Exalted Orb
    with Omen of Greater Exaltation and Omen of Dextral Exaltation, for
    any modifier`); a removal is a whittle only when it
    is certain to take a modifier you do not want, since 1.0.7 with Omen of
    Sinistral or Dextral Erasure beside Omen of Whittling where only that
    makes it certain (`Chaos Orb with Omen of Whittling and Omen of
    Sinistral Erasure to remove 9(8-11)% increased Rarity of Items found,
    the lowest-level prefix`), else an annulment, which names Omen of
    Sinistral or Dextral Annulment when the other side holds a target;
    and the engine's choice is final (the app does not decide again by
    the modifier levels). How they work: [`blueprints.md`](blueprints.md)
    § "State-ordered blueprints".

    **The last target is desecrated** (since 0.1.2, issue #32). When the
    item is rare, carries no desecrated modifier (an unrevealed one
    included) and exactly one target is missing, a state-ordered route
    places that last target with a desecration on its side instead of an
    Exalted Orb or an essence: the bone for the item's class with Omen of
    Sinistral or Dextral Necromancy (`Use Omen of Sinistral Necromancy,
    then apply the Preserved Collarbone; the desecrated modifier will be a
    prefix, for +# to Armour`), then the
    reveal with Omen of Abyssal Echoes. A reveal that offers no target is
    taken off with Omen of Light and an Orb of Annulment, and the bone is
    used again (since 0.2.0, only once no Exalted Orb step can still add a
    target on that side: below). The desecration says "odds unknown":
    it only adds an unrevealed modifier, and whether that becomes a target
    is the reveal's chance. The reveal shows an **estimated chance**
    (since 0.3.0, issue #49; before, "odds unknown"), worked from
    community counts and the wiki's observations rather than measured
    weights: one of the three options is always one of the class's
    exclusive (desecrated) modifiers while it has one on that side at the
    item's level, each taken as equally likely; the other two are drawn
    like an Exalted Orb over the side's ordinary modifiers; with no
    exclusive modifier on that side, all three are; and Omen of Abyssal
    Echoes counts as one reroll when no target is offered (`~12% (an
    estimate: the first option one of 12 exclusive suffix modifiers; …;
    rests on the not-established reveal-exclusive-row, …)`). The odds name
    the not-established facts the estimate rests on, and stay unknown
    where an Exalted Orb's would (a jewel's ordinary target, or one on a
    side with a modifier that has no real weight, below). When the
    last target cannot be desecrated, the route keeps the step it took
    before, and that step's Fallback line says why (`Perfect Exalted Orb
    instead of a desecration: Omen of Sinistral Necromancy blocked`): the
    item's class has no desecrated modifier on that side at the item's
    level (body armours, boots, gloves, helmets, the three shield classes
    and bucklers have no desecrated prefix, sceptres no desecrated modifier
    at all, and every equipment desecrated modifier needs item level 65), or
    the bone or the Necromancy omen is blocked. A plain bone without the
    omen is never offered in its place, since it could land on the other
    side. An item that already has its desecrated modifier, two or more
    missing targets, and a magic or normal item keep the route as before.

    **What the crafting guides teach** (since 0.1.4, issue #35). The
    maxroll and Mobalytics crafting guides add four routes: a physical
    weapon built on a good magic prefix and Greater Essence of Abrasion
    (Bows, Crossbows, One Hand Maces, Quarterstaves, Spears, Talismans,
    Two Hand Maces), a body armour with one top defence prefix whose other
    prefixes are added together once only that side is open, a rare with
    four modifiers whose target is fractured first (until 1.0.1 after
    Essence of the Abyss, below), and the rescue of a full rare that lacks
    one target, by a desecration on that target's side. Every route keeps to
    the game's one crafted modifier per item (an essence's, an alloy's or a
    liquid emotion's), so `weapons-alloy-budget`, which used two alloys, no
    longer ships. And every route follows the guides' good practice:
    - a step whose odds its exclusions settle says so, 100% or 0%, even
      where the weights are unknown (a jewel's isolation);
    - on a state-ordered route, a removal certain to take only modifiers
      you do not want comes before a step that gambles;
    - a magic item whose target prefix is below the two best tiers it can
      roll at its item level is not upgraded to rare: the route is
      refused, and the reason says a new base is worth more;
    - a jewel is never offered a Greater or Perfect currency, which only
      costs more there: the plain orb is offered instead.
    How they work: [`blueprints.md`](blueprints.md) § "The seed
    blueprints".

    **Short odds, the flexible floor, the cost, the fractured base and the
    fracture offer** (since 1.0.2). Why: [ADR 0004](../adr/0004-crafting-helper-short-chance-flexible-floor-three-units.md),
    and for how a cost is written since 1.0.5
    [ADR 0006](../adr/0006-crafting-helper-carried-cost.md).
    - **The odds and the chance are short.** A step's odds read as a
      percentage or a word alone (`~14%`, `~5.0%`, `under 1%`, `certain`,
      `no chance`, `odds unknown`; a removal that may take a target keeps
      `takes a target 2 in 3;` before it), and the route's **Chance** line
      reads as its route select does (`~75%`, `chance unknown`). What used
      to follow in brackets, the basis, the weights' sources and dates,
      `estimate`, the reason the odds are unknown and the uses up to an
      unknown step, is under each line in a closed disclosure the keyboard
      reaches (*How the odds are counted*, *Why the odds are unknown*, *How
      the chance is counted*, *Why the chance is unknown*). The examples in
      the paragraphs below show the detail's words. The overlay shows the
      short odds with the average tries (`~12%, on average 8.3 tries`).
    - **"As high as possible" accepts the tier a guaranteed currency
      gives.** A target with no floor of its own is planned at the best
      tier the item level reaches, or at the best tier an essence (Perfect
      and corrupted ones included), alloy or liquid emotion adds to it,
      when one fits the item, matches the modifier and is not blocked:
      `As high as possible (T1, T3 accepted)`. So an essence route opens
      for it, and an Exalted Orb's chance counts T1 to T3 alike. An
      explicit "At least T<n>" is never lowered, and a desecrated target
      is never flexible.
    - **The cost is one amount, carried between the orbs** (written so
      since 1.0.5). The **Cost** line reads the way coins are counted out,
      `1 Divine, 3 Chaos, 15 Exalted per finished item`: as many whole
      Divine Orbs as the total holds, then whole Chaos Orbs, and the rest in
      Exalted Orbs, rounded to a whole one. A part of 0 is left out, and a
      total that rounds to nothing (below half an Exalted Orb) reads `less
      than 1 Exalted`. It is per finished item when the route's chance is
      known and below certain and per attempt otherwise; `at least` starts a
      total that leaves something out (`at least a fraction of 1 Exalted`
      when what is counted rounds to nothing). The Chaos or the Divine Orb
      gets no part when it has no price that hour, or was worth no more than
      the orb below it; the detail says which and why. Every amount on screen
      is converted at the prices of the one hour the stamp names and rounded
      on its own, so the steps' amounts need not add up to the route's.
      *Breakdown* under it opens each currency and omen it counts with its
      average uses, price and share in Exalted Orbs, the base when it is
      counted, what a partial total leaves out, the thinly traded mark and
      the chance's label. The rule is ours:
      [`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "The cost
      as one carried amount". The total sits on its own line: the label
      "Cost" above it, the basis (`per finished item`, `per attempt`) below
      it, and the amount on one line that never wraps and never runs out of
      its pane, at every supported window size in both themes.
    - **What a fractured base would cost.** Under the cost (or the chance,
      with the cost off), **From a fractured base** shows what the same
      targets would take from a rare base of this item with one target
      already fractured at its floor: the best route first (the lowest
      cost per finished item when every entry has one, otherwise the
      highest chance; on a tie, the target hardest to roll, by its known
      start weight at its floor), with its cost, or its
      route's short chance with the cost off, `no route`, or `cannot be
      planned:` and the reason when the base could not be built or
      planned; the other targets on demand. A refused base never leads,
      and each refusal is written once to `diag.log` with the modifier's
      id and the reason.
      It always says that the fractured base's price and the annulments to
      clear an item down to it are not counted. It shows only in planning,
      with a route, on an item with no fractured modifier, and only for
      ordinary (not desecrated) targets.
    - **Fracture this item.** When the plan for the grabbed rare holds a route whose first step is
      the Fracturing Orb (no fractured modifier yet, four modifiers the orb
      can fracture, a target among them, the orb not blocked), the Route
      part offers the fracture as the gamble it is, under the cost (or the
      chance) and above From a fractured base: its odds of fracturing a
      target (`~25% that a Fracturing Orb fractures a target: 1 of the 4
      modifiers it can fracture is a target, each as likely.`), each
      target's own share, what a miss leaves (`On a miss: <a>, <b> or <c>
      is fractured instead, for good, and holds its slot.`), *How the odds
      are counted* (each modifier taken as equally likely, `simulator
      (Craft of Exile 2), not measured in game`, and what the orb's pool
      leaves out), and one row per route that begins with the fracture,
      `Route <n> · <chance>` with a **Preview Route <n>** button that
      previews it as the route select does. The Mark of the Abyssal Lord
      counts as one of the four and is in the pool like any other modifier
      (since 1.0.3, the simulator's reading). The offer changes nothing else:
      the route order, the recommendation and the notes are as without it,
      and it is never marked recommended.

    **What 1.0 changed in the routes** (since 1.0.1). Each rule is GGG's or
    the game's own text, with its source in
    [`patch-1-0.md`](patch-1-0.md), unless it says otherwise:
    - A **Fracturing Orb** is offered only on a rare with no fractured
      modifier and at least four it can fracture. A desecrated modifier is
      not one of them, and the route does not count an unrevealed one
      either (whether the game does is not established). Essence of the
      Abyss's mark counts and may be picked like any other modifier (since
      1.0.3: simulator (Craft of Exile 2), not measured in game), so
      `fracture-first` no longer uses Essence of the Abyss, which gains
      nothing: one target among four is a one in four chance either way.
    - The modifiers of **Essence of the Breach** and the two **Liquid
      Contempts** arrive fractured and crafted. Nothing removes them, they
      keep their slot, and no other essence, alloy or liquid emotion is
      offered after them. The flat attack damage ring and the
      three-on-one-side jewel were reworked around that.
    - A **flux** converts one matching resistance at random, so its step
      shows a chance: certain where every resistance it can take gives your
      target, a share where a wanted one could be taken too (each equally
      likely: simulator (Craft of Exile 2), not measured in game). The tier
      it lands on is not counted, except a Void Flux's on a cold
      resistance (since 1.0.3, `void-flux-cold-tiers`).
    - A **Crystallisation omen** works with an alloy, so a route that uses
      the two together no longer rests on an open question. Since 1.0.7 the
      safe swap uses one with essences and alloys alike (*The safe swap*,
      below).
    - Two routes are gone, because the game no longer allows their crafts:
      the gloves with critical damage, which no longer rolls on gloves, and
      the Time-Lost jewel with a larger radius.

    **What the odds are based on** (since 1.0.1). A known chance is worked
    from spawn weights, and it says which it counted. There are three cases:
    - **poe2db's weights from before 1.0**, on every class but the seven 1.0
      added. poe2db still shows the numbers it showed before 1.0, so a chance
      that counts them says so, with the day the page was read (`~9.9% (2000
      of 20150 weight, pre-1.0 weights from poe2db fetched 2026-12-24)`).
      Whether they still hold is not established.
    - **poe2db's weights for Daggers** (since 1.0.7). The class came with 1.0
      and poe2db had no weight for it until its pages of 2026-12-24, so
      nothing there is from before 1.0, and the chance says `weights from
      poe2db fetched 2026-12-24` without the "pre-1.0". On 33 of the 157
      tiers Craft of Exile 2 gives another number (Known limitations).
    - **Craft of Exile 2's weights**, row by row, from
      `data/weight-overrides.json`, which keeps poe2db's number beside each.
      They count in two places. The first is where poe2db has none and shows
      a placeholder 1: 1,330 tiers, which are nearly every modifier that is
      new or moved in 1.0 and every ordinary modifier of the other six new
      classes and of the body armours of all three attributes. The second,
      since 1.0.7, is where the patch notes show that poe2db is out of date:
      41 tiers on Rings and Amulets that the game's patch 1.0.1 made roll more
      or less often, by exactly the share the notes give. The chance names the
      source and its date (`36 of 178 tier weights from Craft of Exile 2 read
      2026-12-24`), or says that poe2db has no weight for the pool when every
      weight it counted stands in for a placeholder.

    Craft of Exile 2's values are the site's, which credits community-gathered
    data for them, not weights measured in the game. 85 of them, a flat 500 on
    every tier of a modifier that may be the site's default rather than a
    gathered value, are flagged, and a chance that counts one says
    `estimate`. A pool that still holds a placeholder leaves every chance
    on that side unknown, and the step says how many there are and names
    one (`odds unknown: no real weight for … tiers the add can roll, such as
    … (poe2db shows its placeholder 1)`): since 1.0.1 that is every jewel,
    where neither source has a weight. Counting a placeholder as a weight
    of 1, as the app did before 1.0.1, made every other modifier look
    likelier than it is. Why: [ADR 0002](../adr/0002-crafting-helper-weight-sources.md).

    **The Chaos reroll on any rare** (since 1.0.1). Two state-ordered
    routes, `chaos-reroll` and `chaos-reroll-fracture-first`, name all 28
    classes and start from the rare as it stands. They rank after every
    other route of the same item, so the select offers them as the last
    routes.
    - **A fractured target on the item**: Orbs of Annulment take the item
      down to the fractured modifier and one more, each naming the
      fractured one as staying (a Chaos Orb or an annulment never takes a
      fractured modifier, documented since 1.0), then a Chaos Orb, best
      grade first, rerolls that one modifier until it is a target at its
      floor, with its average tries (`On average 24 tries.`). That the new
      modifier may be of the removed one's family and never of a family
      still on the item is the simulator's reading
      (`chaos-replacement-family`); that it lands on either side with a free
      slot is not established (`chaos-replacement-side`). With only the
      fractured modifier left, an add comes first.
    - **No fractured modifier**: two routes, fracture a target first (where
      a Fracturing Orb fits the item and a target is among what it may
      pick; a miss fractures a non-target, the case below) or annul down to
      one modifier and reroll it. Above the route select a **Recommended**
      line names the route with fewer average currency uses per finished
      item and gives both routes' numbers (`Route 5, fracture a target
      first: on average 31 currency uses per finished item, against 36 for
      Route 6, annul down to one modifier. A failed attempt counts as
      starting again on a like item.`); the select marks it `·
      recommended`. When either number is unknown the line reads "No
      recommendation" and says what is missing.
    - **A fractured modifier that is not a target**: a line above the route
      says which side's slot it holds for good and whether your targets
      still fit beside it (`+23(21-25)% to Fire Resistance is fractured and
      not a target: it holds a suffix slot for good. Your targets still
      fit: 3 of the 3 suffixes.`). When they do not, or a target shares its
      family, the line starts with `!` and no reroll route is offered.
    - **A step that may take a target says so.** An annulment or a swap
      that may take one of your targets carries a **Risk** line with the
      chance in words and numbers and the targets it may take, then the
      route that keeps them, if one does (`Takes a target 1 in 2: #%
      increased Flask Mana Recovery rate. Route 5 keeps them.`). Nothing is
      annulled on a route without it.
    - **The safe swap.** Where a missing target's swap currency (a Perfect
      or corrupted essence, an alloy, a liquid emotion) can add it at its
      floor, the route places it where everything it can remove is
      unwanted, in place of the Chaos Orb loop there, or, with no such
      point, where the chance of losing a target is lowest, with the Risk
      line. Since 1.0.7 it goes with **Omen of Sinistral or Dextral
      Crystallisation** where the plain swap may take a target and the
      omen's side holds something to take, no target that can go and no
      unrevealed modifier: the omen keeps the removal there, the modifier
      still lands on its own side, and nothing wanted is at risk. The step
      names both items, and both count in the uses and the cost. The omen is
      used only where it makes the removal certain; with a target that can go
      on each side, or with a liquid emotion (the omens do not name them), the
      plain swap is planned as before. Blocking the omen gives the route from
      before, too. No swap is planned, with or without the omen, where all it
      could remove is an unrevealed modifier: you paid for that one and have
      yet to reveal it. With something else to take as well, the plain swap
      may still be planned and may take the unrevealed one: an essence's or
      alloy's step then names both, and its **Survival** line gives the
      chance. A currency is aimed only where the modifier data pairs
      it with the target's tier, and the data pairs the two only when their
      value ranges are equal. The Celestial Alloy adds a hybrid modifier,
      maximum Mana with one level of all Spell Skills, that no Staff or Wand
      tier has, so it is never aimed at a maximum Mana target; since 1.0.7 its
      own modifier can be the target. A step of your own blueprint that binds
      only currencies the data pairs with no modifier (Mystic Alloy on a Wand,
      say) is refused when the blueprint loads, with the reason.
    - **Catalysts and Omen of Catalysing Exaltation** (since 1.0.7), on
      rings and amulets. The omen spends the item's catalyst quality on the
      next Exalted Orb, and at 20% quality a modifier of the catalyst's kind
      is five times as likely to be picked. The helper maps your missing
      target to its catalyst (Flesh for life, Neural for mana, Tul's for
      cold and so on) and plans each general route four times: with a plain,
      a Greater and a Perfect Exalted Orb used that way, and without. It
      keeps the one that makes a finished item cheapest, your base price
      counted. So this needs *Show average cost* on and prices read: with
      no prices the routes are the ones without catalysts. The step is one
      instruction: `Flesh Catalysts to 20% quality (16.8 on average), then
      Greater Exalted Orb with Omen of Catalysing Exaltation for +# to
      maximum Life`. The catalysts count in the uses and the cost, for every
      try, since a miss spends the quality too. Copying the item after the
      catalysts and before the exalt changes nothing in the guide, as long as
      the copy still reads as the same modifiers (Known limitations). A craft
      keeps its choice to the end. Blocking the omen or the catalyst gives
      the plain exalt. The five times and the number of catalysts are the
      simulator's (Craft of Exile 2), not measured in game.
    - **A removal whose outcome decides what comes next is shown split.**
      When an annulment may take, or leave, the modifier that blocks a later
      swap, the route ends at that step and shows each outcome with its
      share and its own numbered steps (`If 24(20-29)% increased Mana
      Regeneration Rate goes (1 in 2, ~50%):` with the essence, `… stays (1
      in 2, ~50%):` with the Chaos Orb), and a swap inside an outcome says
      how often it is reached (`Reached on ~50% of attempts.`). The guide
      reads the item after the removal and takes the step that outcome
      calls for. How they work: [`blueprints.md`](blueprints.md) § "The
      chaos reroll".

    **A swap currency whose family is on the item is refused** (since
    1.0.1). A Perfect or corrupted essence, an alloy or a liquid emotion
    removes a random modifier and adds its own. While the item holds a
    modifier of the same family, at any tier, the helper never plans that
    currency, in any route, and says why and what would make it usable,
    in a Fallback line or under "No route reaches these targets"
    (`Essence of Hysteria is refused while 35(30-39)% increased Mana
    Regeneration Rate is on the item: they share a family. Remove that
    modifier first to use it. The refusal is a simulator reading (Craft of
    Exile 2), not measured in game.`); with that modifier fractured, the
    currency cannot be used on the item at all. GGG's notes and poe2db's
    item text say nothing of this case; Craft of Exile 2 refuses it every
    time, and by the owner's rule of 2026-12-21 a simulator result counts
    as the game's behaviour, so the refusal ships, labelled as the
    simulator's ([`patch-1-0.md`](patch-1-0.md) § "Not established",
    "Settled by the owner's simulator rule"). The simulator
    also refuses a second crafted currency on an item that already has a
    crafted modifier, even a fractured one, so a reroll route plans no
    swap on an item that holds a crafted modifier the app can see.

    **Chance, tries and the route's chance** (since 1.0.1, always shown:
    chance needs no network and has no setting). Each step's odds stay the
    chance of one try; a step the route repeats until it lands adds its
    average tries (`On average 8.3 tries.`), and an unknown never becomes a
    number. Under the route select, a **Chance** line gives the chance that
    the craft finishes with misses and loops counted (since 1.0.2 a route
    that recovers from every miss says `always finishes (misses are
    retried)` there, and `certain` in the route select; a route with a
    step whose miss ends the attempt, such as a Fracturing Orb that can
    fracture a modifier that leaves a target no room, shows its percent,
    never `always finishes`, and `over 99%` rather than `~100%`), and the weakest
    source it counted (`~34% that the craft finishes, misses and loops
    counted (pre-1.0 weights from poe2db fetched 2026-12-24)`), or
    `unknown:` with the step that makes it so, its
    reason, and the average uses up to that step. Under it, the average
    currency and omen uses of one attempt (`On average per attempt: 2 Orb
    of Annulment, 24 Perfect Chaos Orb.`). Each option of the route select
    carries its route's short chance (`Route 2 · ~34%`, `Route 3 · chance
    unknown`). A listed route's chance is unknown: it follows its
    blueprint's fixed transitions, not the item. A step that rests on a
    simulator reading carries a **Note** line saying so with the label
    written out. The overlay shows a step's average tries beside its odds,
    and leaves the route's chance, the Risk and Note lines and the average
    uses to the main window.

    **Average cost** (since 1.0.1, only with *Show average cost* on in
    Settings, *Cost*; off by default, and with it off no cost line is
    drawn and no price is asked for). Each time the app opens with the
    switch on, it asks GGG's public Currency Exchange data for one
    completed hour, once (Privacy), and reads the prices of your trade
    league from that answer on this machine. Each step then shows its
    average spend after its average tries (`1 Chaos, 5 Exalted on
    average`): the step's average uses of each currency, omen, bone,
    essence and retry, times that item's price. Under the average uses a
    **Cost** line gives the route's average spend: per finished item when
    the route's chance is known and below certain, per attempt otherwise
    (`1 Divine, 3 Chaos, 15 Exalted per finished item`; how the amount is
    written is above). The **Base price** field beside it is
    the one price you type: what you paid for the base, in Exalted Orbs,
    counted once per finished item, kept in memory for this craft and
    never saved; left empty, the per-item spend says it leaves the base
    out. Every other price comes from the hour's answer. Under the Cost
    line, a stamp names where the prices are from (`Prices: Conquerors of
    Wraeclast, the hour to 18:00 UTC, 2026-12-17.`). A price is in
    Exalted Orbs: an item's trades against the Exalted, Chaos and Divine
    Orb in that hour and league, pooled by volume, the Chaos and Divine
    Orb converted at their own trades against the Exalted Orb in the same
    hour (our rule, not GGG's or the market's:
    [`docs/models/crafting-cost-spec.md`](../models/crafting-cost-spec.md)).
    An item with fewer than 10 traded in the hour is named as thinly
    traded with its count (`Thinly traded in the hour: Perfect Chaos Orb (4
    traded).`). An item with no trade in that hour has no price, never a
    price of zero: the total leaves it out and names it with its average
    uses, and a route with an unknown step counts up to that step and names
    it (`at least 1 Chaos, 5 Exalted per attempt`, with `Not counting 1.1
    Omen of Abyssal Echoes (no price) and everything from step 4 (odds
    unknown).` in the detail). A cost built on an
    estimate or on pre-1.0 weights says so in its chance's words. When
    every currency of both offered reroll routes has a price, the
    recommendation compares them by spend per finished item and says so;
    otherwise it compares average uses as before. A league with no trades
    in that hour, or a request that failed, gives no number and one line
    (`No prices: <reason>. They are asked for again the next time the
    helper opens.`); after you change the league the stamp says the prices
    are the old league's until the next open. Prices are never fetched on
    a timer, after a failure or on a league change. Why that hour, and
    what was measured of the feed:
    [`price-feed-research.md`](price-feed-research.md).

    **Desecrations name their Necromancy omen** (since 0.2.0, issue #37).
    Every desecration that has to land on one side tells you to use Omen
    of Sinistral Necromancy (prefix) or Dextral Necromancy (suffix) first,
    and says which side the desecrated modifier will be (`Use Omen of
    Dextral Necromancy, then apply the Preserved Collarbone; the
    desecrated modifier will be a suffix, for +#% to Cold Resistance`).
    `rings-resist-whittle`'s desecration, which used the plain bone, now
    takes the Necromancy omen of the last target's side: while targets on
    both sides are still missing the preview names both omens (Sinistral
    if the last target is a prefix, Dextral if it is a suffix), and the
    guide names the one once a single target is left. When that omen is
    blocked it falls back to the plain bone, with a Fallback line naming
    the omen. A desecration tied to no side (a blocker on either side)
    still names none.

    **A list with no route may be offered one lowered tier** (since 0.2.0,
    issue #37). When no route reaches the targets, but lowering one
    target's floor to the tier an essence, alloy or liquid emotion
    guarantees lets a route through that currency exist, the Route panel
    says so under "No route reaches these targets" (`Lower +#% to Fire
    Resistance from T2 to T3: Greater Essence of Insulation adds it at T3,
    which unlocks a route.`, for a magic Heavy Belt with T2 Fire, Cold and
    Lightning Resistance), with two buttons: **Lower to T3** changes that
    one floor and shows the route, **Keep T2** hides the proposal and
    leaves the targets as they are (it shows again only when the app
    proposes something else). Only one target is ever lowered, a floor is
    never raised, and nothing is proposed while a route exists.

    **A wrong reveal is kept through the same-side exalt** (since 0.2.0,
    issue #37). On a state-ordered route, when a reveal offers none of your
    targets and the route still has an Exalted Orb step that can add a
    missing target on the same side, with a free slot there, the revealed
    modifier stays on the item through that exalt: it keeps its modifier
    family out of the exalt's pool, so it never lowers the exalt's chance
    and can raise it. Omen of Light takes it off once that side is done,
    as before. A side already full takes Omen of Light first, as in 0.1.x.
    And the reveal step that such an exalt follows names a **blocker**,
    in the route preview and on the guide's step (the overlay does not
    show it), under its odds: `Blocker: If +#% to Cold Resistance is not offered,
    take +# to Strength and Dexterity or +# to Strength and Intelligence
    (keeps out +# to Strength): the suffix exalt's chance of a target goes
    from ~17% to ~20% (pre-1.0 weights from poe2db fetched 2026-12-24)`.
    The brackets mean that both chances are worked from weights that date
    from before 1.0 (What the odds are based on, above). It names at most
    three desecrated modifiers, best first, those of equal chance together,
    and only those that raise the exalt's chance; with none, there is no
    Blocker line. Only desecrated
    modifiers are candidates, and the app does not read the Well of Souls
    screen, so it cannot tell which of them were offered (Known
    limitations). Listed-order routes give no blocker advice.

    **A fractured modifier narrows an essence's removal** (since 0.2.0,
    issue #37). On a rare whose prefix or suffix side is full and holds
    a fractured modifier, the state-ordered fractured essence swap adds
    an essence's target there (Essence of Hysteria's, the one essence
    whose modifiers are in the class lists): the essence removes one of
    that side's other modifiers first, never the fractured one, so with
    no target among them its modifier is certain. Its step names what the
    removal can take and what stays (`Essence of Hysteria for #% increased
    Mana Regeneration Rate (suffix); it removes the unrevealed desecrated
    suffix or +10(9-12) to Dexterity, one at random; +23(21-25)% to Fire
    Resistance is fractured and stays`). When one of those is an
    unrevealed desecrated modifier, a **Survival** line under the odds,
    in the route preview and on the guide's step (the overlay does not
    show it), gives its chance of surviving the swap and the next step on
    each outcome: `The unrevealed desecrated suffix survives the swap 1
    in 2 (…). If it stays, Reveal at the Well of Souls with Omen of
    Abyssal Echoes for … If it goes, Orb of Annulment with Omen of
    Dextral Annulment to remove +10(9-12) to Dexterity; it takes one
    modifier at random, so it spares #% increased Mana Regeneration Rate
    1 in 2; if it takes it, the route re-plans when the item is read
    again.` After the annulment the route desecrates the last target on
    that side with its Necromancy omen and reveals it (Known
    limitations). Since 1.0.7 an alloy's step names what it can remove and
    carries the Survival line in the same way.

    **Target choices respect the item's prefix and suffix limits** (since
    0.1.2, issue #32). The limit is the item's as a rare, read from the
    item: three and three, two and two on a jewel, changed by a line on
    the item that allows one more or one fewer prefix or suffix (the Dusk
    and Gloam rings and amulets, the Distorted and Twisted amulets, a
    Contempt liquid emotion), so a rare Dusk Ring takes four prefixes and
    two suffixes. A side counts its chosen targets (a desecrated choice
    on the side its modifier belongs to) and the item's modifiers that no
    target names and a route cannot take off (fractured, unrevealed). An
    unchosen choice on a side that has reached its limit is greyed out,
    still listed and filtered, its checkbox disabled, and says why on
    hover (`Prefixes full: 2 on the item + 1 chosen = 3 of 3`). A chosen
    one is never disabled: unticking it frees its side and re-enables
    the rest. Since a grab ticks the item's own modifiers (but for the
    first grab after a craft planned without an item, below), a rare with
    three prefixes arrives with its prefix side full; untick one to pick
    another prefix.

    **A modifier only an essence or an alloy adds can be a target** (since
    1.0.2; an alloy's since 1.0.7). Below Prefixes, Suffixes and
    Desecrated, the group *Added only by an essence or alloy* lists the
    class's modifiers that a Perfect or special essence, or an alloy, adds
    and no pool rolls, each naming what adds it (`Gain #% of Damage as Extra
    Cold Damage · Perfect Essence of Ice`, and on a ring *Swift Alloy*
    beside its Attack Speed); the filter matches that name too. Its floor is
    its one tier. An item holds one crafted modifier, so once one is chosen
    the others are greyed out and say why (`Only one modifier an essence or
    alloy alone adds: …`), and a chosen one shows its essence or alloy.
    Since 1.0.7 every route with a safe swap (below) places it with that
    currency, where its removal can take no target, or, on the Chaos reroll
    routes, at the lowest risk; and while it is missing, no route spends the
    item's crafted place on another modifier. The fractured essence swap
    places an essence's, and no exalt, desecration or Chaos Orb places one.

    A grab that enters planning arrives with the item's own explicit
    prefixes and suffixes already ticked as targets, each with its floor
    at the tier it has, so you only add the modifier you want next; one
    the craft cannot keep at that tier is left unticked, without a
    message, and an item with no explicit modifier starts with none.
    After another grab while planning, the list is the targets chosen
    before that still fit the new item, in their order while their side
    has room under the new item's limit, then the new item's own
    modifiers not already in it that still fit. Untick any of them as
    you would any target. A list that would take a side past its limit
    is refused whole, and the status line says why (`Prefixes over the
    limit: 3 on the item + 1 chosen = 4 of 3`).

    The one exception is the first item the helper can plan for that you
    grab after planning without an item (since 1.0.6): that is the base you
    bought. The planned targets that still fit it are kept, the status line
    counts the dropped ones, and none of its own modifiers is ticked, since
    you did not ask for them. A refused grab in between does not use this
    up. Every grab after it ticks the item's own modifiers as above.

    **Plan without an item** (since 1.0.6) plans a craft on an item you do
    not hold. Under the grab prompt, or folded under the item while
    planning, pick an **item class**, a **base type** (the list has a
    filter) and an **item level** (1 to 100; 82 by default, at which every
    tier can roll), and press *Plan this base*. A white item of that base
    becomes the planning item, marked *Planned base*: choose targets as on
    a grabbed item, and the routes, chances and, with *Show average cost*
    on, costs show for it. Plan again to change the base or the level: the
    targets that still fit are kept, and the base price is cleared, as by a
    grab. A craft in progress has to be ended first. The routes start from
    a **white** item, so a base you buy with modifiers on it gets its own
    routes when you grab it. There is nothing to guide yet, so *Start
    crafting* is off and says so, and **Find a base on trade** (below) is
    the main button in its place. After you buy, copy and grab the base,
    this craft's targets and blocked list are still there. The planned item
    is in memory only (Known limitations).
  - **Guiding**: the current step with its odds and two lines, where a
    hit and where a miss go, and the screen watch's line (below); the item
    as last grabbed or read; and the history of each step's outcome, each
    marked "from the screen" or "from a grab". After taking the step in
    the game, hover the item: the app reads it from the screen, classifies
    the change as a hit or a miss and moves on. Or copy the item and grab
    it again, which the app classifies the same way as a hit, a miss or
    unexpected. A clean-up step the app named as a whittle or an
    annulment is judged against the one it named, and decided again on
    the next item when it repeats: a whittle taken where the app said to
    annul (one modifier out and one in) reads as unexpected, and the craft
    asks to plan again, as with any currency other than the one shown.
    On a state-ordered route the step is picked from the item after each
    outcome, so "Step <n>" counts the steps in the order this craft takes
    them; the hit line names the preview's next step and the miss line
    says the next step is picked from the item after the miss.
    *End craft* goes back to planning on the latest item, keeping the
    targets.

    **A better route** (since 1.0.2). When a hit or a miss gains a target
    the step was not aiming at, or the harder of the targets it aimed at
    (by start weight; a default or unknown weight is never harder), the
    helper works out the rest of the current route from the item as it now
    is and sets it beside at most two alternatives: fracturing the gained
    target on this item with a Fracturing Orb (when the orb can fracture
    it), and the best other route from this item. It proposes them only
    when one is more likely or, with *Show average cost* on, cheaper, and
    says which in words (*More likely*, *Cheaper* or *More likely and
    cheaper*). The block **A better route** then sits above the Current
    step and opens by naming the best alternative (`Best: Another route
    from this item, 3 Chaos, 1 Exalted against 1 Divine, 7 Chaos, 1 Exalted
    per finished item.`), its routes in columns side by side: the current
    route first,
    then the best alternative, tagged *Cheapest* (or *Cheapest, less
    likely*) when ranked by cost and *Most likely* when ranked by chance,
    then the other. Each column has its chance (a route that recovers from
    every miss says `always finishes (misses are retried)`; one that a
    missed Fracturing Orb can end shows its percent), its cost (with
    the cost off the row says so and that **Show average cost** in
    Settings turns it on), its average uses and its first step; the
    current route's column says *The route you are on.* where the others
    say why they are better. The cost has two
    lines, each one carried amount: **If every step lands first
    time:** the least the route can cost, one lucky pass with each step
    used once, and **On average, to finish:** what it costs once misses,
    retries and restarts are counted. **Average uses, to finish** opens to each currency and omen
    on its own line (`11 Perfect Exalted Orb`), closed until you open it. A fracture column adds the gamble's
    odds with *How the odds are counted*. Its note says what the numbers leave out: the item's base
    price (already paid), and that a failed attempt counts as starting
    again on a like item. The route changes only when you choose: **Switch
    to this route** starts that route on the item as it now is, with the
    same targets, blocked list and base price, and clears this craft's
    history; **Keep this route** dismisses the block. The next kept
    outcome replaces or clears it, and *End craft* clears it. The block
    takes no focus when it appears; the status line ends `A better route
    is proposed in the helper's window.` The overlay shows nothing of it.

    **Mark a missed modifier** (since 1.0.4; with a Forgemark since 1.0.5).
    An item holds one desecrated and one crafted modifier, so a reveal that
    gave the wrong one, or an essence that did, has to come off before it can
    be tried again. The Forgemarks and Bloodmarks of 1.0 are another way: a
    currency turns the modifier into one, which keeps the slot but frees the
    desecrated or crafted place at once, so a bone or an essence fits again
    (`bench-mark-frees-place`, simulator (Craft of Exile 2), not measured
    in game).
    - **The offer.** When an outcome leaves such a missed modifier and the
      route could use the freed place, the block **Mark the missed
      modifier** appears above the Current step (under *A better route*
      when both show). It says what is marked and with which currency
      (`Auric Gold turns 10(8-12)% increased Cooldown Recovery Rate into a
      Greater Forgemark.`), what that frees, the step that then tries
      again, each later step that could take the Forgemark while every step
      hits, with its chance (or `If every step hits, no later step can take
      the Forgemark. A step after a miss might, and says so when it
      comes.`), that the Forgemaster's Bench comes last, and, with *Show
      average cost* on, what finishing costs with the Forgemark and without
      it. **Final** (since 1.0.5) warns, in the warning colour, that the
      modifier is gone the moment it is marked, what the forge makes of it,
      and that forging finishes every mark at once, fractures each result
      and leaves nothing on the item that can be marked.
      Nothing is marked unless you choose: **Mark it and go on** turns
      marks on for this craft alone, plans the route again from the item
      and clears this craft's history; **Keep this route** dismisses the
      offer. The next kept outcome replaces or clears it. The status line
      ends `A Forgemark is offered in the helper's window.`; the overlay
      shows nothing of the offer.
    - **When it is offered.** The item holds no fractured modifier, a mark
      currency fits, and the targets still missing on that side fit beside
      the mark. What the missed modifier becomes does not matter to the
      craft, so the lowest Forgemark grade that fits is named: the plain one
      up to item level 64, the Greater one above it (on a jewel Raw
      Bloodstone, at any level). A grade the item's level is too low for is
      never named, whatever you blocked: the Greater one needs item level 35,
      the Perfect one 50 (our reading of poe2db's minimums, not measured in
      game). A Forgemark goes on a prefix or a suffix
      and on every class. Where every Forgemark that fits is blocked, a
      Bloodvial is named: on a suffix only, from item level 65, one per
      item, Komaki's on Bows, Crossbows, Daggers, One and Two Hand Maces and
      Swords, Quarterstaves, Spears, Staves, Talismans, Traps, Wands and,
      since 1.0.7, Sceptres; Eldra's on Body Armours, Boots, Gloves, Helmets
      and, since 1.0.7, Tower Shields, Crest Shields, Targes, Bucklers and
      Foci, which the game's patch 1.0.1 added; Rithva's on
      Amulets and Rings; Sevira's on Amulets and Belts. Otherwise the route
      goes on as before, with Omen of Light or an annulment.
    - **It can be lost before the bench.** An Orb of Annulment, a Chaos Orb
      or a Perfect essence, alloy or liquid emotion may take the Forgemark
      or Bloodmark with it. Such a step carries a second **Risk** line (`May
      take the Forgemark 1 in 4 (~25%): …. If it goes, its slot is free
      again and the craft goes on.`). The chance takes every modifier as
      equally likely, which is not established, and the simulator's tries
      behind it do not say which kind of mark they used: that they hold for
      a Forgemark is assumed. Losing it is not a miss.
    - **The last step is the Forgemaster's Bench**, once every target is on
      the item. The same routes end there on a grabbed item that already
      holds a Forgemark or Bloodmark, whether or not marks are on. **Final**
      warns that forging finishes every Forgemark and Bloodmark at once,
      each as a fractured modifier, and that nothing on the item can be
      marked afterwards; **Outcome** gives how many modifiers a Forgemark
      may become with the three likeliest and their chances, and a Bloodmark,
      an Upgrading Forgemark or a bare one whose grade is not known (below)
      as `odds unknown`, with why.
    - **Grab, do not hover.** On the mark step, on the forge step and for as
      long as the item holds a Forgemark or Bloodmark, the watch line asks
      for a grab (`Can't read the item (a Forgemark or Bloodmark): grab the
      item after each step.`): how the game's tooltip draws one is not
      established.

    **Mark a modifier as a last resort** (since 1.0.5). On an ordinary
    modifier you do not want, a Forgemark frees no slot. All it buys is the
    forge's roll in that slot, which may be the target you are missing or
    not, so the helper offers it last and calls it what it is.
    - **When it is offered.** While a craft is guided, after a kept outcome:
      a target is missing, its side is full, and either every other way out
      is blocked or the next step is a removal that could take a target. It
      is never offered while an add, a reveal, a certain removal or the
      recovery above is next, on an item with a fractured modifier, for a
      target the forge cannot give (a desecrated or essence-only one, or a
      floor the item cannot reach), or where the route would not finish, or
      would finish but, planned afresh, begin with another step. It never
      names a target that is already on the item at its floor.
    - **What it says.** The block **Mark a modifier as a last resort** names
      the modifier it would remove and the currency, the highest grade that
      fits and can become the target (`Eternal Gold turns +90(80-107) to
      Evasion Rating into a Perfect Forgemark.`). **Chance** is the forge's
      chance of the target (`~6.6% that the forge turns it into +# to
      Accuracy Rating at tier 3 or better.`); **Miss**, in the warning
      colour, that any other result is fractured, holds the slot for good
      and ends the craft; **Final**, as above. With *Show average cost* on
      it gives what finishing costs with the Forgemark and without it.
    - **Choosing it.** **Mark it and go on** turns the last resort on for
      this craft alone and plans the route again; a later last-resort mark
      of the same craft is then a step with the same warning, without a
      second offer. **Keep this route** dismisses it. The app marks nothing
      itself. The status line ends `A last-resort Forgemark is offered in
      the helper's window.`
    - **The forge then decides.** Its step names the target that waits for
      it, its odds are the forge's chance of that target, and a miss ends
      the craft.

    **A Bloodforged modifier as a target** (since 1.0.5). The target list's
    last group, *Bloodforged*, holds the modifiers a forged Bloodmark can
    become on this class (every class but Jewels and Quivers has some since
    1.0.7: 111 modifiers over 26 classes). Choose one, on an item of
    item level 65 or above: the route puts every other target in place
    first, then a Bloodvial marks one suffix (it adds any suffix first when
    the item has none to give and a slot is free), and the bench turns it
    into one of the class's Bloodforged modifiers. Its chance is always
    `odds unknown`: poe2db lists no weight for them, and nothing says they
    are equally likely. So the route's chance is unknown and its cost is
    `at least`. Choosing one turns the last resort on for the craft, and the
    list says so. One can be chosen per item, and one that cannot be reached
    is greyed out with the reason. On an amulet the Bloodvial follows from
    the target: two of the nine come from Rithva's alone, two from Sevira's
    alone, five from either (`bloodforged-vial-split`, simulator (Craft of
    Exile 2), not measured in game). Since the game's patch 1.0.1 a few share
    their line with another suffix: the maximum Block chance on shields and
    bucklers with a desecrated one, and the reduced Critical Damage Bonus on
    Targes with an ordinary one. The helper takes a fractured one for the
    Bloodforged modifier when the copy names it "of Blood", and otherwise
    tells the two apart by their values.

    **A Forgemark on an item you grab** (since 1.0.5). The item panel names
    it by its grade (`Forgemark`, `Greater Forgemark`, `Perfect Forgemark`,
    `Upgrading Forgemark`, or `Bloodmark`) and says what the forge does with
    it. The words a Greater and a Perfect one are told by are assumed, not
    measured. A mark in any other wording is reported, never guessed: the
    item is refused, the line is quoted, and the message asks you to report
    it at the project's issues page. A bare `Forgemark` on an item above item
    level 64, except on a Jewel, is not refused, but which grade it is is not
    known: the currency that leaves a plain one does not work there
    (simulator (Craft of Exile 2), not measured in game). The panel says so,
    quotes the line and asks for the same report, the forge step shows it as
    `odds unknown`, and no target is left to it. The app sends nothing itself.

    These marks are not the Mark of the Abyssal Lord. The rules are the
    spec's: [`crafting-slots-spec.md`](../models/crafting-slots-spec.md)
    § "Marks as recovery", § "The last-resort mark" and § "A Bloodforged
    target".

  Each grab's text, as copied, is under a *Grabbed text* disclosure with
  its line count and where it came from ("from the hotkey" or "from a
  paste"). A text whose first line does not start with `Item Class: ` is
  still shown, with a warning that it does not look like an item copied
  with `Ctrl+Alt+C`; an item planned without a grab has no text. A grab, a
  planned base and the craft are kept in memory only: nothing of them is
  saved, and the next grab replaces the item.
- **A grab is refused** when the clipboard or the paste holds no text, only
  whitespace, or more than 65,536 bytes (UTF-8), or when the clipboard could
  not be read. The status line says why and the last grab stays. A refused
  grab from the hotkey also plays a short tone, since the window may be
  behind the game; a refused paste does not.
- **The hotkey can be changed** in the Settings window. It can never be
  `Ctrl+Alt+C`, in any spelling, because that is the game's own item copy.
  Windows lets one program hold a key combination: when another program
  holds the one you chose, the app says so, keeps running and keeps the old
  hotkey.
- **Explore more crafting on Craft of Exile**, a button in the main
  window's header, opens one fixed address,
  `https://beta.craftofexile.com/?game=poe2`, in your default web browser.
  It is one of the two addresses the app opens; the trade search below is
  the other (Privacy).
- **Find a base on trade** (since 0.1.3), a button in the main window's
  header, shows a panel in place of the craft area for starting a craft
  from a bought base. Pick an **item class**, its **base types** (one,
  several or any: below), an optional
  **minimum item level** (1 to 100; a higher level reaches better tiers)
  and up to 8 **modifiers** from the bases' ordinary-pool prefixes and
  suffixes, each "Any tier" or "At least T<n>". Once a modifier has a
  floor, the blank item-level field suggests the level the most demanding
  floor tier needs (since 0.1.4; at least T2 movement speed on boots
  needs 65), the help line says the search uses it, and the search asks
  for that level and up; a level you type replaces it. Each modifier shows its
  **weight**, higher the rarer it is to roll on that base (12.0: about 1
  in 12 modifiers added to that side of the base is this one, at the floor
  or better). Where the chosen base types (or any) have different modifier
  pools, the weight shown is the lowest of theirs, among those that can roll
  that modifier at its floor; the search itself uses its one base type's own
  weights or, for any base type, the lowest among the kinds that can roll
  every pick. The weights come from the spawn weights the odds use (What the
  odds are based on, above): poe2db's, from before 1.0 but on Daggers, and
  Craft of Exile 2's where poe2db has none or shows one the game's patch 1.0.1
  changed, a picked modifier's line naming which with its date (`weight:
  pre-1.0, poe2db fetched 2026-12-24`, `weight: poe2db fetched 2026-12-24` on
  Daggers, `weight: Craft of Exile 2 read 2026-12-24, poe2db shows only its
  placeholder`, since 1.0.1). Where
  any modifier of that side has no real weight (since 1.0.1 every jewel),
  every weight on the side is a stated default of 1.0, tagged "default"
  with its reason (since 1.0.1; before, only that modifier's was).
  **Search for** (since 1.0.1) chooses *A magic base* (the default, the
  search below), *A base to finish this craft* (since 1.0.6, below) or *A
  rare base with a fractured modifier*, the start of a
  Chaos reroll route: the search then asks for a **rare**, fractured,
  uncorrupted item of that base whose one pick is fractured (`The search
  asks for a rare item with +# to maximum Life fractured.`), by the trade
  site's fractured stat id for it, with the pick's floor and item level as
  in the magic search and no Match group. It takes one pick: with more, the
  picks are kept and the search is disabled (`! A fractured search takes
  one modifier: remove <n>.`). A modifier the trade site lists no
  fractured stat for (one, a jewel's `Recover #% of maximum Mana on
  Kill`) is disabled with that reason. The owner checked on 2026-12-18
  that the site's results honour this search (since 1.0.2; 1.0.1 tagged
  the mode as not yet checked). **Match** chooses *Both
  slots* (the default: a prefix and a suffix from your picks, two in all,
  since a magic item holds one of each) or *At least one*; a line says
  what the search will ask for, and why when it is one. **Search on the
  trade site** opens `www.pathofexile.com/trade2` in your default browser,
  searching for a **magic** item of that base, online and not corrupted,
  carrying those modifiers, and the search carries a weighted sum of them
  (each modifier's value times its weight over its top value, the best
  roll it can have at that item level, so a modifier counts for at most
  its weight and a rarer modifier counts for more). The site opens the
  results sorted by price: click the Weighted Sum column to rank them by
  that sum. The link is also shown,
  read-only, to select and copy yourself (one for each base type, folded
  away, when there are several). A modifier with more than one line (a hybrid), or one
  the trade site has no stat for, is listed under *Not searchable on
  trade* with the reason. The panel never buys, whispers, copies to the
  clipboard or touches the game, and the craft goes on underneath: *Back
  to the craft* returns to it as it stands. The selection is kept in
  memory for this run, never saved. **Filled from the craft** (since
  1.0.2): opening the panel while a craft is planning or guiding with a
  target fills it with the item's class, its base type (when the class's
  list has it), and each target the base offers and the site can search,
  at most 8, at its floor in force (`At least T3`); item level, *Search
  for* and *Match* stay as they were (but a craft planned without an item
  sets *Search for* to *A base to finish this craft*, since 1.0.6), and the
  status line says how many
  were filled and what was left out (`Filled from the craft: 3 modifiers
  at their floors.`); a target only an essence or an alloy adds is left
  out, counted as `1 only an essence adds` or `1 only an alloy adds`, and
  listed under *Not searchable on trade*, since the trade site's stat list
  has no id for it (1.0.2; an alloy's since 1.0.7). An edited
  selection survives a close and reopen
  until the craft's class, base, targets or floors change, or the bought
  base takes the place of a planned one. While the
  panel's class is the craft item's, the craft's targets lead the
  modifiers as their own group, **From the craft**, rarest first by the
  start weight at the floor in force (a default weight last, target order
  on a tie), and leave the Prefixes and Suffixes lists; in the fractured
  search its help line says that the list leads with the rarest, and that
  the craft window's fractured-base note names the fracture with the best
  route. The two rank different things (how rare a modifier is, how well a
  route runs from it fractured), so their first entries can differ. How it looks:
  [`ui-design.md`](ui-design.md) § "Find a base on trade".
- **Several base types, or any** (since 1.0.6), in every kind of search.
  Tick up to 10 base types of the class, or **Any base type**. The
  modifiers offered are those any of them can roll, and one that some of
  them cannot says so (`Not on Barbed Bracers`).
  - **Several** give a button each (`Search Sapphire Ring`), and one press
    opens one page: nothing we have read of the site's search shows a link
    that names two base types. A base type that cannot roll every pick
    keeps its button, greyed, beside the modifier it lacks (`Cannot roll
    #% increased Armour.`).
  - **Any base type** gives one search, by the site's category for the
    class. On Gloves, Boots, Helmets and Body Armours, where only some
    kinds of base can roll your picks, the search also asks for at least 1
    of each defence those kinds share. That cannot leave out a hybrid base,
    so where a kind that does not fit still shows, the panel names it to
    skip (`Skip these in the results, which cannot roll every pick: Armour
    and Evasion; Armour and Energy Shield.`). On Jewels, where only some
    fit, there is a button for each that does. Where none fits, the panel
    says why and there is no search.
- **A base to finish this craft** (since 1.0.6), the third choice under
  *Search for*, and the one the panel opens on from a craft planned without
  an item. It looks for a base that already carries one or more of your
  picks, and leaves the rest to you. It asks for buyout and in-person
  listings, and for no corrupted, mirrored, fractured, crafted or
  desecrated item, so that the craft's one crafted and one desecrated
  modifier are still free.
  - **It must carry** says how much: *At least one of them*; *As good as
    the hardest one*, the default; or *Two or more*. The last two also ask
    for a **minimum weighted sum**: what the hardest of your picks is worth
    alone, at its floor. A pick's worth is its value times its weight over
    its top value, as in the magic search, and the hardest is the pick worth
    the most at its floor, which need not be the one with the longest odds.
    No minimum is asked for, and the panel says so, when a pick has no
    number in its line (`Loads an additional bolt` on Crossbows), since how
    the site counts it is not established, or when some of the picks have a
    real weight and others only the default, which cannot be compared.
  - **What the order means.** The results open cheapest first, and every
    one of them is good enough by the rule above. So the first result is
    the cheapest base that is good enough, not the best buy. Click the
    site's Weighted Sum column to rank the same results by how much of the
    work they already carry. The app never reads the results, so it cannot
    name the best buy.
  - **Magic, rare or both** follows from the routes: the helper plans your
    craft from a magic and from a rare base with each of the picks on it in
    turn, and asks for a kind only when every one of those has a route.
    Each start is tried with the pick at its floor, the lowest tier the
    search would list, on a base of item level 82, where every tier can
    roll, or of the level the search asks for when that is higher. The item
    level you planned at does not decide it, because the search asks only
    for a lowest item level and lists every base above it too.
    So magic bases that would do can be left out: the helper does not make a
    magic base rare whose wanted prefix is below the two best tiers it can
    roll, since a new base is then the better buy by its rules, and those
    two tiers are the ones of item level 82. The panel says when that is
    the only reason, and what to ask for instead
    (`Magic bases are left out: the helper does not make a magic base rare
    when its wanted prefix is below its two best tiers. Ask for T2 or better
    on +# to maximum Life to include them.`). It then also tries the lowest
    item level at which a listed base can still take your picks and targets.
    When magic bases would do there, a second note says so (`That is so at
    item level 82. At item level 60 a magic base can start this craft with
    your picks as they are, but the search asks only for a lowest item
    level, so it leaves those out too.`).
    For any other reason the panel says `Magic bases are left out: not every
    one of your picks can start this craft on one.`, or the same of `Rare
    bases`. When neither kind has a route from every pick, it asks for both,
    says that no route was found, and tells you to check the routes after
    you grab the base. When the question cannot be asked, for example
    because the base cannot have one of the craft's targets, it asks for
    both too and says why (`Whether a magic or a rare base has a route could
    not be checked: ...`).
  - **The item level** it suggests covers every target of the craft, also
    those the site cannot search for: the base must still be able to take
    them.
  - **Before you buy**, look at the base's other modifiers, as the panel
    says: the search asks for no free slot, and a low tier of one of your
    picks blocks that modifier and still adds a little to the sum.
  - **What was checked on the site.** On 2026-12-23 the owner opened two
    links of this search, any ring and any gloves with Energy Shield, and
    both looked right: the class, the minimum sum, cheapest first, instant
    buyout listings and Energy Shield on every pair. The site's names for
    the other classes, for a minimum of Armour or Evasion, for "magic or
    rare" and for each item state left out but corrupted were read in its
    public list and not checked one by one
    ([research note](crafting-helper-research.md#trade-stat-ids)). How the
    site's sum and a tier floor each count a modifier of two numbers was
    checked on one of them, Lightning damage to Attacks on rings: both take
    their average. Why the search looks like this:
    [ADR 0007](../adr/0007-crafting-helper-imaginary-base-search.md).
- **The trade league**: the search opens in the league chosen in
  Settings, *Trade* (`Conquerors of Wraeclast` by default since 1.0.1). The
  **League** dropdown offers the four leagues this version shipped with, and the
  **refresh icon** beside it asks GGG's public exchange data which leagues
  traded in a recent full hour and adds those the list lacks (one request,
  only on that click; Privacy). The refreshed list lasts
  until the app closes and is never saved; the league you chose is saved
  and always offered, even when a list lacks it. A saved league in neither
  the shipped list nor this run's refreshed one is kept, never replaced, and
  flagged (since 1.0.1): Settings' Trade note and the trade panel's league
  line say `The saved league is not in the current list and may have
  ended.`
- **A Settings window**, opened from the *Settings* button at the right of
  the main window's header, holds seven sections, *Appearance* (the
  **Theme**: *Exile*, the Quest Tracker's steel and masonry look and the
  default, or *Claude*, the look before it, which every window follows at
  once), *Grab* (the hotkey),
  *Overlay* (where the overlay sits, and whether the app reads the item
  from the screen), *Blocked currencies*, *Trade* (the league), *Cost*
  (*Show average cost*, off by default) and *Updates*, and the line
  "Created by ST4H". While a
  check has found a newer version, the *Settings* button says so in words
  (`Update <version>`, beside a green dot).
- **Blocked currencies**: a saved list of crafting items (currencies,
  omens, bones, fluxes, catalysts, essences, alloys and liquid emotions)
  the helper is never to suggest, picked by name from the whole catalogue.
  A route avoids them: a step whose first choice is blocked falls back to
  an alternative and says so, and a blueprint that cannot do without one
  does not apply. Each craft starts from this list and can change it for
  itself alone.
- **An update check, only when you ask.** *Check now* asks GitHub once
  whether a newer Crafting Helper release is published; with *Automatically
  check for updates* on (off by default), the app also asks at launch and
  then once a day. A check only checks: nothing is downloaded until you
  press the install button.
- **The update installs in the app.** *Install <version> and restart*
  downloads the release's exe (`Crafting.Helper.exe`, the name GitHub
  stores for `Crafting Helper.exe`), checks its signature
  against the key built into the app, puts it in place of the running exe
  and restarts into it, with a progress bar and *Cancel*. The file keeps
  the name it has: a 0.1.x copy, `crafting-helper.exe`, fetches the
  release's legacy `crafting-helper.exe` asset (every release from 0.2.0
  carries it, signed under that name) and stays `crafting-helper.exe`
  after the update; rename it by hand if you like, or download
  `Crafting Helper.exe` afresh. A failed step says
  why in one line, with *Try again*, and leaves the running app untouched;
  a newer release that is not signed says it cannot be installed and offers
  no button. An update never opens a release page or a browser
  ([`docs/app-updates.md`](../app-updates.md)).
- **Reading the item from the screen.** While a craft is guiding, the game
  is the window in front (its title is `Path of Exile 2`) and *Read the
  item from the screen* is on (the default), the app copies the game's
  client area at most twice a second, finds the item tooltips in the copy
  and reads each with Windows' own OCR (en-US), only when its crop
  changed. Hover the item after taking a step, without Alt: the plain
  tooltip is the one the app reads best. A change it reads twice alike, at
  least 0.4 s apart, is the step's result: a hit or a miss advances the
  guide as a grab does, with the screen as its source. Nothing else
  changes the guide: no tooltip, another item, the item unchanged, a read
  it cannot trust (a line it cannot account for, a value that fits two
  tiers, an unclear rarity; it says why and to grab the item), a tooltip
  under the overlay, or a change the guide did not expect (it says to grab
  the item, and does not apply that change again). Since 1.0.4 lines that
  fit more than one modifier are settled, where they can be, by the most
  the step shown can add and remove, which assumes you took that step; and
  an item with a Forgemark or Bloodmark on it, or a step that leaves or
  forges one, always asks for a grab. A grab always works and wins over a read in
  flight; a grab of the item the screen just read is not a second outcome
  ("This is the item the screen read: the grab replaces it, and the craft
  is unchanged."). One line in the guiding card and the overlay says what
  the watch sees and what to do ([`ui-design.md`](ui-design.md) § "The
  screen watch's line"). With the setting off, on a Windows without English
  OCR, or with the game not in front, nothing is read and grabs drive the
  guide.
- **An overlay over the game**, a click-through, always-on-top panel, 480
  by 168 at 1x, that shows the guide's status, the step and its try, the
  instruction, what it uses and its odds, where a hit and a miss
  go, the last outcome with its source, and the screen watch's line. It
  shows while a craft is guiding (in any guide status: crafting, stuck,
  replan or done) **and** the game's window is in front; it hides at once
  when the craft ends, another window comes to the front (the app's own
  windows included) or the game is minimized. It sits inside the game's
  client area, 12 physical pixels from its edges, at the place chosen in
  Settings: `top-center` by default, or top left, top right, bottom left,
  bottom center or bottom right. It never takes focus and every click and
  the cursor pass through it to the game ([`ui-design.md`](ui-design.md)
  § "Overlay").
- **What the craft window is built on**: the modifier data's lookups and
  odds (`ch-data`), the hand-edited blueprints under
  `apps/crafting-helper/blueprints/` and their format
  ([`blueprints.md`](blueprints.md)), and the engine that picks a blueprint
  route for an item and classifies each step as hit, miss or unexpected
  (`ch-engine`), all built into the exe. The rules the engine follows on a
  state-ordered blueprint are written down first, in
  [`crafting-slots-spec.md`](../models/crafting-slots-spec.md), and
  modelled in stdlib Python; the engine is held to that model by tests
  (Working on the app).

## Platforms and prerequisites

- **Windows 10 or 11, 64-bit.**
- **The Microsoft Edge WebView2 runtime.** Windows 11 ships it, and most
  Windows 10 machines have it through Edge. `Crafting Helper.exe` does not
  bundle it; without it the window cannot start.
- **The game in English.** The app's check of the first line,
  `Item Class: `, is English text, and the screen watch reads English.
- **For reading the item from the screen: Windows' English OCR**
  (`Windows.Media.Ocr`, en-US), as for the quest tracker. Without it
  the guiding card and the overlay say so (`Can't read the screen (no English OCR): grab the
  item after each step.`) and the guide takes grabs alone. The game in a
  window or borderless; exclusive fullscreen is not supported.

To build it from this checkout you also need the Rust toolchain for the MSVC
target (`cargo`; built here with cargo 1.98.1), the Visual Studio C++ build
tools, and Node.js with npm. Every crate and npm package is pinned exactly,
to the quest tracker's versions; build with `--locked` and `npm ci`.

## Command reference

### `Crafting Helper.exe`

Takes no arguments. A 0.1.x copy updated in place keeps its old name,
`crafting-helper.exe`, and behaves the same.

| Environment variable | Effect |
|---|---|
| `CRAFTING_HELPER_DIR` | The folder for `settings.json` and `diag.log`. Unset or empty: `%LOCALAPPDATA%\ExilePact2\crafting-helper\`. A folder inside a git checkout is refused: the app then runs without saving, and the status line says why. |

- `settings.json`: `schema` (1), `hotkey` (default `Ctrl+Alt+X`),
  `check_updates` (*Automatically check for updates*; any value but `true`,
  or none, loads it off), `blocked_currencies` (a list of catalogue
  ids), `overlay_position` (where the overlay sits: `top-left`,
  `top-center`, `top-right`, `bottom-left`, `bottom-center` or
  `bottom-right`; any other value, or none, loads the default,
  `top-center`), `screen_watch` (*Read the item from the screen*; any
  value but `false`, or none, loads it on), `show_cost` (*Show average
  cost*: the price request at each start; any value but `true`, or none,
  loads it off) and `trade_league` (the league
  the trade search opens in, as the trade site writes it: 1 to 64
  characters once trimmed, with no control character; anything else, or
  none, loads the default, `Conquerors of Wraeclast`) and `theme` (the Settings
  window's *Theme*, `"exile"` or `"claude"`; any other value, or none,
  loads Exile; [`ui-design.md`](ui-design.md) § "Theme"). A craft's own changes to the
  blocked list, the trade panel's selection and a refreshed league list
  are never saved. Written a
  moment after each change, through a temporary file renamed over the old
  one, and when the app quits. A saved hotkey of `Ctrl+Alt+C` is replaced by
  the default at launch, and the status line says so. A saved list of
  blocked currencies keeps its valid ids and drops the rest (see the
  Settings window below for what is valid), and the status line says how
  many were dropped.
- `diag.log`: one line per event, with the UTC time. Every line the app
  writes:
  - `settings: <n>` at launch, for each note about the store or the saved
    settings that the status line also shows: the folder refused, the
    settings unreadable, the saved hotkey replaced, saved ids dropped, or
    the shipped blueprints not loading (then no craft can be planned).
  - `start: crafting-helper <version>; store <folder>` (`store none` when
    the folder was refused).
  - `hotkey <hk> registered` or `hotkey <hk> could not be registered:
    <error>`, at launch and when the hotkey is changed; `hotkey <hk>
    refused: it is the game's item copy` for `Ctrl+Alt+C`.
  - `grab from the shortcut: N lines`, `grab from a paste: N lines` or
    `grab refused: <reason>` (for example `the clipboard holds no text`,
    `the paste is empty`, `the clipboard holds N bytes of text, over
    65536`, `the clipboard could not be read (<error>)`). **The grabbed
    text is never written**, to the log or anywhere else.
  - After a refused grab from the hotkey, `refusal beep: <sound> ok` or
    `refusal beep: <sound> failed (<error>)` for each sound tried, or
    `refusal beep: none on this platform` where the app has no beep
    (outside Windows).
  - `overlay: click-through` at launch, or `error: overlay window: <e>`
    (`click-through: <e>`, `place: <e>`, `handle: <e>`, `not created`)
    when the overlay could not be made click-through, placed, shown or
    hidden. Each time it changes: `overlay: shown`, `overlay: hidden (not
    guiding)` or `overlay: hidden (game not in front)`, and `overlay:
    placed <position>` when the game's client area, the setting or the
    overlay's size moved it; `error: overlay: its size is unknown: <e>`
    once, when the overlay's size could not be read (it is shown where it
    is).
  - The craft window's commands, one line each: `craft: <n> targets` (`1 target`),
    `craft: <n> blocked for this craft`, `craft: route <blueprint id>`,
    `craft: accepted <blueprint id>`, `craft: ended`, or `craft: refused:
    <reason>` for one the app did not take. Since 1.0.6 `plan_base` writes
    `craft: a class chosen to plan a base of` when only a class was picked,
    and `craft: a base planned` for a base, with the count of targets it
    could not keep (`craft: a base planned, 2 targets dropped`); neither
    names the class or the base. While guiding, each grab that
    is a step's result adds `craft: hit at <step id>`, `craft: miss at
    <step id>` or `craft: unexpected at <step id>`, and a grab of the item
    the screen just read `craft: grab matches the screen`. Each change read
    from the screen adds `craft: hit at <step id> (from the screen)` or
    `craft: miss at <step id> (from the screen)`, or `watch: unexpected
    change at <step id> not applied`. Since 1.0.4 an outcome that raised
    the offer to mark a missed modifier adds `craft: mark offered:
    <currency id>`; since 1.0.5 the last-resort offer adds `craft: last
    resort offered: <currency id>`, and taking an offer `craft: marks on` or
    `craft: last resort on`. `craft: mark offer refused: <reason>` is written
    when the engine refused to say whether there is an offer and, since
    1.0.5, when a last resort is next but is not offered, which is no fault:
    its route does not finish from the item, or finishes but, planned afresh,
    begins with another step. The reason says which. Only counts, ids
    (blueprints, steps, modifiers, currencies) and reasons: no item text, but
    for a modifier a reason names.
  - The screen watch's lines, each written when what it says changes,
    never per read. None holds OCR text, a window title or a pixel:
    - `watch: on (OCR en-US)` or `watch: refused: no English OCR`, at the
      first read;
    - `watch: idle (<reason>)`: `not guiding`, `guide not active` (stuck,
      replan or done), `screen watch off`, `game not in front` or
      `minimized`; `watch: idle (not guiding)` is also written once at
      start, before any craft, when the app has a screen backend (on
      Windows);
    - `watch: game window <w>x<h>`, the game's client area in physical
      pixels, when the game comes to the front or its size changes;
    - `watch: tooltip <state>`: `none`, `unchanged`, `another item`,
      `unreadable`, `covered by the overlay` or `changed`;
    - `watch: black: 10 copies in a row`, when the copy of the window
      comes back black;
    - `watch: minute: <n> copies, <n> tooltips, <n> OCR reads, busy <n>
      ms`, once a minute while guiding (a failed OCR call is not an OCR
      read: it is the `error: watch:` line below);
    - `error: watch: <call> failed: <system error>`, once until that call
      succeeds; `error: the watch thread did not start: <e>`; and `error:
      watch: did not end within <n> ms` when the app quits during a slow
      read.
  - `overlay position: <position>`, `screen watch: on` or `screen watch:
    off`, and `theme: exile` or `theme: claude` when the Settings window
    changes them.
  - `opened Craft of Exile` after the button, or `error: opening Craft of
    Exile: <e>` when the browser could not be asked to open it.
  - The trade panel's and the league list's `trade:` lines, counts and
    reasons only, never a league, a base, a modifier or the link:
    - `trade: opened, <n> modifiers, at least <k>` (`1 modifier`) after
      *Search on the trade site*, or since 1.0.6 one base type's button,
      opened the search, followed where it is so by `, a base to finish a
      craft`, `, any base` and `, one of <b> base types`; `trade: open failed:
      <error>` when the browser could not be asked to open it (the link in
      the error replaced by `the trade search`), and `trade: refused:
      <reason>` for a selection the app did not take or a search it could
      not open (no class, base type or pick, more than 10 base types, a
      base type that lacks a pick, no base type that takes the picks, a
      link over 2,000 characters);
    - `trade: leagues refreshed, <n> leagues, <a> added, <s> skipped`
      (`1 league`) when a refresh's answer was taken, and `trade: league
      refresh refused: <reason>` when it was not (the request failed, the
      exchange data answered another status than 200, the answer was over
      16 MiB, not GGG's exchange data, named over 50 leagues, or named no
      public league, or this computer's clock reads a time before the
      first hour the helper asks for).
  - The price request's `prices:` lines, counts and reasons only, never a
    league: `prices: asking for one hour` when a start with *Show average
    cost* on sends it, then `prices: read, <k> items priced, <t> of <m>
    markets traded`, `prices: none: <reason>` (the request failed, the
    answer's status was not 200, the answer was not GGG's exchange data,
    or `the league had no trades in that hour`), or instead of all of
    these `prices: not asked: <reason>` when the clock reads a time before
    the first hour the helper asks for; `cost: on` or `cost: off` when the
    setting changes.
  - `blocked currencies: N ids` when the list changes; `settings refused:
    <reason>` when the Settings window sends a change the app does not
    take; `error: settings window: <reason>` when that window could not be
    opened; `error: settings could not be saved: <e>`.
  - `updates: ...` lines, the same as the waystone roller's (its guide's
    Command reference): the setting turned on or off, each check's start
    and outcome, each install step, failure, cancel or refusal, the restart,
    and at every start one `updates: cleanup: ...` line
    (`removed Crafting Helper.exe.old` when an install left one, the
    running exe's name with `.old`). No line
    holds a URL or anything of GitHub's answer.
  - `stop` when the app quits.

  Rotated at 1 MB into `diag.log.1`.

**The main window**, titled "Crafting Helper", 960 by 680 at 1x by default
and usable from 600 by 480. Its header holds the title, the *Explore more
crafting on Craft of Exile* button, the *Find a base on trade* button and
the *Settings* button; under it, the craft area (or the trade panel in its
place), in two columns from 880 px wide and one below; last, the status
line. With nothing grabbed, the craft area says how to grab (`Ctrl+Alt+C`
in the game, then the current hotkey or `Ctrl+V` here) and offers *Plan
without an item* under it. The status line is
the app's last message: `Grabbed an item: N lines.` (with how many targets
the new item dropped, when it cannot roll them), `Planning without an item:
<base>, item level <n>.` (with the same count), `Not grabbed: <reason>.`,
the warning for a text that does not look like an item, what a craft
command did or why it was refused (`Targets not changed: <reason>.` and the
like, with nothing changed), a step's outcome while guiding (ending
`Read from the screen.` when the screen watch read it), an unexpected
change read from the screen that was not applied, why a grab
while guiding is not a step's result (the same item again, the item the
screen just read, or not an item a blueprint plans for; the craft is
unchanged), or a problem with the hotkey,
the saved settings or opening Craft of Exile. Each target refers to a
modifier this base can roll at its item level, with no floor ("As high as
possible", the best tier) or a tier the item level reaches; a list with
anything else is refused whole. The window's parts and their words are
[`ui-design.md`](ui-design.md) § "Craft window".

**The Settings window**, titled "Crafting Helper Settings", opens from the
main window's *Settings* button (shown and focused when it is already
open). It is decorated, dark and not resizable, 440 by 720 at 1x, centred;
closing the main window quits the app with it. From the top:

- **Grab**: the current hotkey, a field to type a new one (`Ctrl+Alt+G`,
  for example) with *Set*, and what the app said about the last change:
  `The hotkey is now <hk>.`, `<hk> is the game's own item copy, so it
  cannot be the hotkey. The hotkey is still <old>.`, `Hotkey <hk> is taken
  by another program. The hotkey is still <old>.` and the like.
- **Overlay**: *Position*, a list of the six places ("Top left", "Top
  center", "Top right", "Bottom left", "Bottom center", "Bottom right";
  "Top center" by default), with the help line "Where the step panel sits
  in the game's window while a craft is guided."; and *Read the item from
  the screen*, a switch, on by default, with the help line "After each
  step, hover the item in the game and the helper reads it. Copies of the
  screen stay in memory; nothing is saved or sent. Off: grab the item
  after each step." Each saves itself, and the overlay is placed again
  when its position changes. With this section the page is taller than the
  window and scrolls as a whole.
- **Blocked currencies**: the count, then the catalogue as checkboxes by
  name, grouped by kind (Currency, Omens, Bones, Fluxes, Catalysts,
  Essences, Alloys, Liquid emotions), with a *Filter currencies* field and a
  *Blocked only* checkbox; there is no field to type an id. Each change
  sends the whole list of ids; the app trims each id, drops empty ones and
  repeats, and saves the list it kept. The catalogue is the list's limit:
  every id must be one of its ids (about 220), so the list can hold the
  whole catalogue and never more. An id outside the catalogue, an id over
  64 characters, or anything but a list of text is refused whole, with
  nothing changed. A saved id the catalogue no longer holds is dropped at
  launch and counted in the status line. The craft window's *Blocked for
  this craft* uses the same picker over the craft's own list.
- **Trade** (since 0.1.3): *League*, a dropdown of the leagues offered,
  the saved one selected, with the refresh icon beside it ("Refresh the
  league list from GGG's exchange data"), and the help line "The league
  the trade search opens in, and the one prices are for. The refresh
  button asks GGG's public exchange data (web.poecdn.com) which leagues
  traded in a recent full hour, and adds them to the list; it reads league
  names, never prices. Nothing is sent until you click it, and the new
  list lasts until the app closes."
  It asks for the same hour the price request would. Before a
  refresh the dropdown offers the four leagues this version shipped with
  (Conquerors of Wraeclast, HC Conquerors of Wraeclast, Standard,
  Hardcore); after one, those four, then each league the hour's markets
  name that the list lacks, in the answer's order, leaving out a private
  league (`<name> (PL<digits>)`), `Early Access` and `HC Early Access`,
  and a name the app would not take. A refresh adds and never removes: a
  league with no market in that hour stays. The saved league is always
  offered, last when the list lacks it. While a refresh runs the icon is
  disabled and the note reads "Refreshing the league list…"; then
  `Refreshed: <n> leagues, <a> of them added from GGG's exchange data.`
  (`…from GGG's exchange data, none of them new.` when it added none), or
  `! Not refreshed: <reason>. The list and your league are unchanged.` A
  second click while one runs sends nothing. While the saved league is in neither
  list, the note says, after any of these, `The saved league is not in the
  current list and may have ended.` (since 1.0.1).
- **Cost**: one switch, *Show average cost*, off by default, with the help
  line "Off: the helper sends no price request and shows no cost. On: each
  time the helper opens, it asks GGG's public exchange data
  (web.poecdn.com) once for a recent full hour, and shows the average cost
  at your trade league's prices in that hour beside each step and the
  craft." Turned on, the line under it
  says "Prices are asked for the next time the helper opens."; a failed
  price request is said beside the costs, not here. Chance has no switch:
  it is always shown.
- **Updates**, the waystone roller's section: *Automatically check for
  updates* (off), with the helper text "Asks GitHub once a day whether a
  newer version is out. Downloads nothing: an update is installed only when
  you press its button. Off: Crafting Helper never connects unless you ask
  it to."; what the last check said (`Not checked yet.`, `Checking for
  updates…`, `You have the latest version (<running>).`, `Crafting Helper
  <new> is available. You have <running>.`, `No Crafting Helper release is
  published yet.` or `Could not check for updates: <reason>.`); the
  install's line and its one button (*Install <new> and restart*, the
  download with its bar and *Cancel*, *Try again* after a failure, or none
  for an unsigned release); **Check now**, disabled while a check or an
  install runs; and the running version. The reasons are the quest
  tracker's (its guide's Command reference). With the check on, it runs at
  launch, again when it is turned on, and then a day after the last check
  started, or an hour after an automatic check failed.
- "Created by ST4H" at the bottom.

The main window's commands are `get_view`, `grab_text` (the paste's text),
`open_settings`, and the craft window's `plan_base` (since 1.0.6: a class, a
base type or none, and an item level or none; with a base type a white item
of it at that level, 82 with none, becomes the planning item, the targets
that still fit are kept and the base price is cleared; with none only the
picker's class and level change; an unknown class or base type, a level
outside 1 to 100 or a craft in progress refuses it whole, and nothing of it
is saved), `set_targets` (the whole list of
targets, each a modifier id and a floor or none), `set_craft_blocked` (the
craft's whole blocked list, catalogue ids only; never saved),
`set_base_price` (what the planning item's base cost, a number of Exalted
Orbs from 0 up, or none to clear it; kept in memory for the craft until
the next grab or planned base, never saved, and refused with *Show average
cost* off),
`choose_route` (a blueprint id the preview offers; the fracture offer's
*Preview Route <n>* sends it too), `accept_craft` (refused on a planned
base, which nobody holds), since 1.0.2
`switch_route` (a blueprint id the better-route proposal shows: that route
starts on the item as it is now, the history cleared; refused, with the
craft and the proposal unchanged and the status line saying why, when no
proposal is shown, it does not offer that route, or the engine refuses
to start it; since 1.0.4, while the offer to mark a missed modifier is
shown, and since 1.0.5 the last-resort offer, the guide's own blueprint id
accepts it: the craft's marks switch, or its last-resort switch, goes on and
the route is planned again from the item, the history cleared)
and `keep_route` (no argument: dismisses the proposal and the offer to
mark, the route kept),
`end_craft` and `open_craft_of_exile`, which takes no argument: the
address is the app's own; and the trade panel's `set_trade_search` (the
panel's whole selection: whether it is open, the class, the base types, at
most 10, or `any_base`, the minimum item level, the picks, each a modifier
id and a floor or none, *Both slots*, and since 1.0.6 `search_for`, one of
`magic`, `fractured` and `craft_start` (`fractured` was a switch of its own
from 1.0.1), and `strength`, one of `at_least_one`, `as_good_as_hardest` and
`two_or_more`; no field names an address),
`open_trade_search`, which takes no argument: the app builds the link from
its own state, and refuses when there is one for each of several base types;
and since 1.0.6 `open_trade_base`, which takes a base type's name: the app
looks it up among the links it built itself and opens nothing for any other
value. Each craft and trade command answers with the view. Both
windows may send `get_catalogue`, which answers the catalogue grouped by
kind, each entry's id and English name. The main window is sent `ch:view`,
which carries the craft part (its mode and what the mode shows), the
hotkey, the last grab, the status line, the overlay's state (whether it
shows, its position and, while guiding, the step it shows) and
`update_available`; while guiding, the craft part carries the screen
watch's line. The Settings window's commands are `get_app_settings`,
`set_hotkey`,
`update_settings` (an object of `check_updates`, `blocked_currencies`,
`overlay_position`, `screen_watch`, `trade_league`, `theme` and, since
1.0.1, `show_cost`, any of them, and nothing else; a position the app does
not know, a league name it would not load, or a theme other than `"exile"`
or `"claude"`, is refused whole), `refresh_trade_leagues` (no argument;
the only way the league request is sent), `check_for_updates`, `install_update`
(the only way an install starts) and `cancel_update`; it is sent
`ch:app-settings`. The overlay listens to `ch:view` and sends nothing but
`get_view`. The windows load their pages while the app still sets itself
up, so a page's first `get_view`, `get_app_settings` or `get_catalogue`
can be refused with Tauri's "state not managed"; the page asks again every
150 ms, for up to 10 seconds, and passes any other refusal on at once.
The newest release is the highest published, non-prerelease
release tagged `crafting-helper-v<major>.<minor>.<patch>`.

### npm scripts

Run from `apps/crafting-helper/` (or with `npm --prefix apps/crafting-helper`).

| Script | What it does |
|---|---|
| `npm run dev` | The pages alone in a browser at `http://127.0.0.1:1422/`, over the view fixtures (`?state=empty`, `?state=craft-planning`, `settings.html?state=overlay-settings`, `overlay.html?state=overlay-active`; [`ui-design.md`](ui-design.md) § "Browser preview"). |
| `npm run build` | Type-checks the pages and writes `dist/`, which the executable embeds. Needed before any `cargo` build of the `crafting-helper` package. |
| `npm test` | The pages' tests, in jsdom. |
| `npm run start` | The app under `tauri dev`. |
| `npm run release` | `tauri build --no-bundle`: `target/release/Crafting Helper.exe` (Cargo builds `crafting-helper.exe`; Tauri names the result from `mainBinaryName`). |
| `npm run corner-safety` | Renders the main, Settings and overlay previews in the installed Edge (headless, through `playwright-core`) across sizes, scales, text sizes, scroll positions and both themes, and fails when content paints over the Exile frame's art, the frame is not flush with the window, or text falls under the readability floors (12 px, contrast 4.5:1). `--self-check` runs its controls alone (synthetic pages, no app); `--legacy-base <tag>` compares the Claude theme with that tag's tree pixel for pixel; `--screenshots <dir>` also writes the review images (`docs/crafting-helper/design/frames/`). The options are in the script's header; [`ui-design.md`](ui-design.md) § "Theme". |

Three page measurements have no npm name and run with `node` from the
repository's root, each in the installed Edge, headless: `scroll-height.mjs`
and `radio-focus.mjs` (§ "Working on the app"), and, since 1.0.2,
`node apps/crafting-helper/scripts/cost-line.mjs`, which checks that every
view fixture's cost total, and a stress total written into its place (`at
least 1,250,000 Divine, 12,500 Chaos, 1,250 Exalted`), lays out as one line
of its own inside its pane, the label and the basis on lines of their own,
in both themes at 960 × 680, 880 × 680 and 600 × 480. `--self-check` runs
its positive control alone; `--total=<selector>` measures another element as the total. It
exits 1 on a failure and 2 when Edge or the page cannot start.

The data extractor, `py -3 -m tools.crafting_helper.poe2db`, is described in
the research note:
[`crafting-helper-research.md#data-extractor`](crafting-helper-research.md#data-extractor).

The weight import (since 1.0.1), developer-only and offline, writes and
checks `apps/crafting-helper/data/weight-overrides.json`, the weights from
another source for tiers poe2db shows only its placeholder for, and since
1.0.7 for tiers whose weight a game patch changed and poe2db did not:

| Command | What it does |
|---|---|
| `py -3 -m tools.crafting_helper.weight_overrides import <research file>... [--data DIR]` | Writes the file from research files (Craft of Exile 2's weights, read by hand into JSON kept outside the checkout) and the shipped class data, sorted, the same bytes on a second run. A row enters only where the class file's ordinary pool holds that tier at poe2db's placeholder 1, or, since 1.0.7, with a `patch` that the reviewed table `PATCHES` in the tool backs: the table's percentage of poe2db's real weight must be exactly the row's weight; a row with no usable value is left out and counted; a row that does not fit the data stops the import, every misfit printed and nothing written. Never copies a modifier's text. |
| `py -3 -m tools.crafting_helper.weight_overrides check [--data DIR]` | Reads only the shipped file and class data, holds every row to the import's rules (the `estimate` flag worked out again), `patches` to the reviewed table, and the file to the bytes `import` writes; prints each problem and exits 1 on any. |

The rules, the rows' keys and what backs the values: the research note's
[Data files](crafting-helper-research.md#data-files) and
[ADR 0002](../adr/0002-crafting-helper-weight-sources.md).

The weight comparison (since 1.0.2), developer-only and offline: it makes
no network request and imports no network module. It compares poe2db's
spawn weights with Craft of Exile 2's tier by tier, writes the tracked
report [`weight-comparison.md`](weight-comparison.md), and holds the
shipped weights to it:

| Command | What it does |
|---|---|
| `py -3 -m tools.crafting_helper.coe2_weights compare [--cache DIR] [--data DIR] [--report FILE] [--research-out FILE]` | Matches every ordinary tier of every pool of the data folder, jewels included, to the site's (class, side, affix name, required level; the value ranges decide between several) and sorts it: `equal`, `differ` (both real and different: a discrepancy, poe2db's weight stays), `patched` (since 1.0.7: both real and different, and a reviewed patch note backs the site's number exactly, which is then taken), `poe2db-only`, `coe2-only` (poe2db shows its placeholder: the site's weight is taken), `neither`, `unmatched` or `ambiguous`. Desecrated tiers are counted, not compared. Writes the report (ids, class names and numbers only, never a modifier's text) and, outside the checkout, a research file in `weight_overrides import`'s format holding the `coe2-only` and `patched` rows; writes neither the data folder nor `weight-overrides.json`, but its `pending` flags say whether either should change. |
| `py -3 -m tools.crafting_helper.coe2_weights check [--data DIR] [--report FILE]` | Recomputes from the shipped data and `weight-overrides.json` the report's three digests and the counts they rest on, holds both `pending` flags to false, and exits 1 naming each difference: "the shipped weights came from the report" as a command. |

**The one-time snapshot of Craft of Exile 2** is taken by hand, never by a
tool or the app: four `curl` requests, at least 3 seconds apart, HTTP 200
only, with a User-Agent naming this repository (robots.txt, the poe2 page
to read the data patch from its two `json/poe2/<patch>/` script paths,
then `data.json` and `localization/english.json` of that patch), saved
into the snapshot folder `%LOCALAPPDATA%\ExilePact2\crafting-helper\coe2-cache\`
(the `coe2-cache` folder, refused inside a git checkout) with a
hand-written `index.json` (`patch`, and per request its `name`, `url`,
`fetched` and `status`). The exact lines are the report's
§ "How to rerun". The 2026-12-24 snapshot is data patch 1.0.1.1, in a folder
of its own, `coe2-cache-1.0.1.1`, so its commands take `--cache`: 5,817 tiers
agree, 33 differ (all on Daggers), 41 are backed by a patch note, and those 41
with the 1,330 tiers only Craft of Exile 2 weighs are exactly the shipped
`weight-overrides.json` rows.

The price tools (since 1.0.1), developer-only; the app uses none of them at
run time:

| Command | What it does |
|---|---|
| `py -3 -m tools.crafting_helper.price_ids fetch [--cache DIR] [--lists-cache DIR] [--delay S]` | Asks poe2db.tw for the item page of every catalogue item its cache lacks (robots.txt first, one request at a time, at least 3 seconds apart, poe2db's User-Agent), into its own cache, `%LOCALAPPDATA%\ExilePact2\crafting-helper\price-ids-cache\` by default, refused inside a git checkout. It reads poe2db's five list pages from `poe2db.py`'s page cache and never writes there. A second run asks only for what is missing. |
| `py -3 -m tools.crafting_helper.price_ids extract [--market FILE] [--out FILE]` | Offline: writes `apps/crafting-helper/data/price-ids.json`, one row per catalogue item with the base item id the exchange data names it by (the page's own `Type` row), the page's URL and the day it was read, or no id and the reason. Two items with one id stop it with nothing written. `--market` takes a local copy of one hour's answer, kept outside the checkout, and marks each id as seen trading in that hour or not; without it (since 1.0.7) a row whose id did not change keeps what the replaced file says, and a new row says nothing. |
| `py -3 -m tools.crafting_helper.price_ids check [--data FILE]` | Holds the shipped file to its rules and to the catalogue (the same ids in the same order, an id for each of the Exalted, Chaos and Divine Orb); prints each problem and exits 1 on any. |
| `py -3 -m tools.crafting_helper.price_feed probe <id> [--save DIR]` | One GET for one hour of the exchange data, `<id>` the unix time the hour starts at, refused unsent for an hour that has not been over for an hour (`SETTLE_SECONDS`, the same margin as the app's). Prints the status, the caching headers, the size and one word, `replaced`, `sticky` or `not-established`. It exists for the measurement in [`price-feed-research.md`](price-feed-research.md); an answer is kept only with `--save`, outside every checkout. |
| `py -3 -m tools.crafting_helper.cost_model check` / `show` | The cost model, stdlib only and built from [`docs/models/crafting-cost-spec.md`](../models/crafting-cost-spec.md) alone: `check` prices and costs every case of `ch-engine`'s `tests/items/cost/price-cases.json` and `cost-cases.json`, carries every case of `carry-cases.json` beside them (since 1.0.5), and names each difference (`ch-engine`'s `tests/cost.rs` and `ch-app`'s `tests/prices.rs` hold the app to the same files); `show` prints what it computes, for writing a new case. `--price`, `--cost`, `--carry` and `--chance` name another file for each. It sends nothing. |

**Refreshing the price ids when the catalogue gains an item.** A new
catalogue entry (`ch-blueprint`'s `catalogue.rs`, then
`fixtures/catalogue.json` with `CH_FIXTURES=1`) needs its row in
`price-ids.json`, or `ch-app`'s `every_catalogue_item_has_a_price_id_row`
and `price_ids check` fail. Run `price_ids fetch` (it asks only for the new
pages), then `price_ids extract` and `price_ids check`, and read the new
rows: an item poe2db links to no page, or whose page has no `Type` row,
gets a row with no id and its reason and is shown without a price. Never
write a row by hand.

## Privacy

- **The clipboard is read only when you grab.** A press of the app's hotkey
  reads the clipboard's text once (if another program holds the clipboard,
  the app tries again for about 100 ms, then refuses). A `Ctrl+V` in the
  app's window hands the page the text of that paste, which it sends to the
  app; nothing else reads the clipboard for it. The app **never watches the
  clipboard**: no read at launch, on a timer, on focus or from any other
  command, no clipboard listener and no change counter. It never writes to
  the clipboard.
- **No keyboard hook.** The hotkey is a registered system hotkey (Windows'
  `RegisterHotKey`, through Tauri's global-shortcut plugin): Windows tells
  the app when that one combination is pressed, and the app sees no other
  key. It does not poll the keyboard's state either.
- **The game's window is copied only while a craft is guiding, the game
  is in front and *Read the item from the screen* is on.** While a craft is
  guiding, the app asks Windows which window is in front, four times a
  second, and compares that window's title with `Path of Exile 2` where it
  reads it: the title of any other window is dropped at once, never kept,
  logged or passed on. Only when it is the game, the guide is active and
  the setting is on does it copy the game's client area (a GDI copy, at
  most twice a second), and read the tooltips in it with Windows' own OCR,
  on this machine. The copies, the tooltip crops and the OCR text are
  kept in memory while a read is processed (the last read's crops and
  lines, to skip an unchanged one), never written to a file and never
  logged: `diag.log` gets only states, counts, ids and reasons. Nothing of
  them is sent anywhere. With no craft guiding, the app looks at no window
  at all. It reads no window but the game's, and never the cursor's
  position.
- **It sends the game nothing.** No key, no mouse input or movement, no
  click, no typed text, no window message, no focus or activation change,
  no simulated Alt, no other process opened (but the web browser Windows
  starts when you press the Craft of Exile or trade search button,
  below), no game memory
  read and none of the game's files. Hovering the item is yours to do
  (without Alt: the plain tooltip reads best). The overlay never takes
  focus and lets every click and the cursor through.
- **What it keeps of a grab**: the text, in memory, until the next grab or
  until the app quits, and the craft built on it, or on a base planned
  without an item (the item, the targets,
  the craft's blocked changes, the guide and its history, and the item the
  screen last read, as modifiers, not text), in memory until the app
  quits. None of it is saved, and none of the text is logged; `diag.log`
  gets only the line count or the reason a grab was refused, and the
  craft's counts, ids, refusal reasons and outcome words.
- **Its other effects outside its windows** are the overlay over the game
  while a craft is guided, the refusal tone, the
  update check's requests to GitHub, one hour of GGG's public exchange data
  at each start with *Show average cost* on (off by default) and when you
  click the league refresh icon, opening Craft of Exile or the trade search in
  the default browser when you press its button and, when you press the
  install button, replacing its own exe.
- **Two web addresses, each opened only when you press a button.** *Explore more
  crafting on Craft of Exile* asks Windows to open
  `https://beta.craftofexile.com/?game=poe2` in your default browser, and
  *Search on the trade site* (the trade panel), or since 1.0.6 the button of
  one of several base types, asks it to open
  `https://www.pathofexile.com/trade2/search/poe2/` followed by the
  league and `?q=` and the search, both percent-encoded (the search for a
  base to finish a craft leaves the search's `:` and `,` as they are, so
  that more picks fit), so the league cannot leave its place in the address;
  nothing else. Both prefixes are
  fixed in the app (`ch-app`'s `CRAFT_OF_EXILE_URL` and
  `TRADE_SEARCH_URL`), no command takes an address (the trade search's
  command, `open_trade_search`, takes no argument: its link is built from
  the app's own state; `open_trade_base` takes a base type's name, looked up
  among the links the app built, and any other value opens nothing), and
  the pages hold none and
  cannot open one themselves (no link, no `window.open`; the opener
  plugin's own commands are granted to no window). The app itself sends
  nothing for either; the page loads in your browser, which connects to
  the site as for any page you open (neither site is part of this
  project). Nothing of your item or craft goes with either but what the
  trade panel shows. **The
  trade search's link carries** the base type, or the class for *Any base
  type* (and, on armour where only some kinds of base can roll the picks, a
  minimum of 1 of each defence those kinds share), the minimum item level,
  typed or suggested, the league and the trade site's ids of the modifiers you
  picked, with a minimum value where you chose a tier floor and each
  one's weight (for *A rare base with a fractured modifier*, since 1.0.1:
  the one pick's fractured stat id with its floor, and the rarity and
  fractured filters, no weight; for *A base to finish this craft*, since
  1.0.6: also the minimum sum, the rarity the routes allow and the item
  states left out); the site sees them, with
  your browser's own cookies and session there, as for any search you
  make. The app sends the trade site no search itself (it never asks the
  site for a search id: the link is built on this machine) and writes
  nothing to the clipboard: the link is shown for you to select and copy.
  The guard pins each of these (`tests.test_crafting_helper_guard`).
- **Network: only the update check, the install, the league list and the
  prices, only when you ask.** With *Automatically check for updates* off
  (the default), *Show average cost* off (the default), no *Check now*
  pressed and the league refresh icon not clicked, the app sends and
  receives nothing (the Craft of Exile page
  and the trade search are your browser's connections, not the app's). A
  check is one `GET
  https://api.github.com/repos/S-Borkowski/ExilePact2/releases?per_page=30`,
  port 443 only, from Rust through Windows' own WinHTTP, with three
  headers: `Accept: application/vnd.github+json`, `X-GitHub-Api-Version:
  2022-11-28` and `User-Agent: ExilePact2-crafting-helper` (no version, no
  machine detail). The answer is read up to 2 MiB within 20 s, used only to
  find the newest release, and never stored or logged.
- **An install** (the button only) makes two downloads, the signature, then
  the exe: `GET
  https://github.com/S-Borkowski/ExilePact2/releases/download/crafting-helper-v<version>/Crafting.Helper.exe.minisig`
  and the same path ending `Crafting.Helper.exe` (a 0.1.x copy asks for
  `crafting-helper.exe.minisig` and `crafting-helper.exe`, which every
  release from 0.2.0 also carries), each with two headers,
  `Accept: application/octet-stream` and the same `User-Agent`. GitHub
  answers each with a redirect to a signed address on
  `release-assets.githubusercontent.com`; the app follows that one redirect,
  only over HTTPS on port 443 and only to that host or
  `objects.githubusercontent.com`, with the same two headers, and never logs
  or keeps the address. Each download stops at the size the release lists
  (at most 64 MiB for the exe, 4 KiB for the signature), after 30 s without
  a byte, or after 15 minutes in all.
- **One hour of GGG's public exchange data**: one `GET
  https://web.poecdn.com/api/currency-exchange/poe2/<hour>`, where
  `<hour>` is the unix time the hour starts at and the only thing the
  request carries that changes, port 443 only, from Rust through the same
  shared `ep-net` and WinHTTP, with `Accept: application/json`, the same
  `User-Agent` and the `Accept-Encoding: gzip` WinHTTP adds, and nothing
  of your settings, league, item or searches (the answer holds every
  league, and the app reads yours from it on this machine). The hour is
  the latest one that ended at least an hour before, by this computer's
  UTC clock (the hour before the last ended one); a clock that reads a
  time before 2026-12-13 18:00 UTC sends nothing, and `ep-net` refuses an
  hour that has not been over for an hour. The answer is read up to
  16 MiB (decompressed) within 20 s (the release list's timeouts), no
  redirect is followed, and the answer is never saved or logged. It is
  sent in two cases only:
  - **The prices**, only with *Show average cost* on (Settings; off by
    default and off unless saved as on): once each time the app starts,
    on a thread of its own. Never on a timer, after a failure, on a league
    change or when you turn the setting on (the next start asks). The
    prices are read for the league chosen in Settings and kept in memory
    for this run; a failed or refused answer, a 429 included, is shown as
    the reason there are no prices and is never retried.
  - **The league list** (since 0.1.3; from GGG's exchange data since
    1.0.1, the trade site's list before), only when you click the refresh icon beside *League* in
    Settings, *Trade* (the `refresh_trade_leagues` command, which takes no
    argument): the league names the hour's markets carry, never prices,
    in memory for this run. Never at start, on a timer, on opening
    Settings or the trade panel, after an update check or on a settings
    change; a click while one runs sends nothing. The next start offers
    the shipped list again. With *Show average cost* off, this click is
    the only thing that contacts the exchange data.
- For every request: no cookie and no credential is sent, the proxy is the
  system's, and TLS and its certificate checks are Windows'. GitHub, or
  for the prices and the league list GGG's `web.poecdn.com`, sees your IP
  address and those headers (and, for the latter, the hour); nothing else
  leaves. The app's code
  outside the shared `ep-net` crate has no network code
  (`tests.test_crafting_helper_guard`). (WebView2, Microsoft's runtime that
  draws the windows, may connect on its own, as for the quest tracker.) The
  data extractor and the price id tool (`price_ids.py`) ask poe2db.tw for
  pages, and the feed probe (`price_feed.py`) GGG's exchange data for one
  hour, only when a developer runs them; the app runs none of them.
  1.0.1's reroll routes, chance lines, refused swaps, fractured search and
  Craft of Exile 2's weights change none of this: the weights are built
  into the exe, a chance is worked out on this machine, and the fractured
  search is a link your browser opens like the magic one. Its average cost
  adds only the price request above, with its switch off by default; the
  price ids are built into the exe and each price is worked out on this
  machine. The weight import and the cost model read only local files and
  send nothing. 1.0.2's weight comparison (`coe2_weights.py`) reads only
  local files and imports no network module: Craft of Exile 2's data was
  saved once, by hand, by a developer (Command reference), and no tool
  and nothing in the app fetches that site. 1.0.2's short odds, flexible
  floor, cost total, fractured-base note and trade fill are
  worked out on this machine and send nothing, and so are 1.0.5's carried
  amounts, last-resort offer and Bloodforged targets, and 1.0.6's planned
  base and the plans that decide which rarity a search asks for. The search
  for a base to finish a craft is a link your browser opens like the other
  two: the app sends the site nothing and reads no listing. A mark the app does
  not know is shown to you with a request to report it; the app sends no
  report.
- **What it writes**: `settings.json` and `diag.log` in its folder (Command
  reference). The log holds the hotkey, the grabs' line counts, refusals,
  the blocked list's length, the `craft:` lines, the `overlay:` and
  `watch:` lines (states, counts and the game's client size), the Craft of
  Exile line, the `trade:` lines (counts and reasons), the `updates:`
  lines, the `theme:` line and, since 1.0.1, the `cost:` line (the switch
  turned on or off), the `prices:` lines (asked, how many items were
  priced and how many markets traded, or the reason there are no prices)
  and `craft: base price set` or `cleared`; nothing about your account or
  character, no item text, no OCR text, no window title, no image, no
  league, base, modifier, price or trade link, and nothing of GitHub's,
  the trade site's or the exchange data's answers but those counts.
  `settings.json` holds the league you chose and whether *Show average
  cost* is on; the base price is never saved. An
  install also writes beside the exe, under the running exe's own name:
  `Crafting Helper.exe.download` while
  it downloads (deleted when the install fails or is cancelled) and
  `Crafting Helper.exe.old`, the replaced exe, which the next start removes.

## Working on the app

| Path | What it holds |
|---|---|
| `apps/crafting-helper/crates/ch-app/` | The app's logic without Tauri: the store, the grab's checks and normalisation (`grab.rs`), the hotkey's rules (`hotkey.rs`), the saved settings, the blocked currencies and the catalogue grouped for the pickers (`settings.rs`), the craft window (`craft.rs`: its four modes in memory, what a grab does to it, its commands' rules, its view from the engine's plan, guide and outcomes, the copy the design marks Rust's, and `CRAFT_OF_EXILE_URL`), the views (`view.rs`, the IPC contract `src/ipc.ts` mirrors), the commands, the overlay over the game (`overlay.rs`: where it sits from the game's client area, the setting and its size, and the step it shows), the screen watch (`screen.rs`: the `ScreenBackend` trait the glue implements, `GAME_WINDOW_TITLE`, the watch thread with its timings, and the watch's lines; `craft.rs`'s `Craft::screen_change` applies a confirmed read), and the update commands and ticker (`updates.rs`, over the shared `ep-update`), the *Find a base on trade* panel (`trade.rs`: the selection, its rules and view, `TRADE_SEARCH_URL`, the percent-encoding and the links, one per base type, and since 1.0.6 the question to the engine of which rarities a base to finish a craft may have, asked only when the selection or the craft changes), the trade league (`league.rs`: the `trade_league` setting's rules, the shipped list and `DEFAULT_TRADE_LEAGUE`, and the league names of the refresh's answer read, filtered and added to the list), and the prices (`prices.rs`: the hour asked for, `data/price-ids.json` embedded, and our rule from one hour's answer to a price; the price request at start with `show_cost` on), and with `show_cost` on the craft window's average cost in words (`craft.rs`: each step's, the route's per attempt and per finished item or its partial total, the thin mark, the reroll routes compared by cost, and the base price `set_base_price` keeps for the craft in memory; the numbers are `ch-engine`'s `cost.rs`, which since 1.0.5 also carries each amount between the orbs (`cost::carried`)). Both requests are the shell's `fetch_exchange_hour`. Since 1.0.4 `marks.rs`: the offer to mark a missed modifier and since 1.0.5 the last-resort offer, the words of the mark and forge steps, a mark on a grabbed item, the refusal of an unknown one, and what the watch is told of a step. Tested through a recording fake shell, a fake screen backend, a fake transport and a temporary store. |
| `apps/crafting-helper/crates/ch-watch/` | The screen watch's pure part, with no thread, clock or Windows call: the locator that finds item tooltips in a copy of the game's client (`locator.rs`), the reader that OCRs each tooltip's crop through the calls it is given and reports one under the overlay as covered (`reader.rs`), the matcher that tells no tooltip, covered, another item, unreadable (with the reason), unchanged or changed from the read lines, the item the step was shown on and what that step can add and remove (`matcher.rs`, `text.rs`), and `item_key`, what "the same item" means for the guide. Takes the quest tracker's `qt-screen`, and `qt-capture` for its screenshot tests alone. |
| `apps/quest-tracker/crates/qt-screen/`, `qt-capture/` | The quest tracker's screen crates, taken **by path and unchanged**: `qt-screen` (the image, the boxes, the OCR line, the fuzzy match) by `ch-watch` and the glue, `qt-capture` (the game's client area, the GDI copy, the overlay's own rect and Windows' OCR) by the glue and by `ch-watch`'s tests. Each takes its package keys from its own workspace; a change there is a change to this app ([Maintenance triggers](#maintenance-triggers)). |
| `apps/crafting-helper/crates/ch-item/` | The item text parser, a std-only crate; the craft window parses each grab with it: [`crates/ch-item/README.md`](../../apps/crafting-helper/crates/ch-item/README.md). |
| `apps/crafting-helper/crates/ch-data/` | The modifier data under `data/`, embedded at build time: an item's variant from its base type, what it can roll at its item level, the join of each parsed modifier to its data modifier and tier, the affix limits (`AFFIX_LIMITS`), and one step's add and removal odds, or `unknown` with the reason, with the weight overrides (`overrides.rs`); and the `trade` module, pure and offline: the trade stat ids (`trade-stats.json`, embedded), a modifier's start weight or the stated default, what one base type, several or any offer the trade panel, each class's category on the site, and the trade site's search JSON ([`crates/ch-data/README.md`](../../apps/crafting-helper/crates/ch-data/README.md) § "Trade: start weights and the search query"). |
| `apps/crafting-helper/crates/ch-blueprint/` | The blueprint format: the model (`model.rs`, listed and state order), the static catalogue of currencies, omens, bones, fluxes and catalysts with their ids, and the not-established fact ids `relies_on` may name (`catalogue.rs`), the structural validator whose every error is `<path>:<line>:<col>: <message>` (`validate.rs`), and the shipped blueprints, embedded by `build.rs`. |
| `apps/crafting-helper/crates/ch-engine/` | The engine: blueprints resolved against the data, route choice for an item, its targets and the blocked currencies (`route.rs`), the Fracturing Orb's and the permanent crafted modifiers' 1.0 rules (`fracture.rs`), a flux's pick and odds (`flux.rs`), the slot accounting every state-ordered rule reads (`slots.rs`), the state-ordered next step, side rules, placeholders and preview (`state_order.rs`), the mark and forge steps, the offer and what a mark may become (`marks.rs`), since 1.0.5 the last-resort mark (`last_resort.rs`) and a Bloodforged target (`bloodforged.rs`), since 1.0.7 the catalysts of a slam with Omen of Catalysing Exaltation and the choice of them by price (`catalysing.rs`), the guide's outcomes (`guide.rs`), the full catalogue with the data-backed essences, alloys and liquids, a step's and a route's average cost from prices the caller gives (`cost.rs`: expected uses times price, the cost per finished item with a typed base price, the partial total naming what it leaves out, routes compared by cost only when every currency of both has a price, and since 1.0.5 an amount carried between the orbs, `carried`; held to `tests/items/cost/cost-cases.json` and `carry-cases.json`), since 1.0.6 an item built from a base type and which kinds of bought base have a route (`planned_item.rs`), and the `check_blueprints` example. `ch-app` re-exports it and plans, guides and fills the blocked list's catalogue with it. |
| `docs/models/crafting-slots-spec.md` | The mechanism behind state-ordered routes, in our own words, each fact labelled documented, measured, simulator or not established with its source: the slot accounting, what each crafting item does to the slots, the route rules (since 1.0.5 § "The last-resort mark" and § "A Bloodforged target" among them), the preview and the representative crafts. The model and the engine follow it; a gap is fixed there first. |
| `docs/models/crafting-cost-spec.md` | Since 1.0.1: what one hour's answer of GGG's exchange data holds and our rule from it to a price in Exalted Orbs, what a step and a route cost, the partial total, the thin mark, the comparison by cost and since 1.0.5 how an amount is carried between the orbs to be shown, each claim labelled documented, measured, our rule or not established. The cost model (`cost_model.py`) is built from it alone, and the engine and `ch-app` are held to its case files. |
| `apps/crafting-helper/crates/ch-engine/tests/items/cost/` | Since 1.0.1: the cost model's three case files, `price-cases.json` (hand-written answers of a few markets each and the prices the rule gives), `cost-cases.json` (routes' costs, partial totals and comparisons) and since 1.0.5 `carry-cases.json` (an amount and two prices, and the carried amount shown), read by `cost_model.py check`, `ch-engine`'s `tests/cost.rs` and `ch-app`'s `tests/prices.rs`. |
| `apps/crafting-helper/blueprints/` | The shipped blueprints, one TOML file each: how to write one is [`blueprints.md`](blueprints.md). |
| `apps/crafting-helper/src-tauri/` | The Tauri glue: the global hotkey, single instance, the Win32 clipboard read and the refusal tone, the commands, the Settings window (label `settings`) and the overlay (label `overlay`, made click-through at start, moved where `ch-app` places it and shown without taking focus), the screen watch's real backend (`screen.rs`, over `qt-capture` and `ch-watch`'s reader) and the one file that reads the window in front and its title (`game_window.rs`), each window with its capability under `capabilities/`, opening Craft of Exile's address and the trade search's link through `tauri-plugin-opener` from Rust alone (registered without its link handler, no `opener:` permission in any capability), the update transport and the exchange data's fetch for the prices and the league list (`ep_net::fetch_exchange_hour`) over the shared `ep-net`, and the restart into an installed update. |
| `apps/crafting-helper/src/` | The main page (`App.svelte`; the shared parts under `components/`: the grab prompt, the grabbed text, the status line, `CurrencyPicker.svelte` and since 1.0.6 `BaseList.svelte`, the filtered list of base types; the craft area under `craft/`, one component per part, from `CraftArea.svelte`, *Plan without an item* in `PlanBase.svelte`; the trade panel under `trade/`, `TradePanel.svelte` and `TradeModifiers.svelte`; the commands `bridge.ts`, the paste route `paste.ts`, the view's types `ipc.ts`), the Settings window's page under `src/settings/` (`settings.html`, one component per section, listed in `sections.ts`, the league's `TradeSection.svelte` among them) and the overlay's under `src/overlay/` (`overlay.html`, `Overlay.svelte`: the step panel). |
| `apps/crafting-helper/theme/` | The quest tracker's theme files, copied byte for byte (`theme.test.ts`, `steel-kit.test.ts`): `tokens.css` and `fonts/` (the Claude theme) and `exile.css` (the Exile palette); the kit's two rasters in `materials/raster/`; and `materials/requested/`, where requested art is dropped in by name beside its `manifest.json` (it holds the owner's eight delivered files, stored byte for byte) ([`design/ASSET-REQUESTS.md`](design/ASSET-REQUESTS.md)). The Exile theme's own rules are `src/steel.css`, its frame `src/components/MaterialFrame.svelte`. |
| `apps/crafting-helper/PRODUCT.md` | Since 1.0.2: the app's own product brief, tracked, which the design skills (`impeccable`, `taste-skill`) load before a design pass; before it they found the repository root's untracked `PRODUCT.md`, which describes the Quest Tracker. Every fact in it is taken from [`ui-design.md`](ui-design.md), this guide and `theme/`, and `ui-design.md` wins where they disagree (there is no `DESIGN.md`). The app's `.gitignore` keeps it tracked (`!/PRODUCT.md`) where a local exclude ignores every `PRODUCT.md`. The design pass over 1.0.2's cost line, fracture offer and better route is [`design/review-1-0-2-fracture.md`](design/review-1-0-2-fracture.md). |
| `apps/crafting-helper/scripts/` | `scroll-height.mjs` (no view scrolls past its content), `radio-focus.mjs` (under Exile, keyboard focus on a Match radio keeps its selection visible), since 1.0.2 `cost-line.mjs` (every cost total on one line of its own inside its pane; § "Command reference") and the corner-safety runner (`corner-safety.mjs`, with its pure checks in `corner-safety-core.mjs`; § "npm scripts"). |
| `apps/crafting-helper/data/` | The modifier data the extractor writes ([research note](crafting-helper-research.md#data-files)), embedded by `ch-data` when the app is built. Since 1.0.7 every ordinary modifier of Amulets, Rings and Jewels carries `tags`, which of the thirteen kinds a catalyst favours poe2db gives it. |
| `apps/crafting-helper/data/catalogue-seen.json` | The item names poe2db's currency, omen, catalyst, essence and liquid emotion lists showed on the fetch day, with each list's URL and date; written by `poe2db.py extract`. A test holds the catalogue to it, so no route can name an item poe2db no longer lists. |
| `apps/crafting-helper/data/weight-overrides.json` | Spawn weights from a source other than poe2db, one row per tier with the source, its URL, the date read, poe2db's number beside the value used and, where flagged, `estimate`, or since 1.0.7 the `patch` that backs replacing a real weight; written by `weight_overrides.py import` from research files, never by hand, checked by its `check`, embedded by `ch-data` ([`crates/ch-data/README.md`](../../apps/crafting-helper/crates/ch-data/README.md), "Overrides"). It holds 1,371 rows from Craft of Exile 2, 41 of them backed by the game's patch 1.0.1 ([research note](crafting-helper-research.md#data-files)). |
| `apps/crafting-helper/data/trade-stats.json` | The trade site's stat ids for every class's ordinary-pool modifiers, or why one is not searchable (`hybrid`, `no trade stat`), and since 1.0.1 each mapped one's fractured stat ids where the site lists them, with the source URL and fetch date; written by `trade_stats.py map`, embedded by `ch-data` ([research note](crafting-helper-research.md#trade-stat-ids)). |
| `apps/crafting-helper/data/price-ids.json` | Since 1.0.1: the base item id GGG's exchange data names each catalogue item by, one row per catalogue id, with the poe2db page it was read from and the date, whether it was seen trading in one recorded hour, and, for a row with no id, the reason; written by `price_ids.py extract`, checked by its `check`, embedded by `ch-app`'s `prices.rs` (Command reference). |
| `apps/crafting-helper/fixtures/` | `views/`, one main window view per state (the craft window's included, [`views/README.md`](../../apps/crafting-helper/fixtures/views/README.md)), `app-settings/`, one Settings window view per update, install and settings state, and `catalogue.json`, the `get_catalogue` answer, shared by the page's tests and `ch-app`'s. |
| `apps/shared/` | The update code the three apps share, its own Cargo workspace: `ep-net` (the only network code, the exchange data's fixed request included) and `ep-update`: [`docs/app-updates.md`](../app-updates.md). |
| `tools/crafting_helper/` | The poe2db data extractor (`poe2db.py`: `fetch`, `extract`, `check`, and `diff`, which prints what changed between two data folders), the trade stat mapper (`trade_stats.py`: `fetch` the trade site's public stat list into a cache outside the checkout, `map` it to `trade-stats.json` and print every modifier whose stat ids changed, `check` the shipped file; developer-only), the release cutter (`release.py`), the slot model (`slot_model.py`, stdlib only, built from the spec alone: `py -3 -m tools.crafting_helper.slot_model check` plans every case of `cases.json` and names each difference) and, since 1.0.1, the price tools: the price id table's writer (`price_ids.py`), the one-request feed probe (`price_feed.py`) and the cost model (`cost_model.py`), and, since 1.0.2, the weight comparison (`coe2_weights.py`: `compare` poe2db's weights with Craft of Exile 2's hand-saved snapshot, `check` the shipped weights against its report) (Command reference). |
| `.github/workflows/crafting-helper-release.yml` | The release build: from a pushed tag to a draft release. |

Tests (none opens a window, reads a real clipboard, copies the screen or
reaches the network, but the three marked as reading images or OCR):

```sh
npm --prefix apps/crafting-helper run build                                            # needed before the workspace build
cargo test --manifest-path apps/crafting-helper/Cargo.toml --workspace --locked         # every crate, ch-item included
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test grab     # the grab, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test hotkey   # the hotkey's rules
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test updates  # the update commands, fake transport
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test craft_window  # the craft window, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test remarks  # whittle or annul, removal and branch copy, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test state_order  # the craft window on state-ordered routes, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test catalysing  # a slam with catalysts in the craft window, previewed, started and after a miss, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test settings # the saved settings, the blocked list, the catalogue
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test overlay  # the overlay: when it shows, where it sits, what it says
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test watch    # the screen watch, fake backend
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test imaginary  # planning without an item, and the grab after it, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test trade    # the trade panel and its links, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test trade_leagues  # the league setting and its refresh, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test prices  # the cost switch, the one price request per open, the hour, the price rule, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test cost  # the average cost on the craft window, the base price, the old league's stamp
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test cost  # a step's and a route's cost against the cost model's cases
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test route_chance  # the chance, tries, recommendation, risk, split and refused-swap lines, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test fracture_offer  # the fracture offer in planning, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test better_route  # the better-route proposal, switch_route and keep_route, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test marks  # both offers to mark, the mark and forge steps, the risk line, a grabbed mark, Bloodforged targets, fake shell
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-item --locked --test mods  # how a Bloodmark and a Forgemark read, and an unknown mark
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-data --locked --test bloodforged  # each class's Bloodforged modifiers, with no weight
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test marks  # what a mark is to the slots and the odds
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test mark_routes  # the mark and forge steps, the switch, the offer
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test last_resort  # the last-resort mark, its offer, the forge's hit and miss
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test bloodforged  # a Bloodforged target: when it can be chosen, its vial, its unknown odds
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test better_route  # a guide's remainder and the windfall rule
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test planned_item  # an item built from a base type, and which kinds of bought base have a route
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-watch --locked        # the locator, reader and matcher, synthetic images and lines
CH_TOOLTIP_SHOTS="$USERPROFILE/crafting-helper-shots" cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-watch --locked --test shots -- --include-ignored  # reads images and OCR: the owner's screenshots
cargo run --release --manifest-path apps/crafting-helper/Cargo.toml -p ch-watch --locked --example shot_timings -- <image.png> [left top right bottom]  # reads an image and OCR: one shot's times
cargo test --manifest-path apps/quest-tracker/Cargo.toml -p qt-capture --locked -- --include-ignored  # reads OCR: qt-capture's own tests and its OCR self-test
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-data --locked         # the data: join, valid modifiers, odds
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-data --locked --test weights  # pools with no real weight, the age of a weight, overrides
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-data --locked --test tags  # the catalyst tags, and a pool that favours one
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-data --locked --test trade  # start weights, the offer, the trade query
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-data --locked --test codex_breakpoints  # the codex's item-level breakpoints against the data
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-blueprint --locked    # the format, the catalogue, the validator
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-blueprint --locked --test conflicts  # the swap conflict values: one per kind, every shipped one refused
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-blueprint --locked --test reroll  # the chaos reroll's goals, side rule, placeholder and conditions
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked       # route choice, outcomes, the seeds' paths, state order, the parity test
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test slots  # the parity test: the engine against the slot model's cases
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test seeds_guides  # the four blueprints from the guides: hit, miss, refused start
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test rules  # jewels, weak-magic-start, certain removals first, essence swaps
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test fracture  # the Fracturing Orb's rules, the count conditions, a full-side desecration
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test rules_1_0  # fluxes, Breach and Contempt, Crystallisation with an alloy
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test relax  # the one-target tier relaxation when no route exists
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test blocker  # the reveal step's blocker advice
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test essence_swap  # the fractured essence swap: survival, both outcomes, the Dusk Ring
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test lord_omen  # the lord omens: which desecrations name one, and which do not
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test full_side_omen  # no side Exaltation omen on an exalt whose other side is full, both orders
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test reveal_odds  # a reveal's estimated chance against the model's cases, both orders
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test seeds_codex  # jewellery-catalyst-exalt: hit, miss, refused start
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test reroll  # the chaos reroll routes against the model's reroll cases, safe swaps, split removals
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test crystallised_swap  # the safe swap with a Crystallisation omen, and the plans it leaves alone
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test essence_general  # a target only an essence or an alloy adds, on the general routes
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test whittle_erasure  # the whittle with an Erasure omen and past a fractured modifier, and the plans it leaves alone
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test catalysing  # catalysts and Omen of Catalysing Exaltation: the simulator's counts, the choice by price, the plans it leaves alone
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test route_chance  # the route's chance and expected uses against the model's chains
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --test conflicts  # a swap on its own family: refused as shipped, forced under a test value
py -3 -m unittest tests.test_crafting_helper_slot_model                                # the slot model: its baselines, cases, invariants, reveal odds, reroll cases and route chains
py -3 -m unittest tests.test_crafting_helper_mechanics_doc                             # crafting-mechanics.md: headings, sources, labels
cargo run --manifest-path apps/crafting-helper/Cargo.toml -p ch-engine --locked --example check_blueprints -- apps/crafting-helper/blueprints  # check blueprints
npm --prefix apps/crafting-helper test                                                  # the pages, in jsdom
node apps/crafting-helper/scripts/scroll-height.mjs                                     # headless Edge: no view scrolls past its content
npm --prefix apps/crafting-helper run corner-safety                                     # headless Edge: nothing paints over the Exile frame, readability, flush
npm --prefix apps/crafting-helper run corner-safety -- --legacy-base <tag>              # the Claude theme against <tag>, pixel for pixel
node apps/crafting-helper/scripts/radio-focus.mjs                                      # headless Edge: keyboard focus keeps the Exile Match radio's selection
node apps/crafting-helper/scripts/cost-line.mjs                                        # headless Edge: every cost total on one line of its own, inside its pane
py -3 -m unittest tests.test_crafting_helper_guard                                      # the guard
py -3 -m unittest tests.test_crafting_helper_release                                    # the release cutter and workflow
py -3 -m unittest tests.test_crafting_helper_poe2db tests.test_crafting_helper_data     # the data extractor and the shipped data
py -3 -m unittest tests.test_crafting_helper_trade_stats                               # the trade stat mapper, offline
py -3 -m unittest tests.test_crafting_helper_weight_overrides                          # the weight import and its check, on small made-up files
py -3 -m unittest tests.test_crafting_helper_coe2_weights                             # the weight comparison: both sites' shapes, made up; no network
py -3 -m unittest tests.test_crafting_helper_price_ids                                 # the price id table: fetch on a fake site, extract, check, the shipped file
py -3 -m unittest tests.test_crafting_helper_price_feed                                # the feed probe on a fake sender; the app's and ep-net's margin equal the tool's
py -3 -m unittest tests.test_crafting_helper_cost_model                                # the cost model: its baselines, the price, cost and carry cases, the seeded simulation
py -3 -m tools.crafting_helper.price_ids check                                         # the shipped price-ids.json against its rules and the catalogue
py -3 -m tools.crafting_helper.cost_model check                                        # the cost model against its case files
py -3 -m tools.crafting_helper.poe2db check                                            # every shipped data file against its schema
py -3 -m tools.crafting_helper.trade_stats check                                       # the shipped trade-stats.json against the class files
py -3 -m tools.crafting_helper.weight_overrides check                                  # the shipped weight-overrides.json against the import's rules and the class files
py -3 -m tools.crafting_helper.coe2_weights check                                     # the shipped weights against weight-comparison.md's digests and counts
cargo test --manifest-path apps/shared/Cargo.toml --locked --workspace                   # the shared update crates, 127.0.0.1 only
py -3 -m unittest tests.test_app_updates_guard                                          # the shared crates' guard
```

- `ch-app`'s `tests/grab.rs` counts the fake shell's clipboard reads: one
  per hotkey press (`grab_reads_the_clipboard_once_per_press`) and none for
  a paste (`grab_from_paste_reads_no_clipboard`). `tests/hotkey.rs` covers
  the default and `Ctrl+Alt+C` in every spelling; `tests/settings.rs` the
  saved settings, the blocked list (catalogue ids only, the whole
  catalogue allowed) and the catalogue's groups, `overlay_position` and
  `screen_watch` included; `tests/overlay.rs` the overlay over the game:
  hidden until a craft is guiding with the game in front
  (`overlay_hidden_until_a_craft_is_active`,
  `overlay_shows_the_step_while_guiding_with_the_game_in_front`,
  `overlay_hides_when_the_game_is_not_in_front`), its lines
  (`overlay_lines_follow_the_step_and_the_last_outcome`), its place at
  each position (`overlay_is_placed_at_the_chosen_position`), no backend
  call unless guiding (`no_backend_call_unless_guiding`), the watch
  ended at shutdown (`shutdown_stops_the_watch`), the overlay's step
  naming its target modifiers (`overlay_step_names_the_mods_it_targets`)
  and one `watch: idle (not guiding)` at start
  (`watch_idle_is_logged_once_at_start`).
- `ch-app`'s `tests/watch.rs` drives the screen watch over the whittled
  ring with a fake screen backend and ticks driven by the test: a hit read
  twice alike advances (`screen_hit_advances_after_two_equal_reads`), a
  miss repeats the step, an unexpected change is not applied, an unchanged
  tooltip or another item changes nothing, a grab wins over a read in
  flight (`a_grab_wins_over_a_read_in_flight`), a grab matching the screen
  read is not an outcome, the backend is called without the app's lock
  held, no English OCR stops the watch with a reason, a tooltip under the
  overlay is reported, the watch line follows the game and the guide, the
  black and minute lines are logged, an unreadable reason that lies in the
  item says to grab after each step while another keeps the hover line
  (`an_unreadable_item_says_to_grab_after_each_step`), and with
  `screen_watch` off nothing is read and a grab still advances
  (`screen_watch_off_reads_nothing_and_a_grab_still_advances`).
- `ch-watch`'s tests: `tests/matcher.rs` over tooltip lines built in the
  test from the ring texts (the plain and Alt forms, OCR confusions,
  hybrid lines, unchanged, another base, an unaccounted line or an
  ambiguous tier read as unreadable, rarity, the join, the lines
  measured on the screenshots, and a rare belt with a charm slot line, a
  flask implicit and the requirement line as OCR broke it on shot 13,
  `a_belt_with_charm_slots_and_a_flask_implicit_reads_unchanged`; quality
  and a socket added after the grab,
  `quality_and_a_socket_added_during_the_craft_are_accounted_for`; since
  0.1.4, over `ch-item`'s constructed crossbow with a hybrid increased
  Physical Damage and Accuracy prefix beside the plain one, a tooltip
  showing the summed line is never read as another item
  (`a_summed_hybrid_line_never_reads_as_another_item`), and an item that
  already held a plain pair carrying a hybrid's lines still reads as a
  change, the guard looking at the item before the step
  (`a_held_plain_pair_with_a_hybrids_lines_reads_as_a_change`);
  `ch-item`'s `constructed_crossbow_hybrid_beside_plain_physical` parses
  that crossbow);
  `tests/reader.rs` over synthetic tooltips
  drawn in the test (the locator finds one and nothing on a plain scene,
  a box under the overlay is covered, an unchanged crop is OCR read once);
  no image file is committed. `tests/shots.rs` reads the owner's
  screenshots and their item copies from the folder `CH_TOOLTIP_SHOTS`
  names (the command above): the set is whole, whole-image OCR reads the
  copied modifier lines (the positive control), the located boxes match
  the hand-measured ones in `tests/shots.txt`, each plain read gives its
  copy or says unreadable, never another item, the belt Live 1 could not
  read (shot 13) reads as its copy (`the_belt_shot_reads_unchanged`), and
  a shot without a tooltip finds none. Its tests are `#[ignore]`d, so they run only on a
  machine that holds the shots; the images and copies stay there, outside
  every repository. The research note's
  [Item tooltip on screen](crafting-helper-research.md#item-tooltip-on-screen)
  records what they measured.
- `cargo test --workspace` here runs no `qt-*` test: `qt-capture`'s own
  tests, with `--include-ignored` for its OCR self-test
  (`ocr_selftest_reads_rendered_names`, which renders names with GDI and
  reads them back), run from the quest tracker's workspace (the command
  above). It is the OCR's positive control on a machine.
- The glue's `build.rs` links the Visual C++ runtime statically into the
  app's exe alone, so the exe needs no `VCRUNTIME140.dll`. tauri-build's
  own way of doing it puts a stand-in `msvcrt.lib` on a search path that
  Cargo hands to every doctest of a `cargo test --workspace` run, where
  it broke the `ch-blueprint` doctest's link (`LNK1120`); the build
  script turns that off and passes the same libraries to the binary's
  link alone.
- `ch-app`'s `tests/craft_window.rs` drives the craft window over the
  whittled ring of `ch-engine`'s tests
  (`crates/ch-engine/tests/items/gear/rings-resist-whittle/`, read by
  path): the targets a base offers and their floors, the item's own
  modifiers ticked as targets after a grab
  (`a_grab_ticks_the_items_own_mods_as_targets`, none for an item without
  explicit modifiers, the list after a re-grab), refusals, a route with
  odds in words and without the blueprint's notes
  (`the_route_view_drops_the_blueprint_notes`), each step naming its
  target modifiers in an instruction of the app's own
  (`a_targeted_step_says_its_currency_side_and_mods`; a removal step
  names the unwanted modifiers it may take, and a step with no target
  left or a manual step keeps the blueprint's text,
  `a_step_without_targets_keeps_the_blueprint_text`), a blocked
  currency's fallback and a craft's own blocked list, no route,
  accepting, a hit, a miss, an unexpected change, an unchanged re-grab
  and the walk to done; and that `open_craft_of_exile` asks the shell for
  the one fixed address
  (`open_craft_of_exile_opens_only_the_fixed_address`).
- `ch-app`'s `tests/remarks.rs` drives the shipped state-ordered
  `close-a-side` over the owner's 2P/1S belt (`crates/ch-app/tests/items/`,
  constructed; its README lists the states), with Life, Mana and the
  missing Armour as target prefixes and Fire Resistance as a target
  suffix, after the suffix side was closed and the slam on the open
  prefix side missed: the removal is the annulment with Omen of
  Sinistral Annulment when the lowest-level modifier is a target
  (`a_missed_exalt_above_the_lowest_level_is_annulled`) and the whittle
  when it is not (`a_missed_exalt_at_the_lowest_level_is_whittled`), a
  removal step names the modifiers it removes
  (`a_removal_step_names_the_modifier_it_removes`), a miss branch into it
  offers no choice, the branch lines name the next step by its composed
  instruction, the desecrate step names the hardest target (on issue
  #28's ring, `ch-engine`'s slot case `rare-one-target`), an annulment
  the app named is judged as one from a grab or the screen while a
  whittle there reads unexpected
  (`an_annulment_the_app_named_is_judged_as_an_annulment`,
  `an_annulment_read_from_the_screen_is_judged_as_an_annulment`), a
  missed annulment shows the step again with no fallback line, no status
  line names the blueprint (`status_lines_do_not_name_the_blueprint`),
  and the last outcome says its word once
  (`the_last_outcome_says_its_word_once`). These moved off the retired
  `fill-desecrate-exalt` in 0.1.1; the listed whittle-or-annul by level,
  and that the whittle stays when Orb of Annulment is blocked
  (`a_blocked_annulment_keeps_the_whittle`), are `craft.rs`'s unit tests,
  on that blueprint's test copy in `ch-engine`.
- `ch-app`'s `tests/state_order.rs` drives the craft window on
  state-ordered routes: a fill step names its currency, omens and side
  (`a_fill_step_names_its_currency_omens_and_side`), two target prefixes
  and a suffix never get an Exalted Orb without a side omen on any route
  (`two_prefixes_and_a_suffix_never_get_an_unrestricted_exalt`), a rare
  with one target gets a route (`a_rare_with_one_target_gets_a_route`,
  issue #28), the hit line names the preview's next step and the miss
  line says the item picks it, no fallback line for the engine's own
  pick, a removal names its side annulment, and the route's source line
  carries no web address
  (`the_route_source_carries_no_web_address`). Since 0.1.2 the belt's
  Armour, its last target missing, is desecrated on `close-a-side`, so
  where the close, the slam or the clean-up is a test's subject (here and
  in `tests/remarks.rs`) Omen of Sinistral Necromancy is blocked for the
  craft, which keeps that route.
- `ch-app`'s `tests/affix_limits.rs` holds the target choices to the
  item's prefix and suffix limits (issue #32), over the owner's belt and
  `ch-engine`'s whittled ring edited in the test (a modifier taken off, a
  fractured header, the base swapped for a Dusk or Gloam Ring with the
  data's implicit lines): an item with room disables nothing, a full side
  disables every other choice on it with the reason
  (`two_on_the_item_and_one_chosen_disable_the_rest_with_the_reason`),
  unticking re-enables the side (`unticking_re_enables_the_side`), an
  implicit changes the count (`an_implicit_changes_the_count`), a
  desecrated choice counts on its side, a fractured or unrevealed
  modifier no target names holds a slot unticked, an unrevealed modifier
  holds the slot of the missing target it waits to become, as the
  engine counts it
  (`an_unrevealed_modifier_holds_the_slot_of_a_missing_target`), an
  unticked fractured target stays selectable
  (`an_unticked_fractured_target_stays_selectable`), `set_targets` refuses
  a list over a limit whole
  (`set_targets_refuses_a_side_over_its_limit`), and a re-grab drops the
  targets past the limit in list order
  (`a_regrab_drops_targets_past_the_limit`).
- `ch-app`'s `tests/last_desecration.rs` drives the last-target
  desecration through the craft window: the belt's last step is the
  desecration and the reveal (`the_last_step_is_a_desecration_and_reveal`),
  an item that already has its desecrated modifier keeps its route
  (`an_already_desecrated_item_keeps_its_route`), and the step taken
  instead of a desecration says why on its Fallback line, for a blocked
  Necromancy omen, an item below level 65 and a body armour missing a
  prefix, and with a blocked alternative of the step's own too, both
  reasons, the desecration's first (`the_desecration_fallback_says_why`).
  The page's tests render `craft-side-full` and `craft-last-desecration`
  (`a_full_side_greys_its_other_choices_with_the_reason`,
  `the_last_target_is_desecrated_or_the_fallback_says_why`).
- **The trade panel and the league.** `ch-data`'s `tests/trade.rs` holds
  the baseline (the add pool's odds unchanged,
  `trade_baseline_add_pool_odds_are_unchanged`) and the targets on the
  shipped data: a rarer modifier and a stricter floor weigh more, a side
  with a modifier that has no real weight takes the default and says why, a
  range poe2db prints high end first reads as its sorted pair
  (`reversed_range_reads_as_its_sorted_pair`), the offer lists
  the ordinary pool with what can be searched, and the query asks for a
  magic item of the base with one entry per modifier, weights ordered by
  rarity and over each modifier's top value, so Live 2's ring with
  Accuracy at T1 outranks Life and Cold Resistance at their best rolls
  (`trade_weight_rarer_floor_outranks_commoner_best_rolls`), two only
  when both sides are picked, the `(Local)` stat on
  armour and martial weapons, a value floor only for a chosen tier, and
  refuses a modifier with no trade stat. `ch-app`'s `tests/trade.rs`
  drives the panel through `App` with the recording fake shell: closed and
  opening nothing by default
  (`trade_panel_is_closed_and_opens_nothing_by_default_baseline`), only
  the trade address built from the app's own state opened
  (`open_trade_search_opens_only_the_trade_address_built_from_the_state`),
  the league percent-encoded into one path segment, refusals that keep
  the state, no link past 2,000 characters, the craft untouched
  underneath, and log lines with counts only; since 0.1.4 a blank item
  level searches the suggested one
  (`trade_search_with_a_blank_item_level_uses_the_suggestion`) and a typed
  one wins (`trade_search_keeps_a_typed_item_level`), and `ch-data`'s
  `trade_suggested_item_level_is_none_without_floors_baseline` and
  `trade_suggested_item_level_is_the_highest_floor_tier_level` hold the
  suggestion itself. `tests/trade_leagues.rs`
  holds the league list: nothing asked for at start or by default
  (`trade_leagues_are_not_requested_at_startup_or_by_default_baseline`),
  a refresh asks the exchange data for the price request's hour
  (`refresh_reads_leagues_from_the_feed`) and adds the names the list
  lacks for this run (`refreshed_leagues_are_added_to_the_shipped_list`),
  never touching the prices (`refresh_updates_leagues_and_never_prices`,
  `refresh_with_cost_off_is_the_only_feed_request`), a failed, malformed
  or oversized answer keeps the list and the league, private leagues, the
  two `Early Access` names and bad names skipped
  (`private_and_early_access_leagues_are_left_out`), a second refresh
  while one runs sends no request, the saved league always offered, a
  saved league that ended kept (`saved_ended_league_is_kept_baseline`)
  and flagged (`saved_ended_league_is_flagged`, beside
  `a_listed_league_is_not_flagged`), and log lines with counts only.
  `tests/prices.rs` holds the cost switch and the price request: off by
  default and nothing sent (`no_request_at_open_baseline`,
  `cost_is_off_by_default`, `cost_off_sends_no_price_request`), one
  request per open and none on a league change, after a failure or when
  the switch is turned on mid-run, the hour's edges and the clock's floor,
  no lock held across the request and a closed app's answer dropped, a
  failed or malformed answer giving no prices and saying why, prices
  keeping their league, a league with no trades in the hour, the open's
  request never touching the league list, the price rule to parity with
  `ch-engine/tests/items/cost/price-cases.json`
  (`price_matches_the_model_cases`) and a price id row for every
  catalogue item (`every_catalogue_item_has_a_price_id_row`).
  `tests/cost.rs` holds the average cost on the craft window: none of it,
  and the chance as before, with the switch off
  (`chance_is_shown_with_cost_off`, `cost_off_draws_no_cost`); each step's
  and the route's cost beside the stamp of the league and the hour
  (`cost_lines_name_the_league_and_the_hour`); the base price typed,
  checked and never saved (`base_price_is_typed_and_never_saved`); the
  thin mark (`a_thinly_traded_item_is_marked`); the chance's own label on
  a cost (`a_cost_says_estimate_and_pre_1_0_weights_as_its_chance_does`);
  the old league's prices after a league change
  (`old_league_prices_are_labelled_after_a_league_change`); and a partial
  total naming an unpriced item and an unknown step. `ch-engine`'s
  `tests/cost.rs` holds the numbers to the cost model's cases
  (`cost_matches_the_model_cases`): expected uses times price, a missing
  price and an unknown step giving a partial total that names them, the
  base price kept apart, routes compared by cost only when every price is
  known, and with no prices the recommendation by uses unchanged
  (`recommendation_without_prices_is_by_uses_baseline`). The view
  fixtures `cost-priced`, `cost-compared`, `cost-base-price`,
  `cost-partial`, `cost-no-trades` and `cost-old-league` show each. The fake
  shell answers and gives the UTC clock, so no test reaches the network,
  and `ep-net`'s own tests send the exchange request to their 127.0.0.1
  server. `tests.test_crafting_helper_trade_stats` runs the
  mapper's rules (match, hybrid, no trade stat, duplicate ids, local) on a
  synthetic stat list and class files, each with a negative control, with no
  network. The page's `src/trade/trade-panel.test.ts` and the Settings
  window's tests render the trade fixtures (`fixtures/views/trade-*.json`,
  `fixtures/app-settings/trade-league*.json`); `trade-floor` (0.1.4) shows
  the suggestion in the blank field and the help line
  (`trade_item_level_suggestion_shows_in_the_blank_field`).
- **Spacing and alignment** (0.1.4's UI review). `src/ui-spacing.test.ts`
  reads the declarations jsdom receives from the shipped styles
  (`vite.config.ts` keeps the components' styles and `app.css` under
  Vitest) and pins each fix: a checkbox centred in its label row with no
  native margin, in the currency picker
  (`currency_filter_checkboxes_align_with_their_labels`) and the target
  choices (`target_checkboxes_align_with_their_labels`), and buttons and
  text controls keeping their inner padding
  (`button_text_keeps_its_inner_padding`), beside a control that the
  style reader sees what a rule sets. jsdom does no layout, so no box is
  measured ([`ui-design.md`](ui-design.md) § "Spacing and alignment").
- **The window's scroll height** (0.2.0). `scripts/scroll-height.mjs`
  measures it in a real layout: it serves the pages with the app's own
  Vite, drives headless Edge (WebView2's engine) over the DevTools
  protocol, and for every view fixture at 960x680 and 600x480 fails when
  the document scrolls at all or a scroll pane scrolls past its own
  content; it exits 2, never 0, when Edge or the page cannot start (Edge
  from its usual paths, or `MSEDGE`). It found the main window scrolling
  up to 2,222 px past the views with long lists: each visually hidden
  span sat at its own place far down a list, outside the pane's clipping.
  `src/scroll.test.ts` pins the fix in jsdom, in the style of
  `ui-spacing.test.ts`: every element taken out of the flow is held by a
  positioned box inside its scroll pane or pinned to its containing
  block's top left corner (`no_positioned_element_escapes_its_scroll_pane`,
  with the negative control
  `an_unpinned_absolute_box_in_a_scroll_pane_is_caught`).
- **0.2.0's craft changes.** `ch-app`'s `tests/craft_window.rs`: a chosen
  route keeps its number and stays selected
  (`route_numbers_stay_with_their_routes`, beside
  `choosing_a_route_previews_it_baseline`); every desecration bound to a
  side names its Necromancy omen
  (`every_side_desecration_names_its_necromancy_omen`, beside
  `an_unsided_desecration_names_no_omen_baseline`), the whittle's names
  both while targets on both sides are missing and a blocked omen names
  itself in the Fallback line; the magic belt's T2 resistances show the
  relaxation and accepting it previews a route
  (`no_route_shows_the_tier_relaxation`,
  `accepting_the_relaxation_previews_a_route`); and the reveal step
  names the blocker with the exalt's chance before and after
  (`reveal_step_names_the_blocker_with_before_and_after`, beside
  `no_blocker_line_on_a_last_desecration_baseline`) and says once where
  their weights come from
  (`blocker_line_says_once_where_its_weights_come_from`). `ch-engine`'s
  `tests/relax.rs` (the belt's baseline with no route, Greater Essence of
  Insulation proposed, a blocked essence moving the proposal to the next
  target, none for a selection that already routes) and
  `tests/blocker.rs` (the Strength blockers ranked, none on a last
  desecration); the slot model's case
  `rare-wrong-reveal-same-side-exalt` keeps a wrong reveal through the
  same-side exalt, while `rare-wrong-reveal` (side full) keeps Light
  first. The page's `src/app.test.ts` renders `craft-relaxation` and
  `craft-blocker` (`relaxation_proposal_offers_lower_and_keep`,
  `reveal_step_shows_the_blocker_line`) and keeps each route's number in
  the select (`route_select_keeps_each_routes_number`).
- **0.2.0's codex changes (#40).** `ch-app`'s `tests/craft_window.rs`
  names the lord omen in a desecration step
  (`desecration_step_names_the_lord_omen`: beside the Necromancy omen,
  alone on the plain bone when the Necromancy omens are blocked, waiting
  on the whittle). `ch-engine`'s `tests/lord_omen.rs` covers which
  desecrations take a lord omen and which do not (an ordinary target, an
  armour, a belt, a blocked omen); `tests/seeds_codex.rs` walks
  `jewellery-catalyst-exalt`; `ch-data`'s `tests/codex_breakpoints.rs`
  holds the codex's item-level breakpoints against the modifier data.
- **0.2.1's full-side omen (#42).** `ch-engine`'s
  `tests/full_side_omen.rs` holds that an Exalted Orb of any grade names
  no Sinistral or Dextral Exaltation omen when the other side is full, in
  state order and in a listed blueprint (the test blueprint
  `tests/items/engine/test-literal-exalt.toml`, which names Omen of
  Dextral Exaltation literally), over constructed rings in
  `tests/items/slots/`: the baseline keeps the omen while the other side
  has room, a blocked redundant omen passes nothing over, a desecration
  beside a full side keeps its Necromancy omen, and the open side's odds
  are unchanged. `tests/slots.rs` runs the new parity cases from
  `cases.json`, which `tests.test_crafting_helper_slot_model` checks
  against the slot model. `ch-app`'s `tests/state_order.rs` holds the
  craft window's step (`full_prefixes_step_names_no_exaltation_omen`)
  and fallback line (`full_prefixes_fallback_line_names_no_exaltation_omen`),
  and `craft.rs`'s unit test
  `listed_fallback_names_no_left_out_exaltation_omen` a listed step's
  fallback line.
- **0.3.0's step wording and reveal estimate (#49).** `ch-app`'s
  `tests/state_order.rs` holds that an exalt step names no side, on a
  full other side (`full_prefixes_exalt_step_names_no_side`) and with a
  side Exaltation omen (`side_exaltation_omen_step_names_the_omen_and_no_side`),
  and `tests/craft_window.rs` that a plain bone with a lord omen names
  none (`plain_bone_step_names_no_side`) while a Chaos Orb keeps its side
  (`baseline_chaos_step_keeps_its_side`). The reveal model is written in
  the spec's § "Reveal odds" first, then modelled in
  `tools/crafting_helper/slot_model.py` (`reveal_chance`), whose
  `RevealOdds` tests in `tests.test_crafting_helper_slot_model` check the
  parity file `tests/items/slots/reveal-odds.json` against it, the hand
  anchors, a mutated case being reported, and the three new facts' labels
  and sources. `ch-engine`'s `tests/reveal_odds.rs` runs the same parity
  file through the engine (`reveal_chance_matches_the_model_cases`), keeps
  a desecration's own odds unknown and its routes unchanged
  (`baseline_desecration_odds_stay_unknown`), and plans over the owner's
  belt and the constructed items in `tests/items/reveal-odds/`: an
  ordinary target's two exalt draws and reroll, an exclusive target's
  one in the side's pool, three draws with no pool or below its level,
  no reroll without Omen of Abyssal Echoes, a jewel's ordinary target
  unknown, and a listed reveal before its desecration taking its aims'
  side. Since 1.0.2 the model's `reveal_draw_level` tests
  (`test_reveal_draw_level_anchors`,
  `test_reveal_draw_level_cases_match_the_model`,
  `test_reveal_draw_level_check_reports_a_changed_expectation`,
  `test_ancient_bone_reveal_level_is_not_established`) hold each bone's
  draw level and the new fact's label, and the engine's level-40 tests
  (`reveal_after_an_ancient_bone_draws_at_level_40` and its siblings, the
  `_baseline` tests for Preserved, Gnawed and exclusive targets, and
  `reveal_after_an_ancient_bone_below_level_40_is_unknown`) show the
  Ancient bone's level moving q and nothing else. `ch-data`'s `tests/data.rs` holds the estimate's ratio and basis
  (`an_estimate_is_known_with_a_small_ratio_and_its_basis`). `ch-app`'s
  `tests/last_desecration.rs` shows the estimate in the craft window
  (`reveal_step_shows_an_estimate_that_names_its_facts`, beside
  `desecration_step_odds_stay_unknown_beside_the_reveal_estimate`), and
  the page's `src/app.test.ts` renders it from `craft-blocker`, whose belt
  suffixes all have a real weight; `craft-last-desecration`'s prefix reveal,
  unknown on the 1.0 data alone, is an estimate since 1.0.1 that names both
  weight sources (`reveal_beside_an_overridden_modifier_names_both_sources`).
- **The 1.0 rules and the honest weights (#70).** `ch-data`'s
  `tests/weights.rs` holds that a fully weighted pool computes as before,
  that one modifier without a real weight makes its pool unknown with the
  reason, beside the old rule kept as a baseline
  (`mixed_pool_counts_the_placeholder_as_one_baseline`), that a known chance
  says its weights are from before 1.0, and that an override counts and
  names its source. `ch-engine`'s `tests/fracture.rs` holds the Fracturing
  Orb's 1.0 rule beside the rule before it
  (`fracture_four_modifiers_of_any_kind_baseline`,
  `fracture_needs_four_fracturable_modifiers`), and `tests/rules_1_0.rs` a
  flux on one, two and unclear resistances, the Breach and Contempt
  modifiers that nothing removes, and a Crystallisation omen with an alloy.
  `tests/shipped.rs` holds that the shipped blueprints name only 1.0 classes
  and that the two 1.0 retired, and `fracture-first` as it was, are refused
  with their reason (`tests/items/retired-1-0/`).
  `tests.test_crafting_helper_data` holds every name of the app's catalogue
  to poe2db's item lists.
- **The reroll routes, the route's chance and the imported weights
  (1.0.1).** Each new rule sits beside a `_baseline` test of the path it
  leaves alone. `ch-data`'s `tests/weights.rs`: an override counts only
  over a placeholder (`weight_override_of_a_real_weight_is_refused`), the
  shipped rows fit the class files
  (`shipped_weight_overrides_fit_the_class_files`), a chance names both
  sources, says `estimate` for a flagged row and that poe2db has no weight
  when every counted weight is an override, and a pool with a placeholder
  left stays unknown; `tests.test_crafting_helper_weight_overrides` runs the
  import and its check on small made-up research files. Since 1.0.7 a row the
  game's patch backs may replace a real weight
  (`a_patch_row_replaces_a_stale_real_weight`), and one that does not prove
  its change is refused
  (`a_patch_row_that_does_not_prove_its_change_is_refused`). `ch-engine`'s
  `tests/conflicts.rs` (items in `tests/items/conflicts/`): a swap on its
  own family refused with its label, the same swap certain under a
  `forced` value only the test hands the engine, a fractured conflict never
  usable, the Crystallisation-excluded side, a second crafted currency and
  a full side of fractured modifiers, beside
  `swap_without_a_family_conflict_is_offered_baseline`; `ch-blueprint`'s
  `tests/conflicts.rs` holds every shipped conflict value `refused`.
  `ch-engine`'s `tests/reroll.rs` holds the two reroll blueprints to the
  slot model's reroll cases (`tests/items/slots/reroll-cases.json`) at every
  depth of a split removal, and `tests/route_chance.rs` the engine's chain
  solver to the model's (`tests/items/slots/route-chance.json`), with a
  loop's chance that is not the product of its steps, the average tries,
  an unknown step named, an estimate labelled, every outcome of a split
  counted, the recommendation and a listed route's unknown chance.
  `ch-app`'s `tests/route_chance.rs` holds the words on the craft window's
  pages, and `tests/trade.rs` and `ch-data`'s `tests/trade.rs` the
  fractured search beside `magic_search_is_unchanged_baseline`. The view
  fixtures `craft-reroll-fractured`, `craft-reroll-choice`,
  `craft-reroll-split`, `craft-swap-refused` and `trade-fractured` show
  each in the browser preview.
- **The cost line, the fracture offer and the better route (1.0.2).**
  Each sits beside a `_baseline` test of the path it leaves alone.
  `ch-engine`'s `tests/fracture.rs` reads the Fracturing Orb on an item as
  a gamble (`Engine::fracture_gamble`): none below four fracturable
  modifiers (`fracture_gamble_is_none_below_four_fracturable_baseline`),
  each target one in the pool, desecrated and unrevealed modifiers left
  out, and (since 1.0.3) the Mark of the Abyssal Lord counted in the pool
  like any other modifier (`fracture_counts_the_abyss_mark`,
  `fracture_gamble_counts_the_abyss_mark`).
  `tests/better_route.rs` holds a guide's remainder (`Engine::remainder`)
  equal to the planned route at its start
  (`remainder_at_the_start_equals_the_planned_route_baseline`), its start
  conditions skipped and a listed route's chance unknown, and the
  windfall rule (`Engine::windfalls`): an aimed gain is none, an unaimed
  one is, a harder gain than an aim still missing is, and a default
  weight is never harder; over test blueprints and constructed rings in
  `tests/items/better-route/` (its README lists them). `ch-app`'s
  `tests/fracture_offer.rs` holds the preview's `fracture_offer`: absent
  without four fracturable modifiers, on an item already fractured and
  with the orb blocked; its odds, targets and simulator label; the routes
  that fracture first, *Preview Route <n>* previewing one; and the route
  order unchanged. `tests/better_route.rs` holds the guiding view's
  `proposal`: none after an aimed hit, an unexpected change, an unknown
  remainder or with nothing better; raised by a windfall from a grab or
  the screen; never switching the route by itself
  (`proposal_never_switches_by_itself`); `switch_route` starting the
  chosen route on the item now and refused without a proposal or for a
  route it does not offer; `keep_route` and the next outcome clearing it;
  the costs leaving the base price out, and the cost off comparing by
  chance alone. Its items are constructed (`tests/items/README.md`,
  `quiver-better-route.txt`). The page's `src/app.test.ts` draws the
  offer and the proposal from the fixtures and checks each button's
  command, beside `no_fracture_offer_draws_nothing_baseline` and
  `no_proposal_draws_nothing_baseline`; `src/cost.test.ts` holds the cost
  total on its own line, the label and basis off it, the words Rust wrote
  in order (`cost_line_reads_rusts_words_baseline`) and the proposal's
  totals on their own lines. jsdom does no layout, so
  `scripts/cost-line.mjs` measures the lines in headless Edge (§ "Command
  reference"). The view fixtures `craft-better-route` and
  `cost-better-route` show the proposal in the browser preview, and
  `craft-reroll-choice`, `craft-swap-refused` and the `cost-*` views on
  the same items gained `fracture_offer`. The design pass over the three
  surfaces loads the app's own brief, `apps/crafting-helper/PRODUCT.md`
  (above), and is recorded in
  [`design/review-1-0-2-fracture.md`](design/review-1-0-2-fracture.md).
- **Forgemarks and Bloodmarks (1.0.4, Forgemarks since 1.0.5).** The rules
  are the spec's § "Marks as recovery" and, since 1.0.5, § "The last-resort
  mark" and § "A Bloodforged target", modelled in `slot_model.py`
  (`tests.test_crafting_helper_slot_model`); the cases are
  `ch-engine/tests/items/slots/marks-cases.json` and
  `last-resort-cases.json`, which `tests/slots.rs` runs through the engine
  (`marks_cases_match_the_model_file`,
  `last_resort_cases_match_the_engine`).
  `ch-item`'s `tests/mods.rs` reads the owner's two amulet copies
  (`fixtures/real/amulets-magic-bloodmark-advanced.txt` and
  `amulets-magic-bloodforged-advanced.txt`) and three sword copies
  (`two-hand-swords-magic-upgrading-forgemark-advanced.txt`,
  `two-hand-swords-magic-forgemarks-advanced.txt` and
  `two-hand-swords-magic-forgemarks-forged-advanced.txt`), reads the Greater
  and the Perfect Forgemark by their assumed wording
  (`greater_and_perfect_forgemarks_read_by_the_assumed_form`), and pins that
  any other wording is reported
  (`an_unknown_mark_wording_is_reported_not_guessed`). `ch-data`'s
  `tests/bloodforged.rs` holds each class's Bloodforged list, with no
  weight. `ch-engine`'s `tests/marks.rs` holds what a mark is to the slots
  and the odds, `tests/mark_routes.rs` the recovery mark and the forge, the
  offer and the guide, beside `marks_off_never_plans_a_mark_step_baseline`,
  `tests/last_resort.rs` the last-resort mark beside
  `last_resort_off_plans_as_before_baseline`, and `tests/bloodforged.rs` a
  Bloodforged target. `ch-watch`'s `tests/matcher.rs` holds the hover bound
  (`a_step_that_adds_one_modifier_settles_a_newly_landed_hybrid` and its
  refusals) and that an item with a mark is unreadable
  (`an_item_with_a_bloodmark_is_unreadable_on_hover`,
  `an_item_with_a_forgemark_is_unreadable_on_hover`,
  `an_item_with_an_unknown_mark_is_unreadable_on_hover`). `ch-app`'s
  `tests/marks.rs` holds both offers, their acceptance, the warnings, the
  risk line, both costs, the watch line, a mark on a grabbed item and the
  picker's Bloodforged group; the page's
  `src/app.test.ts` draws them. The view fixtures `craft-mark-offer`,
  `craft-mark-step`, `craft-forge`, `craft-last-resort-offer`,
  `craft-last-resort-step`, `craft-forge-awaited`,
  `craft-bloodforged-target` and `grab-unknown-mark` show each in the
  browser preview.
- **Planning without an item, and a base to finish it (1.0.6).**
  `ch-engine`'s `tests/planned_item.rs` builds every base type of the data
  as an item (`every_base_in_the_data_builds_a_planned_item`), plans one
  like a grabbed white one (`a_planned_item_plans_like_a_grabbed_white_one`)
  and holds which kinds of bought base have a route. `ch-app`'s
  `tests/imaginary.rs` drives `plan_base` through `App`, beside
  `nothing_planned_leaves_the_start_view_unchanged_baseline`: the routes,
  chance and cost of a planned base, no guide on it
  (`an_imaginary_item_cannot_start_a_craft_and_says_why`), the bought base
  keeping the targets with none of its own ticked
  (`a_bought_base_keeps_the_targets_and_ticks_none_of_its_own`), a refused
  grab in between, the grab after that as before
  (`the_grab_after_that_ticks_its_own_mods_as_before`), and nothing saved
  or logged (`an_imaginary_item_is_never_saved_or_logged`). The two
  `tests/trade.rs` hold the searches for several base types, for any and
  for a base to finish a craft against literal queries, beside
  `one_base_queries_are_unchanged_baseline` and
  `trade_one_base_links_are_unchanged_baseline`; that a base type's name
  opens only a link the app built
  (`trade_open_base_opens_only_a_link_the_app_built`); and the two links
  the owner opened on the site, byte for byte
  (`trade_craft_start_links_are_the_two_checked_on_the_site`). No test
  contacts the site. The page's `src/craft/plan-base.test.ts` and
  `src/trade/trade-panel.test.ts` render the view fixtures
  `craft-imaginary`, `craft-imaginary-targets`, `trade-craft-start`,
  `trade-several-bases`, `trade-any-base` and `trade-any-none-fits`.
- `tests.test_crafting_helper_mechanics_doc` reads
  [`crafting-mechanics.md`](crafting-mechanics.md): its headings, a
  source for every entry, and since 0.1.4 every guide fact labelled
  community guide, documented or not established
  (`test_guide_facts_are_labelled`).
- `ch-app`'s `tests/fixtures.rs` (`fixtures_are_current`) writes the
  views under `fixtures/views/` and `fixtures/app-settings/` and
  `fixtures/catalogue.json`, the overlay's and the screen watch's views
  made with the fake shell and the fake screen backend, ticks driven by
  the test, and fails when a file differs. After a deliberate change, regenerate them with
  `CH_FIXTURES=1` before `cargo test --manifest-path
  apps/crafting-helper/Cargo.toml -p ch-app --locked --test fixtures`, and
  review the diff. The page's tests render each one.
- `tests.test_crafting_helper_guard` reads the files only: no clipboard
  watching (no clipboard listener, viewer or sequence number) and no
  keyboard polling in any Rust source; no `navigator.clipboard` in the UI
  outside its tests; no input sent, no game access and no network but the
  shared `ep-net`, reached only from `src-tauri`; the window in front and
  a window's title read in the glue's `game_window.rs` alone (with a
  positive control that it does); the quest tracker's `qt-screen` and
  `qt-capture` walked as the app's own code (no input sent; their two
  window-lookup names allowed in `qt-capture`'s `win.rs` alone), and
  `qt-capture` taken only by the glue and `ch-watch`'s tests; no file
  written by `ch-watch`'s library; no Tauri plugin but the
  global shortcut, single instance and opener; two web addresses in the
  Rust sources, Craft of Exile's and the trade search's, each once, in
  `ch-app` (`CRAFT_OF_EXILE_URL`, `TRADE_SEARCH_URL`), the opener named and
  called once in the glue and registered without its link handler, and no
  command taking an address or a path (`open_craft_of_exile`,
  `open_trade_search` and `refresh_trade_leagues` take only the app
  state, `open_trade_base` that and a base type's name); the one request beside GitHub's, one hour of GGG's exchange
  data (`web.poecdn.com`): `ep-net`'s `EXCHANGE_HOST` and
  `EXCHANGE_PATH_PREFIX` pinned and defined once outside tests, and
  `ep_net::fetch_exchange_hour` named by the glue alone, once, and by no source of the quest tracker, the
  waystone roller or `ep-update`; no address, `window.open`, change of
  `location`, new-window link or opener command in the pages, and the
  bridge declaring each of the first three commands once, taking
  `Record<string, never>`, and `open_trade_base` once, taking
  `{ base: string }`; the pinned CSP, the three windows'
  capabilities and the overlay window's settings; one version everywhere
  (`ch-item`'s included); every member crate but `ch-item` taking its
  package keys and external dependencies from the workspace; and every
  package already in the quest tracker's locks but `minisign-verify`. The
  one workspace pin the quest tracker's workspace lacks, `toml` (for the
  blueprint files), must be a version its `Cargo.lock` already holds.
- The item parser's own tests and fixtures are described in
  [`crates/ch-item/README.md`](../../apps/crafting-helper/crates/ch-item/README.md).
- `ch-data`'s `tests/data.rs` joins the owner's five real items (the
  parser's `fixtures/real/`) to the data and checks the anchored odds
  (`ring_life_exalt_odds_match_the_weights`); the rest of its items are
  constructed in the test. Its `tests/limits.rs` holds
  `item_affix_limits` to the table (`rare_limits_are_three_and_three`),
  a Contempt emotion's extra slot
  (`contempt_adds_a_slot_on_the_other_side`) and the base implicits that
  raise or lower a side, with their sign
  (`an_implicit_raises_or_lowers_a_side`), over items whose implicit
  lines come from the data's base rows. `ch-blueprint`'s `tests/format.rs` reads the
  files under `tests/fixtures/valid/` and `tests/fixtures/invalid/` and
  checks each error's line and column, the one-crafted and jewel rules
  among them (0.1.4: `crafted-twice.toml`, `crafted-repeat.toml`,
  `jewel-grades.toml`, `fracture-currency.toml`), and reads the spec's
  facts table against the fact ids `relies_on` may name
  (`facts_match_the_spec_table`). `ch-data`'s `tests/isolation.rs` (0.1.4)
  holds an add its exclusions make certain, or certain not to hit, without
  weights, beside a weighed pool that keeps its percent
  (`a_weighed_pool_keeps_its_percent_baseline`), and `tests/hybrid.rs`
  (0.1.4) a hybrid prefix beside its plain family on `ch-item`'s
  constructed crossbow (`crossbows-rare-hybrid-physical.txt`): one
  modifier, one prefix slot.
  `ch-engine`'s `tests/engine.rs`
  covers route choice and outcomes, and the listed-order baseline: the
  retired `fill-desecrate-exalt`, kept as a test blueprint under
  `tests/items/gear/fill-desecrate-exalt/`, still names a plain Exalted
  Orb and still rejects a rare with one target; `tests/state_order.rs`
  covers state order over its `test-state-*` blueprints; `tests/seeds_gear.rs`,
  `tests/seeds_jewels_weapons.rs`, `tests/seeds_v2.rs` and (0.1.4)
  `tests/seeds_guides.rs` walk each shipped blueprint on a hit and a miss
  path, over the item texts under `tests/items/` (each folder's
  `README.md` says which are real and which constructed), and
  `seeds_guides.rs` each guide blueprint on a start it refuses too
  (`<id>_start_refuses`: a weak magic prefix, or a rare with the wrong
  modifier count); `seeds_gear.rs` also holds that a ring with three flat
  damage targets has no room for the Breach modifier
  (`a_ring_with_three_flat_targets_has_no_room_for_the_breach_modifier`);
  `tests/rules.rs` (0.1.4) holds the guides' route rules
  over test blueprints under `tests/items/rules/`, each beside a
  baseline: a jewel offered the plain Exalted Orb where a ring keeps the
  Perfect one, `weak-magic-start` on magic boots with T3 movement speed at
  item level 82 and not with T2, a certain removal before a gamble, and an
  essence swap's odds, side and order; `tests/fracture.rs` (0.1.4) the
  Fracturing Orb's odds and outcome, the modifier count conditions and a
  desecration on a full side, over constructed boots in
  `tests/items/fracture/`;
  `tests/last_desecration.rs` holds the last-target desecration on the
  shipped state-ordered blueprints, over the owner's belt and its later
  states under `tests/items/last-desecration/`: the last target on a
  rare with no desecrated modifier is desecrated and revealed
  (`the_last_target_on_an_undesecrated_rare_is_desecrated`), a wrong
  reveal is taken off with Omen of Light and the bone used again
  (`a_wrong_reveal_is_lit_off_and_desecrated_again`), an item with a
  desecrated target and one with two targets missing keep their route,
  and no pool or a blocked Necromancy omen falls back with the reason
  (`a_last_target_outside_the_desecration_pool_falls_back_with_why`,
  `a_blocked_necromancy_omen_falls_back_with_why`); and
  `tests/shipped.rs` validates and resolves every file under
  `blueprints/`. After editing a blueprint, run `check_blueprints` (above)
  and the `ch-engine` tests: [`blueprints.md`](blueprints.md).
- **The slot model and the parity test.** The state-ordered rules are
  written down in
  [`docs/models/crafting-slots-spec.md`](../models/crafting-slots-spec.md)
  first (the decision:
  [`docs/adr/0001-crafting-helper-route-design.md`](../adr/0001-crafting-helper-route-design.md)),
  then modelled from the spec alone in `tools/crafting_helper/slot_model.py`.
  `tests/test_crafting_helper_slot_model.py` holds the model's baselines
  (an Exalted Orb with no side omen can take the prefix slot a 2P/1S craft
  still needs; the listed `fill-desecrate-exalt` names a plain one there
  and rejects a rare with one target; an uncertain removal keeps its
  file-order place, `test_uncertain_removal_keeps_file_order`) and its
  targets (every case projects as recorded, the spec's invariants hold,
  each with a control, and a certain removal goes first,
  `test_certain_removal_goes_first`, since 0.1.4). The
  model owns
  `apps/crafting-helper/crates/ch-engine/tests/items/slots/cases.json`,
  each case an abstract item, its targets and what each state-ordered
  blueprint must preview on it; `ch-engine`'s `tests/slots.rs`
  (`every_case_projects_as_the_model_records`) builds a constructed item
  per case and asserts every expectation, beside a negative control that
  a changed expectation is reported. A disagreement is settled by the
  spec, never by editing `cases.json` to match the engine. A new
  state-ordered blueprint is held to the model only once the model's
  `BLUEPRINTS`, an expectation in every case and `tests/slots.rs`'s list
  of the four (`V2`) name it; the two from the guides (0.1.4) are not
  among them, since they use only rules the cases already pin, and
  `ch-engine`'s `tests/seeds_guides.rs` pins them instead. Two cases
  (0.1.4) cover Certain removals first: `rare-certain-removal-first` and
  its control, `rare-uncertain-removal-keeps-order`. The last-target
  desecration (0.1.2) is in
  the spec's § "The last-target desecration" and the model's
  `BLUEPRINTS`; a case may name the sides with a desecration pool
  (`desecration_pool`, both when absent), and four cases cover it beside
  the changed expectations of the 2P/1S rares: a rare with a desecrated
  target (unchanged slam), a body armour missing a prefix with a suffix
  pool only (slam), a revealed unwanted desecrated modifier (Omen of
  Light, then the bone again) and the 2P/1S rare with Omen of Sinistral
  Necromancy blocked (as before the rule). The parity test does not
  compare odds or Fallback lines.

**Refreshing the modifier data**: copy `apps/crafting-helper/data/`
somewhere outside the checkout, run `py -3 -m tools.crafting_helper.poe2db
fetch`, then `extract`, `check`, and `diff <the copy>
apps/crafting-helper/data` to read what changed. What each command does and
refuses is the research note's
[Data extractor](crafting-helper-research.md#data-extractor). Then refresh
the trade stat ids (below), since `trade_stats check` refuses a file whose
modifier ids are not the class files'.

**Refreshing the trade stat ids** (after a data refresh, or when the trade
site changes its stat list): `py -3 -m tools.crafting_helper.trade_stats
fetch` (one request, into the cache outside the checkout), then `map`
(offline; prints the coverage per class and every modifier whose stat ids
differ from the file it replaces: read each, as the site can give one
stat's old text to another) and `check`, then the `ch-data`
and `ch-app` trade tests, whose anchors move with an id. The rules and the
last coverage are the research note's
[Trade stat ids](crafting-helper-research.md#trade-stat-ids).

**Changing the icon**: `src-tauri/icons/source.png` is the one source.
Regenerate the icon files with
`npm --prefix apps/crafting-helper exec tauri icon apps/crafting-helper/src-tauri/icons/source.png -- --output apps/crafting-helper/src-tauri/icons`,
delete what it writes beyond the files `src-tauri/tauri.conf.json`'s
`bundle.icon` names (plus `64x64.png` and `icon.png`), then run
`cargo clean --manifest-path apps/crafting-helper/Cargo.toml --release -p crafting-helper`
before `npm --prefix apps/crafting-helper run release`: an incremental build
can keep the old `icon.ico` in the exe (seen for the waystone roller).

**Cutting a release.** A release is the annotated tag
`crafting-helper-v<version>` on the tip of `main`. The version is the one in
`apps/crafting-helper/`'s `package.json`, `package-lock.json`,
`src-tauri/tauri.conf.json`, the workspace's `Cargo.toml`,
`crates/ch-item/Cargo.toml` (which writes its version literally) and
`Cargo.lock` (every workspace member: the crates under `crates/`,
`ch-watch` included, and `crafting-helper`; the quest tracker's `qt-screen`
and `qt-capture` are in the lock by path but are not members, and keep
their own version). These must agree, and "Release notes" below needs a
`### <version>` section for it:

1. Bump the version in those files (build once so `Cargo.lock` follows),
   and write the version's release notes. Land both on `main` through a
   pull request.
2. On an up-to-date `main`:

   ```sh
   py -3 -m tools.crafting_helper.release check            # every version agrees; the notes exist
   py -3 -m tools.crafting_helper.release notes 0.1.0      # the release body, as it will read
   py -3 -m tools.crafting_helper.release cut --push       # tag HEAD and push the tag
   ```

   `cut` refuses uncommitted changes to tracked files, a HEAD that is not
   the tip of `origin/main`, and a tag that already exists here or on the
   remote. Without `--push` it only creates the tag and prints the push
   command.
3. The pushed tag starts `.github/workflows/crafting-helper-release.yml`. It
   checks the tag against the files, builds with Rust 1.98.1 and Node
   24.19.0 on a Windows runner, signs the exe with the release key, and
   creates a **draft** release. The draft holds the built `Crafting
   Helper.exe` as `Crafting.Helper.exe` (GitHub stores a space in an
   asset name as a dot), `Crafting.Helper.exe.minisig` (the signature the
   app checks before it installs an update), `SHA256SUMS.txt` (both
   names' hashes), the same exe as `crafting-helper.exe` with its own
   `crafting-helper.exe.minisig` (signed under that name, for 0.1.x
   copies, which look up only those names; every release from 0.2.0
   carries them) and the body from step 2. Without
   the `TAURI_SIGNING_PRIVATE_KEY` secret the sign step fails the run and
   no release is made ([`docs/app-updates.md`](../app-updates.md)).
4. Open the draft on GitHub, check it, publish it, and tick "Set as the
   latest release". The workflow never publishes.

To rebuild a tag, for a failed run or a lost asset, run the workflow by
hand (Actions › Crafting Helper Release › Run workflow) with the tag. If the
release already exists, only its assets are replaced.

## Known limitations

- **Nothing of 1.0 or of the game's patch 1.0.1 was tried in the game.** The
  rules come from GGG's
  patch notes (1.0.1's as copied by another site, since GGG's own post did
  not load), poe2db and, where the text says so, Craft of Exile 2's
  simulator; none was measured in game, but for what the owner's amulet
  showed of one Bloodmark and the owner's sword of two Forgemarks (below),
  and the screen reader has not been run on a screenshot of a 1.0 tooltip (its real-shot set is from
  2026-10-29). What no source answers, what the app does meanwhile and the
  cheapest check for each are in [`patch-1-0.md`](patch-1-0.md) and
  [`patch-1-0-1.md`](patch-1-0-1.md), both § "Not established".
- **The names of the seven new classes are poe2db's.** The text the game
  prints after `Item Class:` for Tower Shields, Crest Shields, Targes, One
  Hand Swords, Daggers and Traps, and the word its tooltip shows for any of
  the seven, are not established; `Two Hand Swords` is measured (the owner's
  copied sword, 2026-12-22). The app expects poe2db's plural in the copy
  and its singular on the tooltip (`Tower Shield`). If the game writes
  another name, a grab of that class is refused as unknown until one string
  in `ch-item` is changed.
- **A jawbone on One Hand Swords, Two Hand Swords, Daggers and Traps is
  documented, not seen** (`jawbone-new-weapons`). Since 1.0.2 the six bone
  routes cover these four classes and Jewels, as the Chaos reroll routes
  have since 1.0.1; before, they left them out. Every desecration there
  resolves to a jawbone. Until 1.0.7 that rested on the owner's word; now it
  rests on the notes of the game's patch 1.0.1, which say that the three lord
  omens work on swords, traps and daggers. Those omens act only on a
  desecration, and poe2db's text gives a jawbone for any rare weapon. No
  desecration on these classes has been seen in the game. That a grab of
  these classes is read at all rests on the class names above, which no
  copy from the game has confirmed; the tests build their items from
  poe2db's names. The three shield classes are in every route the old
  Shields class was in. The catalyst route covers Amulets, Rings and,
  since 1.0.2, Jewels with the Refined catalysts, but not Belts: the
  documented reading is that a plain catalyst adds quality to a ring or
  amulet only, so a Belt would rest on a link it contradicts.
- **The Chaos reroll routes rest on simulator readings and statements,
  not on crafts in the game** (since 1.0.1). That the Chaos Orb's new
  modifier may be of the removed one's family and never of a family that
  stays (`chaos-replacement-family`), that every class can be fractured
  (`fracture-any-class`) and that the Fracturing Orb picks each modifier
  it can fracture equally (`fracture-equally-likely`) are the simulator's,
  not measured in game; that the new modifier lands on either side with a
  free slot (`chaos-replacement-side`), that an annulment takes each
  modifier it may take equally (`removal-equally-likely`) and that a rare
  jewel holds two and two (`rare-jewel-two-two`) are not established. The
  Risk lines, the split shares and every reroll chance rest on them. A
  jewel's reroll shows `odds unknown` with the reason, as its pools have
  no weights. The routes are proven by the engine's walks and the model's
  cases over constructed items, with no craft taken in the game.
- **A swap currency on its own family is refused on the simulator's word**
  (since 1.0.1). GGG's notes and poe2db's item text do not say what a
  Perfect or corrupted essence, an alloy or a liquid emotion does on an
  item that already holds a modifier of its family; Craft of Exile 2
  refuses it before any removal, and by the owner's rule of 2026-12-21 a
  simulator result counts as the game's behaviour. The helper follows it,
  one value per kind, and says so on the route; it stays labelled
  `simulator (Craft of Exile 2), not measured in game`. If the game
  instead takes that modifier for certain, the helper misses a certain
  swap; that behaviour is built and tested, and an in-game result changes
  one value ([`patch-1-0.md`](patch-1-0.md) § "Not established",
  "Settled by the owner's simulator rule"). Perfect Essence of the Infinite, which the simulator did
  not refuse, is aimed by no route.
- **Off the Chaos reroll, a swap currency waits for a certain removal**
  (since 1.0.2). Every state-ordered route but Fractured essence swap
  carries the safe swap; the six that do not reroll take it only where
  its removal can take no target, and not where an unrevealed modifier
  waits for the same target. That is our rule on craft order, not a game
  fact. Since 1.0.7 the Crystallisation omens make such a state much more
  common on these routes: one side with something to take, no target
  that can go and no unrevealed modifier is enough. Its certainty rests on the
  side its removal comes from (`essence-full-side-removal` without the omen,
  and with it `side-crystallisation`, documented for a Perfect essence, and
  `crystallisation-special-essences` for a special one, simulator (Craft of
  Exile 2), not measured in game); a removal before it is split into outcomes
  by `removal-equally-likely` (not established); and the conflict and
  crafted-modifier refusals (`swap-family-refused`, `crafted-second-refused`)
  are the simulator's, as on the Chaos reroll routes.
- **The route's chance is a model of the route, not a simulation.** It
  follows the state-ordered route's next-step choice through every hit,
  miss and loop, with each step's rough chance, so it inherits every
  assumption those rest on (above and below). The recommendation's "a
  failed attempt counts as starting again on a like item" is our rule for
  comparing the two routes, not a fact about the game. A listed route's
  chance is unknown, and so is any route that can reach a step whose odds
  are unknown (a jewel's pools, a desecration, or a slam beside the
  modifier a missed reveal leaves). The chance counts no cost; the average
  cost is its own line (only with *Show average cost* on, off by default),
  and its limits are below.
- **The fracture offer's odds are a simulator reading** (since 1.0.2).
  That the Fracturing Orb picks each modifier it can fracture equally
  (`fracture-equally-likely`) is Craft of Exile 2's, not measured in
  game, so the offer's odds, each target's share and a fracture column's
  gamble say so under *How the odds are counted*. Which modifiers the
  orb's pool leaves out rests on the same readings as the route's
  fracture step (an unrevealed modifier, simulator; the count leaving
  unfracturable ones out, not established). Since 1.0.3 the Mark of the
  Abyssal Lord counts and is in the pool (`abyss-mark-fracturable`,
  simulator (Craft of Exile 2), not measured in game): if the game never
  picks it, the odds the app shows beside the mark are too low for the
  targets.
- **A better route is proposed only where both chances are known**
  (since 1.0.2). A craft on a listed route never gets a proposal: a
  listed route's chance is unknown, so nothing can be called more likely
  or cheaper than finishing it. Nor does a craft whose remainder can
  reach a step with unknown odds, nor one after an unexpected change (the craft asks to
  plan again instead, and ending it shows the fracture offer when it
  fits). "Harder" is the start weight at the floor in force, so a target
  with a default or unknown weight never makes an aimed gain a windfall.
  The comparison counts a failed attempt as starting again on a like
  item and leaves the item's base price out; both are our rules, not
  facts about the game, and the proposal says so. The overlay shows
  nothing of the proposal; the status line says one is waiting in the
  helper's window.
- **An item from before 1.0 may hold a modifier the data no longer has**, as
  1.0 reworded or removed some (a crossbow's flat critical hit chance, a
  jewel's critical spell damage). Such a modifier is shown as copied but
  matches nothing, so the odds of a step that adds to its item are unknown.
  How 1.0 shows it on an old item is not established.
- **Reading the item from the screen was measured in one live session.**
  How the tooltip looks, where it draws and what OCR reads of it were
  measured on the owner's screenshots (2026-10-29: 2560 x 1440
  fullscreen and 1920 x 1080 windowed, HUD scale middle, UI text size
  medium), then in the game in Live 1 (2026-10-29, the exe built from
  commit `0ca9d7f8`, a rare belt on `fill-desecrate-exalt`, a route
  retired in 0.1.1; the research
  note's
  [Item tooltip on screen](crafting-helper-research.md#item-tooltip-on-screen)
  § "Live 1"). There the app's copy of the window read the client as
  2560 x 1440 physical pixels, the crafted belt hovered with nothing used
  read `unchanged`, another item read `another item`, and an Exalted Orb's
  miss was read from the screen and applied about 1 s after the tooltip
  changed, with no grab; a grab after it logged `craft: grab matches the
  screen` and did not apply the outcome a second time. The time from hover to outcome as the player sees it,
  and what the watch reads while Alt is held, were not observed (neither
  has a timestamp of its own). Only that one resolution, at HUD scale
  middle and UI text size medium, ran live; another display scale,
  resolution, HUD scale or text size has not been tried live, and the
  `watch: game window` and `watch: minute:` lines are what to read there.
- **The watch's cost while guiding.** In Live 1, with the game in front
  and no tooltip in view, a minute held 61 to 98 copies at 3.2 to 5.0 s
  busy, about 50 ms for a copy and its locating; with tooltips hovered,
  the busiest minutes were 82 copies, 19 OCR reads and 7.9 s, and 73
  copies, 13 OCR reads and 8.1 s, so up to about 8 s of copy and OCR in a
  minute, on one machine. With the game not in front, a minute counted no
  copies. With the watch off it counts none by inference: the first minute
  line after the switch counted 2 copies and the next 0, and the line
  gives no time per copy, so placing those 2 before the switch is an
  inference, not a measurement (the research note's § "Live 1",
  watch-off). A slower machine has not been measured.
- **What the watch cannot read** it calls unreadable and asks for a grab:
  a modifier the data has no modifier for, on the tooltip or on the item
  the step was shown on (the quarterstaff's `of the Parasite` suffix in
  the shots), an unrevealed desecrated modifier (a row of glyphs OCR reads
  nothing of), a fractured modifier (in no shot), a Forgemark or Bloodmark
  not yet forged (in no shot either), new values that fit two
  tiers, a name colour far from every rarity's, an item with no base
  type, and a tooltip reaching the bottom edge of the game's window, where
  it may be cut off (only the bottom edge is checked). A unique item is in
  no shot. With Alt held, OCR lost some values in the shots: hover without
  Alt, as the watch line says. When the reason lies in the item being
  crafted (a modifier the data does not know, or a tier that cannot be
  told on an item whose own copy has an unrevealed or fractured modifier, or
  a Forgemark or Bloodmark on it), hovering differently cannot help, and the
  line says `Can't read the item (<reason>): grab the item after each
  step.` instead.
  **A hybrid modifier's summed line** cannot be read either. Where a
  hybrid (two lines under one modifier, such as increased Physical Damage
  with Accuracy) shares a line with a plain modifier on the item, the
  plain tooltip may show one line with the two values added up (not
  measured), which no tier accounts for. Since 0.1.4 the watch refuses a
  read (unreadable, as for a value that fits two tiers) when two different
  modifiers on the read carry two lines of a hybrid the base can roll and
  at least one of them is not on the item before the step with the same
  tier and values: only then can a summed line hide in it. Since
  2026-12-21 a
  pair one of whose modifiers is held unchanged reads too when no tier of
  the hybrid holds that modifier's values and none of its ranges on that
  line reaches zero: the unchanged line can neither hide a sum nor be the
  hybrid's line alone. A desecration revealed as plain Life beside a held
  105% increased Armour on a body armour (whose Armour and Life hybrid
  tops at 42%) reads as the change; beside a held 40% it is still refused
  (`a_revealed_desecrated_life_prefix_beside_a_held_armour_prefix_reads`,
  `a_held_armour_prefix_inside_the_hybrids_range_still_refuses_a_new_life_line`,
  over `ch-item`'s constructed `body-armours-rare-revealed-desecrated.txt`,
  from the owner's item of 2026-12-21). Since 1.0.4 a hybrid the item
  before the step already holds, read with the same values, is that hybrid
  even when its lines also fit two plain modifiers: Evasion 41% and Life 42
  on a body armour used to be refused on every hover
  (`a_held_hybrid_whose_lines_fit_two_plain_modifiers_reads_unchanged`,
  `a_step_beside_a_held_hybrid_reads_as_that_steps_change`). A hybrid a
  step newly lands is settled by what that step can do: where the step can
  add one modifier, the reading as two plain ones is dropped
  (`a_step_that_adds_one_modifier_settles_a_newly_landed_hybrid`). **That
  assumes you took the step shown**: had you added two modifiers instead,
  the hover could read them as the hybrid. A grab reads the item itself. A
  new hybrid is still refused after a step that can add two (Omen of
  Greater Exaltation) or one with no such bound (a transmutation, an
  alchemy, a desecration, a reveal), and so is one held beside a plain
  modifier with one of its lines and values: grab the item, or hold Alt.
  It never reads
  one as another item. An item that already held such a plain pair, with
  the same values, (an attack weapon with increased Physical Damage and an
  Accuracy prefix, an armour with a defence and Life or Mana, a caster
  with spell damage and Mana) reads as before; a step that rerolls the
  pair's values (a Divine Orb) is refused. The narrow case where both
  sums stay inside their tiers reads as unchanged, and the refusal reuses the ambiguous-tier wording rather
  than naming the hybrid; grab the item after a step that may have added
  one. Eight of the ten
  plain equipment shots read as their item's copy and the rest unreadable,
  never another item.
- **A requirement line whose first word OCR breaks** is placed by what
  follows its colon (`Level` and its value, then attributes). A rare
  Utility Belt whose requirement line OCR broke so (the owner's shot 13)
  reads as the belt's copy on that screenshot, and in Live 1 the crafted
  belt hovered with nothing used read `unchanged`. If OCR breaks the
  first word of a requirement line that also reads an `(unmet)` (an
  attribute the character does not meet), the line is not accounted for
  and the item reads as unreadable, never as another item; whether the
  game draws that word on the tooltip at all is not established. Why OCR
  broke the word on shot 13 alone is not established either.
- **Quality or a socket added during the craft** does not stop the watch:
  after 1.0.7 those lines are accepted even when the item was grabbed
  without them. In 1.0.7 and before, an item grabbed without quality read
  as unreadable once it had some. A rune socketed during the craft adds a
  line the grabbed item does not have, and the watch does not allow for it:
  grab the item after each step then.
- **Another item of the same base** with the same modifiers and tiers
  looks like the item being crafted: the watch tells items by base type,
  rarity and explicit modifiers (ids and tiers), not by the values it
  rolled. Hover only the item you are crafting.
- **The overlay can cover the tooltip.** A tooltip under the overlay is
  not read (the watch line says to move the overlay in Settings or grab
  the item); the game draws the tooltip beside the hovered item, often at
  the window's left edge, so choose a place clear of where you hover.
- **The overlay does not hide under the game's panels**, has no drag or
  edit mode and no scale setting: its place is one of the six in Settings,
  and its size is fixed.
- **Exclusive fullscreen is not supported** and was not tried: run the
  game windowed or borderless. Copies of the borderless window were never
  black for the quest tracker; should ten copies in a row come back black,
  the watch says `Can't copy the game's window: grab the item after each
  step.`
- **The game's window is known by its title**, `Path of Exile 2`
  (measured with the waystone roller, 2026-10-28). Another window with
  exactly that title, in front, would be taken for the game.
- **A craft is not saved.** The item, the targets, the craft's blocked
  changes, the guide and its history live in memory: quitting the app ends
  the craft, and the next start begins with nothing grabbed.
- **The crafting engine's limits** show in the craft window:
  - **Odds are unknown on jewels and for desecrations.** Every
    desecration (it only adds an unrevealed modifier; the reveal decides
    whether it becomes a target) and every side on which a modifier that can
    roll has no real weight give `unknown` with the reason. Since 1.0.1
    every ordinary pool but the jewels' has a weight for every tier,
    poe2db's or Craft of Exile 2's; the jewels' 16 pools have none from
    either source (both give every jewel modifier 1), so a jewel's add is
    unknown. An add is still known on such a side when the modifiers without
    a weight cannot roll (one of their family is on the item), and still
    certain when only the target can. A step's odds are one try's rough
    chance; the route's chance (above) chains them, never a simulation.
  - **Known odds use poe2db's weights and Craft of Exile 2's, neither
    measured in the game.** Of the 5,947 equipment tiers that kept
    their text, name and level in 1.0, 5,943 showed on poe2db on 2026-12-17
    the number they had on 2026-10-28, and on 2026-12-24 none of those numbers
    had moved: that fits poe2db not having refreshed them, and it fits
    weights the game did not change. For the rings' and amulets' modifiers of
    the game's patch 1.0.1 it is the first, since its notes say they changed;
    for the rest which it is is not established.
    The 1,330 tiers poe2db shows only its placeholder for take Craft of
    Exile 2's weight, which that site credits to community-gathered data.
    Where both sites weigh a tier they agree on 5,817 of 5,891; 41 of the
    other 74 are the ones the patch notes explain, and the last 33 are on
    Daggers (next). On the three shield classes 375 of 389
    rows equal the old Shields weights; on the body armours of all three
    attributes, both Swords and Traps nothing checks them. 85
    rows, a flat 500 on every tier of a modifier, may be the site's default
    and are flagged, and a chance that counts one says `estimate`.
    An add's odds, a reveal's estimate with
    an ordinary target, the route's chance, the Blocker line and the trade
    panel's weights all name the weights they count
    ([ADR 0002](../adr/0002-crafting-helper-weight-sources.md)).
  - **On Daggers the two sites disagree on 33 of 157 tiers** (since 1.0.7).
    The helper counts poe2db's number, by its rule that a real poe2db weight
    stays unless patch notes back another; which is right is not established.
    Against Craft of Exile 2, poe2db gives added cold damage 0.8 times the
    weight (10 tiers), added fire damage 1.125 times (9), added lightning
    damage 1.1 times (10) and the level of all Melee Skills half (4).
    [`weight-comparison.md`](weight-comparison.md) lists them.
  - **How often Cast Speed rolls on rings is not established** (since 1.0.7).
    The notes of the game's patch 1.0.1 say 25% more often on rings and
    amulets. Craft of Exile 2 moved the amulets (800 to 1000) and left the
    rings at 1000, and poe2db has no weight for either. The helper keeps 1000,
    the only number a source gives. At 1250, our own sum, an empty rare ring's
    chance of a life modifier would be 12.00% instead of 12.09%.
  - **A flux's chance leaves out the tier, but for a Void Flux on a cold
    resistance.** It is the chance that the flux converts a resistance you
    can spare. Since 1.0.3 a Void Flux whose spare resistances are all
    cold of a known tier counts the chaos tier each becomes
    (`void-flux-cold-tiers`, simulator (Craft of Exile 2), not measured in
    game, 20 tries per tier: cold T8 becomes chaos T6, T7 T5, T6 T4, T5
    and T4 T3, T3 and T2 T2, T1 T1). One that lands below the target's
    floor is a miss, and where every one would, the state-ordered routes
    do not plan the flux and say why. How the other fluxes, and a Void
    Flux on fire or lightning, map a tier is not recorded, and where the
    value falls inside the new tier was not checked. Whether a flux counts
    a modifier of several resistances, or whether its pick can fall on a
    fractured resistance beside one it can alter, is not established:
    with either on the item the odds are unknown. A flux leaves a
    fractured resistance unchanged (since 1.0.3, simulator (Craft of
    Exile 2), not measured in game: 20 of 20). Since 1.0.2 the
    state-ordered routes flux too, and, where the tier is not counted,
    count a flux that lands below the target's floor as a hit: the route
    assumes the new modifier reaches the floor. A flux that
    may turn a target leaves the route's chance unknown, since what that
    miss leaves (a turned modifier at a tier not established) is not
    followed. A fractured resistance is never what the route's flux turns;
    beside one the step's odds are unknown. Fractured essence swap plans no
    flux (since 1.0.2; whether it should is the owner's open question).
  - **A reveal's chance is an estimate** (since 0.3.0). It rests on three
    facts that are not established, each named in the odds: that one
    option is always an exclusive modifier while the class has one on
    that side at the item's level (`reveal-exclusive-row`: the wiki's
    observation and a community count of 563 ring reveals, which also
    found two exclusive options about one time in seven and three about
    one in a hundred; the estimate leaves those out); that the other
    options are drawn like
    an Exalted Orb over the side's ordinary modifiers, independently and
    with the exclusive ones left out (`reveal-ordinary-exalt-weights`);
    and that the exclusive modifiers are equally likely
    (`exclusive-weights-unknown`: their real weights are unknown and
    uneven, poe2db's 1 being a placeholder). Omen of Abyssal Echoes counts
    as one reroll taken only when no target is offered; a lord omen's
    narrowing of the exclusive option and a bone's effect on the number
    of exclusive options are not counted. Since 1.0.2 an Ancient bone's
    Minimum Modifier Level of 40 is counted on the ordinary options, a
    fourth fact that is not established (`ancient-bone-reveal-level`),
    named in the odds when it moves them. The item text does not say
    which bone made an unrevealed modifier, so the estimate assumes the
    bone the route names for the desecration: an Ancient one only while
    you block the class's Preserved bone. If you desecrated with an
    Ancient bone and nothing is blocked, the estimate is the Preserved
    bone's; a blueprint that names a bone itself is not followed either
    (none of the shipped ones does). The
    estimate looks like any other known chance in the craft window and
    the overlay, its basis saying it is an estimate; routes do not use it
    to choose a step.
  - **The affix limits are assumed**: Magic 1 prefix and 1 suffix, Rare 3
    and 3, Rare jewel 2 and 2, one more on the other side with a Contempt
    liquid emotion, and one more or one fewer on a side for each base
    implicit that says so: Dusk Ring and Dusk Amulet one more prefix and
    one fewer suffix, Gloam Ring and Gloam Amulet the reverse, Distorted
    Amulet one fewer suffix, Twisted Amulet one fewer prefix (poe2db's base
    rows in the shipped data, fetched 2026-12-24;
    [`crafting-mechanics.md`](crafting-mechanics.md) § "Item basics"). The
    Magic and Rare limits are documented (poe2db's item text, the spec's
    `magic-slots` and `rare-slots`), the jewel and Contempt ones are the
    owner's; none is measured from the game, and every state-ordered route's
    slot accounting and the target choices' greying rest on them. How the
    game writes a base's limit implicit in a `Ctrl+Alt+C` copy is not
    measured either (no copied item has one): the app reads it in the form
    of the data's line, `+1 Prefix Modifier allowed` or `-1 Suffix Modifier
    allowed`, and `ch-data`'s `tests/limits.rs` builds its items that way.
  - **The last-target desecration rests on the data's level and pool.**
    Whether the class has a desecrated modifier on the target's side at
    the item's level is read from the shipped data (every equipment
    desecrated modifier is level 65 there), not measured; nor is what
    share of a reveal's options a normal-pool target gets, which is why
    the rule offers any target on a side with a pool and the reveal's
    chance is only an estimate (above). That a reveal on a side with no
    exclusive modifier offers ordinary ones is the wiki's observation
    (`necromancy-without-pool`). The Necromancy and Abyssal Echoes omens are assumed active
    before use (`omens-active-before-use`, now all nine state-ordered
    routes').
  - **The fractured essence swap rests on statements, not measurements**
    (since 0.2.0). That a Perfect or special essence on a full side
    removes from that side (`essence-full-side-removal`) is the
    simulator's reading since 1.0.1, not measured in game; that each
    modifier it may take is equally likely (`removal-equally-likely`) is
    what community guides and the owner say, not established and not
    measured (that it never takes a fractured one is documented since
    1.0); that the
    removal may take an unrevealed desecrated modifier is a result for
    Essence of Hysteria and Swift Alloy (simulator (Craft of Exile 2), not
    measured in game) and is taken to hold for the other essences and
    alloys. A liquid emotion's step on a jewel does not name what it
    removes and has no Survival line, even where it could take an
    unrevealed modifier. The Survival line's chance and the annulment's
    chance of sparing the essence's modifier rest on them. Since 1.0.2
    the route also aims a Perfect essence (or another essence) at its own
    modifier, a target only that essence adds (below). What the route plans
    after an annulment that took the essence's modifier is the engine's
    reading; the Python slot model has no `fractured-essence-swap` blueprint,
    only abstract chains of its side-only recovery and of the essence's
    desecrated take (1.0.2, below), worked by hand.
  - **The side-only recovery rests on facts that are not established**
    (since 1.0.2). On a state-ordered route, when an essence swap's
    removal takes a target, or the side annulment that frees a full side
    for the desecration does, the route annuls that side only (Omen of
    Sinistral or Dextral Annulment where the other side holds a target, a
    plain annulment otherwise, Omen of Light for a desecrated modifier)
    and adds the lost target again; the chance, the uses and the cost
    count that loop. It rests on `removal-equally-likely` (not
    established), `essence-full-side-removal` (the simulator's),
    `side-annulment`, `light-removes-desecrated`,
    `one-crafted-one-desecrated` and `fractured-not-removed`; it does not
    rest on `full-desecration-same-side`, since no state-ordered route
    desecrates a full side. A lost target no step adds again ends the
    attempt. Listed routes do not follow a miss: their chance stays
    unknown. The preview still shows each step hitting and re-plans from
    the item after a miss.
  - **An essence swap may take the revealed desecrated modifier**
    (`essence-takes-desecrated`, since 1.0.2). That a Perfect or special
    essence's removal may take a revealed desecrated modifier, as likely as
    any other non-target on its side, is the owner's account, not
    established and not measured. The route chance and the uses follow
    that take; the preview, the step's Risk line and the next step still
    show the one take the projection picks. On the owner's Talisman
    (Freezing fractured, Mercenary's revealed), the take leaves the
    prefixes full, so the route annuls one with Omen of Sinistral
    Annulment before it desecrates, and when that annulment takes the
    essence's modifier the step `essence-crystallised` adds it back with
    the same essence and Omen of Sinistral Crystallisation: the route is
    certain, with Perfect Essence of Ice used 1.25 times on average. That
    the Crystallisation omens act on a Perfect essence this way is
    documented (`side-crystallisation`); on the special essences it is a
    simulator result, not measured in game
    (`crystallisation-special-essences`).
  - **A target only an essence or an alloy adds** (since 1.0.2; an alloy's
    since 1.0.7). The modifiers a Perfect or special essence adds that no
    class pool holds (93 over 20 classes since 1.0.7, seven on Talismans;
    the 13 new ones are Bloodbound Essence's and Essence of the Sanguar's,
    from the game's patch 1.0.1), and the alloys'
    own (122 over the 27 classes other than Jewels), can be chosen, one per
    craft of either kind, under *Added only by an essence or alloy*. Only a
    swap of that essence or alloy places one: the `swap` step of the eight
    routes with a safe swap (only the essences until 1.0.7, and then only on
    `fractured-essence-swap`), on the six that add only where its removal is
    certain. While one is missing the crafted place is kept for it, so an
    ordinary target that only a swap currency could still add at its floor
    may leave a route unable to finish. Not a target:
    Essence of the Abyss (its mark is its own mechanism), Essence of the
    Breach (its modifier arrives fractured), Perfect Essence of the Infinite
    on Amulets (three outcomes, aimed by no route), and four entries whose
    lines equal a pool modifier's, so an item line of theirs cannot be told
    apart (Perfect Essence of Sorcery on Staves and on Wands, Perfect
    Essence of Enhancement on Amulets, Perfect Essence of Alacrity on Foci).
    Nor are five of the alloys' entries: Mystic and Prismatic Alloy on
    Staves and on Wands, whose lines equal a pool modifier's, and The
    Runefather's Alloy on Talismans, which has no value in the data.
    The data carries no tier, weight or affix name for them: the tier is
    one, named after the essence or alloy, and the affix name the item's
    header shows for one is not established, so a pasted item
    joins such a line by its values. The screen watcher does not know these
    lines and reads an item holding one as unreadable. There is no trade
    search for one: the trade site's stat list, as shipped, has no id for
    it, and the panel lists it under *Not searchable on trade*.
  - **The tier join is measured on five items.** The tier the engine
    derives from poe2db's levels equalled the game's `Tier:` on all 18
    modifiers of the owner's five real items, on the data of 2026-10-28. On
    the 1.0 data 16 of them still join, at the same tiers
    (`real_fixture_tiers_equal_game_tiers`); 1.0 reworded or removed the
    other two. The items were copied before 1.0, and a class or modifier
    none of them carries has not been compared.
  - **A blueprint cannot branch into another**, and steps resting on a
    mechanic not established (most flux tier mappings, rune sockets) are
    kept and said so in the blueprint file's `notes`, which the craft window
    does not show; rune steps and a listed route's catalyst steps are manual.
  - **Which kind a modifier is, is read for rings, amulets and jewels only,
    and the quality on an item is not read** (since 1.0.7; before, neither
    was). The kind comes from poe2db's tags in the class data. What follows:
    - The number of catalysts is always the count from 0% to 20%, so on an
      item that already has some quality it is too high.
    - That count was taken with Flesh Catalysts at seven item levels (1, 20,
      40, 60, 75, 82, 100) and is used for every catalyst. An item between
      two of them takes the higher level's count, and the step's details say
      so (`counted at item level 82, not at this item's 76`).
    - The item text the game copies at 20% quality has not been read. If it
      shows a modifier in a way the helper cannot match to the one before, a
      copy taken between the catalysts and the exalt may be read as the
      exalt's result.
    - The favour (`catalysing-favour`), the count
      (`catalyst-quality-per-use`) and that the omen works together with
      Omen of Sinistral or Dextral Exaltation (`catalysing-with-side-omen`,
      each tried) are simulator results, not measured in game. More than 20%
      quality is not counted, and no route pairs the omen with Omen of Greater
      Exaltation.
    - Jewels get no such step on the general routes: no jewel modifier has a
      known weight, so nothing says what a favour is worth. Belts take no
      catalyst. `jewellery-catalyst-exalt` still covers jewels, and says
      that its odds count no favour there; on a ring or an amulet they do.
    - A route uses one orb grade for all its slams with catalysts. The
      trade panel's *base to finish the craft for* is worked out without
      them: it asks only whether a route exists, which they do not change.
  - **Lord omens are for weapons, rings and amulets only** (since 0.2.0).
    Since 1.0.7 One Hand Swords, Two Hand Swords, Daggers and Traps are among
    the weapons, because the notes of the game's patch 1.0.1 name them.
    A desecration on any other class, belts and quivers included, names
    no lord omen; that belts and quivers take none is our reading, not
    established (`lord-omen-classes`). That a lord's omen and a
    Necromancy omen both apply to one desecration is a community guide's
    statement, not measured (`lord-with-side-omen`).
  - **A Crystallisation omen is used only where it makes a swap certain.**
    Since 1.0.7 the eight routes with a safe swap, and the
    `essence-crystallised` step of `fractured-essence-swap`, name one where
    it keeps the removal off every target; `gloves-crit-melee` uses Omen of
    Dextral Crystallisation with Essence of Hysteria at a fixed step. No
    route names one that would only lower a risk: with a target that can go
    on each side the Chaos reroll still takes the plain swap with the
    lowest loss. That the omens act on Essence of Hysteria and the other
    special essences as they do on a Perfect essence is simulator (Craft of
    Exile 2), not measured in game (`crystallisation-special-essences`,
    reviewed 2026-12-23), and the step's odds say so. The tries used the older
    essences: that Bloodbound Essence and Essence of the Sanguar behave the
    same, with an omen and beside a modifier of their family, is our reading
    of poe2db's text, which describes them in the same words. A liquid
    emotion takes no omen there, by the site's own list. A swap whose omen
    leaves it only a Forgemark or Bloodmark to take rests on
    `swap-removal-takes-mark`. The simulator took the mark in every such try with Essence of Hysteria and
    Swift Alloy (2026-12-24); a Perfect essence was not tried, and the step
    still says not established.
  - **One crafted modifier per item is checked on the blueprints, not
    on the item**, but for one left by Essence of the Breach or a Liquid
    Contempt (since 1.0.1 the app knows those by their line, and offers no
    crafted currency beside one). Since 0.5 an item holds at most one
    crafted modifier (an essence's of any grade, a special essence's, a
    liquid emotion's or an alloy's). Every shipped blueprint places at most
    one, and the check refuses one that places two with no annulment or
    Chaos Orb step between them, or repeats a crafted step on a miss. That
    is a plausibility check: the removal between two crafted steps may take
    another modifier. A crafted modifier the item already had before the
    craft is known by the word `Crafted` in its copied header (measured from
    the owner's paste of 2026-12-22), and a Perfect or corrupted essence, an
    alloy or a liquid emotion is refused beside it; an essence on a Magic
    item is not checked that way, so a route may still offer one there.
    What the game does then was not tried here; the outcome is classified
    from the item as usual.
  - **A whittle is taken only where it is certain** (`whittling-mod-level`,
    a simulator result). One lowest level among the modifiers that are not
    fractured, every level known, no Forgemark or Bloodmark on the item, and
    the one that goes not wanted. Since 1.0.7 a fractured modifier of a lower
    level no longer rules it out (`whittling-skips-fractured`), and where the
    other side holds the item's lowest level, Omen of Sinistral or Dextral
    Erasure keeps the whittle to the blocked side (`whittling-with-erasure`,
    each omen tried beside Omen of Whittling, 200 of 200).
    All three are simulator (Craft of Exile 2), not measured in game. The
    modifier the orb adds may land on either side and is not shown in the
    preview, so a later step's chance, a Fracturing Orb's among them, leaves
    it out.
  - **Alloys count as the crafted modifier.** The 0.5.0 patch notes have
    an alloy add a crafted modifier by replacing one already on the item,
    and an item holds one, so an alloy's modifier is the item's one
    (`alloy-counts-as-crafted`, documented). `boots-runic-ward` keeps its
    Sovereign Alloy and drops the post's Essence of Horror for it, and
    `weapons-alloy-budget`, built on two alloys, was retired.
  - **What the Fracturing Orb counts is partly open** (rewritten for
    1.0.1). That it needs four modifiers it can fracture, on an item with no
    fractured one, and never takes a desecrated one is documented. That an
    unrevealed modifier is never taken is the simulator's (Craft of Exile
    2), not measured in game (`unrevealed-unfracturable`). That neither
    counts towards the four (`fracture-count-excludes-unfracturable`) is
    how the app reads the text, not established: if the game counts them,
    the app refuses an orb that would have worked, and says what it left
    out. Since 1.0.3 the Mark of the Abyssal Lord counts towards the four
    and may be picked like any other modifier (`abyss-mark-fracturable`,
    simulator (Craft of Exile 2), not measured in game; the guides' claim
    that it is never picked, `abyss-mark-unfracturable`, is refuted). If
    the game never picks it, the app offers the orb where only three count
    and its odds beside the mark are too low for the targets.
  - **Greater and Perfect Forgemarks are read by an assumed wording**
    (since 1.0.5). How the game copies a plain and an Upgrading Forgemark
    is measured (the owner's sword, 2026-12-22); that the bare `Forgemark`
    is the plain grade's is inferred from the sword's item level, 24: by our
    reading of poe2db's minimums, a Greater Forgemark cannot be put on an
    item below item level 35, nor a Perfect one below 50. `Greater
    Forgemark` and `Perfect Forgemark` are Craft of Exile 2's words, not
    seen in the game. If the game writes one in words the helper does not
    know, the grab is refused with the line. A higher grade that copied as
    the bare `Forgemark` is caught in part. On an item above item level 64,
    where the currency of a plain one does not work (Craft of Exile 2, not
    measured in game; not a Jewel, whose Raw Bloodstone has no such limit by
    our reading), a bare `Forgemark` has an unknown grade: its outcome is
    `odds unknown`, no target is left to it, and the item panel asks you to
    report the line. At item level 64 or below, or on a Jewel, it is not
    caught: the mark would be read as a plain one, and what the forge can
    give it would be counted for the plain grade. Right after a mark step for
    a higher grade such a grab is called an unexpected change; on an item you
    bring with the mark on it, nothing says so.
  - **A mark in an unknown wording refuses the item.** Nothing is planned on
    it, and the message quotes the line and asks you to report it.
  - **A Forgemark on a Rare item, or put on a desecrated or crafted
    modifier, has not been copied** from the game: every measured one sat on
    an ordinary modifier of a Magic item. The recovery offer marks just such
    modifiers; it rests on the owner's account that a mark keeps nothing of
    what it replaced.
  - **Only Rithva's Bloodmark copy is measured** (the owner's amulet,
    2026-12-22). The copies of Komaki's, Eldra's and Sevira's vials are
    read by the same form, with their own names; if the game writes one
    differently, the grab after the mark step is refused as an unknown mark.
  - **What an Upgrading Forgemark becomes is not shown.** Its text does not
    say which modifier it stands for, so on an item you grab its outcome is
    `odds unknown`, and it is never counted as a target. Sanguar Resin,
    Thread and Oil, which leave one, are in no route. They can be blocked by
    name. The notes of the game's patch 1.0.1 say that Forgemaster Challenge
    items change with them; what that means for a route is not established.
  - **An item with a Forgemark or Bloodmark cannot be read by hovering**,
    nor can the result of a mark or forge step: grab the item. Once forged,
    it holds a fractured modifier, which a hover does not read either.
  - **Bloodforged odds are unknown.** No weight is known for any
    Bloodforged modifier, and nothing says they are equally likely, so what
    a Bloodmark becomes, and a route to a Bloodforged target, show `odds
    unknown`. Beside a Bloodforged modifier already on the item an add's
    odds are unknown too: what it keeps out of the pool is not established.
    Whether the bench charges anything is not established either, so no cost
    is counted for it.
  - **Which Bloodvial gives which modifier on an amulet is a simulator
    reading** (`bloodforged-vial-split`, simulator (Craft of Exile 2), not
    measured in game, 2026-12-22). For Spellslinger, Sigil of Power and
    Blood Ground, which the app takes from either vial, poe2db's tags name
    one alone; with that one blocked the app still offers the other.
  - **One Bloodforged modifier has been copied from the game** (`Grants
    Skill: Unleash`). If another is written differently from poe2db's text,
    the grab after the forge says that it could not be read and quotes the
    modifier, its name and its lines, to report: the craft is then called
    neither done nor failed, unless another target left to the same forge
    was missed.
  - **A last resort's miss ends the craft.** What comes instead is fractured
    and holds the slot for good, and nothing on the item can be marked again
    (documented, and what the simulator does; not measured in the game).
    Desecrating such an item, or giving it a Perfect essence, still works in
    the simulator; the app plans nothing after the forge.
  - **With two Forgemarks on one side, a last resort's chance is one mark's
    only**: that of the first in the item's order that can become the
    target, as if it were forged alone. The other mark's own chance is not
    counted, so the number can be a lower grade's while a higher one sits
    beside it. With two targets left to one forge the chance is unknown.
  - **A last resort is not offered where a side's only unwanted modifier is
    a desecrated one**: Omen of Light is its way out, and with that omen
    blocked the route is stuck instead. Nor is it offered for the Chaos
    reroll's own gamble, whose odds the route already shows.
  - **The app does not count a Forgemark or Bloodmark among the four
    modifiers a Fracturing Orb needs**, and leaves it out of the odds. That
    is how the app reads GGG's text, which asks for four fracturable ones,
    not something seen in the game: Craft of Exile 2 does count such a mark,
    and never picks it (`bench-mark-unfracturable`; which kind of mark was
    tried is not recorded). If the game counts it, the app refuses an orb
    that would have worked.
  - **Marks are offered on seven state-ordered routes only, and only while
    guiding**: no planning control or setting turns them on (choosing a
    Bloodforged target turns the last resort on), listed routes
    never use one, and neither do the two routes built around a fractured
    modifier (`fractured-essence-swap`, `chaos-reroll-fracture-first`),
    because nothing beside a fractured modifier can be marked.
  - **Most of what the mark steps rest on was not tried in the game.**
    Measured are one Bloodmark and two Forgemarks, copied before and after
    one forge each. That the place is freed at once, that a mark can be lost
    and the item level limits are the simulator's (Craft of Exile 2), not
    measured in game. Which kind of mark was on the item when it was lost
    there is not recorded, so the chance to lose a Forgemark is assumed to be
    the same; that a swap
    currency's removal can take one (`swap-removal-takes-mark`) was tried in
    the simulator with Essence of Hysteria and Swift Alloy only, and is
    counted for every swap currency.
  - **Two routes were retired with 1.0**: gloves with critical damage and
    the Time-Lost jewel with a larger radius
    ([`blueprints.md`](blueprints.md), "Retired with 1.0"). The gloves
    route ships again since 1.0.2, aimed at the modifier only Essence of
    Hysteria adds on gloves; the jewel's stays retired. The
    three-on-one-side jewel no longer takes its liquid off, so its other
    side has room for one target, and the flat attack damage ring has room
    for two flat damage prefixes, not three.
  - **A desecration on a full side** (`full-rare-desecration-rescue`)
    assumes the Necromancy omen makes the desecration take its random
    modifier from that side (`full-desecration-same-side`, simulator (Craft
    of Exile 2), not measured in game: Sinistral Necromancy removed a
    prefix in every try), each one equally likely (`removal-equally-likely`,
    not established); its
    odds are that removal's and leave out the reveal's own chance.
  - **The blocker advice names desecrated modifiers only, and the app
    does not read the reveal screen** (since 0.2.0). The Well of Souls
    shows three modifiers to choose from, which the app never sees (the
    screen watch reads item tooltips alone), so the reveal step's Blocker
    line is advice given before the reveal: if the target is not offered,
    take one of these if it is. Its candidates are the class's desecrated
    modifiers on that side at the item level; an ordinary modifier a
    reveal may also offer (`reveal-offers-base`, not established) is never
    named, since which ones is not known. Each candidate's gain is the
    engine's reading that a revealed modifier's families leave the exalt's
    pool (the same reading the blocker blueprints rely on), not measured;
    the chances are the step odds' usual rough figures. A listed-order
    route gives no advice and keeps its written miss transition.
  - **The tier relaxation lowers one target, to one currency's tier.** It
    is proposed only when no route exists, lowers exactly one target's
    floor to the tier an unblocked essence, alloy or liquid emotion adds
    it at, and only when a route through that currency then exists; it
    never raises a floor or lowers two targets together, so a list that
    would need two lowered gets no proposal.
  - **The state-ordered routes rely on facts that are not established**
    or that rest on the simulator alone. Each of the nine names them in its `relies_on` (and since 0.2.1 every
    listed blueprint with a side-omened exalt names `open-side-landing`
    too, below), by their id in the spec's facts table
    ([`crafting-slots-spec.md`](../models/crafting-slots-spec.md)
    § "Facts"); community guides or Craft of Exile 2's simulator state
    them, or they are inferred, and none was measured in the game. "The first four" below are
    `close-a-side`, `essence-desecrate-double-slam`,
    `magic-augment-essence` and `rare-clean-then-slam`: Omen of Greater
    Exaltation with a Sinistral or Dextral Exaltation omen adding both
    modifiers on that side (`greater-with-side-omen`, the first four and
    `weapons-physical-generic`), Greater Exaltation needing two free
    slots (`greater-needs-two-free`, the same and
    `body-armours-single-prefix`), an exalt or augment with no side omen
    landing on the open side when the other is full (`open-side-landing`:
    the first four, `weapons-physical-generic`'s augment and
    `body-armours-single-prefix`'s isolating Greater exalt, and since
    0.2.1, when the app stops naming a side Exaltation omen on an exalt
    whose other side is full, every blueprint with a side-omened exalt,
    listed ones included: `amulets-resist-spirit`, `boots-runic-ward`,
    `caster-cast-speed`, `fracture-first`, `gloves-crit-melee`, `jewellery-catalyst-exalt` and
    `rings-flat-attack`), Whittling taking the lowest modifier level
    (`whittling-mod-level`, the first four, `chaos-reroll` and
    `chaos-reroll-fracture-first`), the Necromancy and Abyssal
    Echoes omens needing to be active before use (`omens-active-before-use`,
    all seven since 0.1.2's last-target desecration, 0.1.4 and 0.2.0), and
    what Sinistral Necromancy does on a class with no desecrated prefixes
    (`necromancy-without-pool`, `essence-desecrate-double-slam`'s alone
    among them: the last-target desecration is never offered without a pool,
    so it does not rely on it). The two listed guide blueprints of 0.1.4
    name theirs too: `fracture-first` relies on `omens-active-before-use`,
    `abyss-mark-fracturable` (since 1.0.3, in place of the refuted
    `abyss-mark-unfracturable`), `unrevealed-unfracturable` and
    `fracture-count-excludes-unfracturable` (both since 1.0.1) and (0.2.1)
    `open-side-landing`, and `full-rare-desecration-rescue` on
    `omens-active-before-use`, `necromancy-without-pool`,
    `removal-equally-likely` and `full-desecration-same-side`. The
    state-ordered `fractured-essence-swap` (0.2.0) relies on
    `essence-full-side-removal`, `essence-takes-desecrated` (1.0.2),
    `crystallisation-special-essences` (1.0.2, for its
    `essence-crystallised` step), `removal-equally-likely` and
    `omens-active-before-use`; the listed `gloves-crit-melee` names
    `crystallisation-special-essences` too (1.0.2), for Essence of
    Hysteria with Omen of Dextral Crystallisation. Since 1.0.7 the eight
    blueprints with a `swap` step rely on that fact as well, and it,
    `whittling-mod-level` and `catalysing-with-side-omen` are labelled
    simulator (Craft of Exile 2), not measured in game, in place of not
    established. Since 1.0.7 the first four and the two Chaos reroll routes
    also rely on `whittling-skips-fractured` and `whittling-with-erasure` for
    their whittle, and on `catalysing-favour`, `catalysing-with-side-omen`
    and `catalyst-quality-per-use` for their slams with catalysts, all
    simulator results too. Since 1.0.2
    `magic-augment-essence`, `weapons-physical-generic` and
    `body-armours-single-prefix` name `alchemy-two-two` for their
    `alchemy` step, and `close-a-side` and `rare-clean-then-slam`
    `chaos-replacement-family` and `chaos-replacement-side` for their
    `chaos` step, and since 1.0.3 `chaos-only-fractured-adds`. Since 1.0.3
    the eight blueprints with a flux step (`close-a-side`,
    `rare-clean-then-slam`, `essence-desecrate-double-slam`,
    `magic-augment-essence`, `body-armours-single-prefix`, the two Chaos
    reroll routes and the listed `amulets-resist-spirit`) name
    `void-flux-cold-tiers`. The two Chaos reroll routes (1.0.1) end as
    `rare-clean-then-slam` does and name its facts and the lord omens'
    (`lord-with-side-omen`, `lord-omen-classes`), and their own:
    `removal-equally-likely`, `essence-full-side-removal`,
    `family-excludes`, `chaos-replacement-family`, `chaos-replacement-side`,
    `swap-family-refused`, `crafted-second-refused` and
    `rare-jewel-two-two`; `chaos-reroll-fracture-first` adds the Fracturing
    Orb's `abyss-mark-fracturable` (since 1.0.3), `unrevealed-unfracturable`,
    `fracture-count-excludes-unfracturable`, `fracture-equally-likely` and
    `fracture-any-class`. That nothing removes a fractured modifier and
    that a desecrated one cannot be fractured left these lists in 1.0.1:
    1.0's own text documents both. The craft window does not show
    `relies_on`: the blueprint files and [`blueprints.md`](blueprints.md) §
    "The seed blueprints" carry it. If one of them is false in the game, the
    step is still shown as the route has it, and what the currency did is
    classified from the item as usual, as a miss or as unexpected.
  - **A state-ordered preview assumes every step hits** and nothing else
    changes: no modifier lands where the step did not aim, no omen is
    wasted, and every fact above holds. A whittle's added modifier is not
    shown; a filler that closes a side is shown as "any modifier"; a later
    step's odds are read off that projected item ("if the earlier steps
    hit"), so they are rougher than the first step's. A preview longer
    than 16 steps is rejected as one that cannot finish. Since 1.0.1 a
    removal whose outcome decides the next step is the exception: the
    preview shows each outcome with its share, and the route's chance
    counts every miss and loop. The odds of an
    uncertain removal assume each modifier it may take is equally likely
    to go (`removal-equally-likely`, not established).
  - **An Orb of Alchemy's four modifiers are projected as two a side**
    (since 1.0.2, `alchemy-two-two`, not established). The game picks them
    by weight and no source states the split, so a three-and-one item is
    possible; the step's odds are unknown, and the steps after it are
    planned on the two-and-two item. The Orb of Alchemy is not used on a
    magic item, where what it keeps is not stated. A Regal Orb's or a
    plain Chaos Orb's miss, a modifier that is no target, is not followed
    by the route's chance.
  - **A Chaos Orb beside a lone fractured modifier adds and removes
    nothing** (since 1.0.3, `chaos-only-fractured-adds`, simulator (Craft
    of Exile 2), not measured in game: 200 of 200 tries). On a rare whose
    only modifier is fractured, the plain Chaos Orb step of
    `rare-clean-then-slam` and `close-a-side` is counted as an add alone,
    and so are a listed Chaos Orb's odds there. Where the add lands is
    `chaos-replacement-side`'s, not established. With two or more
    modifiers, all fractured, nothing was tried, and the step does not
    fit.
  - **A Divine Orb has no state-ordered rule** (the owner's decision of
    2026-12-19). It rerolls values and serves only a `manual` step, which a
    state-ordered route refuses with "a state-ordered route has no rule
    for a `manual` step", so no state-ordered route uses one.
- **The "looks like an item" check is the first line only.** A text is
  taken for an item when its first line starts with `Item Class: `; every
  item text the owner copied for the parser (`ch-item`'s
  `fixtures/real/`) does, but the check reads nothing else. A text that
  fails it is still shown, with the warning.
- **The hotkey reached the app with the game in front, in Live 1.** A
  `Ctrl+Alt+X` grab arrived with Path of Exile 2 in front (2026-10-29),
  as `Ctrl+Alt+W` did for the waystone roller (2026-10-28;
  [`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Item search
  box (stash and vendor)"). Whether the game binds `Ctrl+Alt+X` itself, or
  still sees it while the app holds it, was not checked. If a game binding
  stops working while the app runs, choose another hotkey in Settings.
- **A grab from the hotkey needs the copy first.** The hotkey reads what is
  on the clipboard now: press it after the game's `Ctrl+Alt+C` has copied
  the item. Pressed before, it shows whatever text was there, with the
  warning when that is not an item.
- **The refusal tone** is the waystone roller's: an 880 Hz `Beep`, with
  Windows' simple beep as the fallback. A muted "System Sounds" level or
  another output device could silence it; that was not checked.
- **English client only.**
- **The update check reads the 30 most recent releases** of the
  repository, all three apps' together; a Crafting Helper release older
  than the 30 newest is not seen. A network that needs a proxy Windows is
  not set up for, or that blocks `api.github.com`, `github.com` or GitHub's
  asset host, makes a check or an install fail with a one-line reason.
  GitHub answers at most 60 unauthenticated requests an hour from one IP
  address (GitHub's documentation, not measured here). Windows only.
- **The install needs a folder it can write.** It downloads into
  `Crafting Helper.exe.download` beside the exe and renames the running exe
  to `Crafting Helper.exe.old` (the running exe's own name, so
  `crafting-helper.exe.download` and `.old` for a copy that kept its 0.1.x
  name); in a folder the app cannot write (under
  `Program Files`, for example) the install fails at once with "the app's
  folder cannot be written", before any download.
- **The `.old` file stays until the next start.** Windows does not let a
  running exe be deleted, so the replaced exe is left as
  `Crafting Helper.exe.old` and removed by the next start, which retries
  for about 30 s while the old process ends. Until then, to roll back by
  hand: quit the app, rename `Crafting Helper.exe` away and
  `Crafting Helper.exe.old` back to `Crafting Helper.exe` (the same with
  `crafting-helper.exe` for a copy that kept its 0.1.x name).
- **An updated 0.1.x copy keeps its old name.** An update replaces the
  running file where it is, so a 0.1.x `crafting-helper.exe` stays
  `crafting-helper.exe` after updating to 0.2.0 and later; it is the same
  program. A 0.1.x copy reaches 0.2.0 or later through the legacy
  `crafting-helper.exe` asset (a copy still at 0.1.x would stop updating
  if a release left that asset out); once updated, it looks up
  `Crafting.Helper.exe` like any 0.2.0, whatever its file is called.
  Rename it by hand, or download `Crafting Helper.exe` afresh, to take
  the new name.
- **The release asset's name has a dot for the space.** GitHub stores
  `Crafting Helper.exe` as `Crafting.Helper.exe`, so a browser download
  saves that name; the program runs under either.
- **Antivirus and SmartScreen behaviour is not established.** The exe has
  no Authenticode signature, and how an antivirus treats an exe that
  downloads and renames its own file was not measured.
- **The built exe has run with the game once.** 0.1.0 is proven by tests
  with fakes (a fake shell for the clipboard, the hotkey, the browser and
  the overlay, a fake screen backend, a fake transport and loopback
  servers for updates), by the screen reader's run over the owner's
  screenshots, and by Live 1 (2026-10-29): one guided craft of a rare
  belt, its first exalt read from the screen as a miss, with the overlay
  shown at the top center over the game and hidden whenever another
  window came in front. The craft window's walks to the end of a route
  are the engine's test items (constructed ring texts), not crafts taken
  in the game. The changes made after Live 1 (whittle or annul decided by
  the app, a removal step naming its modifiers, the branch lines naming
  the next step, no route name on screen, the outcome's word said once)
  are proven by tests only, and so are 0.1.1's state-ordered routes: the
  engine's walks, the slot model and the parity test over constructed
  items, with no craft taken in the game. 0.1.2's last-target desecration
  and greyed target choices are proven the same way; the page's tests
  prove a greyed choice's disabled state and tooltip, not how it looks,
  which is for a look in the browser preview (`craft-side-full`). 0.1.4's
  four guide routes, its route rules, the trade suggestion and the hybrid
  guard are proven the same way, by the engine's walks and tests over
  constructed items and the page's tests, with no craft taken in the game;
  its spacing fixes are pinned by the declarations the page's tests read,
  not by a measured layout.
- **Craft of Exile's page is outside this project.** The button opens its
  beta address with `?game=poe2`; if the site moves or drops that address,
  the button opens whatever the site serves there until the app is
  updated.
- **Not every modifier can be searched on trade.** A modifier with more
  than one line (a hybrid, 86 of the 1,057 ordinary-pool modifiers) is not
  searchable: the trade site lists each line as a stat of its own, and a
  search by one line would also find the plain modifier with that line.
  Neither is a modifier whose text the site's stat list does not carry
  (47, such as `#% reduced Attribute Requirements`, which the site lists
  only as `increased`); the app does not guess a rewrite. Both are listed
  under *Not searchable on trade* with the reason
  ([research note](crafting-helper-research.md#trade-stat-ids)).
- **The weighted sum ranks by value times weight.** The trade site sums
  each modifier's rolled value times its weight; the app divides each
  weight by the modifier's top value (the maximum roll of the best tier
  it can have at the item level, tier 1 with none) so that a modifier
  adds at most its rarity weight and a large-valued one does not win by
  its numbers alone. A high roll of a common modifier can still outrank a
  low roll of a rare one, most of all when the rare one's floor is far
  below its best tier. The ranking is a guide, not the odds. (Until Live
  2, 2026-10-30, the weight was over the floor's minimum roll, which let a
  high roll of a commoner modifier outrank the rarer one at its floor.)
- **The trade page opens sorted by price.** The magic search's link asks for the
  weighted sum as the sort (`sort: {"statgroup.1":"desc"}`), yet in Live
  3 (2026-10-30) the trade site opened the search sorted by price;
  whether the site honours a sort carried in the link is not
  established. Click the Weighted Sum column to rank the results by
  rarity. The search for a base to finish a craft asks for no order: the
  two links of it that were opened came up cheapest first (the owner,
  2026-12-23), which is the order it relies on.
- **An imaginary item is not saved** (since 1.0.6). The item planned
  without a grab, its targets and the panel's selection last until the app
  closes. There is one at a time and no list of them, and it cannot be
  guided, since there is no item to watch.
- **One button for each base type** (since 1.0.6). Several base types give
  one button and one page each, at most 10: no source we have read shows
  the site taking two base types in one link. *Any base type* is one
  search, but for Jewels of which only some fit.
- **No empty slot is asked for** (since 1.0.6). A base to finish a craft can
  come up with no free prefix or suffix left. The site lists stats for empty
  prefixes and suffixes, but how it counts them is not established, so the
  search does not use them.
- **Unwanted modifiers are not excluded** (since 1.0.6). Naming each one
  would not fit in a link. A result can carry junk you have to remove, or a
  low tier of one of your targets, which blocks that target and still adds a
  little to the sum. Read the base's modifiers before you buy.
- **An item rolled before the game's patch 1.0.1 may read as another tier**
  (since 1.0.7). The patch raised some values on rings and amulets,
  and an item dropped before it keeps its own. A copy with the affix names
  (`Ctrl+Alt+C`) still gives the right tier. Without them only the value is
  left: 8 to 11% increased Fire Damage on a ring fits no tier any more, and
  16% increased Spell Damage on an amulet, once tier 5, reads as tier 6
  (`a_ring_rolled_before_1_0_1_keeps_its_named_tier`).
- **Some base names are not on the trade site's list** (since 1.0.6). 32 of
  our base types, counted once per class, are not in the site's item list of
  2026-12-17 (`Golden Hoop` and `Dark Staff`, for example), so a search by
  such a name may find nothing.
- **A base name with several entries uses the first** (since 1.0.6). A few
  names stand more than once in the data (`Two-Stone Ring`, by its implicit;
  some armours). Planning without an item takes the first entry, so its
  implicit, and for three body armours its modifiers, can differ from those
  of the base you buy. The routes are worked out again when you grab it.
- **The search for a base to finish a craft was checked on two links**
  (since 1.0.6), any ring and any gloves with Energy Shield (the owner,
  2026-12-23). The other classes' categories, the minimum of Armour and of
  Evasion, "magic or rare" and each item state left out but corrupted were
  read in the site's public list, not checked one by one
  ([research note](crafting-helper-research.md#trade-stat-ids)). A
  whole craft planned without an item, bought and finished in the game has
  not been tried.
- **The minimum sum is for ranking only** (since 1.0.6). It comes from the
  same kind of weights as the odds, but taken at the item level the search
  asks for, so it need not match the odds on screen, and it does not say how
  much cheaper the craft gets.
- **Magic bases can be left out although some would do** (since 1.0.6).
  Which kinds of base are asked for is tried with each pick at its floor
  alone, on a base of item level 82, or of the level asked for when higher.
  With a prefix floored below its two best tiers there, the search asks for
  rare bases only. That leaves out a magic base with a better tier of that
  prefix, and one of a lower item level, where the same tier can be among the
  two best. When the prefix is the only reason, the panel names it and the
  tier to ask for, and says so when magic bases of the lowest item level that
  fits would do as well.
- **A weight is one add's odds**, from the spawn weights the craft
  window's odds use (poe2db's from before 1.0, and Craft of Exile 2's
  where poe2db has none; "Known odds use weights from before 1.0 and from
  Craft of Exile 2" above): about 1 in N modifiers added to that side of
  that base is this one, at the floor or better. Where any modifier of
  that side has no real spawn weight, every weight on the side is a stated
  default of 1.0, tagged "default" with its reason, not a measurement: the
  weighted sum then ranks that side by how high each modifier rolled
  alone. Since 1.0.1 that is every jewel and no other class.
- **An average cost is one hour's trades in one league** (since 1.0.1).
  The prices are what the hour's trades in your league add up to, by our
  rule ([`crafting-cost-spec.md`](../models/crafting-cost-spec.md)),
  not what you will pay: the exchange's offers when you buy, and any
  other hour or league, are not in the answer. Whether one hour's volumes
  are a fair price is a judgement, not a fact. The cost itself is an
  average over many crafts, like the average tries it is built on, and
  only as good as the chance it rests on, whose label it carries.
- **A cost is shown in whole orbs** (since 1.0.5). Only the last part, in
  Exalted Orbs, is rounded, so an amount is at most half an Exalted Orb away
  from what was worked out, and one below that reads `less than 1 Exalted`.
  Each amount is rounded on its own: the steps' need not add up to the
  route's. *Breakdown* stays in Exalted Orbs, with one decimal under ten.
- **The hour asked for is one to two hours old** (since 1.0.1). The app
  asks for the latest hour that ended at least an hour before, by the
  PC's UTC clock. That margin is our judgement, not GGG's: the feed
  answered an hour 1 hour 43 minutes after its end (`measured`,
  2026-12-17) and an hour that had answered "not ready" while it ran 14
  hours after its end (`measured`, 2026-12-18, one request at one CDN
  edge), and that an edge which cached the "not ready" answer serves the
  hour once it has been over for an hour is `not established`. The probe
  did not decide between asking for the last ended hour ten minutes after
  its end and the hour before it (it asked too late to tell them apart),
  so the app takes the older hour. Where an edge still serves "not
  ready", the cost line says there are no prices and why, and the next
  open asks again.
  [`price-feed-research.md`](price-feed-research.md) has the
  measurements and what would close each open point.
- **A clock more than an hour fast must be corrected before you turn on
  *Show average cost*.** The hour comes from this computer's clock, and
  `ep-net` checks the hour against the same clock, so a clock more than an
  hour fast asks for an hour that is still running: the feed answers "not
  ready", the app shows no prices, and that answer can stay cached at
  GGG's CDN for others asking for the same hour (its headers give it a
  year; one request at one CDN edge found it replaced 14 hours after the
  hour ended, and when, or whether always, it goes is `not established`,
  [`price-feed-research.md`](price-feed-research.md) § "The probe of
  2026-12-18"). A clock up to an hour fast asks for an hour over
  by less than an hour, which no measurement here covers. The app cannot
  see a wrong clock without a second request, which it never sends.
- **The three quote currencies disagree.** An item trades against the
  Exalted, Chaos and Divine Orb in separate markets, and in the one hour
  measured (2026-12-17, Conquerors of Wraeclast) the price implied through
  the Divine Orb was a median of about 2.1 times the price through the
  Exalted Orb, over 329 items (`measured`, one hour, one league,
  [`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "Why
  pool"). The app pools the
  three by volume rather than pick one (our rule), so a price sits between
  them, weighted by where the trading was.
- **A thinly traded item's price is weak.** An item with fewer than 10
  traded in the hour is named as thinly traded, with its count (our rule:
  the threshold is ours, not the market's); its price can rest on one or
  two trades. In the hour measured, 57 of the 663 items that traded against
  a quote were thinly traded (`measured`).
- **An item with no id or no trade in the hour has no price.** Each
  catalogue item's id in the exchange data is read from its poe2db page
  (`price-ids.json`, with each page's URL and the date read); all 237 have
  one, and 7 of them were not seen trading in the one hour recorded. An
  item with no id, or with no trade against a quote with a rate that hour,
  has no price: the total leaves it out and names it, never counting it as
  free. A league with no trades in that hour has no prices at all and says
  so; the chances are unaffected.
- **The `Early Access` leagues are left out of the league list.** The
  exchange data named `Early Access` and `HC Early Access` in the hour
  measured, and the trade site's own league list of 2026-12-17 did not;
  what they are is `not established`, so the refresh never adds them.
  Private leagues (`<name> (PL<digits>)`) are left out too, and a league
  with no market in the hour asked for is not in that hour's answer, so a
  refresh adds names and never removes one.
- **The league goes stale each league.** The default (`Conquerors of
  Wraeclast`) and the four shipped leagues are the trade site's list of
  2026-12-17. When a new league starts, the refresh icon adds, for that
  run, the leagues that traded in a recent full hour of GGG's exchange
  data (since 1.0.1; the trade site's list before), once the new league
  has trades there (it is not saved: the next start offers the shipped
  four again, and your chosen league, which is saved); the default and
  the shipped list change only with a new version.
- **A saved league that ended stays chosen** until you pick another. The
  settings file saves every setting whenever one changes, so a copy that
  never chose a league can hold an older version's default, `Forbidden
  Rites`, and the app cannot tell that from your choice: it keeps the
  league and says it may have ended. A private league, or one newer than
  the list, gets the same line.
- **The local-stat rule is a reading.** Armour classes (but for Accuracy
  Rating) and martial weapons search the trade site's `(Local)` stat ids,
  the others its plain ids. This follows the site's list and the game's
  local-modifier convention and was not measured; a wrong choice finds
  the wrong items, or none.
- **The trade site's interface can change.** The search link's `?q=`
  form, the query's `count` and `weight` groups and the stat ids are the
  site's, read from its public lists and not confirmed by GGG; a change
  can make the link open an empty or refused search until the app is
  updated (Maintenance triggers). The league list comes, since 1.0.1,
  from GGG's documented exchange data, whose address or shape can change
  too; a refresh then changes nothing and a price request gives no
  prices, each saying why. The app never sends a search itself, so a broken link shows
  in your browser, not in the app.
- **The link is copied by hand.** The app writes nothing to the
  clipboard; select the link in the panel and press `Ctrl+C`.
- **0.1.3's trade panel and league list are proven by tests.** The panel,
  the link it builds and the league refresh run in `ch-app`'s tests with a
  fake shell, and the request (the exchange data's since 1.0.1) in
  `ep-net`'s against a 127.0.0.1 server; whether the trade site answers the built link as intended is
  checked in a live session, not by the tests.

## Maintenance triggers

- **The game's copied item text changing** (its first line, or the
  `Ctrl+Alt+C` binding): the "looks like an item" check in `ch-app`'s
  `grab.rs` and the parser in `ch-item`.
- **The item tooltip's look changing** (a patch that redraws its header,
  frame lines or name colours, moves it, changes its fonts or the key
  hints under it, or a new UI scale): take a new screenshot set with each
  item's copy, as the research note's
  [Item tooltip on screen](crafting-helper-research.md#item-tooltip-on-screen)
  describes, measure the boxes into `ch-watch`'s `tests/shots.txt`, and
  run the real-shot tests with `CH_TOOLTIP_SHOTS` (Working on the app)
  until each plain shot reads as its copy or unreadable again; retune the
  locator, the reader or the matcher's `INTERFACE_STRINGS` in `ch-watch`
  to get there, and fold what changed into the research note and
  [`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Item
  tooltip (on screen)".
- **A change to the quest tracker's `qt-screen` or `qt-capture`**: both are
  built into this app by path. Run `ch-watch`'s tests and its real-shot run,
  `ch-app`'s `watch` and `overlay` tests, `qt-capture`'s tests with its OCR
  self-test, and the guard (`tests.test_crafting_helper_guard`, which walks
  both crates), before the change lands for either app.
- **The game's window title changing** from `Path of Exile 2`:
  `GAME_WINDOW_TITLE` in `ch-app`'s `screen.rs` (and the waystone roller's
  own copy).
- **A game patch** that adds, removes or rewords modifiers or crafting
  items: list what it changed first, one row each with its source and date,
  and what no source answers, as [`patch-1-0-1.md`](patch-1-0-1.md) does for
  1.0.1, and check that poe2db's pages already show the patch. Then refresh
  the data with the extractor, read its `diff`, and update the spec and
  [`crafting-mechanics.md`](crafting-mechanics.md) before the engine and
  the blueprints. A patch that changes modifiers also means reading Craft
  of Exile 2's weights again for every tier poe2db shows only its
  placeholder for, once that site shows the patch, and importing them
  (`weight_overrides import`, which refuses research that no longer fits
  the data), then rerunning `coe2_weights compare` and `check` (since
  1.0.2) against the refreshed data, and mapping the trade stat ids again, which refreshes their
  fractured ids too. A new item class also needs its one string in `ch-item`'s
  `model.rs`, its tooltip word in `ch-watch`'s `matcher.rs`, a row in
  `poe2db.py`'s class table, a place in one of `trade_stats.py`'s three
  class sets and its trade category in `ch-data`'s `TRADE_CATEGORIES`. The screen watch
  matches tooltip lines against the same data, so run `ch-watch`'s tests
  (and the real-shot run where the shots are) after a refresh.
- **A data refresh**: an essence, alloy or liquid emotion renamed or
  removed breaks every blueprint that names its id, and a new crafting item
  needs a catalogue entry in `ch-blueprint`'s `catalogue.rs`. Run
  `check_blueprints` on `apps/crafting-helper/blueprints/` and the
  `ch-data` and `ch-engine` tests ([`blueprints.md`](blueprints.md)); the
  odds anchors in `ch-data`'s tests change with the weights. `extract`
  writes each class's Bloodforged list again (since 1.0.5): a new row on the
  Amulets page needs its vial in `AMULET_VIALS`, or no vial gives it. A
  refresh that
  changes a tier `weight-overrides.json` covers (poe2db giving it a real
  weight, the tier gone or renumbered) makes `ch-data` refuse the row and
  `weight_overrides check` fail: the research files are then stale. Look
  the weights up again for the new data patch, into new research files,
  and run `weight_overrides import` (Command reference); never edit the
  file by hand or drop a row to make it load. When poe2db refreshes its
  weights for 1.0, the words `pre-1.0 weights` in `ch-data`'s `odds.rs` and
  this guide's text about them go too; a class that came with 1.0 is in
  `ch-data`'s `CLASSES_SINCE_1_0` and never says them. `extract` stops on a
  modifier row without text. The one exception (since 1.0.7) is a Time-Lost
  Emerald row that poe2db shows blank, whose text comes from the same row on
  another jewel page (`BLANK_ROWS` in `poe2db.py`); the command prints that it
  borrowed it, and says when poe2db shows the text again, which is when the
  entry goes. A catalogue
  id that goes away is also dropped from saved blocked lists at the next
  start, and `fixtures/catalogue.json` and the craft window's fixtures
  change with it (`CH_FIXTURES=1`, Working on the app).
- **A patch that says how much more or less often a modifier rolls** (since
  1.0.7): poe2db may go on showing the old weight. When Craft of Exile 2 shows
  the new one, add the patch and its percentages, with the source, to
  `PATCHES` in `weight_overrides.py` after a review, and run `coe2_weights
  compare` and `weight_overrides import`. A row is taken only when the
  percentage of poe2db's weight is exactly Craft of Exile 2's; anything else
  stays a disagreement and poe2db's number counts
  ([ADR 0002](../adr/0002-crafting-helper-weight-sources.md)). **When poe2db
  catches up, those rows fail on purpose**, in `import`, in both `check`
  commands and when the app loads the data: take the change out of `PATCHES`,
  run `compare` and `import` again, and the rows are gone.
- **A new Bloodforged modifier may share its line with an ordinary or
  desecrated suffix** (since 1.0.7). The game's patch 1.0.1 brought the first
  such pairs, on shields and bucklers, and until then the reading of an item
  took a line for proof of the kind. After a refresh that adds Bloodforged
  rows, run `ch-data`'s `bloodforged` tests and read which lines are shared.
- **A data refresh or a new weight import, and Craft of Exile 2's data
  moving** (since 1.0.2): rerun `coe2_weights compare` after either, and
  `coe2_weights check` before a release; `check` fails when the shipped
  weights are no longer the ones `weight-comparison.md` describes. When
  Craft of Exile 2 publishes a new data patch (the two `json/poe2/<patch>/`
  script paths on its poe2 page change) or moves its data path, take the
  one-time snapshot again by hand into a fresh `coe2-cache` folder, with
  the requests of `weight-comparison.md` § "How to rerun" adjusted to the
  new path, then compare; a `pending` flag that turns true means the data
  or the overrides should change (step 4 there). No tool fetches the site.
- **A patch that changes slots or omens** (how many prefixes and suffixes
  a magic or rare item holds, what an Exaltation, Annulment or Necromancy
  omen does, Omen of Greater Exaltation, Whittling, an Erasure,
  Crystallisation or Catalysing Exaltation omen, how much quality a
  catalyst adds or how much the Catalysing omen favours its kind
  (`CATALYST_FAVOUR`, `CATALYST_QUALITY` and the counts in `ch-engine`'s
  `catalysing.rs`, and the counts again in `slot_model.py`), or a crafting
  item made available or unobtainable): update the facts table and the rules in
  [`docs/models/crafting-slots-spec.md`](../models/crafting-slots-spec.md)
  first, then the model (`tools/crafting_helper/slot_model.py`) and the
  cases it records in `cases.json` (`py -3 -m unittest
  tests.test_crafting_helper_slot_model`), then the engine until the
  parity test (`ch-engine`'s `tests/slots.rs`) passes. A fact relabelled
  in the table also means `ch-blueprint`'s list of not-established ids
  (`facts_match_the_spec_table` fails until they agree) and the
  `relies_on` of each blueprint that names it; a fact a session measures
  is relabelled measured there.
- **An in-game result on a swap currency's own family** (`patch-1-0.md`
  § "Not established"): a currency kind found to take the conflicting
  modifier for certain changes its one conflict value in `ch-blueprint`'s
  catalogue from `refused` to `forced`, with the fact relabelled measured
  in the spec's table and in [`crafting-mechanics.md`](crafting-mechanics.md);
  the forced behaviour is already built and tested, and
  `ch-blueprint`'s `tests/conflicts.rs`, which holds every shipped value
  `refused`, changes with it. A refusal measured in the game relabels the
  fact and changes no value.
- **A paste of an item with a Greater or a Perfect Forgemark, or with a
  Forgemark on a Rare item or on a desecrated or crafted modifier**: keep it
  byte for byte under `ch-item`'s `fixtures/real/` and record the form in
  [`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Item text
  (Ctrl+Alt+C and Ctrl+C)". A Greater or Perfect one that copies as assumed
  turns `forgemark-grade-wording` into a measured fact (the spec's table,
  `ch-blueprint`'s `NOT_ESTABLISHED`, the blueprints' `relies_on`, the words
  "assumed" here); one that differs changes the recogniser in `ch-item`
  (`vocab.rs`, `parser.rs`) first. A player's report of an unknown mark is
  the same trigger, as is a paste of a Bloodmark from Komaki's, Eldra's or
  Sevira's vial that differs from the measured form. So is a report of a bare
  `Forgemark` above item level 64 on anything but a Jewel: either a higher
  grade copies bare, or the plain currency works above 64 after all
  (`bench-mark-limits`), and which currency left the mark tells the two apart.
- **A weight for a Bloodforged modifier**, or a source for how likely each
  is: `ch-data` keeps none (`bloodforged`), and `ch-engine`'s forge odds,
  the picker's `odds unknown` and the Known limitations change with it. A
  measured result on an amulet that the vial split does not allow changes
  `bloodforged-vial-split` in the spec and `AMULET_VIALS` in `ch-engine`'s
  `bloodforged.rs`.
- **A screenshot of the tooltip of an item with a Forgemark or Bloodmark**,
  with its copy beside it: once how the tooltip draws one is measured,
  `ch-watch` can read such an item on hover instead of asking for a grab.
- **poe2db's pages changing**: the extractor stops with an error naming the
  page; see the research note.
- **Craft of Exile's address changing** (the site leaving
  `beta.craftofexile.com`, or `?game=poe2` no longer choosing Path of
  Exile 2): change `CRAFT_OF_EXILE_URL` in `ch-app`'s `craft.rs` and the
  guard's `CRAFT_OF_EXILE_URL` in `tests/test_crafting_helper_guard.py`
  together, with this guide's Privacy section.
- **The trade site changing its stat list, its search or its leagues**: a
  stat id moved, renamed or added, or a modifier's text changed, means
  rerunning `trade_stats.py fetch` and `map` (Working on the app,
  "Refreshing the trade stat ids") and the `ch-data` and `ch-app` trade
  tests; a data refresh means `map` again too, since `check` refuses a
  `trade-stats.json` whose modifier ids are not the class files'. A change
  to the search address or the query's form: `TRADE_SEARCH_URL` in
  `ch-app`'s `trade.rs` and the guard's `TRADE_SEARCH_URL` together, or
  `ch-data`'s `base_query`, with this guide's Privacy section.
- **The trade site changing its filter ids** (since 1.0.6; the lists at
  `https://www.pathofexile.com/api/trade2/data/filters` and
  `.../data/items`, read by hand on 2026-12-17): a class's category is in
  `TRADE_CATEGORIES`, the Armour, Evasion and Energy Shield keys in
  `DEFENCES`, the item states left out in `SPENT_STATES`, and the rarity and
  listing options in `StartRarity` and `craft_start_query`, all in
  `ch-data`'s `trade.rs`. Change them with the literal queries in both
  `tests/trade.rs`, the table in the research note
  ([Trade stat ids](crafting-helper-research.md#trade-stat-ids)) and its
  labels: a new id is a static reading until a link with it was opened on
  the site. The same goes when a link with no sort stops opening cheapest
  first; [ADR 0007](../adr/0007-crafting-helper-imaginary-base-search.md)
  names the fallbacks.
- **GGG's exchange data changing its host or shape** (since 1.0.1; the
  feed at `https://web.poecdn.com/api/currency-exchange/poe2/<hour>`, read
  in GGG's developer reference): a new host or path means `ep-net`'s
  `EXCHANGE_HOST` and `EXCHANGE_PATH_PREFIX`, the guard's pins,
  `price_feed.py`'s `FEED_HOST` and `FEED_PATH` and this guide's Privacy
  section together; a new answer shape (the `markets` list, a market's
  `league`, `market_pair` or `volume_traded`) means the cost spec and
  model ([`crafting-cost-spec.md`](../models/crafting-cost-spec.md),
  `cost_model.py`) and their case files first, then `ch-app`'s
  `prices.rs` (the prices) and `league.rs` (the league names). Until then
  a price request gives no prices and a refresh changes nothing, each
  with the reason, and the rest of the app works. A new quote currency, or the Exalted, Chaos or Divine Orb's id
  changing, is a change to the spec's rule before the code.
- **GGG removing old hours** from the feed, or changing how long after
  its end an hour answers: the app asks only for the hour before the last
  ended one, so it is unaffected while that hour is kept. A shorter or
  longer wait changes `ASK_AFTER_END` in `ch-app`'s `prices.rs`,
  `EXCHANGE_SETTLE` in `ep-net` and `SETTLE_SECONDS` in `price_feed.py`
  together (`tests.test_crafting_helper_price_feed` holds them equal), with
  the research note's rule and this guide's Privacy and Known limitations.
  `FEED_FLOOR` (2026-12-13 18:00 UTC) is the earliest hour this project
  measured, our floor for a wrong clock, not GGG's history; if GGG drops
  hours after it, the floor still only stops a request for an hour that
  cannot be right.
- **A new catalogue item** (a new currency, omen, essence or other
  crafting item in `ch-blueprint`'s catalogue) needs its row in
  `apps/crafting-helper/data/price-ids.json`, from its poe2db page, or
  `ch-app`'s `every_catalogue_item_has_a_price_id_row` fails: Command
  reference, "Refreshing the price ids when the catalogue gains an item".
  An item poe2db moves to another page, or whose base item id changes,
  needs the same refresh.
- **A new league** after `Conquerors of Wraeclast`: `DEFAULT_TRADE_LEAGUE`
  (the first softcore league of the site's list that is not permanent) and
  `SHIPPED_TRADE_LEAGUES` in `ch-app`'s `league.rs` (the refresh icon covers
  a run until then, once the league trades in the exchange data), with the
  tests and fixtures that name them (`CH_FIXTURES=1`) and this guide.
  Prices are read for the Settings league by its exact name, so a league
  the exchange data names differently from the trade site has no prices
  until the names agree. A new pair of names like `Early Access`, which
  the refresh leaves out, means reading what they are before adding them
  to `league.rs`'s filter or taking them out of it.
- **A dependency bump**: keep the versions equal to the quest tracker's
  (`LockedToQuestTrackerPins`); bump them together.
- **GitHub changes its API or its release flow**: the release list's
  endpoint or fields, the `/releases/download/` redirect, or its asset host;
  or the repository, the `crafting-helper-v` tag prefix or the asset names
  change. Update the shared `ep-net` and `ep-update` with
  `tests/test_app_updates_guard.py` and `tools/crafting_helper/release.py`
  together ([`docs/app-updates.md`](../app-updates.md)). A renamed exe
  keeps the legacy assets: the release workflow attaches the exe under
  every name an older copy looks up, each signed under that name, as it
  attaches `crafting-helper.exe` for 0.1.x since 0.2.0.
- **The signing key changes** (rotated or lost): follow
  [`docs/app-updates.md`](../app-updates.md) § "Rotating the key"; copies
  built with the old key cannot install a release signed with the new one.

## Release notes

### 1.0.7

The helper now knows the game's patch 1.0.1. And when an essence or an alloy
would remove one of your modifiers to make room, it looks for an omen that
sends the removal to the other side.

- **The modifiers and values are the game's 1.0.1**, read on 2026-12-24,
  and the chances follow the patch where a source shows its new weights. Most
  weights behind them are still from before 1.0, and a chance that counts
  one says so.
  - On rings, increased Fire, Cold, Lightning and Chaos Damage now roll half
    as often again, and Life Regeneration a fifth less often. Other ring
    modifiers are a little rarer when the added modifier can be on either
    side: maximum Life on a rare ring with no modifiers at item level 82 is
    about 4.8% instead of 5.0%. Where only a prefix can be added, other
    prefixes are rarer too; where only a suffix can, other suffixes are
    slightly more common.
  - On amulets, Life Regeneration rolls a fifth less often, and Cast Speed a
    quarter more often.
  - The new values are in too: more increased damage on the lower tiers on
    rings, and more Spell Damage on amulets. An older item keeps its old
    values. Copy it from the game as always and the helper still finds its
    tier.
- **Daggers have poe2db's own weights**, where the helper used Craft of
  Exile 2's until now, so chances on daggers can differ from before.
- **Two new essences.** With Bloodbound Essence, on most weapons, Critical
  Hits with the weapon inflict Corrupted Blood for 21-27% of the damage dealt.
  Essence of the Sanguar does the same for Empowered Spells on staves and
  wands, for 20-30%. You can choose either modifier as a target, in the group
  *Added only by an essence or alloy*. Their price shows once they have traded
  in the hour the helper reads.
- **A new sceptre modifier and new bases.** Sceptres can now roll the Puppet
  Master suffix, so you can choose it as a target and search for it on the
  trade site. The two new Enriched amulets are in the base lists, and so are
  the Runeforged and Runemastered bases poe2db has added.
- **Bloodvials on more items.** Bloodvial of Eldra now works on shields,
  bucklers and foci too, and Bloodvial of Komaki on sceptres. The Bloodforged
  modifiers they can become there are in the list.
- **Lord omens on swords, daggers and traps.** When you desecrate for a
  lord's modifier there, the step now names Omen of the Sovereign, the Liege
  or the Blackblooded. The plan no longer warns that a jawbone may not work
  on these weapons.
- **A plan may desecrate the other side now.** *Essence, desecrate the
  hardest, then side slams* uses its bone on the target that is hardest to
  roll. With the new chances that can be another one: on a ring wanting both
  Chaos Damage and Life Regeneration it is now the regeneration, a suffix.
- **Not certain.** The patch notes were read from a site that copies them. They
  also say Cast Speed is more common on rings, but no source shows a new
  weight, so the helper keeps the old one. On daggers, poe2db and Craft of
  Exile 2 disagree about added elemental damage and melee skill levels; the
  helper uses poe2db's. None of this was tried in the game.
- **Safer swaps with the Crystallisation omens.** A Perfect or corrupted
  essence, or an alloy, removes one modifier when it adds its own. Until now
  the helper used one only when everything it could remove was unwanted, or,
  on the Chaos reroll routes, took the smallest risk. It now adds Omen of
  Sinistral or Dextral Crystallisation when one side of the item holds only
  modifiers you do not want, so your targets cannot be removed. The step
  names the omen, tells you which modifiers can go, and counts its price.
- **For example**, on a rare ring with two prefixes you want and a suffix you
  do not, Essence of Hysteria with Omen of Dextral Crystallisation removes
  the suffix for certain. The Chaos reroll used to risk it, with a 2 in 3
  chance of losing one of the prefixes, and other routes added the modifier
  another way.
- **Only where it helps.** Where the plain essence is already safe, no omen is
  named. Where each side has a modifier you want that could go, no omen makes
  it safe and the plan is the one from before. If you do not have the omen,
  block it and you get the old route. Liquid emotions are not affected.
- **Your unrevealed modifier is looked after.** After a bone, the general
  routes no longer name an essence or alloy that could only remove the
  modifier you have yet to reveal, nor an omen that sends the removal to its
  side. Where a modifier you do not want could go instead, the swap may still
  be named, and it can take the unrevealed one. An essence's or alloy's step
  then says so: it names what can go, and its **Survival** line gives the
  chance that the unrevealed one stays and what to do either way.
- **Fractured essence swap** can use the other side's omen too, when it adds a
  lost essence modifier back and its own side holds only modifiers you want.
- **An alloy's modifier can be a target.** The modifiers only an alloy adds
  (Swift Alloy's Attack Speed on a ring, say) are in the list of targets, in
  the group *Added only by an essence or alloy*. You can choose one of that
  group per craft, because an item holds one crafted modifier.
- **More routes for those targets.** A modifier only an essence adds used to
  need the fractured essence swap. Now the general routes place it, and an
  alloy's too, where the removal cannot take a modifier you want. The Chaos
  reroll routes may also use a swap that risks one, at the lowest risk, and
  show that risk. While the target is missing, the routes keep the item's
  crafted place free for it. The trade panel still cannot search for one, and
  says which of the two adds it.
- **Safer clean-ups with the Erasure omens.** When the lowest-level modifier
  of the side you want to clear is one you do not want, but the other side
  has a lower one, the helper now names a Chaos Orb with Omen of Whittling
  and Omen of Sinistral or Dextral Erasure. That removes the right one for
  certain, where an Orb of Annulment could take a target. A fractured
  modifier with a lower level no longer stops a whittle either. If you do not
  have the omens, block them and you get the annulment.
- **Catalysts with Omen of Catalysing Exaltation**, on rings and amulets. With
  20% catalyst quality on the item, this omen makes a modifier of the
  catalyst's kind five times as likely on the next Exalted Orb. The helper now
  knows which catalyst fits your target, and where the catalysts and the omen
  make the finished item cheaper it tells you to use them: which catalyst,
  how many on average, then the orb. It compares prices to decide, so turn on
  *Show average cost* in Settings. Without prices, or with the omen blocked,
  you get the route from before.
- **The catalyst route counts the catalysts' favour.** *Rings and amulets:
  catalyst-biased exalt* used to show the plain exalt's chance. It now shows
  the higher one, and names the catalyst for your target. On jewels the chance
  stays unknown, because neither poe2db nor Craft of Exile 2 gives weights
  for jewel modifiers.
- **What this rests on.** That the omens work with the older corrupted essences
  was tried in Craft of Exile 2's simulator, not in the game; that they work
  the same with Bloodbound Essence and Essence of the Sanguar is our reading
  of their text, not tried. Also tried only in the simulator were Omen of
  Whittling with each Erasure omen, and past a fractured modifier, the
  size of Omen of Catalysing Exaltation's favour and the number of catalysts
  it takes. That an essence or alloy can take an unrevealed modifier was also
  tried only in the simulator, with Essence of Hysteria and Swift Alloy, and
  the Survival chance assumes each modifier is equally likely to go, which is
  not established. If the game does something else, please report it.

### 1.0.6

Plan a craft before you own the base, then let the helper look for a base
that already has some of the work done. The trade panel also takes several
base types, or any.

- **Plan without an item.** Pick a class, a base type and an item level in
  the craft window, choose your modifiers, and see the routes, the chances
  and, with *Show average cost* on, the costs, for a white item of that
  base. You cannot start the guide on it, since there is no item yet. It is
  kept until you close the helper and never saved.
- **A base to finish this craft.** From a craft planned without an item,
  *Find a base on trade* is the main button. It opens the trade panel filled
  with your modifiers and set to a new kind of search: a base that already
  carries at least one of them, at the tier you chose or better, and is
  worth at least as much as the hardest one, the one worth the most at the
  tier you chose. You can ask for less (*At least one of them*) or more (*Two
  or more*). The search cannot ask for that least worth when one of your
  modifiers has no number in its line, or when only some of them have known
  odds; the panel then says so.
- **Cheapest first.** The results open with the cheapest base that is good
  enough. Click the site's Weighted Sum column to see the ones with the most
  work done first. The helper does not read the results, so which one to buy
  is up to you.
- **Magic or rare, by the tiers you ask for.** The helper tries your craft
  from a magic and from a rare base with each of your modifiers at the lowest
  tier you accept, and leaves out a kind when one of those has no route. It
  does not make a magic base rare when the prefix you want on it is below its
  two best tiers. Those are the best tiers at item level 82, or at the level
  you search for if that is higher, whatever level you planned at: the search
  lists every base from its lowest item level up. So magic bases can be left
  out even though one with a better tier, or one of a lower item level, would
  do. When the prefix is the only reason, the panel tells you which tier to
  ask for to include them, and says so when lower-level magic bases would do
  as they are.
- **Grab the base you bought and go on.** Your targets are still there, as
  far as the base can take them, and the modifiers it came with are not
  added to them. Later grabs tick the item's own modifiers as before.
- **Several base types, or any base type.** Every search in the panel now
  takes up to 10 base types, with one button and one page for each, or any
  base of the class in one search. On Jewels, when only some of them can roll
  your modifiers, *Any base type* gives a button for each that can. A base
  type that cannot roll all your modifiers is greyed and says which one it
  lacks. Where the site still shows kinds of base that do not fit, the panel
  tells you which to skip.
- **Look before you buy.** The search does not ask for an empty slot and
  does not leave out unwanted modifiers. A low tier of a modifier you want
  is in the way, although it counts a little toward the sum. The panel
  reminds you.
- **What was checked.** Two of these searches, any ring and any gloves with
  Energy Shield, were opened on the trade site on 2026-12-23 and looked
  right. The other classes, a minimum of Armour or Evasion, "magic or rare",
  and leaving out mirrored, fractured, crafted and desecrated items use names
  we read in the site's own list and have not checked one by one on its
  results. How the site's sum and a tier floor each count a modifier of two
  numbers was checked on one of them, Lightning damage to Attacks on rings:
  both take their average. If a search comes up wrong or empty, please
  report it.
- The magic search and the fractured search for one base type did not
  change, and the helper still sends the trade site nothing: your browser
  opens the link when you press the button.

### 1.0.5

Forgemarks: the helper reads them from the copied item, uses them to recover
from a miss, and can offer one as a last resort when a craft is stuck. A
Bloodforged modifier can be a target, and every cost reads as one amount.

- **Forgemarks are read from the copied item.** Grab an item with a Forgemark
  on it and the helper names it by its grade and says what the forge does
  with it. The Upgrading Forgemark and the one the game writes as a bare
  `Forgemark`, taken to be the plain one, are read as the game was seen to
  write them. For a Greater and a Perfect one the wording is assumed, not
  measured. A mark in a wording the helper does not know refuses the item,
  shows you the line and asks you to report it; it is never guessed. Hovering
  still does not read an item with a mark: grab it.
- **A bare `Forgemark` above item level 64 is not taken for a plain one.** In
  Craft of Exile 2 the currency that leaves a plain one works up to item level
  64 on everything but jewels, as we read it; that was not measured in game.
  So above it the helper does not guess which grade the line is. It still
  plans with the item, shows what the forge makes of that mark as
  `odds unknown`, and asks you to report the line.
- **No Forgemark your item's level is too low for.** By our reading of
  poe2db's minimums, not measured in game, a Greater one needs item level 35
  and a Perfect one item level 50. Below that the helper does not suggest it,
  even when you blocked the grade that would fit.
- **A missed modifier can become a Forgemark, not only a Bloodmark.** The
  offer to mark a missed desecrated or crafted modifier now works on a prefix
  too, at every item level and on every class. It names the lowest grade that
  fits, and a Bloodvial only where you blocked the Forgemarks.
- **A Forgemark as a last resort.** While a craft is guided and the side your
  missing target needs is full, with every other way out blocked or able to
  take a target, the helper offers to mark one modifier you do not want and
  leave the target to the forge. It names the modifier that would be gone,
  the chance the forge gives the target and, with *Show average cost* on, the
  cost with and without it. Nothing is marked unless you press **Mark it and
  go on**, and a target already on the item at its chosen tier or better is
  never offered. A target below that tier counts as a modifier you do not
  want, so the helper may offer to mark it.
- **Every mark step warns that it is final**, and so does the forge step, in
  the warning colour. All of them say that forging finishes every mark at
  once, leaves each result fractured, and that nothing on the item can be
  marked afterwards. The offers and the mark step also say that the marked
  modifier is gone at once and what the forge puts in its place. The forge
  step adds, where a target waits for it, that the craft has failed if the
  forge does not give it.
- **What the forge gives depends on the mark.** A plain, Greater or Perfect
  Forgemark becomes a random modifier, a Bloodmark one of the class's
  Bloodforged modifiers. An Upgrading Forgemark raises the modifier it stands
  for by one tier; its text does not say which, so the helper cannot either,
  and no route uses one.
- **A Bloodforged modifier can be a target.** Pick one in the new
  *Bloodforged* group, on an item of item level 65 or above: the route marks
  a suffix for it last, after every other target. Its chance is always `odds
  unknown`, since no source gives a weight for these modifiers. On an amulet
  the helper names the Bloodvial that can give it, which is Craft of Exile
  2's answer and was not measured in game.
- **A cost is one amount.** With *Show average cost* on, a cost reads
  `1 Divine, 3 Chaos, 15 Exalted` instead of the same total in three orbs
  side by side. Only the Exalted part is rounded, to a whole orb. An orb with
  no price that hour is left out, and the detail says so. What a cost counts
  did not change.
- **For blueprint authors.** A goal, `last-resort`, and a side rule,
  `to-mark` (on a `fill` step), both for `order = "state"` blueprints. The
  placeholder `mark` now takes the lowest Forgemark grade that fits on a
  `mark` step, and the highest that can become the target on a `last-resort`
  step.

### 1.0.4

A Bloodmark offered as a way to recover from a missed reveal or a missed
essence, with its risk, its cost and the Forgemaster's Bench at the end, and
hovers that read hybrid modifiers they used to refuse.

- **Mark a missed modifier instead of removing it.** When a reveal or an
  essence leaves a suffix you did not want, the helper can offer to turn it
  into a Bloodmark. The Bloodmark keeps the suffix slot but frees the
  desecrated or crafted place, so the bone or the essence can be used again
  at once. The offer names the Bloodvial, the step that tries again, the
  chance that a later step takes the Bloodmark and, with *Show average cost*
  on, what finishing costs with it and without it. Nothing is marked unless
  you press **Mark it and go on**, and that holds for this craft only. That
  the place is freed is what Craft of Exile 2 does; it was not measured in
  game.
- **The Forgemaster's Bench is the last step, and forging is final.** Once
  every target is on the item, the route sends you to the bench to forge.
  Every Forgemark and Bloodmark on the item is finished at once as a
  fractured modifier, and nothing on it can be marked afterwards. What a
  Bloodmark becomes shows `odds unknown`: no weights for those modifiers are
  known.
- **A step that could take the Bloodmark says so first**, with the chance:
  an Orb of Annulment on an item with four modifiers takes it 1 in 4, if
  each modifier is as likely to go (not established). If it goes, the craft
  goes on without it.
- **Where it applies.** A suffix, on an item of item level 65 or above, one
  Bloodmark per item, on weapons, body armours, boots, gloves, helmets,
  amulets, rings and belts, while a craft is guided. Not on quivers,
  sceptres, foci, shields, bucklers or jewels, nor on an item with a
  fractured modifier. A missed prefix, a lower item level and a second miss
  keep Omen of Light or an annulment.
- **No Forgemark yet.** How the game copies an item with a Forgemark on it
  has not been measured, so the helper could not read it afterwards, and it
  neither plans a Forgemark nor recognises one on an item you grab.
- **Grab the item once it holds a Bloodmark.** The helper reads a Bloodmark,
  and a forged one, from the copied text. It does not trust a hover there,
  or right after a mark or forge step, and asks for a grab.
- **The helper does not count a Bloodmark among the four modifiers a
  Fracturing Orb needs**, and leaves it out of the odds. That is the
  helper's reading of GGG's text, which asks for four modifiers the orb can
  fracture; Craft of Exile 2 counts such a mark but never picks it. A
  Forgemark on an item you grab is not recognised and may be counted as an
  ordinary modifier, so the orb's count and odds can be wrong there.
- **A hybrid modifier already on the item no longer blocks the watch.** A
  body armour with 41% Evasion and 42 Life from one hybrid used to be
  refused on every hover, since the two lines also fit two plain modifiers.
- **A hybrid a step has just added reads on hover too**, where that step can
  add only one modifier. This assumes you took the step shown; a grab always
  reads the item itself.
- **An unrevealed desecrated modifier is read as the game writes it.** The
  copy names it `Veiled`; the helper took that for a modifier it did not
  know, and now counts it as an unrevealed one. The `Fractured Item` line at the end
  of a copy is known too.
- **For blueprint authors.** Two goals, `mark` and `forge`, and two
  placeholders of the same names, for `order = "state"` blueprints. A
  Bloodvial or a Forgemark currency may be named on a `mark` step only; the
  three Sanguar currencies and Bloodstone of Sevira stay refused.

### 1.0.3

The Fracturing Orb counts the Mark of the Abyssal Lord, a Chaos Orb beside
a lone fractured modifier adds without removing, a Void Flux on a cold
resistance counts the tier it lands at, and what Craft of Exile 2 shows is
taken as how the game behaves.

- **The Fracturing Orb counts the Mark of the Abyssal Lord.** The mark
  Essence of the Abyss leaves is one of the four modifiers the orb needs,
  and one it may pick. So *Fracture this item* is offered on a rare whose
  four modifiers include the mark, and shows its odds there (one target
  among the mark and three others is 1 in 4) instead of `odds unknown`.
  That is what Craft of Exile 2 does: it fractured the mark in 46 of 200
  tries (`abyss-mark-fracturable`). Not measured in game.
- **`fracture-first` still leaves Essence of the Abyss out.** The essence
  would only add a modifier the orb may pick in place of a target, so the
  route gains nothing from it.
- **Craft of Exile 2's results count as the game's.** By the owner's rule,
  what the simulator shows is taken as confirmed game behaviour, and GGG's
  own text still wins over it; such a step still says `simulator (Craft
  of Exile 2), not measured in game`. The full-side desecration of
  `full-rare-desecration-rescue` (`full-desecration-same-side`) is now a
  simulator reading, and the refusals the routes already followed (a swap
  currency on its own family, a second crafted modifier) are no longer
  called unproven.
- **A Chaos Orb never removes a fractured modifier.** On a rare whose only
  modifier is fractured, it is counted as adding one modifier and removing
  none (`chaos-only-fractured-adds`, Craft of Exile 2: 200 of 200), so
  `Clean a rare` and `Close the finished side` can take a Chaos Orb there
  and show the add's odds alone.
- **A flux leaves a fractured resistance unchanged** (Craft of Exile 2: 20
  of 20). Whether its pick can fall on the fractured one beside one it can
  turn is still open, so such a flux keeps `odds unknown`.
- **A Void Flux on a cold resistance counts the chaos tier it lands at**
  (`void-flux-cold-tiers`, Craft of Exile 2, 20 tries per tier: cold T8
  becomes chaos T6, T5 and T4 become T3, T2 stays T2). It is no longer
  planned where it would land below your target's tier, and its odds count
  only the resistances that reach it. The other fluxes, and a Void Flux on
  fire or lightning, still leave the tier out.
- **The Chaos reroll's odds name the side as not established.** The side
  its new modifier lands on (`chaos-replacement-side`) was called a
  simulator reading; no try counted it, so it now reads `not established`.
- **A revealed desecration beside a held plain prefix reads.** Revealing a
  desecrated modifier as plain Life on a body armour that already held
  increased Armour no longer stops the watch with "the lines read more than
  one way": where the held Armour's value is one no Armour-and-Life hybrid
  can roll, the new line is read as the change. A held Armour value the
  hybrid could roll is still refused.
- **For blueprint authors.** A Fracturing Orb after Essence of the Abyss
  on a four-modifier start is no longer refused, and `relies_on` takes
  `abyss-mark-fracturable` where it took `abyss-mark-unfracturable`, which
  is now refused. The blueprints with a flux step name
  `void-flux-cold-tiers`, and `close-a-side` and `rare-clean-then-slam`
  name `chaos-only-fractured-adds`.

### 1.0.2

Shorter odds, a floor that takes what an essence gives, the cost in three
currencies, what a fractured base would cost, a trade search filled from
your craft, a miss on one side recovered on that side, a Perfect
essence's own modifier as a target, the cost total on its own line, a
Fracturing Orb offered as a gamble, and a better route proposed while
guiding.

- **Odds and chances are short.** A step's odds and the route's chance
  are a percentage or a word (`~14%`, `certain`, `odds unknown`); how they
  were counted, or why they are unknown, is one click away under each.
  The overlay shows the short odds too.
  Under the route select, a route that recovers from every miss now
  says it always finishes (misses are retried) rather than `certain`,
  and a chance just short of certain reads `over 99%`, never `~100%`.
- **"As high as possible" accepts what an essence gives.** A target left
  at "As high as possible" now also accepts the tier the best usable
  essence, alloy or liquid emotion adds to it (`As high as possible (T1,
  T3 accepted)`), so an essence route opens for it. "At least T<n>" is
  never lowered.
- **The cost in Exalted, Chaos and Divine Orbs.** With *Show average
  cost* on, the Cost line gives one total in all three side by side, from
  the hour's prices, and *Breakdown* opens what each currency adds.
- **What a fractured base would cost.** Under the cost, the route shows
  what the same targets would take from a rare base with one of them
  already fractured, the fracture with the best route first (ties to the
  hardest target), with the others on demand; the base's price and the
  annulments to reach it are not counted. A base that cannot be planned
  says why instead of `no route`.
- **Find a base on trade, filled from your craft.** Opening the panel
  during a craft fills it with the item's class, base and targets at their
  floors, the targets leading as their own group, rarest first.
- **The fractured search works.** It was checked on the trade site on
  2026-12-18, so the panel's "not verified on results" tag is gone.
- **A miss on one side of a full item is recovered on that side.** On a
  state-ordered route, an essence swap whose removal takes a target, and
  the side annulment that frees a full side for the desecration, no longer
  end the attempt or make the chance unknown: the route annuls that side
  only (Omen of Sinistral or Dextral Annulment, or Omen of Light for a
  desecrated modifier) and adds the lost target again. The route's chance,
  its average uses and its cost count that loop, and the repeatable step
  (the desecration, or an exalt with its omen) takes the last slot.
- **A Perfect essence's own modifier can be a target.** It, and the other
  modifiers added only by an essence (80 over 20 classes, six of them on
  Talismans), are a group of their own in Targets, each naming its
  essence; a craft holds one, since an item holds one crafted modifier.
  The fractured essence swap aims that essence at it. The trade search
  leaves it out and says why: the trade site's stat list has no id for it.
- **An essence swap's odds follow a removal that takes a revealed
  desecrated modifier** as well as an ordinary one (the owner's account,
  not established). On the owner's Talisman, with Freezing fractured,
  the route is certain: when the essence takes the desecrated modifier,
  the prefixes are full again and the route annuls one with Omen of
  Sinistral Annulment before it desecrates, and when that annulment
  takes the essence's modifier, the route adds it back with the same
  essence and Omen of Sinistral Crystallisation, which removes only a
  prefix and never the fractured one. Perfect Essence of Ice is used
  1.25 times on average. The same step also opens a route whose essence
  modifier was never placed, when the target side has a free slot, the
  plain essence swap is not certain, and with the side's
  Crystallisation omen the essence can take only a non-target there.
  When that side holds another target that is not fractured, the plain
  essence swap runs instead. On Essence of Hysteria and
  Essence of Horror routes that step's certainty rests on
  `crystallisation-special-essences` (that the Crystallisation omens
  act on these essences), which is not established, and the route view
  does not show it yet.
- **The bone routes reach One Hand Swords, Two Hand Swords, Daggers,
  Traps and Jewels.** The six routes that desecrate with a bone (`Close
  the finished side`, `Clean a rare`, `Essence, desecrate the hardest`,
  `Magic with two good modifiers`, `Fracture a target first` and `Rescue a
  full rare`) now name all 28 classes, so these five are no longer left to
  the Chaos reroll alone.
  A jawbone desecrates the four weapon classes on the owner's word, not
  established (`jawbone-new-weapons`), and a jewel desecrates with the
  Cranium at two prefixes and two suffixes, also not established
  (`rare-jewel-two-two`). On a jewel, Fracture a target first slams with a
  plain Exalted Orb: the helper offers a jewel no Perfect one, since a
  minimum modifier level only adds cost there, and the catalyst route
  covers jewels with the Refined catalysts. Belts stay out of the catalyst route.
- **The route order puts an essence route first only where its essence
  adds a target.** With the bone routes naming every class, the route
  order is: routes that reroll the item away last; before them, a route
  whose only way to add a target is an essence when no essence adds one
  on this item; otherwise the routes naming fewer classes first. So
  Fractured essence swap comes before the routes that name every class
  where its essence adds a target on the item (on the owner's Talisman it
  is Route 1), and where none does it comes after every route that adds
  targets its own way. The two Chaos reroll routes are still the last.
- **A target's swap currency on every state-ordered route.** A Perfect or
  corrupted essence, an alloy or a liquid emotion that adds a missing
  target (Essence of Hysteria on a ring, say) was planned by the two
  Chaos reroll routes alone. Now `Close the finished side`, `Clean a
  rare`, `Essence, desecrate the hardest`, `Magic with two good
  modifiers`, the generic physical weapon and the single-prefix body
  armour use it too, but only where its removal can take no target: a
  full side of modifiers you do not want, say. Where it could take one,
  these routes go on as before (a slam, a desecration), which takes no
  target off the item, rather than risk one. The Chaos
  reroll routes keep taking it where it is least likely to cost a target.
  Fractured essence swap has its own essence swap and gets none.
- **Blazing, Chilling, Crackling and Void Flux on more routes.** Only the
  Amulets resistances route planned a flux, and Chilling and Crackling Flux none at all. Now `Close the finished side`, `Clean a
  rare`, `Essence, desecrate the hardest`, `Magic with two good
  modifiers`, the single-prefix body armour and the two Chaos reroll
  routes turn a resistance you do not want into a missing fire, cold,
  lightning or chaos resistance target, before any removal, assuming the
  new modifier reaches the target's floor (how a flux maps tiers is not
  established). A flux is used
  only where it can turn a resistance that is not a target, and never
  with a resistance of its own type on the item, since it cannot make a
  second. With one it can turn, or none of them a target, the route
  counts it as certain on that assumption and puts it before a certain
  removal; a flux whose new resistance lands below your floor is a miss
  the route does not count. Where it may turn a target, the step
  names it like a removal does and the route's chance is unknown. The
  weapon routes get none: no weapon holds a resistance modifier.
  Fractured essence swap gets none yet.
- **Regal Orb, Orb of Alchemy and a plain Chaos Orb on the state-ordered
  routes.** Each is used only where the step it stands in for cannot be
  taken. On `Magic with two good modifiers`, the generic physical weapon
  and the single-prefix body armour, a Regal Orb (Perfect first) makes a
  magic item rare and adds one random modifier (`regal-adds-one`), aiming at a missing
  target no essence adds (the step shows its odds; a miss is not counted
  in the route's chance), where the route found no step before; and an Orb of Alchemy makes a normal
  item rare where no Orb of Transmutation is to hand. The route plans its
  four modifiers as two prefixes and two suffixes, which is not
  established (`alchemy-two-two`), and its odds are unknown; it is not
  used on a magic item. `Close the finished side` and `Clean a rare` end
  with a Chaos Orb where no exalt fits, only when every modifier it may
  remove is one you do not want and, if its new modifier lands on either
  side with a free slot (`chaos-replacement-side`, not established), the
  target has room whichever goes. A Chaos Orb with Omen of Whittling is still a removal, and the
  Chaos reroll routes are unchanged. A Divine Orb has no rule here.
- **A reveal after an Ancient bone counts its level 40.** When the bone
  a route names for the desecration is an Ancient one (it is only while
  you block the class's Preserved bone), the Well of Souls reveal's
  estimate now draws its ordinary options at level 40 or above, the
  Ancient bone's Minimum Modifier Level, and its odds say they rest on
  `ancient-bone-reveal-level`. That the level reaches the reveal's
  options is not established: no source says so, and an in-game check is
  written down for it. After a Preserved or Gnawed bone, and for the
  exclusive options, nothing changes.
- **"Gloves: critical damage" ships again.** Retired with 1.0 because
  critical damage no longer rolls on gloves, it is back now that the
  modifier only Essence of Hysteria adds there can be a target.
- **The weights were compared with Craft of Exile 2's**, tier by tier:
  every tier both sites weigh agrees, and the tiers only Craft of Exile 2
  weighs are the ones the app already took from it. The comparison changed
  no weight.
- **The cost total has its own line.** The Exalted, Chaos and Divine Orb
  amounts no longer share a line with the label and the basis, and never
  wrap or run out of the pane at any supported window size. In a narrow
  pane each orb shows its first word (`Exalted`, `Chaos`, `Divine`);
  *Breakdown* and a screen reader keep the full names.
- **Fracture this item.** When the grabbed rare has four modifiers a
  Fracturing Orb can fracture and a target among them, the Route part
  offers the fracture as a gamble: its odds of fracturing a target, each
  target's share, what a miss fractures instead, and the routes that
  begin with it, each one click from its preview. The odds take every
  modifier as equally likely, a simulator reading, and say so. The route
  order and the recommendation are unchanged.
- **A better route while guiding.** When a step lands a target it was
  not aiming at, or the harder of two it aimed at, the helper compares
  finishing the current route from the item as it now is with
  fracturing the gained target and with another route from this item. It
  proposes an alternative only when it is more likely or cheaper, says
  which in words, puts the best alternative first, tags it (*Cheapest* or
  *Most likely*) and names it in the block's first line, shows each route's
  least cost (every step landing first time) and its average to finish
  in Exalted, Chaos and Divine Orbs
  and its average uses in a list you open, says of a route that recovers
  from every miss that it always finishes (misses are retried) rather than
  "certain", never says so of a route a missed Fracturing Orb can end
  (its percent instead), and changes route only when you choose **Switch to this
  route** (which clears the craft's history); **Keep this route**
  dismisses it. A listed route gets no proposal, and the overlay shows
  none.

### 1.0.1

Crafting for Path of Exile 2 1.0 (#70), a Chaos reroll route on any rare,
with the chance of the whole craft, and, if you turn it on, the average
cost of each step and of the craft at your league's prices.

- **The modifiers, tiers and bases are 1.0's**, refreshed on 2026-12-17:
  new modifiers, changed values, spell and minion skill levels as prefixes
  on caster weapons, and critical damage gone from gloves. Tower Shields,
  Crest Shields and Targes take the place of Shields, and One Hand Swords,
  Two Hand Swords, Daggers and Traps are new; *Find a base on trade* offers
  them, though a few of their bases are missing from the trade site's own
  item list (we compared names only), so a search for one of those may
  come back empty. Grabbing an item of these seven classes has not been
  tried in the game yet: if a grab says `<class text> is not a class the
  helper crafts` for one of them, please report it with the text it
  names, which is what the game wrote after `Item Class:`.
- **A Chaos reroll route on any rare, of any class.** It starts from the
  item as it stands. With a fractured target, Orbs of Annulment take the
  item down to that modifier and one more, and a Chaos Orb rerolls that
  one until it is a target at its floor. With no fractured modifier, it
  offers fracturing a target first or annulling down to one modifier, and
  recommends one with the numbers that decided it. With a fractured
  modifier that is not a target, it says the slot is used for good and
  goes on only if your targets still fit. The new weapon classes, swords,
  Daggers and Traps, have routes through it. A step that may take one of
  your targets says how likely that is and which route keeps them.
- **Safe swaps.** A Perfect or corrupted essence, an alloy or a liquid
  emotion that adds a missing target is placed where everything it can
  remove is unwanted. Where an annulment before it decides whether it can
  be used, the route shows each outcome with its share instead of one
  fixed path.
- **A swap currency whose family is already on the item is refused**, and
  the route says which modifier blocks it and to remove that modifier
  first. That is what Craft of Exile 2's simulator does; what the game
  does is not established, and the route says so.
- **Every step shows its chance per try and, when it repeats, its average
  tries** (`On average 8.3 tries.`), and the route shows its chance of
  finishing with misses and loops counted, and the average currency uses
  of one attempt, or "unknown" with the step that makes it so. The route
  select shows each route's chance. Chance is always shown: it needs no
  network and has no setting.
- **Odds are known on far more items.** Where poe2db shows only a
  placeholder weight (most modifiers new or moved in 1.0, every modifier of
  the new classes and the three-attribute body armours), the app now uses
  the weight Craft of Exile 2 gives for that modifier, 1,485 tier weights
  in all, and every chance names the source it counted with its date
  (`5 of 178 tier weights from Craft of Exile 2 read 2026-12-17`). Those
  values are the site's, which credits community-gathered data for them,
  not measured in the game; 98 that look like the site's flat default say
  "estimate". Only jewels, which neither source has weights for, and
  desecrations are left without weights; a step can still say "odds
  unknown" for another reason, which it names (a Fracturing Orb beside the
  Mark of the Abyssal Lord, for example). A pool with a placeholder left is
  never counted as if it were a weight.
- **A chance says how old its weights are.** poe2db's weights are the
  numbers it showed before 1.0, and whether they still hold is not known,
  so an orb's chance, a reveal's estimate, the route's chance and the
  Blocker line say "pre-1.0 weights" whenever they count them.
- **The routes follow 1.0's crafting rules.** A Fracturing Orb is offered
  only on a rare with no fractured modifier and four modifiers it can
  fracture. Essence of the Breach and the Liquid Contempts leave a modifier
  that never comes off, so nothing plans to remove it or to add another
  crafted modifier after it. A flux converts one resistance at random, and
  its step now shows the chance that it takes the right one.
- **Two routes are gone and three changed**, because 1.0 no longer allows
  the crafts behind them. Gone: gloves with critical damage, and the
  Time-Lost jewel with a larger radius. Changed: fracturing a target first
  no longer starts with Essence of the Abyss, so one target among four is a
  one in four chance; the flat attack damage ring aims at two flat damage
  prefixes instead of three; and the jewel with three modifiers on one side
  keeps its liquid's extra slot and takes one target on the other side.
- **Find a base on trade can search for a rare base with a fractured
  modifier**, the start of a Chaos reroll: pick one modifier and choose
  *A rare base with a fractured modifier* under *Search for*. It is tagged
  "not verified on results" until we have checked what the trade site
  returns. Each modifier's weight now says where it comes from, and only a
  jewel's side falls back to the stated default weight.
- **Average cost, off by default.** Turn on *Show average cost* in
  Settings, *Cost*, and each time the helper opens it asks GGG's public
  Currency Exchange data once for a recent full hour (one to two hours
  old) and shows, beside each step, what it costs on average with its
  repeats, omens, bones and essences counted, and for the whole craft the
  average spend per attempt and, when the chance is known, per finished
  item, with the league and the hour the prices are from. Prices are in
  Exalted Orbs, from what traded in your league that hour against the
  Exalted, Chaos and Divine Orb. Type what you paid for the base in *Base
  price* to count it; it is never saved. An item with no trades that hour
  is named rather than counted as free, a thinly traded one is marked,
  and when both reroll routes can be priced the recommendation compares
  them by cost. Nothing is fetched on a timer, after a failure or when
  you change the league; with the switch off the helper sends no price
  request at all. If your PC's clock runs more than an hour fast, correct
  it before turning this on.
- **The trade league is Conquerors of Wraeclast by default**, and the
  refresh icon now adds the leagues that traded in a recent hour of GGG's
  public exchange data, in place of the trade site's list; it reads
  league names only, never prices, and adds to the list without removing
  any. A league you saved is kept. If it is in neither list, Settings and
  the trade panel say it may have ended, so pick another one there if
  your searches come back empty.
- **The Celestial Alloy is no longer paired with maximum Mana.** On Staves
  and Wands it adds maximum Mana together with a level of all Spell
  Skills, which no maximum Mana tier there has, yet the modifier data
  (1.0.0's too) paired it with one. The helper's own routes never aimed
  it. A blueprint of your own with a step that binds the Celestial Alloy
  to a maximum Mana target on a Staff or a Wand used to be told the alloy
  adds that modifier; it is now refused when it loads, with a message
  that the step never binds and what the alloy adds. The data now pairs
  an essence, alloy or liquid emotion with a tier only when their values
  are equal.

### 1.0.0

- The app now opens in the Exile theme, the Quest Tracker's steel and
  masonry look, in the main window, the Settings window and the overlay: a
  steel frame along each window's edges (the overlay takes the main
  window's frame, filling its window while it shows a step), dark stone
  behind the content, grey text with a little gold and Cinzel headings.
  The trade panel's Match choices are steel radio
  buttons that keep showing which one is selected while the keyboard is
  on them, the grabbed item sits in a steel-edged card, each route step's
  number sits on a steel plate, and the update mark beside Settings is a
  small ivory jewel. The look it had before stays
  available as the Claude theme, chosen under *Appearance* → *Theme* in the
  Settings window and saved as `theme` in `settings.json`; a missing or
  unknown value opens Exile. Claude looks exactly as before. Nothing else
  changes: the same features, wording, window sizes and overlay placement.

### 0.3.0

Shorter exalt and desecration steps, and a chance for the reveal (#49).

- **An Exalted Orb or desecration step no longer ends with "on the
  prefix side" or "on the suffix side".** The free slots, or the side
  omen the step already names, decide where it lands, so the side was
  said twice. "Perfect Exalted Orb with Omen of Greater Exaltation on the
  suffix side for …" now reads "Perfect Exalted Orb with Omen of Greater
  Exaltation for …". This holds for every grade of Exalted Orb and every
  bone, in the route preview, the guide's current step, the overlay and
  the "On a hit" and fallback lines. The step lands where it did, with
  the same currency, omens and odds. A Chaos Orb, an Orb of Augmentation,
  an essence or an annulment still names its side, and so does the
  Necromancy step ("the desecrated modifier will be a prefix").
- **A reveal at the Well of Souls now shows an estimated chance** instead
  of "odds unknown", for example "~24% (an estimate: …)". It counts one
  of the three options as one of your item's exclusive desecrated
  modifiers on that side, when its class has one at the item's level,
  each of them taken as equally likely, and the other two as drawn like
  an Exalted Orb on that side; with no exclusive modifier there, all three
  are. With Omen of Abyssal Echoes, the reveal counts as having one
  reroll, used when no target is offered.
- **The estimate rests on community counts and the wiki's
  observations**, not on measured weights. The odds say it is an
  estimate and name the facts it rests on, so you can judge how far to
  trust it. The chances of two or three exclusive options, and the real,
  uneven weights among the exclusive modifiers, are not counted. A
  desecration's own odds stay unknown, with a reason that no longer says
  reveals have no weights; the routes themselves are unchanged.

### 0.2.1

No wasted side omen on a full item (#42).

- **An Exalted Orb on an item whose other side is full no longer asks for
  Omen of Sinistral Exaltation or Omen of Dextral Exaltation.** With no
  free slot on the other side the exalt can only land on the open one, so
  the omen would be used up for nothing. The step now reads as a plain
  exalt on that side, for example "Perfect Exalted Orb with Omen of
  Greater Exaltation on the suffix side for …" on a ring whose prefixes
  are full, with the same odds as before. This holds for every grade of
  Exalted Orb and every route, in the route preview, the guide's current
  step and the overlay. While the other side still has room, the omen is
  named exactly as before.
- **A blocked side omen no longer stops that slam.** If you blocked Omen
  of Sinistral Exaltation or Omen of Dextral Exaltation, a step that does
  not need it is no longer passed over for another currency, and a
  fallback line no longer gives it as the reason.
- **This rests on a community reading**, not on a measurement: that an
  exalt with no side omen lands on the open side when the other is full.
  The blueprint file of every route that relies on it now names it
  (`open-side-landing`).

### 0.2.0

Route choice, Necromancy omens, a tier proposal, blocker advice, the
fractured essence swap and the new name (#37); lord omens, a catalyst
route for rings and amulets, and a review of the PoE2 Crafting Codex
(#40).

- **Picking a route sticks.** The route list now numbers every route the
  same way whichever one you look at, so choosing Route 2 shows Route 2
  and leaves it selected; before, it could flip back to the first.
- **Every desecration that must land on one side names its Necromancy
  omen**: "Use Omen of Dextral Necromancy, then apply the Preserved
  Collarbone; the desecrated modifier will be a suffix, for …"
  (Sinistral for a prefix). The ring whittling route's desecration now
  uses the omen of the last target's side too: while targets on both
  sides are left it names both, and the one once a single target is
  left. If that omen is blocked it uses the plain bone and says why.
- **A target list no route reaches may get a proposal.** If lowering one
  target's tier lets an essence (or an alloy or liquid emotion) add it
  for certain, and a route then
  exists, the app says so, with **Lower to T<n>** and **Keep T<n>**
  buttons. A magic belt with T2 Fire, Cold and Lightning Resistance gets
  "Lower +#% to Fire Resistance from T2 to T3: Greater Essence of
  Insulation adds it at T3, which unlocks a route." Keep hides the
  proposal and leaves your targets as they were.
- **Blocker advice at the reveal.** When an exalt on the same side comes
  after a desecration's reveal, the reveal step says which desecrated
  modifier to take if your target is not offered, what ordinary modifier
  it keeps out of the exalt, and how much it raises the exalt's chance
  ("If +#% to Cold Resistance is not offered, take +# to Strength and
  Dexterity or +# to Strength and Intelligence (keeps out +# to
  Strength): the suffix exalt's chance of a target goes from ~17% to
  ~20%"). Only desecrated modifiers are suggested, and the app does not
  read the Well of Souls screen, so it cannot see what was offered.
- **A wrong reveal is kept through that exalt.** When a reveal offers
  none of your targets and an exalt can still add one on the same side,
  the route keeps the revealed modifier for that exalt (it can only help
  it) and takes it off with Omen of Light once that side is done, instead
  of right away. A side that is already full takes Omen of Light first,
  as before.
- **A fractured modifier can make an essence's modifier certain.** On a
  rare whose prefix or suffix side is full, an essence that adds a
  modifier there (Essence of Hysteria) has to remove one of that side's
  modifiers first, and never the fractured one, so the fractured
  modifier narrows what it can take. When none of what is left is one
  of your targets, the essence's modifier is certain; with only one
  modifier left for it to take (a Dusk or Gloam ring's smaller side, for
  one), which modifier goes is certain too. A new route takes that
  craft, and its essence step says what it can remove and what stays
  ("Essence of Hysteria for #% increased Mana Regeneration Rate
  (suffix); it removes the unrevealed desecrated suffix or +10(9-12) to
  Dexterity, one at random; +23(21-25)% to Fire Resistance is fractured
  and stays"). When an unrevealed desecrated modifier sits on that
  side, the step's **Survival** line gives its chance of surviving the
  swap (1 in 2 with two modifiers it can take) and what to do either
  way: if it stays, reveal it; if it goes, annul on that side with Omen
  of Sinistral or Dextral Annulment (it may take the essence's modifier
  instead, with the chance shown, and the route then plans again from
  the item), then desecrate with that side's Necromancy omen and reveal.
  Perfect essences' own modifiers cannot be targets (none adds a
  modifier from the item's own list), so Essence of Hysteria is the
  essence the route uses; and how often the essence or the annulment
  takes each modifier is not measured: the chances assume each is
  equally likely.
- **A desecration aimed at one lord's modifier names that lord's omen
  too.** On a weapon, ring or amulet, when the target is a desecrated
  modifier only one lord gives, the step names the lord's omen beside the
  Necromancy omen: "Use Omen of Sinistral Necromancy and Omen of the
  Sovereign, then apply the …" for an Ulaman modifier (Omen of the Liege
  for Amanamu's, Omen of the Blackblooded for Kurgal's). While the ring
  whittle's desecration has no single target yet, the step says which
  lord omen to add if it is that target. If the lord omen is blocked, the
  step keeps the Necromancy omen alone; if the Necromancy omen is
  blocked, the plain bone the ring whittle and the essence route fall
  back to still names the lord omen.
- **A catalyst route for rings and amulets.** A new route,
  `jewellery-catalyst-exalt`, starts from a rare with no modifier you do
  not want: put catalysts of the target's kind on the item, then exalt
  with a Greater Exalted Orb, Omen of Catalysing Exaltation and the
  target side's Exaltation omen (the plain Exalted Orb the same way if
  the Greater is blocked; the Greater Exalted Orb with the side omen
  alone if Catalysing is), and annul on that side after a miss. The
  chance shown is the exalt's without the catalyst's favour, and the
  step says so. The route aims at the hardest missing target and ends
  when it lands: plan again for the next one.
- **Item-level breakpoints checked.** The item levels the community
  PoE2 Crafting Codex gives for each modifier tier were checked against
  the modifier data the tier choices and the trade link use: five agree,
  and the second movement-speed tier stays at item level 65 (the codex
  says 70).
- **The main window no longer scrolls past its content.** With long
  lists the window could scroll far below the last line into empty
  space.
- **The program is now `Crafting Helper.exe`.** GitHub lists the download
  as `Crafting.Helper.exe` (it turns the space into a dot); rename it if
  you like, it runs either way. A 0.1.x copy updates in place as before
  and keeps its old name, `crafting-helper.exe`: it is the same program,
  and you can rename it or download the new file whenever you like. Your
  settings carry over.
- The app still sends the game nothing.

### 0.1.4

What the maxroll and Mobalytics crafting guides teach (#35).

- **Four new routes:**
  - a physical weapon (bows, crossbows, maces, quarterstaves, spears,
    talismans): roll a magic weapon until its increased Physical Damage is
    one of its two best tiers, then Greater Essence of Abrasion for flat
    physical damage, a Greater Exalted Orb with the Greater and Dextral
    Exaltation omens for two suffixes, and a desecration for the last
    target;
  - a body armour with one top defence prefix: a Greater resistance
    essence, a desecration that fills the suffixes and stays unrevealed,
    then one Greater Exalted Orb with Omen of Greater Exaltation that can
    only land on the prefixes;
  - fracture first: on a rare with four modifiers, Essence of the Abyss,
    then a Fracturing Orb with one chance in three to fix a target, then
    annulments, Chaos Orbs, a desecration and side-restricted Perfect
    exalts;
  - the rescue of a full rare that lacks one target: a desecration on
    that target's side, revealed with Abyssal Echoes, and Omen of Light
    and another bone for a wrong reveal.
- **One crafted modifier per item**, as 0.5 has it: no route places a
  second essence, alloy or liquid emotion on an item. The weapon alloy
  route that used two alloys is retired; the Runic Ward boots route no
  longer uses Essence of Horror (the Sovereign Alloy's Runic Ward is its
  one crafted modifier); the critical gloves route uses its Essence of
  Hysteria once and moves on after a miss.
- **A weak magic start is sent back.** A magic item whose wanted prefix
  is below the two best tiers it can have at its item level is not turned
  rare: the route says a new base is worth more than an upgrade.
- **Certain steps say so.** A step whose result is settled shows 100% (or
  0%) even where the odds would otherwise be unknown, such as an exalt
  that can roll nothing but the target, on a jewel too. On the routes that pick their
  steps from the item, a removal that can only take modifiers you do not
  want now comes before a step that gambles.
- **Jewels are never offered a Greater or Perfect currency**, which only
  costs more there: the plain orb instead.
- **Find a base on trade suggests an item level.** Once a modifier has a
  tier floor, the empty item-level field shows the level that floor needs
  (65 for at least T2 movement speed on boots), the search asks for that
  level and up, and the help line says so. Type a level to use your own.
- **The screen watch no longer risks misreading a hybrid modifier.** If
  the tooltip adds a hybrid modifier's line (such as increased Physical
  Damage with Accuracy) to a plain modifier's line, the sum could be read
  as a different tier. The watch now asks for a grab when a step could
  have brought such a line in. An item that already held, say, increased
  Physical Damage and an Accuracy prefix with the same values is read as
  in 0.1.3.
- **Spacing fixes**: the checkboxes of the currency filter (Settings and
  *Blocked for this craft*) and of the target choices line up with their
  labels, and button and field text no longer touches their edges.
- The app still sends the game nothing.

### 0.1.3

- **Find a base on trade** (#30): a new button in the header opens a panel
  for starting a craft from a bought base. Pick an item class, a base
  type, an optional minimum item level and the modifiers you want (up to
  8, each any tier or at least a tier you choose), and *Search on the
  trade site* opens the official trade site in your browser, searching
  for a magic item of that base carrying two of them, a prefix and a
  suffix (or at least one, if you choose). The search carries a weighted
  sum of them in which the rarer modifiers count for more; the site opens
  the results sorted by price, so click the Weighted Sum column to rank
  them by it.
- Each modifier shows its weight, higher the rarer it is to roll on that
  base: 12.0 means about 1 in 12 modifiers added to that side is this
  one. Where the data has no weight for it (every jewel, some tiers), the
  weight is a stated default, marked "default" with the reason.
- Modifiers with more than one line, and the few the trade site has no
  stat for, are listed as not searchable, with the reason.
- The search link is shown in the panel, for you to select and copy. The
  app copies nothing to your clipboard, never buys or whispers for you,
  and sends the trade site no search itself: your browser opens the link.
- **A League setting** in Settings, *Trade*: the league the search opens
  in (Forbidden Rites by default), with a refresh icon beside it that asks
  the trade site for its current leagues. That click is the only time the
  app asks; the new list lasts until the app closes, and your choice is
  saved.
- The craft is untouched while the panel is open: a guided craft, the
  overlay and the screen watch carry on, and *Back to the craft* returns
  to it.
- The app still sends the game nothing.

### 0.1.2

- The last target is desecrated (#32). When a rare has every target but
  one and no desecrated modifier yet, the route now places that last one
  with a bone on its side, with Omen of Sinistral or Dextral Necromancy,
  then reveals it with Omen of Abyssal Echoes, instead of an Exalted Orb
  or essence slam. If the reveal offers none of your targets, the route
  takes the wrong modifier off with Omen of Light and an Orb of
  Annulment and uses the bone again. Desecration and reveals still say
  "odds unknown".
- When the last target cannot be desecrated, the route keeps its usual
  step and its Fallback line says why: the item's class has no
  desecrated modifier on that side at the item's level (body armours,
  boots, gloves, helmets, shields and bucklers have no desecrated prefix,
  and every equipment desecrated modifier needs item level 65), or the
  bone or the Necromancy omen is blocked.
- Target choices now respect the item's prefix and suffix limits. A
  choice that would go past a side's limit is greyed out, not hidden,
  and its tooltip says why (`Prefixes full: 2 on the item + 1 chosen = 3
  of 3`); untick a target and the side's choices come back.
- The limits are read from the item, not a fixed three: Dusk and Gloam
  rings and amulets, and Distorted and Twisted amulets, allow one more or
  one fewer prefix or suffix, and a Contempt emotion still adds one.
  Fractured and unrevealed modifiers you have not chosen still hold
  their slot; an unrevealed one counts as the missing target on its side
  it will be revealed as, and an unticked fractured target stays
  selectable, since ticking it again takes no new slot.
- The app still sends the game nothing.

### 0.1.1

- Crafts are planned from each side's free slots. Four new routes,
  drawn from published 0.5 crafting guides, pick their next step from the
  item as it stands, so an item already part-way there (a rare with some
  of your targets, a fractured target, a magic item with one good
  modifier) starts where it is, and the route preview shows the steps the
  craft takes if each one lands:
  - **close a side**: fill the side that already has its targets with
    cheap modifiers, so the last exalt can only go where the missing
    target is;
  - **essence, desecrate, then side slams**: an essence on a magic item,
    a desecration for the hardest target on its side, then Exalted Orbs
    restricted to each target's side;
  - **a magic item with two good modifiers, then an essence**: transmute
    and augment, annul a wrong one, then an essence makes it rare with a
    third;
  - **clean a rare, then slam**: for a rare with few or none of your
    targets, such as a dropped one (#28): remove what is in the way, then
    side-restricted slams.
- The routes never offer an Exalted Orb without a side omen while one
  side's last free slots are kept for its missing targets, so an exalt can
  no longer take the prefix slot your last prefix needs.
- Every omen a step needs is named: the Sinistral or Dextral omen for its
  side, and Omen of Greater Exaltation where two free slots take two
  targets.
- A removal says Omen of Sinistral or Dextral Annulment when the other
  side holds a target, so the annul cannot take it, and uses a whittle
  only when it is certain to take a modifier you do not want.
- The old "fill, desecrate, slam" route is gone; the new ones cover its
  crafts and the rare with one target it refused.
- Some of what these routes do is how community guides describe the
  game, not something GGG has stated or this project has measured (such
  as Greater Exaltation with a side omen putting both modifiers on that
  side). Each route's file lists those facts (Known limitations).
- The app still sends the game nothing.

### 0.1.0 (first version)

- The crafting helper's first version: copy an item in the game with
  `Ctrl+Alt+C`, then press `Ctrl+Alt+X` (changeable, never `Ctrl+Alt+C`)
  or `Ctrl+V` in the window, and the window becomes the craft window.
- The craft window shows the item and its modifiers with their tiers. The
  item's own prefixes and suffixes start ticked as targets at the tier
  they have, so you only add the modifier you want next; pick it from the
  prefixes, suffixes and desecrated modifiers the item's base can roll,
  each "as high as possible" or "at least" a tier, and it previews the
  route a blueprint takes: the targets, then each step naming the
  modifiers it aims for, or the ones it removes, with its currency and
  omens, its rough odds or "odds unknown" and why, the fallbacks taken
  because something is blocked, or why no blueprint applies. Where a
  clean-up step could whittle (Chaos Orb with Omen of Whittling) or annul
  (Orb of Annulment), the app picks from the modifier levels on the item
  and judges the result against the one it named.
- *Start crafting* guides you step by step: take the step in the game and
  hover the item, and the app reads the item's tooltip from the screen with
  Windows' own OCR, says whether it was a hit or a miss, moves to the next
  step and keeps a history. When it cannot read the item, or the change is
  not one the guide expected, it changes nothing and says to grab the item:
  a grab (`Ctrl+Alt+C`, then the hotkey or `Ctrl+V`) always works and says
  whether it was a hit, a miss or unexpected. A craft is kept only until
  the app quits.
- An overlay over the game shows the current step, where a hit and a miss
  go, the last outcome and what the screen reading is doing, while a craft
  is guided and the game is in front. It lets every click through and
  never takes focus.
- An *Explore more crafting on Craft of Exile* button opens Craft of Exile
  in your web browser, the only page the app ever opens.
- The app reads the clipboard once per grab and only then. It never watches
  the clipboard, uses no keyboard hook and sends the game nothing. It copies
  the game's window only while a craft is guided with the game in front;
  the copies and what OCR reads stay in memory and are never saved, logged
  or sent.
- A Settings window with the hotkey, the overlay's position (top center by
  default, or another edge or corner) and *Read the item from the screen*
  (on by default; off, you grab the item after each step), a saved list of
  blocked currencies picked by name from every crafting item (each craft
  can change it for itself), *Automatically check for updates* (off by
  default; it only checks), *Check now*, the in-app install of a signed
  newer version, the version and "Created by ST4H".
- Reading the screen needs Windows' English OCR and the game windowed or
  borderless in English. It reads the hovered equipment's tooltip, belts
  included, with their charm slot and flask lines, and was measured on
  the owner's screenshots and in one live session at 2560 x 1440 (Known
  limitations).
- Download `crafting-helper.exe` from the repository's
  [crafting helper releases](https://github.com/S-Borkowski/ExilePact2/releases?q=crafting-helper)
  and run it; there is no installer.
