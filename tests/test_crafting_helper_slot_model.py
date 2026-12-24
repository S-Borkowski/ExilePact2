"""tools/crafting_helper/slot_model.py: the slot model, its case file and its spec.

The model is built from `docs/models/crafting-slots-spec.md` alone and holds
the engine to the spec through the shared case file
`apps/crafting-helper/crates/ch-engine/tests/items/slots/cases.json`.

Baselines (how things stand without the v2 routes):

- an Exalted Orb with no side omen can land in the prefix slot the owner's
  2P/1S craft still needs (`test_baseline_an_unrestricted_exalt_...`);
- the listed `fill-desecrate-exalt`, read as written, names a plain
  `exalted-orb` first on that craft;
- its starts reject a rare with one target (#28);
- an item that already has its desecrated modifier keeps its slam (#32's
  second test: `test_a_desecrated_item_keeps_its_slam`).

Targets: every case projects as `cases.json` records, the records keep what
the spec's "Representative crafts" says must hold (written out here, apart
from the case file, so neither can drift to match the other), and the
spec's invariants hold over every case and route. Each invariant keeps a
control beside it: an item or a blocked list on which the rule has to act,
or a mutated record the checker has to refuse.
"""
import copy
import dataclasses
import itertools
import json
import re
import sys
import tomllib
import unittest
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from tools.crafting_helper import slot_model as sm  # noqa: E402

CASES = ROOT / "apps" / "crafting-helper" / "crates" / "ch-engine" / "tests" / "items" / "slots" / "cases.json"
SPEC = ROOT / "docs" / "models" / "crafting-slots-spec.md"
BLUEPRINT_DIR = ROOT / "apps" / "crafting-helper" / "blueprints"

# What Path of Exile 2 1.0 changed in the facts table: each fact's label,
# words its text must hold, and sources it must name.
PATCH_1_0 = "https://pathofexile2.com/community/post/683"
KEYWORDS = "https://poe2db.tw/us/Keywords"
SIMULATOR = "https://beta.craftofexile.com/?game=poe2"
SIMULATOR_WORDS = "simulator (Craft of Exile 2), not measured in game"
FACTS_1_0 = {
    "fracture-four-mods": ("documented", ["four fracturable", "no fractured modifier"],
                           [PATCH_1_0, "https://poe2db.tw/us/Fracturing_Orb"]),
    "fractured-not-removed": ("documented", ["Whittling"], [KEYWORDS]),
    "desecrated-unfracturable": ("documented", ["desecrated"], [PATCH_1_0, KEYWORDS]),
    "unrevealed-unfracturable": ("simulator", ["200"], [SIMULATOR]),
    "fracture-count-excludes-unfracturable": ("not established", ["four"], [PATCH_1_0, SIMULATOR]),
    "abyss-mark-unfracturable": ("refuted", ["46", "200"], [SIMULATOR]),
    "abyss-mark-fracturable": ("simulator", ["46 of 200"], [SIMULATOR]),
    "side-crystallisation": ("documented", ["alloy"], [PATCH_1_0, "https://poe2db.tw/us/Omen"]),
    "breach-contempt-fractured-crafted": (
        "documented", ["Essence of the Breach", "Contempt"],
        [PATCH_1_0, "https://poe2db.tw/us/Essence", "https://poe2db.tw/us/Liquid_Emotions"]),
    "flux-one-random": ("documented", ["one random"], [PATCH_1_0]),
    "one-crafted-one-desecrated": ("documented", [], [KEYWORDS]),
    "mark-desecration-removes-mark": ("documented", ["always"], [KEYWORDS]),
    "legacy-omens": ("documented", [], ["https://www.pathofexile.com/api/trade2/data/static"]),
}

# What the game's patch 1.0.1 changed there, in the same shape. GGG's notes
# were read in a copy; its own post did not load.
PATCH_1_0_1 = "https://patchbot.io/games/path-of-exile-2/articles/2837-101-patch-notes"
FACTS_1_0_1 = {
    "jawbone-new-weapons": ("documented", ["One Hand Swords, Two Hand Swords, Daggers and Traps", "rare weapon"],
                            [PATCH_1_0_1, "https://poe2db.tw/us/Stackable_Currency"]),
    # Belts and Quivers are still a reading
    "lord-omen-classes": ("not established", ["Belt", "Quiver", "One Hand Swords, Two Hand Swords, Daggers and Traps"],
                          [PATCH_1_0_1, "https://poe2db.tw/us/Omen"]),
}

# The facts the chaos reroll, the conflicts and the safe swaps rest on: each
# one's label and words its text must hold.
ROUTE_FACTS = {
    "family-excludes": ("simulator", ["19 of 19", SIMULATOR_WORDS]),
    "chaos-replacement-family": ("simulator", ["200", SIMULATOR_WORDS]),
    "chaos-replacement-side": ("not established", ["not counted by side"]),
    "chaos-only-fractured-adds": ("simulator", ["200 of 200", "removes none", SIMULATOR_WORDS]),
    "void-flux-cold-tiers": ("simulator", ["20 tries", "T8 becomes chaos T6", SIMULATOR_WORDS]),
    "swap-family-refused": ("simulator", ["refused", "Infinite", "checks 4 and 5", SIMULATOR_WORDS]),
    "crafted-second-refused": ("simulator", ["200 of 200", "check 6", SIMULATOR_WORDS]),
    "essence-full-side-removal": ("simulator", ["fractured", "check 8", SIMULATOR_WORDS]),
    "full-desecration-same-side": ("simulator", ["72, 67 and 61 of 200", "58, 61 and 81 of 200", SIMULATOR_WORDS]),
    "essence-takes-desecrated": ("not established", ["desecrated", "owner"]),
    "crystallisation-special-essences": ("simulator", [
        "Hysteria", "corrupted", "200 suffixes", "a lone unrevealed desecrated", "refused 200 of 200", SIMULATOR_WORDS]),
    # the simulator's checks of 2026-12-23 and 2026-12-24
    "whittling-mod-level": ("simulator", ["197 times", "3 tries were not readable", SIMULATOR_WORDS]),
    "whittling-skips-fractured": ("simulator", ["200 of 200", SIMULATOR_WORDS]),
    "whittling-tied-level": ("simulator", ["102 and 97 of 200", SIMULATOR_WORDS]),
    "whittling-with-erasure": ("simulator", [
        "199 of the 199", "with the Sinistral omen the lowest prefix went 200 of 200",
        "Whittling alone took the item's lowest 200 of 200", SIMULATOR_WORDS]),
    "catalysing-with-side-omen": ("simulator", ["300", "118", "39.4%", "computed", "1,763", SIMULATOR_WORDS]),
    "catalysing-favour": ("simulator", ["five times", "that is a reading", SIMULATOR_WORDS]),
    "catalyst-quality-per-use": ("simulator", ["16.8 at 82", "seven item levels", SIMULATOR_WORDS]),
    "fracture-equally-likely": ("simulator", ["50, 51, 44 and 55", SIMULATOR_WORDS]),
    "fracture-any-class": ("simulator", ["jewel", SIMULATOR_WORDS]),
    "rare-jewel-two-two": ("not established", ["check 7"]),
    # Forgemarks and Bloodmarks (2026-12-22, § "Marks as recovery"): the
    # simulator's counts where one was recorded, and where none was, so said
    "bench-mark-frees-place": ("simulator", ["at once", "number of tries is not recorded", SIMULATOR_WORDS]),
    "bench-mark-fills-slot": ("simulator", ["family", "number of tries is not recorded", SIMULATOR_WORDS]),
    "bench-mark-removable": ("simulator", ["48 of 200", "53 of 200", "28 of 200", SIMULATOR_WORDS]),
    "bench-mark-unfracturable": ("simulator", ["0 of 200", "does count", "owner", SIMULATOR_WORDS]),
    "forge-marks-fractured": ("simulator", ["600 of 600", "not crafted", SIMULATOR_WORDS]),
    "forgemark-ordinary-pool": ("simulator", ["33 of 200", "below level 50", SIMULATOR_WORDS]),
    "bench-mark-limits": ("simulator", ["level 64", "level 65", "at most one Bloodmark", SIMULATOR_WORDS]),
    # 1.0.5: the assumed wording stays assumed, the split stays the simulator's
    "forgemark-grade-wording": ("not established", ["Greater Forgemark", "Perfect Forgemark", "Assumed, not measured"]),
    "forge-upgrading-one-tier": ("documented", ["one tier higher", "not random"]),
    "bloodforged-pool": ("documented", ["modifier level 65", "No weight is known"]),
    "bloodforged-vial-split": ("simulator", ["2026-12-22", "7 of the 9", "not odds", SIMULATOR_WORDS]),
    "swap-removal-takes-mark": ("not established", ["counted", "60 and 72 of 200", "56 of 200",
                                                    "liquid emotion were not tried", SIMULATOR_WORDS]),
    "whittling-beside-mark": ("not established", ["never certain"]),
}

V2 = [
    "close-a-side",
    "essence-desecrate-double-slam",
    "magic-augment-essence",
    "rare-clean-then-slam",
]
OWNERS_CRAFTS = [
    "rare-2p1s-prefix-missing",
    "magic-two-good",
    "rare-fractured",
    "rare-one-target",
    "rare-no-target",
    "magic-one-good",
    "magic-good-and-bad",
]
# The whittle's positive control and its blocked pair: required cases, so
# neither can be dropped from the case file silently.
WHITTLE_CONTROLS = ["rare-whittle-certain", "rare-whittle-blocked"]
# The whittle with an Erasure omen, and one past a fractured lowest level
# (2026-12-24, § "Removals").
ERASURE_CASES = ["whittle-erasure-certain", "whittle-over-fractured-lowest"]
# A target only an alloy adds, alone and beside an ordinary target a swap
# adds (2026-12-24, § "A target only an essence or alloy adds").
ESSENCE_ONLY_CASES = ["alloy-only-target", "alloy-only-target-keeps-the-crafted-place"]
# The last-target desecration (#32): where it cannot apply (a blocked
# Necromancy omen, no pool on the side, a desecrated target already on the
# item) and its wrong-reveal loop.
LAST_TARGET_CASES = [
    "rare-2p1s-necromancy-blocked",
    "body-armour-prefix-no-pool",
    "rare-desecrated-target",
    "rare-wrong-reveal",
]
# Certain removals first (2026-10-30): a certain removal later in file
# order taken before an earlier candidate, and its control, whose removal
# may take a target.
CERTAIN_FIRST_CASES = [
    "rare-certain-removal-first",
    "rare-uncertain-removal-keeps-order",
]
# A wrong reveal waits for the same-side exalt (2026-10-30, #37): Omen of
# Light passed over while a prefix exalt can still place a target there.
LIGHT_WAITS_CASES = [
    "rare-wrong-reveal-same-side-exalt",
]
# A side Exaltation omen with the other side full (2026-10-31, #42): the
# exalt can only land on the open side, so the omen is left out; with the
# Dextral omen blocked the exalt is still taken.
SIDE_EXALT_FULL_CASES = [
    "rare-prefixes-full",
    "rare-prefixes-full-dextral-blocked",
    "rare-suffixes-full",
]
# The classes 1.0.2 adds to the bone routes: a sword (jawbone-new-weapons)
# and a rare jewel at two and two (rare-jewel-two-two).
NEW_CLASS_CASES = [
    "sword-rare-clean-last-desecration",
    "jewel-rare-clean-last-desecration",
]
# The game's patch 1.0.1: the lord omens work on daggers too, so Ulaman's
# desecrated target gets his omen there; the control is a belt, which still
# names none.
LORD_CLASS_CASES = [
    "dagger-rare-clean-lord-target",
    "belt-rare-clean-lord-target",
]
# 1.0.2's safe swap on every state route (§ "Safe swaps", "Which blueprints
# carry it"): a ring whose suffixes are full of non-targets.
SWAP_CASES = [
    "swap-rare-clean-safe",
]
# 1.0.2's flux in state order (§ "A flux in state order"): a ring with one
# lightning resistance that is no target, and one whose suffixes are full
# beside a certain removal.
FLUX_CASES = [
    "flux-state-certain",
    "flux-state-before-removal",
]
# 1.0.2's Regal, Alchemy and plain Chaos Orb in state order (§ "Regal,
# Alchemy and Chaos in state order"): a magic ring no essence finishes, a
# normal ring with the transmutes blocked, and a rare ring of non-targets
# with the exalts blocked.
CURRENCY_CASES = [
    "regal-magic-no-essence",
    "alchemy-normal-start",
    "chaos-state-add",
]

GREATER ="omen-of-greater-exaltation"
SIN_EX, DEX_EX = "omen-of-sinistral-exaltation", "omen-of-dextral-exaltation"
SIN_ANN, DEX_ANN = "omen-of-sinistral-annulment", "omen-of-dextral-annulment"
SIN_CRY, DEX_CRY = "omen-of-sinistral-crystallisation", "omen-of-dextral-crystallisation"
WHITTLING = "omen-of-whittling"
SIN_ERA, DEX_ERA = "omen-of-sinistral-erasure", "omen-of-dextral-erasure"
# Blocked where a test needs a removal that no whittle makes certain.
ERASURES = frozenset({SIN_ERA, DEX_ERA})
SIN_NEC, DEX_NEC = "omen-of-sinistral-necromancy", "omen-of-dextral-necromancy"
ECHOES = "omen-of-abyssal-echoes"
LIGHT = "omen-of-light"
SOVEREIGN, LIEGE = "omen-of-the-sovereign", "omen-of-the-liege"
ESSENCE = "<the case's essence>"
# The lord omens and the classes they work on, written from the spec's
# § "`lord-omen`" apart from the model's own tables.
LORD_OMEN = {"ulaman": SOVEREIGN, "amanamu": LIEGE, "kurgal": "omen-of-the-blackblooded"}
LORD_CLASSES = {
    "Wands", "One Hand Maces", "Sceptres", "Spears", "Bows", "Staves", "Two Hand Maces",
    "Quarterstaves", "Crossbows", "Talismans", "Amulets", "Rings",
    # since the game's patch 1.0.1
    "One Hand Swords", "Two Hand Swords", "Daggers", "Traps",
}
# The cases whose targets include a desecrated-pool one, each with its lord
# (the lord every tier of the real modifier the case's item text holds names).
LORD_TARGETS = {
    "rare-desecrated-target": ("p1", "ulaman"),
    "magic-two-good": ("p3", "amanamu"),
    "rare-certain-removal-first": ("s2", "ulaman"),
    "rare-uncertain-removal-keeps-order": ("s2", "ulaman"),
    "rare-suffixes-full": ("s3", "ulaman"),
    "dagger-rare-clean-lord-target": ("p3", "ulaman"),
    "belt-rare-clean-lord-target": ("s2", "ulaman"),
}

# The steps the last-target desecration takes on a prefix (suffix).
DESECRATE_PREFIX = [("desecrate", "prefix", "desecrate", [SIN_NEC]), ("reveal", None, "reveal", [ECHOES])]
DESECRATE_SUFFIX = [("desecrate", "suffix", "desecrate", [DEX_NEC]), ("reveal", None, "reveal", [ECHOES])]
# The owner's craft before the rule, and wherever it cannot apply.
CLOSE_THEN_SLAM = [
    ("fill", "suffix", "exalted-orb", [GREATER, DEX_EX]),
    ("add-wanted", "prefix", "perfect-exalted-orb", []),
]
SIDE_SLAM_PREFIX = [("add-wanted", "prefix", "perfect-exalted-orb", [SIN_EX])]
LIGHT_OFF = ("remove-desecrated", None, "orb-of-annulment", [LIGHT], True)
# The slam on the one open side when the other is full (#42): no side
# Exaltation omen; Greater where two targets fit.
FULL_PREFIXES_SLAM = [("add-wanted", "suffix", "perfect-exalted-orb", [GREATER])]
FULL_SUFFIXES_SLAM = [("add-wanted", "prefix", "perfect-exalted-orb", [])]

# What the spec's "Representative crafts" says must hold, step by step:
# (goal, side, currency, omens[, certain]); `done` when the route must end
# there, `False` when only these first steps are pinned.
MUST_HOLD = {
    ("rare-2p1s-prefix-missing", "close-a-side"): (DESECRATE_PREFIX, True),
    ("rare-2p1s-prefix-missing", "essence-desecrate-double-slam"): (DESECRATE_PREFIX, True),
    ("rare-2p1s-prefix-missing", "rare-clean-then-slam"): (DESECRATE_PREFIX, True),
    ("rare-2p1s-prefix-missing", "magic-augment-essence"): "no-start-fits",
    ("rare-2p1s-necromancy-blocked", "close-a-side"): (CLOSE_THEN_SLAM, True),
    ("rare-2p1s-necromancy-blocked", "essence-desecrate-double-slam"): ([
        ("desecrate", "prefix", "desecrate", []),
        ("reveal", None, "reveal", [ECHOES]),
    ], True),
    ("rare-2p1s-necromancy-blocked", "rare-clean-then-slam"): (SIDE_SLAM_PREFIX, True),
    ("rare-2p1s-necromancy-blocked", "magic-augment-essence"): "no-start-fits",
    ("body-armour-prefix-no-pool", "close-a-side"): (CLOSE_THEN_SLAM, True),
    ("body-armour-prefix-no-pool", "essence-desecrate-double-slam"): (DESECRATE_PREFIX, True),
    ("body-armour-prefix-no-pool", "rare-clean-then-slam"): (SIDE_SLAM_PREFIX, True),
    ("body-armour-prefix-no-pool", "magic-augment-essence"): "no-start-fits",
    ("rare-desecrated-target", "close-a-side"): (CLOSE_THEN_SLAM, True),
    ("rare-desecrated-target", "essence-desecrate-double-slam"): (SIDE_SLAM_PREFIX, True),
    ("rare-desecrated-target", "rare-clean-then-slam"): (SIDE_SLAM_PREFIX, True),
    ("rare-desecrated-target", "magic-augment-essence"): "no-start-fits",
    ("rare-wrong-reveal", "close-a-side"): ([LIGHT_OFF] + DESECRATE_PREFIX, True),
    ("rare-wrong-reveal", "essence-desecrate-double-slam"): ([LIGHT_OFF] + DESECRATE_PREFIX, True),
    ("rare-wrong-reveal", "rare-clean-then-slam"): ([LIGHT_OFF] + DESECRATE_PREFIX, True),
    ("rare-wrong-reveal", "magic-augment-essence"): "no-start-fits",
    ("rare-wrong-reveal-same-side-exalt", "close-a-side"): (CLOSE_THEN_SLAM, True),
    ("rare-wrong-reveal-same-side-exalt", "essence-desecrate-double-slam"): (SIDE_SLAM_PREFIX, True),
    ("rare-wrong-reveal-same-side-exalt", "rare-clean-then-slam"): (SIDE_SLAM_PREFIX, True),
    ("rare-wrong-reveal-same-side-exalt", "magic-augment-essence"): "no-start-fits",
    ("magic-two-good", "essence-desecrate-double-slam"): ([
        ("add-wanted", None, ESSENCE, []),
        # the desecrated prefix is Amanamu's, on an amulet: Omen of the Liege
        ("desecrate", "prefix", "desecrate", [SIN_NEC, LIEGE]),
        ("reveal", None, "reveal", [ECHOES]),
        # the prefixes are full after the desecration, so the slam names no
        # Dextral Exaltation (it used to)
        ("add-wanted", "suffix", "perfect-exalted-orb", [GREATER]),
    ], True),
    ("magic-two-good", "close-a-side"): "no-start-fits",
    ("magic-two-good", "rare-clean-then-slam"): "no-start-fits",
    ("magic-two-good", "magic-augment-essence"): ([
        ("add-wanted", None, ESSENCE, []),
        ("add-wanted", "suffix", "perfect-exalted-orb", [GREATER, DEX_EX]),
        ("desecrate", "prefix", "desecrate", [SIN_NEC, LIEGE]),
        ("reveal", None, "reveal", [ECHOES]),
    ], True),
    ("rare-fractured", "close-a-side"): ([
        ("remove-unwanted", "prefix", "orb-of-annulment", [SIN_ANN], True),
    ] + DESECRATE_PREFIX, True),
    ("rare-fractured", "essence-desecrate-double-slam"): ([
        ("remove-unwanted", "prefix", "orb-of-annulment", [SIN_ANN], True),
    ] + DESECRATE_PREFIX, True),
    ("rare-fractured", "rare-clean-then-slam"): ([
        ("remove-unwanted", "prefix", "orb-of-annulment", [SIN_ANN], True),
    ] + DESECRATE_PREFIX, True),
    ("rare-fractured", "magic-augment-essence"): "no-start-fits",
    ("rare-one-target", "rare-clean-then-slam"): ([
        # a plain annulment until 2026-12-24: the junk prefix is its side's
        # lowest level, so the whittle with the Erasure omen is certain
        ("remove-unwanted", "prefix", "chaos-orb", [WHITTLING, SIN_ERA], True),
        ("add-wanted", "prefix", "perfect-exalted-orb", [GREATER, SIN_EX]),
    ] + DESECRATE_SUFFIX, True),
    ("rare-one-target", "close-a-side"): "no-start-fits",
    ("rare-no-target", "rare-clean-then-slam"): ([
        ("remove-unwanted", "prefix", "orb-of-annulment", []),
        ("remove-unwanted", "suffix", "orb-of-annulment", []),
        ("add-wanted", "prefix", "perfect-exalted-orb", [GREATER, SIN_EX]),
        # the prefixes are full after their slam: no Dextral Exaltation (it
        # used to name it)
        ("add-wanted", "suffix", "perfect-exalted-orb", [GREATER]),
    ], True),
    ("magic-one-good", "magic-augment-essence"): ([
        ("add-wanted", None, "perfect-orb-of-augmentation", []),
        ("add-wanted", None, ESSENCE, []),
    ], True),
    ("magic-good-and-bad", "magic-augment-essence"): ([
        ("remove-unwanted", "suffix", "orb-of-annulment", [DEX_ANN], True),
    ], False),
    # certain removals first: the certain suffix annulment goes before the
    # essence, which is first in file order (it used to come after it)
    ("magic-good-and-bad", "essence-desecrate-double-slam"): ([
        ("remove-unwanted", "suffix", "orb-of-annulment", [DEX_ANN], True),
        ("add-wanted", None, ESSENCE, []),
        ("desecrate", "suffix", "desecrate", [DEX_NEC]),
        ("reveal", None, "reveal", [ECHOES]),
    ], True),
    ("rare-certain-removal-first", "essence-desecrate-double-slam"): ([
        ("remove-unwanted", "prefix", "orb-of-annulment", [SIN_ANN], True),
        ("reveal", None, "reveal", [ECHOES]),
        ("add-wanted", "prefix", "perfect-exalted-orb", [SIN_EX]),
    ], True),
    ("rare-uncertain-removal-keeps-order", "essence-desecrate-double-slam"): ([
        ("reveal", None, "reveal", [ECHOES]),
        ("remove-unwanted", "prefix", "orb-of-annulment", [SIN_ANN], False),
        ("add-wanted", "prefix", "perfect-exalted-orb", [SIN_EX]),
    ], True),
    ("rare-certain-removal-first", "magic-augment-essence"): "no-start-fits",
    ("rare-uncertain-removal-keeps-order", "magic-augment-essence"): "no-start-fits",
    # a side Exaltation omen with the other side full: left out, the side
    # and Greater kept (#42)
    ("rare-prefixes-full", "rare-clean-then-slam"): (FULL_PREFIXES_SLAM, True),
    ("rare-prefixes-full", "close-a-side"): (FULL_PREFIXES_SLAM, True),
    ("rare-prefixes-full", "essence-desecrate-double-slam"): ([
        ("desecrate", "suffix", "desecrate", [DEX_NEC]),
        ("reveal", None, "reveal", [ECHOES]),
        ("add-wanted", "suffix", "perfect-exalted-orb", []),
    ], True),
    ("rare-prefixes-full", "magic-augment-essence"): "no-start-fits",
    ("rare-prefixes-full-dextral-blocked", "rare-clean-then-slam"): (FULL_PREFIXES_SLAM, True),
    ("rare-prefixes-full-dextral-blocked", "close-a-side"): (FULL_PREFIXES_SLAM, True),
    ("rare-prefixes-full-dextral-blocked", "essence-desecrate-double-slam"): ([
        ("desecrate", "suffix", "desecrate", [DEX_NEC]),
        ("reveal", None, "reveal", [ECHOES]),
        ("add-wanted", "suffix", "perfect-exalted-orb", []),
    ], True),
    ("rare-prefixes-full-dextral-blocked", "magic-augment-essence"): "no-start-fits",
    ("rare-suffixes-full", "rare-clean-then-slam"): (FULL_SUFFIXES_SLAM, True),
    ("rare-suffixes-full", "essence-desecrate-double-slam"): (FULL_SUFFIXES_SLAM, True),
    ("rare-suffixes-full", "close-a-side"): (FULL_SUFFIXES_SLAM, True),
    ("rare-suffixes-full", "magic-augment-essence"): "no-start-fits",
    ("rare-whittle-certain", "close-a-side"): ([
        ("remove-unwanted", "prefix", "chaos-orb", ["omen-of-whittling"], True),
    ], False),
    ("rare-whittle-blocked", "close-a-side"): ([
        ("remove-unwanted", "prefix", "orb-of-annulment", [SIN_ANN], False),
    ], False),
    # 1.0.2: the owner's craft on a sword and on a rare jewel (two and two):
    # the class changes nothing but which classes the route names
    **{(case_id, bp_id): (DESECRATE_PREFIX, True)
       for case_id in NEW_CLASS_CASES
       for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam")},
    **{(case_id, "magic-augment-essence"): "no-start-fits" for case_id in NEW_CLASS_CASES},
    # the game's patch 1.0.1: a dagger's lord target names its lord's omen
    # after the Necromancy omen, a belt's the Necromancy omen alone
    **{("dagger-rare-clean-lord-target", bp_id): ([
        ("desecrate", "prefix", "desecrate", [SIN_NEC, SOVEREIGN]),
        ("reveal", None, "reveal", [ECHOES]),
    ], True) for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam")},
    **{("belt-rare-clean-lord-target", bp_id): (DESECRATE_SUFFIX, True)
       for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam")},
    **{(case_id, "magic-augment-essence"): "no-start-fits" for case_id in LORD_CLASS_CASES},
    # 1.0.2: the safe swap, certain at the item as it stands (its full side
    # holds only non-targets), so each rare route takes it and is done
    **{("swap-rare-clean-safe", bp_id): ([("add-wanted", "suffix", "essence-of-hysteria", [], True)], True)
       for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam")},
    ("swap-rare-clean-safe", "magic-augment-essence"): "no-start-fits",
    # 1.0.2: a certain Blazing Flux, taken first (before a certain removal
    # too), and the route is done
    **{(case_id, bp_id): ([("convert", None, "blazing-flux", [], True)], True)
       for case_id in FLUX_CASES
       for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam")},
    **{(case_id, "magic-augment-essence"): "no-start-fits" for case_id in FLUX_CASES},
}


def load_cases():
    return sm.load_cases(CASES)


def case(case_id):
    for c in load_cases():
        if c.id == case_id:
            return c
    raise AssertionError(f"cases.json has no case {case_id!r}")


def every_route():
    for c in load_cases():
        for bp_id in V2:
            yield c, bp_id, sm.plan(sm.BLUEPRINTS[bp_id], c)


def with_changes(c, **changes):
    """A copy of case `c` with some fields replaced (a control's input)."""
    other = copy.deepcopy(c)
    for key, value in changes.items():
        setattr(other, key, value)
    return other


def steps_of(record):
    """A route record's steps as (goal, side, currency, omens) tuples."""
    return [(s["goal"], s["side"], s["currency"], s["omens"]) for s in record["steps"]]


def last_target_to_desecrate(state, acc):
    """The missing target the spec's last-target desecration must take on
    this item, written from the spec apart from the model's step list: a rare
    with no desecrated modifier and exactly one target missing, whose side
    has a free slot and a desecration pool, the bone and that side's
    Necromancy omen unblocked. None when the rule does not apply."""
    item = state.item
    if item.rarity != "rare" or any(m.desecrated for m in item.mods()):
        return None
    miss = sm.missing(state)
    if len(miss) != 1:
        return None
    t = miss[0]
    # only its own currency's swap adds it (§ "A target only an essence or
    # alloy adds")
    if t.pool == "essence":
        return None
    if t.side not in state.desecration_pool or acc[t.side].free <= 0:
        return None
    if {"desecrate", sm.SIDE_OMENS["desecrate"][t.side]} & state.blocked:
        return None
    # since 1.0.2 a flux listed before it places a plain resistance target
    # when one fits (§ "A flux in state order"): none of the target's type
    # on the item, and a match it converts that is no target and not
    # fractured
    if t.resistance is not None and FLUX_FOR[t.resistance] not in state.blocked:
        mods = [m for m in item.mods() if not m.unrevealed]
        if not any(m.resistance == t.resistance for m in mods) and any(
                m.resistance in FLUX_SOURCES[t.resistance] and not m.is_target and not m.fractured
                for m in mods):
            return None
    return t


# Each plain resistance's flux and what that flux converts, from the spec's
# flux row (§ "What each crafting item does to the slots").
FLUX_FOR = {"fire": "blazing-flux", "cold": "chilling-flux", "lightning": "crackling-flux",
            "chaos": "void-flux"}
FLUX_SOURCES = {"fire": ("cold", "lightning"), "cold": ("fire", "lightning"),
                "lightning": ("fire", "cold"), "chaos": ("fire", "cold", "lightning")}


def BOUGHT_BASE():
    """A bought fractured base, written here apart from the reroll case
    file: a rare dagger whose prefix is a fractured target and whose one
    suffix is junk; the suffix target is missing."""
    return sm.case_from_dict({
        "id": "bought-fractured-base", "class": "Daggers", "rarity": "rare",
        "prefixes": [{"alias": "p1", "role": "target", "fractured": True, "level": 60}],
        "suffixes": [{"alias": "junk-s1", "role": "junk", "level": 40}],
        "targets": [{"alias": "p1", "side": "prefix"}, {"alias": "s1", "side": "suffix"}],
        "hardest": "s1",
    })


def lord_omen_for(state, t):
    """The lord omen the spec's `lord-omen` gives a desecration bound to
    target `t` on this item, written from the spec apart from the model:
    a desecrated-pool target with one lord, a lord class, the omen not
    blocked. None otherwise."""
    if t.pool != "desecrated" or t.lord is None or state.cls not in LORD_CLASSES:
        return None
    omen = LORD_OMEN[t.lord]
    return None if omen in state.blocked else omen


class Baseline(unittest.TestCase):
    def test_baseline_an_unrestricted_exalt_can_fill_the_reserved_prefix_slot(self):
        c = case("rare-2p1s-prefix-missing")
        st = sm.State.from_case(c)
        acc = sm.accounting(st)
        self.assertTrue(acc["prefix"].reserved)
        self.assertTrue(acc["suffix"].closable)
        self.assertEqual(sm.landing_sides(st, "exalted-orb", []), ["prefix", "suffix"])
        # control: a side omen keeps it off the reserved slot
        self.assertEqual(sm.landing_sides(st, "exalted-orb", [DEX_EX]), ["suffix"])

    def test_baseline_the_listed_fill_step_names_a_plain_exalted_orb(self):
        listed = sm.read_listed(sm.listed_blueprint_path())
        c = case("rare-2p1s-prefix-missing")
        got = sm.listed_first_step(listed, c)
        self.assertEqual(got, {"step": "fill", "currency": "exalted-orb", "omens": []})
        self.assertEqual(c.listed, got)

    def test_baseline_listed_starts_reject_a_rare_with_one_target(self):
        listed = sm.read_listed(sm.listed_blueprint_path())
        c = case("rare-one-target")
        got = sm.listed_first_step(listed, c)
        self.assertEqual(got, {"rejected": {"kind": "no-start-fits"}})
        self.assertEqual(c.listed, got)

    def test_baseline_no_reroll_route_for_a_two_modifier_fractured_rare(self):
        # A bought fractured base: a rare dagger with a fractured target and
        # one other modifier; the chaos reroll blueprints are left out of
        # this baseline on purpose. Until 1.0.2 the four v2 blueprints gave
        # it no route (none named the class). Re-pinned in 1.0.2: they name
        # Daggers (jawbone-new-weapons), so the rare ones desecrate the
        # missing suffix and reveal it, as on any class they name, and only
        # the magic route's start refuses it.
        c = BOUGHT_BASE()
        desecrate_suffix = {"complete": True, "steps": [
            {"goal": "desecrate", "side": "suffix", "currency": "desecrate", "omens": [DEX_NEC]},
            {"goal": "reveal", "side": None, "currency": "reveal", "omens": [ECHOES]},
        ]}
        for bp_id in V2:
            with self.subTest(blueprint=bp_id):
                got = sm.plan(sm.BLUEPRINTS[bp_id], c).record()
                if bp_id == "magic-augment-essence":
                    self.assertEqual(got, {"rejected": {"kind": "no-start-fits"}})
                else:
                    self.assertEqual(got, desecrate_suffix)
        listed = sm.read_listed(sm.listed_blueprint_path())
        self.assertEqual(sm.listed_first_step(listed, c), {"rejected": {"kind": "class-not-covered"}})
        # control: under the 23 classes they named before 1.0.2, none plans
        for bp_id in V2:
            with self.subTest(narrow=bp_id):
                narrow = copy.deepcopy(sm.BLUEPRINTS[bp_id])
                narrow.classes = sm.EQUIPMENT_CLASSES
                self.assertEqual(sm.plan(narrow, c).record(), {"rejected": {"kind": "class-not-covered"}})


class Cases(unittest.TestCase):
    def test_every_case_projects_as_recorded(self):
        for c in load_cases():
            for bp_id in V2:
                with self.subTest(case=c.id, blueprint=bp_id):
                    self.assertIn(bp_id, c.expect)
                    got = sm.plan(sm.BLUEPRINTS[bp_id], c).record()
                    self.assertEqual(got, c.expect[bp_id])
            if c.listed is not None:
                with self.subTest(case=c.id, blueprint="fill-desecrate-exalt"):
                    listed = sm.read_listed(sm.listed_blueprint_path())
                    self.assertEqual(sm.listed_first_step(listed, c), c.listed)

    def test_cases_cover_the_owners_crafts(self):
        cases = {c.id: c for c in load_cases()}
        self.assertEqual(sorted(cases), sorted(OWNERS_CRAFTS + WHITTLE_CONTROLS + LAST_TARGET_CASES
                                               + CERTAIN_FIRST_CASES + LIGHT_WAITS_CASES
                                               + SIDE_EXALT_FULL_CASES + NEW_CLASS_CASES + LORD_CLASS_CASES
                                               + SWAP_CASES
                                               + FLUX_CASES + CURRENCY_CASES + ERASURE_CASES
                                               + ESSENCE_ONLY_CASES))
        raw = json.loads(CASES.read_text(encoding="utf-8"))
        self.assertIn("crafting-slots-spec.md", raw.get("spec", ""))

        # the owner's craft of 2026-10-29: two target prefixes, one target
        # suffix, a third prefix target missing
        owner = sm.State.from_case(cases["rare-2p1s-prefix-missing"])
        self.assertEqual(owner.item.rarity, "rare")
        self.assertEqual([m.role for m in owner.item.prefix], ["target", "target"])
        self.assertEqual([m.role for m in owner.item.suffix], ["target"])
        self.assertEqual([(t.side, t.pool) for t in sm.missing(owner)], [("prefix", "base")])

        for (case_id, bp_id), must in MUST_HOLD.items():
            c = cases[case_id]
            for source, record in (
                ("cases.json", c.expect[bp_id]),
                ("model", sm.plan(sm.BLUEPRINTS[bp_id], c).record()),
            ):
                with self.subTest(case=case_id, blueprint=bp_id, source=source):
                    if isinstance(must, str):
                        self.assertEqual(record, {"rejected": {"kind": must}})
                        continue
                    steps, done = must
                    self.assertNotIn("rejected", record)
                    if done:
                        self.assertTrue(record["complete"])
                        self.assertEqual(len(record["steps"]), len(steps))
                    for want, got in zip(steps, record["steps"]):
                        goal, side, currency, omens = want[:4]
                        if currency == ESSENCE:
                            currency = next(t.essence for t in c.targets if t.essence)
                        self.assertEqual(
                            (got["goal"], got["side"], got["currency"], got["omens"]),
                            (goal, side, currency, omens),
                        )
                        if len(want) > 4:
                            self.assertEqual(got["certain"], want[4])

    def test_a_desecrated_item_keeps_its_slam(self):
        # #32's second test: the item already carries its one desecrated
        # modifier (a target), so no route desecrates and each slams as
        # before the rule
        c = case("rare-desecrated-target")
        self.assertTrue(any(m.desecrated and m.is_target for m in c.item.mods()))
        for bp_id in V2:
            record = sm.plan(sm.BLUEPRINTS[bp_id], c).record()
            with self.subTest(blueprint=bp_id):
                for s in record.get("steps", []):
                    self.assertNotEqual(s["goal"], "desecrate")
        self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS["close-a-side"], c).record()), CLOSE_THEN_SLAM)
        self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c).record()),
                         SIDE_SLAM_PREFIX)
        # control: the same item with that modifier not desecrated, the last
        # target is desecrated and revealed
        plain = copy.deepcopy(c)
        plain.item.prefix[0].desecrated = False
        for bp_id in ("close-a-side", "rare-clean-then-slam"):
            with self.subTest(control=bp_id):
                self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS[bp_id], plain).record()),
                                 DESECRATE_PREFIX)
        # control: an unrevealed desecrated modifier counts too; it is revealed,
        # never joined by a second desecration
        waiting = copy.deepcopy(c)
        waiting.item.prefix[0] = sm.Mod("unrevealed", "junk", desecrated=True, unrevealed=True,
                                        waits_for="p1")
        record = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], waiting).record()
        self.assertEqual(steps_of(record), SIDE_SLAM_PREFIX + [("reveal", None, "reveal", [ECHOES])])


def candidates(c, bp_id):
    """Every candidate on case `c`'s item, in file order, as (step id,
    Choice): what the pick chooses from, apart from the pick itself."""
    bp = sm.BLUEPRINTS[bp_id]
    st = sm.State.from_case(c)
    sm.ensure_bindings(st, bp)
    acc = sm.accounting(st)
    out = []
    for step in bp.steps:
        got = sm.evaluate(st, step, acc)
        if isinstance(got, sm.Choice):
            out.append((step.id, got))
    return st, out


def first_pick(c, bp_id):
    bp = sm.BLUEPRINTS[bp_id]
    st = sm.State.from_case(c)
    sm.ensure_bindings(st, bp)
    choice, _ = sm.next_step(st, bp, sm.accounting(st))
    return choice


def annulment_certain(st, choice):
    """Written from the spec apart from the model: every modifier the
    annulment may take (at risk: not fractured, on the omen's side) is a
    non-target."""
    side = sm.omen_side(choice.omens[0]) if choice.omens else None
    return all(not m.is_target for s, m in st.item.placed()
               if not m.fractured and (side is None or s == side))


class CertainRemovalsFirst(unittest.TestCase):
    """Spec § "Certain removals first": a later `remove-unwanted` candidate
    whose chosen alternative is certain goes before an earlier candidate that
    is not a certain removal; a removal that may take a target keeps its
    file-order place. The guide and the projection pick alike."""

    def test_uncertain_removal_keeps_file_order(self):
        # baseline: what file order alone picks, and still picks when the
        # removal is not certain (the prefix target can be annulled)
        c = case("rare-uncertain-removal-keeps-order")
        st, cands = candidates(c, "essence-desecrate-double-slam")
        self.assertEqual([i for i, _ in cands], ["reveal", "remove"])
        remove = dict(cands)["remove"]
        self.assertEqual(remove.action.currency, "orb-of-annulment")
        self.assertFalse(annulment_certain(st, remove))
        self.assertEqual(first_pick(c, "essence-desecrate-double-slam").step.id, "reveal")
        record = sm.plan(sm.BLUEPRINTS["essence-desecrate-double-slam"], c).record()
        self.assertEqual(record["steps"][0]["goal"], "reveal")
        self.assertEqual(record["steps"][1]["certain"], False)

        # the same on a magic item: with Omen of Dextral Annulment blocked the
        # removal falls to a plain annulment, which may take the target
        # prefix, so the essence keeps its place before it
        mixed = with_changes(case("magic-good-and-bad"), blocked=frozenset({DEX_ANN}))
        st, cands = candidates(mixed, "essence-desecrate-double-slam")
        self.assertEqual([i for i, _ in cands], ["essence", "remove"])
        self.assertFalse(annulment_certain(st, dict(cands)["remove"]))
        self.assertEqual(first_pick(mixed, "essence-desecrate-double-slam").step.id, "essence")

    def test_certain_removal_goes_first(self):
        # the same item with the prefix target fractured: the reveal is still
        # the first candidate in file order, but the removal can only take
        # junk, so it is picked first
        c = case("rare-certain-removal-first")
        st, cands = candidates(c, "essence-desecrate-double-slam")
        self.assertEqual([i for i, _ in cands], ["reveal", "remove"])
        remove = dict(cands)["remove"]
        self.assertTrue(annulment_certain(st, remove))
        self.assertEqual(first_pick(c, "essence-desecrate-double-slam").step.id, "remove")
        record = sm.plan(sm.BLUEPRINTS["essence-desecrate-double-slam"], c).record()
        self.assertEqual([s["goal"] for s in record["steps"]],
                         ["remove-unwanted", "reveal", "add-wanted"])
        self.assertEqual(record["steps"][0]["certain"], True)

        # on a magic item: a certain Dextral annulment of the junk suffix goes
        # before the essence (it used to come after it)
        c = case("magic-good-and-bad")
        st, cands = candidates(c, "essence-desecrate-double-slam")
        self.assertEqual([i for i, _ in cands], ["essence", "remove"])
        self.assertTrue(annulment_certain(st, dict(cands)["remove"]))
        self.assertEqual(first_pick(c, "essence-desecrate-double-slam").step.id, "remove")


class LightWaits(unittest.TestCase):
    """Spec § "A wrong reveal waits for the same-side exalt": a
    `remove-desecrated` step guarded by `desecrated_unwanted` is passed over
    while an add is a candidate on the revealed desecrated junk's side with a
    free slot there; with that side full, Light comes first as before."""

    def test_wrong_reveal_waits_for_same_side_exalt(self):
        c = case("rare-wrong-reveal-same-side-exalt")
        junk = [m for m in c.item.prefix if m.desecrated]
        self.assertEqual([(m.role, m.unrevealed) for m in junk], [("junk", False)])
        acc = sm.accounting(sm.State.from_case(c))
        self.assertEqual(acc["prefix"].free, 1)

        for bp_id in ("essence-desecrate-double-slam", "rare-clean-then-slam"):
            light = "light" if bp_id == "essence-desecrate-double-slam" else "light-last"
            with self.subTest(blueprint=bp_id):
                # Light is a candidate on the item as it stands...
                _, cands = candidates(c, bp_id)
                self.assertEqual([i for i, _ in cands], [light, "side-slam"])
                # ...but waits: the exalt goes first, the junk kept through it
                self.assertEqual(first_pick(c, bp_id).step.id, "side-slam")
                route = sm.plan(sm.BLUEPRINTS[bp_id], c)
                self.assertEqual(steps_of(route.record()), SIDE_SLAM_PREFIX)
                self.assertTrue(route.complete)
                self.assertTrue(any(m.desecrated and m.alias == "junk-d1"
                                    for m in route.steps[-1].after.item.prefix))
                st = sm.State.from_case(c)
                sm.ensure_bindings(st, sm.BLUEPRINTS[bp_id])
                _, reasons = sm.next_step(st, sm.BLUEPRINTS[bp_id], sm.accounting(st))
                self.assertIn("waits for side-slam", reasons[light])
        # close-a-side closes the suffix first; Light still never comes
        record = sm.plan(sm.BLUEPRINTS["close-a-side"], c).record()
        self.assertEqual(steps_of(record), CLOSE_THEN_SLAM)

        # control: the side full (`rare-wrong-reveal`) keeps Light first
        full = case("rare-wrong-reveal")
        for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam"):
            with self.subTest(control=bp_id):
                self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS[bp_id], full).record()),
                                 [LIGHT_OFF[:4]] + DESECRATE_PREFIX)
        # control: with Sinistral Exaltation blocked no add can place the
        # prefix, so Light comes first and the bone is used again
        no_side = with_changes(c, blocked=frozenset({SIN_EX}))
        record = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], no_side).record()
        self.assertEqual(steps_of(record), [LIGHT_OFF[:4]] + DESECRATE_PREFIX)
        # control: a desecrated target (not junk) never makes anything wait;
        # Light's guard is false
        hit = copy.deepcopy(c)
        hit.item.prefix[1].role = "target"
        hit.item.prefix[1].alias = "p2"
        self.assertTrue(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], hit).record()["complete"])
        self.assertIsNone(sm.light_waits(sm.State.from_case(hit),
                                         sm.BLUEPRINTS["rare-clean-then-slam"],
                                         sm.LIGHT_LAST, sm.accounting(sm.State.from_case(hit))))


def side_exalt_beside_full(acc, omens):
    """The side Exaltation omens in `omens` that name a side with a free
    slot while the other side has none, written from the spec's § "A side
    Exaltation omen with the other side full" apart from the model."""
    names = {SIN_EX: "prefix", DEX_EX: "suffix"}
    other = {"prefix": "suffix", "suffix": "prefix"}
    return [o for o in omens
            if o in names and acc[names[o]].free > 0 and acc[other[names[o]]].free <= 0]


class SideExaltationFullOtherSide(unittest.TestCase):
    """Spec § "A side Exaltation omen with the other side full" (#42): on an
    Exalted Orb, a Sinistral or Dextral Exaltation omen is left out while the
    side it names has a free slot and the other side has none; the exalt
    lands on the open side anyway. The side and Greater stay."""

    def test_baseline_side_exaltation_omen_kept_while_the_other_side_has_room(self):
        # the owner's craft with Necromancy blocked: one free prefix slot,
        # two free suffix slots; both slams keep their side omen
        c = case("rare-2p1s-necromancy-blocked")
        acc = sm.accounting(sm.State.from_case(c))
        self.assertEqual((acc["prefix"].free, acc["suffix"].free), (1, 2))
        self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS["close-a-side"], c).record())[0],
                         ("fill", "suffix", "exalted-orb", [GREATER, DEX_EX]))
        self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c).record()),
                         SIDE_SLAM_PREFIX)
        # #28's belt: the prefix slam comes while the suffixes still have room
        steps = steps_of(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], case("rare-no-target")).record())
        self.assertEqual(steps[2], ("add-wanted", "prefix", "perfect-exalted-orb", [GREATER, SIN_EX]))
        # the suffix slam on the magic start, the prefixes not yet full
        steps = steps_of(sm.plan(sm.BLUEPRINTS["magic-augment-essence"], case("magic-two-good")).record())
        self.assertEqual(steps[1], ("add-wanted", "suffix", "perfect-exalted-orb", [GREATER, DEX_EX]))
        # a literal side omen is kept the same way (a fill: the one missing
        # target is a prefix)
        st = sm.State.from_case(c)
        literal = sm.Step("literal", "fill", side="suffix",
                          actions=(sm.Action("exalted-orb", (DEX_EX,)),))
        got = sm.evaluate(st, literal, sm.accounting(st))
        self.assertIsInstance(got, sm.Choice)
        self.assertEqual(got.omens, [DEX_EX])

    def test_full_other_side_drops_the_side_exaltation_omen(self):
        full = case("rare-prefixes-full")
        st = sm.State.from_case(full)
        acc = sm.accounting(st)
        self.assertEqual((acc["prefix"].free, acc["suffix"].free), (0, 2))
        for bp_id in ("rare-clean-then-slam", "close-a-side"):
            with self.subTest(blueprint=bp_id):
                route = sm.plan(sm.BLUEPRINTS[bp_id], full)
                self.assertTrue(route.complete)
                self.assertEqual(steps_of(route.record()), FULL_PREFIXES_SLAM)
                # both suffixes land on the open side
                self.assertEqual({m.alias for m in route.steps[-1].after.item.suffix},
                                 {"s1", "s2", "s3"})
        # the last suffix slam after the desecration and its reveal; the
        # desecration beside the full side keeps its Necromancy omen
        steps = steps_of(sm.plan(sm.BLUEPRINTS["essence-desecrate-double-slam"], full).record())
        self.assertEqual(steps[0], ("desecrate", "suffix", "desecrate", [DEX_NEC]))
        self.assertEqual(steps[-1], ("add-wanted", "suffix", "perfect-exalted-orb", []))
        # the other way round: the suffixes full, one prefix missing, no Greater
        for bp_id in ("rare-clean-then-slam", "essence-desecrate-double-slam", "close-a-side"):
            with self.subTest(case="rare-suffixes-full", blueprint=bp_id):
                record = sm.plan(sm.BLUEPRINTS[bp_id], case("rare-suffixes-full")).record()
                self.assertEqual(steps_of(record), FULL_SUFFIXES_SLAM)
        # a later slam whose other side an earlier step filled
        steps = steps_of(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], case("rare-no-target")).record())
        self.assertEqual(steps[3], ("add-wanted", "suffix", "perfect-exalted-orb", [GREATER]))
        steps = steps_of(sm.plan(sm.BLUEPRINTS["essence-desecrate-double-slam"], case("magic-two-good")).record())
        self.assertEqual(steps[3], ("add-wanted", "suffix", "perfect-exalted-orb", [GREATER]))
        # a literal side omen is left out too
        literal = sm.Step("literal", "add-wanted", side="suffix",
                          actions=(sm.Action("exalted-orb", (DEX_EX,)),))
        got = sm.evaluate(st, literal, acc)
        self.assertIsInstance(got, sm.Choice)
        self.assertEqual(got.omens, [])
        # control: an omen naming the full side itself is not dropped; the
        # exalt has nowhere to land (today's behaviour)
        wrong = sm.Step("wrong", "add-wanted", actions=(sm.Action("exalted-orb", (SIN_EX,)),))
        self.assertEqual(sm.fit(st, wrong, None, 0, acc), (None, "no free slot where it lands"))

    def test_blocked_redundant_exaltation_omen_does_not_pass_the_exalt_over(self):
        blocked = case("rare-prefixes-full-dextral-blocked")
        self.assertIn(DEX_EX, blocked.blocked)
        for bp_id in ("rare-clean-then-slam", "close-a-side"):
            with self.subTest(blueprint=bp_id):
                route = sm.plan(sm.BLUEPRINTS[bp_id], blocked)
                self.assertTrue(route.complete)
                self.assertEqual(steps_of(route.record()), FULL_PREFIXES_SLAM)
        steps = steps_of(sm.plan(sm.BLUEPRINTS["essence-desecrate-double-slam"], blocked).record())
        self.assertEqual(steps[-1], ("add-wanted", "suffix", "perfect-exalted-orb", []))
        # the same routes as on the item with nothing blocked
        free = case("rare-prefixes-full")
        for bp_id in sm.BLUEPRINTS:
            with self.subTest(same=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], blocked).record(),
                                 sm.plan(sm.BLUEPRINTS[bp_id], free).record())
        # control: while the other side has room the blocked omen is needed,
        # so every alternative of the suffix close is blocked
        roomy = with_changes(case("rare-2p1s-necromancy-blocked"),
                             blocked=frozenset({SIN_NEC, DEX_EX}))
        st = sm.State.from_case(roomy)
        bp = sm.BLUEPRINTS["close-a-side"]
        sm.ensure_bindings(st, bp)
        close = next(s for s in bp.steps if s.id == "close")
        self.assertEqual(sm.evaluate(st, close, sm.accounting(st)), "every alternative blocked")

    def test_side_exaltation_omen_beside_a_full_side_is_an_omen_problem(self):
        exalts = kept = 0
        for c, bp_id, route in every_route():
            for step in route.steps:
                if step.record["currency"] not in sm.EXALTS:
                    continue
                exalts += 1
                kept += any(o in (SIN_EX, DEX_EX) for o in step.record["omens"])
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    self.assertEqual(side_exalt_beside_full(step.accounting, step.record["omens"]), [])
                    # today's records are not refused
                    self.assertEqual(sm.omen_problems(step), [])
        self.assertGreater(exalts, 0)
        self.assertGreater(kept, 0)

        # controls: the omen put back beside a full side must be refused
        for case_id, bp_id, index, omen in (
            ("rare-prefixes-full", "rare-clean-then-slam", 0, DEX_EX),
            ("rare-suffixes-full", "rare-clean-then-slam", 0, SIN_EX),
            ("rare-no-target", "rare-clean-then-slam", 3, DEX_EX),
            ("magic-two-good", "essence-desecrate-double-slam", 3, DEX_EX),
        ):
            with self.subTest(control=(case_id, bp_id)):
                step = copy.deepcopy(sm.plan(sm.BLUEPRINTS[bp_id], case(case_id)).steps[index])
                self.assertEqual(sm.omen_problems(step), [])
                step.record["omens"] = step.record["omens"] + [omen]
                self.assertEqual(side_exalt_beside_full(step.accounting, step.record["omens"]), [omen])
                self.assertTrue(sm.omen_problems(step))
        # and the same omen beside a side with room is no problem
        fill = sm.plan(sm.BLUEPRINTS["close-a-side"], case("rare-2p1s-necromancy-blocked")).steps[0]
        self.assertEqual(fill.record["omens"], [GREATER, DEX_EX])
        self.assertEqual(sm.omen_problems(fill), [])


class Invariants(unittest.TestCase):
    def test_no_unrestricted_exalt_while_a_reserved_side_shares_the_open_slots(self):
        for c, bp_id, route in every_route():
            for step in route.steps:
                # the choice's own kind: a swap records its target's currency
                if step.choice.kind != "exalt":
                    continue
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    if sm.two_open_one_reserved(step.accounting):
                        self.assertTrue(any(sm.omen_side(o) for o in step.record["omens"]))

        owner = case("rare-2p1s-prefix-missing")
        plain_first = sm.Blueprint(
            id="test-plain-first",
            classes=sm.EQUIPMENT_CLASSES,
            starts=[{"rarity": ["rare"]}],
            steps=[sm.Step("slam", "add-wanted", side="target", actions=(
                sm.Action("perfect-exalted-orb"),
                sm.Action("perfect-exalted-orb", ("side-omen",)),
            ))],
        )
        # the rule acts: the plain alternative is passed over for the side omen
        first = sm.plan(plain_first, owner).record()["steps"][0]
        self.assertEqual(first["omens"], [SIN_EX])
        # with no other alternative the route cannot finish
        plain_only = copy.deepcopy(plain_first)
        plain_only.steps[0] = sm.Step("slam", "add-wanted", side="target",
                                      actions=(sm.Action("perfect-exalted-orb"),))
        route = sm.plan(plain_only, owner)
        self.assertEqual(route.record(), {"rejected": {"kind": "route-cannot-finish"}})
        self.assertEqual(route.why, "no-candidate")
        # control: with one side open the plain exalt fits (close-a-side's last
        # slam, where the last-target desecration cannot apply)
        last = sm.plan(sm.BLUEPRINTS["close-a-side"], case("rare-2p1s-necromancy-blocked")).record()["steps"][-1]
        self.assertEqual((last["currency"], last["omens"]), ("perfect-exalted-orb", []))

    def test_side_annulment_only_when_the_other_side_holds_a_target(self):
        side_annuls = 0
        for c, bp_id, route in every_route():
            for step in route.steps:
                side = next((sm.omen_side(o) for o in step.record["omens"]
                             if o in (SIN_ANN, DEX_ANN)), None)
                if side is None:
                    continue
                side_annuls += 1
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    self.assertEqual(side, step.record["side"])
                    other = step.before.item.side(sm.other(side))
                    self.assertTrue(any(m.is_target and not m.fractured for m in other))
        self.assertGreater(side_annuls, 0)

        # control: no target on the other side, plain annulment (#28; since
        # 2026-12-24 only with the Erasure omen blocked)
        c = case("rare-one-target")
        c = with_changes(c, blocked=c.blocked | ERASURES)
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c).record()["steps"][0]
        self.assertEqual((first["currency"], first["omens"], first["certain"]),
                         ("orb-of-annulment", [], False))
        # control: Sinistral Annulment blocked, the plain one, no longer certain
        c = case("rare-fractured")
        blocked = with_changes(c, blocked=ERASURES | {SIN_ANN})
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], blocked).record()["steps"][0]
        self.assertEqual((first["side"], first["currency"], first["omens"], first["certain"]),
                         ("prefix", "orb-of-annulment", [], False))

    def test_whittle_only_when_certain_and_an_annulment_risks_a_target(self):
        for c, bp_id, route in every_route():
            for step in route.steps:
                if step.record["currency"] != "chaos-orb":
                    continue
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    plain = sm.whittle_certain(step.before, step.record["side"])
                    erasure = sm.erasure_side(step.record["omens"])
                    self.assertIn(erasure, (None, step.record["side"]))
                    if erasure is None:
                        self.assertIsNotNone(plain)
                    else:
                        # only where the plain one is not certain
                        self.assertIsNone(plain)
                        self.assertIsNotNone(sm.whittle_certain(step.before, step.record["side"], erasure))

        # positive: the lowest-level modifier is a lone junk prefix, and the
        # Sinistral Annulment that would otherwise fit could take the target prefix
        whittle = sm.case_from_dict({
            "id": "test-whittle", "class": "Rings", "rarity": "rare",
            "prefixes": [
                {"alias": "p1", "role": "target", "level": 60},
                {"alias": "junk-p1", "role": "junk", "level": 5},
                {"alias": "junk-p2", "role": "junk", "level": 50},
            ],
            "suffixes": [{"alias": "s1", "role": "target", "level": 40}],
            "targets": [
                {"alias": "p1", "side": "prefix", "pool": "base", "essence": None},
                {"alias": "p2", "side": "prefix", "pool": "base", "essence": None},
                {"alias": "s1", "side": "suffix", "pool": "base", "essence": None},
            ],
            "blocked": [], "hardest": "p2", "expect": {},
        })
        route = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], whittle)
        first = route.record()["steps"][0]
        self.assertEqual((first["side"], first["currency"], first["omens"], first["certain"]),
                         ("prefix", "chaos-orb", ["omen-of-whittling"], True))
        self.assertNotIn("junk-p1", [m.alias for m in route.steps[0].after.item.prefix])
        # Whittling blocked: the side annulment instead
        blocked = with_changes(whittle, blocked=frozenset({"omen-of-whittling"}))
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], blocked).record()["steps"][0]
        self.assertEqual((first["currency"], first["omens"]), ("orb-of-annulment", [SIN_ANN]))
        # a tie at the lowest level: not certain
        tied = copy.deepcopy(whittle)
        tied.item.prefix[2].level = 5
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], tied).record()["steps"][0]
        self.assertEqual(first["currency"], "orb-of-annulment")
        # certain, but no annulment could take a target (#28's belt): annul
        st = sm.State.from_case(case("rare-no-target"))
        self.assertIsNotNone(sm.whittle_certain(st, "prefix"))
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], case("rare-no-target")).record()["steps"][0]
        self.assertEqual(first["currency"], "orb-of-annulment")
        # the lowest-level modifier is a target: not certain
        self.assertIsNone(sm.whittle_certain(sm.State.from_case(case("rare-fractured")), "prefix"))

    def test_fractured_modifiers_are_never_removable(self):
        for c, bp_id, route in every_route():
            fractured = [m.alias for m in sm.State.from_case(c).item.mods() if m.fractured]
            for step in route.steps:
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    after = [m.alias for m in step.after.item.mods()]
                    self.assertTrue(all(a in after for a in fractured))

        st = sm.State.from_case(case("rare-fractured"))
        self.assertFalse(sm.removable(st.item.prefix[0]))
        at_risk = sm.at_risk(st, "orb-of-annulment", [SIN_ANN])
        self.assertEqual([m.alias for _, m in at_risk], ["junk-p1", "junk-p2"])

        # control: a fractured junk prefix does not make its side blocked,
        # and no step offers to remove it
        stuck = sm.case_from_dict({
            "id": "test-fractured-junk", "class": "Rings", "rarity": "rare",
            "prefixes": [
                {"alias": "junk-p1", "role": "junk", "fractured": True, "level": 30},
                {"alias": "p1", "role": "target", "level": 50},
            ],
            "suffixes": [],
            "targets": [
                {"alias": "p1", "side": "prefix", "pool": "base", "essence": None},
                {"alias": "p2", "side": "prefix", "pool": "base", "essence": None},
                {"alias": "p3", "side": "prefix", "pool": "base", "essence": None},
            ],
            "blocked": [], "hardest": None, "expect": {},
        })
        acc = sm.accounting(sm.State.from_case(stuck))
        self.assertLess(acc["prefix"].spare, 0)
        self.assertFalse(acc["prefix"].blocked)
        route = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], stuck)
        self.assertEqual(route.record(), {"rejected": {"kind": "route-cannot-finish"}})
        self.assertEqual(route.why, "no-candidate")
        self.assertTrue(all(s.record["goal"] != "remove-unwanted" for s in route.steps))

    def test_greater_exaltation_only_where_two_fit(self):
        greaters = 0
        for c, bp_id, route in every_route():
            for step in route.steps:
                if GREATER not in step.record["omens"]:
                    continue
                greaters += 1
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    side = step.record["side"]
                    self.assertGreaterEqual(step.accounting[side].free, 2)
                    if step.record["goal"] == "add-wanted":
                        placeable = [t for t in sm.placeable(step.before, step.step) if t.side == side]
                        self.assertGreaterEqual(len(placeable), 2)
                    else:
                        self.assertEqual(step.record["goal"], "fill")
        self.assertGreater(greaters, 0)

        # control: one free prefix slot, no Greater
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], case("rare-2p1s-necromancy-blocked")).record()["steps"][0]
        self.assertEqual((first["goal"], first["side"]), ("add-wanted", "prefix"))
        self.assertNotIn(GREATER, first["omens"])
        # control: Greater blocked, one prefix per slam (the suffix, then the
        # last target, is desecrated)
        c = with_changes(case("rare-one-target"), blocked=frozenset({GREATER}))
        steps = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c).record()["steps"]
        self.assertEqual([s["omens"] for s in steps[1:]], [[SIN_EX], [SIN_EX], [DEX_NEC], [ECHOES]])

    def test_every_projected_step_lists_all_its_omens(self):
        checked = 0
        for c, bp_id, route in every_route():
            for step in route.steps:
                checked += 1
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    self.assertEqual(sm.omen_problems(step), [])
        self.assertGreater(checked, 0)

        # controls: a mutated record must be refused
        owner = case("rare-2p1s-prefix-missing")
        route = sm.plan(sm.BLUEPRINTS["close-a-side"], case("rare-2p1s-necromancy-blocked"))
        fill = copy.deepcopy(route.steps[0])
        self.assertEqual(fill.record["goal"], "fill")
        fill.record["omens"] = [GREATER]
        self.assertTrue(sm.omen_problems(fill))
        for bp_id in ("essence-desecrate-double-slam", "close-a-side"):
            route = sm.plan(sm.BLUEPRINTS[bp_id], owner)
            desecrate = copy.deepcopy(route.steps[0])
            self.assertEqual(desecrate.record["goal"], "desecrate")
            desecrate.record["omens"] = []
            self.assertTrue(sm.omen_problems(desecrate))
            wrong_side = copy.deepcopy(route.steps[0])
            wrong_side.record["omens"] = [DEX_NEC]
            self.assertTrue(sm.omen_problems(wrong_side))
        # the plain bone is no problem only where the player blocked the omen
        plain = sm.plan(sm.BLUEPRINTS["essence-desecrate-double-slam"], case("rare-2p1s-necromancy-blocked"))
        self.assertEqual(plain.steps[0].record["omens"], [])
        self.assertEqual(sm.omen_problems(plain.steps[0]), [])

    def test_the_last_target_is_desecrated_when_it_can_be(self):
        applied = 0
        for c, bp_id, route in every_route():
            for step in route.steps:
                t = last_target_to_desecrate(step.before, step.accounting)
                if t is None:
                    continue
                applied += 1
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    lord = lord_omen_for(step.before, t)
                    self.assertEqual(
                        (step.record["goal"], step.record["side"], step.record["omens"]),
                        ("desecrate", t.side, [sm.SIDE_OMENS["desecrate"][t.side]] + ([lord] if lord else [])),
                    )
                    # its unrevealed modifier waits for that target, and the
                    # route's next step reveals it
                    unrevealed = [m for m in step.after.item.side(t.side) if m.unrevealed]
                    self.assertEqual([m.waits_for for m in unrevealed], [t.alias])
                    later = route.steps[route.steps.index(step) + 1:]
                    self.assertTrue(later)
                    self.assertEqual(later[0].record["goal"], "reveal")
        self.assertGreater(applied, 0)
        # each blueprint that had no desecration takes the rule's step somewhere
        took = {bp_id for _, bp_id, route in every_route()
                for s in route.steps if s.step.bind == "last-remaining" and s.record["goal"] == "desecrate"}
        self.assertLessEqual({"close-a-side", "magic-augment-essence", "rare-clean-then-slam"}, took)

        owner = case("rare-2p1s-prefix-missing")
        close = sm.BLUEPRINTS["close-a-side"]
        # controls where it must not apply: the bone or the Necromancy omen
        # blocked, and a last target outside the class's desecration pool
        for blocked in ({"desecrate"}, {SIN_NEC}):
            with self.subTest(blocked=blocked):
                c = with_changes(owner, blocked=frozenset(blocked))
                self.assertEqual(steps_of(sm.plan(close, c).record()), CLOSE_THEN_SLAM)
        no_pool = with_changes(owner, desecration_pool=frozenset({"suffix"}))
        self.assertEqual(steps_of(sm.plan(close, no_pool).record()), CLOSE_THEN_SLAM)
        # the other side's Necromancy omen blocked changes nothing
        c = with_changes(owner, blocked=frozenset({DEX_NEC}))
        self.assertEqual(steps_of(sm.plan(close, c).record()), DESECRATE_PREFIX)
        # two targets missing: no desecration until one is left (#28)
        record = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], case("rare-one-target")).record()
        self.assertEqual([s["goal"] for s in record["steps"][:2]], ["remove-unwanted", "add-wanted"])
        # a magic item: the essence, never a bone
        record = sm.plan(sm.BLUEPRINTS["magic-augment-essence"], case("magic-one-good")).record()
        self.assertNotIn("desecrate", [s["goal"] for s in record["steps"]])

        # the binding is made afresh on every item, never kept: a miss that
        # leaves a second target missing unbinds it
        st = sm.State.from_case(owner)
        sm.ensure_bindings(st, close)
        self.assertEqual(st.bindings.get("last-remaining"), "p3")
        st.item.prefix.pop(1)
        sm.ensure_bindings(st, close)
        self.assertNotIn("last-remaining", st.bindings)

        # a wrong reveal: Omen of Light takes it, then the bone again
        record = sm.plan(close, case("rare-wrong-reveal")).record()
        self.assertEqual(record["steps"][0]["certain"], True)
        self.assertEqual(steps_of(record), [LIGHT_OFF[:4]] + DESECRATE_PREFIX)

    def test_lord_omen_for_a_desecrated_target(self):
        # the case file names each desecrated-pool target's lord, and no
        # base-pool target has one
        for case_id, (alias, lord) in LORD_TARGETS.items():
            with self.subTest(case=case_id):
                c = case(case_id)
                self.assertEqual({t.alias: t.lord for t in c.targets if t.pool == "desecrated"}, {alias: lord})
        for c in load_cases():
            self.assertEqual([t.alias for t in c.targets if t.pool == "base" and t.lord], [], c.id)

        # every projected desecration carries exactly the lord omen the spec
        # gives its bound target, after the Necromancy omen
        lorded = 0
        for c, bp_id, route in every_route():
            for step in route.steps:
                if step.record["goal"] != "desecrate":
                    continue
                bound = step.before.bindings.get(step.step.bind)
                t = sm.target_by_alias(step.before, bound) if bound else None
                lord = lord_omen_for(step.before, t) if t else None
                lorded += lord is not None
                with self.subTest(case=c.id, blueprint=bp_id, step=step.record):
                    lords = [o for o in step.record["omens"] if o in LORD_OMEN.values()]
                    self.assertEqual(lords, [lord] if lord else [])
                    if lord:
                        self.assertEqual(step.record["omens"][-1], lord)
                    self.assertEqual(sm.omen_problems(step), [])
        self.assertGreater(lorded, 0)

        two_good = case("magic-two-good")
        edds = sm.BLUEPRINTS["essence-desecrate-double-slam"]

        def desecration(c, bp=edds):
            steps = [s for s in steps_of(sm.plan(bp, c).record()) if s[0] == "desecrate"]
            self.assertEqual(len(steps), 1, c.id)
            return steps[0]

        self.assertEqual(desecration(two_good), ("desecrate", "prefix", "desecrate", [SIN_NEC, LIEGE]))
        self.assertEqual(desecration(two_good, sm.BLUEPRINTS["magic-augment-essence"])[3], [SIN_NEC, LIEGE])
        # controls: the omen blocked, a class outside the lord classes (a
        # belt, a body armour), a target whose tiers name no single lord:
        # the Necromancy omen alone, the step itself unchanged
        controls = {
            "liege blocked": with_changes(two_good, blocked=frozenset({LIEGE})),
            "belt": with_changes(two_good, cls="Belts"),
            "body armour": with_changes(two_good, cls="Body Armours"),
            "mixed lords": with_changes(two_good, targets=tuple(
                sm.Target(t.alias, t.side, t.pool, t.essence, None) for t in two_good.targets)),
        }
        for name, c in controls.items():
            with self.subTest(control=name):
                self.assertEqual(desecration(c), ("desecrate", "prefix", "desecrate", [SIN_NEC]))
        # the classes the game's patch 1.0.1 added name it as an amulet does
        for cls in ("One Hand Swords", "Two Hand Swords", "Daggers", "Traps"):
            with self.subTest(lord_class=cls):
                self.assertEqual(desecration(with_changes(two_good, cls=cls))[3], [SIN_NEC, LIEGE])
        self.assertEqual(set(sm.LORD_CLASSES), LORD_CLASSES)
        self.assertEqual(len(sm.LORD_CLASSES), len(LORD_CLASSES))
        # another lord's omen blocked changes nothing
        c = with_changes(two_good, blocked=frozenset({SOVEREIGN}))
        self.assertEqual(desecration(c)[3], [SIN_NEC, LIEGE])
        # the Necromancy omen blocked: the fallback bone still names the
        # lord omen, alone; with the lord omen blocked too, no omen at all
        c = with_changes(two_good, blocked=frozenset({SIN_NEC}))
        self.assertEqual(desecration(c), ("desecrate", "prefix", "desecrate", [LIEGE]))
        c = with_changes(two_good, blocked=frozenset({SIN_NEC, LIEGE}))
        self.assertEqual(desecration(c), ("desecrate", "prefix", "desecrate", []))
        # a base-pool target on a ring never takes one (the owner's craft)
        owner = sm.plan(sm.BLUEPRINTS["close-a-side"], case("rare-2p1s-prefix-missing")).record()
        self.assertEqual(steps_of(owner), DESECRATE_PREFIX)

        # the checker refuses a lord omen dropped or added
        route = sm.plan(edds, two_good)
        step = next(s for s in route.steps if s.record["goal"] == "desecrate")
        for omens in ([SIN_NEC], [SIN_NEC, LIEGE, SOVEREIGN], [SIN_NEC, SOVEREIGN]):
            mutated = copy.deepcopy(step)
            mutated.record["omens"] = omens
            self.assertTrue(sm.omen_problems(mutated), omens)
        # and the case reader refuses a lord on a base-pool target or an
        # unknown lord
        raw = json.loads(CASES.read_text(encoding="utf-8"))["cases"]
        good = next(d for d in raw if d["id"] == "rare-2p1s-prefix-missing")
        for lord in ("ulaman", "xesht"):
            bad = copy.deepcopy(good)
            bad["targets"][0]["lord"] = lord
            with self.assertRaises(ValueError):
                sm.case_from_dict(bad)


class Spec(unittest.TestCase):
    def test_spec_facts_carry_a_label_and_a_source(self):
        text = SPEC.read_text(encoding="utf-8")
        rows = sm.spec_facts(text)
        self.assertGreaterEqual(len(rows), 20)
        for row in rows:
            with self.subTest(fact=row["id"]):
                self.assertEqual(sm.fact_problems(row), [])
        not_established = {r["id"] for r in rows if r["label"] == "not established"}
        self.assertIn("greater-with-side-omen", not_established)
        # A simulator result counts as confirmed game behaviour (the owner's
        # rule, 2026-12-21) but was not observed in the game by this project,
        # so a blueprint names it as it names a not-established fact.
        named = not_established | {r["id"] for r in rows if r["label"] == "simulator"}

        # each blueprint relies on exactly the facts the spec's table says,
        # and only on not-established or simulator ones
        table = sm.relied_on_table(text)
        self.assertEqual(set(table), named)
        for bp_id in V2:
            with self.subTest(blueprint=bp_id):
                relies = set(sm.BLUEPRINTS[bp_id].relies_on)
                self.assertLessEqual(relies, named)
                self.assertEqual(relies, {f for f, bps in table.items() if bp_id in bps})
        for bp_id, bp in sm.REROLL_BLUEPRINTS.items():
            with self.subTest(blueprint=bp_id):
                relies = set(bp.relies_on)
                self.assertLessEqual(relies, named)
                self.assertEqual(relies, {f for f, bps in table.items() if bp_id in bps})
        shipped = sorted(BLUEPRINT_DIR.glob("*.toml"))
        self.assertGreater(len(shipped), 10)
        for path in shipped:
            with self.subTest(shipped=path.name):
                relies = set(tomllib.loads(path.read_text(encoding="utf-8")).get("relies_on", []))
                self.assertLessEqual(relies, named)

        # controls: rows the check must refuse
        good = rows[0]
        for bad in (
            dict(good, label="community"),
            dict(good, label="simulator (Craft of Exile 2), not measured in game"),
            dict(good, source="https://poe2db.tw/us/Omen"),
            dict(good, source="poe2db, fetched 2026-10-29"),
            dict(good, fact=""),
        ):
            with self.subTest(bad=bad):
                self.assertTrue(sm.fact_problems(bad))

    def test_1_0_facts_carry_their_labels_and_sources(self):
        text = SPEC.read_text(encoding="utf-8")
        rows = {r["id"]: r for r in sm.spec_facts(text)}
        for fact_id, (label, words, sources) in {**FACTS_1_0, **FACTS_1_0_1}.items():
            with self.subTest(fact=fact_id):
                self.assertIn(fact_id, rows)
                self.assertEqual(rows[fact_id]["label"], label)
                for w in words:
                    self.assertIn(w, rows[fact_id]["fact"])
                for s in sources:
                    self.assertIn(s, rows[fact_id]["source"])
        # every simulator row says so in the exact words the app shows, and
        # no documented or measured row rests on the simulator alone
        for r in rows.values():
            with self.subTest(simulator=r["id"]):
                if r["label"] == "simulator":
                    self.assertIn(SIMULATOR_WORDS, r["fact"])
                    self.assertIn(SIMULATOR, r["source"])
                elif r["label"] in ("documented", "measured"):
                    others = [u for u in re.findall(r"https://[^\s,;)]+", r["source"]) if not u.startswith(SIMULATOR)]
                    self.assertTrue(others)
        labels = text.replace("\r\n", "\n").split("\n## Labels and sources\n", 1)[1].split("\n## ", 1)[0]
        self.assertIn("1.0.0c", labels)
        self.assertIn("| simulator |", labels)
        self.assertIn(SIMULATOR_WORDS, labels)

    def test_the_old_fracture_rule_is_gone_from_the_routes_relied_on_list(self):
        # documented in 1.0 (the jawbone's in 1.0.1), so no blueprint names
        # them any more
        table = sm.relied_on_table(SPEC.read_text(encoding="utf-8"))
        for fact_id in ("fractured-not-removed", "desecrated-unfracturable", "jawbone-new-weapons"):
            with self.subTest(fact=fact_id):
                self.assertNotIn(fact_id, table)
                for bp in sm.BLUEPRINTS.values():
                    self.assertNotIn(fact_id, bp.relies_on)

    def test_equipment_classes_are_1_0s(self):
        self.assertNotIn("Shields", sm.EQUIPMENT_CLASSES)
        for name in ("Tower Shields", "Crest Shields", "Targes", "Bucklers"):
            self.assertIn(name, sm.EQUIPMENT_CLASSES)

    def test_v2_blueprints_cover_all_28_classes(self):
        # 1.0.2: the bone routes name every class the data covers, the
        # swords, Daggers, Traps and Jewels included; the model's lists
        # follow the files. That a rare jewel holds two and two is named
        # (rare-jewel-two-two); that a jawbone covers the new weapon classes
        # is documented since the game's patch 1.0.1 (jawbone-new-weapons)
        index = json.loads((ROOT / "apps" / "crafting-helper" / "data" / "index.json").read_text(encoding="utf-8"))
        every = {c["class"] for c in index["classes"]}
        self.assertEqual(len(every), 28)
        self.assertEqual(set(sm.ALL_CLASSES), every)
        new = {"One Hand Swords", "Two Hand Swords", "Daggers", "Traps", "Jewels"}
        self.assertEqual(every - set(sm.EQUIPMENT_CLASSES), new)
        for bp_id in V2:
            with self.subTest(blueprint=bp_id):
                bp = sm.BLUEPRINTS[bp_id]
                self.assertEqual(set(bp.classes), every)
                self.assertIn("rare-jewel-two-two", bp.relies_on)
                self.assertNotIn("jawbone-new-weapons", bp.relies_on)
        for name in V2 + ["fracture-first", "full-rare-desecration-rescue"]:
            with self.subTest(shipped=name):
                shipped = tomllib.loads((BLUEPRINT_DIR / f"{name}.toml").read_text(encoding="utf-8"))
                self.assertEqual(set(shipped["classes"]), every)
                self.assertIn("rare-jewel-two-two", shipped["relies_on"])
                self.assertNotIn("jawbone-new-weapons", shipped["relies_on"])
        # the two cases on the new classes: no v2 blueprint refuses the class
        for case_id in ("sword-rare-clean-last-desecration", "jewel-rare-clean-last-desecration"):
            c = case(case_id)
            for bp_id in V2:
                with self.subTest(case=case_id, blueprint=bp_id):
                    self.assertNotEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).kind, "class-not-covered")
        # control: a blueprint that names only the 23 classes still refuses them
        narrow = copy.deepcopy(sm.BLUEPRINTS["rare-clean-then-slam"])
        narrow.classes = sm.EQUIPMENT_CLASSES
        for case_id in ("sword-rare-clean-last-desecration", "jewel-rare-clean-last-desecration"):
            with self.subTest(control=case_id):
                self.assertEqual(sm.plan(narrow, case(case_id)).kind, "class-not-covered")

    def test_route_facts_carry_their_labels(self):
        text = SPEC.read_text(encoding="utf-8")
        rows = {r["id"]: r for r in sm.spec_facts(text)}
        for fact_id, (label, words) in ROUTE_FACTS.items():
            with self.subTest(fact=fact_id):
                self.assertIn(fact_id, rows)
                self.assertEqual(rows[fact_id]["label"], label)
                for w in words:
                    self.assertIn(w, rows[fact_id]["fact"])
        # the retired blueprints are gone from the relied-on table and from
        # the reason a wrong reveal waits (part 1's review notes 5 and 6)
        table = sm.relied_on_table(text)
        # (`gloves-crit-melee` ships again since 1.0.2: an essence-only target)
        for retired in ("time-lost-jewel-radius",):
            with self.subTest(retired=retired):
                self.assertFalse([f for f, bps in table.items() if retired in bps])
                self.assertFalse((BLUEPRINT_DIR / f"{retired}.toml").exists())
        waits = sm._section(text.replace("\r\n", "\n"), "### A wrong reveal waits for the same-side exalt")
        self.assertNotIn("gloves-crit-melee", waits)
        # every blueprint the table names is shipped or one of the model's
        shipped = {p.stem for p in BLUEPRINT_DIR.glob("*.toml")} | set(sm.REROLL_BLUEPRINTS)
        for fact_id, bps in table.items():
            with self.subTest(names=fact_id):
                self.assertLessEqual(set(bps), shipped)


# The reveal's estimate (#49, the spec's "Reveal odds"): hand values worked
# from the spec's formula, written here apart from the parity file so
# neither can drift to match the other. Each is (exclusive pool n, aimed
# exclusive h, ordinary chance q or None, Abyssal Echoes, chance or None).
REVEAL_ANCHORS = [
    (7, 1, 0.0, False, 1 / 7),
    (7, 1, 0.0, True, 13 / 49),
    (0, 0, 0.1, False, 0.271),
    (0, 0, 0.1, True, 0.468559),
    (10, 0, 0.1, False, 0.19),
    (10, 1, 0.2, False, 0.424),
    (10, 0, 0.0, False, 0.0),
    (10, 0, None, False, None),
]
# The facts the estimate rests on, with the source each must cite.
REVEAL_FACTS = {
    "reveal-exclusive-row": ["poe2wiki.net", "exiledesk.com"],
    "reveal-ordinary-exalt-weights": ["poe2wiki.net"],
    "exclusive-weights-unknown": ["exiledesk.com"],
    "necromancy-without-pool": ["poe2wiki.net"],
}


def assert_chance(test, got, want):
    if want is None:
        test.assertIsNone(got)
    else:
        test.assertIsNotNone(got)
        test.assertAlmostEqual(got, want, places=9)


class RevealOdds(unittest.TestCase):
    def test_reveal_chance_matches_the_recorded_cases(self):
        data = json.loads(sm.REVEAL_ODDS.read_text(encoding="utf-8"))
        self.assertEqual(data["spec"], "docs/models/crafting-slots-spec.md")
        cases = data["cases"]
        self.assertGreaterEqual(len(cases), 8)
        self.assertEqual(len({c["id"] for c in cases}), len(cases))
        for c in cases:
            with self.subTest(case=c["id"]):
                got = sm.reveal_chance(c["exclusive_pool"], c["exclusive_hits"], c["ordinary"], c["echoes"])
                assert_chance(self, got, c["chance"])
        self.assertEqual(sm.reveal_problems(), [])
        # the kinds the spec asks the file to cover
        self.assertTrue(any(c["chance"] is None for c in cases), "an unknown")
        self.assertTrue(any(c["echoes"] for c in cases), "a reroll")
        self.assertTrue(any(c["exclusive_pool"] == 0 for c in cases), "no pool")
        self.assertTrue(any(c["exclusive_hits"] and c["ordinary"] for c in cases),
                        "a mixed exclusive and ordinary aim")
        for anchor in REVEAL_ANCHORS:
            with self.subTest(anchor=anchor):
                self.assertTrue(any(
                    (c["exclusive_pool"], c["exclusive_hits"], c["ordinary"], c["echoes"]) == anchor[:4]
                    for c in cases))

    def test_reveal_chance_anchors(self):
        for n, h, q, echoes, want in REVEAL_ANCHORS:
            with self.subTest(n=n, h=h, q=q, echoes=echoes):
                assert_chance(self, sm.reveal_chance(n, h, q, echoes), want)
        self.assertIs(sm.EXCLUSIVE_EQUAL_WEIGHT, True)
        # control: with the equal-weight switch off an exclusive aim is
        # unknown, and an estimate with no exclusive aim is unchanged
        saved = sm.EXCLUSIVE_EQUAL_WEIGHT
        sm.EXCLUSIVE_EQUAL_WEIGHT = False
        try:
            self.assertIsNone(sm.reveal_chance(7, 1, 0.0, False))
            self.assertIsNone(sm.reveal_chance(10, 1, 0.2, True))
            assert_chance(self, sm.reveal_chance(10, 0, 0.1, False), 0.19)
            assert_chance(self, sm.reveal_chance(0, 0, 0.1, False), 0.271)
        finally:
            sm.EXCLUSIVE_EQUAL_WEIGHT = saved
        # controls: inputs no item can give are refused, not estimated
        for bad in ((0, 1, 0.0, False), (3, 4, 0.0, False), (5, 1, 1.5, False), (-1, 0, 0.1, False)):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    sm.reveal_chance(*bad)

    def test_reveal_case_check_reports_a_changed_expectation(self):
        import tempfile
        data = json.loads(sm.REVEAL_ODDS.read_text(encoding="utf-8"))
        mutations = []
        known = next(c for c in data["cases"] if c["chance"] is not None and c["chance"] > 0)
        unknown = next(c for c in data["cases"] if c["chance"] is None)
        for case_id, chance in ((known["id"], known["chance"] + 0.01),
                                (known["id"], None),
                                (unknown["id"], 0.5)):
            mutated = copy.deepcopy(data)
            next(c for c in mutated["cases"] if c["id"] == case_id)["chance"] = chance
            mutations.append((case_id, mutated))
        with tempfile.TemporaryDirectory() as tmp:
            same = Path(tmp) / "same.json"
            same.write_text(json.dumps(data), encoding="utf-8")
            self.assertEqual(sm.reveal_problems(same), [])
            for i, (case_id, mutated) in enumerate(mutations):
                with self.subTest(case=case_id, chance=next(
                        c for c in mutated["cases"] if c["id"] == case_id)["chance"]):
                    path = Path(tmp) / f"mutated-{i}.json"
                    path.write_text(json.dumps(mutated), encoding="utf-8")
                    problems = sm.reveal_problems(path)
                    self.assertEqual(len(problems), 1, problems)
                    self.assertIn(case_id, problems[0])
                    self.assertTrue(sm.check(CASES, path))

    def test_reveal_facts_are_not_established(self):
        text = SPEC.read_text(encoding="utf-8")
        rows = {r["id"]: r for r in sm.spec_facts(text)}
        for fact_id, sources in REVEAL_FACTS.items():
            with self.subTest(fact=fact_id):
                self.assertIn(fact_id, rows)
                self.assertEqual(rows[fact_id]["label"], "not established")
                for s in sources:
                    self.assertIn(s, rows[fact_id]["source"])
        # the three reveal rows and, since 1.0.2, the Ancient bone's draw
        # level close the table, in this order
        self.assertEqual([r["id"] for r in sm.spec_facts(text)][-4:],
                         ["reveal-exclusive-row", "reveal-ordinary-exalt-weights", "exclusive-weights-unknown",
                          "ancient-bone-reveal-level"])
        # no blueprint relies on them: the odds' basis names them instead
        table = sm.relied_on_table(text)
        for fact_id in list(REVEAL_FACTS)[:3]:
            with self.subTest(relied_on=fact_id):
                self.assertEqual(table.get(fact_id), [])
        self.assertIn("\n## Reveal odds\n", text.replace("\r\n", "\n"))

    def test_reveal_draw_level_anchors(self):
        # written here from the spec's "Reveal odds", apart from the parity
        # file: an Ancient bone's level 40 and nothing else
        for bone in ("ancient-jawbone", "ancient-rib", "ancient-collarbone"):
            with self.subTest(bone=bone):
                self.assertEqual(sm.reveal_draw_level(bone), 40)
        for bone in ("gnawed-jawbone", "gnawed-rib", "gnawed-collarbone", "preserved-jawbone", "preserved-rib",
                     "preserved-collarbone", "altered-collarbone", "preserved-cranium",
                     # controls: no bone, and a currency with a minimum
                     # modifier level of its own that is not a bone
                     None, "perfect-exalted-orb", "greater-exalted-orb"):
            with self.subTest(bone=bone):
                self.assertIsNone(sm.reveal_draw_level(bone))

    def test_reveal_draw_level_cases_match_the_model(self):
        data = json.loads(sm.REVEAL_ODDS.read_text(encoding="utf-8"))
        levels = data["draw_levels"]
        self.assertEqual(len({c["id"] for c in levels}), len(levels))
        for c in levels:
            with self.subTest(entry=c["id"]):
                self.assertTrue(c["about"])
                self.assertEqual(sm.reveal_draw_level(c["bone"]), c["level"])
        # the coverage the spec asks for: every catalogued bone, no bone,
        # and a currency with a minimum modifier level that is not a bone
        bones = [g + "-" + k for g in ("gnawed", "preserved", "ancient") for k in ("jawbone", "rib", "collarbone")]
        bones += ["altered-collarbone", "preserved-cranium"]
        recorded = {c["bone"]: c["level"] for c in levels}
        for bone in bones + [None, "perfect-exalted-orb"]:
            with self.subTest(covered=bone):
                self.assertIn(bone, recorded)
        self.assertEqual(sorted(b for b, lv in recorded.items() if lv == 40),
                         ["ancient-collarbone", "ancient-jawbone", "ancient-rib"])
        self.assertIn("draw_levels", data["about"])
        self.assertEqual(sm.reveal_problems(), [])

    def test_reveal_draw_level_check_reports_a_changed_expectation(self):
        import tempfile
        data = json.loads(sm.REVEAL_ODDS.read_text(encoding="utf-8"))
        mutations = []
        for bone, level in (("ancient-rib", 50), ("ancient-collarbone", None), ("preserved-collarbone", 40)):
            mutated = copy.deepcopy(data)
            entry = next(c for c in mutated["draw_levels"] if c["bone"] == bone)
            entry["level"] = level
            mutations.append((entry["id"], mutated))
        missing = copy.deepcopy(data)
        del missing["draw_levels"]
        mutations.append(("draw_levels", missing))
        with tempfile.TemporaryDirectory() as tmp:
            same = Path(tmp) / "same.json"
            same.write_text(json.dumps(data), encoding="utf-8")
            self.assertEqual(sm.reveal_problems(same), [])
            self.assertEqual(sm.check(CASES, same), [])
            for i, (entry_id, mutated) in enumerate(mutations):
                with self.subTest(entry=entry_id):
                    path = Path(tmp) / f"mutated-{i}.json"
                    path.write_text(json.dumps(mutated), encoding="utf-8")
                    problems = sm.reveal_problems(path)
                    self.assertEqual(len(problems), 1, problems)
                    self.assertIn(entry_id, problems[0])
                    self.assertIn("reveal_draw_level", problems[0])
                    self.assertTrue(sm.check(CASES, path))

    def test_ancient_bone_reveal_level_is_not_established(self):
        text = SPEC.read_text(encoding="utf-8")
        rows = {r["id"]: r for r in sm.spec_facts(text)}
        row = rows["ancient-bone-reveal-level"]
        self.assertEqual(row["label"], "not established")
        self.assertEqual(sm.fact_problems(row), [])
        self.assertIn("40", row["fact"])
        self.assertIn("Ancient", row["fact"])
        self.assertIn("the owner's decision, 2026-12-20", row["source"])
        self.assertIn("https://poe2db.tw/us/Stackable_Currency", row["source"])
        self.assertEqual(sm.relied_on_table(text).get("ancient-bone-reveal-level"), [])
        # no shipped blueprint relies on it: the estimate's basis names it
        for path in sorted(BLUEPRINT_DIR.glob("*.toml")):
            with self.subTest(shipped=path.name):
                relies = tomllib.loads(path.read_text(encoding="utf-8")).get("relies_on", [])
                self.assertNotIn("ancient-bone-reveal-level", relies)


# --- the chaos reroll, conflicts and safe swaps (spec §§ "Chaos reroll",
# "Swap currency and modifier conflicts", "Safe swaps") ------------------------

REROLL = "chaos-reroll"
FRACTURE_FIRST = "chaos-reroll-fracture-first"
HYSTERIA = "essence-of-hysteria"
ANNUL = "orb-of-annulment"
# A route's steps as (goal, side, currency, omens, miss), written here from
# the spec apart from the case file.
REMOVE_DOWN_PLAIN = lambda side: ("remove-down", side, ANNUL, [], "none")  # noqa: E731
CHAOS_LOOP = ("reroll", None, "perfect-chaos-orb", [], "repeat")
LAST_SUFFIX = [("desecrate", "suffix", "desecrate", [DEX_NEC], "none"),
               ("reveal", None, "reveal", [ECHOES], "wrong-reveal")]
SWAP_HYSTERIA = ("add-wanted", "suffix", HYSTERIA, [], "none")
# A split removal as (its step, [(share, swap_conflict, steps), ...]); a
# split step ends the list it is in.
SPLIT_SAFE_SWAP = (REMOVE_DOWN_PLAIN("suffix"), [(1 / 2, [], [SWAP_HYSTERIA]),
                                                (1 / 2, ["s1"], [CHAOS_LOOP])])
REROLL_MUST_HOLD = {
    ("reroll-fractured-start", REROLL): [REMOVE_DOWN_PLAIN("suffix"), REMOVE_DOWN_PLAIN("prefix"),
                                         CHAOS_LOOP] + LAST_SUFFIX,
    ("reroll-unfractured-start", FRACTURE_FIRST): [
        ("fracture", None, "fracturing-orb", [], "fractured-non-target"),
        REMOVE_DOWN_PLAIN("suffix"), REMOVE_DOWN_PLAIN("prefix"), CHAOS_LOOP] + LAST_SUFFIX,
    ("reroll-unfractured-start", REROLL): [
        ("remove-down", "suffix", ANNUL, [DEX_ANN], "none"),
        ("remove-down", "suffix", ANNUL, [DEX_ANN], "none"),
        # the last removal down may take the target: it says so
        ("remove-down", "prefix", ANNUL, [], "target-lost"),
        ("add-wanted", "prefix", "perfect-exalted-orb", [SIN_EX], "filler")] + LAST_SUFFIX,
    ("reroll-bought-fractured-base", REROLL): [CHAOS_LOOP],
    ("reroll-jewel-two-two", REROLL): [REMOVE_DOWN_PLAIN("suffix"), REMOVE_DOWN_PLAIN("prefix"),
                                       ("reroll", None, "chaos-orb", [], "repeat")],
    ("reroll-fractured-non-target", REROLL): [
        REMOVE_DOWN_PLAIN("prefix"), CHAOS_LOOP,
        ("add-wanted", "prefix", "perfect-exalted-orb", [SIN_EX], "filler")] + LAST_SUFFIX,
    # The annulment down takes the lower tier or the junk, one chance in two
    # each: gone, the lower tier no longer refuses the swap; left, the
    # Chaos Orb loop rerolls it (spec § "The reroll cases").
    ("reroll-safe-swap", REROLL): [SPLIT_SAFE_SWAP],
    ("reroll-safe-swap-order", REROLL): [SPLIT_SAFE_SWAP],
    # Three suffixes: the two junk takes leave the same thing behind, one
    # outcome of 2/3, and its second annulment splits again.
    ("reroll-safe-swap-nested", REROLL): [(REMOVE_DOWN_PLAIN("suffix"), [
        (1 / 3, [], [SWAP_HYSTERIA]),
        (2 / 3, ["s1"], [SPLIT_SAFE_SWAP])])],
    ("reroll-safe-swap-forced", REROLL): [("add-wanted", "suffix", HYSTERIA, [], "none")],
    # The omen on the side of the swap's own target, on the other side, and
    # where neither side is safe or both omens are blocked (spec § "Safe
    # swaps", "With a Crystallisation omen").
    ("reroll-swap-lowest-loss", REROLL): [("add-wanted", "suffix", HYSTERIA, [DEX_CRY], "none")],
    ("reroll-swap-both-omens-blocked", REROLL): [("add-wanted", "suffix", HYSTERIA, [], "target-lost")],
    ("reroll-swap-omen-other-side", REROLL): [("add-wanted", "suffix", HYSTERIA, [SIN_CRY], "none")],
    ("reroll-swap-targets-both-sides", REROLL): [("add-wanted", "suffix", HYSTERIA, [], "target-lost")],
    # the fracture keeps the prefix target, so the prefixes are safe after it
    ("reroll-swap-targets-both-sides", FRACTURE_FIRST): [
        ("fracture", None, "fracturing-orb", [], "fractured-non-target"),
        ("add-wanted", "suffix", HYSTERIA, [SIN_CRY], "none")],
}


def reroll_cases():
    return {c.id: c for c in sm.load_reroll_cases()}


def reroll_route(case_id, bp_id=REROLL, **changes):
    c = with_changes(reroll_cases()[case_id], **changes)
    return sm.plan(sm.REROLL_BLUEPRINTS[bp_id], c)


def reroll_steps(record):
    """A route record's steps as (goal, side, currency, omens, miss), a split
    one as (that, [(share, swap_conflict, its steps), ...])."""
    out = []
    for s in record["steps"]:
        step = (s["goal"], s["side"], s["currency"], s["omens"], s["miss"])
        if "outcomes" in s:
            step = (step, [(o["share"], o["leaves"]["swap_conflict"], reroll_steps(o)) for o in s["outcomes"]])
        out.append(step)
    return out


def close_shares(test, got, want):
    """Compare two reroll_steps lists, shares within 1e-9."""
    test.assertEqual(len(got), len(want))
    for g, w in zip(got, want):
        if isinstance(w[1], list):
            test.assertEqual(g[0], w[0])
            test.assertEqual(len(g[1]), len(w[1]))
            for (gs, gc, gsteps), (ws, wc, wsteps) in zip(g[1], w[1]):
                test.assertAlmostEqual(gs, ws, places=9)
                test.assertEqual(gc, wc)
                close_shares(test, gsteps, wsteps)
        else:
            test.assertEqual(g, w)


def assert_hits(test, record, outcome=False):
    """`hit`: `split` on a split step, the last of its list; `done` on the
    last step of a complete route or outcome; `next` otherwise."""
    steps = record["steps"]
    for i, s in enumerate(steps):
        last = i == len(steps) - 1
        if "outcomes" in s:
            test.assertTrue(last, "a split step ends the list it is in")
            test.assertEqual(s["hit"], "split")
            test.assertAlmostEqual(sum(o["share"] for o in s["outcomes"]), 1.0, places=9)
            for o in s["outcomes"]:
                test.assertNotIn("fractured_slot", o)
                assert_hits(test, o, outcome=True)
        else:
            test.assertEqual(s["hit"], "done" if last and record["complete"] else "next")


class ChaosReroll(unittest.TestCase):
    def assert_route(self, case_id, bp_id):
        c = reroll_cases()[case_id]
        got = sm.plan(sm.REROLL_BLUEPRINTS[bp_id], c).reroll_record()
        self.assertEqual(got, c.expect[bp_id], "the case file and the model differ")
        self.assertTrue(got["complete"])
        close_shares(self, reroll_steps(got), REROLL_MUST_HOLD[(case_id, bp_id)])
        assert_hits(self, got)
        route = sm.plan(sm.REROLL_BLUEPRINTS[bp_id], c)
        for ps in route.walk():
            with self.subTest(step=ps.record):
                self.assertEqual(sm.omen_problems(ps), [])
                # a fractured modifier is never taken, on any outcome
                before = {m.alias for m in ps.before.item.mods() if m.fractured}
                for after in ps.afters():
                    self.assertLessEqual(before, {m.alias for m in after.item.mods() if m.fractured})
        return got

    def test_every_reroll_case_projects_as_recorded(self):
        self.assertEqual(sm.reroll_problems(), [])
        self.assertEqual(set(reroll_cases()), {k[0] for k in REROLL_MUST_HOLD})
        for (case_id, bp_id) in REROLL_MUST_HOLD:
            with self.subTest(case=case_id, blueprint=bp_id):
                self.assert_route(case_id, bp_id)
        self.assertEqual(set(sm.REROLL_BLUEPRINTS), {REROLL, FRACTURE_FIRST})
        for bp in sm.REROLL_BLUEPRINTS.values():
            self.assertEqual(len(bp.classes), 28)
            self.assertIn("Jewels", bp.classes)
        data = json.loads(sm.REROLL_CASES.read_text(encoding="utf-8"))
        self.assertEqual(data["spec"], "docs/models/crafting-slots-spec.md")
        for word in ("family", "swap_kind", "limits", "conflict", "fractured_slot", "hit", "miss", "placed",
                     "split", "outcomes", "share", "leaves", "swap_conflict", "family_excludes", "reach"):
            self.assertIn(word, data["about"])

    def test_reroll_check_reports_a_changed_expectation(self):
        import tempfile
        data = json.loads(sm.REROLL_CASES.read_text(encoding="utf-8"))
        mutated = copy.deepcopy(data)
        mutated["cases"][0]["expect"][REROLL]["steps"][0]["certain"] = False
        with tempfile.TemporaryDirectory() as tmp:
            same, bad = Path(tmp) / "same.json", Path(tmp) / "bad.json"
            same.write_text(json.dumps(data), encoding="utf-8")
            bad.write_text(json.dumps(mutated), encoding="utf-8")
            self.assertEqual(sm.reroll_problems(same), [])
            problems = sm.reroll_problems(bad)
            self.assertEqual(len(problems), 1, problems)
            self.assertIn(data["cases"][0]["id"], problems[0])
            self.assertTrue(sm.check(CASES, None, bad))

    def test_reroll_fractured_start(self):
        got = self.assert_route("reroll-fractured-start", REROLL)
        self.assertIsNone(got["fractured_slot"])
        # no unfractured target, so every removal down is certain
        self.assertTrue(all(s["certain"] for s in got["steps"] if s["goal"] == "remove-down"))
        # with a fractured modifier the fracture-first route does not start
        self.assertEqual(reroll_route("reroll-fractured-start", FRACTURE_FIRST).record(),
                         {"rejected": {"kind": "no-start-fits"}})
        # control: with only the fractured modifier left, an add comes first,
        # not the reroll (the simulator's add-without-removal is not used)
        c = reroll_cases()["reroll-fractured-start"]
        alone = with_changes(c, item=sm.Item("rare", [c.item.prefix[0]], []))
        first = sm.plan(sm.REROLL_BLUEPRINTS[REROLL], alone).reroll_record()["steps"][0]
        self.assertEqual((first["goal"], first["currency"]), ("add-wanted", "perfect-exalted-orb"))

    def test_reroll_unfractured_start_offers_both(self):
        fracture = self.assert_route("reroll-unfractured-start", FRACTURE_FIRST)
        annul = self.assert_route("reroll-unfractured-start", REROLL)
        # the fracture's odds are one target in four modifiers: not certain
        self.assertEqual(fracture["steps"][0]["certain"], False)
        st = sm.State.from_case(reroll_cases()["reroll-unfractured-start"])
        self.assertEqual(len(sm.fracturable(st)), 4)
        self.assertEqual(sum(1 for _, m in sm.fracturable(st) if m.is_target), 1)
        # the removal down that may take the unfractured target says so
        self.assertEqual([s["certain"] for s in annul["steps"] if s["goal"] == "remove-down"],
                         [True, True, False])
        # control: with three modifiers the orb does not fit, so only the
        # annul-down route is offered
        c = reroll_cases()["reroll-unfractured-start"]
        three = with_changes(c, item=sm.Item("rare", list(c.item.prefix), c.item.suffix[:1]))
        self.assertEqual(sm.plan(sm.REROLL_BLUEPRINTS[FRACTURE_FIRST], three).record(),
                         {"rejected": {"kind": "no-start-fits"}})
        self.assertNotIn("rejected", sm.plan(sm.REROLL_BLUEPRINTS[REROLL], three).record())

    def test_reroll_bought_fractured_base(self):
        got = self.assert_route("reroll-bought-fractured-base", REROLL)
        self.assertEqual(len(got["steps"]), 1)
        self.assertEqual(reroll_route("reroll-bought-fractured-base", FRACTURE_FIRST).record(),
                         {"rejected": {"kind": "no-start-fits"}})
        # the same item as the baseline's, where the v2 blueprints give none
        c, base = reroll_cases()["reroll-bought-fractured-base"], BOUGHT_BASE()
        self.assertEqual(c.cls, base.cls)
        self.assertEqual([(m.alias, m.role, m.fractured) for m in c.item.mods()],
                         [(m.alias, m.role, m.fractured) for m in base.item.mods()])
        self.assertEqual([t.alias for t in c.targets], [t.alias for t in base.targets])

    def test_reroll_unusual_affix_limits(self):
        got = self.assert_route("reroll-jewel-two-two", REROLL)
        c = reroll_cases()["reroll-jewel-two-two"]
        self.assertEqual(c.limits, {"prefix": 2, "suffix": 2})
        acc = sm.accounting(sm.State.from_case(c))
        self.assertEqual((acc["prefix"].cap, acc["suffix"].cap, acc["suffix"].free), (2, 2, 0))
        # on a jewel a grade with a minimum modifier level is passed over
        self.assertEqual(got["steps"][-1]["currency"], "chaos-orb")
        # control: the same item as a ring takes the Perfect Chaos Orb
        ring = sm.plan(sm.REROLL_BLUEPRINTS[REROLL], with_changes(c, cls="Rings")).reroll_record()
        self.assertEqual(ring["steps"][-1]["currency"], "perfect-chaos-orb")
        # control: a third prefix target does not fit two prefix slots
        three = c.targets + (sm.Target("p2", "prefix", "base", None),
                             sm.Target("p3", "prefix", "base", None))
        self.assertEqual(sm.plan(sm.REROLL_BLUEPRINTS[REROLL], with_changes(c, targets=three)).record(),
                         {"rejected": {"kind": "targets-exceed-slots"}})
        self.assertNotIn("rejected", sm.plan(sm.REROLL_BLUEPRINTS[REROLL],
                                             with_changes(c, targets=three, limits=None)).record())

    def test_fractured_non_target_uses_a_slot(self):
        got = self.assert_route("reroll-fractured-non-target", REROLL)
        self.assertEqual(got["fractured_slot"], "prefix")
        c = reroll_cases()["reroll-fractured-non-target"]
        # control: a third prefix target leaves no slot for the fractured junk
        more = c.targets + (sm.Target("p3", "prefix", "base", None),)
        self.assertEqual(reroll_route("reroll-fractured-non-target", targets=more).record(),
                         {"rejected": {"kind": "fractured-slot-used"}})
        # control: a target sharing the fractured junk's family can never land
        fixed = next(m for m in c.item.mods() if m.fractured)
        clash = tuple(sm.Target(t.alias, t.side, t.pool, t.essence, t.lord,
                                fixed.family if t.alias == "s1" else t.family) for t in c.targets)
        self.assertEqual(reroll_route("reroll-fractured-non-target", targets=clash).record(),
                         {"rejected": {"kind": "fractured-slot-used"}})
        # a fractured target is no such modifier
        self.assertIsNone(self.assert_route("reroll-fractured-start", REROLL)["fractured_slot"])

    def test_chaos_replacement_may_share_the_removed_modifiers_family(self):
        c = reroll_cases()["reroll-safe-swap"]
        low = next(m for m in c.item.mods() if m.alias == "low-s1")
        s1 = next(t for t in c.targets if t.alias == "s1")
        self.assertEqual(low.family, s1.family)
        # the reroll state with the target's own lower tier as its one modifier
        st = sm.State.from_case(with_changes(c, item=sm.Item("rare", list(c.item.prefix), [low])))
        self.assertEqual([t.alias for t in sm.chaos_placeable(st)], ["s1"])
        acc = sm.accounting(st)
        choice = sm.evaluate(st, sm.REROLL, acc)
        self.assertIsInstance(choice, sm.Choice)
        after = sm.apply_hit(st, choice)
        self.assertEqual(sorted(m.alias for m in after.item.mods()), ["p1", "s1"])
        # while the swap is refused there (its family is on the item)
        self.assertIsNone(sm.swap_fit(st, s1)[0])
        # control: a family that stays on the item (the fractured target's)
        # is never rolled
        clash = tuple(sm.Target(t.alias, t.side, t.pool, t.essence, t.lord, "fam-p1")
                      if t.alias == "s1" else t for t in c.targets)
        st2 = sm.State.from_case(with_changes(c, item=sm.Item("rare", list(c.item.prefix), [low]),
                                              targets=clash))
        self.assertEqual(sm.chaos_placeable(st2), [])
        self.assertIsInstance(sm.evaluate(st2, sm.REROLL, sm.accounting(st2)), str)


class Conflicts(unittest.TestCase):
    def swap_state(self, case_id="reroll-safe-swap", **changes):
        c = with_changes(reroll_cases()[case_id], **changes)
        st = sm.State.from_case(c)
        return st, next(t for t in c.targets if t.swap)

    def test_conflict_refused_is_the_default(self):
        self.assertEqual(set(sm.CONFLICT_VALUES.values()), {"refused"})
        self.assertEqual(set(sm.CONFLICT_VALUES),
                         {"perfect-essence", "corrupted-essence", "alloy", "liquid-emotion"})
        st, t = self.swap_state(conflict=None)
        self.assertEqual(sm.conflict_value(st, t), "refused")
        got, why = sm.swap_fit(st, t)
        self.assertIsNone(got)
        self.assertIn("remove low-s1 first", why)
        self.assertIn(SIMULATOR_WORDS, why)
        # in a route: not a candidate at the start; the annulment down
        # splits, and the swap is taken on the outcome whose take was the
        # conflicting lower tier, never on the other
        record = reroll_route("reroll-safe-swap", conflict=None).reroll_record()
        self.assertEqual(record, reroll_cases()["reroll-safe-swap"].expect[REROLL])
        self.assertEqual([s["goal"] for s in record["steps"]], ["remove-down"])
        gone, left = record["steps"][0]["outcomes"]
        self.assertEqual((gone["leaves"]["swap_conflict"], [s["currency"] for s in gone["steps"]]),
                         ([], [HYSTERIA]))
        self.assertEqual((left["leaves"]["swap_conflict"], [s["goal"] for s in left["steps"]]),
                         (["s1"], ["reroll"]))
        # control: with no modifier of its family on the item the swap fits
        st2, t2 = self.swap_state(item=sm.Item("rare", list(st.item.prefix), st.item.suffix[1:]))
        self.assertIsNotNone(sm.swap_fit(st2, t2)[0])

    def test_conflict_forced_removes_the_conflicting_modifier(self):
        st, t = self.swap_state("reroll-safe-swap-forced")
        self.assertEqual(sm.conflict_value(st, t), "forced")
        got, _ = sm.swap_fit(st, t)
        self.assertEqual(got.forced.alias, "low-s1")
        self.assertEqual([m.alias for _, m in got.at_risk], ["low-s1"])
        self.assertEqual(sm.swap_loss(got), (0, 1))
        choice = sm.evaluate(st, sm.SWAP_STEP, sm.accounting(st))
        after = sm.apply_hit(st, choice)
        self.assertEqual(sorted(m.alias for m in after.item.suffix), ["junk-s2", "s1"])
        self.assertTrue(next(m for m in after.item.mods() if m.alias == "s1").crafted)
        # control: under refused the same item's swap is not a candidate
        st2, _ = self.swap_state("reroll-safe-swap-forced", conflict="refused")
        self.assertIsInstance(sm.evaluate(st2, sm.SWAP_STEP, sm.accounting(st2)), str)
        # a second crafted currency is refused, whatever the value
        crafted = copy.deepcopy(st.item)
        crafted.suffix[1].crafted = True
        st3, t3 = self.swap_state("reroll-safe-swap-forced", item=crafted)
        self.assertIn("crafted-second-refused", sm.swap_fit(st3, t3)[1])

    def test_conflict_with_a_fractured_modifier_is_never_usable(self):
        c = reroll_cases()["reroll-safe-swap"]
        item = copy.deepcopy(c.item)
        item.suffix[0].fractured = True  # the lower tier, fractured
        for value in sm.CONFLICTS:
            with self.subTest(conflict=value):
                st, t = self.swap_state(item=item, conflict=value)
                got, why = sm.swap_fit(st, t)
                self.assertIsNone(got)
                self.assertIn("never usable", why)
                self.assertIn("low-s1", why)
                # the route says the fractured modifier blocks its target
                self.assertEqual(reroll_route("reroll-safe-swap", item=item, conflict=value).record(),
                                 {"rejected": {"kind": "fractured-slot-used"}})
        # control: a fractured modifier of another family does not block it
        other_item = copy.deepcopy(c.item)
        other_item.suffix[1].fractured = True
        st, t = self.swap_state(item=other_item, conflict="forced")
        self.assertIsNotNone(sm.swap_fit(st, t)[0])
        # the added side full of fractured modifiers: nothing it may remove
        full = sm.Item("rare", [], [sm.Mod(f"f{i}", "junk", fractured=True, family=f"x{i}") for i in range(3)])
        st, t = self.swap_state(item=full)
        self.assertIn("no modifier it may remove", sm.swap_fit(st, t)[1])

    def test_swap_is_placed_where_its_removal_is_certain(self):
        bp = sm.REROLL_BLUEPRINTS[REROLL]
        st, _ = self.swap_state()
        sm.ensure_bindings(st, bp)
        # refused at the start, certain on the outcome where the annulment
        # took the lower tier
        self.assertEqual(sm.swap_spot(st, bp), 1)
        record = reroll_route("reroll-safe-swap").reroll_record()
        gone, left = record["steps"][-1]["outcomes"]
        swap = gone["steps"][-1]
        self.assertEqual((swap["currency"], swap["certain"], swap["placed"], swap["reach"]),
                         (HYSTERIA, True, "certain", 0.5))
        # it replaced the Chaos Orb loop on that outcome alone: where the
        # lower tier stays the swap is refused, and the loop rerolls it
        self.assertNotIn("reroll", [s["goal"] for s in gone["steps"]])
        self.assertEqual([s["goal"] for s in left["steps"]], ["reroll"])
        # from the item the junk take leaves, the swap fits nowhere
        st_left = sm.State.from_case(with_changes(
            reroll_cases()["reroll-safe-swap"],
            item=sm.Item("rare", list(st.item.prefix), st.item.suffix[:1])))
        sm.ensure_bindings(st_left, bp)
        self.assertIsNone(sm.swap_spot(st_left, bp))
        # no certain state, the plain swap alone left (both omens blocked):
        # the one with the lowest chance of losing a target
        st2, _ = self.swap_state("reroll-swap-both-omens-blocked")
        sm.ensure_bindings(st2, bp)
        self.assertEqual(sm.swap_spot(st2, bp), 0)
        lowest = reroll_route("reroll-swap-both-omens-blocked").reroll_record()["steps"][0]
        self.assertEqual((lowest["certain"], lowest["placed"]), (False, "lowest-loss"))
        self.assertEqual(sm.swap_loss(sm.swap_fit(st2, sm.swap_target(st2))[0]), (1, 3))
        # control: with the essence blocked there is no swap, and the Chaos
        # Orb loop places the target
        blocked = reroll_route("reroll-safe-swap", blocked=frozenset({HYSTERIA})).reroll_record()
        self.assertEqual([s["goal"] for s in blocked["steps"]], ["remove-down", "reroll"])

    def test_v2_blueprints_carry_the_safe_swap(self):
        # 1.0.2 (§ "Safe swaps", "Which blueprints carry it"): every
        # state-ordered blueprint but fractured-essence-swap has one `swap`
        # step, listed after its `remove` step (after `light-last` where it
        # has none), with the facts the chaos reroll names for it
        six = V2 + ["body-armours-single-prefix", "weapons-physical-generic"]
        for bp_id in V2:
            with self.subTest(model=bp_id):
                ids = [s.id for s in sm.BLUEPRINTS[bp_id].steps]
                self.assertEqual([s.id for s in sm.BLUEPRINTS[bp_id].steps if sm.is_swap_step(s)], ["swap"])
                self.assertEqual(ids[ids.index("swap") - 1], "remove")
                self.assertLessEqual(set(sm.SWAP_FACTS), set(sm.BLUEPRINTS[bp_id].relies_on))
        # since 2026-12-23 the step's two alternatives are the plain swap and
        # the swap with its side omen, on the safe side
        self.assertEqual((sm.SWAP_STEP.side, [(a.currency, a.omens) for a in sm.SWAP_STEP.actions]),
                         ("safe", [(sm.SWAP, ()), (sm.SWAP, ("side-omen",))]))
        self.assertIn("crystallisation-special-essences", sm.SWAP_FACTS)
        for name in six + list(sm.REROLL_BLUEPRINTS):
            with self.subTest(alternatives=name):
                shipped = tomllib.loads((BLUEPRINT_DIR / f"{name}.toml").read_text(encoding="utf-8"))
                step = next(s for s in shipped["step"] if s["id"] == "swap")
                self.assertEqual((step.get("side"), [(a["currency"], a.get("omens", [])) for a in step["action"]]),
                                 ("safe", [(sm.SWAP, []), (sm.SWAP, ["side-omen"])]))
                self.assertLessEqual(set(sm.SWAP_FACTS), set(shipped["relies_on"]))
        for name in six:
            with self.subTest(shipped=name):
                shipped = tomllib.loads((BLUEPRINT_DIR / f"{name}.toml").read_text(encoding="utf-8"))
                ids = [s["id"] for s in shipped["step"]]
                swaps = [s["id"] for s in shipped["step"]
                         if any(a["currency"] == sm.SWAP for a in s.get("action", []))]
                self.assertEqual(swaps, ["swap"])
                self.assertEqual(shipped.get("order"), "state")
                before = "light-last" if name == "weapons-physical-generic" else "remove"
                self.assertEqual(ids[ids.index("swap") - 1], before)
                self.assertLessEqual(set(sm.SWAP_FACTS), set(shipped["relies_on"]))
        essence_swap = tomllib.loads((BLUEPRINT_DIR / "fractured-essence-swap.toml").read_text(encoding="utf-8"))
        self.assertFalse([s for s in essence_swap["step"]
                          if any(a["currency"] == sm.SWAP for a in s.get("action", []))])
        # the case: a full suffix side of non-targets makes the swap certain
        # at the item as it stands, so each rare route takes it first
        c = case("swap-rare-clean-safe")
        for bp_id in V2:
            with self.subTest(case=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).record(), c.expect[bp_id])
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c).record()["steps"][0]
        self.assertEqual((first["currency"], first["certain"], first["placed"]), (HYSTERIA, True, "certain"))
        # control: the same blueprint without the step annuls and slams instead
        bare = copy.deepcopy(sm.BLUEPRINTS["rare-clean-then-slam"])
        bare.steps = [s for s in bare.steps if not sm.is_swap_step(s)]
        self.assertNotIn(HYSTERIA, json.dumps(sm.plan(bare, c).record()))

    def test_add_route_swap_only_when_certain(self):
        # 1.0.2 (§ "Safe swaps", "Only where it is certain"): attempt 1's
        # magic ring, Mana (prefix) and Fire Resistance (suffix) on it, Life
        # by Essence of the Body and Mana Regeneration by Essence of
        # Hysteria missing. Once the essence makes it rare, the route
        # desecrates a suffix for the regeneration; the swap's removal there
        # may take three targets in four, and an unrevealed modifier waits
        # for its target, so it is no swap state, and no state is certain
        def mod(alias, level):
            return {"alias": alias, "role": "target", "fractured": False, "desecrated": False,
                    "unrevealed": False, "level": level}
        c = sm.case_from_dict({
            "id": "magic-ring-hysteria", "class": "Rings", "rarity": "magic",
            "prefixes": [mod("p1", 60)], "suffixes": [mod("s1", 45)],
            "targets": [{"alias": "p1", "side": "prefix", "pool": "base", "essence": None},
                        {"alias": "s1", "side": "suffix", "pool": "base", "essence": None},
                        {"alias": "p2", "side": "prefix", "pool": "base", "essence": "essence-of-the-body"},
                        {"alias": "s2", "side": "suffix", "pool": "base", "essence": None, "family": "f-s2",
                         "swap": HYSTERIA, "swap_kind": "corrupted-essence"}],
            "blocked": [], "hardest": "s2", "expect": {}})
        bp = sm.BLUEPRINTS["magic-augment-essence"]
        record = sm.plan(bp, c).record()
        self.assertTrue(record["complete"])
        self.assertEqual([s["currency"] for s in record["steps"]], ["essence-of-the-body", "desecrate", "reveal"])
        self.assertNotIn(HYSTERIA, json.dumps(record))
        # the swap fits at the desecrated state (three targets in four at
        # risk), but is placed nowhere on this blueprint
        st = sm.State.from_case(c)
        for _ in range(2):
            sm.ensure_bindings(st, bp)
            choice, _ = sm.next_step(st, bp, sm.accounting(st))
            st = sm.apply_hit(st, choice)
        self.assertTrue(any(m.unrevealed and m.waits_for == "s2" for m in st.item.mods()))
        got, _ = sm.swap_fit(st, sm.swap_target(st))
        self.assertEqual(sm.swap_loss(got), (3, 4))
        self.assertIsNone(sm.swap_spot(st, bp))
        self.assertIn("certain removal", sm.safe_swap(st, bp, sm.accounting(st)))
        # control: the same blueprint with a `reroll` step keeps the chaos
        # reroll's lowest-loss fallback, and takes the swap at that state
        rerolls = copy.deepcopy(bp)
        rerolls.steps = list(rerolls.steps) + [sm.REROLL]
        swap = json.loads(json.dumps(sm.plan(rerolls, c).record()))["steps"][-1]
        self.assertEqual((swap["currency"], swap["certain"], swap["placed"]), (HYSTERIA, False, "lowest-loss"))


# --- the Crystallisation omens on the swap (spec § "Safe swaps", "With a
# Crystallisation omen") -------------------------------------------------------


def plain_swap_only(bp):
    """The blueprint with the `swap` step as it was before the omens: the
    plain alternative alone, no side rule."""
    old = copy.deepcopy(bp)
    old.steps = [sm.Step("swap", "add-wanted", actions=(sm.Action(sm.SWAP),)) if sm.is_swap_step(s) else s
                 for s in old.steps]
    return old


class CrystallisedSwap(unittest.TestCase):
    BLUEPRINTS = {**{b: sm.BLUEPRINTS[b] for b in V2}, **sm.REROLL_BLUEPRINTS}
    REGEN = sm.Target("s1", "suffix", "base", None, family="fam-s1", swap=HYSTERIA, swap_kind="corrupted-essence")

    def ring(self, prefixes, suffixes, targets=(), **changes):
        """A rare ring whose missing suffix target Essence of Hysteria adds.
        A modifier is an alias (`p…` and `t…` targets, else junk), with `*`
        for a fractured one and `#` for a Forgemark."""
        def mod(name):
            alias = name.strip("*#")
            role = "target" if alias[0] in "pt" else "junk"
            if "#" in name:
                return sm.Mod(alias, role, mark="forgemark")
            return sm.Mod(alias, role, level=40, family=f"fam-{alias}", fractured="*" in name)
        item = sm.Item("rare", [mod(p) for p in prefixes], [mod(s) for s in suffixes])
        held = [sm.Target(m.alias, side, "base", None, family=m.family)
                for side in sm.SIDES for m in item.side(side) if m.is_target]
        base = {"item": item, "targets": tuple(held) + tuple(targets) + (self.REGEN,), "blocked": frozenset(),
                "conflict": None}
        return with_changes(reroll_cases()["reroll-swap-lowest-loss"], **{**base, **changes})

    def swap(self, c):
        """What the shipped `swap` step takes on the item as it stands."""
        st = sm.State.from_case(c)
        return st, sm.evaluate(st, sm.SWAP_STEP, sm.accounting(st))

    def first(self, bp_id, c):
        return sm.plan(self.BLUEPRINTS[bp_id], c).record()["steps"][0]

    def assert_as_before(self, c):
        for bp_id, bp in self.BLUEPRINTS.items():
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(bp, c).record(), sm.plan(plain_swap_only(bp), c).record())

    # --- baselines ---

    def test_blocked_omens_plan_as_before_baseline(self):
        for prefixes, suffixes in ((["p1", "a"], ["b"]), (["a", "b"], ["t2"]), (["p1"], ["a", "b", "c"]),
                                   (["p1", "a"], ["t2", "b"])):
            c = self.ring(prefixes, suffixes, blocked=frozenset({SIN_CRY, DEX_CRY}))
            with self.subTest(item=(prefixes, suffixes)):
                self.assert_as_before(c)
        # pinned: the chaos reroll's lowest loss, as it was recorded
        got = self.first(REROLL, self.ring(["p1", "a"], ["b"], blocked=frozenset({SIN_CRY, DEX_CRY})))
        self.assertEqual((got["currency"], got["omens"], got["certain"], got["placed"]),
                         (HYSTERIA, [], False, "lowest-loss"))
        # and a route that adds takes no swap there
        got = self.first("rare-clean-then-slam", self.ring(["p1", "a"], ["b"], blocked=frozenset({SIN_CRY, DEX_CRY})))
        self.assertNotEqual(got["currency"], HYSTERIA)

    def test_one_plain_alternative_plans_as_before_baseline(self):
        c = self.ring(["p1", "a"], ["b"])
        reroll = plain_swap_only(sm.REROLL_BLUEPRINTS[REROLL])
        got = sm.plan(reroll, c).record()["steps"][0]
        self.assertEqual((got["currency"], got["omens"], got["certain"], got["placed"]),
                         (HYSTERIA, [], False, "lowest-loss"))
        clean = plain_swap_only(sm.BLUEPRINTS["rare-clean-then-slam"])
        self.assertNotIn(HYSTERIA, json.dumps(sm.plan(clean, c).record()))

    def test_targets_on_both_sides_take_no_omen_baseline(self):
        c = self.ring(["p1", "a"], ["t2", "b"])
        _, got = self.swap(c)
        self.assertEqual(got.omens, [])
        for bp_id in V2 + [REROLL]:
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(self.BLUEPRINTS[bp_id], c).record(),
                                 sm.plan(plain_swap_only(self.BLUEPRINTS[bp_id]), c).record())
        # control: with the prefix target gone the prefixes are safe
        self.assertEqual(self.swap(self.ring(["c", "a"], ["t2", "b"]))[1].omens, [SIN_CRY])

    # --- targets ---

    def test_the_omen_on_the_targets_own_side(self):
        c = self.ring(["p1", "a"], ["b"])
        for bp_id in V2[:2] + V2[3:] + [REROLL]:
            with self.subTest(blueprint=bp_id):
                got = self.first(bp_id, c)
                self.assertEqual((got["side"], got["currency"], got["omens"], got["certain"], got["placed"]),
                                 ("suffix", HYSTERIA, [DEX_CRY], True, "certain"))
        # the throwaway suffix goes, whatever the listing order, and the
        # target lands beside what stays
        st, choice = self.swap(c)
        after = sm.apply_hit(st, choice)
        self.assertEqual([m.alias for m in after.item.prefix], ["p1", "a"])
        self.assertEqual([m.alias for m in after.item.suffix], ["s1"])

    def test_the_omen_on_the_other_side_keeps_the_landing_side(self):
        c = self.ring(["a", "b"], ["t2"])
        st, choice = self.swap(c)
        self.assertEqual((choice.side, choice.omens), ("suffix", [SIN_CRY]))
        after = sm.apply_hit(st, choice)
        self.assertEqual([m.alias for m in after.item.prefix], ["b"])
        self.assertEqual([m.alias for m in after.item.suffix], ["t2", "s1"])
        got = self.first("rare-clean-then-slam", c)
        self.assertEqual((got["side"], got["omens"], got["certain"]), ("suffix", [SIN_CRY], True))

    def test_the_plain_swap_where_it_is_safe(self):
        # nothing wanted at risk, or the target's side full of throwaways
        for prefixes, suffixes in ((["a"], ["b"]), (["p1"], ["a", "b", "c"]), (["p1*", "a"], ["b"])):
            with self.subTest(item=(prefixes, suffixes)):
                _, choice = self.swap(self.ring(prefixes, suffixes))
                self.assertEqual(choice.omens, [])
                self.assertEqual(self.first("rare-clean-then-slam", self.ring(prefixes, suffixes))["omens"], [])

    def test_the_other_side_needs_room_on_the_targets_side(self):
        # the suffixes are full of a target and throwaways, so the removal
        # must make room there and no omen makes it certain
        full = self.ring(["a", "b"], ["t2", "c", "d"])
        st, choice = self.swap(full)
        self.assertEqual(choice.omens, [])
        got, why = sm.swap_fit(st, self.REGEN, "prefix")
        self.assertIsNone(got)
        self.assertIn("no free slot where its modifier lands", why)
        # control: a free suffix, and the prefixes are safe
        self.assertEqual(self.swap(self.ring(["a", "b"], ["t2", "c"]))[1].omens, [SIN_CRY])

    def test_nothing_to_take_is_no_swap(self):
        st, choice = self.swap(self.ring(["p1*"], []))
        self.assertIsInstance(choice, str)
        self.assertIn("no modifier it may remove", choice)
        # and an empty or fractured side is not safe
        c = self.ring(["p1", "a"], ["b*"])
        st, choice = self.swap(c)
        self.assertIsNone(sm.swap_fit(st, self.REGEN, "suffix")[0])
        self.assertEqual(choice.omens, [])

    def test_an_awaited_target_takes_the_swap_only_where_it_is_certain(self):
        # a Forgemark on the item awaits the target: no lowest loss, but the
        # omen's certain swap is taken, and leaves the mark alone
        # (the bone blocked: with it the plain swap is certain once an
        # unrevealed modifier fills the suffixes)
        held = sm.State.from_case(self.ring(["p1", "a"], ["b", "m#"], marks=True, last_resort=True,
                                            blocked=frozenset({"desecrate"})))
        bp = sm.REROLL_BLUEPRINTS[REROLL]
        held.item.suffix[1].grade = "perfect"
        held.targets = tuple(dataclasses.replace(t, forge_pool=sm.FORGE_GRADES) if t.alias == "s1" else t
                             for t in held.targets)
        if "s1" not in sm.awaited(held):
            self.fail(f"the mark does not await the target: {sm.awaited(held)}")
        self.assertEqual(sm.swap_spot(held, bp), 0)
        self.assertIsNone(sm.swap_spot(held, plain_swap_only(bp)))
        blocked = copy.deepcopy(held)
        blocked.blocked |= {SIN_CRY, DEX_CRY}
        self.assertIsNone(sm.swap_spot(blocked, bp))

    def test_a_mark_on_the_omens_side_counts(self):
        st, choice = self.swap(self.ring(["p1", "a"], ["b", "m#"]))
        self.assertEqual(choice.omens, [DEX_CRY])
        self.assertEqual(sm.mark_loss(st, choice), (1, 2))
        # one on the side the omen excludes is out of the removal's reach
        st, choice = self.swap(self.ring(["p1", "m#"], ["b"]))
        self.assertEqual(choice.omens, [DEX_CRY])
        self.assertEqual(sm.mark_loss(st, choice), (0, 1))

    def test_a_forced_conflict_on_the_excluded_side_is_refused(self):
        c = self.ring(["p1", "a"], ["b"], conflict="forced")
        c.item.prefix[1].family = "fam-s1"
        st, choice = self.swap(c)
        # the plain swap takes the conflicting prefix for certain
        self.assertEqual((choice.omens, [m.alias for _, m in sm.swap_fit(st, self.REGEN)[0].at_risk]), ([], ["a"]))
        got, why = sm.swap_fit(st, self.REGEN, "suffix")
        self.assertIsNone(got)
        self.assertIn("excludes", why)
        self.assertIsNotNone(sm.swap_fit(st, self.REGEN, "prefix")[0])
        # `refused` refuses both alternatives
        st, choice = self.swap(with_changes(c, conflict="refused"))
        self.assertIsInstance(choice, str)
        self.assertEqual([sm.swap_fit(st, self.REGEN, s)[0] for s in (None,) + sm.SIDES], [None] * 3)

    def test_a_currency_the_omens_do_not_name_takes_none(self):
        c = self.ring(["p1", "a"], ["b"])
        liquid = dataclasses.replace(self.REGEN, swap="liquid-guilt", swap_kind="liquid-emotion")
        c.targets = c.targets[:-1] + (liquid,)
        self.assertEqual(self.swap(c)[1].omens, [])
        self.assert_as_before(c)
        # control: an alloy is named by them
        c.targets = c.targets[:-1] + (dataclasses.replace(self.REGEN, swap="swift-alloy", swap_kind="alloy"),)
        self.assertEqual(self.swap(c)[1].omens, [DEX_CRY])

    def test_one_blocked_omen_leaves_the_other(self):
        # both sides safe one at a time: the target's own side comes first
        c = self.ring(["p1", "a"], ["b"], blocked=frozenset({DEX_CRY}))
        self.assertEqual(self.swap(c)[1].omens, [])
        c = self.ring(["a"], ["t2"], blocked=frozenset({DEX_CRY}))
        self.assertEqual(self.swap(c)[1].omens, [SIN_CRY])

    def test_an_omen_swap_is_checked_like_any_projected_step(self):
        c = self.ring(["a", "b"], ["t2"])
        step = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c).steps[0]
        self.assertEqual(sm.omen_problems(step), [])
        # controls: an omen that makes nothing certain, and another family's
        wrong = copy.deepcopy(step)
        wrong.record["certain"] = False
        self.assertTrue(sm.omen_problems(wrong))
        wrong = copy.deepcopy(step)
        wrong.record["omens"] = [SIN_ANN]
        self.assertTrue(sm.omen_problems(wrong))


# --- a target only an essence or alloy adds (spec § "A target only an essence
# or alloy adds") ---------------------------------------------------------------

SWIFT = "swift-alloy"
ICE = "perfect-essence-of-ice"


class SwapBesideAnUnrevealed(unittest.TestCase):
    """The swap leaves an unrevealed desecrated modifier alone (spec § "Safe
    swaps", "What does not fit"), pinned on the items of the engine's three
    tests (`state_order.rs`, `the_omen_never_holds_the_removal_to_an_unrevealed_modifier`
    and the two after it): Mana missing on the prefixes, Fire Resistance on
    the suffixes, and a suffix only the swap's currency adds first."""
    BLUEPRINTS = CrystallisedSwap.BLUEPRINTS
    ON_A_RARE = ["close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam", REROLL]
    SWAPS_AT_ONCE = ON_A_RARE[1:]
    REGEN = CrystallisedSwap.REGEN
    ALLOY = sm.Target("e1", "suffix", "essence", None, family="fam-e1", swap=SWIFT, swap_kind="alloy")
    MANA = sm.Target("p1", "prefix", "base", None, family="fam-p1")
    FIRE = sm.Target("t2", "suffix", "base", None, family="fam-t2")

    def ring(self, prefixes, third, fire="t2", **changes):
        """`a` is Accuracy Rating, a throwaway; `?` the bone's unrevealed
        prefix, which waits for no target on a pasted item; `fire` is `t2*`
        when it is fractured."""
        c = CrystallisedSwap.ring(self, [p for p in prefixes if p != "?"], [fire], (), hardest="p1", **changes)
        if "?" in prefixes:
            c.item.prefix.append(sm.Mod("unrevealed", "junk", desecrated=True, unrevealed=True))
        return with_changes(c, targets=(self.MANA, self.FIRE, third))

    def record(self, bp_id, c):
        return sm.plan(self.BLUEPRINTS[bp_id], c).record()

    def swap(self, c):
        st = sm.State.from_case(c)
        return st, sm.evaluate(st, sm.SWAP_STEP, sm.accounting(st))

    def sure_swaps(self, bp_id, c):
        """The certain swaps of a route, over every outcome."""
        route = sm.plan(self.BLUEPRINTS[bp_id], c)
        return [s.choice.omens for s in route.walk() if s.choice.kind == "swap" and s.record["certain"]]

    def test_the_omen_never_holds_the_removal_to_an_unrevealed_modifier(self):
        # alone there or beside a throwaway, every route is the one planned
        # with the omens blocked
        for prefixes in (["?"], ["a", "?"]):
            c = self.ring(prefixes, self.REGEN)
            blocked = with_changes(c, blocked=frozenset({SIN_CRY, DEX_CRY}))
            planned = 0
            for bp_id in self.ON_A_RARE:
                with self.subTest(blueprint=bp_id, prefixes=prefixes):
                    got = self.record(bp_id, c)
                    self.assertEqual(got, self.record(bp_id, blocked))
                    self.assertNotIn(SIN_CRY, json.dumps(got))
                    planned += "rejected" not in got
            self.assertEqual(planned, 3)  # close-a-side needs a closable side
        # control: with a throwaway in its place the omen is taken at once
        for bp_id in self.SWAPS_AT_ONCE:
            with self.subTest(control=bp_id):
                got = self.record(bp_id, self.ring(["a"], self.REGEN))["steps"][0]
                self.assertEqual((got["currency"], got["omens"], got["certain"], got["placed"]),
                                 (HYSTERIA, [SIN_CRY], True, "certain"))

    def test_no_swap_has_only_an_unrevealed_modifier_to_take(self):
        # an alloy target beside a pending prefix desecration: the bone would
        # only feed the alloy, with the omen or, beside a fractured
        # modifier, without
        for prefixes in ([], ["?"]):
            for fire in ("t2", "t2*"):
                c = self.ring(prefixes, self.ALLOY, fire)
                for bp_id in self.ON_A_RARE:
                    with self.subTest(blueprint=bp_id, prefixes=prefixes, fire=fire):
                        self.assertEqual(self.sure_swaps(bp_id, c), [])
                # the one way this route had was the swap that ate the bone
                with self.subTest(rejected=prefixes, fire=fire):
                    self.assertIn("rejected", self.record("essence-desecrate-double-slam", c))
        # the reasons, with and without the omen
        _, why = self.swap(self.ring(["?"], self.ALLOY, "t2*"))
        self.assertIn("only an unrevealed modifier to take", why)
        # the same for an ordinary target the unrevealed one does not wait for
        got = self.record("rare-clean-then-slam", self.ring(["?"], self.REGEN, "t2*"))
        self.assertNotEqual(got["steps"][0]["currency"], HYSTERIA)
        # control: with a throwaway in its place the swap is taken at once
        for bp_id in self.SWAPS_AT_ONCE:
            with self.subTest(control=bp_id):
                got = self.record(bp_id, self.ring(["a"], self.ALLOY, "t2*"))["steps"][0]
                self.assertEqual((got["currency"], got["certain"], got["placed"]), (SWIFT, True, "certain"))

    def test_the_safe_side_leaves_the_other_sides_unrevealed_modifier(self):
        # the engine's third test reads this through `fractured-essence-swap`,
        # which the model does not have: here it is the side rule itself
        st = sm.State.from_case(self.ring(["a", "?"], self.REGEN))
        self.assertEqual(sm.swap_safe_side(st), "suffix")
        # the plain swap still fits there, as without the omen
        _, choice = self.swap(self.ring(["a", "?"], self.REGEN))
        self.assertEqual(choice.omens, [])
        # the target's own side keeps its name, and the omen does not fit
        own = self.ring(["a"], self.REGEN)
        own.item.suffix[0] = sm.Mod("unrevealed", "junk", desecrated=True, unrevealed=True, waits_for="t2")
        own.item.prefix[0].role = "target"
        st, choice = self.swap(own)
        self.assertEqual((sm.swap_safe_side(st), choice.omens), ("suffix", []))
        # control: with the throwaway alone there, the omen's side is that one
        st, choice = self.swap(self.ring(["a"], self.REGEN))
        self.assertEqual((sm.swap_safe_side(st), choice.omens), ("prefix", [SIN_CRY]))

    def test_a_pasted_unrevealed_modifier_waits_for_the_desecrations_target(self):
        # the engine's `mark_waiting`: tied with the bindings, to the target
        # a desecration step is bound to when it belongs on that side
        def tied(c, bp_id):
            st = sm.State.from_case(c)
            sm.ensure_bindings(st, self.BLUEPRINTS[bp_id])
            return [m.waits_for for m in st.item.mods() if m.unrevealed]
        c = self.ring(["a", "?"], self.REGEN)
        for bp_id in self.ON_A_RARE:
            with self.subTest(blueprint=bp_id):
                binds = {s.bind for s in self.BLUEPRINTS[bp_id].steps if s.goal == "desecrate"}
                self.assertEqual(tied(c, bp_id), ["p1" if "hardest" in binds else None])
        # controls: the hardest target belongs on the other side; it is no
        # longer missing
        bp_id = "essence-desecrate-double-slam"
        self.assertEqual(tied(with_changes(c, hardest="s1"), bp_id), [None])
        c.item.prefix[0] = sm.Mod("p1", "target", family="fam-p1")
        self.assertEqual(tied(c, bp_id), [None])
        # `last-remaining` ties it once its target is the only one missing
        c.item.prefix[0] = sm.Mod("a", "junk")
        last = with_changes(c, targets=(self.MANA, self.FIRE))
        self.assertEqual(tied(last, "rare-clean-then-slam"), ["p1"])

    def test_no_swap_before_the_reveal_of_its_own_target(self):
        # the ring of the engine's `a_swap_waits_for_the_reveal_of_its_own_target`:
        # off the chaos reroll the route reveals first, though the plain
        # swap's removal has only a throwaway and the unrevealed one to take
        def first(suffix):
            c = self.ring(["a"], self.REGEN, "t2*")
            c.item.suffix.extend(suffix)
            c = with_changes(c, targets=(self.FIRE, self.REGEN), hardest="s1")
            return self.record("rare-clean-then-slam", c)["steps"][0]
        hidden = sm.Mod("unrevealed", "junk", desecrated=True, unrevealed=True)
        self.assertNotEqual(first([hidden])["currency"], HYSTERIA)
        # control: with nothing unrevealed the swap goes at once
        self.assertEqual(first([])["currency"], HYSTERIA)


class EssenceOnlyTargets(unittest.TestCase):
    BLUEPRINTS = CrystallisedSwap.BLUEPRINTS
    ON_A_RARE = [b for b in V2 if b != "magic-augment-essence"]
    REGEN = CrystallisedSwap.REGEN
    ALLOY = sm.Target("e1", "suffix", "essence", None, family="fam-e1", swap=SWIFT, swap_kind="alloy")
    COLD = sm.Target("e1", "prefix", "essence", None, family="fam-e1", swap=ICE, swap_kind="perfect-essence")

    def ring(self, prefixes, suffixes, targets, **changes):
        c = CrystallisedSwap.ring(self, prefixes, suffixes, (), **changes)
        return with_changes(c, targets=c.targets[:-1] + tuple(targets))

    def places(self, route):
        """The kind of step that placed each target, over every outcome."""
        out = {}
        for step in route.walk():
            for a in {m.alias for m in step.after.item.mods() if m.is_target} - {
                    m.alias for m in step.before.item.mods() if m.is_target}:
                out.setdefault(a, set()).add(step.choice.kind)
        return out

    # --- baselines ---

    def test_ordinary_targets_plan_as_before_baseline(self):
        # with no such target the first missing one is aimed at, in target
        # order, and an essence binding claims it
        second = dataclasses.replace(self.REGEN, alias="s2", family="fam-s2", swap="essence-of-delirium")
        st = sm.State.from_case(self.ring(["p1", "a"], ["b"], (self.REGEN, second)))
        self.assertEqual(sm.swap_target(st).alias, "s1")
        st = sm.State.from_case(self.ring(["p1", "a"], ["b"], (second, self.REGEN)))
        self.assertEqual(sm.swap_target(st).alias, "s2")
        magic = case("magic-two-good")
        st = sm.State.from_case(magic)
        sm.ensure_bindings(st, sm.BLUEPRINTS["magic-augment-essence"])
        self.assertIn("essence", st.bindings)

    # --- targets ---

    def test_a_general_route_places_it(self):
        for name, target, item in (("alloy", self.ALLOY, (["p1", "a"], ["b"])),
                                   ("perfect essence", self.COLD, (["b"], ["t2", "a"]))):
            for bp_id in self.ON_A_RARE + [REROLL]:
                with self.subTest(blueprint=bp_id, target=name):
                    route = sm.plan(self.BLUEPRINTS[bp_id], self.ring(*item, (target,)))
                    self.assertIsNone(route.kind)
                    self.assertEqual(self.places(route)["e1"], {"swap"})
        # `magic-augment-essence` reaches it once the item is rare
        c = self.ring(["p1"], [], (self.ALLOY,))
        c.item.rarity = "magic"
        base = dataclasses.replace(self.REGEN, alias="s2", family="fam-s2", swap=None, swap_kind=None)
        c.targets = (c.targets[0], base, self.ALLOY)
        route = sm.plan(self.BLUEPRINTS["magic-augment-essence"], c)
        self.assertNotIn("e1", {a for a, by in self.places(route).items() if by != {"swap"}})

    def test_the_omen_where_only_it_is_safe(self):
        for bp_id in self.ON_A_RARE + [REROLL]:
            with self.subTest(blueprint=bp_id):
                got = sm.plan(self.BLUEPRINTS[bp_id], self.ring(["p1", "a"], ["b"], (self.ALLOY,))).record()["steps"][0]
                self.assertEqual((got["side"], got["currency"], got["omens"], got["certain"], got["placed"]),
                                 ("suffix", SWIFT, [DEX_CRY], True, "certain"))
        # control: safe without it
        got = sm.plan(self.BLUEPRINTS["close-a-side"], self.ring(["p1"], ["a", "b", "c"], (self.ALLOY,)))
        self.assertEqual((got.steps[0].record["currency"], got.steps[0].record["omens"]), (SWIFT, []))

    def test_the_crafted_place_is_kept_for_it(self):
        c = self.ring(["p1", "a"], ["b"], (self.REGEN, self.ALLOY))
        self.assertEqual(sm.swap_target(sm.State.from_case(c)).alias, "e1")
        for bp_id in self.ON_A_RARE + [REROLL]:
            with self.subTest(blueprint=bp_id):
                route = sm.plan(self.BLUEPRINTS[bp_id], c)
                self.assertIsNone(route.kind)
                places = self.places(route)
                self.assertEqual(places["e1"], {"swap"})
                self.assertNotIn("swap", places["s1"])
        # with its currency blocked nothing can place it, and the ordinary
        # target takes the swap as it did
        blocked = with_changes(c, blocked=frozenset({SWIFT}))
        self.assertEqual(sm.swap_target(sm.State.from_case(blocked)).alias, "s1")

    def test_no_essence_binding_claims_an_ordinary_target_meanwhile(self):
        magic = case("magic-two-good")
        essence = next(t for t in magic.targets if t.essence)
        bp = sm.BLUEPRINTS["magic-augment-essence"]
        c = with_changes(magic, targets=magic.targets + (self.ALLOY,))
        st = sm.State.from_case(c)
        sm.ensure_bindings(st, bp)
        self.assertNotIn("essence", st.bindings)
        # one made while it was on the item is dropped once it is lost
        st.bindings["essence"] = essence.alias
        sm.ensure_bindings(st, bp)
        self.assertNotIn("essence", st.bindings)
        # controls: its currency blocked, and it on the item
        st = sm.State.from_case(with_changes(c, blocked=c.blocked | {SWIFT}))
        sm.ensure_bindings(st, bp)
        self.assertEqual(st.bindings["essence"], essence.alias)
        st = sm.State.from_case(c)
        st.item.suffix.append(sm.Mod("e1", "target", crafted=True))
        sm.ensure_bindings(st, bp)
        self.assertEqual(st.bindings["essence"], essence.alias)

    def test_no_other_step_places_it(self):
        st = sm.State.from_case(self.ring(["p1"], ["a"], (self.ALLOY,)))
        for bp_id, bp in self.BLUEPRINTS.items():
            sm.ensure_bindings(st, bp)
            self.assertNotIn("e1", {v for k, v in st.bindings.items()}, bp_id)
            for step in bp.steps:
                if step.goal in ("add-wanted", "convert") and not sm.is_swap_step(step):
                    self.assertEqual(sm.placeable(st, step), [], (bp_id, step.id))
        self.assertEqual(sm.chaos_placeable(st), [])
        self.assertEqual(sm.chaos_add_placeable(st), [])
        # `hardest` names the ordinary target beside it
        both = sm.State.from_case(self.ring(["p1"], ["a"], (self.ALLOY, self.REGEN)))
        self.assertEqual(sm.hardest_target(both).alias, "s1")

    def test_with_no_certain_state_only_the_chaos_reroll_places_it(self):
        # a target that can go on both sides, and its own currency's the only
        # way on: no route that adds finishes it
        c = self.ring(["p1", "a"], ["t2", "b"], (self.ALLOY,))
        for bp_id in self.ON_A_RARE:
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(self.BLUEPRINTS[bp_id], c).kind, "route-cannot-finish")
        spot = sm.swap_spot(sm.State.from_case(c), sm.REROLL_BLUEPRINTS[REROLL])
        self.assertIsNotNone(spot)

    def test_malformed_targets_are_refused(self):
        raw = {"id": "x", "class": "Rings", "rarity": "rare", "prefixes": [], "suffixes": [], "blocked": [],
               "hardest": None, "expect": {}}
        good = {"alias": "e1", "side": "suffix", "pool": "essence", "swap": SWIFT, "swap_kind": "alloy"}
        self.assertEqual(sm.case_from_dict(dict(raw, targets=[good])).targets[0].pool, "essence")
        for bad in ({k: v for k, v in good.items() if not k.startswith("swap")}, dict(good, essence=ESSENCE),
                    dict(good, lord="amanamu"), dict(good, resistance="fire"), dict(good, forge_pool=["plain"])):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                sm.case_from_dict(dict(raw, targets=[bad]))
        with self.assertRaises(ValueError):
            sm.case_from_dict(dict(raw, targets=[good, dict(good, alias="e2")]))
        with self.assertRaises(ValueError):
            sm.case_from_dict(dict(raw, targets=[good], hardest="e1"))


# --- the whittle with an Erasure omen (spec § "Removals") ----------------------

def plain_whittle_only(bp):
    """The blueprint with its whittle as it was before the Erasure omens."""
    old = copy.deepcopy(bp)
    old.steps = [dataclasses.replace(s, actions=tuple(
        a for a in s.actions if not (a.currency == "chaos-orb" and "side-omen" in a.omens))) for s in old.steps]
    return old


class WhittleErasure(unittest.TestCase):
    BLUEPRINTS = {b: bp for b, bp in CrystallisedSwap.BLUEPRINTS.items()
                  if any(a.omens == (WHITTLING, "side-omen") for s in bp.steps for a in s.actions)}
    CLEAN = "rare-clean-then-slam"

    def ring(self, prefixes, suffixes, **changes):
        """A rare ring with a prefix target `p9` missing: `name:level`, `p…`
        and `t…` targets, `*` fractured, `#` a Forgemark, `?` unrevealed."""
        def mod(text):
            name, _, level = text.partition(":")
            alias = name.strip("*#?")
            role = "target" if alias[0] in "pt" else "junk"
            if "#" in name:
                return sm.Mod(alias, role, mark="forgemark")
            if "?" in name:
                return sm.Mod(alias, role, unrevealed=True, desecrated=True)
            return sm.Mod(alias, role, level=int(level), fractured="*" in name)
        item = sm.Item("rare", [mod(p) for p in prefixes], [mod(s) for s in suffixes])
        held = [sm.Target(m.alias, side, "base", None) for side in sm.SIDES for m in item.side(side) if m.is_target]
        base = {"item": item, "targets": tuple(held) + (sm.Target("p9", "prefix", "base", None),),
                "blocked": frozenset(), "hardest": "p9"}
        return with_changes(case("rare-whittle-certain"), **{**base, **changes})

    def remove(self, c, bp_id=CLEAN):
        """What the blueprint's `remove` step takes on the item as it stands."""
        bp = self.BLUEPRINTS[bp_id]
        st = sm.State.from_case(c)
        sm.ensure_bindings(st, bp)
        return st, sm.evaluate(st, next(s for s in bp.steps if s.id == "remove"), sm.accounting(st), bp)

    def omens(self, c, bp_id=CLEAN):
        choice = self.remove(c, bp_id)[1]
        return choice.action.currency, choice.omens

    # --- baselines ---

    def test_the_six_whittling_blueprints_carry_it(self):
        self.assertEqual(sorted(self.BLUEPRINTS), sorted([
            "chaos-reroll", "chaos-reroll-fracture-first", "close-a-side", "essence-desecrate-double-slam",
            "magic-augment-essence", "rare-clean-then-slam"]))
        for bp_id, bp in self.BLUEPRINTS.items():
            step = next(s for s in bp.steps if s.id == "remove")
            self.assertEqual([(a.currency, a.omens) for a in step.actions[:2]],
                             [("chaos-orb", (WHITTLING,)), ("chaos-orb", (WHITTLING, "side-omen"))], bp_id)
            for fact in ("whittling-with-erasure", "whittling-skips-fractured"):
                self.assertIn(fact, bp.relies_on, bp_id)

    def test_the_plain_whittle_is_unchanged_baseline(self):
        c = self.ring(["p1:60", "a:5", "b:50"], ["t1:40"])
        for bp_id, bp in self.BLUEPRINTS.items():
            with self.subTest(blueprint=bp_id):
                self.assertEqual(self.omens(c, bp_id), ("chaos-orb", [WHITTLING]))
                self.assertEqual(sm.plan(bp, c).record(), sm.plan(plain_whittle_only(bp), c).record())

    def test_the_blocked_omen_plans_as_before_baseline(self):
        for item in ((["p1:60", "a:20", "b:50"], ["t1:5"]), (["p1:60", "a:20", "b:50"], ["c:5"])):
            c = self.ring(*item, blocked=frozenset({SIN_ERA}))
            self.assertEqual(self.omens(c)[0], ANNUL)
            for bp_id, bp in self.BLUEPRINTS.items():
                with self.subTest(blueprint=bp_id, item=item):
                    self.assertEqual(sm.plan(bp, c).record(), sm.plan(plain_whittle_only(bp), c).record())

    # --- targets ---

    def test_it_is_taken_where_only_it_is_certain(self):
        # below the prefixes' lowest level the other side holds a target, a
        # throwaway, a tie, or one of no known level
        for suffixes in (["t1:5"], ["c:5"], ["c:20"], ["u?"]):
            c = self.ring(["p1:60", "a:20", "b:50"], suffixes)
            with self.subTest(suffixes=suffixes):
                st, choice = self.remove(c)
                self.assertEqual((choice.side, choice.action.currency, choice.omens),
                                 ("prefix", "chaos-orb", [WHITTLING, SIN_ERA]))
                self.assertTrue(sm.removal_certain(st, choice))
                self.assertEqual(sm.removal_takes(st, choice)[1].alias, "a")
                after = sm.apply_hit(st, choice)
                self.assertEqual([m.alias for m in after.item.prefix], ["p1", "b"])
                self.assertEqual(after.item.suffix, st.item.suffix)
        # the suffixes' own, with the Dextral omen
        c = self.ring(["p1:5"], ["t1:60", "a:20", "b:50"])
        c = with_changes(c, targets=c.targets[:-1] + (sm.Target("s9", "suffix", "base", None),), hardest="s9")
        self.assertEqual(self.omens(c), ("chaos-orb", [WHITTLING, DEX_ERA]))

    def test_a_route_takes_it(self):
        step = sm.plan(self.BLUEPRINTS[self.CLEAN], self.ring(["p1:60", "a:20", "b:50"], ["t1:5"])).steps[0]
        self.assertEqual((step.record["side"], step.record["omens"], step.record["certain"]),
                         ("prefix", [WHITTLING, SIN_ERA], True))
        self.assertEqual(sm.omen_problems(step), [])
        wrong = copy.deepcopy(step)
        wrong.record["omens"] = [WHITTLING, DEX_ERA]
        self.assertTrue(sm.omen_problems(wrong))

    def test_a_tie_on_the_side_is_not_certain(self):
        c = self.ring(["p1:60", "a:20", "b:20"], ["t1:5"])
        self.assertEqual(self.omens(c)[0], ANNUL)
        # nor where a target or an unknown level is the side's lowest
        for prefixes in (["p1:10", "a:20", "b:20"], ["p1:20", "a:20", "b:50"]):
            with self.subTest(prefixes=prefixes):
                self.assertEqual(self.omens(self.ring(prefixes, ["t1:5"]))[0], ANNUL)
        # an unrevealed one's level is unknown; a second missing target keeps
        # it from waiting for `p9`, which would leave nothing to remove
        c = self.ring(["p1:60", "a:20", "u?"], ["t1:5"])
        two = with_changes(c, targets=c.targets + (sm.Target("t9", "suffix", "base", None),))
        self.assertEqual(self.omens(two)[0], ANNUL)
        self.assertIsInstance(self.remove(c)[1], str)

    def test_the_whittle_passes_over_a_fractured_lowest(self):
        for prefixes, suffixes, omens in (
            (["f*:5", "p1:60", "a:20"], ["c:40"], [WHITTLING]),
            (["p1:60", "a:20", "b:50"], ["f*:5"], [WHITTLING]),
            (["p1:60", "a:20", "b:50"], ["f*:20"], [WHITTLING]),
            (["f*:5", "p1:60", "a:20"], ["c:10"], [WHITTLING, SIN_ERA]),
        ):
            with self.subTest(item=(prefixes, suffixes)):
                st, choice = self.remove(self.ring(prefixes, suffixes))
                self.assertEqual((choice.action.currency, choice.omens), ("chaos-orb", omens))
                self.assertEqual(sm.removal_takes(st, choice)[1].alias, "a")

    def test_never_beside_a_mark(self):
        for prefixes, suffixes in ((["p1:60", "a:20", "b:50"], ["m#"]), (["p1:60", "a:20", "m#"], ["c:50"])):
            with self.subTest(item=(prefixes, suffixes)):
                c = self.ring(prefixes, suffixes)
                self.assertEqual(self.omens(c)[0], ANNUL)
                self.assertIsNone(sm.whittle_certain(sm.State.from_case(c), "prefix", "prefix"))

    def test_an_annulment_that_costs_no_target_comes_first(self):
        # the plain whittle's own condition: no target could be taken
        c = self.ring(["a:20", "b:50", "d:60"], ["t1:5"])
        self.assertEqual(self.omens(c), (ANNUL, [SIN_ANN]))
        self.assertIsNotNone(sm.whittle_certain(sm.State.from_case(c), "prefix", "prefix"))


# --- a flux in state order (spec § "A flux in state order") ------------------

BLAZING, CHILLING, CRACKLING, VOID = "blazing-flux", "chilling-flux", "crackling-flux", "void-flux"


def flux_ring(suffixes, targets):
    """A rare ring, its one prefix a target, with these suffixes as
    (alias, role, resistance, fractured), and these targets as (alias,
    resistance) after the prefix one."""
    def mod(alias, role, res=None, fractured=False, level=40):
        return {"alias": alias, "role": role, "fractured": fractured, "desecrated": False,
                "unrevealed": False, "level": level, "resistance": res}
    return sm.case_from_dict({
        "id": "flux-ring", "class": "Rings", "rarity": "rare",
        "prefixes": [mod("p1", "target", level=60)],
        "suffixes": [mod(a, r, res, f, 30 + i) for i, (a, r, res, f) in enumerate(suffixes)],
        "targets": [{"alias": "p1", "side": "prefix", "pool": "base", "essence": None}]
                   + [{"alias": a, "side": "suffix", "pool": "base", "essence": None, "resistance": res}
                      for a, res in targets],
        "blocked": [], "hardest": None, "expect": {}})


CATALYSING = "omen-of-catalysing-exaltation"
SIN_EX = "omen-of-sinistral-exaltation"
# The item levels the simulator's catalysts were counted at.
COUNTED_CATALYSTS = {1: 1.0, 20: 2.0, 40: 3.0, 60: 7.0, 75: 10.0, 82: 16.8, 100: 16.9}


def without_catalysing(bp):
    """The blueprint as it was before the Catalysing slams."""
    old = copy.deepcopy(bp)
    old.steps = [dataclasses.replace(s, actions=tuple(a for a in s.actions if CATALYSING not in a.omens))
                 for s in old.steps]
    return old


class CatalysingSlam(unittest.TestCase):
    BLUEPRINTS = {**{b: sm.BLUEPRINTS[b] for b in V2}, **sm.REROLL_BLUEPRINTS}
    CLEAN = "rare-clean-then-slam"
    # rare-suffixes-full: the prefix p2 alone is missing, and nothing desecrates
    MISSING = "p2"

    def ring(self, grade=None, catalyst="flesh-catalyst", item="rare-suffixes-full", **changes):
        c = case(item)
        targets = tuple(dataclasses.replace(t, catalyst=catalyst) if t.alias == self.MISSING else t
                        for t in c.targets)
        return with_changes(c, **{"targets": targets, "catalysing": grade, "item_level": 76, **changes})

    def slam(self, c, bp_id=CLEAN):
        return sm.plan(self.BLUEPRINTS[bp_id], c).record()["steps"][-1]

    # --- baselines ---

    def test_the_seven_slams_name_it_first(self):
        slams = {(bp_id, s.id): s for bp_id, bp in self.BLUEPRINTS.items() for s in bp.steps
                 if any(CATALYSING in a.omens for a in s.actions)}
        self.assertEqual(sorted(slams), sorted([(b, "side-slam") for b in self.BLUEPRINTS]
                                               + [("close-a-side", "slam-open-side")]))
        for (bp_id, step_id), step in slams.items():
            with self.subTest(blueprint=bp_id, step=step_id):
                omens = (CATALYSING, "side-omen") if step_id == "side-slam" else (CATALYSING,)
                self.assertEqual([(a.currency, a.omens) for a in step.actions[:3]],
                                 [(orb, omens) for orb in reversed(sm.EXALTS)])
                self.assertFalse(any(CATALYSING in a.omens for a in step.actions[3:]))
        for bp_id, bp in self.BLUEPRINTS.items():
            for fact in ("catalysing-favour", "catalysing-with-side-omen", "catalyst-quality-per-use"):
                self.assertIn(fact, bp.relies_on, bp_id)

    def test_the_switch_off_plans_as_before_baseline(self):
        for c in load_cases() + list(reroll_cases().values()):
            for bp_id, bp in self.BLUEPRINTS.items():
                with self.subTest(case=c.id, blueprint=bp_id):
                    self.assertEqual(sm.plan(bp, c).reroll_record(), sm.plan(without_catalysing(bp), c).reroll_record())

    def test_where_it_is_not_on_offer_it_plans_as_before_baseline(self):
        perfect = "perfect-exalted-orb"
        for why, c in {
            "no catalyst tag": self.ring(perfect, catalyst=None),
            "the omen blocked": self.ring(perfect, blocked=frozenset({CATALYSING})),
            "the catalyst blocked": self.ring(perfect, blocked=frozenset({"flesh-catalyst"})),
            "the grade blocked": self.ring(perfect, blocked=frozenset({perfect})),
            "a class without catalysts": self.ring(perfect, cls="Belts"),
            "a jewel": self.ring("exalted-orb", catalyst="refined-flesh-catalyst", cls="Jewels"),
        }.items():
            for bp_id, bp in self.BLUEPRINTS.items():
                with self.subTest(why=why, blueprint=bp_id):
                    self.assertEqual(sm.plan(bp, c).record(), sm.plan(without_catalysing(bp), c).record())

    # --- targets ---

    def test_the_switch_names_the_orb(self):
        for grade in sm.EXALTS:
            with self.subTest(grade=grade):
                got = self.slam(self.ring(grade))
                # the suffixes are full, so no side omen either way
                self.assertEqual((got["currency"], got["omens"]), (grade, [CATALYSING]))
                self.assertEqual((got["catalyst"], got["catalysts"]), ("flesh-catalyst", 16.8))
        # with a free slot on the other side the side omen comes after it
        c = self.ring("exalted-orb", catalyst=None, item="rare-2p1s-necromancy-blocked")
        c.targets = tuple(dataclasses.replace(t, catalyst="reaver-catalyst") if t.alias == "p3" else t
                          for t in c.targets)
        self.assertEqual(self.slam(c)["omens"], [CATALYSING, SIN_EX])

    def test_it_is_one_add_and_never_with_greater(self):
        # rare-prefixes-full: two suffixes missing, which the plain orb takes
        # at once with Omen of Greater Exaltation
        c = case("rare-prefixes-full")
        self.assertEqual(self.slam(c)["omens"], ["omen-of-greater-exaltation"])
        c.catalysing, c.item_level = "greater-exalted-orb", 76
        c.targets = tuple(dataclasses.replace(t, catalyst={"s2": "tuls-catalyst", "s3": "eshs-catalyst"}.get(t.alias))
                          for t in c.targets)
        got = sm.plan(self.BLUEPRINTS[self.CLEAN], c).record()
        self.assertTrue(got["complete"])
        # one modifier, so the last target is left for the desecration
        self.assertEqual([(s["goal"], s["currency"], s["omens"], s.get("catalyst")) for s in got["steps"]],
                         [("add-wanted", "greater-exalted-orb", [CATALYSING], "tuls-catalyst"),
                          ("desecrate", "desecrate", ["omen-of-dextral-necromancy"], None),
                          ("reveal", "reveal", ["omen-of-abyssal-echoes"], None)])

    def test_a_blocked_catalyst_leaves_the_next_target_s(self):
        c = case("rare-prefixes-full")
        c.catalysing, c.item_level = "exalted-orb", 76
        c.targets = tuple(dataclasses.replace(t, catalyst={"s2": "tuls-catalyst", "s3": "eshs-catalyst"}.get(t.alias))
                          for t in c.targets)
        c.blocked = frozenset({"tuls-catalyst"})
        first = sm.plan(self.BLUEPRINTS[self.CLEAN], c).record()["steps"][0]
        self.assertEqual(first["catalyst"], "eshs-catalyst")

    def test_the_catalyst_count_follows_the_item_level(self):
        for level, count in COUNTED_CATALYSTS.items():
            self.assertEqual(sm.catalyst_count(level), (count, level))
        # between two counted levels the higher one's, above the last the last's
        for level, want in {2: (2.0, 20), 70: (10.0, 75), 76: (16.8, 82), 80: (16.8, 82), 83: (16.9, 100),
                            101: (16.9, 100)}.items():
            with self.subTest(level=level):
                self.assertEqual(sm.catalyst_count(level), want)
        # it never falls as the level rises, so the higher count never
        # understates
        counts = [sm.catalyst_count(level)[0] for level in range(1, 101)]
        self.assertEqual(counts, sorted(counts))
        # the spec's table is the same one
        text = SPEC.read_text(encoding="utf-8").replace("\r\n", "\n")
        section = text.split("\n### Catalysing Exaltation in state order\n", 1)[1].split("\n### ", 1)[0]
        rows = [[c.strip() for c in line.strip().strip("|").split("|")] for line in section.splitlines()
                if line.strip().startswith("| Item level counted") or line.strip().startswith("| Catalysts, on average")]
        self.assertEqual(dict(zip(map(int, rows[0][1:]), map(float, rows[1][1:]))), COUNTED_CATALYSTS)

    def test_the_cheaper_plan_is_chosen(self):
        plain, greater, perfect = sm.EXALTS
        for off, grades, want in (
            (100.0, {plain: 90.0, greater: 80.0, perfect: 85.0}, greater),
            (100.0, {plain: 120.0, greater: 130.0, perfect: 140.0}, None),
            # left out: not fully priced, or no such slam in the plan
            (100.0, {plain: None, greater: None, perfect: 85.0}, perfect),
            (100.0, {plain: None, greater: None, perfect: None}, None),
            # the plan without one not fully priced
            (None, {plain: 1.0, greater: 1.0, perfect: 1.0}, None),
            # a tie goes to off, then to the lower grade
            (100.0, {plain: 100.0, greater: 100.0, perfect: 100.0}, None),
            (100.0, {plain: 90.0, greater: 90.0, perfect: 90.0}, plain),
            (100.0, {plain: 100.0 - 1e-10, greater: 100.0, perfect: 100.0}, None),
        ):
            with self.subTest(off=off, grades=grades):
                self.assertEqual(sm.cheapest_catalysing(off, grades), want)

    def test_the_recorded_cases_match_the_model(self):
        data = sm.load_catalysing()
        self.assertEqual(data["spec"], "docs/models/crafting-slots-spec.md")
        self.assertEqual(sm.catalysing_problems(), [])
        grades = {c.get("catalysing") for c in data["cases"]}
        self.assertEqual(grades, {None, *sm.EXALTS})
        # control: a changed expectation is reported
        import tempfile
        mutated = copy.deepcopy(data)
        mutated["cases"][0]["expect"][self.CLEAN]["steps"][-1]["catalyst"] = "neural-catalyst"
        mutated["counts"][0]["count"] += 1
        mutated["choices"][0]["expect"] = "chaos-orb"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "bad.json"
            path.write_text(json.dumps(mutated), encoding="utf-8")
            self.assertEqual(len(sm.catalysing_problems(path)), 3)

    def test_a_target_names_only_a_known_catalyst(self):
        raw = json.loads(CASES.read_text(encoding="utf-8"))["cases"][0]
        for key, value in (("catalyst", "vaal-orb"), ("catalysing", "chaos-orb")):
            bad = copy.deepcopy(raw)
            (bad["targets"][0] if key == "catalyst" else bad)[key] = value
            with self.subTest(key=key), self.assertRaises(ValueError):
                sm.case_from_dict(bad)


class StateFlux(unittest.TestCase):
    def test_state_flux_converts_the_one_matching_resistance(self):
        # flux-state-certain: one lightning resistance, no target; the fire
        # target missing. Blazing Flux fits, certain, aims at the fire
        # target, and its hit turns the lightning one into it in place
        c = case("flux-state-certain")
        for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam"):
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).record(), c.expect[bp_id])
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        st = sm.State.from_case(c)
        sm.ensure_bindings(st, bp)
        choice, _ = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual((choice.step.id, choice.action.currency, choice.side), ("flux", BLAZING, None))
        self.assertTrue(sm.flux_certain(st, BLAZING))
        after = sm.apply_hit(st, choice)
        self.assertEqual([(m.alias, m.role, m.resistance) for m in after.item.suffix], [("s1", "target", "fire")])
        self.assertEqual(len(after.item.mods()), len(st.item.mods()), "a convert changes no slot count")
        self.assertFalse(sm.missing(after))
        # each flux in turn: the target's type decides the flux taken, its
        # sources what it may turn (Chilling and Crackling included)
        for target, have, want in (("cold", "fire", CHILLING), ("lightning", "cold", CRACKLING),
                                   ("chaos", "fire", VOID), ("fire", "cold", BLAZING)):
            ring = flux_ring([("junk-s1", "junk", have, False)], [("s1", target)])
            record = sm.plan(bp, ring).record()
            with self.subTest(target=target):
                self.assertEqual(record["steps"], [{"goal": "convert", "side": None, "currency": want,
                                                    "omens": [], "certain": True}])
        # two matches, one a target: one in two, not certain, and the miss
        # would turn the target (`target-lost`)
        two = flux_ring([("s2", "target", "cold", False), ("junk-s1", "junk", "lightning", False)],
                        [("s1", "fire"), ("s2", "cold")])
        first = sm.plan(sm.REROLL_BLUEPRINTS["chaos-reroll"], two).reroll_record()["steps"][0]
        self.assertEqual((first["currency"], first["certain"], first["miss"]), (BLAZING, False, "target-lost"))
        # a fractured match beside the one it alters: it fits, odds unknown,
        # so not certain; the hit leaves the fractured one alone
        fractured = flux_ring([("junk-s1", "junk", "cold", True), ("junk-s2", "junk", "lightning", False)],
                              [("s1", "fire")])
        st = sm.State.from_case(fractured)
        sm.ensure_bindings(st, bp)
        choice, _ = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual(choice.action.currency, BLAZING)
        self.assertFalse(sm.flux_certain(st, BLAZING))
        after = sm.apply_hit(st, choice)
        self.assertEqual([(m.alias, m.fractured) for m in after.item.suffix], [("junk-s1", True), ("s1", False)])
        # control: the blueprint without the step desecrates the last target
        bare = copy.deepcopy(bp)
        bare.steps = [s for s in bare.steps if s.goal != "convert"]
        self.assertEqual([s["goal"] for s in sm.plan(bare, c).record()["steps"]], ["desecrate", "reveal"])

    def test_state_flux_refused_beside_its_own_type(self):
        # a fire resistance below the floor is on the ring (a non-target), so
        # Blazing Flux cannot make the fire target: no alternative fits,
        # and the route desecrates for it instead
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        ring = flux_ring([("junk-s1", "junk", "fire", False), ("junk-s2", "junk", "cold", False)],
                         [("s1", "fire")])
        st = sm.State.from_case(ring)
        sm.ensure_bindings(st, bp)
        got = sm.evaluate(st, sm.FLUX_STEP, sm.accounting(st))
        self.assertIsInstance(got, str)
        self.assertIn("cannot make a second", got)
        record = sm.plan(bp, ring).record()
        self.assertNotIn("convert", [s["goal"] for s in record["steps"]])
        # a flux that could only turn a target does not fit either
        only_target = flux_ring([("s2", "target", "cold", False)], [("s1", "fire"), ("s2", "cold")])
        self.assertNotIn("convert", [s["goal"] for s in sm.plan(bp, only_target).record()["steps"]])
        # nor one whose only match is fractured
        fractured = flux_ring([("junk-s1", "junk", "cold", True)], [("s1", "fire")])
        self.assertNotIn("convert", [s["goal"] for s in sm.plan(bp, fractured).record()["steps"]])
        # nor a target that is no plain resistance: the goal is not open
        plain = flux_ring([("junk-s1", "junk", "cold", False)], [("s1", None)])
        st = sm.State.from_case(plain)
        self.assertFalse(sm.goal_open(st, sm.FLUX_STEP, sm.accounting(st)))
        # control: without the fire one the flux is taken
        control = flux_ring([("junk-s2", "junk", "cold", False)], [("s1", "fire")])
        self.assertEqual(sm.plan(bp, control).record()["steps"][0]["currency"], BLAZING)

    def test_certain_flux_goes_before_a_certain_removal(self):
        # flux-state-before-removal: the suffixes are full of non-targets,
        # so `remove` is a certain removal; the certain flux is the first
        # candidate and is not passed over for it
        c = case("flux-state-before-removal")
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        st, listed = candidates(c, "rare-clean-then-slam")
        cands = dict(listed)
        self.assertEqual([i for i, _ in listed][:2], ["flux", "remove"])
        self.assertTrue(sm.certain_removal(st, cands["remove"]))
        self.assertTrue(sm.certain_convert(st, cands["flux"]))
        for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam"):
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).record(), c.expect[bp_id])
        # the hit turns the first match in the item's order, the cold one
        choice, _ = sm.next_step(st, bp, sm.accounting(st))
        after = sm.apply_hit(st, choice)
        self.assertEqual([m.alias for m in after.item.suffix], ["s1", "junk-s2", "junk-s3"])
        # control: an uncertain flux (one match a target) keeps its file
        # place, and the certain removal moves ahead of it
        uncertain = copy.deepcopy(c)
        uncertain.targets = c.targets + (sm.Target("s2", "suffix", "base", None, resistance="cold"),)
        uncertain.item.suffix[0].role = "target"
        uncertain.item.suffix[0].alias = "s2"
        first = sm.plan(bp, uncertain).record()["steps"][0]
        self.assertEqual(first["goal"], "remove-unwanted")
        # control: the rule moved it; without it the removal went first
        old = copy.deepcopy(bp)
        saved = sm.certain_convert
        try:
            sm.certain_convert = lambda state, choice: False
            self.assertEqual(sm.plan(old, c).record()["steps"][0]["goal"], "remove-unwanted")
        finally:
            sm.certain_convert = saved

    def test_v2_and_reroll_blueprints_carry_the_flux_step(self):
        # one `convert` step, the four fluxes in order, listed before
        # `remove` (`remove-down`), in the model and the shipped files
        fluxes = [BLAZING, CHILLING, CRACKLING, VOID]
        self.assertEqual(list(sm.FLUXES), fluxes)
        for bp_id, bp in list(sm.BLUEPRINTS.items()) + list(sm.REROLL_BLUEPRINTS.items()):
            with self.subTest(model=bp_id):
                ids = [s.id for s in bp.steps]
                self.assertEqual([s.id for s in bp.steps if s.goal == "convert"], ["flux"])
                removal = "remove-down" if "remove-down" in ids else "remove"
                self.assertLess(ids.index("flux"), ids.index(removal))
                self.assertEqual([a.currency for a in sm.FLUX_STEP.actions], fluxes)
                # the Void Flux's tier mapping (simulator) since 1.0.3
                self.assertIn("void-flux-cold-tiers", bp.relies_on)
        for name in V2 + ["body-armours-single-prefix", REROLL, FRACTURE_FIRST]:
            with self.subTest(shipped=name):
                shipped = tomllib.loads((BLUEPRINT_DIR / f"{name}.toml").read_text(encoding="utf-8"))
                self.assertIn("void-flux-cold-tiers", shipped["relies_on"])
                converts = [s for s in shipped["step"] if s["goal"] == "convert"]
                self.assertEqual(len(converts), 1)
                self.assertEqual([a["currency"] for a in converts[0]["action"]], fluxes)
                self.assertEqual(converts[0].get("bind"), "any-remaining")
                ids = [s["id"] for s in shipped["step"]]
                removal = "remove-down" if "remove-down" in ids else "remove"
                self.assertLess(ids.index(converts[0]["id"]), ids.index(removal))
        for name in ("weapons-physical-generic", "fractured-essence-swap"):
            with self.subTest(none=name):
                shipped = tomllib.loads((BLUEPRINT_DIR / f"{name}.toml").read_text(encoding="utf-8"))
                self.assertFalse([s for s in shipped["step"] if s["goal"] == "convert"])


# --- Regal, Alchemy and a plain Chaos Orb in state order (spec § "Regal,
# Alchemy and Chaos in state order") -----------------------------------------

REGALS = ["perfect-regal-orb", "greater-regal-orb", "regal-orb"]
CHAOS_ORBS = ["perfect-chaos-orb", "greater-chaos-orb", "chaos-orb"]
MAGIC_ROUTES = ["magic-augment-essence", "body-armours-single-prefix", "weapons-physical-generic"]


def shipped_steps(name):
    return tomllib.loads((BLUEPRINT_DIR / f"{name}.toml").read_text(encoding="utf-8"))


class StateCurrencies(unittest.TestCase):
    def test_state_regal_makes_a_magic_item_rare(self):
        # regal-magic-no-essence: a full magic ring, its missing prefix
        # target added by no essence; the Perfect Regal Orb makes it rare
        # with that target, its two targets kept
        c = case("regal-magic-no-essence")
        for bp_id in V2:
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).record(), c.expect[bp_id])
        bp = sm.BLUEPRINTS["magic-augment-essence"]
        st = sm.State.from_case(c)
        sm.ensure_bindings(st, bp)
        choice, reasons = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual((choice.step.id, choice.action.currency, choice.side), ("regal", REGALS[0], None))
        self.assertEqual(reasons["essence"], "cannot bind")
        after = sm.apply_hit(st, choice)
        self.assertEqual(after.item.rarity, "rare")
        self.assertEqual([m.alias for m in after.item.prefix], ["p1", "p2"])
        self.assertEqual([m.alias for m in after.item.suffix], ["s1"])
        # a miss leaves a non-target, as an add's does
        route = sm.plan(bp, c)
        self.assertEqual(sm.miss_kind(route.steps[0]), "filler")
        # it needs a magic item: on the rare it made it does not fit
        got = sm.fit(after, sm.REGAL_STEP, None, 0, sm.accounting(after))
        self.assertEqual(got, (None, "needs a magic item"))
        # control: an essence that adds the missing target is taken first
        with_essence = copy.deepcopy(c)
        with_essence.targets = c.targets[:2] + (sm.Target("p2", "prefix", "base", "lesser-essence-of-the-body"),)
        first = sm.plan(bp, with_essence).record()["steps"][0]
        self.assertEqual(first["currency"], "lesser-essence-of-the-body")
        # control: the blueprint without the step has no candidate
        bare = copy.deepcopy(bp)
        bare.steps = [s for s in bare.steps if s.id != "regal"]
        self.assertEqual(sm.plan(bare, c).kind, "route-cannot-finish")
        # the shipped magic routes list it right after `essence`, guarded to
        # a magic item, Perfect first, no omen
        self.assertEqual([a.currency for a in sm.REGAL_STEP.actions], REGALS)
        for name in MAGIC_ROUTES:
            with self.subTest(shipped=name):
                steps = shipped_steps(name)["step"]
                ids = [s["id"] for s in steps]
                regal = steps[ids.index("regal")]
                self.assertEqual(ids.index("regal"), ids.index("essence") + 1)
                self.assertEqual((regal["goal"], regal["guard"]), ("add-wanted", {"rarity": ["magic"]}))
                self.assertEqual([a["currency"] for a in regal["action"]], REGALS)
                self.assertFalse([a for a in regal["action"] if a.get("omens")])

    def test_state_alchemy_projects_two_and_two(self):
        # alchemy-normal-start: no transmutation fits, so the Orb of
        # Alchemy makes the ring rare with two fillers on each side
        # (`alchemy-two-two`); the side slam then has one prefix slot free
        c = case("alchemy-normal-start")
        for bp_id in V2:
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).record(), c.expect[bp_id])
        bp = sm.BLUEPRINTS["magic-augment-essence"]
        st = sm.State.from_case(c)
        sm.ensure_bindings(st, bp)
        choice, reasons = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual((choice.step.id, choice.step.goal, choice.action.currency), ("alchemy", "fill", sm.ALCHEMY))
        self.assertEqual(reasons["transmute"], "every alternative blocked")
        after = sm.apply_hit(st, choice)
        self.assertEqual(after.item.rarity, "rare")
        self.assertEqual([[m.role for m in after.item.side(s)] for s in sm.SIDES],
                         [["filler", "filler"], ["filler", "filler"]])
        self.assertEqual(sm.missing(after), sm.missing(st), "an alchemy places no target")
        self.assertEqual(sm.miss_kind(sm.plan(bp, c).steps[0]), "none")
        # it does not fit a magic item: what it keeps there is not stated
        magic = copy.deepcopy(st)
        magic.item.rarity = "magic"
        got = sm.fit(magic, sm.ALCHEMY_STEP, None, 0, sm.accounting(magic))
        self.assertEqual(got, (None, "what it keeps on a magic item is not stated"))
        # control: with the transmutes unblocked, the transmute is first
        open_ = copy.deepcopy(c)
        open_.blocked = frozenset()
        self.assertEqual(sm.plan(bp, open_).record()["steps"][0]["currency"], "perfect-orb-of-transmutation")
        # the shipped magic routes list it right after `transmute`, guarded
        # to a normal item, and rely on `alchemy-two-two`
        self.assertIn("alchemy-two-two", bp.relies_on)
        for name in MAGIC_ROUTES:
            with self.subTest(shipped=name):
                shipped = shipped_steps(name)
                steps = shipped["step"]
                ids = [s["id"] for s in steps]
                alchemy = steps[ids.index("alchemy")]
                self.assertEqual(ids.index("alchemy"), ids.index("transmute") + 1)
                self.assertEqual((alchemy["goal"], alchemy["guard"]), ("fill", {"rarity": ["normal"]}))
                self.assertEqual([a["currency"] for a in alchemy["action"]], [sm.ALCHEMY])
                self.assertIn("alchemy-two-two", shipped["relies_on"])

    def test_state_chaos_needs_only_non_targets_at_risk(self):
        # chaos-state-add: two non-targets, two targets missing, the
        # exalts blocked; the plain Chaos Orb is the last candidate, takes
        # the prefix (prefixes first) and places the prefix target
        c = case("chaos-state-add")
        for bp_id in V2:
            with self.subTest(blueprint=bp_id):
                self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], c).record(), c.expect[bp_id])
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        st = sm.State.from_case(c)
        sm.ensure_bindings(st, bp)
        choice, reasons = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual((choice.step.id, choice.action.currency, choice.side), ("chaos", CHAOS_ORBS[0], None))
        self.assertEqual(reasons["side-slam"], "every alternative blocked")
        self.assertEqual([t.alias for t in sm.chaos_add_placeable(st)], ["p1", "s1"])
        after = sm.apply_hit(st, choice)
        self.assertEqual([m.alias for m in after.item.prefix], ["p1"])
        self.assertEqual([m.alias for m in after.item.suffix], ["junk-s1"])
        self.assertEqual(sm.miss_kind(sm.plan(bp, c).steps[0]), "filler")
        # a target its removal may take: it does not fit, so the route
        # holding the prefix target has no candidate once the exalts are out
        with_target = copy.deepcopy(c)
        with_target.item.prefix[0].role, with_target.item.prefix[0].alias = "target", "p1"
        with_target.targets = c.targets + (sm.Target("p2", "prefix", "base", None),)
        st2 = sm.State.from_case(with_target)
        got = sm.fit(st2, sm.CHAOS_STEP, None, 0, sm.accounting(st2))
        self.assertEqual(got, (None, "its removal may take a target"))
        self.assertEqual(sm.plan(bp, with_target).kind, "route-cannot-finish")
        # a fractured target is out of the removal's reach: it still fits
        fractured = copy.deepcopy(with_target)
        fractured.item.prefix[0].fractured = True
        st3 = sm.State.from_case(fractured)
        self.assertEqual(sm.fit(st3, sm.CHAOS_STEP, None, 0, sm.accounting(st3)), ([], ""))
        # a side with room only for some removals: the prefixes full of
        # non-targets beside a non-target suffix, so a prefix target has a
        # free slot only if the removal takes a prefix; the suffix target
        # has one whichever it takes
        full = copy.deepcopy(c)
        junk = full.item.prefix[0]
        full.item.prefix = [junk, sm.Mod("junk-p2", "junk", level=20), sm.Mod("junk-p3", "junk", level=30)]
        st4 = sm.State.from_case(full)
        self.assertEqual([t.alias for t in sm.chaos_add_placeable(st4)], ["s1"])
        # a family a staying modifier holds is left out; the removed one's
        # may come back (`chaos-replacement-family`)
        family = copy.deepcopy(c)
        family.item.prefix[0].family = "life"
        family.targets = (sm.Target("p1", "prefix", "base", None, family="life"), c.targets[1])
        st5 = sm.State.from_case(family)
        self.assertEqual([t.alias for t in sm.chaos_add_placeable(st5)], ["s1"])
        one = copy.deepcopy(family)
        one.item.suffix = []
        st6 = sm.State.from_case(one)
        self.assertEqual([t.alias for t in sm.chaos_add_placeable(st6)], ["p1", "s1"])
        # control: a whittle stays a removal, and the reroll's Chaos Orb the
        # reroll; with the exalts open the slam comes first
        self.assertEqual(sm.REMOVE.goal, "remove-unwanted")
        self.assertEqual(sm.REROLL.goal, "reroll")
        open_ = copy.deepcopy(c)
        open_.blocked = frozenset()
        self.assertEqual(sm.plan(bp, open_).record()["steps"][0]["currency"], "perfect-exalted-orb")
        # the shipped rare routes end with it (but for the marks' last steps,
        # § "Marks as recovery"), guarded to a rare item, and rely on the
        # reroll's facts
        self.assertEqual([a.currency for a in sm.CHAOS_STEP.actions], CHAOS_ORBS)
        for name in ("rare-clean-then-slam", "close-a-side"):
            with self.subTest(shipped=name):
                shipped = shipped_steps(name)
                last = [s for s in shipped["step"] if s["id"] not in MARKS_LAST][-1]
                self.assertEqual((last["id"], last["goal"], last["guard"]),
                                 ("chaos", "add-wanted", {"rarity": ["rare"]}))
                self.assertEqual([a["currency"] for a in last["action"]], CHAOS_ORBS)
                self.assertFalse([a for a in last["action"] if a.get("omens")])
                self.assertLessEqual({"chaos-replacement-family", "chaos-replacement-side", "family-excludes"},
                                     set(shipped["relies_on"]))
                self.assertEqual([s for s in sm.BLUEPRINTS[name].steps if s.id not in MARKS_LAST][-1], sm.CHAOS_STEP)
        # no new step has the goal `reroll`, which the route order reads
        for name in MAGIC_ROUTES + ["rare-clean-then-slam", "close-a-side"]:
            with self.subTest(no_reroll=name):
                self.assertFalse([s for s in shipped_steps(name)["step"] if s["goal"] == "reroll"])

    def test_chaos_add_on_an_only_fractured_modifier_removes_nothing(self):
        # chaos-state-add with its two non-targets reduced to one fractured
        # prefix: the plain Chaos Orb adds and removes nothing
        # (`chaos-only-fractured-adds`, simulator), for each missing target
        # of another family on a side with a free slot
        c = case("chaos-state-add")
        only = copy.deepcopy(c)
        only.item.prefix[0].fractured = True
        only.item.suffix = []
        st = sm.State.from_case(only)
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        sm.ensure_bindings(st, bp)
        self.assertEqual(sm.fit(st, sm.CHAOS_STEP, None, 0, sm.accounting(st)), ([], ""))
        self.assertEqual([t.alias for t in sm.chaos_add_placeable(st)], ["p1", "s1"])
        self.assertIsNone(sm.chaos_add_takes(st))
        choice, _ = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual((choice.step.id, choice.action.currency), ("chaos", CHAOS_ORBS[0]))
        after = sm.apply_hit(st, choice)
        # the fractured prefix stays, the prefix target joins it
        self.assertEqual([(m.alias, m.fractured) for m in after.item.prefix],
                         [(only.item.prefix[0].alias, True), ("p1", False)])
        self.assertEqual(after.item.suffix, [])
        # a target sharing the fractured modifier's family is left out
        family = copy.deepcopy(only)
        family.item.prefix[0].family = "life"
        family.targets = (sm.Target("p1", "prefix", "base", None, family="life"), c.targets[1])
        st2 = sm.State.from_case(family)
        self.assertEqual([t.alias for t in sm.chaos_add_placeable(st2)], ["s1"])
        # control: two fractured modifiers and nothing else keep the refusal
        both = copy.deepcopy(c)
        both.item.prefix[0].fractured = True
        both.item.suffix[0].fractured = True
        st3 = sm.State.from_case(both)
        self.assertEqual(sm.fit(st3, sm.CHAOS_STEP, None, 0, sm.accounting(st3)),
                         (None, "nothing its removal could take"))
        self.assertEqual(sm.chaos_add_placeable(st3), [])
        # the two shipped routes with the plain Chaos Orb name the fact
        for name in ("rare-clean-then-slam", "close-a-side"):
            with self.subTest(relies=name):
                self.assertIn("chaos-only-fractured-adds", sm.BLUEPRINTS[name].relies_on)


# --- a removal split by what it leaves behind (spec §§ "Safe swaps", "The
# reroll cases") ---------------------------------------------------------------

SPLIT_CASES = ("reroll-safe-swap", "reroll-safe-swap-order", "reroll-safe-swap-nested")


def record_steps(record):
    """Every step of a route record, at every depth of its outcomes."""
    for s in record.get("steps", []):
        yield s
        for o in s.get("outcomes", []):
            yield from record_steps(o)


class SplitRemoval(unittest.TestCase):
    def test_removal_whose_takes_leave_the_same_does_not_split_baseline(self):
        # A removal whose possible takes all leave the same thing behind
        # projects one take and records no outcomes: the reroll cases that
        # hold no unfractured modifier of a missing swap target's family
        # (or take it first, under forced), every case of cases.json (no
        # modifier there has a family), and reroll-safe-swap with its
        # essence blocked (no swap, so nothing conflicts).
        records = []
        for case_id, c in reroll_cases().items():
            if case_id in SPLIT_CASES:
                continue
            for bp_id in (REROLL, FRACTURE_FIRST):
                records.append((case_id, bp_id, sm.plan(sm.REROLL_BLUEPRINTS[bp_id], c).reroll_record()))
        self.assertEqual(len(records), 20)
        for c, bp_id, route in every_route():
            records.append((c.id, bp_id, route.record()))
        records.append(("reroll-safe-swap blocked", REROLL,
                        reroll_route("reroll-safe-swap", blocked=frozenset({HYSTERIA})).reroll_record()))
        for case_id, bp_id, record in records:
            with self.subTest(case=case_id, blueprint=bp_id):
                for s in record_steps(record):
                    self.assertNotIn("outcomes", s)
                    self.assertNotIn("reach", s)
                    self.assertIn(s.get("hit", "next"), ("next", "done"))
        blocked = records[-1][2]
        self.assertEqual([(s["goal"], s["hit"]) for s in blocked["steps"]],
                         [("remove-down", "next"), ("reroll", "done")])

    def test_split_removal_records_every_outcome(self):
        c = reroll_cases()["reroll-safe-swap"]
        route = sm.plan(sm.REROLL_BLUEPRINTS[REROLL], c)
        record = route.reroll_record()
        self.assertEqual((record["complete"], record["fractured_slot"]), (True, None))
        self.assertEqual(len(record["steps"]), 1)
        split = record["steps"][0]
        self.assertEqual((split["goal"], split["side"], split["currency"], split["certain"], split["hit"],
                          split["miss"]), ("remove-down", "suffix", ANNUL, True, "split", "none"))
        self.assertNotIn("reach", split)
        gone, left = split["outcomes"]
        # one chance in two each, given that a non-target goes
        self.assertAlmostEqual(gone["share"], 0.5, places=9)
        self.assertAlmostEqual(left["share"], 0.5, places=9)
        self.assertEqual(gone["leaves"], {"swap_conflict": [], "family_excludes": []})
        self.assertEqual(left["leaves"], {"swap_conflict": ["s1"], "family_excludes": []})
        self.assertEqual(set(gone), {"share", "leaves", "complete", "steps"})
        swap = gone["steps"][-1]
        self.assertEqual((swap["currency"], swap["placed"], swap["hit"], swap["miss"]),
                         (HYSTERIA, "certain", "done", "none"))
        self.assertAlmostEqual(swap["reach"], 0.5, places=9)
        reroll = left["steps"][-1]
        self.assertEqual((reroll["goal"], reroll["hit"], reroll["miss"]), ("reroll", "done", "repeat"))
        self.assertNotIn("reach", reroll)
        # the items behind the outcomes: the lower tier gone, and the junk
        ps = route.steps[0]
        self.assertEqual([[m.alias for m in o.state.item.suffix] for o in ps.outcomes],
                         [["junk-s2"], ["low-s1"]])
        self.assertEqual(sorted(o.share for o in ps.outcomes), [Fraction(1, 2), Fraction(1, 2)])
        # a swap on no outcome has no reach: the forced twin takes it at once
        forced = reroll_route("reroll-safe-swap-forced").reroll_record()["steps"][0]
        self.assertNotIn("reach", forced)
        self.assertNotIn("outcomes", forced)

    def test_split_removal_of_a_swap_itself(self):
        # The swap's own removal splits the same way: a second swap target
        # whose family one of the two junks holds. Whichever junk goes, the
        # first swap lands; the junk of the second's family left behind
        # conflicts with its swap and excludes it from a later add.
        c = reroll_cases()["reroll-safe-swap"]
        item = sm.Item("rare", list(c.item.prefix), [
            sm.Mod("junk-x", "junk", level=40, family="fam-s2"),
            sm.Mod("junk-y", "junk", level=40, family="fam-y")])
        s2 = sm.Target("s2", "suffix", "base", None, family="fam-s2", swap="essence-of-delirium",
                       swap_kind="corrupted-essence")
        st = sm.State.from_case(with_changes(c, item=item, targets=tuple(c.targets) + (s2,)))
        sm.ensure_bindings(st, sm.REROLL_BLUEPRINTS[REROLL])
        choice = sm.evaluate(st, sm.SWAP_STEP, sm.accounting(st))
        self.assertIsInstance(choice, sm.Choice)
        got = sm.removal_split(st, choice)
        self.assertEqual([(o.share, o.leaves) for o in got],
                         [(Fraction(1, 2), {"swap_conflict": [], "family_excludes": []}),
                          (Fraction(1, 2), {"swap_conflict": ["s2"], "family_excludes": ["s2"]})])
        self.assertTrue(all("s1" in {m.alias for m in o.state.item.mods()} for o in got))
        # control: the two junks of families nothing reads do not split it
        plain = sm.Item("rare", list(c.item.prefix), [
            sm.Mod("junk-x", "junk", level=40, family="fam-x"),
            sm.Mod("junk-y", "junk", level=40, family="fam-y")])
        st2 = sm.State.from_case(with_changes(c, item=plain, targets=tuple(c.targets) + (s2,)))
        choice2 = sm.evaluate(st2, sm.SWAP_STEP, sm.accounting(st2))
        self.assertIsNone(sm.removal_split(st2, choice2))

    def test_safe_swap_is_independent_of_modifier_order(self):
        cases = reroll_cases()
        a, o = cases["reroll-safe-swap"], cases["reroll-safe-swap-order"]
        self.assertEqual([m.alias for m in o.item.suffix], [m.alias for m in a.item.suffix][::-1])
        self.assertEqual(o.targets, a.targets)
        bp = sm.REROLL_BLUEPRINTS[REROLL]
        want = sm.plan(bp, a).reroll_record()
        self.assertEqual(sm.plan(bp, o).reroll_record(), want)
        # every listing of the nested case's three suffixes gives one record
        n = cases["reroll-safe-swap-nested"]
        nested = sm.plan(bp, n).reroll_record()
        for order in itertools.permutations(n.item.suffix):
            with self.subTest(order=[m.alias for m in order]):
                item = sm.Item("rare", list(n.item.prefix), list(order))
                self.assertEqual(sm.plan(bp, with_changes(n, item=item)).reroll_record(), nested)
        # the baseline this ends, kept as a control on the record: listed
        # either way, the first outcome is the swap and the second the loop
        for c in (a, o):
            outs = sm.plan(bp, c).reroll_record()["steps"][0]["outcomes"]
            self.assertEqual([x["steps"][-1]["goal"] for x in outs], ["add-wanted", "reroll"])

    def test_nested_split_sums_the_shares_of_like_takes(self):
        c = reroll_cases()["reroll-safe-swap-nested"]
        self.assertEqual(len(c.item.suffix), 3)
        route = sm.plan(sm.REROLL_BLUEPRINTS[REROLL], c)
        record = route.reroll_record()
        self.assertTrue(record["complete"])
        first = record["steps"][0]
        self.assertEqual(first["hit"], "split")
        gone, junk = first["outcomes"]
        # the lower tier taken: one in three; either junk: two in three,
        # one outcome, since both leave the lower tier behind
        self.assertAlmostEqual(gone["share"], 1 / 3, places=9)
        self.assertAlmostEqual(junk["share"], 2 / 3, places=9)
        self.assertEqual(junk["leaves"]["swap_conflict"], ["s1"])
        self.assertAlmostEqual(gone["steps"][-1]["reach"], 1 / 3, places=9)
        self.assertEqual(gone["steps"][-1]["currency"], HYSTERIA)
        again = junk["steps"][-1]
        self.assertEqual((again["goal"], again["certain"], again["hit"]), ("remove-down", True, "split"))
        swap, loop = again["outcomes"]
        self.assertAlmostEqual(swap["share"], 0.5, places=9)
        self.assertAlmostEqual(loop["share"], 0.5, places=9)
        # reach multiplies the shares on the way: 2/3 x 1/2
        self.assertAlmostEqual(swap["steps"][-1]["reach"], 1 / 3, places=9)
        self.assertEqual(loop["steps"][-1]["goal"], "reroll")
        # the swap is reached 1/3 + 1/3 of the time, the loop 1/3
        reached = sum(s["reach"] for s in record_steps(record) if s.get("currency") == HYSTERIA)
        self.assertAlmostEqual(reached, 2 / 3, places=9)
        ps = route.steps[0]
        self.assertEqual([o.share for o in ps.outcomes], [Fraction(1, 3), Fraction(2, 3)])


# --- the route chain (spec § "Route chance and expected uses") --------------

# Hand values from the spec's chain rules, written here apart from the
# parity file: chain id -> (chance, uses of one item, its expected uses).
CHAIN_ANCHORS = {
    "reroll-fractured-start": (1.0, "perfect-chaos-orb", 25.0),
    "uncertain-removal": (0.75, "orb-of-annulment", 3.25),
    "fracture-then-reroll": (0.25, "perfect-chaos-orb", 5.0),
    "annul-down-then-reroll": (1.0, "perfect-chaos-orb", 20.0),
    "fracture-never-hits": (0.0, "fracturing-orb", 1.0),
    # reroll-safe-swap's split: the loop is reached half the time and tried
    # 25 times when it is
    "swap-replaces-loop": (1.0, "perfect-chaos-orb", 12.5),
}


def chains():
    return {c["id"]: c for c in sm.load_route_chance()["chains"]}


def chain(states, start="a"):
    return {"id": "t", "start": start, "states": states}


class RouteChance(unittest.TestCase):
    def test_route_chance_matches_the_recorded_cases(self):
        data = sm.load_route_chance()
        self.assertEqual(data["spec"], "docs/models/crafting-slots-spec.md")
        self.assertEqual(sm.chance_problems(), [])
        for c in data["chains"]:
            with self.subTest(chain=c["id"]):
                got = sm.solve_chain(c)
                self.assertTrue(sm._close(c["expect"], got), (c["expect"], got))
        for cid, (chance, item_id, uses) in CHAIN_ANCHORS.items():
            with self.subTest(anchor=cid):
                got = sm.solve_chain(chains()[cid])
                self.assertAlmostEqual(got["chance"], chance, places=9)
                self.assertAlmostEqual(got["uses"][item_id], uses, places=9)
        # a loop's chance is not the product of its steps' chances
        loop = sm.solve_chain(chains()["reroll-fractured-start"])
        self.assertAlmostEqual(loop["tries"]["chaos"], 25.0, places=9)
        self.assertAlmostEqual(loop["chance"], 1.0, places=9)
        self.assertNotAlmostEqual(0.04 * 0.5, loop["chance"], places=3)
        self.assertEqual(loop["label"], "estimate")
        # the kinds the spec asks the file to cover
        exp = [c["expect"] for c in data["chains"]]
        self.assertTrue(any(e["chance"] is None for e in exp), "an unknown")
        self.assertTrue(any(e["chance"] == 0.0 for e in exp), "a route that never finishes")
        self.assertTrue(any(0 < (e["chance"] or 0) < 1 for e in exp), "a route that can fail")
        self.assertEqual({e["label"] for e in exp}, {None, "unknown", "estimate", "simulator-weights",
                                                    "pre-1.0-weights", "poe2db-weights"})
        # control: a changed expectation is reported
        import tempfile
        mutated = copy.deepcopy(data)
        mutated["chains"][1]["expect"]["uses"]["orb-of-annulment"] += 0.01
        mutated["recommendations"][0]["expect"]["recommended"] = "fracture-then-reroll"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "bad.json"
            path.write_text(json.dumps(mutated), encoding="utf-8")
            problems = sm.chance_problems(path)
            self.assertEqual(len(problems), 2, problems)
            self.assertTrue(sm.check(CASES, None, None, path))

    def test_a_route_carries_its_weakest_label(self):
        # spec "The label", weakest first; each beats every one after it
        order = ("estimate", "simulator-weights", "pre-1.0-weights", "poe2db-weights")
        self.assertEqual(sm.CHAIN_LABELS, ("unknown",) + order)
        for i, weak in enumerate(order):
            for strong in order[i:] + (None,):
                with self.subTest(weak=weak, strong=strong):
                    got = sm.solve_chain(chain([
                        {"id": "a", "step": "x", "label": strong, "outcomes": [{"to": "b", "chance": 1.0}]},
                        {"id": "b", "step": "y", "label": weak, "outcomes": [{"to": "done", "chance": 1.0}]},
                    ]))
                    self.assertEqual(got["label"], weak)
        # control: a label the spec does not have is refused
        with self.assertRaises(ValueError):
            sm.solve_chain(chain([{"id": "a", "step": "x", "label": "poe2db",
                                   "outcomes": [{"to": "done", "chance": 1.0}]}]))

    def test_exact_values_match_the_seeded_simulation(self):
        for c in sm.load_route_chance()["chains"]:
            with self.subTest(chain=c["id"]):
                self.assertEqual(sm.simulation_problems(c), [])
        # deterministic: the same seed gives the same estimate
        c = chains()["uncertain-removal"]
        self.assertEqual(sm.simulate_chain(c, 2000), sm.simulate_chain(c, 2000))
        self.assertNotEqual(sm.simulate_chain(c, 2000), sm.simulate_chain(c, 2000, seed=1))
        # control: an exact value that is wrong lies outside the errors
        sim = sm.simulate_chain(c)
        self.assertGreater(abs(0.70 - sim["chance"]), sm.SIM_ERRORS * sim["chance_se"])
        self.assertLessEqual(abs(0.75 - sim["chance"]), sm.SIM_ERRORS * sim["chance_se"])

    def test_unknown_step_gives_a_partial_total_and_names_it(self):
        got = sm.solve_chain(chains()["unknown-reveal"])
        self.assertIsNone(got["chance"])
        self.assertIsNone(got["uses"])
        self.assertEqual(got["label"], "unknown")
        self.assertEqual((got["unknown"]["state"], got["unknown"]["step"]), ("reveal", "reveal"))
        self.assertTrue(got["unknown"]["reason"])
        self.assertAlmostEqual(got["partial"]["perfect-chaos-orb"], 10.0, places=9)
        self.assertEqual(set(got["partial"]), {"perfect-chaos-orb", "desecrate", "omen-of-sinistral-necromancy"})
        # control: the same chain with the reveal's odds known has a number
        known = copy.deepcopy(chains()["unknown-reveal"])
        reveal = known["states"][-1]
        del reveal["unknown"]
        reveal["outcomes"] = [{"to": "done", "chance": 0.5}, {"to": "failed", "chance": 0.5}]
        solved = sm.solve_chain(known)
        self.assertAlmostEqual(solved["chance"], 0.5, places=9)
        self.assertIsNone(solved["partial"])
        # an unknown step that is never reached makes nothing unknown
        unreached = chain([
            {"id": "a", "step": "x", "uses": {"c": 1}, "outcomes": [{"to": "done", "chance": 1.0},
                                                                    {"to": "u", "chance": 0.0}]},
            {"id": "u", "step": "y", "unknown": "no weights"},
        ])
        self.assertAlmostEqual(sm.solve_chain(unreached)["chance"], 1.0, places=9)
        # over the state cap the chance is unknown, with that reason
        n = sm.STATE_CAP + 1
        long = chain([{"id": f"s{i}", "step": "x", "uses": {"c": 1},
                       "outcomes": [{"to": f"s{i + 1}" if i + 1 < n else "done", "chance": 1.0}]}
                      for i in range(n)], start="s0")
        capped = sm.solve_chain(long)
        self.assertIsNone(capped["chance"])
        self.assertIn(str(sm.STATE_CAP), capped["unknown"]["reason"])
        # a chain that can loop for ever, or whose chances do not add up,
        # is refused
        with self.assertRaises(ValueError):
            sm.solve_chain(chain([{"id": "a", "step": "x", "outcomes": [{"to": "a", "chance": 1.0}]}]))
        with self.assertRaises(ValueError):
            sm.solve_chain(chain([{"id": "a", "step": "x", "outcomes": [{"to": "done", "chance": 0.5}]}]))

    def test_recommendation_needs_both_routes_known(self):
        solved = {cid: sm.solve_chain(c) for cid, c in chains().items()}
        pick = sm.recommend([("fracture-then-reroll", solved["fracture-then-reroll"]),
                             ("annul-down-then-reroll", solved["annul-down-then-reroll"])])
        self.assertEqual(pick["recommended"], "annul-down-then-reroll")
        self.assertAlmostEqual(pick["per_craft"]["fracture-then-reroll"], 25.0, places=9)
        self.assertAlmostEqual(pick["per_craft"]["annul-down-then-reroll"], 23.0, places=9)
        # either unknown: both shown, the unknown one named, nothing picked
        for pair in (("fracture-then-reroll", "unknown-reveal"), ("unknown-reveal", "annul-down-then-reroll")):
            with self.subTest(pair=pair):
                got = sm.recommend([(p, solved[p]) for p in pair])
                self.assertIsNone(got["recommended"])
                self.assertEqual(got["missing"], ["unknown-reveal"])
                self.assertEqual(len(got["per_craft"]), 2)
        # a route that never finishes is never picked; a tie picks nothing
        never = sm.recommend([("fracture-never-hits", solved["fracture-never-hits"]),
                              ("annul-down-then-reroll", solved["annul-down-then-reroll"])])
        self.assertEqual(never["recommended"], "annul-down-then-reroll")
        tie = sm.recommend([("a", solved["annul-down-then-reroll"]), ("b", solved["annul-down-then-reroll"])])
        self.assertIsNone(tie["recommended"])
        for r in sm.load_route_chance()["recommendations"]:
            with self.subTest(recommendation=r["id"]):
                self.assertTrue(sm._close(r["expect"], sm.recommend([(rid, solved[rid]) for rid in r["routes"]])))


class SideRecovery(unittest.TestCase):
    """The side-only recovery loop (spec "The side-only recovery loop"):
    an essence swap's miss, and a full side the route frees before it
    desecrates, both followed by the route chance."""

    def test_side_recovery_chains_match_the_recorded_values(self):
        recorded = chains()
        for cid in ("swap-miss-side-recovery", "full-side-desecration-recovery", "recovery-without-readd"):
            with self.subTest(chain=cid):
                c = recorded[cid]
                got = sm.solve_chain(c)
                self.assertTrue(sm._close(c["expect"], got), (c["expect"], got))
                self.assertEqual(sm.simulation_problems(c), [])
        swap = sm.solve_chain(recorded["swap-miss-side-recovery"])
        # the miss is followed: the route always finishes, the essence is
        # used again on the half of the annulments that take its modifier
        self.assertAlmostEqual(swap["chance"], 1.0, places=9)
        self.assertAlmostEqual(swap["uses"]["essence-of-hysteria"], 1.5, places=9)
        self.assertAlmostEqual(swap["uses"]["omen-of-dextral-annulment"], 1.0, places=9)
        self.assertAlmostEqual(swap["tries"]["annul"], 2.0, places=9)
        full = sm.solve_chain(recorded["full-side-desecration-recovery"])
        self.assertAlmostEqual(full["chance"], 1.0, places=9)
        self.assertAlmostEqual(full["uses"]["desecrate"], 2.0, places=9)
        # no state of either loop desecrates a full side: the bone comes
        # only after the side annulment freed the slot
        for cid in ("swap-miss-side-recovery", "full-side-desecration-recovery"):
            states = {s["id"]: s for s in recorded[cid]["states"]}
            into = {o["to"]: s["step"] for s in states.values() for o in s.get("outcomes", [])}
            self.assertIn(into["desecrate"], {"remove-unwanted", "remove-desecrated"}, cid)

    def test_a_recovery_without_a_readd_step_fails(self):
        none = sm.solve_chain(chains()["recovery-without-readd"])
        self.assertAlmostEqual(none["chance"], 0.5, places=9)
        self.assertAlmostEqual(none["uses"]["essence-of-hysteria"], 1.0, places=9)
        # control: the same swap whose miss is followed by a re-add finishes
        followed = copy.deepcopy(chains()["recovery-without-readd"])
        followed["states"][0]["outcomes"][1]["to"] = "readd"
        followed["states"].append({"id": "readd", "step": "desecrate", "uses": {"desecrate": 1},
                                   "outcomes": [{"to": "done", "chance": 1.0}]})
        self.assertAlmostEqual(sm.solve_chain(followed)["chance"], 1.0, places=9)

    def test_essence_swap_desecrated_take_chain_matches_the_recorded_value(self):
        # both takes of the essence swap (`essence-takes-desecrated`): the
        # ordinary take goes on to Light and the bone; the desecrated one
        # fills the side again, and when its side annulment takes the
        # essence's modifier, the essence adds it back with Omen of
        # Sinistral Crystallisation (`essence-crystallised`, Amendment 4)
        c = chains()["essence-swap-desecrated-take"]
        got = sm.solve_chain(c)
        self.assertTrue(sm._close(c["expect"], got), (c["expect"], got))
        self.assertEqual(sm.simulation_problems(c), [])
        self.assertIn("desecrated", c["about"])
        self.assertAlmostEqual(got["chance"], 1.0, places=9)
        self.assertAlmostEqual(got["uses"]["perfect-essence-of-ice"], 1.25, places=9)
        self.assertAlmostEqual(got["uses"]["omen-of-sinistral-crystallisation"], 0.25, places=9)
        self.assertAlmostEqual(got["uses"]["omen-of-sinistral-annulment"], 0.5, places=9)
        self.assertAlmostEqual(got["uses"]["orb-of-annulment"], 2.0, places=9)
        self.assertAlmostEqual(got["uses"]["omen-of-light"], 1.5, places=9)
        for bone in ("desecrate", "omen-of-sinistral-necromancy", "reveal", "omen-of-abyssal-echoes"):
            self.assertAlmostEqual(got["uses"][bone], 2.0, places=9, msg=bone)
        # any reveal chance gives the same route chance and the same essence
        # uses: no branch fails
        for r in (0.25, 0.9):
            other = copy.deepcopy(c)
            reveal = next(s for s in other["states"] if s["id"] == "reveal")
            reveal["outcomes"] = [{"to": "done", "chance": r}, {"to": "light", "chance": 1 - r}]
            solved = sm.solve_chain(other)
            self.assertAlmostEqual(solved["chance"], 1.0, places=9, msg=r)
            self.assertAlmostEqual(solved["uses"]["perfect-essence-of-ice"], 1.25, places=9, msg=r)
        # control: with one take only (the ordinary one), the route always
        # finishes and neither side omen is used
        one = copy.deepcopy(c)
        one["states"][0]["outcomes"] = [{"to": "light", "chance": 1.0}]
        solved = sm.solve_chain(one)
        self.assertAlmostEqual(solved["chance"], 1.0, places=9)
        self.assertNotIn("omen-of-sinistral-annulment", solved["uses"])
        self.assertNotIn("omen-of-sinistral-crystallisation", solved["uses"])

    def test_essence_swap_chain_without_its_readd_ends_at_three_in_four(self):
        # the control for the re-add: the same chain with `readd` sent to
        # failed is replan 2's chain, whose lost branch ends the attempt
        c = copy.deepcopy(chains()["essence-swap-desecrated-take"])
        readd = next(s for s in c["states"] if s["id"] == "readd")
        readd["outcomes"] = [{"to": "failed", "chance": 1.0}]
        got = sm.solve_chain(c)
        self.assertAlmostEqual(got["chance"], 0.75, places=9)
        self.assertLess(got["chance"], sm.solve_chain(chains()["essence-swap-desecrated-take"])["chance"])


# --- Forgemarks and Bloodmarks as recovery (spec § "Marks as recovery") -------


class Marks(unittest.TestCase):
    def test_marks_off_changes_no_recorded_case(self):
        # baseline, seen green before the model knew a mark: the four
        # recorded files, unedited, with the marks switch off and no mark on
        # an item, give what they gave
        for c in load_cases():
            for bp_id in V2:
                with self.subTest(case=c.id, blueprint=bp_id):
                    got = sm.plan(sm.BLUEPRINTS[bp_id], c).record()
                    self.assertEqual(got, c.expect[bp_id])
                    self.assertFalse({"mark", "forge"} & {s["goal"] for s in record_steps(got)})
        for c in reroll_cases().values():
            for bp_id, bp in sm.REROLL_BLUEPRINTS.items():
                with self.subTest(case=c.id, blueprint=bp_id):
                    got = sm.plan(bp, c).reroll_record()
                    self.assertTrue(sm._close(c.expect[bp_id], got), (c.expect[bp_id], got))
                    self.assertFalse({"mark", "forge"} & {s["goal"] for s in record_steps(got)})
        self.assertEqual(sm.reveal_problems(), [])
        self.assertEqual(sm.chance_problems(), [])

    def test_a_mark_frees_the_desecrated_place_and_keeps_its_slot(self):
        c = marks_case("mark-wrong-reveal-suffix")
        for bp_id in ("close-a-side", "essence-desecrate-double-slam", "rare-clean-then-slam", REROLL):
            with self.subTest(blueprint=bp_id):
                route = sm.plan(MARK_BLUEPRINTS[bp_id], c)
                self.assertEqual(steps_of(route.record()), [
                    MARK_AURIC, ("desecrate", "suffix", "desecrate", [DEX_NEC, SOVEREIGN]),
                    ("reveal", None, "reveal", [ECHOES]), FORGE])
                before, after = route.steps[0].before, route.steps[0].after
                self.assertTrue(any(m.desecrated for m in before.item.mods()))
                self.assertFalse(any(m.desecrated for m in after.item.mods()))
                # the slot is still taken, on the same side: one free suffix
                # before and after, and the mark blocks no family
                self.assertEqual([m.mark for m in after.item.suffix], [None, "forgemark"])
                for st in (before, after):
                    self.assertEqual(sm.accounting(st)["suffix"].free, 1)
                self.assertIsNone(after.item.suffix[1].family)
        # with the switch off, the same item keeps Omen of Light
        off = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], with_changes(c, marks=False)).record()
        self.assertEqual(steps_of(off)[0], LIGHT_OFF[:4])
        self.assertNotIn("forge", [s["goal"] for s in off["steps"]])
        # a mark frees a place, never a slot: with the side full of targets
        # Light goes first there too
        full = marks_case("mark-side-without-room")
        self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], full).record())[0], LIGHT_OFF[:4])
        # even where the freed place would serve the other side: a prefix
        # desecration waits, and the mark would block the full suffix side
        other_side = copy.deepcopy(full)
        other_side.targets = full.targets[:4] + (sm.Target("s3", "suffix", "base", None),
                                                 sm.Target("p3", "prefix", "desecrated", None))
        edds = "essence-desecrate-double-slam"
        self.assertEqual(marks_goals(edds, other_side)[:2], ["remove-desecrated", "desecrate"])
        # control: without the third suffix target the side keeps room
        other_side.targets = full.targets[:4] + (sm.Target("p3", "prefix", "desecrated", None),)
        self.assertEqual(marks_goals(edds, other_side)[:2], ["mark", "desecrate"])
        # no retry, no mark: the bone blocked, and the pool gone
        for change in ({"blocked": frozenset({"desecrate"})}, {"desecration_pool": frozenset()}):
            with self.subTest(change=change):
                got = marks_goals("rare-clean-then-slam", with_changes(c, **change))
                self.assertNotIn("mark", got)
        # it waits for a same-side exalt, as Light does; with the exalts
        # blocked nothing is left to wait for
        waits = marks_case("mark-waits-for-the-same-side-exalt")
        self.assertNotIn("mark", marks_goals("rare-clean-then-slam", waits))
        self.assertEqual(marks_goals("rare-clean-then-slam", with_changes(
            waits, blocked=frozenset(sm.EXALTS + sm.CHAOS_GRADES)))[0], "mark")

    def test_a_mark_frees_the_crafted_place(self):
        c = marks_case("mark-missed-essence-suffix")
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        before = sm.State.from_case(c)
        got, why = sm.swap_fit(before, sm.swap_target(before))
        self.assertIsNone(got)
        self.assertIn("crafted-second-refused", why)
        route = sm.plan(bp, c)
        self.assertEqual([s.record["currency"] for s in route.steps],
                         ["auric-gold", HYSTERIA, "forge"])
        marked = route.steps[0].after
        self.assertFalse(any(m.crafted for m in marked.item.mods()))
        self.assertIsNotNone(sm.swap_fit(marked, sm.swap_target(marked))[0])
        # no retry, no mark: the essence blocked, and a route that would
        # never place the swap (a target at risk, no certain state, both
        # Crystallisation omens blocked)
        self.assertNotIn("mark", marks_goals(bp.id, with_changes(c, blocked=frozenset({HYSTERIA}))))
        risky = copy.deepcopy(c)
        risky.item.prefix = [sm.Mod("p1", "target", level=60)]
        risky.targets = (sm.Target("p1", "prefix", "base", None),) + c.targets
        no_omen = with_changes(risky, blocked=frozenset({SIN_CRY, DEX_CRY}))
        self.assertNotIn("mark", marks_goals(bp.id, no_omen))
        # the chaos reroll takes a lowest-loss swap, so it marks there
        self.assertEqual(marks_goals(REROLL, no_omen)[0], "mark")
        # with Omen of Dextral Crystallisation the swap may take the mark
        # alone: a certain state, so the retry is there on either route
        self.assertEqual(marks_goals(bp.id, risky)[0], "mark")
        retried = sm.plan(bp, risky).steps[1].record
        self.assertEqual((retried["omens"], retried["certain"], retried["mark_loss"]),
                         ([DEX_CRY], True, {"marks": 1, "of": 1}))
        # an ordinary modifier is never marked
        plain = copy.deepcopy(c)
        plain.item.suffix[0].crafted = False
        self.assertNotIn("mark", marks_goals(bp.id, plain))

    def test_losing_a_mark_is_one_in_four_and_one_in_six(self):
        for case_id, n in (("mark-loss-one-in-four", 4), ("mark-loss-one-in-six", 6)):
            with self.subTest(case=case_id):
                c = marks_case(case_id)
                route = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c)
                step = route.steps[0]
                self.assertEqual(step.record["currency"], ANNUL)
                self.assertEqual(step.record["mark_loss"], {"marks": 1, "of": n})
                self.assertIs(step.record["certain"], True)
                # only the step whose removal may take it carries the chance
                self.assertEqual([i for i, s in enumerate(route.steps) if "mark_loss" in s.record], [0])
                # the preview keeps the mark, whatever the listing order
                self.assertTrue(sm.marks_on(step.after))
                # a taken mark is a take like any other: the craft goes on,
                # without the forge, and it is no split
                self.assertIsNone(sm.removal_split(step.before, step.choice))
                lost = sm._take(step.before, step.choice, "suffix", sm.marks_on(step.before)[0][1])
                on = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], with_changes(c, item=lost.item))
                self.assertTrue(on.complete)
                self.assertNotIn("forge", [s.record["goal"] for s in on.steps])
        # nor does the listing order decide that take where the mark shares
        # the blocked side with the junk; it goes only where nothing else may
        for order in itertools.permutations(("mark", "a", "b")):
            with self.subTest(order=order):
                held = with_changes(marks_case("mark-held-switch-off"), targets=(sm.Target("s1", "suffix", "base", None),))
                held.item.suffix = [sm.Mod(a, "junk", mark="bloodmark" if a == "mark" else None) for a in order]
                first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], held).steps[0]
                self.assertEqual(first.record["goal"], "remove-unwanted")
                self.assertEqual(len(sm.marks_on(first.after)), 1)
        # the simulator's counts lie within three standard errors of each
        for took, n in ((48, 4), (53, 4), (28, 6)):
            p = 1 / n
            self.assertLess(abs(took - 200 * p), 3 * (200 * p * (1 - p)) ** 0.5)
        # a swap's removal counts the mark; Omen of Light never does
        swap = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], marks_case("mark-missed-essence-suffix"))
        self.assertEqual(swap.steps[1].record["mark_loss"], {"marks": 1, "of": 2})
        light = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], marks_case("mark-second-bloodmark")).record()["steps"][0]
        self.assertEqual(light["omens"], [LIGHT])
        self.assertNotIn("mark_loss", light)
        # a plain Chaos Orb's removal counts it too
        chaos = with_changes(marks_case("mark-loss-one-in-four"), blocked=frozenset(sm.EXALTS + ("desecrate",)))
        chaos.item.prefix.pop()
        first = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], chaos).record()["steps"][0]
        self.assertEqual((first["currency"], first["mark_loss"]), ("perfect-chaos-orb", {"marks": 1, "of": 3}))

    def test_no_mark_beside_a_fractured_modifier(self):
        c = marks_case("mark-beside-fractured")
        for bp_id in MARK_BLUEPRINTS:
            with self.subTest(blueprint=bp_id):
                self.assertNotIn("mark", marks_goals(bp_id, c))
        # control: the same item, nothing fractured
        free = copy.deepcopy(c)
        free.item.prefix[0].fractured = False
        self.assertEqual(marks_goals("rare-clean-then-slam", free)[0], "mark")
        # the blueprints that need a fractured modifier carry neither step
        self.assertFalse({"mark", "forge"} & {s.goal for s in sm.REROLL_BLUEPRINTS[FRACTURE_FIRST].steps})
        for bp_id, bp in MARK_BLUEPRINTS.items():
            with self.subTest(steps=bp_id):
                ids = [s.id for s in bp.steps]
                self.assertEqual(ids[-1], "forge")
                light = next(s.id for s in bp.steps if s.goal == "remove-desecrated")
                self.assertEqual(ids.index("mark-missed") + 1, ids.index(light))
        # and the case reader refuses a mark beside a fractured modifier
        with self.assertRaises(ValueError):
            sm.case_from_dict(marked_dict(prefixes=[{"alias": "p1", "role": "target", "fractured": True}]))

    def test_one_bloodmark_suffix_only_from_item_level_65(self):
        bp_id = "rare-clean-then-slam"
        self.assertEqual(steps_of(sm.plan(sm.BLUEPRINTS[bp_id], marks_case("mark-second-bloodmark")).record())[0],
                         LIGHT_OFF[:4])
        c = marks_case("mark-wrong-reveal-suffix-vial")
        for level, marks in ((64, False), (65, True), (None, False)):
            with self.subTest(item_level=level):
                self.assertEqual("mark" in marks_goals(bp_id, with_changes(c, item_level=level)), marks)
        self.assertNotIn("mark", marks_goals(bp_id, marks_case("mark-below-item-level-65")))
        self.assertEqual(marks_goals(bp_id, with_changes(marks_case("mark-below-item-level-65"),
                                                         item_level=65))[0], "mark")
        # each class's vial, and the classes with none
        vials = {}
        c = with_changes(c, blocked=FORGEMARKS)
        for cls in sm.ALL_CLASSES:
            first = next((s for s in sm.plan(sm.BLUEPRINTS[bp_id], with_changes(c, cls=cls)).record()["steps"]
                          if s["goal"] == "mark"), None)
            vials.setdefault(first and first["currency"], set()).add(cls)
        self.assertEqual(vials[None], {"Jewels", "Quivers"})
        self.assertEqual(vials["bloodvial-of-eldra"],
                         {"Body Armours", "Boots", "Gloves", "Helmets", "Tower Shields", "Crest Shields", "Targes",
                          "Bucklers", "Foci"})
        self.assertEqual(vials["bloodvial-of-rithva"], {"Amulets", "Rings"})
        self.assertEqual(vials["bloodvial-of-sevira"], {"Belts"})
        self.assertEqual(len(vials["bloodvial-of-komaki"]), 14)
        self.assertIn("Sceptres", vials["bloodvial-of-komaki"])
        # an amulet's second vial when the first is blocked
        blocked = with_changes(c, cls="Amulets", blocked=FORGEMARKS | {"bloodvial-of-rithva"})
        self.assertEqual(sm.plan(sm.BLUEPRINTS[bp_id], blocked).record()["steps"][0]["currency"],
                         "bloodvial-of-sevira")
        # a prefix is never bloodmarked
        self.assertNotIn("mark", marks_goals(bp_id, with_changes(marks_case("mark-prefix-miss-forgemark"),
                                                                 blocked=FORGEMARKS)))
        # the case reader refuses what no item can hold
        for bad in (marked_dict(suffixes=[dict(BLOODMARK), dict(BLOODMARK, alias="m2")]),
                    marked_dict(prefixes=[dict(BLOODMARK)]),
                    marked_dict(suffixes=[dict(BLOODMARK, role="target")]),
                    marked_dict(suffixes=[dict(BLOODMARK, desecrated=True)]),
                    marked_dict(suffixes=[dict(BLOODMARK, crafted=True)]),
                    marked_dict(suffixes=[dict(BLOODMARK, level=40)]),
                    marked_dict(suffixes=[dict(BLOODMARK, mark="abyss")]),
                    # a Forgemark says its grade, and only a Bloodmark a vial
                    marked_dict(suffixes=[dict(BLOODMARK, mark="forgemark")]),
                    marked_dict(suffixes=[dict(BLOODMARK, mark="forgemark", grade="superb")]),
                    marked_dict(suffixes=[dict(BLOODMARK, grade="plain")]),
                    marked_dict(suffixes=[dict(BLOODMARK, vial="auric-gold")])):
            with self.subTest(bad=bad["suffixes"] + bad["prefixes"]), self.assertRaises(ValueError):
                sm.case_from_dict(bad)
        sm.case_from_dict(marked_dict())  # control
        sm.case_from_dict(marked_dict(suffixes=[dict(BLOODMARK, mark="forgemark", grade="upgrading")]))

    def test_forgemarks_resolve_without_a_switch(self):
        # a prefix miss, which no vial can mark: the lowest grade that fits
        # first, the plain one up to item level 64 only
        bp_id = "rare-clean-then-slam"
        prefix = marks_case("mark-prefix-miss-forgemark")
        self.assertFalse(prefix.last_resort)
        for blocked, level, want, grade in (
            ((), 82, "auric-gold", "greater"), ((), 65, "auric-gold", "greater"),
            ((), 64, "vermilion-gold", "plain"), (("vermilion-gold",), 64, "auric-gold", "greater"),
            (("auric-gold",), 82, "eternal-gold", "perfect"),
            # an unknown level fits none that has a limit, and each of a ring's has
            ((), None, None, None),
            (("auric-gold", "eternal-gold"), 82, None, None),
        ):
            with self.subTest(blocked=blocked, item_level=level):
                on = with_changes(prefix, item_level=level, blocked=frozenset(blocked))
                step = sm.plan(sm.BLUEPRINTS[bp_id], on).steps[0]
                self.assertEqual(step.record["currency"] if step.record["goal"] == "mark" else None, want)
                if want:
                    self.assertEqual([m.grade for m in step.after.item.prefix], [None, grade])
        # every class has one, on a prefix as on a suffix
        firsts = {}
        for cls in sm.ALL_CLASSES:
            step = sm.plan(sm.BLUEPRINTS[bp_id], with_changes(prefix, cls=cls, limits={"prefix": 3, "suffix": 3}))
            firsts.setdefault(step.steps[0].record["currency"], set()).add(cls)
        self.assertEqual({k: len(v) for k, v in firsts.items()},
                         {"sanguine-iron": 15, "incurable-hide": 10, "auric-gold": 2, "raw-bloodstone": 1})
        # a Forgemark beside the one Bloodmark is no conflict
        route = sm.plan(sm.BLUEPRINTS[bp_id], marks_case("mark-forgemark-beside-bloodmark"))
        self.assertEqual([m.mark for m in route.steps[0].after.item.suffix], ["bloodmark", "forgemark"])
        # the marks switch still decides whether the route marks at all
        self.assertNotIn("mark", marks_goals(bp_id, with_changes(prefix, marks=False)))

    def test_a_grade_above_the_item_level_never_fits(self):
        # Greater needs item level 35, Perfect 50, the plain grade at most 64
        # (spec § "Which mark currency fits"), on a prefix as on a suffix
        golds = ("vermilion-gold", "auric-gold", "eternal-gold")
        irons = ("crimson-iron", "sanguine-iron", "sovereign-iron")
        hides = ("scarlet-hide", "incurable-hide", "undying-hide")
        prefix = marks_case("mark-prefix-miss-forgemark")
        for cls, (plain, greater, perfect) in (("Rings", golds), ("Two Hand Swords", irons), ("Helmets", hides)):
            for level, want in ((34, [plain]), (35, [plain, greater]), (49, [plain, greater]),
                                (50, [plain, greater, perfect]), (64, [plain, greater, perfect]),
                                (65, [greater, perfect]), (None, [])):
                st = sm.State.from_case(with_changes(prefix, cls=cls, item_level=level))
                for side in sm.SIDES:
                    with self.subTest(cls=cls, item_level=level, side=side):
                        got = [c for c, mark, _ in sm.fitting_marks(st, side) if mark == sm.FORGEMARK]
                        self.assertEqual(got, want)
        # Raw Bloodstone has no limit
        for level in (1, 82, None):
            st = sm.State.from_case(with_changes(prefix, cls=sm.JEWELS, item_level=level))
            self.assertEqual([c for c, *_ in sm.fitting_marks(st, "prefix")], ["raw-bloodstone"])
        # a last resort takes the highest grade that fits the level, for a
        # target every grade's pool would hold
        c = last_resort_case("last-resort-removal-could-take-target")
        self.assertEqual({t.forge_pool for t in c.targets}, {sm.FORGE_GRADES})
        for level, want in ((34, "vermilion-gold"), (35, "auric-gold"), (49, "auric-gold"), (50, "eternal-gold")):
            with self.subTest(last_resort=level):
                got = last_resort_steps(with_changes(c, item_level=level))
                self.assertEqual([s["currency"] for s in got], [want])
                none = with_changes(c, item_level=level, blocked=c.blocked | {"vermilion-gold"})
                self.assertEqual([s["currency"] for s in last_resort_steps(none)], [want] if level > 34 else [])

    def test_a_bare_forgemark_above_item_level_64_is_never_awaited(self):
        def awaited(grade, level, cls="Rings"):
            c = copy.deepcopy(last_resort_case("last-resort-forge-miss-fails"))
            c.item.prefix[1].grade = grade
            return list(sm.awaited(sm.State.from_case(with_changes(c, item_level=level, cls=cls))))
        for level, want in ((1, ["p3"]), (64, ["p3"]), (65, []), (82, []), (None, [])):
            with self.subTest(item_level=level):
                self.assertEqual(awaited("plain", level), want)
                # controls: a line that names its grade, and a Jewel's bare one
                self.assertEqual(awaited("greater", level), ["p3"])
                self.assertEqual(awaited("plain", level, sm.JEWELS), ["p3"])
        # it still holds its slot, may be lost, and is forged like any mark
        st = sm.State.from_case(last_resort_case("last-resort-bare-forgemark-above-item-level-64"))
        acc = sm.accounting(st)["prefix"]
        self.assertEqual((acc.mods, acc.free, acc.blocked), (3, 0, True))
        st.targets = tuple(t for t in st.targets if t.alias != "p3")
        choice, _ = sm.next_step(st, sm.BLUEPRINTS["rare-clean-then-slam"], sm.accounting(st))
        self.assertEqual(choice.step.id, "forge")
        self.assertEqual(sm.marks_on(sm.apply_hit(st, choice)), [])

    def test_forge_is_last_and_fractures_every_mark(self):
        seen = 0
        for c in sm.load_marks_cases():
            for bp_id, bp in MARK_BLUEPRINTS.items():
                route = sm.plan(bp, c)
                goals = [s.record["goal"] for s in route.steps]
                with self.subTest(case=c.id, blueprint=bp_id):
                    if "forge" in goals:
                        seen += 1
                        self.assertEqual(goals.index("forge"), len(goals) - 1)
                        self.assertTrue(route.complete)
                        last = route.steps[-1]
                        self.assertEqual(sm.missing(last.before), [])
                        self.assertEqual(sm.marks_on(last.after), [])
                    elif route.kind is None:
                        self.assertEqual(sm.marks_on(route.steps[-1].after), [])
        self.assertGreater(seen, 10)
        # whatever the switch says
        for marks in (False, True):
            c = with_changes(marks_case("mark-held-switch-off"), marks=marks)
            self.assertEqual(marks_goals("rare-clean-then-slam", c), ["desecrate", "reveal", "forge"])
        # nothing else is picked once no target is missing: a wrong reveal
        # left on the item is not taken off before the forge
        c = marks_case("mark-waits-for-the-same-side-exalt")
        c.item.suffix.append(sm.Mod("mark-s", "junk", mark="bloodmark"))
        for bp_id in ("rare-clean-then-slam", "essence-desecrate-double-slam"):
            self.assertEqual(marks_goals(bp_id, c), ["add-wanted", "forge"])
        # every mark at once, side for side, fractured and not crafted
        st = sm.State.from_case(marks_case("mark-held-switch-off"))
        st.item.prefix[1] = sm.Mod("mark-p", "junk", mark="forgemark", grade="plain")
        st.targets = st.targets[:1]
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        choice, _ = sm.next_step(st, bp, sm.accounting(st))
        self.assertEqual(choice.step.id, "forge")
        after = sm.apply_hit(st, choice)
        self.assertEqual([(m.fractured, m.mark, m.crafted, m.role) for m in after.item.mods()],
                         [(False, None, False, "target"), (True, None, False, "junk"), (True, None, False, "junk")])
        self.assertIsNone(sm.next_step(after, bp, sm.accounting(after))[0])

    def test_a_fracturing_orb_neither_counts_nor_picks_a_mark(self):
        def state(*marks):
            st = sm.State.from_case(marks_case("mark-loss-one-in-six"))
            st.targets = (sm.Target("p1", "prefix", "base", None),)
            st.item.prefix = [sm.Mod("p1", "target", level=60), sm.Mod("a", "junk", level=50)]
            st.item.suffix = [sm.Mod("b", "junk", level=40)] + list(marks)
            return st
        mark = sm.Mod("mark-s", "junk", mark="bloodmark")
        three = state(mark)
        self.assertEqual(len(sm.fracturable(three)), 3)
        self.assertIn("3 modifiers it can fracture", sm.fracture_problem(three))
        # control: an ordinary fourth modifier makes the orb fit
        self.assertIsNone(sm.fracture_problem(state(sm.Mod("c", "junk", level=30))))
        # four beside a mark: it fits, and the mark is not in the pool
        four = state(sm.Mod("c", "junk", level=30), mark)
        self.assertIsNone(sm.fracture_problem(four))
        self.assertNotIn("mark-s", [m.alias for _, m in sm.fracturable(four)])

    def test_whittling_is_not_certain_beside_a_mark(self):
        c = marks_case("mark-loss-one-in-four")
        st = sm.State.from_case(c)
        self.assertIsNone(sm.whittle_certain(st, "prefix"))
        # control: an ordinary suffix of a known, higher level in its place
        st.item.suffix = [sm.Mod("junk-s1", "junk", level=70)]
        self.assertEqual(sm.whittle_certain(st, "prefix").alias, "junk-p3")
        # a route that would whittle beside a target at risk annuls instead
        for held, want in ((sm.Mod("m", "junk", mark="bloodmark"), ANNUL),
                           (sm.Mod("m", "junk", level=70), "chaos-orb")):
            risky = copy.deepcopy(case("rare-whittle-certain"))
            risky.item.suffix.append(held)
            self.assertEqual(first_pick(risky, "close-a-side").action.currency, want)

    def test_marks_cases_match_the_model(self):
        raw = json.loads(MARKS_CASES.read_text(encoding="utf-8"))
        self.assertEqual(raw["spec"], "docs/models/crafting-slots-spec.md")
        for c in sm.load_marks_cases():
            self.assertEqual(sorted(c.expect), sorted(MARK_BLUEPRINTS), c.id)
            for bp_id, bp in MARK_BLUEPRINTS.items():
                with self.subTest(case=c.id, blueprint=bp_id):
                    self.assertEqual(sm.plan(bp, c).record(), c.expect[bp_id])
        self.assertEqual(sm.marks_problems(), [])
        # control: a changed expectation is reported, by `check` too
        import tempfile
        bad = copy.deepcopy(raw)
        bad["cases"][0]["expect"]["rare-clean-then-slam"]["steps"][0]["currency"] = "bloodvial-of-sevira"
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "bad.json"
            path.write_text(json.dumps(bad), encoding="utf-8")
            self.assertEqual(len(sm.marks_problems(path)), 1)
            self.assertTrue(sm.check(CASES, marks_path=path))
            self.assertEqual(sm.check(CASES, marks_path=MARKS_CASES), [])


class LastResort(unittest.TestCase):
    """The last-resort mark and a Bloodforged target (spec §§ "The last-resort
    mark" and "A Bloodforged target")."""

    def test_last_resort_cases_match_the_model(self):
        raw = json.loads(LAST_RESORT_CASES.read_text(encoding="utf-8"))
        self.assertEqual(raw["spec"], "docs/models/crafting-slots-spec.md")
        for c in sm.load_marks_cases(LAST_RESORT_CASES):
            self.assertEqual(sorted(c.expect), sorted(MARK_BLUEPRINTS), c.id)
            for bp_id, bp in MARK_BLUEPRINTS.items():
                with self.subTest(case=c.id, blueprint=bp_id):
                    self.assertEqual(sm.plan(bp, c).record(), c.expect[bp_id])
            if c.offer is not None:
                self.assertEqual(sm.offers_computed(c), c.offer, c.id)
        self.assertEqual(sm.last_resort_problems(), [])
        # controls: a changed expectation and a changed offer are reported
        import tempfile
        bad = copy.deepcopy(raw)
        at = {c["id"]: c for c in bad["cases"]}
        at["last-resort-removal-could-take-target"]["expect"]["close-a-side"]["steps"][0]["marked"] = "p1"
        at["last-resort-switch-off-no-offer"]["offer"]["close-a-side"] = at["last-resort-switch-off"]["offer"][
            "close-a-side"]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "bad.json"
            path.write_text(json.dumps(bad), encoding="utf-8")
            self.assertEqual(len(sm.last_resort_problems(path)), 2)
            self.assertEqual(len(sm.check(CASES, last_resort_path=path)), 2)

    def test_last_resort_off_changes_no_recorded_case(self):
        # baseline: the older files record routes without the switch; off, no
        # case of any file marks as a last resort or awaits anything
        for c in load_cases() + sm.load_marks_cases():
            self.assertFalse(c.last_resort, c.id)
            for bp_id, bp in MARK_BLUEPRINTS.items():
                if bp_id not in c.expect:
                    continue
                with self.subTest(case=c.id, blueprint=bp_id):
                    got = sm.plan(bp, c).record()
                    self.assertEqual(got, c.expect[bp_id])
                    steps = record_steps(got)
                    self.assertNotIn("last-resort", {s["goal"] for s in steps})
                    self.assertFalse([s for s in steps if "awaits" in s])
        for c in reroll_cases().values():
            for bp_id, bp in sm.REROLL_BLUEPRINTS.items():
                with self.subTest(case=c.id, blueprint=bp_id):
                    self.assertTrue(sm._close(c.expect[bp_id], sm.plan(bp, c).reroll_record()))
        # and each last-resort case, switched off, is planned as the same
        # blueprint without the two steps plans it
        for c in last_resort_cases():
            for bp_id, bp in MARK_BLUEPRINTS.items():
                bare = copy.copy(bp)
                bare.steps = [s for s in bp.steps if s.id not in ("mark-last-resort", "fill-to-mark")]
                off = with_changes(c, last_resort=False)
                with self.subTest(case=c.id, off=bp_id):
                    self.assertEqual(sm.plan(bp, off).record(), sm.plan(bare, off).record())

    def test_last_resort_marks_an_unwanted_modifier_on_the_blocked_side(self):
        c = last_resort_case("last-resort-removal-could-take-target")
        bp = sm.BLUEPRINTS["rare-clean-then-slam"]
        step = sm.plan(bp, c).steps[0]
        self.assertEqual((step.record["goal"], step.record["side"], step.record["marked"], step.record["awaits"]),
                         ("last-resort", "prefix", "junk-p1", ["p3"]))
        # in its own slot; the target awaits it and blocks the side no more
        self.assertEqual([m.alias for m in step.after.item.prefix], ["p1", "mark-junk-p1", "p2"])
        self.assertEqual(list(sm.awaited(step.after)), ["p3"])
        self.assertTrue(step.accounting["prefix"].blocked)
        self.assertEqual((sm.accounting(step.after)["prefix"].need, sm.accounting(step.after)["prefix"].blocked),
                         (0, False))
        self.assertEqual([t.alias for t in sm.missing(step.after)], ["p3"])
        # the lost mark leaves the target simply missing, beside a free slot
        lost = copy.deepcopy(step.after)
        lost.item.prefix.pop(1)
        self.assertEqual(sm.awaited(lost), {})
        self.assertEqual((sm.accounting(lost)["prefix"].free, sm.accounting(lost)["prefix"].need), (1, 1))
        # the highest grade that fits, and never a vial, on either side
        for blocked, want in (((), "eternal-gold"), (("eternal-gold",), "auric-gold"), (FORGEMARKS, None)):
            for mirror in (False, True):
                other = mirrored(c) if mirror else c
                with self.subTest(blocked=blocked, mirror=mirror):
                    got = last_resort_steps(with_changes(other, blocked=ERASURES | set(blocked)))
                    self.assertEqual([s["currency"] for s in got], [want] if want else [])
        # a mark of the Upgrading kind can become nothing the craft names
        up = copy.deepcopy(step.after)
        up.item.prefix[1].grade = "upgrading"
        self.assertEqual(sm.awaited(up), {})
        # one mark is awaited by one target
        two = copy.deepcopy(step.after)
        two.item.prefix.pop(2)
        self.assertEqual(list(sm.awaited(two)), ["p2"])
        # a chaos reroll's swap that may take a target is a reason to mark
        swap = with_changes(c, targets=c.targets[:2] + (dataclasses.replace(
            c.targets[2], swap="essence-of-hysteria", swap_kind="corrupted-essence"),) + c.targets[3:],
            blocked=frozenset({ANNUL, "omen-of-whittling"}))
        off = sm.plan(MARK_BLUEPRINTS[REROLL], with_changes(swap, last_resort=False)).record()["steps"][0]
        self.assertEqual((off["currency"], off["placed"]), ("essence-of-hysteria", "lowest-loss"))
        self.assertEqual(marks_goals(REROLL, swap), ["last-resort", "forge"])
        # and the offer is what the switch would make next
        offer = sm.last_resort_offer(sm.State.from_case(with_changes(c, last_resort=False)), bp)
        self.assertEqual((offer.missed.alias, offer.currency, offer.awaits.alias), ("junk-p1", "eternal-gold", "p3"))
        self.assertIsNone(sm.last_resort_offer(sm.State.from_case(c), bp))

    def test_no_last_resort_while_a_certain_removal_fits(self):
        c = last_resort_case("last-resort-certain-removal-first")
        for bp_id in MARK_BLUEPRINTS:
            with self.subTest(blueprint=bp_id):
                self.assertNotIn("last-resort", marks_goals(bp_id, c))
        # an annulment that can take no target is one too
        junk = copy.deepcopy(last_resort_case("last-resort-removal-could-take-target"))
        junk.item.prefix = [sm.Mod(a, "junk", level=50) for a in ("a", "b", "c")]
        junk.targets = junk.targets[2:]
        self.assertEqual(marks_goals("rare-clean-then-slam", junk), ["remove-unwanted", "desecrate", "reveal"])
        # and Omen of Light on a desecrated non-target
        light = copy.deepcopy(last_resort_case("last-resort-removal-could-take-target"))
        light.item.prefix[1].desecrated = True
        self.assertEqual(marks_goals("rare-clean-then-slam", light)[0], "remove-desecrated")
        # control: with the whittle blocked nothing certain is left
        self.assertEqual(marks_goals("rare-clean-then-slam", with_changes(
            c, blocked=frozenset({"omen-of-whittling"})))[0], "last-resort")

    def test_no_last_resort_with_a_free_slot_and_an_add(self):
        for case_id in ("last-resort-free-slot-add-first", "last-resort-blocked-side-with-a-free-slot"):
            c = last_resort_case(case_id)
            for bp_id in MARK_BLUEPRINTS:
                with self.subTest(case=case_id, blueprint=bp_id):
                    self.assertNotIn("last-resort", marks_goals(bp_id, c))
        # control: the same blocked side with nothing left that adds to it
        self.assertEqual(first_pick(with_changes(c, blocked=ERASURES | set(sm.EXALTS + ("desecrate",))),
                                    "rare-clean-then-slam").step.goal, "last-resort")
        # an add on the other side is no way out for this one
        other_side = copy.deepcopy(last_resort_case("last-resort-removal-could-take-target"))
        other_side.targets += (sm.Target("s2", "suffix", "base", None, forge_pool=sm.FORGE_GRADES),)
        self.assertEqual(marks_goals("rare-clean-then-slam", other_side), ["last-resort", "add-wanted", "forge"])

    def test_a_target_already_hit_is_never_marked(self):
        seen = 0
        for c in last_resort_cases():
            aliases = {t.alias for t in c.targets}
            for bp_id in MARK_BLUEPRINTS:
                for s in last_resort_steps(c, bp_id):
                    seen += 1
                    with self.subTest(case=c.id, blueprint=bp_id):
                        self.assertNotIn(s["marked"], aliases)
        self.assertGreater(seen, 20)
        # a side with nothing else to give: targets, a mark, an unrevealed one
        c = last_resort_case("last-resort-removals-blocked")
        for held in (sm.Mod("x", "target", level=45), sm.Mod("x", "junk", mark="forgemark", grade="upgrading"),
                     sm.Mod("x", "junk", desecrated=True, unrevealed=True)):
            full = copy.deepcopy(c)
            full.item.prefix[1] = held
            if held.role == "target":
                full.targets += (sm.Target("x", "prefix", "base", None),)
            with self.subTest(held=held):
                self.assertEqual(sm.markable(sm.State.from_case(full), "prefix"), [])
                self.assertEqual(last_resort_steps(full), [])

    def test_a_forge_with_an_awaited_target_ends_done_or_failed(self):
        st = sm.State.from_case(last_resort_case("last-resort-forge-miss-fails"))
        got = dict(sm.forge_outcomes(st))
        self.assertEqual(list(got), ["done", "failed"])
        self.assertEqual([(m.alias, m.role, m.fractured) for m in got["done"].item.prefix],
                         [("p1", "target", False), ("p3", "target", True), ("p2", "target", False)])
        self.assertEqual(sm.missing(got["done"]), [])
        self.assertEqual([(m.role, m.fractured, m.mark) for m in got["failed"].item.prefix],
                         [("target", False, None), ("junk", True, None), ("target", False, None)])
        self.assertEqual([t.alias for t in sm.missing(got["failed"])], ["p3"])
        # nothing is left to do on what a miss leaves
        failed = with_changes(last_resort_case("last-resort-forge-miss-fails"), item=got["failed"].item)
        for bp_id, bp in MARK_BLUEPRINTS.items():
            with self.subTest(blueprint=bp_id):
                self.assertIn(sm.plan(bp, failed).kind, ("route-cannot-finish", "no-start-fits", "fractured-slot-used"))
        # the step says it, and the hit is the projection's
        step = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], last_resort_case("last-resort-forge-miss-fails")).steps[0]
        self.assertEqual((step.record["awaits"], step.record["miss"], sm.miss_kind(step)), (["p3"], "failed", "failed"))
        # with two awaited targets, one that does not come fails the craft
        two = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], last_resort_case("last-resort-two-marks-one-forge"))
        self.assertEqual(two.steps[-1].record["awaits"], ["p3", "s3"])
        self.assertEqual([len(sm.missing(s)) for _, s in sm.forge_outcomes(two.steps[-1].before)], [0, 2])
        # control: nothing awaited, one outcome, as without the rule
        plain = sm.State.from_case(marks_case("mark-held-switch-off"))
        plain.targets = plain.targets[:2]
        self.assertEqual([n for n, _ in sm.forge_outcomes(plain)], ["done"])
        # with the switch off the same item awaits nothing: the forge waits
        off = with_changes(last_resort_case("last-resort-forge-miss-fails"), last_resort=False)
        self.assertNotEqual(marks_goals("rare-clean-then-slam", off)[0], "forge")

    def test_a_bloodforged_target_is_marked_last_and_forged(self):
        c = last_resort_case("bloodforged-target-marked-last")
        route = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], c)
        goals = [s.record["goal"] for s in route.steps]
        self.assertEqual(goals, ["desecrate", "reveal", "last-resort", "forge"])
        self.assertEqual([t.alias for t in sm.missing(route.steps[2].before)], ["b1"])
        self.assertEqual(route.steps[3].record["awaits"], ["b1"])
        last = route.steps[3].after.item.suffix
        self.assertEqual([(m.alias, m.is_target, m.fractured) for m in last], [("b1", True, True)])
        # no step but the mark and the forge ever places it, on any route
        for each in last_resort_cases():
            for bp_id, bp in MARK_BLUEPRINTS.items():
                for ps in sm.plan(bp, each).walk():
                    before = {t.alias for t in sm.missing(ps.before)}
                    for after in ps.afters():
                        if "b1" in before - {t.alias for t in sm.missing(after)}:
                            self.assertEqual(ps.record["goal"], "forge", each.id)
        # an item that holds it, forged, has it hit
        held = with_changes(c, item=copy.deepcopy(route.steps[3].after.item))
        self.assertEqual(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], held).record(), {"complete": True, "steps": []})
        # beside another fractured modifier nothing reaches it
        broken = copy.deepcopy(last_resort_case("bloodforged-target-mark-and-forge"))
        broken.item.prefix[0].fractured = True
        self.assertEqual(sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], broken).kind, "route-cannot-finish")
        # a recovery mark leaves it the item's one Bloodmark
        miss = with_changes(marks_case("mark-wrong-reveal-suffix-vial"), last_resort=True)
        self.assertEqual(marks_goals("rare-clean-then-slam", miss)[0], "mark")
        miss.targets = miss.targets[:2] + miss.targets[3:] + (sm.Target("b1", "suffix", "bloodforged", None),)
        miss.item.suffix.pop(0)
        self.assertNotIn("mark", marks_goals("rare-clean-then-slam", miss))
        # an amulet's Bloodmark becomes only what its vial gives
        amulet = last_resort_case("bloodforged-target-one-vial-blocked")
        for vial, want in (("bloodvial-of-sevira", ["forge"]), ("bloodvial-of-rithva", None)):
            marked = copy.deepcopy(amulet)
            marked.item.suffix[1] = sm.Mod("mark-s", "junk", mark="bloodmark", vial=vial)
            got = sm.plan(sm.BLUEPRINTS["rare-clean-then-slam"], marked)
            with self.subTest(vial=vial):
                self.assertEqual(None if got.kind else [s.record["goal"] for s in got.steps], want)
        # the case reader refuses what no craft can hold
        target = {"alias": "b1", "side": "suffix", "pool": "bloodforged"}
        for bad in ([target, dict(target, alias="b2")], [dict(target, side="prefix")], [dict(target, essence="e")],
                    [dict(target, vials=["auric-gold"])], [dict(target, forge_pool=["plain"])],
                    [dict(target, vials=["bloodvial-of-sevira"])]):  # beside a Bloodmark with no vial named
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                sm.case_from_dict(dict(marked_dict(), targets=bad))
        sm.case_from_dict(dict(marked_dict(), targets=[target]))  # control
        sm.case_from_dict(dict(marked_dict(), targets=[dict(target, family="f")]))  # a family is allowed


LAST_RESORT_CASES = CASES.with_name("last-resort-cases.json")
# The steps the marks add at the end of a route that can mark.
MARKS_LAST = ("mark-last-resort", "fill-to-mark", "forge")
FORGEMARKS = frozenset(c for c, mark, *_ in sm.MARK_CURRENCIES if mark == sm.FORGEMARK)


def last_resort_cases():
    return sm.load_marks_cases(LAST_RESORT_CASES)


def last_resort_case(case_id):
    for c in last_resort_cases():
        if c.id == case_id:
            return c
    raise AssertionError(f"last-resort-cases.json has no case {case_id!r}")


def last_resort_steps(c, bp_id="rare-clean-then-slam"):
    """The route's last-resort mark steps, as recorded."""
    return [s for s in record_steps(sm.plan(MARK_BLUEPRINTS[bp_id], c).record()) if s["goal"] == "last-resort"]


def mirrored(c):
    """The case with its two sides swapped."""
    turned = copy.deepcopy(c)
    turned.item.prefix, turned.item.suffix = turned.item.suffix, turned.item.prefix
    turned.targets = tuple(dataclasses.replace(t, side=sm.other(t.side)) for t in turned.targets)
    return turned


MARKS_CASES = CASES.with_name("marks-cases.json")
MARK_AURIC = ("mark", "suffix", "auric-gold", [])
FORGE = ("forge", None, "forge", [])
BLOODMARK = {"alias": "m1", "role": "junk", "mark": "bloodmark"}
# The model's blueprints that carry the two steps (spec § "Marks as
# recovery", "Which blueprints carry the steps").
MARK_BLUEPRINTS = {**sm.BLUEPRINTS, REROLL: sm.REROLL_BLUEPRINTS[REROLL]}


def marks_case(case_id):
    for c in sm.load_marks_cases():
        if c.id == case_id:
            return c
    raise AssertionError(f"marks-cases.json has no case {case_id!r}")


def marks_goals(bp_id, c):
    return [s["goal"] for s in record_steps(sm.plan(MARK_BLUEPRINTS[bp_id], c).record())]


def marked_dict(prefixes=(), suffixes=(BLOODMARK,)):
    """A case as the file writes it: a rare ring with one Bloodmark."""
    return {"id": "t", "class": "Rings", "rarity": "rare", "item_level": 82, "prefixes": list(prefixes),
            "suffixes": list(suffixes), "targets": [{"alias": "p1", "side": "prefix"}]}


if __name__ == "__main__":
    unittest.main()
