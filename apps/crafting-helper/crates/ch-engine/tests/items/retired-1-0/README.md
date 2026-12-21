# Blueprints game version 1.0 retired

The blueprint files as they were shipped when 1.0 came out (with the fact ids
of the 1.0 spec), kept as tests. `tests/shipped.rs` checks that the loader
refuses each one and prints why; `tests/fracture.rs` reads the old Fracturing
Orb rule off `fracture-first`.

| File | Why 1.0 refuses it |
|---|---|
| `fracture-first.toml` | Essence of the Abyss put its mark among the four modifiers the Fracturing Orb needs. Since 1.0 the four must be modifiers the orb can fracture, and the mark is not counted as one (`abyss-mark-unfracturable`, not established). It also names the one shield class that 1.0 split in three. The shipped `fracture-first` is its rework, without the essence. |
| `time-lost-jewel-radius.toml` | The Contempt modifier is fractured and crafted since 1.0: its removal step is impossible, and the Ancient Potent Liquid Melancholy after it would be a second crafted modifier. |
