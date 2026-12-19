# Class lift items

What `tests/limits_classes.rs` plans over: the bone routes on One Hand
Swords, Two Hand Swords, Daggers, Traps and Jewels, which they name since
1.0.2 (docs/adr/0005-crafting-helper-no-limit-without-a-game-fact.md;
docs/models/crafting-slots-spec.md, Facts `jawbone-new-weapons` and
`rare-jewel-two-two`). **Every item text here is constructed**, not copied
from the game: it is written in the measured advanced layout
(docs/RUNTIME_DATA_MODELS.md § "Item text"), with affix names, tiers and
value ranges taken from `apps/crafting-helper/data/` so each modifier joins
its data modifier. That a grab of these classes reads at all rests on
poe2db's class names, which no copy from the game has confirmed. The tests
also read `../last-desecration/`, `../gear/`, `../slots/` and
`../side-recovery/` items, for the baselines and the owner's Talisman.

| File | What it is |
|---|---|
| `sword-rare-clean-last-desecration.txt` | Rare Sabre (One Hand Swords), item level 82: increased Physical Damage T3 ("Cruel") and adds Physical Damage T4 ("Annealed"); increased Attack Speed T3 ("of Fame"). One prefix target missing, so the rare-clean route desecrates for it with a jawbone. Also the slot model's case `sword-rare-clean-last-desecration`. |
| `jewel-rare-clean-last-desecration.txt` | Rare Sapphire (Jewels), item level 82: maximum Energy Shield T1 ("Shimmering"); Curse Duration T1 ("of Continuation") and Mana Regeneration T1 ("of Energy"), the suffixes full at two. One prefix target missing, so the rare-clean route desecrates for it with the Cranium; the catalyst route plans on it too. Also the slot model's case `jewel-rare-clean-last-desecration`. |
| `dagger-desecrated-target-missing.txt` | Rare Cinquedea (Daggers), item level 82: Cruel and Annealed; increased Critical Hit Chance T3 ("of Calamity"). The test aims a desecrated-only prefix (increased Damage with Ambushing skills) at the free prefix: the desecration takes a jawbone and names Sinistral Necromancy and no lord omen, Daggers being no lord class. |
| `trap-rare-prefix-missing.txt` | Rare Lethal Trap (Traps), item level 82: Cruel and Razor-sharp T3; of Calamity. A prefix target is missing, and the bone routes plan on it. |
| `two-hand-sword-four-modifiers.txt` | Rare Lithe Blade (Two Hand Swords), item level 82: Cruel and Accuracy Rating T3 ("Hunter's"); of Fame and Strength T3 ("of the Goliath"). Four modifiers, so `fracture-first` starts on it. |
| `jewel-four-modifiers.txt` | Rare Sapphire (Jewels), item level 82: Shimmering and increased Spell Damage T1 ("Mystic"); of Continuation and of Energy. Full at two and two; `fracture-first` starts on it and slams with a plain Exalted Orb. |
