# No Guesswork: the Ambient's Unread Default

Backs [`AGENTS.md` § "No Guesswork: Read or Measure Every Link Before You Claim or Ship"](../../AGENTS.md#no-guesswork-read-or-measure-every-link-before-you-claim-or-ship).
Unlike the other stories here, this one comes from the sister project
MegaBolt, an Unreal Engine game mod (workorder
`first-person-sheet-room-light`, 2026-12-06 to 2026-12-07). The engine
names below are Unreal's; the rule is engine-independent, and in this
repository the same trap is a Path of Exile 2 struct field, data-file
column or `Client.txt` line read "by its name" instead of measured.

## What happened

The owner judged the lit first-person weapon too bright in Dauntless. Item
`bright` traced it to the room's ambient term: we multiplied it by the zone's
exposure (2), and the evidence said the game adds it without the exposure. The
fix halved the ambient on the gun and shipped, labelled **measured**.

The chain behind that label had three links:

1. The ambient composite's colour in both kept frame captures equals the
   captures' level's post-process tint, to six digits. **Measured.**
2. The composite pass copies that colour unscaled and multiplies by no
   pre-exposure. **Static reading** (Ghidra).
3. The level's volume overrides the ambient intensity without storing a value,
   so it takes its class's default, assumed to be 1, "the engine's default".
   **A guess.** The class is the game's own native
   `/Script/Boltgun.BGPostProcessVolume`, and its constructor had not been read.

Link 3 is the one that decides the answer. A class default of 0.5 with a
colour that holds the pre-exposure of 2 gives the same measured ratio of 1.000
as a default of 1 with no pre-exposure. The measurement could not tell the two
readings apart, yet the doc called the conclusion measured, and the change
shipped on it. The `instrument-blindness-reviewer` caught it a round later, and
the docs were relabelled "inferred".

## How it was closed

On the owner's word ("read it"), the link was read in Ghidra on 2026-12-07.
The engine's post-process settings constructor stores 1.0 at the ambient
intensity's offset (0x470, taken from the property's reflection data). The
positive control: the same constructor stores white at the tint's offset
(0x460), which matches the tint property's reflection data. The
`BGPostProcessVolume` constructor runs the engine volume's constructor, which
builds the settings and sets only the blend radius and weight, and then writes
only the class's own members, past the settings. Its runtime refresh from the
player's options sets post-process material parameters and one other settings
field, not the ambient intensity. So the unstored intensity is 1, and the
conclusion stands as a static reading on a measured ratio.

The answer turned out to be the guessed one. The rule is not about this
answer. It is about the method: a guess shipped as a measurement is wrong
whenever the guess is, and nobody downstream can tell which kind of claim
they are reading.

## The cost

There was one reviewer round to find it, a docs patch to relabel three files,
and a live question to the owner. Reading the constructor first would have
taken about ten Ghidra calls.
