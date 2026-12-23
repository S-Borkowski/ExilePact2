# Last-resort recording

`off-baseline.txt` is what `tests/last_resort.rs` holds a craft with last
resort off to (`last_resort_off_plans_as_before_baseline`): for real
fixtures and constructed items, each state-ordered blueprint's steps, the
steps it passes over and whether its chance is known, with marks off and on.
The engine wrote it before the last-resort step existed. It names steps,
currencies and outcomes only, no weight or percentage, so a data refresh
leaves it standing. A change of the route rules may need it written again;
a last-resort change must not.

The abstract cases are `../slots/last-resort-cases.json`'s.
