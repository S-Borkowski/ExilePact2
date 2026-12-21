# Blueprints game version 1.0 retired

The blueprint files as they were shipped when 1.0 came out (with the fact ids
of the 1.0 spec), kept as tests. `tests/shipped.rs` checks that the loader
refuses each one and prints why; `tests/fracture.rs` reads the old Fracturing
Orb rule off `fracture-first`.

| File | Why 1.0 refuses it |
|---|---|
| `fracture-first.toml` | It names the one shield class that 1.0 split in three, and its `relies_on` names `abyss-mark-unfracturable`, the guides' claim that the orb never picks the Abyss mark, refuted since 1.0.3 and no longer an id a blueprint may name. Its Essence of the Abyss before the Fracturing Orb is no longer refused: the mark counts towards the orb's four (`abyss-mark-fracturable`). The shipped `fracture-first` is its rework, without the essence, which gains nothing when one target among four is one chance in four either way. |
| `time-lost-jewel-radius.toml` | The Contempt modifier is fractured and crafted since 1.0: its removal step is impossible, and the Ancient Potent Liquid Melancholy after it would be a second crafted modifier. |
