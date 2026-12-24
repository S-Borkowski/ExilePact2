"""The slot model: how state-ordered crafting routes use an item's free slots.

Developer-only, stdlib only. Built from `docs/models/crafting-slots-spec.md`
alone (a gap the spec leaves is filled in the spec first, then here), and
held against the engine (`ch-engine`) through the shared case file
`apps/crafting-helper/crates/ch-engine/tests/items/slots/cases.json`, and
since 0.3.0 its reveal estimate through `reveal-odds.json` beside it:

    py -3 -m tools.crafting_helper.slot_model check [--cases FILE] [--reveal FILE] [--reroll FILE] [--chance FILE] [--marks FILE] [--last-resort FILE]
    py -3 -m tools.crafting_helper.slot_model show [--cases FILE] [--reveal FILE] [--reroll FILE] [--chance FILE] [--marks FILE] [--last-resort FILE]

`check` plans every case with the four v2 blueprints (and reads the listed
`fill-desecrate-exalt` for the baseline), computes every reveal case's
chance, plans every reroll case with the two chaos reroll blueprints,
solves every recorded chain and recommendation, plans every marks case and
every last-resort case with the four v2 blueprints and `chaos-reroll`, and
fails, naming each difference, when a result departs from its file. `show` prints what the model computes, for writing a new case; a
recorded expectation is never edited to match the model (a difference is a
spec or model defect).

What is here:

- the slot accounting (cap, mods, free, need, spare; blocked, reserved,
  closable, open) and what each currency and omen the v2 blueprints name
  does to the slots;
- the four v2 blueprints as rule lists (`BLUEPRINTS`), each with the
  not-established facts it relies on, the last-target desecration's steps
  among them, bound to `last-remaining` (made afresh on every item) and
  held to the case's `desecration_pool`;
- the next-step rules (certain removals first and Omen of Light waiting
  for a same-side exalt among them), the side
  rules, the `greater-omen`, `side-omen` and `lord-omen`
  placeholders (a target's lord read from the case), a side Exaltation
  omen left out beside a full side, the removal rules and the projection
  (`plan`), with the rejections in the spec's order;
- a reader for a listed blueprint, for the baselines only
  (`listed_first_step`);
- readers for the spec's facts table and its relied-on table;
- new in 0.3.0, the reveal's estimate (`reveal_chance`, the spec's "Reveal
  odds"), with its equal-weight switch `EXCLUSIVE_EQUAL_WEIGHT` and a
  reader for `reveal-odds.json` (`reveal_problems`, which `check` runs);
- new in 1.0.1, modifier families as abstract tags, a swap currency with
  its conflict value (`CONFLICT_VALUES`, every kind `refused`; the spec's
  "Swap currency and modifier conflicts"), the Fracturing Orb, the Chaos
  Orb reroll and the two chaos reroll blueprints (`REROLL_BLUEPRINTS`,
  "Chaos reroll"), safe swaps ("Safe swaps"), held to the engine through
  `reroll-cases.json`; and the route chain ("Route chance and expected
  uses"): `solve_chain` solves an absorbing chain exactly, `simulate_chain`
  runs it with a fixed seed to check that, and `recommend` compares two
  routes, held to the engine through `route-chance.json`;
- new in 1.0.2, a flux in state order (`FLUXES`, `FLUX_STEP`, the spec's
  "A flux in state order"): a case's modifiers and targets may name a
  plain `resistance`, and every v2 and chaos reroll blueprint carries one
  `convert` step before its `remove` (`remove-down`) step;
- new in 1.0.2, Regal, Alchemy and a plain Chaos Orb in state order
  (`REGAL_STEP`, `ALCHEMY_STEP`, `CHAOS_STEP`, the spec's "Regal, Alchemy
  and Chaos in state order"): `magic-augment-essence` regals after its
  essence and alchemises after its transmute, and `rare-clean-then-slam`
  and `close-a-side` end with a Chaos Orb add;
- new in 1.0.2, the level a reveal's ordinary draws take after a bone
  (`reveal_draw_level`, the spec's "Reveal odds": 40 after an Ancient
  bone, `ancient-bone-reveal-level`), held to the engine through
  `reveal-odds.json`'s `draw_levels`, which `reveal_problems` reads. The
  level moves q, an input of `reveal_chance`; the formula is unchanged;
- new on 2026-12-22, Forgemarks and Bloodmarks as recovery (`MARK_STEP`,
  `FORGE_STEP`, the spec's "Marks as recovery"): a case's modifier may be a
  mark, a case may turn the marks switch on, the four v2 blueprints and
  `chaos-reroll` mark a missed desecrated or crafted modifier and end at the
  bench, and a removal that may take a mark says the chance (`mark_loss`),
  held to the engine through `marks-cases.json`. Since 2026-12-23 a Greater
  currency needs item level 35 and a Perfect one 50 (`MARK_CURRENCIES`), and
  a bare Forgemark where the class's plain currency does not work has an
  unknown grade, which nothing awaits (`grade_known`);
- new for 1.0.5, the last-resort mark (`LAST_RESORT_STEP`, the spec's "The
  last-resort mark"): a second switch per case (`last_resort`), the awaited
  target (`awaited`), the forge's two outcomes (`forge_outcomes`) and the
  offer (`last_resort_offer`); and a Bloodforged target (`FILL_TO_MARK_STEP`,
  the spec's "A Bloodforged target"), marked last. Both are held to the
  engine through `last-resort-cases.json`. Which Forgemark grades hold a
  target and which vials give one a case says (`forge_pool`, `vials`): the
  model has no pools. A Bloodforged target's `family` is the case's too
  (absent: it shares none), an abstract tag as any other target's: the forge
  cannot give the target beside a modifier of it, so the one such suffix is
  the one marked, and one the mark cannot take off leaves no route
  (`bloodforged_family_problem`);
- new for 1.0.7, the safe swap with a Crystallisation omen (`SWAP_STEP`'s
  second action and its side rule `safe`, `swap_safe_side`; the spec's "Safe
  swaps", "With a Crystallisation omen"): named where only the omen keeps
  the removal off every target, the target still landing on its own side,
  held to the engine through `reroll-cases.json`. Neither alternative is
  taken where its removal has only an unrevealed modifier to take, nor the
  omen where it would keep the removal to a side with one
  (`swap_on_unrevealed`; the engine's tests use the same items);
- new for 1.0.7 too, a target only an essence or alloy adds (pool
  `ESSENCE_ONLY`, `crafted_place_kept_for`; the spec's "A target only an
  essence or alloy adds"), and the whittle with an Erasure omen or past a
  fractured lowest level (`REMOVE`'s second action, `whittle_certain`; the
  spec's "Removals"), both held to the engine through `cases.json`;
- new for 1.0.7 as well, the Catalysing slam (`catalysing_slams`, the spec's
  "Catalysing Exaltation in state order"): a case turns it on for one orb
  grade (`catalysing`) and a target names the catalyst whose tag its modifier
  has (`catalyst`), as the model has no pools. `catalyst_count` is the
  average number of catalysts one slam spends at an item level, and
  `cheapest_catalysing` the choice between the plans of one route. All three
  are held to the engine through `catalysing-cases.json`.

The model has no spawn weights and no floors: a case gives a chain's
chances; the rest are the engine's (the spec's "Not covered").
"""
from __future__ import annotations

import argparse
import copy
import json
import math
import random
import re
import sys
import tomllib
from dataclasses import dataclass, field
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "docs" / "models" / "crafting-slots-spec.md"
CASES = ROOT / "apps" / "crafting-helper" / "crates" / "ch-engine" / "tests" / "items" / "slots" / "cases.json"
REVEAL_ODDS = CASES.with_name("reveal-odds.json")
REROLL_CASES = CASES.with_name("reroll-cases.json")
ROUTE_CHANCE = CASES.with_name("route-chance.json")
MARKS_CASES = CASES.with_name("marks-cases.json")
LAST_RESORT_CASES = CASES.with_name("last-resort-cases.json")
CATALYSING_CASES = CASES.with_name("catalysing-cases.json")
# A recorded reveal chance matches the model's within this.
REVEAL_TOLERANCE = 1e-9
# A recorded chain value matches the exact solution within this.
CHAIN_TOLERANCE = 1e-9
# Over this many states a route's chance is unknown (spec § "Route chance
# and expected uses").
STATE_CAP = 1000
# The seeded simulation that checks the exact solution: its seed and tries,
# and how many standard errors the exact value may lie from its estimate.
SIM_SEED = 20261217
SIM_TRIES = 20000
SIM_ERRORS = 4
# One simulated attempt stops after this many steps (a safety net; every
# recorded chain ends long before it).
SIM_STEP_LIMIT = 100000
# A route chance's label, weakest first (spec § "Route chance and expected
# uses"): a route carries the weakest of its steps'.
CHAIN_LABELS = ("unknown", "estimate", "simulator-weights", "pre-1.0-weights", "poe2db-weights")
# What a swap currency does when the item already holds a modifier of its
# modifier's family, per kind (spec § "Swap currency and modifier
# conflicts"). Shipped: refused for every kind (`swap-family-refused`,
# simulator); forced only through a value a test or a case supplies.
CONFLICT_VALUES = {
    "perfect-essence": "refused",
    "corrupted-essence": "refused",
    "alloy": "refused",
    "liquid-emotion": "refused",
}
CONFLICTS = ("refused", "forced")
# The reveal's estimate takes a class's exclusive modifiers as equally
# likely (`exclusive-weights-unknown`, a reversible default). Off, an aimed
# exclusive modifier makes the estimate unknown; the engine has a twin.
EXCLUSIVE_EQUAL_WEIGHT = True
# The listed blueprint the baselines read: the engine's test copy once it
# exists, the shipped file before it does.
LISTED_PATHS = (
    ROOT / "apps" / "crafting-helper" / "crates" / "ch-engine" / "tests" / "items" / "gear"
    / "fill-desecrate-exalt" / "fill-desecrate-exalt.toml",
    ROOT / "apps" / "crafting-helper" / "blueprints" / "fill-desecrate-exalt.toml",
)

PREFIX, SUFFIX = "prefix", "suffix"
SIDES = (PREFIX, SUFFIX)
CAPS = {"normal": 0, "magic": 1, "rare": 3}
RARE_CAP = 3
STEP_CAP = 16
# Each source names the day it was read: fetched (a page) or reviewed (one
# an issue records, maxroll's crafting guide in #35).
FETCHED = re.compile(r"\b(?:fetched|reviewed) \d{4}-\d{2}-\d{2}\b")
LABELS = ("measured", "documented", "simulator", "not established", "refuted")

EXALTS = ("exalted-orb", "greater-exalted-orb", "perfect-exalted-orb")
AUGMENTS = ("orb-of-augmentation", "greater-orb-of-augmentation", "perfect-orb-of-augmentation")
TRANSMUTES = ("orb-of-transmutation", "greater-orb-of-transmutation", "perfect-orb-of-transmutation")
ESSENCE_FAMILIES = (
    "the-body", "the-mind", "enhancement", "insulation", "thawing", "grounding",
    "ruin", "the-infinite", "abrasion", "flames", "ice", "electricity", "battle",
    "seeking", "alacrity", "haste", "sorcery", "command", "opulence",
)
# Lesser, plain and Greater per family, cheapest first: the list
# `fill-desecrate-exalt` names (Perfect and corrupted essences are out).
ESSENCES = tuple(f"{g}essence-of-{f}" for f in ESSENCE_FAMILIES for g in ("lesser-", "", "greater-"))
ANNUL = "orb-of-annulment"
CHAOS = "chaos-orb"
CHAOS_GRADES = ("chaos-orb", "greater-chaos-orb", "perfect-chaos-orb")
REGALS = ("regal-orb", "greater-regal-orb", "perfect-regal-orb")
ALCHEMY = "orb-of-alchemy"
FRACTURE = "fracturing-orb"
DESECRATE = "desecrate"
REVEAL = "reveal"
# The safe swap's placeholder: it resolves to the swap currency of the
# target the swap aims at (spec § "Safe swaps").
SWAP = "swap"
# The marks' placeholders (spec § "Marks as recovery"): `mark` resolves to
# the mark currency that fits the modifier; `forge` is the Forgemaster's
# Bench, no catalogue item.
MARK = "mark"
FORGE = "forge"
FORGEMARK, BLOODMARK = "forgemark", "bloodmark"
MARK_KINDS = (FORGEMARK, BLOODMARK)
# A Forgemark's grades a route may place, lowest first, and the one a copied
# line may name beside them, which no route places and whose result is unknown.
FORGE_GRADES = ("plain", "greater", "perfect")
UPGRADING = "upgrading"
# A Bloodforged target's pool (spec § "A Bloodforged target").
BLOODFORGED = "bloodforged"
# The pool of a target only an essence or alloy adds (spec § "A target only an
# essence or alloy adds"): its swap currency is its only way on.
ESSENCE_ONLY = "essence"
# The four fluxes (spec § "A flux in state order", `flux-one-random`): the
# plain resistance each makes and the ones it converts, in the order a
# `convert` step lists them.
FLUXES = {
    "blazing-flux": ("fire", ("cold", "lightning")),
    "chilling-flux": ("cold", ("fire", "lightning")),
    "crackling-flux": ("lightning", ("fire", "cold")),
    "void-flux": ("chaos", ("fire", "cold", "lightning")),
}
RESISTANCES = ("fire", "cold", "lightning", "chaos")
# The grades with a minimum modifier level (`currency-min-level`); on a
# jewel one is passed over, and the plain orb named (spec § "Chaos reroll").
MIN_LEVEL_GRADES = frozenset(
    c for c in EXALTS + AUGMENTS + TRANSMUTES + CHAOS_GRADES + REGALS
    if c.startswith(("greater-", "perfect-")))
JEWELS = "Jewels"

GREATER = "omen-of-greater-exaltation"
WHITTLING = "omen-of-whittling"
LIGHT = "omen-of-light"
CATALYSING = "omen-of-catalysing-exaltation"
# The catalysts by the modifier tag each one's quality favours, in catalogue
# order: jewellery's, then their refined twins, a jewel's (spec § "Catalysing
# Exaltation in state order").
CATALYST_TAGS = {
    "flesh-catalyst": "life", "neural-catalyst": "mana", "carapace-catalyst": "defences",
    "uul-netols-catalyst": "physical", "xophs-catalyst": "fire", "tuls-catalyst": "cold",
    "eshs-catalyst": "lightning", "chayulas-catalyst": "chaos", "reaver-catalyst": "attack",
    "sibilant-catalyst": "caster", "skittering-catalyst": "speed", "adaptive-catalyst": "attribute",
    "necrotic-catalyst": "minion",
}
CATALYST_TAGS |= {f"refined-{c}": tag for c, tag in CATALYST_TAGS.items()}
# The classes a general route uses catalysts on.
CATALYST_CLASSES = ("Amulets", "Rings")
# The average number of catalysts from 0% to 20% quality, by the item level it
# was counted at (`catalyst-quality-per-use`).
CATALYST_COUNTS = ((1, 1.0), (20, 2.0), (40, 3.0), (60, 7.0), (75, 10.0), (82, 16.8), (100, 16.9))
ECHOES = "omen-of-abyssal-echoes"
SIDE_OMENS = {
    "exalt": {PREFIX: "omen-of-sinistral-exaltation", SUFFIX: "omen-of-dextral-exaltation"},
    "annul": {PREFIX: "omen-of-sinistral-annulment", SUFFIX: "omen-of-dextral-annulment"},
    "desecrate": {PREFIX: "omen-of-sinistral-necromancy", SUFFIX: "omen-of-dextral-necromancy"},
    # the side its removal comes from, not the side its modifier lands on
    "swap": {PREFIX: "omen-of-sinistral-crystallisation", SUFFIX: "omen-of-dextral-crystallisation"},
    # beside Omen of Whittling only (`whittling-with-erasure`): the side the
    # removal comes from; what the orb adds is not held to it
    "chaos": {PREFIX: "omen-of-sinistral-erasure", SUFFIX: "omen-of-dextral-erasure"},
}
REMOVALS = ("remove-unwanted", "remove-desecrated", "remove-down")
# A desecrated modifier's lord to the omen that guarantees one of its
# modifiers (spec § "`lord-omen`").
LORD_OMENS = {
    "ulaman": "omen-of-the-sovereign",
    "amanamu": "omen-of-the-liege",
    "kurgal": "omen-of-the-blackblooded",
}
# The classes a lord's omen works on (`lord-omen-classes`): the jawbone
# classes but Quivers, and Amulets and Rings; the swords, Daggers and Traps
# since the game's patch 1.0.1.
LORD_CLASSES = (
    "Wands", "One Hand Maces", "Sceptres", "Spears", "Bows", "Staves",
    "Two Hand Maces", "Quarterstaves", "Crossbows", "Talismans", "Amulets", "Rings",
    "One Hand Swords", "Two Hand Swords", "Daggers", "Traps",
)

# Every equipment class `fill-desecrate-exalt` names, its Shields as the three
# classes 1.0 split them into: the classes the v2 blueprints named before
# 1.0.2. 1.0's new weapon classes are not here: 1.0.2 added them (that a
# jawbone covers them is documented, `jawbone-new-weapons`).
EQUIPMENT_CLASSES = (
    "Gloves", "Boots", "Helmets", "Body Armours", "Tower Shields",
    "Crest Shields", "Targes", "Quivers",
    "Bucklers", "Foci", "Wands", "One Hand Maces", "Sceptres", "Spears",
    "Bows", "Staves", "Two Hand Maces", "Quarterstaves", "Crossbows",
    "Talismans", "Belts", "Amulets", "Rings",
)
# Every class the helper covers, 1.0's new weapon classes and jewels
# included: the chaos reroll blueprints name all 28 (spec § "Chaos reroll"),
# and since 1.0.2 so do the v2 blueprints.
ALL_CLASSES = EQUIPMENT_CLASSES + (
    "One Hand Swords", "Daggers", "Two Hand Swords", "Traps", JEWELS,
)

# The mark currencies, in the order a recovery mark tries them (spec § "Marks
# as recovery", "Which mark currency fits"): id, the mark's kind, its grade (a
# Forgemark's), classes, lowest and highest item level (None: no limit).
MARK_ARMOUR = ("Gloves", "Boots", "Helmets", "Body Armours", "Tower Shields", "Crest Shields", "Targes",
               "Bucklers", "Foci")
MARK_JEWELLERY = ("Amulets", "Rings")
MARK_WEAPONS = tuple(c for c in ALL_CLASSES if c not in MARK_ARMOUR + MARK_JEWELLERY + ("Belts", JEWELS))
MARK_CURRENCIES = tuple(
    (currency, FORGEMARK, grade, classes, low, high)
    for classes, currencies in (
        (MARK_WEAPONS, ("crimson-iron", "sanguine-iron", "sovereign-iron")),
        (MARK_ARMOUR + ("Belts",), ("scarlet-hide", "incurable-hide", "undying-hide")),
        (MARK_JEWELLERY, ("vermilion-gold", "auric-gold", "eternal-gold")))
    for currency, grade, low, high in zip(currencies, FORGE_GRADES, (None, 35, 50), (64, None, None))
) + (
    ("raw-bloodstone", FORGEMARK, "plain", (JEWELS,), None, None),
    ("bloodvial-of-komaki", BLOODMARK, None,
     tuple(c for c in MARK_WEAPONS if c not in ("Quivers", "Sceptres")), 65, None),
    ("bloodvial-of-eldra", BLOODMARK, None, ("Body Armours", "Boots", "Gloves", "Helmets"), 65, None),
    ("bloodvial-of-rithva", BLOODMARK, None, MARK_JEWELLERY, 65, None),
    ("bloodvial-of-sevira", BLOODMARK, None, ("Amulets", "Belts"), 65, None),
)
VIALS = tuple(c for c, mark, *_ in MARK_CURRENCIES if mark == BLOODMARK)


def other(side):
    return SUFFIX if side == PREFIX else PREFIX


def kind(currency):
    """What a currency id does, in the model's terms."""
    if currency in EXALTS:
        return "exalt"
    if currency in AUGMENTS:
        return "augment"
    if currency in TRANSMUTES:
        return "transmute"
    if currency in REGALS:
        return "regal"
    if currency == ALCHEMY:
        return "alchemy"
    if currency in ESSENCES:
        return "essence"
    if currency == ANNUL:
        return "annul"
    if currency in CHAOS_GRADES:
        return "chaos"
    if currency == FRACTURE:
        return "fracture"
    if currency == SWAP:
        return "swap"
    if currency in FLUXES:
        return "flux"
    if currency == DESECRATE:
        return "desecrate"
    if currency == REVEAL:
        return "reveal"
    if currency in (MARK, FORGE):
        return currency
    raise ValueError(f"the model does not know the currency {currency!r}")


def omen_side(omen):
    """The side a Sinistral or Dextral omen restricts to, else None."""
    for by_side in SIDE_OMENS.values():
        for side, name in by_side.items():
            if name == omen:
                return side
    return None


# --- the item -------------------------------------------------------------


@dataclass
class Mod:
    alias: str
    role: str  # "target", "junk" or "filler" (a projected non-target)
    fractured: bool = False
    desecrated: bool = False
    unrevealed: bool = False
    level: int | None = None
    waits_for: str | None = None  # an unrevealed modifier's bound target
    # An abstract family tag (`family-excludes`); None shares no family.
    family: str | None = None
    crafted: bool = False
    # A plain resistance's type (one of RESISTANCES); None for any other
    # modifier (spec § "A flux in state order").
    resistance: str | None = None
    # A Forgemark or Bloodmark (one of MARK_KINDS; spec § "Slot accounting"):
    # a non-target with no family and no known level. None once forged. A
    # Forgemark's grade (one of FORGE_GRADES or UPGRADING), a Bloodmark's vial.
    mark: str | None = None
    grade: str | None = None
    vial: str | None = None

    @property
    def is_target(self):
        return self.role == "target" and not self.unrevealed


@dataclass
class Item:
    rarity: str
    prefix: list
    suffix: list

    def side(self, side):
        return self.prefix if side == PREFIX else self.suffix

    def mods(self):
        return self.prefix + self.suffix

    def placed(self):
        return [(s, m) for s in SIDES for m in self.side(s)]


@dataclass(frozen=True)
class Target:
    alias: str
    side: str
    pool: str  # "base", "desecrated", "bloodforged" or "essence"
    essence: str | None
    # A desecrated-pool target's lord (a key of LORD_OMENS), when every tier
    # of its modifier names the same one; None otherwise.
    lord: str | None = None
    # Its family tag, and the swap currency that adds it with the kind of
    # that currency (a key of CONFLICT_VALUES), when one does.
    family: str | None = None
    swap: str | None = None
    swap_kind: str | None = None
    # A plain resistance target's type (one of RESISTANCES), else None.
    resistance: str | None = None
    # The Forgemark grades whose pool on its side holds it at its floor (none
    # for a target from another pool), and the vials that give a Bloodforged
    # one, the preferred first (None: the class's).
    forge_pool: tuple = ()
    vials: tuple | None = None
    # The catalyst whose tag its modifier has (a key of CATALYST_TAGS), the
    # one the engine would pick for it; None: no catalyst favours it.
    catalyst: str | None = None


@dataclass
class Case:
    id: str
    cls: str
    item: Item
    targets: tuple
    blocked: frozenset
    hardest: str | None
    expect: dict
    listed: dict | None = None
    about: str = ""
    # The sides on which the class has a desecrated modifier at the item's
    # level (the last-target desecration's pool condition).
    desecration_pool: frozenset = frozenset(SIDES)
    # The item's rare limit per side (absent: 3 and 3), and the conflict
    # value its swaps run under (absent: each kind's CONFLICT_VALUES).
    limits: dict | None = None
    conflict: str | None = None
    # The craft's marks switch, the item's level (None: not known), the
    # craft's last-resort switch, and the recorded offer per blueprint (spec
    # §§ "Marks as recovery" and "The last-resort mark").
    marks: bool = False
    item_level: int | None = None
    last_resort: bool = False
    offer: dict | None = None
    # The craft's Catalysing switch: off (None) or one of EXALTS (spec
    # § "Catalysing Exaltation in state order").
    catalysing: str | None = None


def _mod_from_dict(d):
    role = d["role"]
    if role not in ("target", "junk"):
        raise ValueError(f"modifier {d['alias']!r}: role {role!r} is not target or junk")
    if d.get("resistance") not in (None,) + RESISTANCES:
        raise ValueError(f"modifier {d['alias']!r}: resistance {d['resistance']!r}")
    if d.get("mark") is not None:
        if d["mark"] not in MARK_KINDS:
            raise ValueError(f"modifier {d['alias']!r}: mark {d['mark']!r} is not one of {MARK_KINDS}")
        held = [k for k in ("fractured", "desecrated", "unrevealed", "crafted", "level", "waits_for", "family",
                            "resistance") if d.get(k)]
        if role != "junk" or held:
            raise ValueError(f"modifier {d['alias']!r}: a mark is a non-target with none of {held or ['a target']}")
    grade, vial = d.get("grade"), d.get("vial")
    if (d.get("mark") == FORGEMARK) != (grade is not None) or grade not in (None, UPGRADING) + FORGE_GRADES:
        raise ValueError(f"modifier {d['alias']!r}: grade {grade!r}")
    if vial is not None and (d.get("mark") != BLOODMARK or vial not in VIALS):
        raise ValueError(f"modifier {d['alias']!r}: vial {vial!r}")
    return Mod(
        alias=d["alias"], role=role,
        fractured=bool(d.get("fractured", False)),
        desecrated=bool(d.get("desecrated", False)),
        unrevealed=bool(d.get("unrevealed", False)),
        level=d.get("level"),
        waits_for=d.get("waits_for"),
        family=d.get("family"),
        crafted=bool(d.get("crafted", False)),
        resistance=d.get("resistance"),
        mark=d.get("mark"),
        grade=grade,
        vial=vial,
    )


def _target_from_dict(t):
    pool = t.get("pool", "base")
    if "forge_pool" in t and pool != "base":
        raise ValueError(f"target {t['alias']!r}: a {pool} target is in no Forgemark's pool")
    vials = t.get("vials")
    if vials is not None and (pool != BLOODFORGED or not vials or not set(vials) <= set(VIALS)):
        raise ValueError(f"target {t['alias']!r}: vials {vials!r}")
    forge_pool = tuple(t.get("forge_pool", FORGE_GRADES if pool == "base" else ()))
    if not set(forge_pool) <= set(FORGE_GRADES):
        raise ValueError(f"target {t['alias']!r}: forge_pool {forge_pool!r}")
    if pool == BLOODFORGED and (t["side"] != SUFFIX or any(
            t.get(k) for k in ("essence", "lord", "swap", "resistance"))):
        raise ValueError(f"target {t['alias']!r}: a Bloodforged target is a suffix only a Bloodmark and the forge place")
    if pool == ESSENCE_ONLY and (not t.get("swap") or any(t.get(k) for k in ("essence", "lord", "resistance"))):
        raise ValueError(f"target {t['alias']!r}: a target only an essence or alloy adds names its `swap` currency "
                         "and nothing else that places it")
    if t.get("catalyst") not in (None, *CATALYST_TAGS):
        raise ValueError(f"target {t['alias']!r}: catalyst {t['catalyst']!r}")
    return Target(t["alias"], t["side"], pool, t.get("essence"), t.get("lord"), t.get("family"), t.get("swap"),
                  t.get("swap_kind"), t.get("resistance"), forge_pool, tuple(vials) if vials else None,
                  t.get("catalyst"))


def case_from_dict(d):
    if d["rarity"] not in CAPS:
        raise ValueError(f"case {d['id']!r}: rarity {d['rarity']!r}")
    targets = tuple(_target_from_dict(t) for t in d["targets"])
    if sum(1 for t in targets if t.pool == BLOODFORGED) > 1:
        raise ValueError(f"case {d['id']!r}: an item holds one Bloodmark, so one Bloodforged target")
    only = [t.alias for t in targets if t.pool == ESSENCE_ONLY]
    if len(only) > 1:
        raise ValueError(f"case {d['id']!r}: an item holds one crafted modifier, so one target only an essence "
                         "or alloy adds")
    if d.get("hardest") in only and only:
        raise ValueError(f"case {d['id']!r}: `hardest` never names a target only an essence or alloy adds")
    for t in targets:
        if t.side not in SIDES or t.pool not in ("base", "desecrated", BLOODFORGED, ESSENCE_ONLY):
            raise ValueError(f"case {d['id']!r}: target {t}")
        if t.resistance not in (None,) + RESISTANCES:
            raise ValueError(f"case {d['id']!r}: target {t.alias!r} has resistance {t.resistance!r}")
        if t.lord is not None and (t.pool != "desecrated" or t.lord not in LORD_OMENS):
            raise ValueError(f"case {d['id']!r}: target {t.alias!r} has lord {t.lord!r}")
        if (t.swap is None) != (t.swap_kind is None) or (
                t.swap_kind is not None and t.swap_kind not in CONFLICT_VALUES):
            raise ValueError(f"case {d['id']!r}: target {t.alias!r} swap {t.swap!r} of kind {t.swap_kind!r}")
    pool = frozenset(d.get("desecration_pool", SIDES))
    if not pool <= set(SIDES):
        raise ValueError(f"case {d['id']!r}: desecration_pool {sorted(pool)}")
    limits = d.get("limits")
    if limits is not None and (set(limits) != set(SIDES)
                               or not all(isinstance(v, int) and 0 <= v <= RARE_CAP + 1
                                          for v in limits.values())):
        raise ValueError(f"case {d['id']!r}: limits {limits!r}")
    conflict = d.get("conflict")
    if conflict is not None and conflict not in CONFLICTS:
        raise ValueError(f"case {d['id']!r}: conflict {conflict!r} is not one of {CONFLICTS}")
    if d.get("catalysing") not in (None, *EXALTS):
        raise ValueError(f"case {d['id']!r}: catalysing {d['catalysing']!r} is not one of {EXALTS}")
    item = Item(d["rarity"], [_mod_from_dict(m) for m in d["prefixes"]],
                [_mod_from_dict(m) for m in d["suffixes"]])
    # what no item can hold (`bench-mark-limits`)
    marks = [(s, m) for s, m in item.placed() if m.mark]
    if marks and any(m.fractured for m in item.mods()):
        raise ValueError(f"case {d['id']!r}: a mark beside a fractured modifier")
    blood = [s for s, m in marks if m.mark == BLOODMARK]
    if len(blood) > 1 or PREFIX in blood:
        raise ValueError(f"case {d['id']!r}: an item holds one Bloodmark, a suffix")
    # which vial made it decides what it can become, so it may not be left out
    # where a target reads it
    if any(m.mark == BLOODMARK and m.vial is None for _, m in marks) and any(t.vials for t in targets):
        raise ValueError(f"case {d['id']!r}: a Bloodmark beside a target with `vials` names its vial")
    return Case(
        id=d["id"], cls=d["class"],
        item=item,
        targets=targets,
        blocked=frozenset(d.get("blocked", [])),
        hardest=d.get("hardest"),
        expect=d.get("expect", {}),
        listed=d.get("listed"),
        about=d.get("about", ""),
        desecration_pool=pool,
        limits=dict(limits) if limits is not None else None,
        conflict=conflict,
        marks=bool(d.get("marks", False)),
        item_level=d.get("item_level"),
        last_resort=bool(d.get("last_resort", False)),
        offer=d.get("offer"),
        catalysing=d.get("catalysing"),
    )


def load_cases(path=CASES):
    raw = json.loads(Path(path).read_text(encoding="utf-8"))
    return [case_from_dict(c) for c in raw["cases"]]


@dataclass
class State:
    """The item as it stands, the craft's targets and the route's bindings."""
    item: Item
    targets: tuple
    blocked: frozenset
    hardest_alias: str | None = None
    bindings: dict = field(default_factory=dict)
    fillers: int = 0
    desecration_pool: frozenset = frozenset(SIDES)
    cls: str = ""
    limits: dict | None = None
    conflict: str | None = None
    marks: bool = False
    item_level: int | None = None
    last_resort: bool = False
    catalysing: str | None = None

    @classmethod
    def from_case(cls, case):
        return cls(copy.deepcopy(case.item), case.targets, case.blocked, case.hardest,
                   desecration_pool=case.desecration_pool, cls=case.cls,
                   limits=case.limits, conflict=case.conflict, marks=case.marks,
                   item_level=case.item_level, last_resort=case.last_resort, catalysing=case.catalysing)


def rare_cap(state, side):
    """The side's limit on a rare: the item's own (a rare jewel's 2, a base
    implicit's change), else 3 (spec § "Slot accounting")."""
    return state.limits[side] if state.limits else RARE_CAP


def slot_cap(state, rarity, side):
    return rare_cap(state, side) if rarity == "rare" else CAPS[rarity]


def present(state):
    return {m.alias for m in state.item.mods() if m.is_target}


def missing(state):
    have = present(state)
    return [t for t in state.targets if t.alias not in have]


def ordinary_missing(state):
    """The missing targets something other than a Bloodmark can place."""
    return [t for t in missing(state) if t.pool != BLOODFORGED]


def bloodforged_missing(state):
    return next((t for t in missing(state) if t.pool == BLOODFORGED), None)


def marks_on(state):
    """(side, modifier) for every Forgemark and Bloodmark on the item."""
    return [(s, m) for s, m in state.item.placed() if m.mark]


def take_order(pairs):
    """(side, modifier) pairs in the order a removal's one projected take is
    chosen from: the item's, then the projected fillers, then the marks
    (spec §§ "Projection" and "Marks as recovery")."""
    return sorted(pairs, key=lambda p: 2 if p[1].mark else 1 if p[1].role == "filler" else 0)


# --- awaited targets (spec § "Slot accounting", "Awaited") ----------------


def class_vials(state):
    """The Bloodvials that name the item's class, in catalogue order."""
    return tuple(c for c, kind_, _, classes, _, _ in MARK_CURRENCIES if kind_ == BLOODMARK and state.cls in classes)


def forge_holds(state, target, grade, gone=None):
    """Whether the forge pool of a Forgemark of `grade` on the target's side
    holds the target, with the modifier `gone` no longer on the item: the
    case's grades, and no other modifier of the target's family
    (`forgemark-ordinary-pool`, `family-excludes`)."""
    return grade in target.forge_pool and not any(
        m.family is not None and m.family == target.family for m in state.item.mods() if m is not gone)


def vial_gives(mark, target):
    """Whether the mark is a Bloodmark whose vial gives the Bloodforged target."""
    return mark.mark == BLOODMARK and (target.vials is None or mark.vial in target.vials)


def family_on_item(state, target):
    """The modifiers on the item that share the target's family, in the
    item's order."""
    return [m for m in state.item.mods() if m.family is not None and m.family == target.family]


def family_target(state, target):
    """Another target of the target's family, or None: one item never holds
    both (`family-excludes`)."""
    return next((t for t in state.targets
                 if t.alias != target.alias and t.family is not None and t.family == target.family), None)


def level_fits(state, low, high):
    """Whether the item's level is within a mark currency's limits: an unknown
    level fits none that has a limit."""
    if state.item_level is None:
        return low is None and high is None
    return (low is None or state.item_level >= low) and (high is None or state.item_level <= high)


def grade_known(state, mark):
    """Whether a Forgemark's line says its grade (spec § "Marks as recovery",
    "A grabbed mark"): the bare line, read as the plain grade, does not where
    the class's plain currency does not work."""
    return mark.grade != "plain" or any(
        level_fits(state, low, high) for _, kind_, grade, classes, low, high in MARK_CURRENCIES
        if kind_ == FORGEMARK and grade == "plain" and state.cls in classes)


def can_become(state, mark, target):
    """Whether the mark can become the target at the forge. A Bloodforged one
    not while another modifier on the item, or another target, shares its
    family (`family-excludes`)."""
    if target.pool == BLOODFORGED:
        return (vial_gives(mark, target) and not family_on_item(state, target)
                and family_target(state, target) is None)
    return mark.mark == FORGEMARK and grade_known(state, mark) and forge_holds(state, target, mark.grade)


def awaited(state):
    """Each awaited target's alias with the mark it awaits (spec § "Slot
    accounting"): marks and targets matched one to one, a target awaited when
    a mark can still be found for it and every one awaited before it. Empty
    with last resort off."""
    if not state.last_resort:
        return {}
    marks = marks_on(state)
    held = {}  # index in `marks` -> target

    def find(target, seen):
        for i, (side, m) in enumerate(marks):
            if i in seen or side != target.side or not can_become(state, m, target):
                continue
            seen.add(i)
            if i not in held or find(held[i], seen):
                held[i] = target
                return True
        return False

    for t in missing(state):
        find(t, set())
    mark_of = {t.alias: marks[i][1] for i, t in held.items()}
    return {t.alias: mark_of[t.alias] for t in missing(state) if t.alias in mark_of}


def to_place(state):
    """The missing targets that still ask for a slot: neither awaited nor
    Bloodforged."""
    waits = awaited(state)
    return [t for t in ordinary_missing(state) if t.alias not in waits]


# --- slot accounting (spec § "Slot accounting") ---------------------------


@dataclass(frozen=True)
class SideNumbers:
    side: str
    cap: int
    mods: int
    free: int
    need: int
    spare: int
    blocked: bool
    reserved: bool
    closable: bool
    open: bool


def removable(mod):
    """What a removal step may aim at: a non-target that is not fractured,
    unrevealed or desecrated (a projected filler is one)."""
    return not mod.is_target and not mod.fractured and not mod.unrevealed and not mod.desecrated


def accounting(state):
    item = state.item
    miss = to_place(state)
    raw = {}
    for s in SIDES:
        side_cap = slot_cap(state, item.rarity, s)
        mods = item.side(s)
        free = side_cap - len(mods)
        side_missing = [t.alias for t in miss if t.side == s]
        need = len(side_missing)
        need -= sum(1 for m in mods if m.unrevealed and m.waits_for in side_missing)
        if item.rarity == "magic":
            need = min(need, side_cap - sum(1 for m in mods if m.is_target))
        need = max(need, 0)
        raw[s] = (side_cap, len(mods), free, need)
    out = {}
    for s in SIDES:
        cap, n, free, need = raw[s]
        spare = free - need
        out[s] = SideNumbers(
            side=s, cap=cap, mods=n, free=free, need=need, spare=spare,
            blocked=spare < 0 and any(removable(m) for m in item.side(s)),
            reserved=need > 0 and spare == 0 and free > 0,
            closable=free > 0 and need == 0 and raw[other(s)][3] > 0,
            open=free > 0,
        )
    return out


def two_open_one_reserved(acc):
    return all(acc[s].open for s in SIDES) and any(acc[s].reserved for s in SIDES)


def landing_sides(state, currency, omens):
    """The sides an adding currency can put its modifier on, as the item
    stands (with a transmute, as the magic item it makes; with a regal, as
    the rare one)."""
    k = kind(currency)
    if k not in ("exalt", "augment", "transmute", "regal"):
        raise ValueError(f"{currency!r} adds no random modifier")
    restricted = next((omen_side(o) for o in omens if o in SIDE_OMENS["exalt"].values()), None)
    rarity = {"transmute": "magic", "regal": "rare"}.get(k, state.item.rarity)
    sides = [s for s in SIDES if slot_cap(state, rarity, s) - len(state.item.side(s)) > 0]
    if restricted is not None:
        return [restricted] if restricted in sides else []
    return sides


def at_risk(state, currency, omens):
    """What a removal may actually take, as (side, modifier) pairs."""
    k = kind(currency)
    if k == "annul":
        if LIGHT in omens:
            return [(s, m) for s, m in state.item.placed() if m.desecrated and not m.fractured]
        side = next((omen_side(o) for o in omens if o in SIDE_OMENS["annul"].values()), None)
        return [(s, m) for s, m in state.item.placed()
                if not m.fractured and (side is None or s == side)]
    if k == "chaos" and WHITTLING in omens:
        return []
    raise ValueError(f"{currency!r} with {omens!r} is not a removal the model knows")


def whittle_certain(state, side, omen=None):
    """The one modifier Whittling is certain to take on `side`, or None;
    with `omen`, the side an Erasure omen beside it keeps the removal to
    (spec § "Removals").

    Certain: among the modifiers that are not fractured (Whittling passes
    over those, `whittling-skips-fractured`), on the omen's side with one
    (`whittling-with-erasure`), the lowest level is held by exactly one, a
    removable non-target on `side`, and every one's level is known (no
    unrevealed one, no projected filler or projected target). Never beside a
    Forgemark or Bloodmark, on either side (`whittling-beside-mark`)."""
    if side is None or state.item.rarity != "rare" or marks_on(state):
        return None
    mods = [m for m in (state.item.side(omen) if omen else state.item.mods()) if not m.fractured]
    if not mods or any(m.unrevealed or m.level is None for m in mods):
        return None
    lowest = min(m.level for m in mods)
    holders = [m for m in mods if m.level == lowest]
    if len(holders) != 1:
        return None
    mod = holders[0]
    if not any(m is mod for m in state.item.side(side)) or not removable(mod):
        return None
    return mod


def erasure_side(omens):
    """The side an Erasure omen among `omens` keeps a Chaos Orb's removal to,
    or None."""
    return next((omen_side(o) for o in omens if o in SIDE_OMENS["chaos"].values()), None)


# --- blueprints ------------------------------------------------------------


@dataclass(frozen=True)
class Action:
    currency: str
    omens: tuple = ()


@dataclass(frozen=True)
class Step:
    id: str
    goal: str
    side: str | None = None
    actions: tuple = ()
    guard: tuple = ()  # (key, value) pairs
    bind: str | None = None
    when: str | None = None

    @property
    def guard_dict(self):
        return dict(self.guard)


@dataclass
class Blueprint:
    id: str
    classes: tuple
    starts: list
    steps: list
    relies_on: tuple = ()
    # A chaos reroll blueprint: a fractured non-target is named and checked
    # (`fractured-slot-used`), and its record says what a miss leads to.
    reroll: bool = False

    def binds(self):
        return {s.bind for s in self.steps if s.bind}


def _grades(currencies, omens=()):
    return tuple(Action(c, tuple(omens)) for c in currencies)


def catalysing_slams(omens=()):
    """A slam's first three alternatives (spec § "Catalysing Exaltation in
    state order"): each orb grade with Omen of Catalysing Exaltation, on offer
    only while the craft's `catalysing` switch names that grade."""
    return _grades(PERFECT_FIRST, (CATALYSING, *omens))


PERFECT_FIRST = tuple(reversed(EXALTS))
CHEAPEST_FIRST = EXALTS

REMOVE = Step("remove", "remove-unwanted", side="blocked", actions=(
    Action(CHAOS, (WHITTLING,)),
    Action(CHAOS, (WHITTLING, "side-omen")),
    Action(ANNUL, ("side-omen",)),
    Action(ANNUL),
))
SIDE_SLAM = Step("side-slam", "add-wanted", side="target",
                 actions=catalysing_slams(("side-omen",)) + _grades(PERFECT_FIRST, ("greater-omen", "side-omen")))
ESSENCE_STEP = Step("essence", "add-wanted", bind="essence", when="bound",
                    guard=(("rarity", ("magic",)),), actions=_grades(ESSENCES))

# The last-target desecration (spec § "The last-target desecration"): on a
# rare with no desecrated modifier and one target missing, desecrate that
# target's side and reveal; a wrong reveal is taken off with Omen of Light.
REVEAL_LAST = Step("reveal-last", "reveal", bind="last-remaining", when="bound",
                   actions=(Action(REVEAL, (ECHOES,)), Action(REVEAL)))
LIGHT_LAST = Step("light-last", "remove-desecrated", bind="last-remaining", when="bound",
                  guard=(("desecrated_unwanted", True),),
                  actions=(Action(ANNUL, (LIGHT,)),))
DESECRATE_LAST = Step("desecrate-last", "desecrate", side="target", bind="last-remaining",
                      when="bound", guard=(("rarity", ("rare",)),),
                      actions=(Action(DESECRATE, ("side-omen", "lord-omen")),))

# What the slams with Omen of Catalysing Exaltation rest on, on every
# blueprint with a side slam.
CATALYSING_FACTS = ("catalysing-favour", "catalysing-with-side-omen", "catalyst-quality-per-use")
ALL_GREATER = ("greater-with-side-omen", "greater-needs-two-free",
               "whittling-mod-level", "whittling-skips-fractured", "whittling-with-erasure") + CATALYSING_FACTS
# Every v2 blueprint's desecration carries `lord-omen` (spec § "`lord-omen`").
LORD_FACTS = ("lord-with-side-omen", "lord-omen-classes")
# Since 1.0.2 every v2 blueprint names all 28 classes: its desecration
# resolves to a jawbone on the swords, Daggers and Traps (documented, so not
# named here), and a rare jewel counts two slots a side.
CLASS_FACTS = ("rare-jewel-two-two",)
# The safe swap (spec § "Safe swaps"): a target's swap currency placed where
# its removal is safest, not by file order. Since 1.0.2 every state-ordered
# blueprint but `fractured-essence-swap` carries it, after its `remove` step,
# with the facts the chaos reroll names for it. Since 2026-12-23 it may go
# with the Crystallisation omen of the safe side (§ "Side rules").
SWAP_STEP = Step("swap", "add-wanted", side="safe", actions=(Action(SWAP), Action(SWAP, ("side-omen",))))
SWAP_FACTS = ("removal-equally-likely", "essence-full-side-removal", "family-excludes",
              "swap-family-refused", "crafted-second-refused", "crystallisation-special-essences")
# A flux in state order (spec § "A flux in state order"): one `convert` step,
# the four fluxes, listed before the `remove` (`remove-down`) step. Since
# 1.0.3 a Void Flux on a cold resistance counts the chaos tier it makes
# (`void-flux-cold-tiers`, simulator), so each blueprint with the step names
# that fact; the model has no floors and gives a convert's certainty only.
FLUX_STEP = Step("flux", "convert", bind="any-remaining", actions=_grades(tuple(FLUXES)))
FLUX_FACTS = ("void-flux-cold-tiers",)
# Regal, Alchemy and a plain Chaos Orb in state order (spec § "Regal,
# Alchemy and Chaos in state order"): each listed after the step it stands
# in for, so taken only where that step is no candidate. The alchemy rests
# on `alchemy-two-two`; the Chaos Orb's add on the reroll's facts.
REGAL_STEP = Step("regal", "add-wanted", guard=(("rarity", ("magic",)),),
                  actions=_grades(tuple(reversed(REGALS))))
ALCHEMY_STEP = Step("alchemy", "fill", guard=(("rarity", ("normal",)),), actions=(Action(ALCHEMY),))
CHAOS_STEP = Step("chaos", "add-wanted", guard=(("rarity", ("rare",)),),
                  actions=_grades(tuple(reversed(CHAOS_GRADES))))
CHAOS_FACTS = ("chaos-replacement-family", "chaos-replacement-side", "chaos-only-fractured-adds")
# Forgemarks and Bloodmarks (spec §§ "Marks as recovery", "The last-resort
# mark" and "A Bloodforged target"): the recovery mark step directly before the
# blueprint's Omen of Light step; at the end the last-resort mark step (not
# picked by file order), the fill that gives a Bloodvial a suffix to replace,
# and the forge; and the facts they rest on.
MARK_STEP = Step("mark-missed", "mark", actions=(Action(MARK),))
LAST_RESORT_STEP = Step("mark-last-resort", "last-resort", actions=(Action(MARK),))
FILL_TO_MARK_STEP = Step("fill-to-mark", "fill", side="to-mark",
                         actions=_grades(CHEAPEST_FIRST, ("side-omen",)) + _grades(AUGMENTS))
FORGE_STEP = Step("forge", "forge", actions=(Action(FORGE),))
LAST_STEPS = [LAST_RESORT_STEP, FILL_TO_MARK_STEP, FORGE_STEP]
MARK_FACTS = ("bench-mark-frees-place", "bench-mark-fills-slot", "bench-mark-removable",
              "forge-marks-fractured", "forgemark-ordinary-pool", "bench-mark-limits",
              "forgemark-grade-wording", "bloodforged-vial-split", "swap-removal-takes-mark",
              "whittling-beside-mark")

BLUEPRINTS = {
    "close-a-side": Blueprint(
        id="close-a-side",
        classes=ALL_CLASSES,
        starts=[{"rarity": ("rare",), "closable_side": True},
                {"rarity": ("rare",), "one_side_open": True}],
        steps=[
            REVEAL_LAST,
            MARK_STEP,
            LIGHT_LAST,
            FLUX_STEP,
            REMOVE,
            SWAP_STEP,
            DESECRATE_LAST,
            Step("close", "fill", side="close",
                 actions=_grades(CHEAPEST_FIRST, ("greater-omen", "side-omen"))),
            Step("slam-open-side", "add-wanted", side="target",
                 guard=(("one_side_open", True),),
                 actions=catalysing_slams() + _grades(PERFECT_FIRST, ("greater-omen",))),
            SIDE_SLAM,
            CHAOS_STEP,
            *LAST_STEPS,
        ],
        relies_on=ALL_GREATER + LORD_FACTS + CLASS_FACTS + SWAP_FACTS + CHAOS_FACTS + FLUX_FACTS + MARK_FACTS + (
            "open-side-landing", "omens-active-before-use"),
    ),
    "essence-desecrate-double-slam": Blueprint(
        id="essence-desecrate-double-slam",
        classes=ALL_CLASSES,
        starts=[{"rarity": ("magic",), "essence_binds": True}, {"rarity": ("rare",)}],
        steps=[
            ESSENCE_STEP,
            Step("reveal", "reveal", bind="hardest", when="bound",
                 actions=(Action(REVEAL, (ECHOES,)), Action(REVEAL))),
            MARK_STEP,
            Step("light", "remove-desecrated", bind="hardest", when="bound",
                 guard=(("desecrated_unwanted", True),),
                 actions=(Action(ANNUL, (LIGHT,)),)),
            FLUX_STEP,
            REMOVE,
            SWAP_STEP,
            Step("desecrate", "desecrate", side="target", bind="hardest", when="bound",
                 actions=(Action(DESECRATE, ("side-omen", "lord-omen")),
                          Action(DESECRATE, ("lord-omen",)))),
            DESECRATE_LAST,
            SIDE_SLAM,
            *LAST_STEPS,
        ],
        relies_on=ALL_GREATER + LORD_FACTS + CLASS_FACTS + SWAP_FACTS + FLUX_FACTS + MARK_FACTS + (
            "open-side-landing", "omens-active-before-use", "necromancy-without-pool"),
    ),
    "magic-augment-essence": Blueprint(
        id="magic-augment-essence",
        classes=ALL_CLASSES,
        starts=[{"rarity": ("normal",)}, {"rarity": ("magic",)}],
        steps=[
            Step("transmute", "add-wanted", guard=(("rarity", ("normal",)),),
                 actions=_grades(tuple(reversed(TRANSMUTES)))),
            ALCHEMY_STEP,
            Step("remove-magic", "remove-unwanted", side="blocked",
                 guard=(("rarity", ("magic",)),),
                 actions=(Action(ANNUL, ("side-omen",)), Action(ANNUL))),
            Step("augment", "add-wanted", guard=(("rarity", ("magic",)),),
                 actions=_grades(tuple(reversed(AUGMENTS)))),
            ESSENCE_STEP,
            REGAL_STEP,
            REVEAL_LAST,
            MARK_STEP,
            LIGHT_LAST,
            FLUX_STEP,
            Step("remove", "remove-unwanted", side="blocked", guard=(("rarity", ("rare",)),),
                 actions=REMOVE.actions),
            SWAP_STEP,
            DESECRATE_LAST,
            SIDE_SLAM,
            *LAST_STEPS,
        ],
        relies_on=ALL_GREATER + LORD_FACTS + CLASS_FACTS + SWAP_FACTS + FLUX_FACTS + MARK_FACTS + (
            "open-side-landing", "omens-active-before-use", "alchemy-two-two"),
    ),
    "rare-clean-then-slam": Blueprint(
        id="rare-clean-then-slam",
        classes=ALL_CLASSES,
        starts=[{"rarity": ("rare",)}],
        steps=[REVEAL_LAST, MARK_STEP, LIGHT_LAST, FLUX_STEP, REMOVE, SWAP_STEP, DESECRATE_LAST, SIDE_SLAM,
               CHAOS_STEP, *LAST_STEPS],
        relies_on=ALL_GREATER + LORD_FACTS + CLASS_FACTS + SWAP_FACTS + CHAOS_FACTS + FLUX_FACTS + MARK_FACTS + (
            "open-side-landing", "omens-active-before-use"),
    ),
}

# The chaos reroll (spec § "Chaos reroll"): remove down to one unfractured
# modifier (beside a fractured one, when the item has one), then Chaos Orb
# until it is a target; a safe swap where its removal is certain (§ "Safe
# swaps"); then rare-clean-then-slam's steps for the targets left.
FRACTURE_STEP = Step("fracture", "fracture", actions=(Action(FRACTURE),))
REMOVE_DOWN = Step("remove-down", "remove-down", side="unwanted", actions=(
    Action(ANNUL, ("side-omen",)),
    Action(ANNUL),
))
REROLL = Step("reroll", "reroll", actions=_grades(tuple(reversed(CHAOS_GRADES))))
REROLL_STEPS = [REVEAL_LAST, LIGHT_LAST, FLUX_STEP, REMOVE_DOWN, SWAP_STEP, REROLL, REMOVE, DESECRATE_LAST,
                SIDE_SLAM]
REROLL_FACTS = ALL_GREATER + LORD_FACTS + (
    "open-side-landing", "omens-active-before-use", "removal-equally-likely",
    "essence-full-side-removal", "family-excludes", "chaos-replacement-family",
    "chaos-replacement-side", "swap-family-refused", "crafted-second-refused",
    "crystallisation-special-essences",
    "rare-jewel-two-two",
) + FLUX_FACTS
FRACTURE_FACTS = (
    "abyss-mark-fracturable", "unrevealed-unfracturable",
    "fracture-count-excludes-unfracturable", "fracture-equally-likely", "fracture-any-class",
    "bench-mark-unfracturable",
)

REROLL_BLUEPRINTS = {
    "chaos-reroll": Blueprint(
        id="chaos-reroll",
        classes=ALL_CLASSES,
        starts=[{"rarity": ("rare",)}],
        # it needs no fractured modifier, so it can mark (§ "Marks as recovery")
        steps=[REVEAL_LAST, MARK_STEP] + REROLL_STEPS[1:] + LAST_STEPS,
        relies_on=REROLL_FACTS + MARK_FACTS,
        reroll=True,
    ),
    "chaos-reroll-fracture-first": Blueprint(
        id="chaos-reroll-fracture-first",
        classes=ALL_CLASSES,
        starts=[{"rarity": ("rare",), "fractured": False, "fracture_fits": True}],
        steps=[FRACTURE_STEP] + list(REROLL_STEPS),
        relies_on=REROLL_FACTS + FRACTURE_FACTS,
        reroll=True,
    ),
}


# --- the chaos reroll's pieces (spec §§ "Chaos reroll", "Swap currency and
# modifier conflicts", "Safe swaps") ------------------------------------------


def unfractured(state):
    """(side, modifier) for every modifier on the item that is not fractured."""
    return [(s, m) for s, m in state.item.placed() if not m.fractured]


def fracturable(state):
    """What a Fracturing Orb counts and may pick: a modifier that is not
    fractured, desecrated or unrevealed (`fracture-count-excludes-
    unfracturable`). The Abyss mark counts and may be picked like any other
    modifier (`abyss-mark-fracturable`); no model case holds it. A Forgemark
    or Bloodmark neither counts nor is picked (`bench-mark-unfracturable`)."""
    return [(s, m) for s, m in state.item.placed()
            if not m.fractured and not m.desecrated and not m.unrevealed and not m.mark]


def fracture_problem(state):
    """Why a Fracturing Orb does not fit the item, or None (`fracture-four-
    mods`; the reroll asks a target among what it may pick)."""
    item = state.item
    if item.rarity != "rare":
        return "needs a rare item"
    if any(m.fractured for m in item.mods()):
        return "the item already has a fractured modifier"
    can = fracturable(state)
    if len(can) < 4:
        return f"{len(can)} modifiers it can fracture, not four"
    if not any(m.is_target for _, m in can):
        return "no target among the modifiers it can fracture"
    return None


def reroll_one(state):
    """The one unfractured modifier the reroll's Chaos Orb works on, as
    (side, modifier), or None when the item holds another number of them."""
    left = unfractured(state)
    return left[0] if len(left) == 1 else None


def chaos_placeable(state):
    """The missing targets the reroll's Chaos Orb can add: base pool, not the
    essence binding's, sharing no family with a modifier that stays
    (`family-excludes`; the removed one's family may come back,
    `chaos-replacement-family`), on a side with a free slot once the removal
    is made (`chaos-replacement-side`)."""
    one = reroll_one(state)
    if one is None:
        return []
    side, removed = one
    staying = {m.family for m in state.item.mods() if m is not removed and m.family}
    claimed = state.bindings.get("essence")
    out = []
    for t in missing(state):
        if t.pool != "base" or t.alias == claimed:
            continue
        if t.family is not None and t.family in staying:
            continue
        free = rare_cap(state, t.side) - len(state.item.side(t.side)) + (1 if side == t.side else 0)
        if free > 0:
            out.append(t)
    return out


def only_fractured(state):
    """Whether the item's one modifier is fractured and it holds no other: a
    Chaos Orb then adds one and removes none (`chaos-only-fractured-adds`).
    Not with two or more modifiers all fractured: nothing was recorded."""
    mods = state.item.mods()
    return len(mods) == 1 and mods[0].fractured


def chaos_add_placeable(state):
    """The missing targets a plain Chaos Orb on an `add-wanted` step can add
    (spec § "Regal, Alchemy and Chaos in state order"): those the reroll's
    rules let it add whichever modifier that is not fractured its removal
    takes. Base pool, not the essence binding's, in target order, and never
    an awaited one, whose mark it may take. On an item
    whose only modifier is fractured it adds and removes nothing
    (`chaos-only-fractured-adds`): a target of another family on a side with
    a free slot as the item stands. None when the item holds no modifier it
    may take otherwise."""
    claimed = state.bindings.get("essence")
    if only_fractured(state):
        staying = {m.family for m in state.item.mods() if m.family}
        return [t for t in missing(state)
                if t.pool == "base" and t.alias != claimed
                and not (t.family is not None and t.family in staying)
                and rare_cap(state, t.side) - len(state.item.side(t.side)) > 0]
    removable_by_chaos = unfractured(state)
    if not removable_by_chaos:
        return []
    out = []
    waits = awaited(state)
    for t in missing(state):
        if t.pool != "base" or t.alias == claimed or t.alias in waits:
            continue
        fits = True
        for side, removed in removable_by_chaos:
            staying = {m.family for m in state.item.mods() if m is not removed and m.family}
            free = rare_cap(state, t.side) - len(state.item.side(t.side)) + (1 if side == t.side else 0)
            if (t.family is not None and t.family in staying) or free <= 0:
                fits = False
                break
        if fits:
            out.append(t)
    return out


def chaos_add_takes(state):
    """(side, modifier) the plain Chaos Orb's removal takes if it hits: the
    first it may take in the order a safe swap's removal lists them
    (prefixes first, fillers, then marks). None where it takes nothing: the
    item's only modifier is fractured (`chaos-only-fractured-adds`)."""
    ordered = take_order(unfractured(state))
    return ordered[0] if ordered else None


def swap_target(state):
    """The target a safe swap aims at: the first missing one, in target
    order, whose swap currency is not on the blocked list, the one only an
    essence or alloy adds before the others (`crafted_place_kept_for`)."""
    kept = crafted_place_kept_for(state)
    if kept is not None:
        return kept
    for t in missing(state):
        if t.swap is not None and t.swap not in state.blocked:
            return t
    return None


def crafted_place_kept_for(state):
    """The missing target only an essence or alloy adds, while its currency
    is not on the blocked list, or None: the item's one crafted place is its
    (spec § "A target only an essence or alloy adds"), so no other target
    takes a crafted currency meanwhile."""
    return next((t for t in missing(state) if t.pool == ESSENCE_ONLY and t.swap not in state.blocked), None)


def conflict_value(state, target):
    """`refused` or `forced`: the case's value, else the kind's shipped one."""
    return state.conflict or CONFLICT_VALUES[target.swap_kind]


@dataclass(frozen=True)
class SwapFit:
    """A swap currency that fits: what its removal may take, and the
    conflicting modifier a forced conflict takes, when there is one."""
    target: Target
    at_risk: tuple  # (side, modifier) pairs
    forced: object = None


def swap_fit(state, target, side=None):
    """(SwapFit, "") when the target's swap currency fits the item as it
    stands, else (None, why) (spec § "Swap currency and modifier
    conflicts"); with `side`, the currency goes with that side's
    Crystallisation omen, which keeps its removal there."""
    item = state.item
    if side is not None and target.swap_kind == "liquid-emotion":
        return None, "the Crystallisation omens do not name a liquid emotion"
    if item.rarity != "rare":
        return None, "needs a rare item"
    crafted = next((m for m in item.mods() if m.crafted), None)
    if crafted is not None:
        return None, (f"{crafted.alias} is the item's crafted modifier, and a second crafted currency "
                      "is refused (`crafted-second-refused`, simulator (Craft of Exile 2), not measured in game)")
    conflicts = [(s, m) for s, m in item.placed()
                 if target.family is not None and m.family == target.family]
    fixed = next((m for _, m in conflicts if m.fractured), None)
    if fixed is not None:
        return None, (f"never usable on this item: {fixed.alias} is fractured and shares its family "
                      "(`swap-family-refused`, simulator (Craft of Exile 2), not measured in game)")
    if conflicts and conflict_value(state, target) == "refused":
        alias = conflicts[0][1].alias
        return None, (f"refused while {alias} shares its family: remove {alias} first "
                      "(`swap-family-refused`, simulator (Craft of Exile 2), not measured in game)")
    free = rare_cap(state, target.side) - len(item.side(target.side))
    if conflicts:
        at_risk = tuple(conflicts)
        forced = conflicts[0][1]
        comes_from = conflicts[0][0]
        if side is not None and comes_from != side:
            return None, (f"refused: {forced.alias} shares its family on the side its Crystallisation omen "
                          "excludes (`swap-family-refused`, simulator (Craft of Exile 2), not measured in game)")
    else:
        # the omen's side; with none the target's when it is full, else either
        comes_from = side or (target.side if free <= 0 else None)
        at_risk = tuple((s, m) for s, m in item.placed() if comes_from in (None, s) and not m.fractured)
        forced = None
        if not at_risk:
            return None, ("no modifier it may remove: every modifier on the side its removal comes from is "
                          "fractured, or there is none (`essence-full-side-removal`)")
    # A removal from the target's full side makes the room its modifier needs;
    # one from the other side, by an omen or forced, does not.
    if free <= 0 and comes_from != target.side:
        return None, "no free slot where its modifier lands"
    return SwapFit(target, at_risk, forced), ""


def choice_swap_fit(state, choice):
    """The SwapFit of the swap a Choice takes, by the omen it names."""
    side = next((omen_side(o) for o in choice.omens if o in SIDE_OMENS["swap"].values()), None)
    return swap_fit(state, swap_target(state), side)[0]


def swap_safe_side(state):
    """The side rule `safe` (spec § "Side rules"): the swap target's side when
    a removal kept there takes something and no target, else the other side
    when that one is so and the target's side has room, else the target's.
    Never the other side while the removal could take an unrevealed modifier
    there (`swap_on_unrevealed`)."""
    t = swap_target(state)
    if t is None:
        return None
    for s in (t.side, other(t.side)):
        got, _ = swap_fit(state, t, s)
        if got is not None and swap_loss(got)[0] == 0:
            return t.side if s != t.side and takes_unrevealed(got) else s
    return t.side


def takes_unrevealed(fit_):
    """How many unrevealed modifiers its removal may take."""
    return sum(1 for _, m in fit_.at_risk if m.unrevealed)


def swap_on_unrevealed(fit_, omen):
    """Why a swap that fits otherwise does not over an unrevealed desecrated
    modifier, whichever target that one waits for, or None (spec § "Safe
    swaps", "What does not fit"): its Crystallisation omen (`omen`) would
    keep the removal to a side with one, or, with or without the omen, the
    removal has nothing else to take."""
    n = takes_unrevealed(fit_)
    if n and omen:
        return "its omen would keep the removal to a side with an unrevealed modifier"
    if n and n == len(fit_.at_risk):
        return "its removal has only an unrevealed modifier to take"
    return None


def swap_loss(fit_):
    """(targets, n): the chance its removal takes a target is targets in n
    (`removal-equally-likely`); a forced removal takes its one modifier."""
    risk = fit_.at_risk
    return sum(1 for _, m in risk if m.is_target), len(risk)


def is_swap_step(step):
    return any(a.currency == SWAP for a in step.actions)


# --- a flux in state order (spec § "A flux in state order") ------------------


def flux_matches(state, currency):
    """(side, modifier) for each plain resistance on the item the flux
    converts, in the item's order (fractured and target ones included)."""
    _, sources = FLUXES[currency]
    return [(s, m) for s, m in state.item.placed() if m.resistance in sources and not m.unrevealed]


def flux_convertible(state, currency):
    """The matches the flux may turn into its target: not a target, not
    fractured (`fractured-not-removed`), not unrevealed."""
    return [(s, m) for s, m in flux_matches(state, currency) if not m.is_target and not m.fractured]


def flux_target(state, step, currency):
    """The first missing target, in target order, the step can place that
    is a plain resistance of the flux's own type, else None."""
    makes, _ = FLUXES[currency]
    return next((t for t in placeable(state, step) if t.resistance == makes), None)


def flux_certain(state, currency):
    """Whether the flux's odds are certain: it has a match, no match is
    fractured (that makes them unknown) and none is a target."""
    matches = flux_matches(state, currency)
    return bool(matches) and all(not m.fractured and not m.is_target for _, m in matches)


def certain_convert(state, choice):
    return choice.step.goal == "convert" and flux_certain(state, choice.action.currency)


# --- conditions and bindings -----------------------------------------------


def essence_target(state):
    """The first missing target an unblocked essence adds, else None."""
    for t in missing(state):
        if t.essence and t.essence not in state.blocked:
            return t
    return None


def hardest_target(state):
    miss = [t for t in ordinary_missing(state) if t.pool != ESSENCE_ONLY]
    if not miss:
        return None
    for t in miss:
        if t.pool == "desecrated":
            return t
    if state.hardest_alias is not None:
        for t in state.targets:
            if t.alias == state.hardest_alias:
                return t
        raise ValueError(f"hardest {state.hardest_alias!r} is not a target")
    return miss[0] if miss else None


def ensure_bindings(state, bp):
    """Make each binding the blueprint uses as soon as the item allows it;
    `essence` and `hardest` once made are kept, `last-remaining` is made
    afresh on every item (spec § "Candidates and the next step"). None is
    made to a Bloodforged target, nor to one only an essence or alloy adds,
    and while that one is missing `essence` claims no other: a claim made
    before it was lost is dropped (spec § "A target only an essence or alloy
    adds"). An unrevealed modifier is tied to its target with them
    (`mark_waiting`)."""
    binds = bp.binds()
    kept = crafted_place_kept_for(state)
    if kept is not None and state.bindings.get("essence") in {t.alias for t in missing(state)}:
        del state.bindings["essence"]
    if "essence" in binds and "essence" not in state.bindings and state.item.rarity == "magic" and kept is None:
        t = essence_target(state)
        if t is not None:
            state.bindings["essence"] = t.alias
    if "hardest" in binds and "hardest" not in state.bindings:
        t = hardest_target(state)
        if t is not None:
            state.bindings["hardest"] = t.alias
    if "last-remaining" in binds:
        miss = ordinary_missing(state)
        if len(miss) == 1 and miss[0].pool != ESSENCE_ONLY:
            state.bindings["last-remaining"] = miss[0].alias
        else:
            state.bindings.pop("last-remaining", None)
    mark_waiting(state, bp)


def mark_waiting(state, bp):
    """Tie each unrevealed modifier that waits for nothing yet to the missing
    target a desecration step of the blueprint is bound to (the first such
    step, in file order), when that target belongs on its side. The item
    text of a pasted one names no target; the engine's `mark_waiting`."""
    lacks = {t.alias: t for t in missing(state)}
    bound = (state.bindings.get(s.bind) for s in bp.steps if s.goal == "desecrate")
    target = next((lacks[a] for a in bound if a in lacks), None)
    if target is not None:
        for m in state.item.side(target.side):
            if m.unrevealed and m.waits_for is None:
                m.waits_for = target.alias


def condition_failures(state, cond, acc):
    failed = []
    for key, want in dict(cond).items():
        if key == "rarity":
            ok = state.item.rarity in want
        elif key == "essence_binds":
            ok = (essence_target(state) is not None) == want
        elif key == "blocked_side":
            ok = any(acc[s].blocked for s in SIDES) == want
        elif key == "closable_side":
            ok = any(acc[s].closable for s in SIDES) == want
        elif key == "one_side_open":
            ok = (sum(acc[s].open for s in SIDES) == 1) == want
        elif key == "desecrated_unwanted":
            ok = any(m.desecrated and not m.unrevealed and not m.is_target
                     for m in state.item.mods()) == want
        elif key == "fractured":
            ok = any(m.fractured for m in state.item.mods()) == want
        elif key == "fracture_fits":
            ok = (fracture_problem(state) is None) == want
        else:
            raise ValueError(f"the model does not know the condition {key!r}")
        if not ok:
            failed.append(f"{key} is not {want}")
    return failed


def target_by_alias(state, alias):
    return next(t for t in state.targets if t.alias == alias)


def placeable(state, step):
    """The missing targets the step could place: its bound essence target for
    the essence step; otherwise base-pool targets, less the one the route's
    essence binding claims."""
    miss = missing(state)
    if step.bind == "essence":
        return [t for t in miss if t.alias == state.bindings.get("essence")]
    if is_swap_step(step):
        t = swap_target(state)
        return [t] if t is not None else []
    claimed = state.bindings.get("essence")
    return [t for t in miss if t.pool == "base" and t.alias != claimed]


def goal_open(state, step, acc):
    g = step.goal
    if g == "add-wanted":
        return bool(placeable(state, step))
    # a mark is an unfractured modifier the route keeps for the forge, so
    # going down to one modifier, and rerolling it, are closed beside one
    if g in ("remove-down", "reroll") and marks_on(state):
        return False
    if g == "mark":
        return state.marks and bool(missed_mods(state))
    if g == "last-resort":
        return state.last_resort and bool(missing(state))
    if g == "forge":
        waits = awaited(state)
        return bool(marks_on(state)) and all(t.alias in waits for t in missing(state))
    if g == "remove-down":
        left = unfractured(state)
        return len(left) >= 2 and any(removable(m) for _, m in left)
    if g == "reroll":
        one = reroll_one(state)
        return (one is not None and not one[1].is_target and not one[1].unrevealed
                and bool(missing(state)))
    if g == "fracture":
        return not any(m.fractured for m in state.item.mods())
    if g == "fill":
        return True
    if g == "desecrate":
        bound = state.bindings.get(step.bind)
        return (bound in {t.alias for t in missing(state)}
                and not any(m.desecrated for m in state.item.mods()))
    if g == "reveal":
        return any(m.unrevealed for m in state.item.mods())
    if g == "remove-unwanted":
        return any(acc[s].blocked for s in SIDES)
    if g == "remove-desecrated":
        # with every target awaited, only where it frees a slot for one
        if missing(state) and not to_place(state):
            waits = awaited(state)
            sides = {t.side for t in missing(state) if t.alias in waits and t.pool != BLOODFORGED}
            return any(m.desecrated and not m.unrevealed and not m.is_target
                       for s in sides for m in state.item.side(s))
        return any(m.desecrated for m in state.item.mods())
    if g == "convert":
        makes = {FLUXES[a.currency][0] for a in step.actions}
        return any(t.resistance in makes for t in placeable(state, step))
    raise ValueError(f"the model does not know the goal {g!r}")


def _first_target_side(targets, sides):
    for t in targets:
        if t.side in sides:
            return t.side
    return None


def resolve_side(state, step, acc):
    rule = step.side
    if rule in SIDES:
        return rule
    if rule == "target":
        if step.bind and step.bind in state.bindings:
            return target_by_alias(state, state.bindings[step.bind]).side
        can = placeable(state, step)
        counts = {s: sum(1 for t in can if t.side == s) for s in SIDES if acc[s].open}
        best = max(counts.values(), default=0)
        if best == 0:
            return None
        return _first_target_side(can, [s for s, n in counts.items() if n == best])
    if rule == "close":
        return next((s for s in SIDES if acc[s].closable), None)
    if rule == "blocked":
        blocked = [s for s in SIDES if acc[s].blocked]
        if len(blocked) < 2:
            return blocked[0] if blocked else None
        deficit = {s: acc[s].need - acc[s].free for s in blocked}
        best = max(deficit.values())
        return _first_target_side(missing(state), [s for s in blocked if deficit[s] == best])
    if rule == "to-mark":
        return SUFFIX if suffix_to_mark(state) else None
    if rule == "safe":
        return swap_safe_side(state)
    if rule == "unwanted":
        # a side holding a removable non-target: first one whose unfractured
        # modifiers are all non-targets, then the one with more removable
        # non-targets, then the prefix side
        sides = [s for s in SIDES if any(removable(m) for m in state.item.side(s))]
        if not sides:
            return None

        def rank(s):
            mods = state.item.side(s)
            holds_target = any(m.is_target and not m.fractured for m in mods)
            return (holds_target, -sum(1 for m in mods if removable(m)), SIDES.index(s))
        return min(sides, key=rank)
    raise ValueError(f"the model does not know the side rule {rule!r}")


# --- Forgemarks and Bloodmarks as recovery (spec § "Marks as recovery") -------


def missed_mods(state):
    """(side, modifier) for each missed modifier, a revealed desecrated
    non-target first, else a crafted one: the only modifiers a route marks."""
    mods = [(s, m) for s, m in state.item.placed()
            if not m.is_target and not m.fractured and not m.unrevealed and not m.mark]
    return [p for p in mods if p[1].desecrated] + [p for p in mods if p[1].crafted and not p[1].desecrated]


def fitting_marks(state, side):
    """(currency, kind, grade) for every mark currency that fits a modifier
    on `side`, in the recovery mark's order."""
    out = []
    for currency, mark, grade, classes, low, high in MARK_CURRENCIES:
        if state.cls not in classes or currency in state.blocked:
            continue
        if not level_fits(state, low, high):
            continue
        if mark == BLOODMARK and (side != SUFFIX or any(m.mark == BLOODMARK for m in state.item.mods())):
            continue
        out.append((currency, mark, grade))
    return out


def mark_currency(state, side):
    """The mark currency a recovery mark on `side` takes, or None: the first
    that fits, a Bloodvial never while a Bloodforged target is missing."""
    keep = bloodforged_missing(state) is not None
    return next((c for c, mark, _ in fitting_marks(state, side) if not (keep and mark == BLOODMARK)), None)


def marked(state, side, mod, currency):
    """The item with `mod` turned into the currency's mark in its own slot."""
    new = copy.deepcopy(state)
    at = next(i for i, m in enumerate(state.item.side(side)) if m is mod)
    mark, grade = next((k, g) for c, k, g, *_ in MARK_CURRENCIES if c == currency)
    new.item.side(side)[at] = Mod(f"mark-{mod.alias}", "junk", mark=mark, grade=grade,
                                  vial=currency if mark == BLOODMARK else None)
    return new


def mark_retry(state, bp, desecrated):
    """Whether a step that adds a missing target through the freed place is
    a candidate on the marked item: a desecration after a desecrated miss;
    an essence, or a swap that § "Safe swaps" places on the route from here,
    after a crafted one."""
    ensure_bindings(state, bp)
    acc = accounting(state)
    for step in bp.steps:
        if desecrated:
            if step.goal == "desecrate" and isinstance(evaluate(state, step, acc), Choice):
                return True
        elif step.goal == "add-wanted" and isinstance(got := evaluate(state, step, acc), Choice):
            if got.kind == "essence" or (got.kind == "swap" and swap_spot(state, bp) is not None):
                return True
    return False


def mark_plan(state, bp, acc):
    """((side, modifier, currency), "") for the mark step on the item as
    it stands, or (None, why): the spec's conditions 2 to 7 (the switch and a
    missed modifier are the goal's)."""
    if any(m.fractured for m in state.item.mods()):
        return None, "a fractured modifier is on the item, and nothing beside one can be marked"
    add = same_side_add(state, bp, acc)
    if add is not None:
        return None, f"waits for {add.id}, an add on the revealed desecrated modifier's side"
    whys = []
    for side, mod in missed_mods(state):
        currency = mark_currency(state, side)
        if currency is None:
            whys.append("no mark currency fits the item")
            continue
        after = marked(state, side, mod, currency)
        if accounting(after)[side].blocked:
            whys.append(f"the {side} side keeps no room: a mark frees a place, never a slot")
        elif not mark_retry(after, bp, mod.desecrated):
            whys.append("no step could use the freed place")
        else:
            return (side, mod, currency), ""
    return None, "; ".join(whys)


def mark_loss(state, choice):
    """(marks, modifiers) among what the step's removal may take: the chance
    it takes a mark is the first in the second (`removal-equally-likely`,
    not established). (0, 0) for a step that removes nothing at random."""
    k = choice.kind
    if k == "annul":
        risk = at_risk(state, choice.action.currency, choice.omens)
    elif k == "swap":
        risk = choice_swap_fit(state, choice).at_risk
    elif k == "chaos" and WHITTLING not in choice.omens:
        risk = unfractured(state)
    else:
        return 0, 0
    return sum(1 for _, m in risk if m.mark), len(risk)


# --- the last-resort mark and a Bloodforged target (spec §§ "The last-resort
# mark" and "A Bloodforged target") --------------------------------------------


def markable(state, side):
    """The modifiers of a side a last-resort mark may replace, in the item's
    order, the projected fillers last."""
    return [m for _, m in take_order([(side, m) for m in state.item.side(side)])
            if not m.is_target and not m.fractured and not m.unrevealed and not m.mark]


def add_fits(state, bp, acc, side):
    """The step that can put a missing target into a free slot of `side`, or
    None: an `add-wanted` step but the swap, or a `desecrate` step. One with
    `side = "target"` and no binding is asked for that side."""
    if acc[side].free <= 0 and state.item.rarity == "rare":
        return None
    for step in bp.steps:
        if step.goal not in ("add-wanted", "desecrate") or is_swap_step(step):
            continue
        if (step.guard and condition_failures(state, step.guard, acc)) or (
                step.when == "bound" and step.bind not in state.bindings) or not goal_open(state, step, acc):
            continue
        if step.goal == "desecrate":
            here = target_by_alias(state, state.bindings[step.bind]).side == side
        else:
            here = any(t.side == side for t in placeable(state, step))
        at = side if step.side == "target" else resolve_side(state, step, acc) if step.side else None
        if here and at in (None, side) and any(
                fit(state, step, at, i, acc)[0] is not None for i in range(len(step.actions))):
            return step
    return None


def sides_to_save(state, acc, upcoming):
    """The sides a last-resort mark may go on (spec, condition 4), given the
    next step without it."""
    blocked = [s for s in SIDES if acc[s].blocked]
    if upcoming is None:
        first = resolve_side(state, LAST_RESORT_BLOCKED, acc)
        return sorted(blocked, key=lambda s: s != first)
    if upcoming.step.goal == "remove-unwanted" and not removal_certain(state, upcoming):
        return [upcoming.side]
    if upcoming.kind == "swap" and swap_loss(choice_swap_fit(state, upcoming))[0]:
        return [s for s in blocked if s == swap_target(state).side]
    return []


# The side rule `blocked` on its own, for the order of two blocked sides.
LAST_RESORT_BLOCKED = Step("blocked", "remove-unwanted", side="blocked")


def bloodforged_vial(state, target):
    """(vial, "") that marks for the Bloodforged target on this item, else
    (None, why)."""
    gives = [v for v in target.vials or class_vials(state) if v in class_vials(state)]
    if not gives:
        return None, "no Bloodvial for the item's class gives it"
    if state.item_level is None or state.item_level < 65:
        return None, "a Bloodvial needs item level 65"
    fits = {c for c, mark, _ in fitting_marks(state, SUFFIX) if mark == BLOODMARK}
    vial = next((v for v in gives if v in fits), None)
    return (vial, "") if vial else (None, f"only {' or '.join(gives)} gives it, and it is blocked")


def bloodforged_family_problem(state, target, marking=True):
    """Why the forge cannot give the Bloodforged target for its family (spec
    § "A Bloodforged target", "A modifier of its family"), or None. With
    `marking`, one suffix of the family that can be marked is not in the way:
    the mark takes it off the item."""
    other_target = family_target(state, target)
    if other_target is not None:
        return (f"{other_target.alias}, another target, shares its family, and one item cannot hold both "
                "(`family-excludes`, simulator (Craft of Exile 2), not measured in game)")
    held = family_on_item(state, target)
    if not held or (marking and len(held) == 1 and any(m is held[0] for m in markable(state, SUFFIX))):
        return None
    names = " and ".join(m.alias for m in held)
    return (f"the forge cannot give {target.alias} while {names} {'is' if len(held) == 1 else 'are'} on the item, "
            "of its family (`family-excludes`, simulator (Craft of Exile 2), not measured in game)")


def bloodforged_ready(state):
    """((target, vial), "") when the Bloodforged target waits for nothing but
    a suffix to mark (spec § "A Bloodforged target", conditions 1 to 4, but
    that no other step is a candidate), else (None, why)."""
    target = bloodforged_missing(state)
    if not state.last_resort or target is None or target.alias in awaited(state):
        return None, "no Bloodforged target to mark for"
    if to_place(state):
        return None, "waits for the other targets"
    if any(m.fractured for m in state.item.mods()):
        return None, "a fractured modifier is on the item, and nothing beside one can be marked"
    held = next((m for m in state.item.mods() if m.mark == BLOODMARK), None)
    if held is not None:
        family = bloodforged_family_problem(state, target, marking=False) if vial_gives(held, target) else None
        return None, family or "the item holds a Bloodmark that cannot become it, and it holds one at most"
    vial, why = bloodforged_vial(state, target)
    why = why or bloodforged_family_problem(state, target)
    return (None, why) if why else ((target, vial), "")


def suffix_to_mark(state):
    """Whether the side rule `to-mark` resolves: a Bloodforged target needs a
    suffix to mark, there is none, and a slot is free for one."""
    ready, _ = bloodforged_ready(state)
    free = slot_cap(state, state.item.rarity, SUFFIX) - len(state.item.suffix)
    return ready is not None and not markable(state, SUFFIX) and free > 0


def last_resort_plan(state, bp, acc, upcoming):
    """((side, modifier, currency, target), "") for the last-resort step on
    the item as it stands, given the next step without it, else (None, why)."""
    if not state.last_resort:
        return None, "last resort is off"
    if any(m.fractured for m in state.item.mods()):
        return None, "a fractured modifier is on the item, and nothing beside one can be marked"
    want = to_place(state)
    if not want:
        ready, why = bloodforged_ready(state)
        if ready is None:
            return None, why
        if upcoming is not None:
            return None, f"waits for {upcoming.step.id}"
        mods = markable(state, SUFFIX)
        if not mods:
            return None, "a Bloodvial replaces a suffix, and the item has none to give"
        target, vial = ready
        # the one of the target's family first: the mark takes it off the item
        mod = next((m for m in mods if any(m is f for f in family_on_item(state, target))), mods[0])
        return (SUFFIX, mod, vial, target), ""
    sides = sides_to_save(state, acc, upcoming)
    if not sides:
        return None, "another way out is left"
    whys = []
    for side in sides:
        add = add_fits(state, bp, acc, side)
        if add is not None:
            whys.append(f"{add.id} fits a free {side} slot")
            continue
        pairs = [(m, t) for m in markable(state, side) for t in want if t.side == side]
        # the one that keeps its target out of every pool first
        pairs.sort(key=lambda p: p[0].family is None or p[0].family != p[1].family)
        for mod, target in pairs:
            for currency, mark, grade in sorted(fitting_marks(state, side),
                                                key=lambda f: -FORGE_GRADES.index(f[2]) if f[2] else 1):
                if mark == FORGEMARK and forge_holds(state, target, grade, gone=mod):
                    return (side, mod, currency, target), ""
        whys.append(f"no Forgemark on a {side} the item can give may become a missing target")
    return None, "; ".join(whys)


def last_resort_choice(state, bp, acc, upcoming):
    """The last-resort step's Choice when it is the next step, else why not
    (None when the blueprint has no such step)."""
    step = next((s for s in bp.steps if s.goal == "last-resort"), None)
    if step is None:
        return None
    got, why = last_resort_plan(state, bp, acc, upcoming)
    if got is None:
        return why
    side, mod, currency, target = got
    return Choice(step, side, step.actions[0], [], currency=currency, missed=mod, awaits=target)


def last_resort_offer(state, bp):
    """What the helper would offer on this item (spec, "The offer"): the
    last-resort mark that would be the next step with the switch on, or None.
    None too where it is on already: the step is then simply next."""
    if state.last_resort:
        return None
    on = copy.deepcopy(state)
    on.last_resort = True
    ensure_bindings(on, bp)
    choice, _ = next_step(on, bp, accounting(on))
    return choice if choice is not None and choice.step.goal == "last-resort" else None


def offer_record(choice):
    return None if choice is None else {"side": choice.side, "currency": choice.named,
                                        "marked": marked_name(choice), "awaits": [choice.awaits.alias]}


def marked_name(choice):
    """The modifier a last-resort step marks, as recorded."""
    return "filler" if choice.missed.role == "filler" else choice.missed.alias


def forge_outcomes(state):
    """The forge's outcomes as (name, item) pairs (spec § "The last-resort
    mark", "The forge with an awaited target"): done, every awaited target in
    its mark's slot, and, where any is awaited, failed, with none of them. In
    both every mark is a fractured modifier. The model gives no chance."""
    waits = awaited(state)
    came = {id(m): alias for alias, m in waits.items()}
    out = []
    for name in ("done", "failed") if waits else ("done",):
        new = copy.deepcopy(state)
        for side in SIDES:
            for i, m in enumerate(state.item.side(side)):
                if m.mark:
                    alias = came.get(id(m)) if name == "done" else None
                    t = target_by_alias(state, alias) if alias else None
                    new.item.side(side)[i] = Mod(alias or m.alias, "target" if t else "junk", fractured=True,
                                                 family=t.family if t else None,
                                                 resistance=t.resistance if t else None)
        out.append((name, new))
    return out


# --- fitting an alternative --------------------------------------------------


def greater_fits(state, step, side, acc):
    if GREATER in state.blocked:
        return False
    free = acc[side].free if side else sum(acc[s].free for s in SIDES)
    if free < 2:
        return False
    if step.goal == "fill":
        return True
    if step.goal == "add-wanted":
        return sum(1 for t in placeable(state, step) if side is None or t.side == side) >= 2
    return False


def exaltation_omen_left_out(omen, acc):
    """Whether a side Exaltation omen on an Exalted Orb is left out (spec
    § "A side Exaltation omen with the other side full"): the side it names
    has a free slot and the other side has none, so the exalt lands there
    without it."""
    s = omen_side(omen)
    if omen not in SIDE_OMENS["exalt"].values() or s is None:
        return False
    return acc[s].free > 0 and acc[other(s)].free <= 0


def resolve_omens(state, step, side, action, acc):
    """The action's omens with the placeholders resolved; None when a
    `side-omen` has no side to resolve to. On an Exalted Orb a side
    Exaltation omen, literal or resolved, is left out while the other side
    is full, before the blocked list is read (`fit`)."""
    k = kind(action.currency)
    out = []
    for o in action.omens:
        if o == "side-omen":
            if side is None or k not in SIDE_OMENS:
                return None
            if k == "exalt" and exaltation_omen_left_out(SIDE_OMENS[k][side], acc):
                continue
            out.append(SIDE_OMENS[k][side])
        elif o == "greater-omen":
            if k != "exalt":
                raise ValueError("greater-omen is allowed on an Exalted Orb only")
            if greater_fits(state, step, side, acc):
                out.append(GREATER)
        elif o == "lord-omen":
            if k != "desecrate":
                raise ValueError("lord-omen is allowed on a desecration only")
            lord = lord_omen(state, step)
            if lord is not None:
                out.append(lord)
        elif k == "exalt" and exaltation_omen_left_out(o, acc):
            continue
        else:
            out.append(o)
    return out


def lord_omen(state, step):
    """What `lord-omen` resolves to on this step (spec § "`lord-omen`"): the
    lord omen of its bound target when that target is from the desecrated
    pool with one lord, the class is a lord class and the omen is not
    blocked; else None (nothing, no fallback)."""
    bound = state.bindings.get(step.bind) if step.bind else None
    if bound is None or state.cls not in LORD_CLASSES:
        return None
    t = target_by_alias(state, bound)
    if t.pool != "desecrated" or t.lord is None:
        return None
    omen = LORD_OMENS[t.lord]
    return None if omen in state.blocked else omen


def fit(state, step, side, index, acc):
    """(omens, "") when alternative `index` of `step` fits, else (None, why)."""
    action = step.actions[index]
    if action.currency in state.blocked:
        return None, "blocked"
    if state.cls == JEWELS and action.currency in MIN_LEVEL_GRADES:
        return None, "has a minimum modifier level, which only adds cost on a jewel"
    omens = resolve_omens(state, step, side, action, acc)
    if omens is None:
        return None, "no side for its side omen"
    if any(o in state.blocked for o in omens):
        return None, "blocked"
    item = state.item
    k = kind(action.currency)
    if k == "forge":
        return omens, ""
    if k in ("exalt", "augment", "transmute"):
        needs = {"exalt": "rare", "augment": "magic", "transmute": "normal"}[k]
        if item.rarity != needs:
            return None, f"needs a {needs} item"
        restricted = next((omen_side(o) for o in omens if omen_side(o)), None)
        if k == "exalt" and restricted is None and two_open_one_reserved(acc):
            return None, "an unrestricted exalt could take the reserved slot"
        lands = landing_sides(state, action.currency, omens)
        if side is not None:
            lands = [s for s in lands if s == side]
        if not lands:
            return None, "no free slot where it lands"
        if step.goal == "add-wanted" and not any(t.side in lands for t in placeable(state, step)):
            return None, "no target it can place where it lands"
        return omens, ""
    if k == "regal":
        # spec § "Regal, Alchemy and Chaos in state order": a magic item,
        # one modifier added under the rare caps (`regal-adds-one`)
        if item.rarity != "magic":
            return None, "needs a magic item"
        lands = landing_sides(state, action.currency, omens)
        if not any(t.side in lands for t in placeable(state, step)):
            return None, "no target it can place where it lands"
        return omens, ""
    if k == "alchemy":
        if item.rarity == "magic":
            return None, "what it keeps on a magic item is not stated"
        if item.rarity != "normal":
            return None, "needs a normal item"
        return omens, ""
    if k == "essence":
        if item.rarity != "magic":
            return None, "needs a magic item"
        bound = state.bindings.get("essence")
        t = target_by_alias(state, bound) if bound else None
        if t is None or t.essence != action.currency:
            return None, "does not add the bound target"
        if rare_cap(state, t.side) - len(item.side(t.side)) <= 0:
            return None, "no free slot where it lands"
        return omens, ""
    if k == "desecrate":
        if item.rarity != "rare" or side is None:
            return None, "needs a rare item and a side"
        if acc[side].free <= 0:
            return None, "no free slot on its side"
        if step.bind == "last-remaining" and side not in state.desecration_pool:
            return None, f"no desecrated {side} modifier for the class at the item level"
        return omens, ""
    if k == "reveal":
        return (omens, "") if any(m.unrevealed for m in item.mods()) else (None, "nothing to reveal")
    if k == "annul":
        if item.rarity not in ("magic", "rare"):
            return None, "needs a magic or rare item"
        restricted = next((omen_side(o) for o in omens if o in SIDE_OMENS["annul"].values()), None)
        if restricted is not None:
            if not any(m.is_target and not m.fractured for m in item.side(other(restricted))):
                return None, "the other side holds no target to protect"
        if not at_risk(state, action.currency, omens):
            return None, "nothing it could take"
        return omens, ""
    if k == "fracture":
        why = fracture_problem(state)
        return (None, why) if why else (omens, "")
    if k == "flux":
        makes, _ = FLUXES[action.currency]
        if any(m.resistance == makes and not m.unrevealed for m in item.mods()):
            return None, f"a {makes} resistance modifier is on the item, and a flux cannot make a second"
        if flux_target(state, step, action.currency) is None:
            return None, f"no missing target it can place is {makes} resistance"
        if not flux_convertible(state, action.currency):
            return None, "no resistance it converts is a non-target it can alter"
        return omens, ""
    if k == "swap":
        t = swap_target(state)
        if t is None:
            return None, "no missing target a swap currency it may use adds"
        got, why = swap_fit(state, t, side if omens else None)
        if got is not None:
            why = swap_on_unrevealed(got, bool(omens))
        return (None, why) if why else (omens, "")
    if k == "chaos" and WHITTLING not in omens and step.goal == "add-wanted":
        # the plain Chaos Orb's add (spec § "Regal, Alchemy and Chaos in
        # state order"): every modifier its removal may take a non-target
        if item.rarity != "rare":
            return None, "needs a rare item"
        risk = unfractured(state)
        if not risk and not only_fractured(state):
            return None, "nothing its removal could take"
        if any(m.is_target for _, m in risk):
            return None, "its removal may take a target"
        if not chaos_add_placeable(state):
            return None, "no missing target it can add whichever modifier its removal takes"
        return omens, ""
    if k == "chaos" and WHITTLING not in omens:
        if step.goal != "reroll":
            raise ValueError("a Chaos Orb without Omen of Whittling is modelled for the reroll and an add only")
        if item.rarity != "rare":
            return None, "needs a rare item"
        if not chaos_placeable(state):
            return None, "no missing target the Chaos Orb can add"
        return omens, ""
    if k == "chaos":
        if whittle_certain(state, side, erasure_side(omens)) is None:
            return None, "the whittle is not certain"
        for j in range(index + 1, len(step.actions)):
            if kind(step.actions[j].currency) != "annul":
                continue
            ann, _ = fit(state, step, side, j, acc)
            if ann is None:
                continue
            risk = at_risk(state, step.actions[j].currency, ann)
            if any(m.is_target for _, m in risk):
                return omens, ""
            return None, "no annulment that fits could take a target"
        return None, "no annulment that fits could take a target"
    raise ValueError(f"unhandled currency kind {k!r}")


@dataclass
class Choice:
    step: Step
    side: str | None
    action: Action
    omens: list
    # The currency as recorded: the action's, or for a swap the target's
    # swap currency, and for a mark step the mark currency.
    currency: str | None = None
    # The modifier a mark step marks, and a last-resort one's target.
    missed: Mod | None = None
    awaits: Target | None = None
    # The catalyst a Catalysing slam brings the item to 20% with.
    catalyst: str | None = None

    @property
    def kind(self):
        return kind(self.action.currency)

    @property
    def named(self):
        return self.currency or self.action.currency


def catalyst_count(item_level):
    """(count, counted level): the average number of catalysts from 0% to 20%
    quality at the item level, by the lowest counted level not below it, or
    the last one (spec § "Catalysing Exaltation in state order", "What one use
    spends"). Nothing is interpolated."""
    level, count = next(((lv, n) for lv, n in CATALYST_COUNTS if lv >= item_level), CATALYST_COUNTS[-1])
    return count, level


def cheapest_catalysing(off, grades):
    """The switch a route is planned with (the same section, "The choice"):
    None (off) or a grade, from the cost per finished item of the plan with
    the switch off and with each grade; None there: not fully priced, never
    finishing, or no Catalysing slam in it."""
    if off is None:
        return None
    best, best_cost = None, off
    for grade in EXALTS:
        cost = grades.get(grade)
        if cost is not None and best_cost - cost > CHAIN_TOLERANCE * max(best_cost, 1.0):
            best, best_cost = grade, cost
    return best


def catalysing_offer(state, step, side, index, acc):
    """(omens, catalyst) of a Catalysing alternative that is on offer and
    fits, else None: the step then reads the others as if it were not listed
    (the same section, "When an alternative is on offer")."""
    action = step.actions[index]
    if state.catalysing != action.currency or state.cls not in CATALYST_CLASSES:
        return None
    omens, _ = fit(state, step, side, index, acc)
    if omens is None:
        return None
    lands = landing_sides(state, action.currency, omens)
    catalyst = next((t.catalyst for t in placeable(state, step)
                     if t.side in lands and t.catalyst is not None and t.catalyst not in state.blocked), None)
    return (omens, catalyst) if catalyst is not None else None


def evaluate(state, step, acc, bp=None):
    """A Choice when `step` is a candidate, else the reason it is not. A mark
    step also reads the blueprint `bp`: whether it waits for one of its adds
    and whether one of its steps can use the freed place."""
    if step.guard and condition_failures(state, step.guard, acc):
        return "guard false"
    if step.when == "bound" and step.bind not in state.bindings:
        return "cannot bind"
    if not goal_open(state, step, acc):
        return "goal met"
    if step.goal == "mark":
        if bp is None:
            raise ValueError("a mark step is evaluated with its blueprint")
        got, why = mark_plan(state, bp, acc)
        if got is None:
            return "no alternative fits: " + why
        side, mod, currency = got
        return Choice(step, side, step.actions[0], [], currency=currency, missed=mod)
    if step.goal == "last-resort":
        # `next_step` asks it, over the step the other rules pick
        return "asked last, once the next step without it is known"
    side = None
    if step.side is not None:
        side = resolve_side(state, step, acc)
        if side is None:
            return "no side"
    whys = []
    swaps = []
    for i, action in enumerate(step.actions):
        if CATALYSING in action.omens:
            offer = catalysing_offer(state, step, side, i, acc)
            if offer is not None:
                return Choice(step, side, action, offer[0], catalyst=offer[1])
            continue
        omens, why = fit(state, step, side, i, acc)
        if omens is not None:
            if action.currency == SWAP:
                # the step's side is its target's, not its omen's
                t = swap_target(state)
                swaps.append(Choice(step, t.side, action, omens, currency=t.swap))
                continue
            return Choice(step, side, action, omens)
        whys.append(why)
    if swaps:
        # the first whose removal is certain, else the first that fits (spec
        # § "Safe swaps", "With a Crystallisation omen")
        return next((c for c in swaps if swap_loss(choice_swap_fit(state, c))[0] == 0), swaps[0])
    if whys and all(w == "blocked" for w in whys):
        return "every alternative blocked"
    return "no alternative fits: " + "; ".join(whys)


def removal_certain(state, choice):
    """Whether a removal's chosen alternative is certain to take only
    non-targets: a whittle is chosen only when certain; an annulment is
    certain when every modifier it may take is a non-target."""
    if choice.kind == "chaos":
        return True
    return all(not m.is_target for _, m in at_risk(state, choice.action.currency, choice.omens))


def certain_removal(state, choice):
    return choice.step.goal in REMOVALS and removal_certain(state, choice)


def light_waits(state, bp, step, acc):
    """The add-wanted step a `remove-desecrated` step guarded by
    `desecrated_unwanted = true` waits for, or None (spec § "A wrong reveal
    waits for the same-side exalt"): one that is a candidate on the side of
    a revealed desecrated non-target, with a free slot there (a step without
    `side`: one that can place a missing target there)."""
    if step.goal != "remove-desecrated" or ("desecrated_unwanted", True) not in step.guard:
        return None
    return same_side_add(state, bp, acc)


def same_side_add(state, bp, acc):
    """What `light_waits` and a mark step both wait for."""
    sides = {s for s, m in state.item.placed()
             if m.desecrated and not m.unrevealed and not m.is_target}
    open_sides = {s for s in sides if acc[s].free > 0}
    if not open_sides:
        return None
    for add in bp.steps:
        if add.goal != "add-wanted":
            continue
        got = evaluate(state, add, acc)
        if not isinstance(got, Choice):
            continue
        if got.side is not None:
            if got.side in open_sides:
                return add
        elif any(t.side in open_sides for t in placeable(state, add)):
            return add
    return None


def next_step(state, bp, acc, swaps=True):
    """The next step (spec §§ "Candidates and the next step", "Certain
    removals first" and "A wrong reveal waits for the same-side exalt"): the
    first candidate in file order, unless it is not a certain removal and a
    later candidate is a `remove-unwanted` step whose chosen alternative is
    certain; then the first such later one. A Light step that waits is not
    a candidate. A safe swap is not picked by file order: with `swaps`, it
    is the next step when the item as it stands is where § "Safe swaps"
    places it. With no target missing only the forge step is picked, and with
    a Bloodforged one alone missing only it, the fill that gives a Bloodvial
    a suffix and the last-resort mark. That mark is asked last, over what the
    other rules pick (spec § "The last-resort mark")."""
    if not missing(state):
        forge = next((evaluate(state, s, acc) for s in bp.steps if s.goal == "forge"), None)
        return (forge if isinstance(forge, Choice) else None), {}
    if ordinary_missing(state):
        picked, reasons = _next_without_last_resort(state, bp, acc, swaps)
    else:
        got = {s.id: evaluate(state, s, acc) for s in bp.steps if s.goal == "forge" or s.side == "to-mark"}
        picked = next((g for g in got.values() if isinstance(g, Choice)), None)
        reasons = {i: g for i, g in got.items() if not isinstance(g, Choice)}
    last = last_resort_choice(state, bp, acc, picked)
    if isinstance(last, Choice):
        return last, reasons
    if last is not None:
        reasons["mark-last-resort"] = last
    return picked, reasons


def _next_without_last_resort(state, bp, acc, swaps):
    """The next step but for the last-resort mark."""
    reasons = {}
    first = None
    picked = None
    for step in bp.steps:
        if is_swap_step(step) or step.goal == "last-resort":
            continue
        got = evaluate(state, step, acc, bp)
        if isinstance(got, Choice):
            add = light_waits(state, bp, step, acc)
            if add is not None:
                got = f"waits for {add.id}, an add on the revealed desecrated modifier's side"
        if not isinstance(got, Choice):
            reasons[step.id] = got
            continue
        if first is None:
            # a certain convert taken first is not passed over either (§ "A
            # flux in state order")
            if certain_removal(state, got) or certain_convert(state, got):
                picked = got
                break
            first = got
            continue
        if step.goal == "remove-unwanted" and removal_certain(state, got):
            picked = got
            break
    picked = picked or first
    if swaps:
        swap = safe_swap(state, bp, acc)
        if isinstance(swap, Choice):
            return swap, reasons
        if swap is not None:
            reasons["swap"] = swap
    return picked, reasons


def swap_spot(state, bp):
    """Where § "Safe swaps" places the swap on the route from this item, as
    the number of steps from it (this item is 0). The route is projected
    without the swap, every removal split by what it leaves behind, so the
    states it reaches form a tree; on each way through it the walk stops at
    the first state with no swap target. The answer is the earliest state,
    on any outcome, where the swap fits and its removal is certain; with
    none, the fitting state with the lowest chance of losing a target, the
    earliest on a tie; None when it fits nowhere. On a blueprint with no
    `reroll` step (§ "Safe swaps", "Only where it is certain") there is no
    lowest-loss fallback, and a state where an unrevealed desecrated
    modifier waits for the swap's target is no swap state. An awaited target
    has no lowest-loss state either (spec § "The last-resort mark"). At each
    state the swap is the alternative its step takes there, which on every
    blueprint leaves an unrevealed modifier alone (`swap_on_unrevealed`)."""
    rerolls = any(s.goal == "reroll" for s in bp.steps)
    step = next(s for s in bp.steps if is_swap_step(s))
    certain = None
    best = None
    frontier = [(0, state)]
    while frontier:
        depth, st = frontier.pop(0)
        t = swap_target(st)
        if t is None:
            continue
        swap = evaluate(st, step, accounting(st))
        got = choice_swap_fit(st, swap) if isinstance(swap, Choice) else None
        if got is not None and not rerolls and any(
                m.unrevealed and m.waits_for == t.alias for m in st.item.mods()):
            got = None
        if got is not None:
            lost, n = swap_loss(got)
            if lost == 0:
                certain = depth if certain is None else min(certain, depth)
            elif rerolls and t.alias not in awaited(st) and (best is None or (Fraction(lost, n), depth) < best):
                best = (Fraction(lost, n), depth)
        if depth >= STEP_CAP or certain is not None:
            continue
        ensure_bindings(st, bp)
        if not missing(st):
            continue
        choice, _ = next_step(st, bp, accounting(st), swaps=False)
        if choice is None:
            continue
        split = removal_split(st, choice)
        if split is not None:
            frontier.extend((depth + 1, o.state) for o in split)
            continue
        after = apply_hit(st, choice)
        if after.item != st.item:
            frontier.append((depth + 1, after))
    if certain is not None:
        return certain
    return best[1] if best else None


def safe_swap(state, bp, acc):
    """The swap Choice when it is the next step here, else the reason it is
    not (None when the blueprint has no swap step)."""
    step = next((s for s in bp.steps if is_swap_step(s)), None)
    if step is None:
        return None
    got = evaluate(state, step, acc)
    if not isinstance(got, Choice):
        return got
    spot = swap_spot(state, bp)
    if spot == 0:
        return got
    if spot is None and not any(s.goal == "reroll" for s in bp.steps):
        return "no state of the route has it fitting with a certain removal"
    return f"waits for a later state of the route where its removal is safer (state {spot})"


# --- the projection ----------------------------------------------------------


def removal_takes(state, choice):
    """(side, modifier) the removal takes if it hits."""
    item, omens, side = state.item, choice.omens, choice.side
    if choice.kind == "chaos":
        return side, whittle_certain(state, side, erasure_side(omens))
    if LIGHT in omens:
        for s, m in item.placed():
            if m.desecrated and not m.unrevealed and not m.is_target and not m.fractured:
                return s, m
        return None, None
    sides = [side] if side else list(SIDES)
    for s in sides:
        for _, m in take_order([(s, m) for m in item.side(s)]):
            if removable(m):
                return s, m
    return None, None


def _place(state, target, crafted=False):
    state.item.side(target.side).append(Mod(target.alias, "target", family=target.family, crafted=crafted,
                                            resistance=target.resistance))


def swap_takes(fit_):
    """(side, modifier) a swap's removal takes if it hits: a forced one its
    conflicting modifier; otherwise the first non-target it may take, in the
    item's order (prefixes first, then fillers, then marks), else the first
    it may take."""
    if fit_.forced is not None:
        return next((s, m) for s, m in fit_.at_risk if m is fit_.forced)
    ordered = take_order(fit_.at_risk)
    return next((p for p in ordered if not p[1].is_target), ordered[0])


def apply_hit(state, choice):
    new = copy.deepcopy(state)
    item = new.item
    step, omens, side = choice.step, choice.omens, choice.side
    k = choice.kind
    count = 2 if GREATER in omens else 1
    if k == "mark":
        return marked(state, side, choice.missed, choice.named)
    if k == "forge":
        return forge_outcomes(state)[0][1]
    if k == "fracture":
        for _, m in fracturable(new):
            if m.is_target:
                m.fractured = True
                break
        return new
    if k == "swap":
        got = choice_swap_fit(state, choice)
        s, taken = swap_takes(got)
        item.side(s).pop(state.item.side(s).index(taken))
        _place(new, target_by_alias(new, got.target.alias), crafted=True)
        return new
    if k == "flux":
        # the first match it may alter becomes its target at the floor, in
        # its own slot (§ "A flux in state order")
        t = flux_target(state, step, choice.action.currency)
        s, m = flux_convertible(state, choice.action.currency)[0]
        at = next(i for i, x in enumerate(state.item.side(s)) if x is m)
        turned = item.side(s)[at]
        turned.alias, turned.role, turned.level = t.alias, "target", None
        turned.family, turned.resistance, turned.crafted = t.family, t.resistance, False
        return new
    if k == "chaos" and step.goal == "add-wanted":
        # the plain Chaos Orb's add: its first take goes, its first aim is
        # placed (spec § "Regal, Alchemy and Chaos in state order"); beside
        # a lone fractured modifier nothing goes (`chaos-only-fractured-adds`)
        target = chaos_add_placeable(state)[0]
        take = chaos_add_takes(state)
        if take is not None:
            s, removed = take
            item.side(s).pop(state.item.side(s).index(removed))
        _place(new, target_by_alias(new, target.alias))
        return new
    if k == "alchemy":
        # rare with four fillers, two a side (`alchemy-two-two`)
        item.rarity = "rare"
        for s in SIDES:
            for _ in range(min(2, rare_cap(new, s) - len(item.side(s)))):
                new.fillers += 1
                item.side(s).append(Mod(f"filler-{new.fillers}", "filler"))
        return new
    if k == "chaos" and step.goal == "reroll":
        s, removed = reroll_one(state)
        target = chaos_placeable(state)[0]
        item.side(s).pop(state.item.side(s).index(removed))
        _place(new, target_by_alias(new, target.alias))
        return new
    if k in ("exalt", "augment", "transmute", "regal"):
        if k == "transmute":
            item.rarity = "magic"
        if k == "regal":
            item.rarity = "rare"
        if step.goal == "fill":
            for _ in range(count):
                new.fillers += 1
                item.side(side).append(Mod(f"filler-{new.fillers}", "filler"))
        else:
            for _ in range(count):
                lands = landing_sides(new, choice.action.currency, omens)
                if side is not None:
                    lands = [s for s in lands if s == side]
                can = [t for t in placeable(new, step) if t.side in lands]
                if not can:
                    break
                _place(new, can[0])
    elif k == "essence":
        item.rarity = "rare"
        _place(new, target_by_alias(new, new.bindings["essence"]))
    elif k == "desecrate":
        item.side(side).append(Mod("unrevealed", "junk", desecrated=True, unrevealed=True,
                                   waits_for=new.bindings.get(step.bind)))
    elif k == "reveal":
        for m in item.mods():
            if m.unrevealed:
                m.alias = m.waits_for or new.bindings.get(step.bind)
                m.role, m.unrevealed, m.level, m.waits_for = "target", False, None, None
                m.family = next((t.family for t in new.targets if t.alias == m.alias), None)
                m.resistance = next((t.resistance for t in new.targets if t.alias == m.alias), None)
                break
    else:
        s, taken = removal_takes(state, choice)
        if taken is not None:
            item.side(s).pop(state.item.side(s).index(taken))
    return new


# --- a removal split by what it leaves behind (spec §§ "Safe swaps", "The
# reroll cases") ---------------------------------------------------------------


@dataclass
class Outcome:
    """One outcome of a split removal: its share (given that the removal
    took a non-target), what it leaves behind, the item it leaves, and the
    route from there once projected."""
    share: Fraction
    leaves: dict
    state: State
    route: Route | None = None


def leaves_behind(state, before_reroll):
    """What an item left by a removal leaves behind for a later step, as the
    two lists of missing targets, in target order, the record names:
    `swap_conflict`, those whose swap currency a modifier on the item
    conflicts with, and `family_excludes`, those whose family a modifier on
    the item holds (`family-excludes`). Before a reroll the second is empty:
    a removal down leaves only modifiers a later removal down takes or the
    Chaos Orb replaces, and that one does not exclude its own family
    (`chaos-replacement-family`). A Bloodforged target is in neither: no add
    and no swap brings it."""
    families = {m.family for m in state.item.mods() if m.family}
    miss = [t for t in ordinary_missing(state) if t.family is not None and t.family in families]
    return {
        "swap_conflict": [t.alias for t in miss if t.swap is not None and t.swap not in state.blocked],
        "family_excludes": [] if before_reroll else [t.alias for t in miss],
    }


def _possible_takes(state, choice):
    """Every non-target a removal may take, as (side, modifier) pairs in the
    order its one fixed take is chosen from (§ "Projection"); None for a
    removal whose take is fixed (a whittle, Omen of Light, a forced swap)."""
    if choice.kind == "swap":
        got = choice_swap_fit(state, choice)
        if got.forced is not None:
            return None
        ordered = take_order(got.at_risk)
    elif choice.kind == "annul" and LIGHT not in choice.omens and choice.step.goal in REMOVALS:
        risk = at_risk(state, choice.action.currency, choice.omens)
        sides = [choice.side] + [s for s in SIDES if s != choice.side] if choice.side else list(SIDES)
        ordered = []
        for s in sides:
            ordered += take_order(p for p in risk if p[0] == s)
    else:
        return None
    return [p for p in ordered if not p[1].is_target]


def _take(state, choice, side, mod):
    """The item once the removal took `mod` (a swap's target then placed)."""
    new = copy.deepcopy(state)
    new.item.side(side).pop(state.item.side(side).index(mod))
    if choice.kind == "swap":
        _place(new, target_by_alias(new, swap_target(state).alias), crafted=True)
    return new


def removal_split(state, choice):
    """The outcomes of a removal whose possible takes leave different things
    behind (spec § "Safe swaps"), else None, when its one take stands. Each
    modifier it may take is equally likely (`removal-equally-likely`);
    takes that leave the same thing behind are one outcome with their
    shares summed, its item the one the first of them in the fixed take's
    order leaves. Outcomes come fewer entries in `leaves` first, then by
    their targets' places in target order: never by the item's listing."""
    takes = _possible_takes(state, choice)
    if not takes:
        return None
    before_reroll = choice.step.goal == "remove-down"
    groups = {}
    for s, m in takes:
        after = _take(state, choice, s, m)
        lv = leaves_behind(after, before_reroll)
        key = (tuple(lv["swap_conflict"]), tuple(lv["family_excludes"]))
        groups.setdefault(key, []).append((lv, after))
    if len(groups) < 2:
        return None
    place = {t.alias: i for i, t in enumerate(state.targets)}

    def order(key):
        conflict, excludes = key
        return (len(conflict) + len(excludes), [place[a] for a in conflict], [place[a] for a in excludes])

    return [Outcome(Fraction(len(groups[key]), len(takes)), groups[key][0][0], groups[key][0][1])
            for key in sorted(groups, key=order)]


@dataclass
class ProjectedStep:
    record: dict
    step: Step
    before: State
    accounting: dict
    after: State | None  # None on a split removal: each outcome has its own
    choice: Choice | None = None
    outcomes: list | None = None

    def afters(self):
        """The items this step leaves: one, or one per outcome."""
        return [o.state for o in self.outcomes] if self.outcomes else [self.after]


@dataclass
class Route:
    steps: list
    complete: bool = False
    kind: str | None = None  # the rejection, kebab case, as the engine serialises it
    why: str | None = None
    detail: object = None
    # A chaos reroll route's fractured non-target: the side whose slot it
    # holds for good (spec § "Chaos reroll").
    fractured_slot: str | None = None

    def record(self):
        if self.kind is not None:
            return {"rejected": {"kind": self.kind}}
        return {"complete": self.complete, "steps": _steps_record(self, False)}

    def reroll_record(self):
        """The record `reroll-cases.json` keeps: each step also says what a
        hit and a miss lead to, and the route names a fractured non-target's
        side (spec § "Chaos reroll"); a split removal carries its outcomes
        (§ "The reroll cases")."""
        if self.kind is not None:
            return {"rejected": {"kind": self.kind}}
        return {"complete": self.complete, "fractured_slot": self.fractured_slot,
                "steps": _steps_record(self, True)}

    def walk(self):
        """Every projected step, at every depth of the outcomes."""
        for ps in self.steps:
            yield ps
            for o in ps.outcomes or ():
                yield from o.route.walk()


def _steps_record(route, reroll, reach=None):
    """A route's steps as recorded. With `reroll`, each says what a hit and a
    miss lead to (`split` on a split removal); inside an outcome a swap
    carries `reach`, the product of the shares on the way to it."""
    out = []
    for i, ps in enumerate(route.steps):
        rec = dict(ps.record)
        if reach is not None and ps.choice.kind == "swap":
            rec["reach"] = float(reach)
        if reroll:
            last = i == len(route.steps) - 1
            rec["hit"] = "split" if ps.outcomes else ("done" if last and route.complete else "next")
            rec["miss"] = miss_kind(ps)
        if ps.outcomes:
            rec["outcomes"] = [_outcome_record(o, reroll, (Fraction(1) if reach is None else reach) * o.share)
                               for o in ps.outcomes]
        out.append(rec)
    return out


def _outcome_record(o, reroll, reach):
    rec = {"share": float(o.share),
           "leaves": {"swap_conflict": list(o.leaves["swap_conflict"]),
                      "family_excludes": list(o.leaves["family_excludes"])}}
    if o.route.kind is not None:
        rec["rejected"] = {"kind": o.route.kind}
    else:
        rec["complete"] = o.route.complete
        rec["steps"] = _steps_record(o.route, reroll, reach)
    return rec


def miss_kind(ps):
    """What a miss of a projected step leads to (spec § "Route chance and
    expected uses"): `none` for a step that cannot miss, `target-lost` for
    an uncertain removal (a swap's included), `repeat` for the reroll,
    `filler` for an add, `fractured-non-target` for a fracture,
    `wrong-reveal` for a reveal, `failed` for a forge with an awaited target."""
    rec, k = ps.record, ps.choice.kind
    if k == "forge":
        return "failed" if awaited(ps.before) else "none"
    if rec["goal"] in REMOVALS or k == "swap":
        return "none" if rec["certain"] else "target-lost"
    if k == "fracture":
        return "none" if rec["certain"] else "fractured-non-target"
    if k == "flux":
        return "none" if rec["certain"] else "target-lost"
    if rec["goal"] == "reroll":
        return "repeat"
    if rec["goal"] == "fill":
        return "none"
    if k in ("exalt", "augment", "transmute", "regal") or (k == "chaos" and rec["goal"] == "add-wanted"):
        return "filler"
    if k == "reveal":
        return "wrong-reveal"
    return "none"


def _record(state, choice, acc):
    rec = {
        "goal": choice.step.goal,
        "side": choice.side,
        "currency": choice.named,
        "omens": list(choice.omens),
    }
    if choice.step.goal in REMOVALS:
        if choice.kind == "chaos":
            rec["certain"] = True
        else:
            risk = at_risk(state, choice.action.currency, choice.omens)
            rec["certain"] = all(not m.is_target for _, m in risk)
    elif choice.kind == "fracture":
        rec["certain"] = all(m.is_target for _, m in fracturable(state))
    elif choice.kind == "flux":
        rec["certain"] = flux_certain(state, choice.action.currency)
    elif choice.kind == "swap":
        lost, _ = swap_loss(choice_swap_fit(state, choice))
        rec["certain"] = lost == 0
        # why the swap was taken here (spec § "Safe swaps")
        rec["placed"] = "certain" if lost == 0 else "lowest-loss"
    if choice.catalyst is not None:
        rec["catalyst"] = choice.catalyst
        rec["catalysts"] = None if state.item_level is None else catalyst_count(state.item_level)[0]
    marks, of = mark_loss(state, choice)
    if marks:
        rec["mark_loss"] = {"marks": marks, "of": of}
    if choice.step.goal == "last-resort":
        rec["marked"] = marked_name(choice)
        rec["awaits"] = [choice.awaits.alias]
    waits = awaited(state) if choice.kind == "forge" else {}
    if waits:
        rec["awaits"], rec["miss"] = list(waits), "failed"
    return rec


def plan(bp, case):
    """The route a state-ordered blueprint previews on the case's item, or
    its rejection (spec §§ "Rejections" and "Projection")."""
    state = State.from_case(case)
    if case.cls not in bp.classes:
        return Route([], kind="class-not-covered")
    acc = accounting(state)
    if not any(not condition_failures(state, s, acc) for s in bp.starts):
        return Route([], kind="no-start-fits")
    for s in SIDES:
        if sum(1 for t in state.targets if t.side == s) > rare_cap(state, s):
            return Route([], kind="targets-exceed-slots", detail=s)
    fractured_slot = None
    if bp.reroll:
        why = fractured_slot_problem(state)
        if why is not None:
            return Route([], kind="fractured-slot-used", detail=why)
        fractured_slot = next((s for s, m in state.item.placed() if m.fractured and not m.is_target), None)
    if (any(t.pool == "desecrated" for t in missing(state))
            and not any(st.goal == "desecrate" for st in bp.steps)):
        return Route([], kind="desecrated-target-unplaced")
    route = _project(state, bp, 0)
    route.fractured_slot = fractured_slot if route.kind is None else None
    return route


def _project(state, bp, depth):
    """The steps from `state`, `depth` steps after the start (the step cap
    counts the steps on one way from the start to an end). A removal that
    splits ends the list, and each of its outcomes is projected on."""
    steps = []
    while True:
        ensure_bindings(state, bp)
        # done, unless a mark still waits for the blueprint's forge
        if not missing(state) and not (marks_on(state) and any(s.goal == "forge" for s in bp.steps)):
            return Route(steps, complete=True)
        if depth + len(steps) >= STEP_CAP:
            return Route(steps, kind="route-cannot-finish", why="step-cap")
        acc = accounting(state)
        choice, reasons = next_step(state, bp, acc)
        if choice is None:
            return Route(steps, kind="route-cannot-finish", why="no-candidate", detail=reasons)
        split = removal_split(state, choice)
        if split is not None:
            steps.append(ProjectedStep(_record(state, choice, acc), choice.step, state, acc, None, choice,
                                       outcomes=split))
            for o in split:
                o.route = _project(o.state, bp, depth + len(steps))
            return Route(steps, complete=all(o.route.kind is None and o.route.complete for o in split))
        after = apply_hit(state, choice)
        if after.item == state.item:
            return Route(steps, kind="route-cannot-finish", why="no-change", detail=choice.step.id)
        steps.append(ProjectedStep(_record(state, choice, acc), choice.step, state, acc, after, choice))
        state = after


def fractured_slot_problem(state):
    """Why a fractured non-target leaves the targets no room, or None (spec
    § "Chaos reroll"): on a side, the targets and the fractured non-targets
    together exceed the rare limit, or a target shares a family with one."""
    fixed = [(s, m) for s, m in state.item.placed() if m.fractured and not m.is_target]
    for s in SIDES:
        held = sum(1 for fs, _ in fixed if fs == s)
        if held and sum(1 for t in state.targets if t.side == s) + held > rare_cap(state, s):
            return f"the fractured {s} leaves too few {s} slots for the targets"
    families = {m.family for _, m in fixed if m.family}
    for t in state.targets:
        if t.family is not None and t.family in families:
            return f"target {t.alias} shares its family with a fractured modifier"
    return None


# --- invariants a projected step must keep ----------------------------------


def omen_problems(pstep):
    """What a projected step is missing or gets wrong in its omen list."""
    rec, acc = pstep.record, pstep.accounting
    k = pstep.choice.kind if pstep.choice is not None else kind(rec["currency"])
    omens, side = rec["omens"], rec["side"]
    problems = []
    sided = [o for o in omens if omen_side(o)]
    for o in sided:
        # a swap's side is where its modifier lands, its omen's where its
        # removal comes from
        if side is not None and omen_side(o) != side and k != "swap":
            problems.append(f"{o} restricts to the other side than {side}")
        if k == "swap" and not rec["certain"]:
            problems.append(f"{o} on a swap whose removal it does not make certain")
        family = next(f for f, m in SIDE_OMENS.items() if o in m.values())
        if family != k:
            problems.append(f"{o} does not go with {rec['currency']}")
        elif k == "chaos" and WHITTLING not in omens:
            problems.append(f"{o} on a Chaos Orb without Omen of Whittling")
    if GREATER in omens:
        if k != "exalt":
            problems.append("Greater Exaltation on a currency that is not an Exalted Orb")
        if not sided and all(acc[s].open for s in SIDES):
            problems.append("Greater Exaltation without a side omen while both sides are open")
    if k == "exalt" and not sided and two_open_one_reserved(acc):
        problems.append("an unrestricted exalt while a reserved side shares the open slots")
    if k == "exalt":
        for o in sided:
            if exaltation_omen_left_out(o, acc):
                problems.append(f"{o} beside a full {other(omen_side(o))} side: the exalt lands "
                                "on the open side without it")
    if (k == "desecrate" and side is not None and SIDE_OMENS["desecrate"][side] not in omens
            and SIDE_OMENS["desecrate"][side] not in pstep.before.blocked):
        problems.append(f"a {side} desecration without its Necromancy omen")
    lords = [o for o in omens if o in LORD_OMENS.values()]
    # every v2 desecration carries `lord-omen`, the plain bone taken when
    # the Necromancy omen is blocked included
    want = lord_omen(pstep.before, pstep.step) if k == "desecrate" else None
    if lords != ([want] if want else []):
        problems.append(f"lord omens {lords}, the bound target asks {want or 'none'}")
    if k == "reveal" and ECHOES not in omens and ECHOES not in pstep.before.blocked:
        problems.append("a reveal without Omen of Abyssal Echoes")
    return problems


# --- the listed blueprint, for the baselines only ---------------------------


def listed_blueprint_path():
    for p in LISTED_PATHS:
        if p.is_file():
            return p
    raise FileNotFoundError("no fill-desecrate-exalt.toml at " + ", ".join(map(str, LISTED_PATHS)))


def read_listed(path):
    with open(path, "rb") as f:
        bp = tomllib.load(f)
    if bp.get("order", "listed") != "listed":
        raise ValueError(f"{path} is not a listed blueprint")
    return bp


def _listed_start_holds(state, cond):
    for key, want in cond.items():
        if key == "rarity":
            ok = state.item.rarity in want
        elif key == "wanted_at_least":
            ok = len(present(state)) >= want
        elif key == "fractured_wanted":
            fractured = [m for m in state.item.mods() if m.fractured]
            ok = bool(fractured) and all(m.is_target for m in fractured) if want else not fractured
        elif key == "essence_binds":
            ok = (essence_target(state) is not None) == want
        else:
            raise ValueError(f"the listed reading does not model the start key {key!r}")
        if not ok:
            return False
    return True


def listed_first_step(bp, case):
    """A listed blueprint's starts as written, and the first fitting action
    of its first step that applies, as written (spec § "Listed order")."""
    state = State.from_case(case)
    if case.cls not in bp.get("classes", []):
        return {"rejected": {"kind": "class-not-covered"}}
    if not any(_listed_start_holds(state, s) for s in bp.get("start", [])):
        return {"rejected": {"kind": "no-start-fits"}}
    if not missing(state):
        return {"done": True}
    for step in bp.get("step", []):
        bound = None
        if step.get("when") == "bound":
            if step.get("bind") == "essence":
                t = essence_target(state) if state.item.rarity == "magic" else None
            elif step.get("bind") == "hardest":
                t = hardest_target(state)
            else:
                raise ValueError(f"the listed reading does not model bind {step.get('bind')!r}")
            if t is None:
                continue
            bound = t
        if step["goal"] != "add-wanted":
            raise ValueError(f"the listed reading reached a {step['goal']!r} step")
        for action in step.get("action", []):
            currency, omens = action["currency"], list(action.get("omens", []))
            if any(o in ("side-omen", "greater-omen") for o in omens):
                raise ValueError("the listed reading does not resolve placeholders")
            if currency in state.blocked or any(o in state.blocked for o in omens):
                continue
            k = kind(currency)
            if k == "essence" and (bound is None or bound.essence != currency):
                continue
            if k == "exalt" and (state.item.rarity != "rare"
                                 or not landing_sides(state, currency, omens)):
                continue
            return {"step": step["id"], "currency": currency, "omens": omens}
    return {"rejected": {"kind": "no-alternative-fits"}}


# --- the spec's tables --------------------------------------------------------


def _section(text, heading):
    start = text.find("\n" + heading + "\n")
    if start < 0:
        raise ValueError(f"the spec has no {heading!r}")
    rest = text[start + len(heading) + 2:]
    ends = [i for i in (rest.find("\n## "), rest.find("\n### ")) if i >= 0]
    return rest[:min(ends)] if ends else rest


def _rows(section):
    for line in section.splitlines():
        if line.startswith("| `"):
            yield [c.strip() for c in line.strip().strip("|").split("|")]


def spec_facts(text):
    """The facts table's rows: id, label, fact, source."""
    out = []
    for cells in _rows(_section(text, "## Facts")):
        if len(cells) != 4:
            raise ValueError(f"a facts row has {len(cells)} cells: {cells}")
        out.append({"id": cells[0].strip("`"), "label": cells[1], "fact": cells[2], "source": cells[3]})
    return out


def fact_problems(row):
    problems = []
    if row["label"] not in LABELS:
        problems.append(f"label {row['label']!r} is not one of {LABELS}")
    if "https://" not in row["source"]:
        problems.append("the source names no URL")
    if not FETCHED.search(row["source"]):
        problems.append("the source does not say when it was fetched")
    if not row["fact"].strip():
        problems.append("the fact is empty")
    return problems


def relied_on_table(text):
    """Fact id -> the blueprint ids the spec says rely on it."""
    out = {}
    for cells in _rows(_section(text, "### Which blueprint relies on which not-established fact")):
        names = [n.strip().strip("`") for n in cells[1].split(",")]
        out[cells[0].strip("`")] = [n for n in names if n and n != "none"]
    return out


# --- the reveal's estimate (spec § "Reveal odds") -----------------------------


def reveal_chance(exclusive_pool, exclusive_hits, ordinary, echoes):
    """The chance one reveal offers a target, or None when it is unknown.

    `exclusive_pool` is n, the exclusive modifiers that can be offered on
    the side; `exclusive_hits` is h, the aimed ones among them (a share of
    tiers may make it fractional); `ordinary` is q, the chance one Exalted
    Orb draw on the side adds an aimed ordinary modifier, drawn at the
    level `reveal_draw_level` gives the bone the reveal assumes (0 with
    none aimed, None when unknown); `echoes` is whether Omen of Abyssal Echoes'
    reroll counts. Inputs no item can give raise ValueError.
    """
    if exclusive_pool < 0 or exclusive_hits < 0 or exclusive_hits > exclusive_pool:
        raise ValueError(f"exclusive hits {exclusive_hits} of a pool of {exclusive_pool}")
    if ordinary is not None and not 0 <= ordinary <= 1:
        raise ValueError(f"ordinary chance {ordinary} is not a fraction")
    if ordinary is None:
        return None
    if exclusive_hits > 0 and not EXCLUSIVE_EQUAL_WEIGHT:
        return None
    if exclusive_pool > 0:
        miss = (1 - exclusive_hits / exclusive_pool) * (1 - ordinary) ** 2
    else:
        miss = (1 - ordinary) ** 3
    if echoes:
        miss = miss ** 2
    return 1 - miss


# The bones whose Minimum Modifier Level carries to the reveal's ordinary
# draws, and that level (`ancient-bone-reveal-level`, not established).
ANCIENT_BONES = ("ancient-jawbone", "ancient-rib", "ancient-collarbone")
ANCIENT_BONE_LEVEL = 40


def reveal_draw_level(bone):
    """The level a reveal's ordinary draws take after `bone`, a catalogue
    id or None: 40 after an Ancient bone, None after any other bone, with
    no bone, and for an id that is not a bone (spec § "Reveal odds", "The
    parity file")."""
    return ANCIENT_BONE_LEVEL if bone in ANCIENT_BONES else None


def load_reveal_file(path=None):
    return json.loads(Path(path or REVEAL_ODDS).read_text(encoding="utf-8"))


def load_reveal_cases(path=None):
    return load_reveal_file(path)["cases"]


def reveal_problems(path=None):
    """Each recorded reveal case whose chance departs from `reveal_chance`,
    and each `draw_levels` entry whose level departs from
    `reveal_draw_level`; a file without `draw_levels` is one problem."""
    problems = []
    data = load_reveal_file(path)
    for c in data["cases"]:
        want = c["chance"]
        got = reveal_chance(c["exclusive_pool"], c["exclusive_hits"], c["ordinary"], c["echoes"])
        same = (got is None and want is None) or (
            got is not None and want is not None and abs(got - want) < REVEAL_TOLERANCE)
        if not same:
            problems.append(f"{c['id']} / reveal_chance: recorded {json.dumps(want)}, model {json.dumps(got)}")
    levels = data.get("draw_levels")
    if not levels:
        problems.append("draw_levels / reveal_draw_level: the file records no draw level")
    for c in levels or []:
        want = c["level"]
        got = reveal_draw_level(c["bone"])
        if want != got:
            problems.append(f"{c['id']} / reveal_draw_level: recorded {json.dumps(want)}, model {json.dumps(got)}")
    return problems


# --- the chaos reroll's case file (spec § "Chaos reroll") --------------------


def load_reroll_cases(path=None):
    raw = json.loads(Path(path or REROLL_CASES).read_text(encoding="utf-8"))
    return [case_from_dict(c) for c in raw["cases"]]


def reroll_computed(case):
    return {bp_id: plan(bp, case).reroll_record() for bp_id, bp in REROLL_BLUEPRINTS.items()}


def reroll_problems(path=None):
    """Each reroll case whose recorded route departs from the model's (a
    split's `share` and a swap's `reach` within 1e-9)."""
    problems = []
    for case in load_reroll_cases(path):
        got = reroll_computed(case)
        for bp_id in REROLL_BLUEPRINTS:
            want = case.expect.get(bp_id)
            if want is None or not _close(want, got[bp_id]):
                problems.append(f"{case.id} / {bp_id}: recorded {json.dumps(want)}, "
                                f"model {json.dumps(got[bp_id])}")
    return problems


# --- the marks' case files (spec §§ "Marks as recovery", "The last-resort
# mark" and "A Bloodforged target") --------------------------------------------


def load_marks_cases(path=None):
    raw = json.loads(Path(path or MARKS_CASES).read_text(encoding="utf-8"))
    return [case_from_dict(c) for c in raw["cases"]]


def marks_computed(case):
    """The four v2 routes and `chaos-reroll`'s, in `cases.json`'s form."""
    return {bp_id: plan(bp, case).record() for bp_id, bp in mark_blueprints().items()}


def mark_blueprints():
    """The model's blueprints that carry the marks' steps."""
    return {**BLUEPRINTS, "chaos-reroll": REROLL_BLUEPRINTS["chaos-reroll"]}


def offers_computed(case):
    """Per blueprint, what the helper would offer on the case's item."""
    return {bp_id: offer_record(last_resort_offer(State.from_case(case), bp))
            for bp_id, bp in mark_blueprints().items()}


def last_resort_problems(path=None):
    """Each last-resort case whose recorded route or offer departs from the
    model's."""
    path = path or LAST_RESORT_CASES
    problems = marks_problems(path)
    for case in load_marks_cases(path):
        if case.offer is not None and case.offer != offers_computed(case):
            problems.append(f"{case.id} / offer: recorded {json.dumps(case.offer)}, "
                            f"model {json.dumps(offers_computed(case))}")
    return problems


# --- the Catalysing slam's case file (spec § "Catalysing Exaltation in state
# order") ----------------------------------------------------------------------


def load_catalysing(path=None):
    return json.loads(Path(path or CATALYSING_CASES).read_text(encoding="utf-8"))


def catalysing_computed(case):
    """Every route with a side slam, in `cases.json`'s form."""
    return {bp_id: plan(bp, case).record() for bp_id, bp in {**BLUEPRINTS, **REROLL_BLUEPRINTS}.items()}


def catalysing_problems(path=None):
    """Each recorded route, catalyst count and choice that departs from the
    model's."""
    data = load_catalysing(path)
    problems = []
    for raw in data["cases"]:
        case = case_from_dict(raw)
        for bp_id, got in catalysing_computed(case).items():
            want = case.expect.get(bp_id)
            if want is None or not _close(want, got):
                problems.append(f"{case.id} / {bp_id}: recorded {json.dumps(want)}, model {json.dumps(got)}")
    for c in data["counts"]:
        got = catalyst_count(c["item_level"])
        if got != (c["count"], c["counted_level"]):
            problems.append(f"count at {c['item_level']}: recorded {c['count']} of {c['counted_level']}, model {got}")
    for c in data["choices"]:
        got = cheapest_catalysing(c["off"], c["grades"])
        if got != c["expect"]:
            problems.append(f"{c['id']} / choice: recorded {json.dumps(c['expect'])}, model {json.dumps(got)}")
    return problems


def marks_problems(path=None):
    """Each marks case whose recorded route departs from the model's."""
    problems = []
    for case in load_marks_cases(path):
        for bp_id, got in marks_computed(case).items():
            want = case.expect.get(bp_id)
            if want is None or not _close(want, got):
                problems.append(f"{case.id} / {bp_id}: recorded {json.dumps(want)}, model {json.dumps(got)}")
    return problems


# --- the route chain (spec § "Route chance and expected uses") ---------------


TERMINALS = ("done", "failed")


def _chain_states(chain):
    """The chain's states by id, each checked: an outcome goes to a state or
    a terminal; a known state's chances are fractions that sum to 1; a state
    whose odds are unknown says why."""
    states = {}
    for st in chain["states"]:
        sid = st["id"]
        if sid in TERMINALS or sid in states:
            raise ValueError(f"chain {chain['id']!r}: state id {sid!r}")
        states[sid] = st
    if chain["start"] not in states:
        raise ValueError(f"chain {chain['id']!r}: start {chain['start']!r} is not a state")
    for sid, st in states.items():
        if "unknown" in st:
            if not str(st["unknown"]).strip():
                raise ValueError(f"chain {chain['id']!r}: state {sid!r} is unknown with no reason")
            continue
        outs = st["outcomes"]
        for o in outs:
            if o["to"] not in states and o["to"] not in TERMINALS:
                raise ValueError(f"chain {chain['id']!r}: state {sid!r} goes to {o['to']!r}")
            if o["chance"] is None or not 0 <= o["chance"] <= 1:
                raise ValueError(f"chain {chain['id']!r}: state {sid!r} has chance {o['chance']!r}")
        if abs(sum(o["chance"] for o in outs) - 1) > CHAIN_TOLERANCE:
            raise ValueError(f"chain {chain['id']!r}: the chances of state {sid!r} do not sum to 1")
        if st.get("label") is not None and st["label"] not in CHAIN_LABELS[1:]:
            raise ValueError(f"chain {chain['id']!r}: state {sid!r} label {st['label']!r}")
    return states


def _invert(a):
    """The inverse of a square matrix, by Gauss-Jordan elimination with
    partial pivoting; ValueError when it is singular."""
    n = len(a)
    m = [row[:] + [1.0 if i == j else 0.0 for j in range(n)] for i, row in enumerate(a)]
    for col in range(n):
        pivot = max(range(col, n), key=lambda r: abs(m[r][col]))
        if abs(m[pivot][col]) < 1e-15:
            raise ValueError("the chain can loop for ever: a state never reaches an end")
        m[col], m[pivot] = m[pivot], m[col]
        p = m[col][col]
        m[col] = [x / p for x in m[col]]
        for r in range(n):
            if r != col and m[r][col] != 0.0:
                f = m[r][col]
                m[r] = [x - f * y for x, y in zip(m[r], m[col])]
    return [row[n:] for row in m]


def solve_chain(chain):
    """The route's chance, its label, the expected uses of every catalogue
    item, the average tries of each step, and, when a step's odds are
    unknown, that step and the partial total, solved exactly as an absorbing
    chain (spec § "Route chance and expected uses").

    `uses` and `partial` are expected uses over one attempt, which ends at
    done, failed or (for `partial`) the first unknown step. A step's tries
    are its expected uses on an attempt that reaches it. The step an unknown
    route names is the first unknown state a breadth-first walk from the
    start meets, outcomes in their listed order."""
    states = _chain_states(chain)
    start = chain["start"]
    order, seen, queue, first_unknown = [], {start}, [start], None
    while queue:
        sid = queue.pop(0)
        if sid in TERMINALS:
            continue
        order.append(sid)
        st = states[sid]
        if "unknown" in st:
            first_unknown = first_unknown or sid
            continue
        for o in st["outcomes"]:
            if o["chance"] > 0 and o["to"] not in seen:
                seen.add(o["to"])
                queue.append(o["to"])
    if len(order) > STATE_CAP:
        return {"chance": None, "label": "unknown", "uses": None, "tries": {},
                "unknown": {"state": None, "step": None,
                            "reason": f"the route has more than {STATE_CAP} states"},
                "partial": None}
    transient = [s for s in order if "unknown" not in states[s]]
    idx = {s: i for i, s in enumerate(transient)}
    n = len(transient)
    a = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    for s in transient:
        for o in states[s]["outcomes"]:
            if o["to"] in idx:
                a[idx[s]][idx[o["to"]]] -= o["chance"]
    inv = _invert(a) if n else []
    visits = {s: inv[idx[start]][idx[s]] for s in transient} if start in idx else {}
    uses = {}
    for s in transient:
        for item_id, count in states[s].get("uses", {}).items():
            uses[item_id] = uses.get(item_id, 0.0) + visits[s] * count
    tries = {s: inv[idx[s]][idx[s]] for s in transient}
    if first_unknown is not None:
        st = states[first_unknown]
        return {"chance": None, "label": "unknown", "uses": None, "tries": tries,
                "unknown": {"state": first_unknown, "step": st["step"], "reason": st["unknown"]},
                "partial": uses}
    chance = sum(visits[s] * o["chance"] for s in transient for o in states[s]["outcomes"]
                 if o["to"] == "done")
    labels = {states[s].get("label") for s in transient} - {None}
    label = next((lb for lb in CHAIN_LABELS if lb in labels), None)
    return {"chance": chance, "label": label, "uses": uses, "tries": tries,
            "unknown": None, "partial": None}


def simulate_chain(chain, tries=SIM_TRIES, seed=SIM_SEED):
    """The same chain run `tries` times with a fixed seed: the share of
    attempts that end done and the mean uses of every catalogue item until
    an attempt ends (done, failed or an unknown step), each with its
    standard error. Deterministic for a given seed."""
    states = _chain_states(chain)
    rng = random.Random(seed)
    done = 0
    sums, squares = {}, {}
    names = sorted({k for st in states.values() for k in st.get("uses", {})})
    for _ in range(tries):
        sid = chain["start"]
        run = dict.fromkeys(names, 0.0)
        for _ in range(SIM_STEP_LIMIT):
            if sid in TERMINALS or "unknown" in states[sid]:
                break
            st = states[sid]
            for item_id, count in st.get("uses", {}).items():
                run[item_id] += count
            r, acc, nxt = rng.random(), 0.0, None
            for o in st["outcomes"]:
                if o["chance"] <= 0:
                    continue
                acc += o["chance"]
                nxt = o["to"]
                if r < acc:
                    break
            sid = nxt
        else:
            raise ValueError(f"chain {chain['id']!r}: an attempt ran past {SIM_STEP_LIMIT} steps")
        done += sid == "done"
        for k, x in run.items():
            sums[k] = sums.get(k, 0.0) + x
            squares[k] = squares.get(k, 0.0) + x * x
    p = done / tries
    mean = {k: sums[k] / tries for k in names}
    se = {k: math.sqrt(max(0.0, squares[k] / tries - mean[k] ** 2) * tries / (tries - 1) / tries)
          for k in names}
    return {"chance": p, "chance_se": math.sqrt(p * (1 - p) / tries), "uses": mean, "uses_se": se}


def simulation_problems(chain, tries=SIM_TRIES, seed=SIM_SEED):
    """Where the exact solution lies more than SIM_ERRORS standard errors
    from the seeded simulation's estimate."""
    exact, sim = solve_chain(chain), simulate_chain(chain, tries, seed)
    problems = []
    if exact["chance"] is not None:
        if abs(exact["chance"] - sim["chance"]) > SIM_ERRORS * sim["chance_se"] + CHAIN_TOLERANCE:
            problems.append(f"{chain['id']}: chance {exact['chance']} exact, {sim['chance']} simulated")
    totals = exact["uses"] if exact["uses"] is not None else exact["partial"] or {}
    for k in set(totals) | set(sim["uses"]):
        want, got = totals.get(k, 0.0), sim["uses"].get(k, 0.0)
        if abs(want - got) > SIM_ERRORS * sim["uses_se"].get(k, 0.0) + CHAIN_TOLERANCE:
            problems.append(f"{chain['id']}: uses of {k} {want} exact, {got} simulated")
    return problems


def recommend(routes):
    """Between the two routes of an unfractured start, given as [(id,
    solve_chain result)], the one with the lower expected currency uses per
    finished craft: one attempt's uses of every catalogue item over its
    chance, a failed attempt counted as starting again on a like item (spec
    § "Route chance and expected uses"). Nothing is recommended while either
    route's chance or uses are unknown, or on a tie; a route that never
    finishes (chance 0) is never recommended."""
    per, missing_ = {}, []
    for rid, r in routes:
        if r["chance"] is None or r["uses"] is None:
            per[rid] = None
            missing_.append(rid)
        elif r["chance"] <= CHAIN_TOLERANCE:
            per[rid] = None
        else:
            per[rid] = sum(r["uses"].values()) / r["chance"]
    best = None
    if not missing_:
        known = sorted((v, rid) for rid, v in per.items() if v is not None)
        if len(known) == 1:
            best = known[0][1]
        elif len(known) > 1 and known[1][0] - known[0][0] > CHAIN_TOLERANCE * max(1.0, known[1][0]):
            best = known[0][1]
    return {"recommended": best, "per_craft": per, "missing": missing_}


def _close(want, got, tol=CHAIN_TOLERANCE):
    """Whether two recorded values agree, numbers within `tol`."""
    if isinstance(want, bool) or isinstance(got, bool):
        return want == got
    if isinstance(want, (int, float)) and isinstance(got, (int, float)):
        return abs(want - got) <= tol
    if isinstance(want, dict) and isinstance(got, dict):
        return want.keys() == got.keys() and all(_close(want[k], got[k], tol) for k in want)
    if isinstance(want, list) and isinstance(got, list):
        return len(want) == len(got) and all(_close(a, b, tol) for a, b in zip(want, got))
    return want == got


def load_route_chance(path=None):
    return json.loads(Path(path or ROUTE_CHANCE).read_text(encoding="utf-8"))


def chance_computed(data):
    solved = {c["id"]: solve_chain(c) for c in data["chains"]}
    recs = {r["id"]: recommend([(rid, solved[rid]) for rid in r["routes"]])
            for r in data.get("recommendations", [])}
    return solved, recs


def chance_problems(path=None):
    """Each recorded chain or recommendation that departs from the model."""
    data = load_route_chance(path)
    solved, recs = chance_computed(data)
    problems = []
    for c in data["chains"]:
        if not _close(c["expect"], solved[c["id"]]):
            problems.append(f"{c['id']} / chain: recorded {json.dumps(c['expect'])}, "
                            f"model {json.dumps(solved[c['id']])}")
    for r in data.get("recommendations", []):
        if not _close(r["expect"], recs[r["id"]]):
            problems.append(f"{r['id']} / recommendation: recorded {json.dumps(r['expect'])}, "
                            f"model {json.dumps(recs[r['id']])}")
    return problems


# --- command line -----------------------------------------------------------


def computed(case):
    out = {bp_id: plan(bp, case).record() for bp_id, bp in BLUEPRINTS.items()}
    result = {"expect": out}
    if case.listed is not None:
        result["listed"] = listed_first_step(read_listed(listed_blueprint_path()), case)
    return result


def check(path=CASES, reveal_path=None, reroll_path=None, chance_path=None, marks_path=None,
          last_resort_path=None, catalysing_path=None):
    problems = (reveal_problems(reveal_path) + reroll_problems(reroll_path) + chance_problems(chance_path)
                + marks_problems(marks_path) + last_resort_problems(last_resort_path)
                + catalysing_problems(catalysing_path))
    for case in load_cases(path):
        got = computed(case)
        for bp_id in BLUEPRINTS:
            want = case.expect.get(bp_id)
            if want != got["expect"][bp_id]:
                problems.append(f"{case.id} / {bp_id}: recorded {json.dumps(want)}, "
                                f"model {json.dumps(got['expect'][bp_id])}")
        if case.listed is not None and case.listed != got["listed"]:
            problems.append(f"{case.id} / fill-desecrate-exalt: recorded {json.dumps(case.listed)}, "
                            f"model {json.dumps(got['listed'])}")
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(prog="py -3 -m tools.crafting_helper.slot_model", description=__doc__.split("\n")[0])
    ap.add_argument("command", choices=["check", "show"])
    ap.add_argument("--cases", default=str(CASES))
    ap.add_argument("--reveal", default=str(REVEAL_ODDS))
    ap.add_argument("--reroll", default=str(REROLL_CASES))
    ap.add_argument("--chance", default=str(ROUTE_CHANCE))
    ap.add_argument("--marks", default=str(MARKS_CASES))
    ap.add_argument("--last-resort", default=str(LAST_RESORT_CASES))
    ap.add_argument("--catalysing", default=str(CATALYSING_CASES))
    args = ap.parse_args(argv)
    if args.command == "show":
        print(json.dumps({c.id: computed(c) for c in load_cases(args.cases)}, indent=2))
        print(json.dumps({c["id"]: reveal_chance(c["exclusive_pool"], c["exclusive_hits"], c["ordinary"],
                                                 c["echoes"]) for c in load_reveal_cases(args.reveal)}, indent=2))
        print(json.dumps({c["id"]: reveal_draw_level(c["bone"])
                          for c in load_reveal_file(args.reveal).get("draw_levels") or []}, indent=2))
        print(json.dumps({c.id: reroll_computed(c) for c in load_reroll_cases(args.reroll)}, indent=2))
        solved, recs = chance_computed(load_route_chance(args.chance))
        print(json.dumps({"chains": solved, "recommendations": recs}, indent=2))
        print(json.dumps({c.id: marks_computed(c) for c in load_marks_cases(args.marks)}, indent=2))
        print(json.dumps({c.id: {"expect": marks_computed(c), "offer": offers_computed(c)}
                          for c in load_marks_cases(args.last_resort)}, indent=2))
        print(json.dumps({c["id"]: catalysing_computed(case_from_dict(c))
                          for c in load_catalysing(args.catalysing)["cases"]}, indent=2))
        return 0
    problems = check(args.cases, args.reveal, args.reroll, args.chance, args.marks, args.last_resort, args.catalysing)
    for p in problems:
        print(p)
    print("ok" if not problems else f"{len(problems)} difference(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
