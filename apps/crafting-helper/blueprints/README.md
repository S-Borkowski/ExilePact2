# Blueprints

The crafting helper's crafting techniques, one TOML file each, named
`<id>.toml`. Every `.toml` file here is embedded in the app at build time
(`ch-blueprint`'s `build.rs`); this README is not.

- How to write one, every key, the ids and the outcome rules:
  [`docs/crafting-helper/blueprints.md`](../../../docs/crafting-helper/blueprints.md)
- Check a file or this whole folder after an edit:

  ```sh
  cargo run --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --example check_blueprints -- apps/crafting-helper/blueprints
  ```

  Each error is one `<path>:<line>:<col>: <message>` line. Then run
  `cargo test --manifest-path apps/crafting-helper/Cargo.toml --locked -p ch-engine --test shipped`.

The seventeen files here are paraphrases, in our own words, of the source
each names in its `source` key; never paste a post's or a guide's text into
one. Each places at most one crafted modifier (an essence, alloy or
liquid emotion) on the item, as the game allows, and the check refuses one
that places two with no removal between them, or a second one after a
modifier nothing removes (Essence of the Breach's and the Contempt
liquids', since 1.0). One exception (1.0.2): in state order, a step bound
to `essence` after another step bound to `essence` aims at the same target
and runs only while the first one's modifier is gone, so it is no second
crafted modifier; `fractured-essence-swap`'s `essence-crystallised` is one
(`docs/crafting-helper/blueprints.md` § "One crafted modifier").

Seven of them are state-ordered (`order = "state"`): `close-a-side`,
`essence-desecrate-double-slam`, `magic-augment-essence` and
`rare-clean-then-slam` (since 0.1.1), `weapons-physical-generic` and
`body-armours-single-prefix` (since 0.1.4), and `fractured-essence-swap`
(since 0.2.0). The engine takes the first
step whose guard holds on the item as it stands, so a craft can start
mid-way, and the route preview is the path the craft takes if each step
hits. The first six paraphrase published 0.5 crafting guides (the URL and
its fetch date are in each `source`); `fractured-essence-swap` paraphrases
the owner's statement of 2026-10-30 (an essence that must remove from a
full side never takes its fractured modifier, so with only throwaways
beside it there, one of them goes). Since 1.0.2 the first six carry the
`swap` placeholder step, as the two chaos reroll blueprints do, taken
only where its removal is certain (`docs/crafting-helper/blueprints.md`
§ "Placeholders"). Since 1.0.7 all eight list it twice, plain and then with
`side-omen`, on `side = "safe"`: the Crystallisation omen is named where
only it keeps the removal off the targets. The `essence-crystallised` step
of `fractured-essence-swap` takes the same side rule. Since 1.0.2 too, the first six but
`weapons-physical-generic` (no weapon class holds a resistance) and the
two chaos reroll blueprints carry one `flux` convert step with the four
fluxes before their `remove` (`remove-down`) step
(`docs/crafting-helper/blueprints.md` § "Fluxes in state order").
`magic-augment-essence`, `weapons-physical-generic` and
`body-armours-single-prefix` carry an `alchemy` step after `transmute`
and a `regal` step after `essence`, and `close-a-side` and
`rare-clean-then-slam` have a plain `chaos` step last before their
last-resort and `forge` steps, each taken only
where the step before it is no candidate (since 1.0.2;
`docs/crafting-helper/blueprints.md` § "State-ordered blueprints").
Since 1.0.4 the first six and `chaos-reroll` carry a `mark-missed` step
directly before their `remove-desecrated` step and end with a `forge`
step: with marks turned on for the craft, a missed desecrated or crafted
modifier becomes a Forgemark or Bloodmark to free its place, and an item
that holds one ends at the Forgemaster's Bench
(`docs/models/crafting-slots-spec.md` § "Marks as recovery"). Since 1.0.5
the same seven carry `mark-last-resort` and `fill-to-mark` directly before
their `forge` step. With last resort turned on for the craft, a modifier no
safe removal is left for becomes a Forgemark, for the forge to turn into a
missing target or not (§ "The last-resort mark"); `fill-to-mark` gives a
Bloodvial a suffix to replace, for a Bloodforged target only, which
`mark-last-resort` then marks for with a Bloodvial (§ "A Bloodforged
target"). The two that
need a fractured modifier, `fractured-essence-swap` and
`chaos-reroll-fracture-first`, carry none of these: nothing beside a
fractured modifier can be marked. Each
names in `relies_on` the facts its route leans on
that no official source states. The other ten are listed:
seven from the owner's Discord paste of 2026-10-28, `fracture-first`
and `full-rare-desecration-rescue` from the guides (0.1.4), and
`jewellery-catalyst-exalt` from the domistae PoE2 Crafting Codex (0.2.0,
issue #40: catalysts before a slam with Omen of Catalysing Exaltation and
the hardest target's side omen on a ring or amulet, a miss annulled on
its side), which name their not-established facts in `relies_on` too.
Since 0.2.0 every desecration that carries `side-omen` on a blueprint
with a weapon class, Amulets or Rings carries `lord-omen` too: the
target lord's omen (Sovereign, Liege, Blackblooded) beside the
Necromancy omen, for a desecrated target of one lord. Each state-ordered one
places the last missing target on a rare
with no desecrated modifier by a desecration on its side and a reveal
(`desecrate-last`, and `reveal-last` and `light-last` where the blueprint
has no reveal of its own, all bound to `last-remaining`), where the class has a desecrated modifier on that side
at the item's level and neither the bone nor the Necromancy omen is
blocked; otherwise the step taken instead says why.

One more of the owner's posts shipped until 1.0, `time-lost-jewel-radius`:
the game no longer allows its craft, and the file is kept as a test under
`crates/ch-engine/tests/items/retired-1-0/` (its README says why it is
refused). `gloves-crit-melee`, retired with 1.0 because critical damage no
longer rolls on gloves, ships again since 1.0.2: the modifier only Essence
of Hysteria adds there can now be a target (an essence-only target).

The rules the files here follow and the facts table are
[`docs/models/crafting-slots-spec.md`](../../../docs/models/crafting-slots-spec.md);
`crates/ch-engine/tests/slots.rs` holds the engine to the slot model on
the spec's representative crafts for the first four, and
`crates/ch-engine/tests/seeds_v2.rs` walks each of them through a hit and
a miss; `crates/ch-engine/tests/seeds_guides.rs` walks the four from the
guides through a hit, a miss and a start they refuse;
`crates/ch-engine/tests/essence_swap.rs` plans `fractured-essence-swap` on
a ring, a quiver and a Dusk Ring, the survival of an unrevealed
desecrated modifier and each outcome's next step included;
`crates/ch-engine/tests/seeds_codex.rs` walks `jewellery-catalyst-exalt`
through a hit, a miss and the starts it refuses, and
`crates/ch-engine/tests/lord_omen.rs` pins the lord omen.
