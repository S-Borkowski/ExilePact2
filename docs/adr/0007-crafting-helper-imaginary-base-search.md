# 0007: Crafting Helper finds a base for a planned craft by a link, cheapest first above a minimum sum

## Status

Accepted, 2026-12-23. Ships with the Crafting Helper release that adds
*Plan without an item*. The owner checked the new search's shape on the trade
site with two links; what they did not cover is below, "Consequences".

## Context

The owner asked, on 2026-12-23, to plan a craft for an item nobody holds yet,
from a class, a base type and an item level, and then to be offered a search
on the trade site for "cheapest and best base for that craft"; and to search
for several base types, or any, at once.

The panel's two searches do not answer that. The magic search asks for a
magic item with one or two of the picks, the fractured one for a rare with
one fractured pick. A base to finish a craft can be magic or rare, may carry
any of the targets, and is worth buying only when what it carries saves real
work.

What bounds the design:

- **"Cheapest" and "best" are two orders, and the site sorts by one.** The one
  link tried that asked for the weighted sum opened sorted by price (measured,
  2026-10-30). That alone does not say how a link with no sort opens. Two
  links of the new search's shape, a ring one and a gloves one, neither
  carrying a sort, opened cheapest first (measured: the owner, 2026-12-23).
  No link asking for an order other than the weighted sum or price was tried.
- **The app never reads a result.** It opens a link and nothing more, so it
  cannot name the best buy itself.
- **The base type is one string in the query.** Nothing we have read shows a
  query that names two base types.
- **A link stays at or under 2,000 characters**, the app's own limit.

The site's names and shapes behind this, each with its label and source, are
in the research note
([§ "Trade stat ids"](../crafting-helper/crafting-helper-research.md#trade-stat-ids)).

## Options

How the search is made:

1. **Ask the site's API and rank the listings in the app.** It could name the
   best buy. But the trade site's API is not in GGG's reference of what it
   supports ([ADR 0003](0003-crafting-helper-prices-from-the-exchange-feed.md)),
   and the app only opens links.
2. **A link sorted by the weighted sum.** Best first, but the one link that
   asked for that order opened by price instead.
3. **A link that opens cheapest first, with a minimum weighted sum.** "Good
   enough" becomes a condition and the price is the order. How good is good
   enough has to be decided by a rule.

What the weight is:

1. **Exalted Orbs saved.** The honest unit, but the engine cannot give it
   today: tried with the shipped engine, most costs from a partly finished
   rare are lower bounds or unknown, and a magic ring that already had life
   came out dearer to finish than a blank one (8,008 against 7,368).
2. **The start weight the panel already shows**: a pick is worth the N of its
   "1 in N", the random modifiers added to that side for one that gives it at
   its floor or better. It says nothing of orbs, but it is known wherever
   the odds are, and comes from one source.

Several base types:

1. **A list of names, in one link.** No source shows the site taking one.
2. **The whole class whenever more than one base is picked.** One link, but it
   shows bases the player did not choose.
3. **Open a tab for each base with one press.** Many pages from one click.
4. **One button per base**, each opening its own page.

A bought base's modifiers, when it is grabbed:

1. **Tick them as targets, as on every grab.** The planned targets stay where
   they still fit, but the bought item's junk joins them.
2. **Keep the planned targets and tick nothing.**

Also turned down: a `weight2` group and the site's compressed link form, which
no source we have confirms for this game or which we know only from another
tool, while the plain `?q=` form is measured and fits; and a price cap, which the
player sets on the page.

## Decision

- **Links only.** The app builds the search and opens it in the browser on a
  press. It sends the site nothing and reads nothing back.
- **Cheapest first above a minimum sum.** The search asks for at least one
  target at its floor and, by default (*As good as the hardest one*), for a
  weighted sum of at least what the hardest target is worth at its floor.
  "Hardest" means the pick worth the most at its floor, which need not be the
  one with the highest 1-in-N.
  *At least one of them* drops the minimum, *Two or more* asks for two
  targets and keeps it. No sort is sent, because the two links without one
  opened cheapest first. Clicking the site's Weighted Sum column ranks the
  same results by best.
- **The start weight is the weight**, divided by the modifier's top value as
  in the magic search: a pick at that top value adds its N. Both are taken at
  the item level the search asks for, so a better tier that needs a higher
  level can add more, and the N can differ from the odds shown on screen.
  Where the picks mix real weights with the stated default the two cannot be
  compared, and what a modifier with no number in its line adds is not
  established; in both cases no minimum is asked and the panel says why.
- **The rarity follows the routes.** Which of magic and rare is asked for
  depends on whether the engine finds a route from such a base with any one
  of the targets on it. The base is built at each target's floor, the least
  the search would list. A no can be the engine's judgement that a magic item
  with a weak prefix is not worth upgrading, not that no route exists; the
  panel then says so and which tier brings magic bases back.
- **The rarity is decided at item level 82**, where every tier can roll, or
  at the level asked for when that is higher, not at the craft's own level.
  The link sends a lowest item level and no highest one (whether the site
  takes one is not checked), so the results reach up to there whatever level
  the craft was planned at. The two best tiers a weak prefix is measured
  against get better with the item level, so a tier that is good enough on a
  base of the craft's level can be too weak on a higher one, and the search
  would list magic bases the engine has no route from.
- **One button per chosen base**, at most ten. *Any* searches the class by its
  category. For armour of which only some kinds fit, it also asks for a
  minimum of the defences those kinds share. For Jewels of which only some
  fit, *Any* gives one search per fitting base, since no filter tells jewels
  apart.
- **The targets are kept on the bought base.** The first successful grab after
  a craft planned without an item keeps the targets that still fit and does
  not tick the item's own modifiers. Later grabs behave as before.
- **The magic and the fractured search are not changed** for one base.

## Consequences

- The player gets the cheapest base that is good enough, not a verdict. The
  best buy among the results is the player's to pick.
- The sum ranks bases; it counts neither currency nor modifiers added. A
  pick's worth is as good as the spawn weights behind its odds, and a high
  roll of a common target can still outrank a low roll of a rare one.
- Magic bases can be left out although better ones would do: a link asks for
  one set of rarities at the floors picked, so a magic base with a better tier
  of the same prefix is missed until the player raises that floor.
- Magic bases of a lower item level that would do as they are can be left out
  too, since the rarity is decided at item level 82 or higher. When the weak
  prefix is the only reason, the engine is also asked at the lowest item level
  the search lists that can take the picks and targets, and the panel says
  when magic works there. The search itself does not change.
- Junk on a listing is not excluded and open slots are not asked for: naming
  every unwanted modifier would not fit a link, and how the site counts empty
  slots is `not established`. A low tier of a target's own family blocks the
  target and still adds to the sum, so the panel says to check for it.
- A minimum defence cannot leave out a hybrid base, so the panel names the
  kinds to skip where one that does not fit still matches.
- *Cheapest first* rests on the page's own order for a link with no sort,
  seen on two links. Should the site change it, the search asks for
  `sort: {"price":"asc"}`, as the fractured search already does.
- The same two links showed the minimum sum, the categories
  `accessory.ring` and `armour.gloves` and the Energy Shield minimum taking
  effect (measured: the owner, 2026-12-23). For `available`, instant buyout
  listings appeared on both; whether the page would show them without the
  option was not checked. The other category ids and the Armour and Evasion
  minimums are `not established`. Each has a fallback: without the category,
  *Any* becomes one button per base; without the defence filter, the panel
  only names the kinds to skip. `nonunique` and each single exclusion were in
  both links but not checked one by one, so they are `not established` either.
- The minimum sum and a target's own floor count an `Adds # to #` target as
  the average of its two numbers, as the site's weighted sum and its count
  group do (each measured on one stat, on rings, with a third and a fourth
  link: the owner, 2026-12-23). Other such stats were not checked one by one.
- Should a source show a query naming several base types, one button can
  replace the row of them, by a new entry.
