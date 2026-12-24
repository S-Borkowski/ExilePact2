# Last-resort recording

`off-baseline.txt` is what `tests/last_resort.rs` holds a craft with last
resort off to (`last_resort_off_plans_as_before_baseline`): for real
fixtures and constructed items, each state-ordered blueprint's steps, the
steps it passes over and whether its chance is known, with marks off and on.
The engine wrote it before the last-resort step existed. It names steps,
currencies and outcomes only, no weight or percentage, so a data refresh
moves it only where the weights choose a step. A change of the route rules
may need it written again; a last-resort change must not.

The weights moved it once, on 2026-12-24, when the game's patch 1.0.1 made
the rings' damage prefixes roll more and their life regeneration less often.
Ten lines changed, all `essence-desecrate-double-slam` on five rings, with
marks off and on. That blueprint desecrates for the hardest target left, the
one with the lowest chance. On these rings that was increased Chaos Damage
(7 slams in 100 on `rare-prefixes-full`, 9 now) and is now the life
regeneration (9 in 100, 7 now), so the bone goes to the suffix side and the
slam to the prefix side. No other line moved.

The abstract cases are `../slots/last-resort-cases.json`'s.
