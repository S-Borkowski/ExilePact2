# Slot cases and v2 walks

What `tests/slots.rs` (the parity test) and `tests/seeds_v2.rs` (the v2
blueprints' walks) read, `tests/reroll.rs` (the chaos reroll's parity
test, over `reroll-cases.json`), and `tests/route_chance.rs` (the route
chain's parity test, over `route-chance.json`, then the engine's own
chain on the reroll case items and `rare-2p1s-prefix-missing.txt`).

- `cases.json` is the contract between the slot model
  (`tools/crafting_helper/slot_model.py`) and the engine
  (docs/models/crafting-slots-spec.md). The model's side owns it; the
  engine's tests never edit it. A difference is settled by the spec.
- `marks-cases.json` is the same contract for Forgemarks and Bloodmarks
  (the spec's § "Marks as recovery"), in a file of its own so that
  `cases.json` and the other three stay unedited while marks are off. It is
  in `cases.json`'s form and records five blueprints: the four v2 ones and
  `chaos-reroll`. Beside `cases.json`'s keys: a modifier's `mark`
  (`bloodmark` or `forgemark`), a Forgemark's `grade` (`plain`, `greater`,
  `perfect` or `upgrading`), a Bloodmark's `vial` and `crafted`, with a flag
  left out meaning false; a case's `marks` (the craft's marks switch, absent: off) and
  `item_level`; and on a step whose removal may take a mark, `mark_loss`
  (`marks` of them among the `of` modifiers it may take). See "Marks cases"
  below. Its owner and rule are `cases.json`'s: never edited to match the
  engine.
- `last-resort-cases.json` is the same contract for the spec's § "The
  last-resort mark" and § "A Bloodforged target", in the form of
  `marks-cases.json` with the same five blueprints. Beside its keys: a case's
  `last_resort` (that switch, absent: off) and `offer` (per blueprint, what
  the switch would make next); a target's `forge_pool` and `vials`, and the
  pool `bloodforged`, whose target may name its `family` as a modifier does
  (absent: it shares none); on a last-resort step `marked` and `awaits`, and on a
  forge with awaited targets `awaits` and `miss`. See "Last-resort cases"
  below. Its owner and rule are `cases.json`'s too.
- `catalysing-cases.json` is the same contract for the spec's §
  "Catalysing Exaltation in state order", in the form of `cases.json` with
  the six blueprints that have a side slam. Beside its keys: a case's `item`
  (the case of `cases.json` whose item text and floors `slots.rs` uses),
  `catalysing` (the orb grade the craft's switch names, absent: off) and
  `item_level`; a target's `catalyst`, the one whose tag its modifier has;
  and on such a slam `catalyst` and `catalysts` (how many on average). Beside
  `cases` it holds `counts` (the catalysts from 0% to 20% quality by item
  level) and `choices` (the switch picked from the four plans' costs, none of
  them a market price). See "Catalysing cases" below. Its owner and rule are
  `cases.json`'s too.
- **Every item text here is constructed**, not copied from the game: it is
  written in the measured advanced layout (docs/RUNTIME_DATA_MODELS.md §
  "Item text"), with affix names, tiers and value ranges taken from
  `apps/crafting-helper/data/` so each modifier joins its data modifier.
  What a case calls a modifier's level is the data tier's item level; only
  their order matters (which modifier is the lowest).

## Case items

One per case in `cases.json`, named by the case id. `slots.rs` keeps the
real target ids and floors behind each case's aliases.

| File | Item | Targets (floor) |
|---|---|---|
| `rare-2p1s-prefix-missing.txt` | Rare Amethyst Ring, item level 76: Mana T5, Life T4; Fire Resistance T5. | Mana T5, Life T4, Accuracy Rating T3 (missing), Fire Resistance T5. |
| `magic-two-good.txt` | Magic Jade Amulet, item level 82: Mana T2 (a top-two tier, so `weak-magic-start` leaves its routes alone); Cold Resistance T5. | Mana T6, Life T8 (Lesser Essence of the Body), the desecrated Global Defences prefix, Cold T5, Fire T3, Lightning T3. |
| `rare-fractured.txt` | Rare ring: a fractured Mana T4, Accuracy Rating T3, Cold Damage T3; Fire Resistance T6, the lowest level. | Mana T4, Life T4 (missing), Fire T6. |
| `rare-one-target.txt` | Issue #28's ring: Mana T5, Accuracy Rating T4; Cold Resistance T5, Dexterity T7, the lowest level. | Mana T5, Life T4, Evasion Rating T3, Chaos Resistance T3 (the hardest, spawn weight 250). |
| `rare-no-target.txt` | Issue #28's belt, Heavy Belt, item level 82: Charm Effect Duration T3, Flask Mana Recovery T5, the lowest level; Stun Threshold T5, Life Regeneration T5. | Life T1 (the hardest), Mana T2, Cold T3, Fire T3. |
| `magic-one-good.txt` | Magic amulet: Mana T2 (a top-two tier), no suffix. | Mana T6, Life T8 (the essence's), Fire T5. |
| `magic-good-and-bad.txt` | Magic amulet: Mana T2 (a top-two tier); Intelligence T5. | As `magic-one-good`. |
| `rare-whittle-certain.txt`, `rare-whittle-blocked.txt` | Rare ring: Mana T5, Rarity of Items T3, the one lowest level, Accuracy Rating T3; Fire Resistance T5. The same item twice; the second case blocks Omen of Whittling. | Mana T5, Life T4 (missing), Fire T5. |
| `rare-2p1s-necromancy-blocked.txt` | `rare-2p1s-prefix-missing`'s ring again; the case blocks Omen of Sinistral Necromancy. | As `rare-2p1s-prefix-missing`. |
| `body-armour-prefix-no-pool.txt` | Rare Chieftain Cuirass (str), item level 82, no implicit: Life T5, increased Armour T2; Fire Resistance T3. The class has desecrated suffixes only. | Life T5, increased Armour T2, Spirit T3 (missing), Fire T3. |
| `rare-desecrated-target.txt` | The 2P/1S ring with a revealed desecrated Attack Damage while on Low Life prefix (its one tier, level 65) in Mana's place, then Life T4; Fire Resistance T5. | The desecrated prefix T1, Life T4, Accuracy Rating T3 (missing), Fire T5. |
| `rare-wrong-reveal.txt` | The 2P/1S ring plus a revealed desecrated Remnant effect prefix (level 65), not a target: a reveal that offered none. | As `rare-2p1s-prefix-missing`. |
| `rare-wrong-reveal-same-side-exalt.txt` | `rare-wrong-reveal`'s ring without its Life prefix: Mana T5 and the desecrated Remnant effect prefix; Fire Resistance T5. One prefix slot free. | Mana T5, Life T4 (missing, the hardest), Fire T5. |
| `rare-certain-removal-first.txt` | `rare-fractured`'s ring with Fire Resistance T5, the lowest level, and an unrevealed desecrated suffix. | Mana T4, Life T4 (missing), Fire T5, the desecrated Skill Speed suffix T1 (missing, the hardest). |
| `rare-uncertain-removal-keeps-order.txt` | The same ring with its Mana not fractured. | As `rare-certain-removal-first`. |
| `rare-uncertain-removal-keeps-order.txt` again | Two cases: `rare-uncertain-removal-keeps-order` blocks Omen of Sinistral Erasure, `whittle-erasure-certain` does not, and there the prefixes' lowest level, Accuracy Rating T3, is certain to go. | As `rare-certain-removal-first`. |
| `rare-whittle-fractured-lowest.txt` | Rare ring: Mana T5, Rarity of Items T2, Accuracy Rating T3; a fractured Fire Resistance T6, the lowest level. The case is `whittle-over-fractured-lowest`. | Mana T5, Life T4 (missing), Fire T6. |
| `reroll-swap-lowest-loss.txt` (below) | The cases `alloy-only-target` and `alloy-only-target-keeps-the-crafted-place`. | Mana T4 and Swift Alloy's own modifier (missing); the second case adds Mana Regeneration Rate T2 (missing), which Essence of Hysteria adds. |
| `rare-prefixes-full.txt`, `rare-prefixes-full-dextral-blocked.txt` | Rare Amethyst Ring, item level 76: Mana T4, Life T1, Accuracy Rating T4, the lowest level; Fire Resistance T4. The prefixes are full. The same item twice; the second case blocks Omen of Dextral Exaltation. | Mana T4, Life T4, Accuracy Rating T4, Fire T4, Cold Resistance T2 (missing, the hardest), Lightning Resistance T3 (missing). |
| `rare-suffixes-full.txt` | Rare ring: Mana T4; Fire Resistance T4, Cold Resistance T5, the lowest level, and a revealed desecrated Skill Speed suffix (`of Ulaman`). The suffixes are full. | Mana T4, Life T4 (missing, the hardest), Fire T4, Cold T5, the desecrated Skill Speed suffix T1. |

## Reroll case items

One per case in `reroll-cases.json` (but one item two cases share), named
by the case id, built the same
way. `reroll.rs` keeps the real target ids and floors behind each case's
aliases. The swap cases' targets are maximum Mana T4 (prefix) and Mana
Regeneration Rate T2 (suffix), which Essence of Hysteria adds at T2 on
rings with its tier's values; a lower tier of it is its family's
conflict. The others' are Mana T4, Life T4 and Fire Resistance T4 on a
ring.

| File | Item | Targets (floor) |
|---|---|---|
| `reroll-fractured-start.txt` | Rare Amethyst Ring, item level 76: a fractured Mana T4, Accuracy Rating T3; Cold Resistance T5, Lightning Resistance T5. | Mana T4, Life T4 (missing), Fire T4 (missing). |
| `reroll-unfractured-start.txt` | The same ring with its Mana not fractured. | As `reroll-fractured-start`. |
| `reroll-fractured-non-target.txt` | Rare ring: a fractured Accuracy Rating T3 (not a target), Evasion Rating T4; Cold Resistance T5. | Mana T4, Life T4, Fire T4, all missing. |
| `reroll-bought-fractured-base.txt` | Rare Obsidian Dagger, item level 82: a fractured Adds Physical Damage T4; Intelligence T4. | Adds Physical Damage T4, Critical Hit Chance T2 (missing). |
| `reroll-jewel-two-two.txt` | Rare Sapphire, item level 82 (two slots a side): a fractured Curse Magnitudes, Trap Damage; Curse Duration, Mana Regeneration Rate. | Curse Magnitudes, Chill Duration (missing). |
| `reroll-safe-swap.txt`, `reroll-safe-swap-forced.txt` | Rare ring: a fractured Mana T4; Mana Regeneration Rate T5 (the target's lower tier), Lightning Resistance T5. The same item twice; the second case runs under `forced`. | Mana T4, Mana Regeneration Rate T2 (missing). |
| `reroll-safe-swap-order.txt` | The same ring with its suffixes listed the other way round. | As `reroll-safe-swap`. |
| `reroll-safe-swap-nested.txt` | `reroll-safe-swap`'s ring plus Cold Resistance T4. | As `reroll-safe-swap`. |
| `reroll-swap-lowest-loss.txt` | Rare ring: Mana T4 (not fractured), Accuracy Rating T3; Cold Resistance T5. Two cases read it: this one, whose swap is certain with Omen of Dextral Crystallisation since 2026-12-23 (the name is older), and `reroll-swap-both-omens-blocked`, the lowest loss. | As `reroll-safe-swap`. |
| `reroll-swap-omen-other-side.txt` | Rare ring: Mana T4 and Accuracy Rating T3, both throwaways; Fire Resistance T4. | Mana Regeneration Rate T2 (missing), Fire T4. |
| `reroll-swap-targets-both-sides.txt` | Rare ring: Mana T4 and Accuracy Rating T3; Fire Resistance T4 and Cold Resistance T5. | Mana T4, Mana Regeneration Rate T2 (missing), Fire T4. |

## Marks cases

The cases of `marks-cases.json`. They are abstract, like every case file:
an engine test that reads one keeps the item text and the real target ids
behind its aliases itself. Every one is a rare ring but the four helmets of
the grades' lowest item levels.

| Case | What it pins |
|---|---|
| `mark-wrong-reveal-suffix` | A wrong desecrated suffix is marked with Auric Gold, the lowest Forgemark grade that works at item level 82; the bone and the reveal are used again, the forge is last. |
| `mark-wrong-reveal-suffix-vial` | The same with the three Forgemark currencies blocked: Rithva's vial, last in the order. |
| `mark-missed-essence-suffix` | A crafted junk suffix is marked, Essence of Hysteria fits again as the safe swap, which may take the mark 1 in 2. |
| `mark-plain-grade-at-item-level-64` | The same at item level 64, where the plain grade still works: Vermilion Gold. |
| `mark-side-without-room` | The suffix side is full of two targets and the junk: a mark frees no slot, so Omen of Light. |
| `mark-beside-fractured` | A fractured target on the item: no mark. |
| `mark-second-bloodmark` | A Bloodmark already on the item and the Forgemark currencies blocked: no second Bloodmark, Omen of Light, then the forge. |
| `mark-forgemark-beside-bloodmark` | The same with nothing blocked: a Forgemark beside the Bloodmark, one forge for both. |
| `mark-below-item-level-65` | The missed essence at item level 64 with the Forgemark currencies blocked: no vial fits. |
| `mark-greater-grade-below-item-level-35`, `mark-greater-grade-at-item-level-35` | A missed essence on a helmet at item levels 34 and 35 with the plain currency blocked: no mark, then Incurable Hide. A helmet, because Essence of Hysteria's modifier there is of a level these items reach (5; on a ring 55). |
| `mark-perfect-grade-below-item-level-50`, `mark-perfect-grade-at-item-level-50` | The same at item levels 49 and 50 with the Greater currency blocked too: no mark, then Undying Hide. |
| `mark-prefix-miss-forgemark` | A wrong desecrated prefix: a vial replaces a suffix only, a Forgemark goes on either side. |
| `mark-forge-last` | A Bloodmark held while two prefix targets are missing: the forge comes after both. |
| `mark-held-switch-off` | A Bloodmark held with the switch off: the route still ends at the forge. |
| `mark-held-forgemarks` | A Greater and an Upgrading Forgemark held: each keeps its slot, one forge finishes both. |
| `mark-loss-one-in-four`, `mark-loss-one-in-six` | A plain annulment beside one Bloodmark, on an item with four modifiers and with six. |
| `mark-waits-for-the-same-side-exalt` | A suffix exalt can still place the missing target beside the wrong reveal: the mark step waits, as Omen of Light does. |

## Last-resort cases

The cases of `last-resort-cases.json`, abstract like the marks cases. Every
one is a rare ring but the three amulets; `slots.rs` stands the five family
cases of a Bloodforged target on an amulet or a trap, since no modifier of a
ring shares a family with one of its Bloodforged ones. The first group's
item is two target prefixes and one junk, one target suffix, and a third
prefix target missing.

| Case | What it pins |
|---|---|
| `last-resort-removal-could-take-target` | The annulment may take a target, Omen of Sinistral Erasure blocked: Eternal Gold marks the junk, the target awaits it, the forge is next. |
| `last-resort-erasure-whittle-first` | The same item with that omen not blocked: the junk is the prefixes' lowest level, so the whittle with it is a certain way out and nothing is marked. |
| `last-resort-removals-blocked` | Every removal blocked: the same, once no other step is left. |
| `last-resort-certain-removal-first` | A certain whittle: no mark. |
| `last-resort-free-slot-add-first`, `last-resort-blocked-side-with-a-free-slot` | A free slot an add fits, on a side that is not blocked and on one that is: no mark. |
| `last-resort-no-target-missing` | Junk beside every target: done, no mark. |
| `last-resort-beside-fractured` | A fractured target on the item: no mark. |
| `last-resort-target-not-in-pool`, `last-resort-no-fitting-grade-holds-the-target` | A desecrated-pool target, and one only a grade that does not work here holds: no mark. |
| `last-resort-highest-grade-that-holds-the-target` | The Greater grade is the highest that holds the target. |
| `last-resort-family-first` | The junk of the target's family is marked, not the first listed. |
| `last-resort-switch-off`, `last-resort-switch-off-no-offer` | The switch off: the routes as without the rule, with an offer and without one. |
| `last-resort-bare-forgemark-at-item-level-64` | A bare Forgemark already on the item where the plain grade's currency works: the target awaits it. |
| `last-resort-bare-forgemark-above-item-level-64` | The same at item level 65: its grade is not known, so nothing awaits it and the annulment that may take it is next. |
| `last-resort-forge-miss-fails`, `last-resort-after-a-missed-forge` | A target awaiting a mark already on the item, and what a missed forge leaves: no route. |
| `last-resort-two-marks-one-forge` | A mark on each side, one forge with two awaited targets. |
| `bloodforged-target-mark-and-forge` | The junk suffix takes Rithva's vial, the forge is last. |
| `bloodforged-target-marked-last` | The last ordinary target is placed first. |
| `bloodforged-target-fills-a-suffix-to-mark` | No suffix to mark and a free slot: an exalt adds one. |
| `bloodforged-target-no-suffix-to-mark` | No suffix to mark and no free slot: no route. |
| `bloodforged-target-below-item-level-65`, `bloodforged-target-last-resort-off` | No vial works, and the switch is off: no route. |
| `bloodforged-target-preferred-vial`, `bloodforged-target-other-vial`, `bloodforged-target-one-vial-blocked` | An amulet's two vials: the preferred one, the other when it is blocked, and none when only the blocked one gives the target. |
| `bloodforged-target-beside-an-awaited-one` | A Forgemark and a Bloodmark before one forge. |
| `bloodforged-target-family-suffix-first` | The junk suffix of the target's family is marked, not the first listed. |
| `bloodforged-target-family-not-markable`, `bloodforged-target-two-suffixes-of-its-family` | A junk prefix of its family, or two junk suffixes of it: one stays whatever is marked, so nothing is, and no route. |
| `bloodforged-target-family-of-another-target` | Another target of its family: no route. |
| `bloodforged-target-bloodmark-beside-its-family` | A Bloodmark already on the item beside a suffix of its family: awaited by nothing, so no forge and no route. |

## Catalysing cases

The cases of `catalysing-cases.json`, over items of the table above.

| Case | Item | What it pins |
|---|---|---|
| `catalysing-prefix-slam` | `rare-2p1s-necromancy-blocked` | On Perfect: the omen, then the side omen, with the catalyst of the last target's tag, at the count of the item level above the item's. |
| `catalysing-open-side-greater` | `rare-suffixes-full` | On Greater, the other side full: no side omen. |
| `catalysing-switch-off` | `rare-suffixes-full` | The switch off: the Perfect slam it always had. |
| `catalysing-omen-blocked`, `catalysing-catalyst-blocked` | `rare-suffixes-full` | The omen, or the target's catalyst, blocked: the plain slams. |
| `catalysing-grade-blocked` | `rare-suffixes-full` | The switch's orb blocked: no other grade takes its place, the plain Greater slam is next. |
| `catalysing-two-suffixes` | `rare-prefixes-full` | Two targets missing: one modifier per slam, never with Omen of Greater Exaltation. |
| `catalysing-class-without` | `body-armour-prefix-no-pool` | A class no catalyst is used on: nothing changes. |

## Walk states (`walks/`)

The states after each step of `seeds_v2.rs`'s walks, starting from the
case items above.

| File | What it is |
|---|---|
| `close-closed.txt` | The 2P/1S ring with Cold and Lightning Resistance T5: the suffix side closed. |
| `close-complete.txt` | The closed ring plus Accuracy Rating T2: done. |
| `close-slam-miss.txt` | The closed ring plus Evasion Rating T3: the slam on the open side missed. |
| `clean-cleaned.txt` | Issue #28's ring with Accuracy Rating annulled. |
| `clean-two-prefixes.txt` | The cleaned ring plus Life T1 and Evasion Rating T2: a Greater slam's two prefixes. |
| `clean-complete.txt` | That ring plus Chaos Resistance T2: done. |
| `clean-target-annulled.txt` | Issue #28's ring with the Mana target annulled instead. |
| `essence-rare.txt` | `magic-one-good` after the Lesser Essence of the Body: Rare, Mana T2 and Life T8. |
| `essence-desecrated.txt` | The same with an unrevealed desecrated suffix. |
| `essence-revealed-fire.txt` | The reveal as Fire Resistance T3 (desecrated): done. |
| `essence-revealed-wrong.txt` | The reveal as Cold and Chaos Resistances: a miss. |
| `essence-wrong-kept-fire.txt` | That miss with Fire Resistance T2 from the suffix exalt, the desecrated Cold and Chaos Resistances kept (Omen of Light waits for the same-side exalt): done. |
| `augment-fire.txt` | `magic-one-good` with Fire Resistance T2 from a Perfect augment. |
| `augment-miss.txt` | `magic-one-good` with Strength T1 instead. |
| `augment-essence.txt` | `augment-fire` after the essence: Rare, Mana, Life T8, Fire T2: done. |
| `reroll-safe-swap-lower-tier-gone.txt` | `reroll-safe-swap` after its split annulment took the lower tier: the swap's turn (`reroll.rs`). |
| `reroll-safe-swap-junk-gone.txt` | The same after it took the Lightning Resistance: the lower tier stays, the Chaos Orb's turn. |
