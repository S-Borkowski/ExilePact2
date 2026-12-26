# Quest tracker research: what Client.txt records about the campaign

This note argues out which campaign quest steps leave a trace in the game's
`Client.txt` log, and therefore which steps the quest tracker can advance on
its own and which the player has to tick by hand. The facts about the log
itself that every mod can use are folded into
[`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Client log
(Client.txt)"; this note keeps the counts, the negative results and the
reasoning.

Every claim carries one of three labels:

- **measured**: counted in a real log or a real page, with the date;
- **static reading**: read from a file or a page without watching the game do
  it (for example, which quest a reward belongs to according to poe2db's
  community table);
- **not established**: neither measured nor read; a guess the tracker must not
  rely on.

A negative is written as "not observed", never as "does not happen": every
count below comes from one player's log, and a line the client writes only in
a situation this player never reached would be missing from it too.

## Russian client log

**Measured on 2026-12-26.** A read-only replay of a Russian client 1.0.1
log showed that the internal area codes still appear in the English
`Generating level` record. Level-up and death notices were in Russian.
Passive point notices put the count after the skill name for ordinary
points and before it for weapon-set points. Some NPC lines carried
`<<set:…>>` gender tags. The replay recognized the current act and an
in-progress campaign quest using the original English quest IDs.
The integration test in `crates/qt-app/tests/shell.rs` uses invented
records and a temporary store.

**Static reading.** Russian names and dialogue cues were cross-checked
against [PoE2DB in Russian](https://poe2db.tw/ru/). A matching phrase on a
page does not prove the game writes it to the log.

**Act 2 objective list, 2026-12-26.** In a Russian 1.0.1 session the
reader had reached the end of the log, but its previous suggestions
still included quests explicitly marked complete in the game. The right-hand HUD and expanded map at 2560×1440
showed the same three active titles. The two supply quests had different
destinations and separate counters on the HUD but the same short objective
on the map. The map showed eight dim, explicitly completed rows across
several scroll positions. No character needed to travel for this check.
A simulated area entry, not a live trip, tested advancing to Deshar.
The log also identified `Abyss_Intro` and `Abyss_Hub` for the two areas
in The Well of Souls.

**Shared source pages.** [The Trail of Corruption](https://poe2db.tw/us/The_Trail_of_Corruption)
and [A Call to Arms](https://poe2db.tw/us/A_Call_to_Arms) each contain more
than one quest table. On 2026-12-26 the paired English and Russian pages
had two and five tables respectively. Keep the original Act 1 IDs and use
act-specific IDs for the other tables. The journal matches a quest within
its act and uses the full HUD destination to disambiguate repeated steps.

**Not established.** This sample did not establish the Russian stat
gain/loss templates, every party notice or OCR coverage outside this sample. The original
English measurements below remain specific to the sessions described.

## Sources and method

- **The log** (measured 2026-10-24). The owner's `Client.txt`, under
  `C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\`, read
  read-only by scripts kept outside the repository: 125,140,938 bytes, 818,412
  lines, 2025-08-04 to 2026-10-19, CRLF line endings, UTF-8. It holds six own
  characters' campaign runs plus party play and endgame. `LatestClient.txt`
  beside it (1.3 MB) holds only the latest launch: one session marker, and it
  is rewritten on each launch. The location of the log for a Steam install is
  not established.
- **poe2db** (measured 2026-10-24). 13 requests, at least 3 s apart, to
  `https://poe2db.tw/us/Quest` and eleven quest pages; the pages stayed in a
  scratch folder and are not tracked. `robots.txt` reads `User-agent: *` and
  disallows only `/*/marked` and `/*/markdown_history`.
- **poe2db, every campaign page** (measured 2026-10-25). `py -3 -m
  tools.quest_tracker.poe2db fetch` cached the index and 74 campaign quest
  pages (default 3 s delay) outside the repository; `extract` drafted them
  and `coverage` measured their dialogue against the log. The replay tool's
  `scan` and a research script kept outside the repository, both run
  read-only over the same log, gave the per-area names, speakers, reward and
  points lines that `apps/quest-tracker/data/quests.json` is curated from
  (see "Per-quest detection").
- **The client executable** (static reading). Its ASCII and UTF-16 strings
  were searched for the reward and level-up message templates; see "Negative
  results". No decompiler or disassembler was used for this feature.
- **Game data, `Content.ggpk`** (static reading 2026-12-11). Selectively
  extracted `data/balance/*.datc64` with `zao/ooz` (`bun_extract_file`) and
  read locally; nothing extracted is tracked. `worldareas.datc64` gave the
  authoritative area codes — poe2db's Act 5-6 numbering was wrong and was
  corrected — and `questflags.datc64` the per-area event flags. See
  [`../RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Balance data
  tables (.datc64)".
- **The log on client 1.0.0** (measured 2026-12-13). The same file, read
  again read-only with `quest-tracker-replay scan`, `events` and `state` and
  scripts kept outside the repository: 161,649,551 bytes and 1,053,608
  lines when it was read. Its 1.0 part starts on 2026-12-11 and is one
  character's run through Acts 1 to 6 into the endgame town: 22 level-up
  lines as a Duelist, then 43 as a Master at Arms, to level 66. Positive
  control: the same scan reports the Acts 1 to 4 areas, speakers and points
  lines the data already called measured. Everything dated 2026-12-13
  below is from that part, one run, unless it says otherwise.
- **poe2db, classes** (measured 2026-12-13). Two more requests under the
  tool's delay and robots rules: the Duelist's class page again and
  `https://poe2db.tw/us/Ascendancy_class`. See "Character remarks" and
  "Character detection".
- **Game data, the character tables** (static reading 2026-12-13, client
  1.0.0). Eight more `data/balance/*.datc64` tables extracted the same way,
  beside the 2026-12-11 extract and outside every repository:
  `charactertextaudio.datc64`, `characteraudioevents.datc64`,
  `charactereventtextaudio.datc64`, `characters.datc64`,
  `ascendancy.datc64`, `audiocharacterclass.datc64` (audio class names
  only) and the two `clientstrings` tables. `py -3 -m
  tools.quest_tracker.outside.classlines` reads them; its `control` command
  is the positive control for the join it relies on (see "Character
  remarks"). The Ghidra project on this machine is of an executable
  imported on 2026-10-26, not the 1.0 one; six string searches in it were
  empty (not observed) and nothing here rests on it.
- **What is quoted here.** Counts, line templates with the variable parts
  replaced by `<placeholders>`, area codes, area and NPC names, and short
  game text (reward and NPC lines), which the owner allows to be quoted. No
  chat line, no player or account name, and no log line is reproduced whole.

## Client.txt line format

- **Line shape** (measured). `YYYY/MM/DD HH:MM:SS <ms counter> <hex> [<LEVEL>
  Client <pid>] <message>`. The levels seen are `INFO`, `DEBUG`, `WARN` and
  `CRIT`. The millisecond counter and the hex field carry nothing the tracker
  needs.
- **The millisecond counter** (measured once, 2026-10-26). It counts the
  milliseconds since the system started, not since the client or the log
  did. The line at 11:43:29 local time carried 90,865,203; counted from
  the machine's boot time, 2026-10-25T09:29:02.5Z, that second is
  90,866,500 ms, and a `GetTickCount64` reading taken at 11:28:54Z agreed
  within the line's one-second resolution. One comparison, so the reading
  rests on a single line; it gives an outside tool a clock it can set
  against the log without parsing the local time.
- **Continuation lines** (measured). 2,282 lines carry no timestamp; they are
  the continuations of multi-line warnings. The parser ignores them.
- **Session marker** (measured). `YYYY/MM/DD HH:MM:SS ***** LOG FILE OPENING
  *****`, 211 times. One launch can write it two or three times within a few
  seconds. The tracker applies no time window: every marker ends the
  session (held events are dropped and counted, the current area is
  cleared), so a launch's second and third markers each end an empty
  session, which changes nothing.
- **Client version** (measured). `[HTTP2] User agent: PoE
  poe2_production/tags/<version> Windows x64`. Versions 4.3.0 through 4.5.3
  appear, then 0.5.5 on 2026-10-19, with only a patch check after it. Why the
  numbering went down is not established. Read again on 2026-12-13: 4.2.1b
  (2025-08-04) through 4.5.3 (2026-06-19), 0.5.5e (2026-10-19), 0.5.5g
  (2026-11-15), 0.5.5h (2026-12-08), and 1.0.0 from 2026-12-11.
- **Encoding and size** (measured). UTF-8, CRLF. The file only grows; at
  125 MB after fourteen months, a reader must start from the end or from a
  remembered offset, never re-read the whole file on each poll.
- **Client-internal lines that look like speech** (measured). Lines of the
  form `<word>: <text>` are not only NPC speech: `Queue file to download:
  ...` appears 258,476 times and `Tile hash: ...` is frequent too. Only an
  allowlist of known speakers can tell an NPC line from these.

## Quest signals in the log

What follows is everything in the log that moves with the campaign. All
counts are measured on 2026-10-24 unless the line says otherwise.

- **Area entered.** A `DEBUG` line `Generating level <level> area "<code>"
  with seed <n>`, 3,594 times: exactly as many as `Connecting to instance
  server` lines, one per instance join. Towns and hideouts have seed 1. The
  area code is the stable signal.
- **Area display name.** An `INFO` line `[SCENE] Set Source [<name>]`, the
  first one 3 to 16 lines after `Generating level` (4 lines after it in 3,141
  of 3,594 joins), following a `[SCENE] Set Source [(null)]`. The values
  `(null)`, `(unknown)` and `Act <n>` are not area names. One name carries a
  trailing space (`Sel Khari Sanctuary `), so names are stripped.
- **Area codes seen.** `G1_*` to `G6_*`, with `G<n>_town` for each act's town; and
  `G_Endgame_Town`. Acts 5 and 6 (`G5_*`, `G6_*`) are the 1.0 campaign acts. Their
  26 codes were first taken from the game's area table (static reading,
  2026-12-11) and are measured since 2026-12-13: the 1.0 run entered every
  one of them, each under the scene name the data gives it (see "Acts 5 and
  6 on client 1.0.0"). The interludes (`P1_*`, `P2_*`, `P3_*`) were removed
  in 1.0; the 1.0 run entered none (not observed).
- **NPC lines.** `INFO <Speaker>: <text>` with no prefix. Logged speakers
  include Renly, Una, Finn, The Hooded One, Delwyn, Zarka, Sekhema Asala,
  Shambrin, Alva, Servi, Doryani, Dannig, Tujen, Gwennen, Hinekora, Rog, Kanu,
  Tavakai, Makoru, Jado, Navali, Rakiata and Maata, and bosses (The King in
  the Mists, Count Geonor, Beira of the Rotten Pack, Kabala, Constrictor
  Queen, Ignagduk, the Bog Witch, BlackJaw, Lythara, The Wayward Spear and
  others). What is logged is short voiced lines: vendor greetings, remarks on
  entering a zone, boss lines. The dialogue window's text was not observed (see
  "What poe2db step text matches"). A boss's voiced line in its own area is
  the closest thing the log has to "this fight happened".
- **Chat** (to be dropped). Other players' chat has the NPC shape with a
  prefix: `#` (41,249), `$` (1,823), `%` (425) and `@` (309). `&` (guild) was
  not observed in this log but is dropped too. Local chat has no prefix and
  so the same shape as an NPC line; this is why the speaker allowlist is
  needed.
- **Permanent rewards.** `: <character> has received <stat>.`, with markup
  `[Group|Shown]` or `[Shown]` in which only the part after `|` is shown.
  Seen: `+30 to [Spirit|Spirit]`, `+10% to [Resistances|Cold Resistance]`,
  `+20 to maximum Life`, `+1 [Charm] Slot`, `30% increased [Charm] Effect
  Duration`, `30% increased Life Recovery from [Flask|Flasks]`, `5% increased
  maximum Mana`, `+5 to [Strength|Strength]`, `+5% to all
  [ElementalDamage|Elemental] [Resistances]`, `15% increased Global
  [Defences]`, `3% increased Movement Speed`, `25% increased
  [StunThreshold|Stun Threshold]`, `25% increased Mana Regeneration Rate`,
  `30% increased Global [Armour], [Evasion] and [EnergyShield|Energy
  Shield]`. When a swappable boon is changed, `: <character> has lost
  <stat>.` appears (3 times).
- **Passive points.** `: You have received <n> Passive Skill Points.` (53)
  and `: You have received <n> Weapon Set Passive Skill Points.` (53). They
  always occur in the same areas with the same counts, and they name no
  character. Atlas, Genesis Tree and other league point lines are endgame and
  out of scope.
- **Level-ups.** `: <character> (<class>) is now level <n>`, for party
  members as well as own characters.
- **Other character lines.** `: <character> has been slain.` (459, party
  members included), `: <name> has joined the area.` (274) and `: <name> has
  left the area.` (256).
- **Speakerless campaign lines.** Vaal chants in Aggorat (`G3_16`) and the
  boat calls `Half sail!` and `All stop!` in act 4. `Open the eye of the
  storm.` and ten lines like it occur only in endgame `Map*` areas, and
  `Collected a Silver|Bronze|Gold Key` belongs to the Sanctum; neither is
  campaign.

**Reward lines by area.** The area and the line are measured; which quest the
reward belongs to is a static reading of poe2db's community table. Each row
was seen 1 to 6 times, from six characters.

| Area (code) | Reward line | Quest (static reading) |
|---|---|---|
| Clearfell (G1_2) | +10% Cold Resistance, Beira speaking | Beira of the Rotten Pack |
| Hunting Grounds (G1_11) | passive points | The Crowbell |
| Clearfell Encampment (G1_town) | passive points | Una's Lute to Una |
| Freythorn (G1_12) | +30 Spirit, the King in the Mists speaking | The King in the Mists |
| Ogham Manor (G1_15) | +20 maximum Life | Candlemass |
| Keth (G2_4_1) | passive points, Kabala speaking | Kabala |
| Valley of the Titans (G2_6) | Charm Slot or Charm Effect Duration | relic altar |
| The Ardura Caravan (G2_town) | passive points | Final Letter to Shambrin |
| The Spires of Deshar (G2_9_2) | +10% Lightning Resistance | Sisters of Garukhan shrine |
| Jungle Ruins (G3_3) | passive points | Mighty Silverfist |
| The Azak Bog (G3_7) | +30 Spirit, Ignagduk speaking | Ignagduk |
| Jiquani's Machinarium (G3_6_1) | +10% Fire Resistance, BlackJaw speaking | Blackjaw |
| Ziggurat Encampment (G3_town) | Stun Threshold or Mana Regeneration | Servi's venom draught |
| Aggorat (G3_16) | passive points | Sacrificial Heart |
| Infested Barrens (G3_2_1), Isle of Kin (G4_1_1), Volcanic Warrens (G4_1_2) | passive points, once each | not established |
| Eye of Hinekora (G4_4_1) | 5% maximum Mana | Navali's Rest |
| Halls of the Dead (G4_4_2) | +5% to one resistance or +5 Strength | Trial of Ngakanu (a choice) |
| Trial of the Ancestors (G4_4_3) | passive points | Hinekora's trial |
| Abandoned Prison (G4_5_1) | 30% Life or Mana Recovery from Flasks | Goddess of Justice |
| Kingsmarch (G4_town) | Armour, Evasion and Energy Shield (Rog); passive points (source not established) | Great White One |
| The Hideaway (G5_town) | passive points, 3 s after Cedrus's line on Veronica's return (1.0, 2026-12-13) | Dear Veronica |
| Den of Pleasure (G5_4) | passive points, 19 s after Armando's last line (1.0, 2026-12-13) | Pleasure and Pain (static reading: its steps end at Armando there) |
| Oriana's Dream (G6_5) | passive points (1.0, 2026-12-13) | not attributed: a zone of The Edge of Oblivion, and no quest ends there |
| Wolvenhold (P1_5) | passive points | Oswin |
| The Khari Crossing (P2_1) | 5% maximum Life | Skullmaw Stairway |
| Qimah (P2_6) | all Elemental Resistances, Global Defences or Movement Speed | Qimah boons |
| The Khari Bazaar (P2_Town) | passive points | Worm and Scorpion |
| Kriar Village (P3_2) | +40 Spirit, Lythara speaking | Lythara |
| The Glade (P3_Town) | passive points | Yeti, or the interlude's completion (not established which) |

**Reward lines on client 1.0.0** (not observed, 2026-12-13). The log's last
`has received <stat>` line is of 2026-10-28, on client 0.5.5; per month
there were 9, 29, 21, 18, 2 and 5 of them from 2025-08 to 2026-10. The 1.0
run has none, though its character played Acts 1 to 6 and got twelve pairs
of points lines (in `G1_11`, `G1_town`, `G2_4_1`, `G2_town`, `G3_3`,
`G3_16`, `G4_4_3`, `G4_town`, `G5_town`, `G5_4`, `G6_5` and
`G_Endgame_Town`). A static reading neither agrees nor disagrees: the 1.0
`clientstrings.datc64`, `clientstrings2.datc64` and `notifications.datc64`
hold no string with "has received", while the level-up template is there
(the row keyed `HUDContactCharacterLevelChanged`). But the same search
fails its positive control: "has been slain" is in none of the three tables
either, and the 1.0 client logged that line 16 times in the same run. So
these tables do not hold every log line's template, and the absence of the
reward template from them says nothing about whether the client can still
write the line; where the reward and death templates live is not
established. The log negative stands on its own: one character on one
client, "not observed", not "removed". Whether a 1.0 quest still
grants its stat silently is not established. What the tracker does about
it is in "Rewards the 1.0 client no longer logs".

**What this means for the tracker** (static reading of the above). A quest
can be advanced automatically on three kinds of evidence: entering an area
the quest names (the area code, or the `[SCENE]` name), a voiced line from
an NPC or boss the quest names, and a reward line in the quest's reward area.
A reward line is the strongest of the three, because it only appears once
the reward is granted; a points line names no character and is attributed to
the active one. A quest whose steps happen inside a dialogue window or an
interaction leaves nothing in the log until its reward, and a quest with no
logged reward and no named area or speaker is manual: the player ticks it.

### Town dialogue

What the log records of talking to the NPCs in a town, measured 2026-10-25
over the owner's whole log with `quest-tracker-replay scan --speakers` and a
research script kept outside the repository that splits each town into
visits (an area entry to the next one). Counted are lines from the town's
own NPCs; chat, client lines and other players are left out.

| Town | Visits | Visits with an NPC line | NPC lines | Speakers |
|---|---|---|---|---|
| Clearfell Encampment (`G1_town`) | 100 | 44 | 140 | Una 51, Finn 49, Renly 34, Mortimer 6 |
| The Ardura Caravan (`G2_town`) | 103 | 42 | 139 | Zarka, Shambrin, Risu, Balbala |
| Ziggurat Encampment (`G3_town`) | 77 | 37 | 107 | Servi, Alva, Doryani, Oswald |
| Kingsmarch (`G4_town`) | 91 | 70 | 353 | Rog, Jacob, the Town Crier, Dannig, Tavakai and others |

- **What the lines are** (measured). All 44 distinct lines of Una, Finn,
  Renly and Mortimer in Clearfell Encampment are vendor and gambling lines
  ("Here's what I've got.", "Feelin' lucky?", "I will treasure it.") or
  Mortimer's farewell warning. None is a quest's talk, and none of the four
  speakers is on the quest data's speaker allowlist.
- **Live 1** (measured, `Client.txt` from offset 125256687 to the end of that
  session, 11:12Z-11:45Z on 2026-10-25). The character was in Clearfell
  Encampment for one visit, 3 min 35 s, between the level-up to 2 and the
  entry to Clearfell, and the person talked to the NPCs there. The log
  recorded no NPC line in that visit: only chat and client lines. The talk
  happened in dialogue windows, whose text was not observed in the log (see
  "What poe2db step text matches"). This is one visit: "not observed", not
  "never logged".
- **Live 3** (measured 2026-10-25, `Client.txt` from 21:04:27 to 21:07:20
  local time, read-only). The player was in Clearfell Encampment for one
  visit of about 3 min, and picked up Treacherous Ground from Renly there
  (the owner's report). The visit holds no NPC line: only chat, client and
  scene lines (the area entry, its name, the loading screen) and two
  window-focus lines, up to the entry to Clearfell. This is the second
  measured town visit with talks, after Live 1's, and again the talk was
  not observed in the log. Consequence for the data: Treacherous Ground's
  unlock gets the Clearfell Encampment entry (`G1_town`) beside the
  Clearfell entry, the earliest evidence of the pickup and the signal
  Finding the Forge, also Renly's, already unlocks on; that the town entry
  stands for the talk is inferred, not measured.
- **Consequence for the data.** A talk step cannot have a signal of its own.
  A town NPC's greeting is not evidence of a quest talk, so none is a step
  signal. A talk step is completed by the next signal the log records that
  the game produces only after it, where poe2db's step order or every own
  character's history in the log supports that order; the quest's `notes`
  then say `inferred` and why. Otherwise the step stays a tick.
- **Orders measured for Act 1** (2026-10-25, the own characters that started
  at The Riverbank; 7 reached Clearfell, 6 went on to the Cemetery):
  - Every one entered Clearfell Encampment before Clearfell (`G1_2`) and
    stayed 83 to 363 s on that first visit. Reaching Clearfell (talk to
    Renly, take his reward) is inferred done on entering Clearfell. A player
    who leaves without the talk is shown done too early.
  - Every one entered the Cemetery of the Eternals (`G1_7`) only after The
    Rust King's lines and a later visit to the encampment; The Mysterious
    Shade's steps put Una's last talk of Secrets in the Dark before she clears
    the Grim Tangle's roots. Secrets in the Dark is inferred done on entering
    the Cemetery. The Grim Tangle (`G1_6`) is no such signal: 3 of the 6
    entered it before the Rust King.
  - One of the 6 went from the Cemetery to the Hunting Grounds without a
    visit to the encampment, so the Hunting Grounds do not imply bringing
    the ring to Una (The Mysterious Shade stays a tick). 5 of 6 went from the
    Executioner to the Manor Ramparts without one, so the Manor does not
    imply the talks with Leitis (The Trail of Corruption stays a tick).
  - Talk steps followed by a step the log records (Finding the Forge's
    "Speak to Renly" before Ogham Village, Secrets in the Dark's "Ask Una for
    help" before the Red Vale) need no change: the engine takes the highest
    step reached, so the later signal completes them. The reward talks of
    Treacherous Ground and Finding the Forge have nothing after them and stay
    ticks.

### Rewards after a boss kill

How long after a boss's last voiced line its reward line comes, measured
2026-10-25 over the owner's whole log, per own character, from the boss's
last line in the area to the `has received` line:

| Quest | Gaps (measured) |
|---|---|
| Beira of the Rotten Pack | 7, 8, 9, 19, 36 and 44 s in Clearfell (`G1_2`); 134 and 465 s in Mud Burrow (`G1_3`); none in Live 3 |
| Blackjaw, the Remnant | 5 to 21 s |
| Lythara, the Wayward Spear | 10 to 15 s |
| The King in the Mists | 7 to 37 s |
| Ignagduk, the Bog Witch | 14 to 30 s |

- **The reward never comes with the boss's last line** (measured). No gap
  is zero, and Beira's reward comes up to almost eight minutes later and,
  twice, in the next area. That last line is not the kill, though: for
  Beira and BlackJaw it is a combat bark, voiced during the fight, so a gap
  of 5 to 36 s fits the rest of the fight just as well as a player action
  after it. The gaps alone do not tell "the reward comes on a later
  action" from "the reward comes at the end of the fight". Only two things
  in the log do: Live 1 (465 s, across an area change, below) and
  Lythara's death cry.
- **Lythara's death cries** (measured). Her gaps (10 to 15 s) are timed from
  a death cry, not a bark, so for her the line does mark the end of the
  fight, and the reward still came seconds later. Two more of her death
  cries in the log have no reward line after them at all. A reward granted
  at the kill would follow every death cry; these two fit a reward that
  waits on something the player did not do, though why none came is not
  established.
- **Live 1** (the owner's observation, 2026-10-25). Beira's last line was at
  12:31:50 local time and her reward line at 12:39:35 (465 s); no line in
  between concerns the quest (the first 100 s hold only chat and window focus
  lines). The owner saw the reward come
  when the item Beira dropped was used, not at the kill. The log records
  nothing of picking the item up or using it.
- **Beira's lines and her defeat** (measured 2026-10-25, the whole log up
  to the end of Live 3, read-only, by a script kept outside the
  repository). 9 sessions hold her lines (73 in all). Her first line in
  each is "Sleep in ice, wake in snow. Sleep my pretties as you grow...";
  the rest are combat barks: "Be still!", "Invader!", "Feed!", "Swell!",
  "Rotten!", "My pets hunger!". No line marks her defeat (not observed):
  between her last line and the next area entry or the reward line the
  log holds only chat, window-focus and client lines, and once a level-up
  and a passive allocation. The positive control in the same reading is
  her own lines and the reward line, which it finds. The `+10% to
  [Resistances|Cold Resistance]` reward came 7 to 44 s after her last
  line in 6 sessions, in Clearfell, and after the player had left
  Clearfell in 2, in the Mud Burrow, about 2 and 8 minutes later. In
  Live 3 her only line was the first, at 21:12:51 local time; the player
  entered the Grelwood at 21:14:13, and no reward line came before the
  game closed.
- **That negative is not controlled.** No reading was set against a known
  kill time, and the owner says Beira was not defeated in the live
  sessions (2026-10-25), so the 9 sessions may not hold a defeat that
  could have been logged. Live procedure 4 measures her zone from the
  entry through the first encounter and the kill to leaving, against the
  person's clock times. Until then the tracker reads no defeat: by the
  owner's decision of 2026-10-25 her lines mark the find step, "Defeat
  Beira of the Rotten Pack" has no signal and the player ticks it, "Use
  the item it dropped" has none either, and the reward line finishes the
  quest in any area (Blackjaw and Lythara get the same split). No other
  campaign quest's reward in the quest data is `+10% to Cold Resistance`.
  (The paragraph above is kept as it was written on 2026-10-25; Live 4,
  below, now controls that negative with one kill.)
- **Live 4, the first controlled reading** (measured 2026-10-26, one kill,
  `G1_2`, the log read read-only against the person's clock times). The
  person put the kill at 11:28:17 local time (10:28:17Z). Her last line
  was "Swell!" at 11:28:04, a combat bark like the ones before it. In the
  30 s after the kill the log held one line, a window focus loss at
  11:28:18, a kind already seen twice during her fight; nothing of a kind
  or text not seen earlier in the fight came before the Grelwood's area
  lines at 11:29:19. The controls in the same reading were present: the
  `G1_2` entry at 11:21:02 (person's time 11:21:03), her first line at
  11:27:04 (person's 11:27:07) and the `G1_4` entry at 11:29:20 (person's
  11:29:20). The `+10% to Cold Resistance` reward came at 11:30:53, after
  the item was used, 169 s after her last line, and Una's "What happened
  here...?" at 11:33:19. So her defeat is not observed in the log, with a
  control, from one kill: one controlled negative, not proof that no
  build or setting ever logs it. Her death cry has no text (poe2db's
  `CarrionCroneDeath`, § "Seeing a voiced line from outside the game"),
  which fits a log that carries a voiced line through its words.
- **Live 6, a second controlled kill** (measured 2026-10-26, run as session
  7, § "Live 6: three instruments, one kill"). Her four lines were logged;
  her death, about 15:10:01.5Z by the boss bar and the instruments, was
  again not: the log's only lines between her last line and the reward
  were a level-up of the player's character at her death and a
  shader-compiler line. The `+10% to Cold Resistance` reward came about
  44 s after her death and before the `G1_4` area lines. The person used
  the item before the procedure's 60 s were up, since they had no timer
  (the owner, 2026-10-26), so the reward again came at the use, as in
  Live 1 and Live 4. From outside the game her death was seen: her name left the
  boss bar at the kill, the person heard a cry in the game-only recording,
  and two audio records were read from disk then and at no other time in
  the session. The tracker still has the player tick the defeat step.
- **Blackjaw and Lythara** (inference). That their reward also follows the
  use of an item the boss dropped is read from the above, not observed in
  play: Blackjaw's gaps are timed from a bark and cannot separate the two
  readings, and Lythara's death cries point the same way as Beira but
  name no item. Whether either boss drops one is not established.
- **Consequence for the data.** Beira of the Rotten Pack, Blackjaw, the
  Remnant and Lythara, the Wayward Spear, whose steps ended at the fight and
  whose `done` is the reward line, get a last step with no signal (poe2db
  does not name the item): Beira's is "Use the item it dropped"; Blackjaw's
  and Lythara's is "Use any item left after the fight", whose text gives
  their measured gaps and says that an item is not established for them.
  Up to the Live 3 build the boss's line was the fight's signal, so the row
  showed the use as the step to do as soon as the boss spoke (Live 2 and
  Live 3); since the owner's decision above, the boss's line reaches the
  find step and the defeat is ticked. The reward line still finishes the
  quest. The King in the Mists (Ominous
  Altars) and Ignagduk (Tribal Vengeance) already have steps after the fight
  that lead to the reward, and Abandoned Prison's reward comes from the
  Goddess of Justice in the prison, not from an item the Prisoner drops
  (poe2db, Abandoned Prison and The Prisoner pages, fetched 2026-10-25), so
  those three are unchanged.
- **On client 1.0.0 the reward line never comes** (not observed,
  2026-12-13; "Rewards the 1.0 client no longer logs"). The owner,
  2026-12-13: "For those three boss bar gone will be better". Beira,
  Blackjaw and Tribal Vengeance's Ignagduk therefore keep their reward
  signals and gain a **bar-gone done gate**: the screen reader's `bar_gone`
  for the boss, in the boss's area, as the last `done` signal. Beira's and
  Blackjaw's bars moved there from their fight steps, so one event cannot
  fire twice; Blackjaw's and Ignagduk's kill remarks stay on their steps.
  The bar going is the kill read directly, so these three are not marked
  inferred, but it is a 1.0 workaround all the same: the kill stands in for
  the use of the item, and the quest can show done before the item is
  used. The boss's first line is not used as a done signal: it comes about
  half a minute before the kill (Beira 8 lines over 36 s, BlackJaw 4 over
  30 s on 1.0), and a `done` list is any-of, so the bar would never matter.
  Measured: Beira's bar text and its going at the kill, before 1.0 (Live 6
  and Live 9). Not measured on any client: Blackjaw's and Ignagduk's bars
  (the data asks for the short names `Blackjaw` and `Ignagduk`, which match
  a full title by containment; shown on invented lines by a `qt-screen`
  test). Nothing about any bar is measured on 1.0. A bar also leaves the
  screen when the player walks away from a living boss (measured on the
  Miller, Live 8), which now finishes the quest early; "Unmark done" undoes
  it. With *Read the screen* off, a 1.0 player ticks these three.

### Character remarks

Whether the remarks the player's own character voices (a class's comment on
reaching a place or killing a boss) leave a line in the log. Measured
2026-10-25 over the owner's whole log (823,584 lines, up to the end of Live 2
at 18:38 local time), read-only, by research scripts kept outside the
repository, and against poe2db.

- **poe2db lists them** (measured). The poe2db tool's cache (the index and
  74 campaign quest pages) holds no class remark: the class words in it are
  NPC names and NPC dialogue. Three pages were then fetched by hand, at least
  4 s apart, and kept outside the repository. Each class page has a "Text
  Audio" table of the class's voiced lines, each with a key naming the
  moment that plays it: the Mercenary's has 2,354 entries (1,372 distinct
  texts), the Warrior's 2,048 (1,275). Many keys name a quest moment, such
  as `MillerKillComment`, "I've fought some big buggers before, but...
  blimey." (https://poe2db.tw/us/Mercenary, fetched 2026-10-25). The other
  classes' pages were not fetched.
- **No speaker is a class or a character's voice** (measured). None of the
  log's 249 distinct speaker-shaped prefixes equals one of the 14 class names
  its level-up lines name (ascendancies included). Three contain a class
  word: two are NPCs (Ignagduk, the Bog Witch; Dannig, Warrior Skald) and the
  third is a one-word name no level-up names. Eleven lines have a speaker
  that a level-up line names as a character, and by their text all eleven
  are typed local chat (greetings, trade and help requests), not voiced
  lines.
- **No class remark was found in the log** (measured). Every distinct
  Mercenary and Warrior text, normalised for case and spacing, was compared
  with every INFO message that is not chat, with a speaker or without one.
  10 Mercenary and 26 Warrior texts equal a logged line and 2 more Warrior
  texts are part of one, but every such line has an NPC or boss as its
  speaker and is a short bark many voices share ("Look out!", "Burn!") or a
  part of that NPC's own sentence. None is logged without a speaker or under
  a character's name, though both classes level up in the log.
- **Positive control** (measured). The same match, run with Una's "Text
  Audio" table (https://poe2db.tw/us/Una, fetched 2026-10-25, 87 distinct
  texts), finds 19 of her texts in the log, 18 of them under the speaker
  Una. The instrument finds a voiced line when the log carries one.
- **Speakerless lines near quest moments** (measured). Within 10 s of an
  area entry or an NPC line, the only speakerless INFO lines without a `: `
  prefix are client housekeeping (bundle requests, login server, start-up
  precalculations). Of the `: ` notices that are not the known event lines,
  50 shapes come in a campaign area: trade, AFK, item and door messages, the
  Vaal chants in `G3_16` (the same lines with three different classes), Act 4
  sailing orders such as "Half sail!" beside Makoru's lines, and one "Oh my,
  what is this?" in `G3_5`. None of them is in the Mercenary's or the
  Warrior's table; who voices the sailing orders and that one line is not
  established.
- **Live 2** (measured, `Client.txt` from 17:30 to 18:40 local time on
  2026-10-25: 3,147 lines, 562 of them chat). The only line shapes not seen
  earlier in the log are the new character's own event lines (level-ups, a
  death, a reward) and the loading screen of a first-visited area. The new
  character, a Mercenary, killed The Bloated Miller (the Miller's last line
  at 17:42:57, the level-up to 2 one second later), the moment poe2db's
  `MillerKillComment` names; the 60 s after it hold one window-focus line
  and nothing else. Whether the person heard the remark was not asked.
- **Live 3** (measured 2026-10-25, Live procedure 3 step 16, read-only by a
  script kept outside the repository). The person named four remarks of
  their character by the minute they heard them: near the Wounded Man, at a
  skill gem, on seeing The Bloated Miller and after killing him. The window
  read was `Client.txt` from 20:48:00 to 20:53:39 local time, which covers
  all four minutes and ends with the game closing. Besides chat it held 26
  lines: 13 window-focus lines, 6 of The Bloated Miller, 3 of the Wounded
  Man, 1 of Mortimer, the level-up to 2 (four seconds after the Miller's
  last line) and 2 client lines. None of them is a remark. The Wounded Man's
  three lines, which the person heard there, are the positive control: the
  log carried the NPC lines spoken in the same minutes. Over the whole Live 3
  session (20:40 to 21:18 local) every voiced speaker was an NPC or a boss
  (The Bloated Miller, the Wounded Man, Mortimer, Beira of the Rotten Pack,
  Una).
- **Not observed** (a negative, not proof of absence): a line carrying the
  own character's remark, under any speaker or none, anywhere in the log,
  including two sessions with a person listening for them (Live 2's Miller
  kill, Live 3's four remarks). That the client never logs them is not
  established.
- **Consequence for the data.** None: this is research only and the tracker
  is unchanged (the owner, 2026-10-25: "if not we can skip it"). A remark
  cannot be a step signal while it is not observed in the log. (Since
  0.1.1 the remarks tick steps from the screen instead, below.)
- **Every playable class's page, and every boss** (2026-10-28, read-only;
  the owner, 2026-10-28: "we have info in poedb about other kill remarks.
  we should support all classes", then "blackjaw and any other boss"). The
  playable classes are the eight with ascendancies on poe2db's Ascendancy
  page (https://poe2db.tw/us/Ascendancy_class, read 2026-10-28): Warrior,
  Mercenary, Ranger, Huntress, Witch, Sorceress, Monk and Druid. Marauder,
  Duelist, Shadow and Templar are listed there without ascendancies; the
  Marauder page's table is an older character's (its audio is not under
  the current characters' folder), so none of the four is used. The six
  pages not fetched before (Ranger, Huntress, Witch, Sorceress, Monk,
  Druid) were fetched on 2026-10-28 with `poe2db fetch-classes`, under the
  tool's delay and robots.txt rules, into a cache outside the repository;
  the Warrior's and the Mercenary's rows keep their 2026-10-27 fetch. Each
  row's text is stored plain: page markup removed (the Warrior's Viper
  line, the Sorceress's Kabala line), whitespace collapsed, trimmed (the
  Monk's and the Druid's Miller lines carry a trailing space on the page).
- **Shadow and Duelist remarks in the 1.0 balance tables** (static reading,
  2026-12-11; corrected 2026-12-13). The class names Shadow and Duelist
  appear in `npctextaudio.datc64` and `npctalkdialoguetextaudio.datc64`,
  and those two tables hold no per-class kill-remark key such as
  `MillerKillComment`. The 2026-12-11 note concluded from that that the
  remark text is not in the balance tables at all. That was wrong: the
  character tables were not read then, and they hold it (below).
- **The playable classes are ten** (measured 2026-12-13). By this note's
  own rule (a class is playable when poe2db's Ascendancy page lists
  ascendancies for it), `https://poe2db.tw/us/Ascendancy_class` now gives
  ten: Ranger (Deadeye, Pathfinder), Huntress (Amazon, Spirit Walker,
  Ritualist), Shadow (Assassin, Infiltrator), Monk (Martial Artist,
  Invoker, Acolyte of Chayula), Witch (Infernalist, Blood Mage, Lich,
  Abyssal Lich), Sorceress (Stormweaver, Chronomancer, Disciple of
  Varashta), Warrior (Titan, Warbringer, Smith of Kitava), Duelist (Master
  at Arms, Knight), Mercenary (Tactician, Witchhunter, Gemling Legionnaire)
  and Druid (Oracle, Shaman); the Marauder and the Templar have none. The
  game's `ascendancy.datc64` (static reading, client 1.0.0) agrees name for
  name: 37 rows keyed `<Class><n>`, of which those not carrying a
  development marker are exactly these (Abyssal Lich is its row `Witch3b`),
  and `characters.datc64` has twelve rows, the ten plus the Marauder and
  the Templar. `classlines classes --data` compares the two and found no
  difference (2026-12-13). Only the Duelist is in the owner's log.
- **poe2db's Duelist and Shadow pages carry no campaign remark** (measured
  2026-12-13). The Duelist page (fetched 2026-12-13) has 167 Text Audio
  rows, 24 voiced, none with a `KillComment` key and none with an act
  sound tag; the Shadow page (2026-12-11) has 91, 24 voiced, none either.
  For comparison the Warrior page has 2,072 rows, 2,035 voiced, 583 with an
  act tag. So the remark ledger, which reads the class pages, stays at the
  eight classes whose pages carry campaign remarks.
- **The game's tables have both classes' remarks** (static reading,
  2026-12-13, client 1.0.0). `characteraudioevents.datc64` (1,889 rows) is
  keyed by the names poe2db prints as remark keys;
  `charactertextaudio.datc64` (25,770 rows) holds each spoken line's text
  and sound file, for ten classes; `charactereventtextaudio.datc64` (13,176
  rows) links a moment and a class to its lines. `classlines` joins the
  three. **The join was proved before it was used**: `classlines control`
  rebuilds the 282 rows the data already ships for the eight poe2db classes
  and reproduces 262 with the same class, key and text (Mercenary 37 of 37,
  Ranger 32 of 32, Witch 33 of 33, Monk 36 of 36, Druid 36 of 36, Huntress
  36 of 37, Sorceress 35 of 36, Warrior 17 of 35), above the 246 a cruder
  match by text alone found when this was planned.
- **The 20 rows the control does not reproduce** (2026-12-13), by class and
  key. For each the table holds another text for the key than poe2db's
  page, or none; which of the two a 1.0 client speaks is not established
  for any of them (no remark of these has been read on a 1.0 screen), and
  the shipped rows are poe2db's, unchanged. Warrior, another text:
  `MillerKillComment`, `SinTreeSeenComment`, `RedValeBossSlainComment`,
  `HusbandSlainComment`, `CanopyKillRitualBoss`, `PickUpLute`,
  `ExecutionerSlainComment`, `PickUpLuteNoQuest`, `KethKabalaBossSlain`,
  `BonePitsBothBossesSlain`, `EnterZigguratEncampment`,
  `MachinariumLowerPowerSecondGenerator`,
  `AggoratOvergrownQueenOfFilthKilled`,
  `JourneysEndVerisiumObtainedNotKnown`, `SingingCavernsSirenSeen` and
  `JourneysEndVerisiumObtained`. Warrior, no text in the table:
  `IronCountKilledComment` and `TreasureIslandEncampmentSeen`. Sorceress,
  another text: `MillerKillComment`. Huntress, another text:
  `JourneysEndVerisiumObtained`. The Warrior's page rows were fetched on
  2026-10-27, before 1.0; why the table differs is not established.
- **The Duelist's and the Shadow's rows** (static reading, 2026-12-13).
  `classlines remarks --class Duelist Shadow` drafted rows for the 38 keys
  the data already ships and nothing else, under the data's own text rules
  (markup and braces removed, whitespace collapsed; a text with a
  development marker or under 12 letters dropped; a text another moment
  also speaks dropped unless both moments end the same steps). 70 rows
  came out: 36 for the Duelist and 34 for the Shadow. No text is invented:
  the Duelist has no row for `CaptainHartlinKilled` and
  `IronCountKilledComment`, the Shadow none for `ArastasGuardBosskilled`,
  `CaptainHartlinKilled`, `IronCountKilledComment` and
  `TreasureIslandEncampmentSeen` (the table has no line for them). Each
  row names its source as the table and the client version, with the date
  read, instead of a poe2db page (the owner, 2026-12-13: "Yes, table source
  OK"). The reader's trackers take every class's texts for a boss or key,
  so the new rows are matched like the others; no Duelist or Shadow remark
  has been seen on screen by the reader (not measured).
- **How a page key was tied to a step** (2026-10-28). A key was mapped to a
  step of `data/quests.json` only on evidence: the key names the boss or
  the step's area, or a class's line names one, *and* the line's audio
  file is from the step's act (`_a<n>_` for act n; `_i<n>_` or `_p<n>_`
  for the interlude areas `P<n>_*`). Only steps whose signals already
  carry an area qualify, since a screen signal needs one. Evidence beyond
  the key's own words: Geonor (the Monk's line names him), Ketzuli (the
  Witch's names Kopec, the step's Temple of Kopec), Lythara (the key names
  Kriar Village; the on-sight lines call her Azmeri) and Zolin (the key's
  "blood" is in both twins' names; the lines are said to the defeated
  pair). Two bosses on one step (Zolin and Zelina, Ekbab and Iktab) take
  one label, the step's own npc. The result, nineteen bosses
  (pre-1.0; superseded by the 1.0 data refresh of 2026-12-11):

  | Boss | Quest › step | Area | Key | Classes |
  |---|---|---|---|---|
  | The Bloated Miller | reaching-clearfell › step-2 | G1_1 | MillerKillComment | all |
  | Blackjaw | blackjaw-the-remnant › fight | G3_6_1 | BlackjawKilled | Me Hu Wi So Mo Dr |
  | Lythara | lythara-the-wayward-spear › fight | P3_2 | KriarViperDefeated | all |
  | The Rust King | secrets-in-the-dark › step-19 | G1_5 | RedValeBossSlainComment | all |
  | Asinia, the Praetor's Consort | sorrow-among-stones › step-4, step-19 | G1_9 | WifeSlainComment | all |
  | Draven, the Eternal Praetor | sorrow-among-stones › step-9, step-14 | G1_8 | HusbandSlainComment | all |
  | The Executioner | the-trail-of-corruption › step-5 | G1_13_2 | ExecutionerSlainComment | all |
  | Geonor, the Putrid Wolf | the-mad-wolf-of-ogham › step-5 | G1_15 | IronCountKilledComment | all |
  | Kabala, Constrictor Queen | kabala-constrictor-queen › fight | G2_4_1 | KethKabalaBossSlain | all |
  | Iktab, the Deathlord | a-theft-of-ivory › step-4 | G2_5_2 | BonePitsBothBossesSlain | all |
  | Ignagduk, the Bog Witch | tribal-vengeance › step-3 | G3_7 | IgnagdukKilled | all but Ra |
  | Queen of Filth | legacy-of-the-vaal › step-36 | G3_11 | AggoratOvergrownQueenOfFilthKilled | all |
  | Ketzuli, High Priest of the Sun | legacy-of-the-vaal › step-42 | G3_12 | SunWorshipperKilled | all |
  | Viper Napuatzi | legacy-of-the-vaal › step-50 | G3_14 | ViperNapuatziKilled | all but Hu |
  | Diamora, the Song of Death | whakapanu-island › step-4 | G4_3_2 | SingingCavernsSirenKilled | all |
  | Yama The White | trial-of-the-ancestors › step-12 | G4_4_2 | HallsOfDeadYamaDefeated | all |
  | Captain Hartlin | dark-mists › step-8 | G4_2_2 | CaptainHartlinKilled | Hu Mo |
  | Thane Wulfric | recruit-the-ezomytes › step-25 | P1_6 | EstateTwinBossDefeated | all |
  | Zolin, Blood Priest | recruit-the-vaal › step-18 | P3_7 | BloodTwinsBossDefeated | all |

  Classes: Wa Warrior, Me Mercenary, Ra Ranger, Hu Huntress, Wi Witch, So
  Sorceress, Mo Monk, Dr Druid.
- **Not established** (2026-10-28; nothing added, no text guessed).
  Blackjaw for the Warrior and the Ranger (no `BlackjawKilled` row; their
  `RavineBlackjawBossDefeated` is the Interlude 3 Etched Ravine fight, not
  the data's Act 3 one); Ignagduk for the Ranger (no row); Viper Napuatzi
  for the Huntress (her line is three letters, too short to tell from other
  speech; a row under 12 letters is never added); Captain Hartlin for the
  six classes without the row (their `TempleSandHartlinBossDefeated` is an
  interlude fight); Beira of the Rotten Pack (no row on any page); The
  King in the Mists, Azarian, Mektul, Benedictus, Tavakai, Krutog, The
  Prisoner, Siora, Elzarah, Azmadi, Stormgore, Oswin, and Heldra and
  Isolde (no key the evidence rule ties to their step;
  `IceVSFireBossDefeated`, `PrisonForsakenSonBossDefeated`,
  `LowerPrisonBossKilled` and `QimarOlrothDefeated` are plausible but name
  neither boss nor area); and every boss step with no area in the data
  (the Devourer, Rathbreaker, Zalmarath, Rattlecage, the Machinarium
  beast, the Scourge of the Skies, the Great White One and the rest),
  whose rows exist but whose signal would need an area the data does not
  have. The Monk's `RatKingBossDefeated` is a `[DNT]` placeholder.
- **Not measured live.** No boss's remark has been seen ticking a step in
  the overlay. The texts are checked by the screen matcher's tests (each
  boss and class, with a class's on-sight line as the negative control)
  and, for the Warrior's Miller remark, by a replay of Live 8's capture.

### Remarks at every quest moment

Why a Ranger's remark at the Tree of Souls did not move Secrets in the
Dark, and how every campaign remark of the eight class pages was then
accounted for (2026-10-28).

- **The Ranger finding** (read 2026-10-28, read-only, from the owner's
  `overlay.log` and `Client.txt`; no name is copied here). *Read the
  screen* was on: the session's `overlay.log` had `screen:` lines (Renly's
  QUEST COMPLETE banner ticked, Beira's bar read). The Grelwood (`G1_4`)
  entry ticked Secrets in the Dark's first step; the reader then said
  `screen: idle (no demand)` and wrote no `reading` line in the Grelwood,
  because no step there had a screen signal. "Search the Grelwood" carried
  only Una's first line, which comes when she is summoned at the tree,
  after the sighting. From the Grelwood entry to the game's close, about
  7 minutes later, `Client.txt` held chat, focus lines, one shop request
  and the close: no remark-like line and no Una line, so she was never
  summoned. So the cause was the data, not the matcher: nothing demanded
  the voiced lines in the Grelwood, and no remark of that moment was
  known.
- **The tree remark is not in the log** (not observed, 2026-10-28), as
  § "Character remarks" found for kill remarks: one session, no person
  listening for it. Live 15 then had the control: the person heard the
  remark and the screen showed it, and `Client.txt` still held no line
  for it.
- **poe2db** (static reading of the cached class pages). The key
  `SinTreeSeenComment` is on all eight pages, each with an act-1 sound.
  "Search the Grelwood" is followed by a step whose text opens on having
  found the Tree of Souls, so the sighting ends the search. Three nearby
  keys are other moments (the glowing roots, the rune spikes, Renly's
  forge) and are not this one. That the remark plays as the tree is
  reached was seen live for the Ranger (§ "Live 15: a quest-moment remark
  in the game"); at its first sight exactly was not timed.
- **The rule.** Every key of the eight pages with a campaign-act sound is
  a campaign key, sorted into five parts by its sound's tag (`act1` to
  `act4`, `interludes`), and each is written into the remark ledger
  (`apps/quest-tracker/data/remark-ledger/`) as attached to a step or
  skipped with a code (guide, "Quest data" › "The remark ledger"). A key
  is attached only when its words or a class's line name the moment that
  ends the step (a sighting never ends a fight step, since it would tick
  before the kill), its sound's act is the quest's, the area is the step's
  existing signal's or one the step, key or line names, and at least one
  class's text survives the text rules. A newly found kill key gets a
  `remark` signal by key, never a new `kill_remark`; the 19 shipped kill
  keys stay as they were.
- **The counts** (pre-1.0; superseded by the 1.0 data refresh of
  2026-12-11; `poe2db remarks --ledger ... --check`, over the pages
  fetched 2026-10-27 and 2026-10-28):

  | Part | Keys | Attached | Attachments | log-covers | no-step | no-area | not-established | too-short | Rows | Gaps |
  |---|---|---|---|---|---|---|---|---|---|---|
  | act1 | 110 | 12 | 14 | 16 | 67 | 3 | 10 | 2 | 95 | 1 |
  | act2 | 120 | 4 | 4 | 11 | 81 | 12 | 12 | 0 | 31 | 1 |
  | act3 | 168 | 9 | 9 | 20 | 121 | 15 | 2 | 1 | 66 | 6 |
  | act4 | 171 | 13 | 14 | 18 | 107 | 14 | 19 | 0 | 92 | 12 |
  | interludes | 71 | 7 | 7 | 6 | 47 | 6 | 5 | 0 | 54 | 2 |
  | all | 640 | 45 | 48 | 71 | 423 | 50 | 48 | 3 | 338 | 22 |

  The 45 attached keys are the 19 kill keys (21 `kill_remark` signals)
  and 26 new keys (27 `remark` signals on 24 steps). Five texts were
  dropped: two under 12 letters, three shared with a key attached
  elsewhere.
- **Class gaps** (not established; no text written by hand). Of the 22,
  ten are the kill keys' already listed above (Blackjaw for the Warrior
  and the Ranger, Ignagduk for the Ranger, Viper Napuatzi for the
  Huntress, Captain Hartlin for six classes). The other twelve:
  `CanopyKillRitualBoss` for the Druid; `BonePitsMastodonTusksHeld` and
  `ForgottenTempleQuestComplete` for the Monk;
  `MachinariumLowerPowerSecondGenerator` and
  `SingingCavernsSinTakingSpearComment` for the Ranger;
  `JourneysEndVerisiumObtainedNotKnown` for the Witch;
  `JourneysEndUseSpikes` for the Warrior, the Ranger, the Witch and the
  Sorceress; `QimarOlrothDefeated` and `RavineBlackjawBossDefeated` for
  the Huntress.
- **What changed for the bosses above.** Of the bosses the previous
  section left not established for want of a key, nine now have one
  attached by this rule, as a `remark` signal: The King in the Mists,
  Mektul, Krutog, The Prisoner, Heldra and Isolde (`IceVSFireBossDefeated`),
  Azmadi (`QimarOlrothDefeated`), Stormgore (`RavineBlackjawBossDefeated`,
  the interlude ravine fight), Oswin (`PrisonForsakenSonBossDefeated`),
  and Torvian besides. Azarian, Benedictus, Tavakai, Siora and Elzarah
  stay not established.
- **Measured live** (2026-10-28, Live 15, one new Ranger). The tree
  remark showed in the voiced-lines list with the character's name as
  prefix, the reader matched it to the Ranger's row and ticked "Search
  the Grelwood" 2 min 11 s before Una's first line, which did not tick
  it again; `Client.txt` had no line for it (§ "Live 15: a quest-moment
  remark in the game"). The other classes and the other 25 keys are not
  measured live.

### The Bloated Miller: what ticks his step

Why "Slay the Bloated Miller" ticked 10 to 20 s after his death, and the
level-up that ticks it at the kill since the tracker's 0.1.1. Read on
2026-10-28 from the owner's store (the overlay's `overlay.log`) and
`Client.txt`, read-only, by scripts kept outside the repository.

- **The last playthrough** (measured). A new Warrior entered The Riverbank
  at 08:29:51Z; *Read the screen* was turned on at 08:31:06Z and logged
  `screen: idle (no demand)`, and no `screen:` line followed until the
  encampment. The Miller's first line came at 08:32:53Z and his last at
  08:33:39Z, and the level-up to 2 at 08:33:42Z (observed 3 s after his
  last line, consistent with the kill). Mortimer's
  "Well done! Please come inside." came at 08:33:52Z, and the tracker
  logged the move to the next step in that same second; the encampment
  loaded at 08:33:57Z. Live 13 had seen the same: the step changed near
  the town, not on the kill.
- **Cause** (measured). The engine did tick the step, but only on
  Mortimer's line, 10 to 13 s after the kill, as the player neared the
  encampment. No step of Reaching Clearfell carried a screen signal for
  the Miller, so with *Read the screen* on the reader had no demand in The
  Riverbank and never looked at his bar.
- **The screen at his kill** (measured, a replay of Live 8's kept capture
  with `quest-tracker-replay screen --bar "The Bloated Miller" --class
  Warrior`, 2026-10-28). One `bar_gone` at the kill (his bar last seen at
  20:19:44.847Z, the kill press at 20:19:45.913Z) and the Warrior's
  `kill_remark` at 20:19:48.864Z. Also two `bar_gone` at 20:11:47Z and
  20:13:04Z while he lived: Live 8's first run, in which the person walked
  away from him.
- **The level-up at the kill** (measured over the owner's whole log, its
  lines from 2025-08 to 2026-10). Every visit to The Riverbank that held a
  level-up held one, to level 2, after the Miller's first line and 0 to 9
  s after his last: 17 of 17. The level-up is logged at the kill, before
  Mortimer's thanks and the encampment entry; the bar goes about 2 s after
  it and the remark about 3 s after it (the Live 8 replay). A first
  level-up in The Riverbank before his death was not observed.
- **Why a new signal kind** (static reading of the tracker's engine). The
  existing `level` signal is read from the character's level whenever a
  status is computed, in any area, so every character already at level 2,
  and every stored one loaded at start, would count the step as reached.
  The `level_up` signal is kept as evidence when the level-up line comes,
  for the character the engine takes it as, in the named area, and is
  never read from state.
- **Decisions** (the owner, 2026-10-28). The level-up is the Miller's
  signal: "use this. first level up can come only from the miller". His
  bar and every class's kill remark ship too, with the walk-away early
  tick (with *Read the screen* on) kept as a known limitation, as for
  Beira, Blackjaw and Lythara. Mortimer's line stays the step's first
  signal and ticks it when none of the others came.
- **Consequence.** In practice the level-up ticks the step first, the
  reader's demand for the Miller then ends, and the overlay never reads his
  bar or remark; they are the route for a level-up the engine does not take
  as the character's. So a class's Miller remark cannot be proved in the
  overlay live; the texts are proved by the matcher's tests and the
  Warrior's replay.
- **In the game** (measured 2026-10-28, Live 14, one new Warrior, *Read
  the screen* off). The level-up to 2 was logged in the same second as
  the Miller's last line, the tracker ticked his step in that second, and
  Mortimer's thanks came 77 s later, with no second tick on it. The kill
  itself was not timed by a press; the person reported that the row
  changed at his death (§ "Live 14: version 0.1.1 in the game").

## Character detection

All of this is measured on 2026-10-24 unless labelled otherwise.

- Six names appear in `has received` lines, and none of the six ever appears
  in a `has joined the area` or `has left the area` line: these are the
  owner's own characters.
- Thirteen other names have level-ups (at levels 66 to 89), and every one of
  them also appears in a join or leave line: these are party members.
- One more name has a single level-up to level 2 and nothing else. Whether it
  was an own character deleted early is not established.
- No line marks character select or logging in as a character (not
  observed). In the whole log one character switch within a session was
  observed; the session marker therefore says nothing about which character
  plays.
- **The class field of a level-up line is the ascendancy once the
  character has ascended** (measured 2026-12-13). Over the whole log the
  field reads Blood Mage 21 times, Disciple of Varashta 63, Druid 2,
  Duelist 22, Invoker 2, Lich 60, Master at Arms 43, Mercenary 4, Monk 17,
  Pathfinder 2, Ranger 6, Ritualist 1, Sorceress 30, Titan 110, Warbringer
  4, Warrior 65 and Witch 56. On the 1.0 character it was `Duelist` for 22
  lines and `Master at Arms` for the 43 after its ascension: the base class
  until then, the ascendancy's name after. Three of the names have spaces,
  which the parser already took (everything between the brackets). The
  template is the game's row `HUDContactCharacterLevelChanged`, `{0} is
  now level {1}` (static reading of `clientstrings.datc64`, 2026-12-13);
  which row builds the `<name> (<class>)` argument is not established and
  does not need to be, since the log measures the result. The engine
  stores the field as logged and keeps one character across the change;
  nothing in the tracker depends on the base class. The data's `classes`
  table (poe2db's Ascendancy page, "Character remarks") resolves each of
  the nine ascendancy names in the log to its class, and
  `quest-tracker-replay state` reports it as `base_class`.
- **On 1.0 no reward line confirms a character** (2026-12-13). The 1.0
  character still became the player's own, through the rule for a new
  character from The Riverbank (measured by replay). The open case is a
  character whose start in The Riverbank is not in the log: a level-up
  takes it up as unconfirmed and, with no reward line to come, it stays so
  until the player confirms it in the picker (static reading of the
  engine's rules; not observed).
- **A new character's first area** (measured 2026-10-25, over the owner's
  whole log, read-only). The log holds 12 entries to The Riverbank
  (`G1_1`), and every one is generated at area level 1 (`Generating level
  1 area "G1_1"`): level 1 is the area's level, not a sign of a new
  character. Eight of the entries, one per character, are followed in the
  same session by that character's first level-up, to level 2, 23 to 110
  lines later, with no other level-up in between; the name in that
  level-up never joined or left the area, and 7 of the 8 names later
  appear in a `has received` line. Between those eight entries and their
  level-ups no `[WARN] … unknown build` line or other client line names
  the character: in the Live 1 session (11:12Z-11:19Z on 2026-10-25) the
  only lines there are NPC lines (Wounded Man, Mortimer, The Bloated
  Miller), chat and client lines.
- **A relog inside The Riverbank** (measured 2026-10-25, same log). The
  other four entries re-generate one instance (one seed) in four
  consecutive sessions, each ended by a session marker before any
  level-up. All four are the same character, still at level 1: its first
  level-up followed its fifth entry to that instance, in the next session
  (that fifth entry is one of the eight above). So an existing character
  re-entering `G1_1` was observed, four times, each a relog of a
  character that had not yet levelled. In each of those four sessions a
  `[WARN] Character <name> has unknown build of path: None` line named the
  character 1 to 2 s after the entry. That line is not a general signal:
  the whole log holds 27 of them, all for this one character, in five
  sessions; none followed that character's fifth entry (the one before its
  level-up), and none came for any of the 7 other new characters. A `G1_1`
  entry alone therefore does not tell a new character from a relog. A
  character past level 1 entering `G1_1` was not observed up to Live 2;
  Live 3 observed it (below).
- **The Riverbank's seed** (measured 2026-10-25, one player's whole log up
  to the end of Live 3, read-only, by a script kept outside the repository).
  The log holds 16 entries to `G1_1`, from 2025-08-29 to 2026-10-25, and
  they generate 10 distinct seeds, that is 10 instances. Each instance's
  first entry is followed by its character's first level-up (for the
  instance relogged four times, after its fifth entry; for Live 3's, after
  its second). The other 6 entries re-enter an earlier entry's instance,
  with the **same seed**, and each is the same character as that instance's
  earlier entries: four in consecutive sessions on 2026-05-29 (the relogs
  above, still at level 1) and two in Live 3, one at level 1 and one after
  the character's level-up to 2, which is the past-level-1 relog not
  observed before. The 10 first level-ups name 10 different characters, so
  no new instance was a stored character coming back (re-entries with a new
  seed: 0 observed). Each re-entry came right after a session marker; 2 of the 10 new instances followed another area in the same
  session (after `G2_town` on 2025-08-30, after `G1_town` on 2025-12-12).
- **The name line on a relog** (measured, same reading). The `[WARN]
  Character <name> has unknown build of path: None` line came within 2 s
  of 4 entries, all to the 2026-05-29 instance: its first entry and the
  next three. So it came after 3 of the 6 re-entries (the fourth relog on
  2026-05-29 had none) and after neither of Live 3's two. This corrects an
  earlier count of "four relogs with the line", which took that instance's
  first entry for a relog.
- **`Requesting to complete all tutorials due to the client setting`**
  (measured, same reading). It followed 8 of the 10 new instances, every
  one since 2025-09-06: in 7 of them 0 to 2 s after the entry, in the
  2025-09-06 one 57 s after. It followed none of the 6 re-entries, and once
  it came 1 s after a hideout entry instead. It is a client-setting line
  that names no character, and the tracker does not read it.
- **The entry line names no character** (measured). All 16 entries are
  `Generating level 1 area "G1_1"`: the number is the area's level, not the
  character's, and the entry line names no character. Live 3's relog after
  the level-up to 2 was generated at level 1 as well.

From those counts the tracker's rules are (a design choice built on the
measurements, not a measurement): a name in a `has received` or `has lost`
line is own; a name in a join or leave line is not own for the rest of that
session; a level-up of an own character makes it active and records its class
and level; a level-up of any other name not excluded makes it active but
unconfirmed until a reward line or the player confirms it; events before any
active character are held for the first one that becomes active in the
session, and dropped and counted at session end if none does; a character the
player pins gets every event; `has been slain` never changes the active
character. Names seen only in join or leave lines are kept in memory for one
session and never written anywhere. The new character from The Riverbank
(below) is the one exception to the pin and the hold: while it is open, the
session's events go to it, and a pin its entry released waits for it.

From the Riverbank counts (again a design choice resting on them, not a
measurement): a level-1 `G1_1` entry starts a new, unnamed character once
the relog window below closes without a relog, and its events go to it
instead of the hold, so Act 1 progress shows within seconds;
it is never listed among the characters. The first level-up after it,
from a name not excluded as a party member, names it: that name becomes
own and active with no pick, takes the progress and is stored. The entry
releases a pin, and the named character is pinned in its place, because
the pin a player sets on one character would otherwise hide every later
new character.

The relog rule (a design choice, the owner's of 2026-10-25, resting on the
27 lines and the four sessions above): the `[WARN] Character <name> has
unknown build of path: None` line is read, in that exact shape only, as a
character's name. Because that line comes after the entry, the tracker
waits before it decides (the owner's choice after launch 7, "wait, then
decide"): a level-1 `G1_1` entry, while no new character is open, opens a
relog window of 5 s and changes
nothing else, with no note, the pin and the active character kept, and
the window's events waiting. Such a line no more than 5 s after the entry,
before any other area entry, naming a character the tracker already
stores, makes the entry a relog: the window closes having changed nothing,
no new character starts and no pin is released, that character is active,
and the window's events go where routing sends them. Any other such line
changes nothing. The window otherwise closes on another area entry, a
line more than 5 s after the entry, a level-up, a session marker, the
player's pin (which decides it for the pinned character), or, on
a quiet log, the overlay's clock passing 5 s of log time after the entry
(at most about 7.5 s after it: 6 s counted from the log's whole-second
timestamps, up to 1 s of offset between a line's stamp and when it was
written, and two 250 ms polls); only then does the entry start (or resume) the new character and
release a pin. So a relog never shows a new character, even for a
moment. The 5 s bound is the measured 1 to 2 s with room to spare; a
2 s window was rejected for having none. Because the line came for one
character only, its absence proves nothing: a relog without it still
starts the new character once the window closes.

The relogs measured before Live 3 were of a character with no level-up
yet, so no name was stored for the rule to match. For that case the unnamed new character
is kept as one provisional record (its progress, its event count, the pin
it released, the seed of its `G1_1` instance, and whether it is open),
saved apart from the characters. A session marker parks it instead of
dropping its events, and gives the pin back; a later level-1 entry to the
**same** instance (same seed, as the four measured relogs had) resumes it,
and one to another instance replaces it, counting the replaced record's
events as dropped apart from those that came before any character. A
level-up naming it, a relog by the rule above or the player's pin closes
the record. Up to the Live 3 build, a known character past level 1
re-entering `G1_1` with no build line showed as "New character" until its
next level-up; Live 3 observed exactly that relog, with no name line.

The seed rule (a design choice of 2026-10-25, resting on the seed
measurements above: every one of the 6 re-entries had its instance's seed,
and none of the 10 new instances was a stored character's return): each
stored character keeps the seed of the Riverbank instance it was last
decided to be in, given to it when a decision puts it there (the new
character's seed passes to the name its level-up gives it, or to the
character a pin hands its progress to, and a relog decided by seed or by
the name line records that entry's seed; a routed event never records
one). A level-1 `G1_1` entry whose seed is that of exactly one stored
character, and of no parked new-character record, is that character's
relog, decided at the entry with no wait. Any other entry opens the relog
window above, and the name line keeps working inside it; two characters
with one seed fall back to the window. A stored character returning to
The Riverbank in a fresh instance (its old one closed) still starts a "New
character" that its next level-up hands back; that case was not observed
in the log.

## What poe2db step text matches

*(pre-1.0; superseded by the 1.0 data refresh of 2026-12-11)*

- **What poe2db offers** (measured 2026-10-24). `https://poe2db.tw/us/Quest`,
  tab `#Quest`, lists 116 entries, each a link with its type (`Normal`,
  `Optional`, `Important`, `MasterMission`), act (`Act 1` to `Act 6`, and
  `Act 10`), reward and description. Some quests repeat per act (Ancient
  Beacons, The Runeseeker, The Trail of Corruption). Tab `#Quest_Markdown5`
  ("Community Wiki") holds per-act Zone, Action and Reward tables of the
  permanent rewards; it is community prose under the footer's CC BY-NC-SA 3.0
  notice, so worth reasons are written in our own words. Each quest page has a
  steps table: per step a title, text, `Area:` with the area name, optionally
  `NPC:` names, a dialogue topic and the dialogue split into snippets; then a
  reward table.
- **The campaign pages** (measured 2026-10-25). `fetch` cached 74 campaign
  quest pages for poe2db's Acts 1 to 6 (16 in Act 1, 13 in Act 2, 7 in Act
  3, 23 in Act 4, 7 in Act 5, 8 in Act 6), 709 steps in all. 11 of the 74
  pages carry no steps table (Back in the Bottle, Blank Runes, Cracks in the
  Earth, Greater Blank Runes, Infiltrating Oriath, No Rest for the Blighted,
  Pinned Down, Pleasure and Pain, Siren Pearl, The Blind Beast, The
  Forgotten Prisoner); `extract` drafts them with zero steps and names them.
- **poe2db's Act 6 is the interludes** (measured 2026-10-25). Every one of
  the 21 distinct `Area:` names on its Act 6 pages (Recruit the Ezomytes,
  Maraketh and Vaal, Clearing the Way, Howling Winds and the rest) is the
  `[SCENE] Set Source` name of a `P1_*`, `P2_*` or `P3_*` area in the log.
  **Act 5** (measured 2026-10-25): its pages name no `Area:` at all, and
  the log then had no Act 5 play, so the data file ticked its quests by
  hand until the 1.0 run of 2026-12-13 ("Acts 5 and 6 on client 1.0.0").
  **The five interlude quests are gone** (measured 2026-12-13): poe2db
  answers HTTP 404 for the pages of Clearing the Way, Howling Winds and
  Recruit the Ezomytes, the Maraketh and the Vaal, and its index of
  2026-12-11 lists none of them (its Act 6 rows are the three Saving quests
  and The Edge of Oblivion). The game's 1.0 `quest.datc64` holds none of
  the five names and `queststates.datc64` none of their step texts (static
  reading; positive controls: Saving the Sekhema and "Enter Asala's Dream"
  are found). The 1.0 run entered no `P*_` area (not observed). The five
  left the data on 2026-12-13, which leaves 96 quests, 87 of them with
  their own poe2db page; a stored override for one of their ids is ignored.
- **Dialogue against the log** (measured 2026-10-25, `coverage` over every
  fetched page). Over the 74 pages, 28 of which carry dialogue, 2 of 582
  dialogue snippets equal or contain a line the same NPC was logged saying,
  and 5 share a run of four words with one; 17 of the pages' NPCs have any
  line in the log at all. For example, none of Renly's 34 logged lines (10
  distinct, all vendor lines) is his step-6 dialogue in Reaching Clearfell
  (measured 2026-10-24). poe2db shows the dialogue window's text, and that
  text was not observed in the log.
- **What does match** (measured 2026-10-25). A step's `Area:` name equals the
  `[SCENE] Set Source` name of that area: 83 of the 85 distinct `Area:`
  names on the pages are names the log shows; the two that are not, Lightless
  Passage and The Well of Souls (both from the Act 2 quest The Well of
  Souls), are areas this log never entered. The step's NPC and boss names are the speaker names of
  the log, and the reward text matches the `has received` lines once the
  markup is stripped.
- **Consequence.** Step text is for display. Matching uses the area, the
  speaker names and the reward text; an NPC-line signal in the quest data
  comes from a line seen in the log, never from poe2db's dialogue.

## Per-quest detection

*(pre-1.0; superseded by the 1.0 data refresh of 2026-12-11)*

What `apps/quest-tracker/data/quests.json` claims for each campaign quest
(curated 2026-10-25). The file was built by hand from `extract`'s draft of
the 74 pages above and a read-only scan of the owner's log, not generated by
the tool; the 13 rows marked "community table" are permanent rewards that
poe2db's index lists in its community table without a quest page of their
own, sourced to the index page.

- **Detection**: `auto` when the quest's completion is a measured signal (a
  reward line, a points line or an area entry in the area the scan counted
  it); `partial` when only its unlock or steps are (area entries, a boss's
  voiced line), so the player ticks the end; `manual` when nothing about it
  was measured. "auto (inferred)" in the table marks a completion that is a
  later area entry standing for steps the log does not record, such as a
  talk ("Town dialogue" above); the quest's `notes` say why.
- **Evidence**: `measured` when the completion signal is; `static` when the
  steps and areas come from poe2db's page alone; `not-established` when the
  page has no steps table either, so only the quest's name, act and rewards
  are known.
- **Worth**: `yes` for a permanent character stat, an ascendancy or the main
  story; `optional` for gems, lasting items and unlocks; `no` for story-only
  or currency-only side content.

Totals: 32 auto, 42 partial, 13 manual; 32 measured, 44 static, 11
not-established; 50 worth it, 14 optional, 23 not. No Act 5 quest uses a
measured signal (see "What poe2db step text matches").

**Secrets in the Dark and The Mysterious Shade** (measured 2026-10-25,
read-only over the owner's `Client.txt`, unless labelled otherwise). Una's
voiced lines in the Grelwood (`G1_4`) and the Grim Tangle (`G1_6`), in the
order they came; 7 sessions of the log up to Live 2 hold her Grelwood
lines, and they came in the same order in each of them. Live 3 is an
eighth, with her first line only:

| Area | Una's line | Sessions | Where it falls |
|---|---|---|---|
| `G1_4` | "What happened here...?" | 8 | her first Grelwood line each time, when she is summoned at the Tree of Souls |
| `G1_4` | "I'll wait here. The old magicks will protect me." | 4 | 2 to 8 s after it (from December 2025 on; 8 s in Live 2) |
| `G1_4` | "Good. Now the others!" | 6 | after that session's Red Vale (`G1_5`) visits |
| `G1_6` | "The old magicks still thrive! The way is open. Please, hurry." | 6 | after "Good. Now the others!" each time |

- Secrets in the Dark was *available* from Clearfell (`G1_2`) and in
  progress only from the Grelwood in Live 2 (measured): its first step's
  signal is the Grelwood entry, and Renly gives the quest in a talk the
  log does not record. The data's `start` signal, Reaching Clearfell done
  (which fires on the Clearfell entry), makes it in progress from there.
  That start is **inferred**, not measured: the Clearfell entry is the
  earliest evidence of the talk, not the talk.
- The wait line follows the talk, not the summon (measured 2026-10-25). In
  Live 2 the person had talked to Una ("even after talking to una", Live 2
  capture), and the wait line came 8 s after "What happened here...?". In
  Live 3 the person summoned her without the talk: "What happened
  here...?" came at 21:16:26 local time and the game closed about 2.5 min
  later with no wait line. Sessions before December 2025 never have it.
  So "What happened here...?" is the signal of "Search the Grelwood"
  (summoning her ends the search), and the wait line alone is the signal
  of "Ask Una for help" (**inferred**: it follows the talk, two sessions
  read against what the person did). Where the wait line never comes, the
  Red Vale entry completes the steps before it, as the engine takes the
  highest step reached. Up to the Live 3 build both first lines were the
  signals of "Ask Una for help", so a summon alone showed "Find the Red
  Vale" (Live 3). That "Good.
  Now the others!" is "Use the Rune Spikes" is **inferred** from its place
  after the Red Vale; that the Grim Tangle line is The Mysterious Shade's
  "Speak to Una about the roots" is **inferred** from the step text.
- The Mysterious Shade's "Find the Grim Tangle" carried the Grelwood entry
  as its signal, which fires on the way to Secrets in the Dark, before The
  Mysterious Shade unlocks; in Live 2 it showed that quest in progress
  that early (measured). The step now has no signal.
- Una's town lines match no signal, because each of her signals names its
  area and its exact line.

**Beira of the Rotten Pack, Blackjaw and Lythara** (the tracker's reading
of "Rewards after a boss kill" above, the owner's decision of 2026-10-25).
Beira's steps are "Reach Clearfell" (the `G1_2` entry, measured), "Find
Beira of the Rotten Pack" (any of her lines in `G1_2`, measured: her first
line comes when she is met), "Defeat Beira of the Rotten Pack" (no signal:
no line marking her defeat was observed, a negative not yet set against a
known kill, so the player ticks it), "Use the item it dropped" (no signal:
the use is not logged) and `done`, the `+10% to Cold Resistance` reward line
in any area (measured in Clearfell and, in 2 sessions, in the Mud Burrow;
that it may come in any area where the item is used is **inferred** from
those two). So her lines leave the defeat current whatever area comes next,
the tick shows the use, and the reward finishes the quest from either step.
No leave or timer inference marks the defeat (rejected by the owner,
2026-10-25). Blackjaw, the Remnant and Lythara, the Wayward Spear get the
same split, by analogy (**inferred**): their lines reach "Find …",
"Defeat …" has no signal, the "Use any item left after the fight" hint is
unchanged. Evidence an older build stored for a boss line on the fight step
matches no compiled signal now and is ignored, so such a character shows the
step its other evidence reaches.

**Treacherous Ground** (the tracker's reading of "Town dialogue" above).
Its unlock is the Clearfell Encampment entry (`G1_town`) or the Clearfell
entry (`G1_2`), whichever comes first. The pickup from Renly is a talk the
log does not record (two measured town visits); the town entry, where Renly
stands and on which Finding the Forge already unlocks, is the earliest
evidence of it. That the town entry stands for the pickup is **inferred**
(2026-10-25); a player who enters the town without talking to Renly sees
the quest available early.

**Find-it tips** (not a measurement). Five steps carry the owner's own
"how to find it" text in their `tip` field (2026-10-25): Slay the Bloated
Miller, Find the Mud Burrow, Find Beira of the Rotten Pack, Travel to the
Grelwood and Search the Grelwood. They are the owner's advice, not read
from the log or from poe2db, and change no signal.

| Act | Quest | Worth | Detection | Evidence |
|---|---|---|---|---|
| 1 | Reaching Clearfell | yes | auto (inferred) | measured |
| 1 | Treacherous Ground | optional | partial | static |
| 1 | Secrets in the Dark | yes | auto (inferred) | measured |
| 1 | The Mysterious Shade | yes | partial | static |
| 1 | Finding the Forge | optional | partial | static |
| 1 | The Lost Lute | yes | auto | measured |
| 1 | Sorrow Among Stones | yes | partial | static |
| 1 | Ominous Altars | yes | auto | measured |
| 1 | The Trail of Corruption | yes | partial | static |
| 1 | The Mad Wolf of Ogham | yes | auto (inferred) | measured |
| 1 | The Hunt Begins | no | partial | static |
| 1 | Blank Runes | optional | manual | not-established |
| 1 | Cracks in the Earth | optional | manual | not-established |
| 1 | Ancient Beacons | no | manual | static |
| 1 | Grim Portents | no | manual | static |
| 1 | Grave Tidings | no | manual | static |
| 1 | Beira of the Rotten Pack (community table) | yes | auto | measured |
| 1 | The Crowbell (community table) | yes | auto | measured |
| 1 | Candlemass, the Living Rite (community table) | yes | auto | measured |
| 2 | Earning Passage | yes | auto | measured |
| 2 | The City of Seven Waters | yes | partial | static |
| 2 | A Theft of Ivory | yes | partial | static |
| 2 | A Crown of Stone | yes | partial | static |
| 2 | The Forgotten Prisoner | no | partial | not-established |
| 2 | Back in the Bottle | no | partial | not-established |
| 2 | Tradition's Toll | yes | auto | measured |
| 2 | Ancient Vows | yes | auto | measured |
| 2 | Ascent to Power | yes | partial | static |
| 2 | The Trial of Time | no | partial | static |
| 2 | The Well of Souls | no | partial | static |
| 2 | Desert Omens | no | partial | static |
| 2 | Ash and Bone | no | partial | static |
| 2 | Kabala, Constrictor Queen (community table) | yes | auto | measured |
| 2 | Sisters of Garukhan Shrine (community table) | yes | auto | measured |
| 3 | Legacy of the Vaal | yes | auto | measured |
| 3 | The Slithering Dead | yes | auto | measured |
| 3 | Treasures of Utzaal | optional | partial | static |
| 3 | Tribal Vengeance | yes | auto | measured |
| 3 | The Trials of Chaos | yes | partial | static |
| 3 | Savage Wilds | no | partial | static |
| 3 | Blood Offerings | no | partial | static |
| 3 | Mighty Silverfist (community table) | yes | auto | measured |
| 3 | Blackjaw, the Remnant (community table) | yes | auto | measured |
| 3 | Sacrificial Heart (community table) | yes | auto | measured |
| 4 | The Runeseeker | optional | partial | static |
| 4 | The Search | yes | partial | static |
| 4 | The Blind Beast | optional | partial | not-established |
| 4 | Shrike Island | optional | partial | static |
| 4 | Land of the Kin | yes | partial | static |
| 4 | Utopia | yes | partial | static |
| 4 | Whakapanu Island | optional | partial | static |
| 4 | Abandoned Prison | yes | auto | measured |
| 4 | The Prisoner | no | partial | static |
| 4 | Tribal Medicine | yes | auto | measured |
| 4 | Dark Mists | yes | partial | static |
| 4 | Trial of the Ancestors | yes | auto | measured |
| 4 | Greater Blank Runes | optional | partial | not-established |
| 4 | Tawhoa's Test | yes | auto | measured |
| 4 | Tasalio's Test | yes | auto | measured |
| 4 | Ngamahu's Test | yes | auto | measured |
| 4 | Siren Pearl | optional | partial | not-established |
| 4 | Siege of Oriath | yes | manual | static |
| 4 | Hostile Takeover | optional | partial | static |
| 4 | Follow Tavakai | no | partial | static |
| 4 | Fate of the Vaal | no | partial | static |
| 4 | Blood in the Water | no | partial | static |
| 4 | Tidal Omens | no | partial | static |
| 4 | Navali's Rest (community table) | yes | auto | measured |
| 5 | The Siege of Oriath | yes | manual | static |
| 5 | Infiltrating Oriath | yes | manual | not-established |
| 5 | Plumbing the Depths | no | manual | static |
| 5 | Trarthan Gladiator | optional | manual | static |
| 5 | Pinned Down | optional | manual | not-established |
| 5 | Pleasure and Pain | no | manual | not-established |
| 5 | No Rest for the Blighted | no | manual | not-established |
| 6 | Recruit the Ezomytes | yes | partial | static |
| 6 | Recruit the Maraketh | yes | partial | static |
| 6 | Recruit the Vaal | yes | partial | static |
| 6 | Clearing the Way | yes | auto | measured |
| 6 | Howling Winds | yes | auto | measured |
| 6 | Shadow Over Ogham | no | partial | static |
| 6 | Sands of Ruin | no | partial | static |
| 6 | Death in the Ranges | no | partial | static |
| 6 | Oswin, the Dread Warden (community table) | yes | auto | measured |
| 6 | Skullmaw Stairway (community table) | yes | auto | measured |
| 6 | Qimah Boons (community table) | yes | auto | measured |
| 6 | Lythara, the Wayward Spear (community table) | yes | auto | measured |

**The Crowbell** (not observed, 2026-10-30, read-only over the owner's
`Client.txt`): no NPC or speaker line names it; the name appears only in
asset-download lines and a chat name. Its "Find The Crowbell" step (0.2.0)
therefore has no signal and is ticked by hand; the quest's done signal is
still the passive points line in Hunting Grounds. The remark on first
seeing it (`CrowbellSeenComment`) stays unattached until it is measured.

### Acts 5 and 6 on client 1.0.0

Measured 2026-12-13 on the owner's 1.0 run (one character, one pass through
each act), read with the replay tool's `events`; table keys are static
readings of `npctextaudio.datc64` through `classlines lines`, which found
all 29 exact NPC lines the data uses and none of them a class's variant.
`fixtures/sessions/act5_6.txt` replays the route under an invented name.

- **Order of first entries.** Act 5: Oriath Harbour (`G5_1`), The Hideaway
  (`G5_town`), Slums of Theopolis (`G5_2`), The Cisterns (`G5_3_1`), Plaza
  of Patrons (`G5_5`), The Grand Arena (`G5_6`), Eternal Pantheon (`G5_7`),
  The Hallowed Tombs (`G5_8_1`), Blighted Crypt (`G5_8_2`), Gardens of
  Cecilia (`G5_9`), Fallen Estates (`G5_10`), Estate of the High Templar
  (`G5_11`), Den of Pleasure (`G5_4`), The Undercroft (`G5_12`), Cradle of
  the Nine (`G5_13`), The Procession Hall (`G5_14`), Noble Terraces
  (`G5_15`), Square of the Saviour (`G5_16`). Act 6: All That Remains
  (`G6_town`), Corrupted Expanse (`G6_1`), Asala's Dream (`G6_2`),
  Doryani's Dream (`G6_3`), Tavakai's Dream (`G6_4`), Oriana's Dream
  (`G6_5`), Domain of the Beast (`G6_6_1`), Nexus of Nightmare (`G6_6_2`).
  All 26 are `measured` in the data now, so no area of the file is left
  unmeasured.
- **The rules used.** An area entry is measured; that an entry finishes a
  quest is an inference, flagged `done_inferred` and called "Done
  (inferred)" in the quest's notes. A quest that ends in a fight is never
  done on entering the fight's area: its `done` is a points line in the
  area the log showed it in, else an NPC's exact line that followed the
  fight there, else the next area the log showed. A boss's lines tick a
  "find" or "locate" step, never the defeat. An exact line is one the log
  showed, never a class's variant: Ursea's line to the Duelist in the Slums
  is keyed `Midwife_Duelist_Player_1` in the table, and Thrax has one that
  names the class too, so neither is used. A quest that stays `partial` or
  `manual` closes its window on entering All That Remains.

| Act | Quest | Detection | Evidence | Done on |
|---|---|---|---|---|
| 4 | Siege of Oriath | auto (inferred) | measured | entering Oriath Harbour (`G5_1`), where its last step, "Travel to Oriath", lands |
| 5 | The Siege of Oriath | auto (inferred) | measured | the Countess's line after Lumerius falls in `G5_16` (key `LumeriusDefeated_5_Oriana`), or entering `G6_town`; never the `G5_16` entry |
| 5 | Dear Veronica | auto | measured | the passive points line in `G5_town` |
| 5 | Pleasure and Pain | auto | measured | the passive points line in `G5_4` (that they are this quest's is a static reading) |
| 5 | The Blighted | auto (inferred) | measured | Elwynian's two lines at the blight's destruction in `G5_8_2`, 20 s apart (keys `Elwynian_OnBlightDestroyed_A1_Wild` and `_D1_Wild`) |
| 5 | Restoring the Supply | auto (inferred) | measured | Elwynian's turn-in line in `G5_town` (key `Elwynian_WellQuestTurnInKnown_B2wild`; the table's other turn-in line was not seen and is not used) |
| 5 | The Rat Eater | partial | static | nothing; the Deranged Man's lines and those under his own name, Rafe, the Pleasant, in `G5_12` tick its first two steps |
| 5 | Blood Beneath the Tombs | partial | static | nothing; the Sanguar Acolyte's line in `G5_8_1` ticks "Locate the Sanguar Acolyte" |
| 5 | Eternal Servants | partial | static | nothing; shown from `G5_town`, its battles are in areas outside the data |
| 5 | Infiltrating Oriath, Pinned Down, No Rest for the Blighted, Plumbing the Depths, Trarthan Gladiator | manual | not-established | nothing: no signal of theirs was observed |
| 6 | Saving the Sekhema | auto (inferred) | measured | the Hooded One's two lines after the fight in `G6_2` (keys `Mentor_A6_AfterAsala_A1_Wild`, `_B1_Wild`) |
| 6 | Saving the Thaumaturge | auto (inferred) | measured | the same pair in `G6_3` (`Mentor_A6_AfterDoryani_...`) |
| 6 | Saving the Chieftain | auto (inferred) | measured | the same pair in `G6_4` (`Mentor_A6_AfterTavakai_...`) |
| 6 | The Edge of Oblivion | auto (inferred) | measured | the Hooded One's or Doryani's line after the Beast falls in `G6_6_2` (keys `HoodedMentor_GV_Beast`, `Doryani_Prologue_OverBlack`); never the `G6_6_2` entry |

- **Why Siege of Oriath had to finish.** Before this, nothing finished the
  Act 4 quest, six Act 5 quests unlock on it, and the replay of the 1.0
  character at level 66 still showed them locked. The Act 5 side quests
  whose first area the log showed now unlock on that area instead (Dear
  Veronica in the Plaza of Patrons, Pleasure and Pain in the Fallen
  Estates, The Blighted in the crypt, The Rat Eater in The Undercroft,
  Restoring the Supply and Eternal Servants in The Hideaway).
- **Step signals.** Each "Enter ..." step of the two main quests is its
  area's entry. Boss lines tick the step before the fight: Odyg, the Watch
  Sergeant (one speaker; `G5_1`), Thrax (two of his fight lines, each in 2
  of 2 fights, keys `CyclopsMiniBoss_HulkSmash_5` and
  `CyclopsMiniBoss_Ignite_...`), Armando, Magnus, Lumerius, Asala and
  Tavakai in their dream forms, and Oriana. Doryani, the Prodigium speaks
  from his dream's entrance on, so his lines tick nothing. No line of the
  Vermin Lord, Siro or Paulius was observed.
- **What stays inferred or open.** Every "auto (inferred)" row above can
  show done before the last talk or the reward. The points in `G6_5` are
  not attributed to a quest. The reward artefacts poe2db's pages split
  (Pleasure and Pain's quantity, The Blighted's gem level, a development
  marker on No Rest for the Blighted's reward) were corrected from the
  cached pages. One run measured each of these; a second character has not
  repeated any.
- **Seen, not acted on.** poe2db's 2026-12-11 index lacks pages the data
  ships (No Rest for the Blighted, Plumbing the Depths, Siege of Oriath,
  Trarthan Gladiator) and lists three under slugs the data does not use
  (Death in the Ranges, Sands of Ruin, Shadow Over Ogham). Not checked
  further.

### Rewards the 1.0 client no longer logs

Fourteen quests, all in Acts 1 to 4, were finished by a reward line (19
signals); no Act 5 or 6 quest was. On 1.0 the line does not come ("Reward
lines on client 1.0.0"), and the replay of the 1.0 character left all
fourteen in progress. The owner, 2026-12-13: "for the quests that finish on
item maybe there is some other way we can capture them. for example beira
and candlemass quests can be considered done on boss death (as a workaround
since using their items dont log anymore)". Each replacement below was
measured twice: on the 1.0 run, and as a control on every pre-1.0 run of
the same quest (the 84 reward lines of 2025-08 to 2026-10). Table keys are
static readings of the 1.0 `npctextaudio.datc64`. No 1.0 points line falls
in any of these quests' areas, so no points line can stand in.

| Quest | 1.0 workaround (`done`) | 1.0 run | Before 1.0 |
|---|---|---|---|
| Ominous Altars | The King in the Mists in `G1_12`, any of "We will meet again...", "So long as you know me, I will always exist...", "This is not the end..." | the first was the last of his 10 lines that visit; the town 3 min later | each was the last line of its fight and was followed by the +30 Spirit line 7 to 37 s later (3, 2 and 1 runs) |
| Candlemass | the Countess in `G1_15`, any line | her line at the Geonor fight, 11 min after the first entry | the +20 Life line came 1.4 to 14.7 min before her line, 6 of 6 |
| Sisters of Garukhan | Jamanra in `G2_9_2`, "You are relentless... But that makes you predictable." (key `FaridunKing_SpiresSummonStart`) | on the second visit, 9 min after the first entry | the resistance line came 1.4 to 3.6 min before it, 4 of 4 |
| Tawhoa's Test | Hinekora in `G4_4_2`, "The cycle of life continues. The lone traveller journeys on." (`Hinekora_TawhoaTestEnd`) | 1 min after the entry | its reward 6 to 49 s later, 4 of 4 |
| Tasalio's Test | Hinekora, "The sea holds many secrets for those who seek." (`Hinekora_TasalioTestEnd`) | 8 min after the entry | its reward 5 to 17 s later, 4 of 4 |
| Ngamahu's Test | Hinekora, "The warrior emerges from the caldera, born anew." (`Hinekora_NgamahuTestEnd`) | 10 min after the entry | its reward 5 to 10 s later, 4 of 4 |
| Navali's Rest | Hinekora in `G4_4_1`, "The Ancestors see you. You are welcome... in our Halls of the Dead." (`Hinekora_OnAllTestsComplete`) | 12 min after the `G4_4_1` entry, before the Halls were entered | the mana line 15 s to 2.8 min later in 3 of 4; on a later visit in the fourth |
| Beira of the Rotten Pack, Blackjaw the Remnant, Tribal Vengeance | the reward line, or the **bar-gone done gate** ("Rewards after a boss kill") | no line marks the kill; their lines tick the steps before it | their lines preceded the reward line in every run |
| Abandoned Prison | the flask line, or the Voice of the Emperor's altar line in `G4_5_1` (`IzaroPrisonLifeChoice`, `IzaroPrisonManaChoice`) | **not observed**: three visits, no altar line | the altar line came in the same second as the flask line, 5 of 5 |
| The Slithering Dead, Tribal Medicine | the reward line, or the **QUEST COMPLETE done gate**: the banner in Servi's window in `G3_town`, or Kaimana's in `G4_town`, `G4_11_1a` or `G4_11_1b` | no line of any speaker marks them (Servi's vendor lines; Kaimana's only at her rescue; the Great White One none) | none either |
| Ancient Vows | unchanged: it waits for the player's tick | no line at the altar | none either |

- **Labelled.** The seven NPC-line quests are `done_inferred`, and their
  notes say `Done (inferred)` and `1.0 workaround`: the line is a stand-in
  for the reward, so the quest can show done before the item is picked
  up, turned in or used. An inferred done may carry no reward signal, so
  those seven lost theirs; on an older log the new line still comes, so an
  old log still finishes them (Candlemass and the Sisters later than their
  reward line did, the others earlier).
- **The King's key says something else.** "We will meet again..." is keyed
  `KingInTheMists_PlayerDies`, yet each time the log had it the character
  had not died and the reward followed; the other two are keyed
  `TheKingInTheMists_Treant_Death...`. The measurement decides; both are
  recorded.
- **Candlemass and the Sisters are later events.** Neither has a voiced
  line of its own, so the gate is the next boss's line in the same area: a
  player who skipped Candlemass or the shrine still sees the quest done.
- **An area entry is never one of these gates.** A `done` signal fires
  whenever it is seen, and every candidate next area is on the main path,
  so it would finish the quest for a player who skipped it.
- **Abandoned Prison is unproven on 1.0**: not inferred (the altar line is
  the reward's own moment), and it may wait for a tick.
- **The last three, checked again (2026-12-13).** poe2db's pages, the whole
  log and the 1.0 tables were searched for another moment. Servi's voiced
  line as she hands over the draught ("Drink this...") is a row of
  `npctextaudio.datc64` but was logged in none of the owner's runs, those
  with the reward line included, so it plays only in her dialogue window;
  her "venom vial" line was not logged either. Kaimana's reward speech is
  in `npctalkdialoguetextaudio.datc64` (dialogue-window speech, never
  logged), and her logged lines come only at her rescue. The Great White
  One has no lines; a character remark at its death exists
  (`TropicalIslandSharkBossDeath` in `characteraudioevents.datc64`) but
  would finish the quest before the fin is handed in. Ancient Vows has no
  NPC at the altar, and Kabala, who drops one of its two Relics, has no
  line that ends each fight (her last line varied over eight fights). The
  quest flags that mark these moments (`G4_3_1GreatWhiteOneKilled`,
  `Act4MedicineWomanRewardTaken` and others in `questflags.datc64`) are
  never logged. So The Slithering Dead and Tribal Medicine take the
  **QUEST COMPLETE done gate**: the screen reader's banner in the reward
  NPC's window, measured in Renly's (Live 8) and not in Servi's or
  Kaimana's. The banner names the window, not the quest: Servi also
  rewards Tribal Vengeance, and its banner finishes The Slithering Dead
  when that is still open, the first in data order. Ancient Vows keeps
  waiting for a tick.
- **Which character the lines count for.** These gates are NPC lines, which
  name no character and go to the active one; see "Character detection"
  for the 1.0 character that no reward line confirms.

## Seeing a voiced line from outside the game

Beira of the Rotten Pack's defeat is a voiced death cry with no words, and
`Client.txt` does not carry it (Live 4, § "Rewards after a boss kill"). This
section records what was read about seeing such a line from outside the
game, without touching the game's process: where the client keeps its
audio, how it loads it, and what Live 6's three outside instruments showed.

### The line the log does not carry

- **Her death cry has no text** (static reading of poe2db, fetched
  2026-10-26 by a side session,
  https://poe2db.tw/us/Beira_of_the_Rotten_Pack). Her NPC Text Audio table
  has 22 entries whose keys start with `CarrionCrone`. One of them,
  `CarrionCroneDeath`, has only its own key in the text field, and its
  audio path ends in
  `monsters/part1/act1/carrioncrone/carrioncronedeath.ogg`.
- **Death cries with words are logged** (measured 2026-10-26, the owner's
  `Client.txt`). Lythara's "Argh! You defy the very Spirit itself!",
  "Argh... was I...?" and "Argh.. forgive me.." are in the log as NPC
  lines like any other. `CarrionCrone` appears in the log only in the
  patcher's lines (`Queue file to download:
  FMOD/Desktop/CarrionCrone.bank`). The reading is that the log carries a
  voiced line through its text, so a line with no text leaves nothing to
  carry; that this is the mechanism is not established.
- **The client's settings that touch dialogue** (static reading of the
  owner's `poe2_production_Config.ini`, 2026-10-26).
  `enable_subtitles=true` and `output_all_dialogue_to_chat=true`;
  `mute_in_background=true`; `dialogue_sound_volume2=100`, with the master
  volume at 48 and music and effects at 41 each;
  `borderless_windowed_fullscreen=true` and `fullscreen=false`, at
  2560×1440; `chat_box_width=1040`, `chat_box_height=640` and
  `show_chat_timestamps=true`. Whether `output_all_dialogue_to_chat` is
  what puts NPC lines into the log is not established, and so is whether
  `mute_in_background` silences the game while it is not focused, which
  its name suggests (not measured).

### Where the client keeps its audio (static reading)

- **The GGPK's layout** (static reading, 2026-10-26). A side session's
  script walked the directory records of `Content.ggpk` read-only, with
  the game closed, reading record headers only; the planning run re-read
  its output, which stays outside the repository.
  - `Content.ggpk` is 154,759,947,271 bytes, GGPK version 3, whose names
    are UTF-16.
  - `/Bundles2` holds 67,533 files (131.2 GB), among them `_.index.bin`
    (115,154,591 bytes) and `_.index.low.bin` and `_.index.high.bin`
    (74 bytes each).
  - `/FMOD/Desktop/` holds 2,937 FMOD banks (15.5 GB), stored as plain
    GGPK files, not inside bundles: `CarrionCrone.bank` is 15,376,384
    bytes and `Una.bank` 680,896 bytes, beside `Master Bank.bank` and
    `Master Bank.strings.bank`.
  - Dialogue audio is in bundles under
    `/Bundles2/Streaming/Folders/audio/dialogue/`. Its `4.0/` folder
    holds 965 bundles named only by category (`npc.*`, `characters.*`,
    `monsters.*`, `mtx.*`); its `npc/` folder holds 88 bundles named by
    speaker, none of them for Una. There is also
    `/Bundles2/Folders/audio/dialogue/4.0/npc.bundle.bin`.
  - No bundle's name names the monster: which bundle holds
    `carrioncrone/*.ogg` is written only in the index.
  - A bundle is split into 256 KiB blocks, with a table of the blocks'
    sizes in its header. Offsets move with each patch.
  - The install folder has no `Bundles2` folder of loose files and no
    Oodle DLL; `fmod.dll` and `fmodstudio.dll` sit beside the exe.
- **What the client imports for audio** (static reading of
  `PathOfExile.exe` on disk, 2026-10-26: its import tables and a search of
  its strings, names only).
  - `fmod.dll` and `fmodstudio.dll` are delay-loaded.
  - For banks it links `Studio::System::loadBankCustom` and no other
    loader. `loadBankMemory` and `loadBankFile` are not in the exe as
    ASCII strings at all, so neither is looked up by a stored name; a name
    built at run time would not show in this search.
  - For core sounds it links `System::createStream`. `createSound`,
    `setFileSystem` and `loadSampleData` are neither imported nor in its
    strings, with the same caveat.
  - It also links `EventDescription::isStream` and `getSoundInfo`.
  - From kernel32 it imports `ReadFile`, `GetOverlappedResult(Ex)`,
    `CreateFileMappingW` and `MapViewOfFile(Ex)`, so the imports alone do
    not say whether `Content.ggpk` is read or mapped (the next subsection
    reads that it is mapped).
  - The exe holds the string `Content.ggpk` 4 times in ASCII and 14 times
    in UTF-16, and holds `NPCTextAudio`.

  The reading drawn from the imports, not established: every byte of a
  bank reaches FMOD through the client's own read callback, so a bank's
  reads are the game process's reads of `Content.ggpk`, and dialogue
  reaches FMOD through `createStream`. FMOD's documented behaviour,
  recalled and not fetched in that run, is that a bank's metadata loads
  when the bank loads, its sample data on first use unless loaded
  explicitly, and a streamed sound pulls its data as it plays.

### How the client loads its audio (static reading)

Read on 2026-10-26 in the Ghidra project of a copy of the client
(`PathOfExile.exe`, 78,335,832 bytes, file date 2026-10-19), through the
ghidra MCP's read tools; nothing here was measured. The project is an
import without full analysis, so its cross references were empty for every
import below. The call sites were found instead by a stdlib byte scan of the
exe for indirect calls through each import's slot, kept outside the
repository, and each site's function was taken from the exe's unwind table
(`.pdata`) and decompiled through the MCP. The RVAs below belong to that
build and only help to find the code again; they are a research finding,
never an interface (AGENTS.md § "Never Call an Address You Resolved by
Hand").

- **Q1, banks (`Studio::System::loadBankCustom`).** The exe calls it from
  one place (the function at RVA `0x11CC3C0`). That function builds the
  bank's path as a UTF-16 string, `FMOD/Desktop/` followed by the bank's
  name, and gives it to FMOD as the bank info's user data, with its length
  in bytes. It sets the open, close, read and seek callbacks and no
  asynchronous read callback. The open callback asks the client's own file
  layer for the file's size by that path and hands FMOD a handle that is
  only an entry in a table of the client's (the file, its size and a
  position); it opens no Windows file. The read callback asks the same
  file layer for a byte range at the handle's position. That layer looks
  the path up in the bundle index first; a bank is stored as a plain GGPK
  file under `/FMOD/Desktop/`, not in a bundle (the GGPK walk of
  2026-10-26), so it takes the plain-file route, where the bytes are copied
  out of the file's data inside the client's memory map of `Content.ggpk`
  (Q3). The read callback therefore ends in a memory copy from a mapped
  view, not in `ReadFile`, synchronous or overlapped.
- **Q2, dialogue (`System::createStream`).** The exe calls it from one
  place (the function at RVA `0x11CC100`), an event callback that handles
  the two programmer-sound callback types, create and destroy, going by
  FMOD's documented type values. The event instance's user data carries a
  name. The callback looks that name up in the audio table (`getSoundInfo`),
  takes the sound's mode from the answer, adds the create-stream flag, and
  creates the stream from the name with extended info in which only the
  four file callbacks are set, plus the initial seek position in
  milliseconds when the user data holds a positive start time. The open,
  close and seek callbacks are the bank's own; the read callback is a
  second one that reports end of file on a short read. The length stays
  zero and the client adds neither the open-from-memory nor the
  memory-point flag. A flag in the user data makes it pass no extended
  info at all, which leaves the file to FMOD's own file system. So a
  voiced line is pulled as it plays, through the client's callbacks; it is
  not handed to FMOD whole, in memory. Each of those reads goes through the
  same file layer as a bank's. A file inside a bundle is served by taking
  the 256 KiB block or blocks its range covers from the bundle's bytes in
  the `Content.ggpk` map, decompressing them into a temporary buffer and
  copying the range out. Whether the mode the audio table returns carries
  a memory flag of its own is not established: it is a value the game
  holds at run time.
- **Q3, `CreateFileMappingW` on `Content.ggpk`.** Yes. The object the file
  layer asks for GGPK records opens its file with `CreateFileW` and, when
  the file is not empty, creates one mapping over the whole of it and maps
  views in windows aligned to the system's allocation granularity. The one
  construction followed asks for read and write access, shares read only
  and opens the file if it exists or creates it if not. That this file is
  `Content.ggpk` comes from its context, not from tracing the path
  argument: the global the file layer reads is set by that construction,
  and the client's code that reports and truncates `Content.ggpk` by name
  tears down an object of the same kind first. Every file, a bank or a
  bundle, is then reached through a pointer to its `FILE` record's data in
  that mapping. Without a GGPK object (loose files) each file is mapped
  too: opened read-only with a sequential-scan hint, then mapped whole.
  No `ReadFile` call was on the paths followed here; the exe's nine
  `ReadFile` call sites were not traced.
- **Q4, decompressed bundle blocks.** Not kept on this path: each read
  decompresses the blocks it needs into a temporary buffer and frees it
  after the copy, so a stream's next read of the same block decompresses
  it again. Whether the decompressor keeps a cache of its own was not read
  (not established).

What this predicts for Live 6's file trace (a prediction, not established
until measured): a bank load or a voiced line's playback does not issue a
read call on `Content.ggpk`. It touches pages of the mapping, and a page
reaches the disk only when it is not already in memory, as a paging read
after a hard fault; a page still in the system's cache is a soft fault and
leaves no file I/O. A file trace that sees nothing at the kill is what this
reading predicts, and would not show that nothing played. Reading
`Content.ggpk` while the client runs: the client's handle asks for write
access and shares read only, so Windows lets another process open the file
only for reading and only with a share mode that allows writing; that was
not tried.

### Live 6: three instruments, one kill

Measured 2026-10-26 with Live procedure 6 and one Beira kill, by a level-2
Druid in Clearfell (`G1_2`), the three instruments of
[`outside-instruments.md`](outside-instruments.md) running outside the game
and nothing installed into it. The first attempt was blind at its start
(the instruments' spawn did not run their command) and spent no kill; the
procedure was run again as session 7, after a Restart, and every verdict
below is that session's (capture
`.claude/workorders/quest-tracker-beira-defeat-live-7.md`, its analysis
kept outside the repository). Times are UTC; the log's local time was
UTC+1. Her lines were four: her opening line at 15:09:38.8, "Invader!",
"Be still!" and "Feed!" by 15:09:50. The kill marker M, the person's press,
was at 15:10:05.535, "less than 5 seconds" after her death by their
account, which they confirmed. The boss bar's last frame with her name was
4.0 s before M, and the log's level-up line (16:10:01 local) came at about
the same moment, so her death was close to 15:10:01.5, about 4 s before M.
The reward line came at 15:10:45.655 and Una's "What happened here...?" at
15:11:25.749 in `G1_4`.

| Check | Verdict | Observed |
|---|---|---|
| `control` | pass | one `LOG FILE OPENING` (15:01:40), 672 lines from the lease's pid, `G1_town` at 15:02:03.6 |
| `marker` | pass | 2 presses, the test press at 15:04:05.3, M at 15:10:05.535, 26.69 s after her first line and 40.1 s before the reward line; the person confirmed it was at her death |
| `ggpk-stable` | pass | the GGPK tree identical before and after the session |
| `i1-rehearsal` | pass | both probe reads seen with the probe's pid, the cached one included |
| `i1-rehearsal-mapped` | pass | the probe's touch of a mapped page seen as a paging read 0.001 s later |
| `i2-rehearsal` | pass | the selftest tone 95.9 dB above the silent one, onset +105 ms |
| `i3-rehearsal` | pass | 5 frames, none black; both probe lines OCR'd at 1.00 |
| `i2-town` | pass | 2 of Renly's lines, burst onsets +0.20 s and +0.12 s |
| `i2-isolation` | pass | the test press's beep 8.3 dB above its neighbours in the game-only recording (below the 15 dB that would mean other processes leaked in) |
| `i3-town` | pass | both of Renly's lines OCR'd at 1.00 in 8 frames each; no black frames |
| `i1-control` | pass | a read of R at 4 of her 4 lines; R was `CarrionCrone.bank` and one dialogue bundle, `monsters.D1` (no decoded index) |
| `i1-control-una` | pass | Una's line: a read of `/Bundles2/Streaming/Folders/audio/dialogue/4.0/npc.12.bundle.bin` 0.02 s after it |
| `i1-read-timing` | pass | bank: playback; dialogue: playback; town lines read: 2 of 2 |
| `i1-target` | not-observed | 3 reads of R within [M − 3, M + 2] with none of her lines near, but a base rate of 0.50 over the fight's 2 line-free windows, which is not below 0.5; cache cold (boot after the last game start) |
| `i2-control` | pass | a burst onset at 3 of her 4 lines (0.75), base rate 0.00 over 2 windows |
| `i2-control-una` | pass | Una's line: onset +0.15 s |
| `i2-target` | pass | one onset at M + 1.31 s, base rate 0.00 over 2 windows |
| `i2-listened` | pass | the person heard her voice in the bark clip and a cry in the kill clip |
| `i2-template-control` | not-run | no reference audio in `ref\` (no decoder in the session's folder) |
| `i2-template` | not-run | no reference audio in `ref\` |
| `i3-control` | pass | 4 of her 4 lines OCR'd in the chat band; no black frames |
| `i3-control-una` | pass | Una's line at 1.00 in 8 frames |
| `i3-bar-control` | pass | her name in the boss bar in 12 of 23 top-band frames between her first and last lines (0.52) |
| `i3-text-target` | pass | 5 bottom-band lines new within [M − 3, M + 4], at −2.51, −2.01, −0.50 and twice +3.50 s |
| `i3-bar-target` | pass | her name in 12 of 20 top-band frames in the 10 s before M and in none of 18 frames from M + 1 s to M + 10 s, none black; the last frame with it 4.02 s before M |
| `reward-split` | fail | the reward line 40.1 s after M, not the 55 s the procedure's 60 s wait would give; the person used the item early (no timer), so the fail records a short wait, not a reward granted at the kill |

**The file-read trace (I1).** Its controls passed: the rehearsal saw a
cached read call and a paging read of a mapped page, the cache was cold
(the boot came after the last game start), and each of her lines and Una's
line had a read of the matching audio within 0.5 s before to 1.5 s after
it (Una's 0.02 s after).
Every one of the game's 62,562 reads of `Content.ggpk` in the session was a
paging read, with no read call among them, which is what the static
reading above predicts for a memory-mapped file. Read timing is
`playback` for both parts of R: `CarrionCrone.bank` was not read at the
area's load or at her first line but from her second line on, 136 paging
reads in bursts every 1 to 4 s through the fight, the last
at 15:10:02.87, about 1.3 s after her death, and none after it. The
`monsters.D1` dialogue bundle was read at her first three lines. The
target is `not-observed`, but not for the reason its fixed wording gives:
reads of R were seen inside the kill window (three of the bank, at
15:10:02.87), and the check refused them because the bank is read as often
during the fight as at the kill, so they mark the fight going on rather
than its end. Outside the check, two records were read at her death and at
no other time in the whole session: the dialogue bundle
`/Bundles2/Streaming/Folders/audio/dialogue/4.0/monsters.F4.bundle.bin`
(its blocks 0 and 1, at 15:10:01.95) and `/FMOD/Desktop/BossKill.bank`
(15:10:02.00), both about 0.5 s after the bar's last frame and about 3.5 s
before M, so outside the check's [M − 3, M + 2]. A characters dialogue
bundle (`characters.7E`) was read at 15:10:02.93, 0.1 s before the
subtitle of the player character's own remark appeared. Whether
`monsters.F4` holds `carrioncronedeath.ogg` is not established: no decoded
index was made, since the session's folder held no decoder. That
`BossKill.bank` serves every boss kill is read from its name only. Both
were first reads after a cold boot; a second kill in the same boot may find
the pages in the cache and leave no read (the static reading above), which
this one kill does not test. So the negative does not show that the file
route cannot see her death, and the extra reads do not show that it can
see it on a warm cache.

**The loopback recorder (I2).** Its controls passed: the selftest tone,
the isolation check on the test press, both of Renly's town lines, 3 of
her 4 lines with a base rate of 0.00, and Una's line. The target passed by
its rule, with one burst onset at M + 1.31 s, and the person heard a cry in
the kill clip, lasting by their account to about 2 s before the press and
followed by the level-up sound and the character's remark. The onset the
rule found is about 5 s after the bar's last frame and after the cry the
person describes, so it is more likely a later sound (the dropped items or
the remark) than the cry's start; that the burst rule picks the cry out of
the fight's sound is not established. Both base rates come from only two
line-free windows. The template checks did not run, for want of reference
audio. So the audio route's evidence is the person's ear and a burst near,
not at, the death.

**Screen capture and OCR (I3).** Its controls passed: the rehearsal, the
town lines, all four of her lines and Una's line read from the chat band,
and her name in the boss bar in 12 of 23 frames during the fight, just
above the 50% the control asks for. No frame of 2,110 was black, so a GDI
capture of the borderless window works on this client. Her name read in
12 of the 20 frames in the 10 s before M and in none of the 18 after
M + 1 s; the last frame with it was 4.02 s before M, within about 0.5 s of
her death as the level-up line and the two reads above place it. The text
target passed, but none of its 5 new lines is hers (her cry has no text):
they are the player character's own remark as a subtitle, prefixed with the
character's name, the name of an item she dropped, the skill bar's key
hints and two labels of dropped items. The remark is not in `Client.txt`
(the log holds only the level-up line and a shader-compiler line between her
"Feed!" and the reward line); whether the character makes it at every boss
kill is not established.

**The reward.** It came 40.1 s after M, about 44 s after her death. The
person used the item before the 60 s wait was over, having no timer (the
owner, 2026-10-26), so the wait was shorter than the procedure asked and
the reward followed the use, as Live 4's did.

### Product route

Recommended route: boss bar

Taken from the decision table of this workorder: the boss bar is viable
(`i3-bar-control` and `i3-bar-target` passed) and comes first. The audio
template is viable by the same table too (`i2-control`, `i2-target` and
`i2-listened` passed), with the caveat above that its onset came after the
cry. File reads are not viable on this evidence (`i1-target` was
`not-observed`), which does not show that they cannot be.

- **The boss bar** needs no admin and no game asset, and it covers every
  boss with a bar. A bar also goes away when the player leaves its range
  or dies, so a detector has to pair the bar's going with her lines before
  it and with no `has been slain` line. Her name read in only about half
  the frames during the fight, so the detector needs a run of frames, not
  one. One kill, one character, English client, borderless windowed at
  2560×1440.
  - **A covered bar** (measured in Live 8, on The Bloated Miller alive;
    § "What the screen shows of each source"). This session had no panel
    open during the fight. In Live 8 the bar's name still read with the
    inventory, character panel, Escape menu or map overlay open, and did
    not with the passive tree or the world map open, whose own text takes
    the bar's band. A covered bar that hides the kill
    only costs a tick the reward line gives anyway; a panel that hides
    the bar would read as her death. So the detector should class each
    frame as bar present, bar absent, or bar not visible, and tick only on
    present followed by a run of visible-and-absent frames with no
    not-visible gap between them. The owner's direction (2026-10-26) is to
    use the bar for bosses whose death leaves no log line. Live 8 took
    over the panel measurement the build was to start with, on one boss
    with the player keeping its distance, and the tracker overlay must
    stay off the bar's band. Workorder `quest-tracker-screen-text-build`
    built this three-class rule into the overlay's opt-in *Read the
    screen* setting, where a covered read breaks the absent run
    ([`README.md`](README.md) § "How detection works").
- **The audio template** needs no admin, but a template is an extracted
  asset that cannot ship, so the product would have to rebuild it, boss by
  boss, from the player's own install.
- **File reads** need an admin trace for the overlay's whole lifetime and a
  map rebuilt each patch. The game reads `Content.ggpk` through a memory
  map (all 62,562 of its reads were paging reads), so the trace sees a read
  only when a page comes from disk. A read at a cold-cache kill, like the
  `BossKill.bank` and `monsters.F4` reads above, does not show that a
  shipped detector would see a second kill, or a kill whose pages are still
  cached.

The value is small: the reward line already finishes the quest from
either step, usually within a minute (Live 4: tick at 10:30:13Z, done at
10:30:53Z; this session: about 44 s after her death). The gain is one tick
for each of three bosses (Beira, Blackjaw, Lythara), measured on one kill,
and building it is the owner's call. A fourth route the owner asked about,
reading the game's window through Windows' screen reader (Narrator or UI
Automation), was not one of the three planned instruments and was not
explored; whether the client exposes any text that way is not measured.

## On-screen text and the dialogue setting

The `quest-tracker-screen-text` workorder asks what the screen shows of
three sources an on-screen detector could read: a boss's bar (under each
game panel, and after the player walks away), the character's remark at a
kill, and an NPC's quest dialogue window (Renly's talk after The Bloated
Miller). It also asks whether the client option
`output_all_dialogue_to_chat` decides whether NPC lines reach
`Client.txt`. Live 8, one session on a fresh character, measures both.
This section starts with what was read before that session.

### The dialogue setting (static reading)

Read on 2026-10-26 while planning the workorder, from the same copy of the
client as § "How the client loads its audio (static reading)", through the
ghidra MCP's read tools and a stdlib byte scan of the exe kept outside the
repository; the game was not running and nothing here was measured. The
build's addresses are left out on purpose: they only help to find the code
again in that one build (AGENTS.md § "Never Call an Address You Resolved by
Hand").

- **The config file** (static reading of the owner's
  `poe2_production_Config.ini`, read-only). It is UTF-8 with a byte-order
  mark and LF line endings. `output_all_dialogue_to_chat=true` sits in the
  `[UI]` section and `enable_subtitles=true` in `[GENERAL]`. The panel key
  bindings in `[ACTION_KEYS]` are stored as Windows virtual-key codes; on
  that file they are I for the inventory, C for the character panel, P for
  the passive tree, U for the world map and Tab for the map overlay, and
  Options is on O.
- **The option is looked up each time it is used.** The client carries
  both keys as UTF-16 strings. One small accessor asks the client's
  in-memory options for section `UI`, key `output_all_dialogue_to_chat`,
  every time it is called, and nothing keeps a copy taken at start-up. A
  matching setter has a single caller. The prediction that follows, not
  measured, is that changing the option in the Options panel applies from
  the next line on, with no restart.
- **What it gates.** Four functions call the accessor directly. In two of
  them the client is about to pass a voiced line, a speaker and its text,
  on to the chat, and with the option off it returns without passing it.
  One of those two posts the line as a chat message on a fixed channel,
  and adding a chat message notifies whatever listens to the chat.
- **Not established.** Which part of the client writes NPC lines into
  `Client.txt`, and so whether the log is one of the chat's listeners and
  loses those lines when the option is off, is not established by this
  reading. Live 8 measures it, with the option on, off and on again, on
  Renly's vendor greetings in Clearfell Encampment.
- **The instrument.** The MCP's string search and its reference table came
  back empty for the option's key, but they were just as empty for
  `LOG FILE OPENING`, a string the client certainly prints, so this import's
  tables are blind here and their silence says nothing either way. The
  callers were found instead by scanning the code section for
  RIP-relative address loads of the key and direct relative calls to the
  accessor and setter, with each caller's bounds taken from the unwind
  table (`.pdata`).

### Live 8: on-screen text on a fresh character

Measured 2026-10-26 with the workorder's Live procedure 1 (capture
`.claude/workorders/quest-tracker-screen-text-live-1.md`; the live folder,
its frames and `analysis.json` kept outside the repository), on a fresh
Warrior made for the session, English client, borderless windowed at
2560×1440. Nothing was installed into the game: the screen capture (2 Hz,
the top-centre band and the whole window as the bottom band, `run start
--bottom 0,0,1,1`), the marker and the log reader ran outside it. Times
are UTC; the log's local time was UTC+1. The character entered The
Riverbank (`G1_1`) at 20:06:37.7.

- **The bar runs** were on The Bloated Miller, alive. The first `boss` run
  (from 20:08:15) is ignored by the analysis: its 9 presses do not pair,
  because M opened the in-game shop, the panels came in another order and
  the world map was opened after the walk away. The second run (20:14:24
  to the walk-away press at 20:17:54.2) took the panels in the asked
  order, inventory, character panel, passive tree, world map, Escape menu
  and map overlay, each open for 4.7 to 7.1 s. The character did not die
  and the Miller lived.
- **The remark run** was the Miller's kill: the kill press at
  20:19:45.913, and one press after each of the two remarks the person
  heard (by their account a generic one after a strong foe, then one
  about the Miller). The character went from level 1 to 2 at the kill. No
  Beira repeat was needed.
- **The dialogue run** was Renly's talk in Clearfell Encampment
  (`G1_town`, entered at 20:23:01.9), from the open press at 20:23:26.327
  to the close press at 20:23:59.655. The person chose a reward and
  accepted the next quest, and did not report a topic's text, so
  `dlg-option` did not run.
- **The setting runs** were 3 of Renly's vendor greetings with the option
  on (20:27), the option turned off in Options, where it is labelled
  "Output Dialogue To Chat" in the UI tab (20:28:50 to 20:31), 3 greetings
  with it off (20:31 to 20:32), 2 with it on again (20:34), then an exit,
  the game started again with the file reading `false`, and 2 greetings in
  the relaunched client (20:36). The capture stopped at the first exit (the
  window was gone), so the relaunch has log lines and presses but no
  frames.

| Check | Verdict | Observed |
|---|---|---|
| `control` | pass | two `LOG FILE OPENING`s, the second the relaunch; 1,148 lines from the first client's pid; area entries `G1_1` at 20:06:37.7 and `G1_town` at 20:23:01.9 |
| `marker` | pass | 39 presses, the test press at 20:08:03.4; the person confirmed the game did nothing on it |
| `i3-rehearsal` | pass | 5 frames, none black; both probe lines read at 1.00 |
| `i3-town` | pass | each of Renly's 3 `town-on` greetings read at 1.00 in 8 frames; no black frame |
| `cfg-on-log` | pass | 3 of 3 presses with a Renly line logged 1.2 to 2.3 s before the press |
| `cfg-setting-found` | pass | found, labelled "Output Dialogue To Chat", in the UI tab |
| `cfg-file-written` | pass | the `after-toggle-off` record reads `false`; the client wrote the file at 20:30:55.3, while it ran |
| `cfg-off-shown` | pass | 3 of 3 `town-off` presses with a new Renly-prefixed line on screen, first frames 0.7 to 3.2 s before the press |
| `cfg-off-log` | pass | 3 of 3 shown greetings logged with Renly as speaker, 1.0 to 1.4 s before the press |
| `cfg-on-again-log` | pass | 2 of 2 presses with a Renly line logged about 1 s before the press |
| `cfg-off-relaunch-log` | pass | the relaunched client (its own `LOG FILE OPENING`, 611 lines, `G1_town` at 20:36:11.4) started with the file reading `false` (`after-exit-off`); 2 of 2 presses with a Renly line from it about 1 s before the press |
| `dlg-window` | pass | 16 new lines of 3 or more words in the 33.3 s, none of them speaker-prefixed, and Renly's name at 1.00; union box 0.030,0.311 to 0.975,0.995 of the client rect, which also takes in the lower-left line list and the skill bar's key hints |
| `dlg-option` | not-run (instrument: no `--dialogue-option`) | the topic's text was not reported |
| `dlg-subtitle` | fail | no new Renly-prefixed line in 71 frames from the open to 2 s after the close; 0 candidate reads dropped as still on screen from the 8 frames before the open |
| `dlg-log` | not-observed | no Renly line logged from the open to 2 s after the close, greeting or not, and none of the 16 window lines repeated by a logged line |
| `bar-control` | pass | the Miller's name in 29 of 29 top-band frames before the first panel; the band's median luma 17.1 mean, 21.6 standard deviation |
| `bar-inventory` | pass | 12 of 12 frames; luma 27.3 and 27.4; 15 other lines in the band |
| `bar-character` | pass | 10 of 10 frames; luma 15.6 and 22.5; 7 other lines |
| `bar-passive-tree` | fail | 0 of 7 frames; luma 26.3 and 39.2; 7 other lines, the panel's title |
| `bar-world-map` | fail | 1 of 11 frames; luma 28.5 and 34.6; 12 other lines, the map's heading |
| `bar-escape-menu` | pass | 8 of 8 frames; luma 9.6 and 14.7, the screen darkened; no other line |
| `bar-map-overlay` | pass | 9 of 9 frames; luma 16.9 and 21.1; no other line |
| `bar-away` | pass | the name in none of 10 top-band frames from 1 s to 6 s after the walk-away press |
| `remark-shown` | pass (on a shout and a bare prefix, not the remark; see below) | both presses after the kill had a new line prefixed with the character's name, first frames 5.4 s and 4.8 s before them (see below for which lines) |
| `remark-kill` | pass (on a shout and a bare prefix, not the remark; see below) | a new prefixed line from 0.55 s before the kill press, in 34 frames (see below) |
| `remark-log` | not-observed | neither of the 2 lines the remark checks found was logged |

**Which lines the remark checks found.** The two checks passed by their
rule, but not on the kill remarks. Reading the session's OCR cache after
the analysis, for times and positions only, the lines they credited were
one of the character's combat shouts, on screen from 20:19:40.4 (5.5 s
before the kill press), and a read of the character's name and colon
alone, the rest of its line split off by OCR. The two remarks the person
heard showed in the same place, each prefixed with the character's name:
the generic one from 20:19:46.35 (0.44 s after the kill press) and the
one about the Miller from 20:19:48.86 (2.95 s after it). So the remark is shown at a
kill, and the checks' pass does not show it; the character's combat shouts
carry the same prefix. The Miller's own two combat lines showed in the same
list with his name as prefix, and both are in `Client.txt`. The
character's lines are not: `Client.txt` from 21:19:35 to 21:19:59 local
holds one of the Miller's lines, the level-up line and chat, and nothing
else.

**The bar at the kill.** The Miller's name was last read in the
whole-window band at 20:19:44.85, 1.06 s before the kill press, and the
level-up message was on screen from 20:19:45.36. The top band's frames
around the kill were not read, since no check needs them.

**The dialogue window** (positions read from the OCR cache, as fractions
of the client rect). Its first page was already on screen in the earliest
frame read, 5 s before the open press, so the press came after the window
opened and that page counts as old to `dlg-window`; the later pages
supplied its 16 new lines. The window is drawn in the centre: Renly's name
as a heading at about y 0.27 and again at y 0.46, the text in a block at
x 0.42 to 0.66, y 0.51 to 0.61, about 0.02 of the height per line, and a
"Continue" button below it at y 0.62. The reward choice ("Select One
Reward", at y 0.40) sat above the text; while the inventory was open to
take the reward the text block moved left, to x 0.25 to 0.49. A "QUEST
COMPLETE" banner showed at y 0.78, then the next quest's banner in the same
place, and at the end the topic list ("The Miller", "The Devourer", "Buy or
Sell items", "Goodbye") in two columns at x 0.40 to 0.69, y 0.52 to 0.62.
No line of the window carries a speaker prefix, and the character's own
remark after the talk, which the person also heard,
came as a prefixed line in the lower-left list at 20:23:56.9, as the window
closed.

**The dialogue setting.** Renly's greetings were logged in every state:
with the option on (3 of 3), turned off in the running game (3 of 3), on
again (2 of 2), and in a client started with the file reading `false` (2
of 2), each 1 to 2.3 s before its press. With the option off they also
showed on screen as before, in the same place (the lower-left list, at x
0.03, y 0.72). The client wrote the config file while it ran, at 20:30:55.3
after the toggle off and at 20:34:12.5 after the toggle on (3.3 s before
the next greeting's press), and again at the exit, at 20:35:14.9, with the
same contents as after the toggle off. Whether the toggle applies from the
next line on cannot be told from greetings that are logged in every state.
Which lines the option does change is not established: only vendor
greetings were measured, and the static reading above finds voiced lines
the option keeps from the chat, not which lines they are.

### Dialogue setting route

Dialogue setting: no-effect

Taken from the workorder's route table: `cfg-off-log` and
`cfg-off-relaunch-log` both passed. Renly's vendor greetings reached
`Client.txt` with `output_all_dialogue_to_chat` off, both after the in-game
toggle and in a client started with the file reading `false`. Renly's
greetings are unaffected; the tracker's own signals (boss combat lines,
Una's lines) were not measured with the option off; so whether the
tracker needs the option is not established, and the README names no
prerequisite only because none was shown. This covers vendor greetings,
the only kind of NPC line measured. A quest NPC's talk in a dialogue
window was not logged with the option on either (`dlg-log`, as in Lives 1
and 3), so it tells nothing about the option.

Follow-up: log a boss combat line (the Miller's or Beira's) with the
option off.

### What the screen shows of each source

- **The boss bar** (Live 8 on the Miller alive, Live 6 on Beira's fight).
  The name sits in the top-centre band, at x 0.456 to 0.544, y 0.047 to
  0.060 of the client rect at 2560×1440. With no panel open it read in 29
  of 29 frames on the Miller, while the player kept their distance, and in
  about half the frames during Beira's fight. Under each panel:
  - *present* (the name still reads): the inventory, the character panel,
    the Escape menu (the whole screen darkened, the band's luma mean 9.6)
    and the map overlay;
  - *not visible*: the passive tree, a full-screen panel whose title takes
    the band (0 of 7), and the world map, whose own heading is drawn over
    the band (1 of 11).

  Present, absent and not visible differ in the band itself, in this one
  session: with the bar up its median luma was 17.1 mean and 21.6
  standard deviation; with the bar gone after the walk away about 14.6 and
  7.5 per frame (read from `frames.jsonl` after the analysis), with no
  text; under the two covering panels 26 to 29 and 35 to 39, with the
  panel's own text in the band. The bar went when the player walked away
  while the Miller lived (`bar-away`), so its going is not a kill by
  itself. At the Miller's kill the name's last frame was 1.06 s before the
  kill press; at Beira's it was 4.0 s before a press made about 4 s after
  her death (Live 6).
- **Voiced lines and the remark** (Lives 6 and 8). Every voiced line read
  on screen in Live 8, the Miller's combat lines, Renly's greetings with
  the option on and off, and the character's shouts and remarks, showed as
  one line `<speaker>: <text>` in a list at the lower left: from x 0.03,
  the newest line at about y 0.72, older lines moving up about 0.02 per
  line. The level-up message showed in the same list. Whether the list is
  the chat's recent-message display or the subtitle display is not
  established. The character's lines carry the character's name as their
  prefix and are not in `Client.txt`; the NPCs' and the boss's lines are.
  The kill remarks came 0.4 s and 3.0 s after the kill press (Live 8) and
  about 1.5 s after Beira's death (Live 6). A kill remark is told from a
  combat shout by its text, such as the class's `MillerKillComment` in
  poe2db's table (§ "Character remarks"), not by its prefix or its time.
- **The dialogue window** (Live 8, Renly). It draws in the centre of the
  screen, its text block at x 0.42 to 0.66, y 0.51 to 0.61, shifted left
  while the inventory is open, with Renly's name as a heading above it.
  OCR reads it cleanly: Renly's name at 1.00 and 16 lines of 3 or more
  words, each in 2 or more frames. None of its lines carries a speaker
  prefix, none is repeated in the lower-left list as Renly's line
  (`dlg-subtitle`), and none reaches `Client.txt` (`dlg-log`). A detector
  has to read the window itself; the "QUEST COMPLETE" banner and the next
  quest's banner below it, at y 0.78, are shorter targets in the same
  frames.

Workorder `quest-tracker-screen-text-build` built a reader of these three
sources into the overlay, settled against the kept captures of Lives 6
and 8 by `quest-tracker-replay screen` ([`README.md`](README.md) § "How
detection works").

### Live 9: the screen reader in the overlay

Measured 2026-10-27 with the build workorder's Live procedure 1 (capture
`.claude/workorders/quest-tracker-screen-text-build-live-1.md`; the
session's store and marker file kept outside the repository), on a new
Warrior made for the session, English client, borderless windowed on a
monitor 1440 px high. The build was the release exe of commit `42439c9`,
written at 07:47:29Z (SHA-256 `F3F06F53…D7AE`). It ran as its own process
beside the game, with a store folder of its own; nothing was installed
into the game. Times are UTC. The overlay started at 07:53:26Z, the
character entered The Riverbank at 07:55:58Z, "Read the screen" was turned
on at 07:56:33Z, the character entered Clearfell Encampment at 08:00:28Z
and Clearfell at 08:10:54Z, Beira died at about 08:14:44Z, and the overlay
was quit from its tray at 08:16:50Z.

The cases run were Renly's reward for The Bloated Miller (the dialogue
window), the overlay dragged over the bar's band in edit mode (the
refusal), the passive tree opened during Beira's fight (a panel that hides
the bar) and Beira's kill (the bar). Not run: walking away from a living
boss, a death during a fight, and Blackjaw and Lythara.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | HEAD `42439c9`; the exe written at 07:47:29Z, after the head commit (23:08:50Z the day before) |
| `marker` | pass | the test press at 07:56:18.233Z, in The Riverbank; the person said the game did nothing and a beep played |
| `control` | pass | `step/step-3/0` in Reaching Clearfell's evidence after the town entry; `step/find/0` in Beira's, at 08:12:23Z |
| `screen-on` | pass | `screen: on (OCR en-US)` at 07:56:33Z; the settings file holds `"screen_reading": true` |
| `dialogue-reward` | fail | one `quest complete in Renly's window` line, at 08:02:52.430Z, ticking `reaching-clearfell/step-6`, and `step/step-6/0` in the evidence; but the press came 21.8 s after it (the person pressed 5 to 10 s after the banner showed), outside the window from 5 s before the press to 3 s after it, and the main row still showed "Take Renly's reward" while the quest's detail showed that step done |
| `overlay-covers-band` | pass | `covered: boss bar by the overlay` at 08:06:22Z, then `uncovered: boss bar` at 08:06:36Z, both in edit mode with the overlay at the top centre; the dialogue window and the voiced lines were covered and uncovered with it, and the status text the person read named all three |
| `bar-panel` | pass | the passive tree open from 08:14:14.862Z to 08:14:27.413Z, during the fight; no going of Beira's bar with a last-seen time in that span; the minute to 08:14:34Z counted 22 present, 66 absent and 32 covered |
| `bar-kill` | pass | one `bar of Beira of the Rotten Pack gone` line, last seen 08:14:43.264Z, 1.4 s before the press made as she died, ticking `beira-of-the-rotten-pack/fight`; the person read the row's step as "Use the item it dropped" |
| `stop-clean` | pass | `stop: tailer, worker and screen reader ended, progress saved` at 08:16:50Z |
| `privacy-log` | pass | 39 `screen:` lines, none outside the pinned shapes |
| `remark` | not-run (instrument: no remark text for this class and boss) | no kill remark line; the quest data's `remarks` table has no text for Beira, for any class |
| `screen-busy` | pass | the largest `busy` in a minute of the Renly step: 16576 ms at 60 frames (to 08:02:33Z, Renly's heading read in 0 of 60 reads); in Beira's fight: 8004 ms at 120 frames (to 08:12:34Z) |

**The row after its last step.** Renly's banner moved Reaching Clearfell
from step-3 to step-6, its last step, and the quest stayed in progress
until its done signal, the Clearfell entry at 08:10:54Z. Until then the
main row showed that last step's title, a step already done, because the
row showed the step after the furthest one reached and fell back to the
last step when there was none. The press timing was the person's late
press, not the reader's: the one tick came as the banner showed. Item
`rowfix` changed the row so that a quest with every step reached and not
yet done shows its name alone; Live 10 could not check it (another
character's record); Live 11 confirmed it.

**OCR time.** In town the whole dialogue window was read once a second
while nobody talked: 16576 ms of OCR in a minute in which Renly's heading
matched in none of 60 reads. Item `ocrgate` added the heading gate, which
reads a strip of the window until the NPC's name shows there
([`README.md`](README.md) § "How detection works"). In Beira's fight, with
only the bar's band demanded, the four minute lines counted 5458 to 8004
ms at 79 to 120 frames.

**Covered reads in the fight.** The bar's minute counts do not single out
the passive tree: the three minutes in Clearfell before the fight, with no
panel asked for, counted 27 to 36 covered reads as well. The rule also
counts the game not in front and an ordinary monster's name over the
name's column as covered; which of these those reads were is not
established. Beira's name read again after the tree closed (22 present in
that minute), and its going came only at the kill.

### Live 10: Renly's reward re-checked

Measured 2026-10-27 with Live procedure 2 (capture
`.claude/workorders/quest-tracker-screen-text-build-live-2.md`), on a new
character (class not recorded), with the same setup as Live 9. It ran
because Live 9's `dialogue-reward` failed on the main row and on the press
timing, and to re-measure `screen-busy` after `ocrgate`. The build was the
release exe of commit `d26d132`, written at 10:09:48Z (SHA-256
`1007be22…2312`), which carries `rowfix`, `ocrgate`, `reviewfixes` and
`replaycrop`. The overlay started at 10:11:37Z, the new character entered
The Riverbank at 10:13:54Z and Clearfell Encampment at 10:22:18Z, the
person waited in town without talking from 10:22:37Z to 10:27:00Z, the
banner was ticked at 10:28:01Z, and the overlay was quit at 10:29:17Z.

The game session's first area was an Act 2 town at level 32: an earlier
character had been entered by accident before the new one was made. The
new character's record, opened at 10:14:00Z on its Riverbank entry, then
carried that character's quest state (Earning Passage done, three Act 2
quests available, ten unknown), and the owner chose to carry on.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | HEAD `d26d132`; the exe written at 10:09:48Z, after the head commit (09:48:57Z); the `rowfix`, `ocrgate` and `reviewfixes` commits in the first-parent history |
| `marker` | pass | the test press at 10:14:00.498Z, in The Riverbank; the person said the combination does nothing in the game and only beeps |
| `control` | pass | `step/step-3/0` in Reaching Clearfell's evidence after the town entry; `reading dialogue window for reaching-clearfell/step-6` at 10:22:18Z |
| `dialogue-reward` | fail | the log and evidence parts held: one `quest complete in Renly's window` line, at 10:28:01.185Z, 0.75 s before the press made at the banner, ticking `reaching-clearfell/step-6`, and `step/step-6/0` in the evidence; the row part did not: the person saw no Reaching Clearfell row, the list still showing the earlier character's Act 2 state |
| `stop-clean` | pass | `stop: tailer, worker and screen reader ended, progress saved` at 10:29:17Z |
| `privacy-log` | pass | 27 `screen:` lines, none outside the pinned shapes |
| `screen-busy` | pass | the wait's three minutes (to 10:24:15Z, 10:25:15Z and 10:26:15Z): 60 frames each, `busy` 1956, 1890 and 1958 ms, each gate line 0 full reads and 60 skipped; the minute with Renly's window open (to 10:28:15Z): 10179 ms at 46 frames, 46 full reads |

**The heading strip.** The cropped strip read Renly's name well enough to
open the gate: in the minute before the banner (to 10:27:15Z) his heading
read in 23 of 57 reads, with 27 full reads and 30 skipped, and the banner
was then caught. The minute of the arrival in town (to 10:23:15Z), before
the wait, also counted 22 full reads and 33 skipped; what opened the gate
then is not established. The heading gate took the town minute from
16576 ms (Live 9) to about 1.9 s.

### Live 11: the row on a clean character

Measured 2026-10-27 with Live procedure 3 (capture
`.claude/workorders/quest-tracker-screen-text-build-live-3.md`), on a new
character never played before (class not recorded), the first and only
character entered in that game session, with the same setup. It ran
because Live 10's row reading came from a record carrying another
character's state. The build was the release exe of commit `b140592`,
written at 10:39:31Z (SHA-256 `6fe1d439…13a3`): Live 10's build plus the
fix that keeps a new character from taking over events held before its
Riverbank entry. The overlay started at 10:42:11Z, the character entered
The Riverbank at 10:45:02Z and Clearfell Encampment at 10:49:16Z, the
banner was ticked at 10:50:33.856Z, and the overlay was quit at 10:52:16Z.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | HEAD `b140592`; the exe written at 10:39:31Z, after the head commit (10:36:04Z) |
| `clean-start` | pass | the first area line, at 10:45:02Z, is `area G1_1 (level 1)`; only the startup's `area from log:` line comes before it |
| `control` | pass | `step/step-3/0` in Reaching Clearfell's evidence after the town entry; `screen: on (OCR en-US)` at 10:45:19Z, and `reading dialogue window for reaching-clearfell/step-6` at 10:49:30Z |
| `dialogue-reward` | pass | one `quest complete in Renly's window` line, at 10:50:33.856Z, 0.525 s before the press made at the banner, ticking `reaching-clearfell/step-6`; `step/step-6/0` in the evidence; the person read the main row as its name with no line under it, the quest still in progress |
| `stop-clean` | pass | `stop: tailer, worker and screen reader ended, progress saved` at 10:52:16Z |
| `privacy-log` | pass | 15 `screen:` lines, none outside the pinned shapes |

`screen-busy` was not a check here. For reference, the minute before the
banner (to 10:50:19Z) counted 10530 ms at 61 frames, with 43 full reads
and 7 skipped, and the minute spanning the banner (to 10:51:19Z) 3920 ms
at 15 frames.

### Live 12: the game panels' footprints

Measured 2026-10-27 with the panels workorder's Live procedure 1 (capture
`.claude/workorders/quest-tracker-panels-live-1.md`), the no-kill session
behind *Hide under game panels*' table. No overlay build was involved:
Quest Tracker stayed closed so the frames show the game alone, and the
instruments were `capture.ps1` (whole client rect at 4 frames a second,
2560×1440 borderless, English client) and `marker.ps1` at the branch head,
unchanged. An existing character stood still in a town with a stash and a
merchant, nothing bought, sold, moved or set. The capture ran from
12:50:32Z to 12:56:57Z (1538 frames, none skipped, none black, 88.7% with
the game in front). In round A the person opened and closed, in order, I
(inventory), P (passive tree), M, Esc, O, U, C (character panel), the stash
and a merchant's trade window, pressing the marker once each panel was
fully open and right after it had closed, and hovering one item in the
inventory and the stash; round B did the same from another spot of the
town, where the ground behind the panels differs. 37 presses: the test
press and 18 per round, no slip reported. The owner's names for the three
keys: M opens the microtransactions shop, O the options and U the (world)
map.

| Check | Verdict | Observed |
|---|---|---|
| `capture` | pass | `capture: ready` with client [0,0,2560,1440] and `capture: stopped` after 1538 frames, 0 skipped; whole-client frames at 4.00 a second |
| `marker` | pass | the `# registered Ctrl+Alt+M (MOD_NOREPEAT)` header and the test press at 12:51:39.130Z |
| `control` | pass | the Escape menu darkens the client: round A's window at a mean luma of 14.36 against 24.79 before it, a ratio of 0.579 (below 0.700) |
| `panel-inventory` | pass | windows of 51 (A) and 37 (B) frames |
| `panel-passive-tree` | pass | 24 (A) and 13 (B) frames |
| `panel-key-m` | pass | 17 (A) and 15 (B) frames; the person: M opens the microtransactions shop |
| `panel-escape-menu` | pass | 23 (A) and 14 (B) frames |
| `panel-key-o` | pass | 20 (A) and 14 (B) frames; the person: O opens the options |
| `panel-key-u` | pass | 20 (A) and 15 (B) frames; the person: U opens the map |
| `panel-stash` | pass | 38 (A) and 25 (B) frames |
| `panel-merchant` | pass | 38 (A) and 26 (B) frames |
| `panel-character` | pass | 19 (A) and 16 (B) frames |
| `black` | pass | 0 black frames |

**The Escape menu, measured and left out.** Its entry was measured and
chosen here like the others' (the footprint and probes below), and Live
13 then saw it hide the overlay in the game. During that session the
owner chose, on 2026-10-27, to leave the Escape menu out of the panels
that hide the tracker, so it stays shown while the game's menu is open.
The Escape menu does not hide the overlay. Its numbers stay in the
fixture's `not_shipped` (`apps/quest-tracker/fixtures/panels/shipped_panels.json`),
and its frames among the closed samples; the replay figures below for
the Escape menu were taken while the table still had its entry.

**Footprints.** `quest-tracker-replay panels measure` over the capture
found every panel's changed area to be the whole client, or nearly (the
inventory's union x 0 to 1, y 0 to 0.84; the passive tree's y 0 to 0.98;
the options' x 0 to 0.96, y 0 to 0.89): between a window and its closed
reference the town's background and the HUD change too, and round B's
windows have no reference frames at all, since they follow each other
closer than the 1.5 s after a close and 3 s before an open that the
reference takes. So each footprint the table uses is the panel's own
extent as its frames show it, looked at locally, as fractions of the
client area:

- the inventory: a panel on the right, x 0.65 to 1.0, y 0 to 0.845;
- the passive tree, the shop (M) and the world map (U): the whole client;
- the Escape menu: the whole client dimmed, its menu box in the centre
  (the box's top, where the probes sit, at about x 0.44 to 0.53, y 0.28
  to 0.37);
- the options (O): a panel on the left, x 0 to 0.345, y 0 to 0.8;
- the stash and a merchant's window: the inventory on the right, as
  above, beside a window of their own on the left (within about x 0 to
  0.50);
- the character panel (C): on the left; it is not one of the owner's
  panels and has no entry.

Three stretches had the inventory open before its own press (with the
stash too in the second): 12:50:36.500Z to 12:50:45.000Z, 12:53:17.000Z to
12:53:22.600Z and 12:54:19.000Z to 12:54:20.300Z. They are left out of the
closed frames.

**The table.** Each probe is one 16 px patch of `measure`'s 160 × 90 grid,
chosen among its printed candidates: on the inventory's header plate
(which also finds the stash's and a merchant's windows, so those share
its entry), on the passive tree's title plate (the one place that is the
same for another character), on the shop's left column and top right, on
the top of the Escape menu's box (static art, the same in both
sessions), on the options' header and foot, and on the world map's title
plate and frame. Every entry has 5 to 7 probes and needs 3 to match, and
at least 3 of each lie outside the default overlay's reach (x 0.78 to 1.0,
y 0.30 to 0.97).

**The numbers come from quality-90 JPEG frames**, which `capture.ps1`
writes through GDI+, while the overlay's watcher compares raw GDI copies.
No raw copy of a panel existed to compare with, so the table carries
margins for raw copies instead of a measurement: per channel a tolerance
of the larger of 3 × the patch's spread over the open frames and 6
levels, never more than half its distance to the closed frames (every
patch came out at 6 but the shop's, at up to 16); a largest luma spread
of 2 × the patch's measured spread + 8, at least 16, since JPEG smooths
texture and a raw patch reads rougher; no patch so dark that its colour
less its largest tolerance is under luma 16, so a black copy cannot
match; and probes chosen so that colour alone keeps every entry closed
in this session's closed frames and in Live 8's play. These factors are
a choice, not a measurement. Live 13 then measured the gap they allow
for, on the inventory's six probes: a raw copy with the panel open sat
within 0.8 levels per channel of these JPEG numbers, its luma spreads
0.989 to 1.014 times theirs (§ "Live 13: hiding under game panels").

**The replay over Live 12 and Live 8.** `quest-tracker-replay panels
detect` with the shipped table:

- Over this capture, every window of the owner's panels read open from its
  first frame (half a second after the open press) on, with misses only
  at the end, where the close press came after the panel had closed: for
  example the inventory 43 of 47 frames in round A and 31 of 33 in round B,
  the options 16 of 16 and 10 of 10, a merchant's window 29 of 34 and 17
  of 22. The character panel's windows read nothing open. Outside every
  window, 53 frames read open, all inside the three stretches above,
  where the inventory was open; in 16 of them, with the stash's window
  open, the options' entry read open as well. It did so in every frame of
  both stash windows in which the inventory's entry did (32 and 19), and
  in no merchant frame: the stash's window draws a header where the
  options panel draws its own.
- Over Live 8's kept capture, the session the table was not chosen on
  (another character, The Riverbank, 2 frames a second): the inventory 10
  of 12 frames (its two misses at the start, before the panel was drawn
  about 1.8 s after the press), the passive tree 7 of 7, the Escape menu 7
  of 8, and the two stretches where the Escape menu was open unlabelled in
  the play spans 140 of 140 and 6 of 6. Of the play spans' 464 foreground
  frames outside every window's margins, none read open.

### Live 13: hiding under game panels

Measured 2026-10-27 with the panels workorder's Live procedure 2 (capture
`.claude/workorders/quest-tracker-panels-live-2.md`), on a new character
never played before (class not recorded), the first entered in that game
session, 2560×1440 borderless, English client, with *Read the screen*
off. The build was the release exes of commit `cd20a66` (the overlay
written at 16:37:32Z, SHA-256 `390c8cdf…ca54`; the replay at 16:37:53Z,
`48843f52…feca`), whose table still had the Escape menu's entry. The
overlay started at 16:39:16Z, the character entered The Riverbank at
16:40:23Z, the person pressed the marker as the Miller died at
16:43:28.766Z and entered Clearfell Encampment at 16:43:56Z. The setting
was turned on at 16:46:20Z, the inventory held open under the overlay at
its default place from 16:47:56Z to 16:49:49Z with a raw grab of the
client at 16:48:12Z and another after the close at 16:50:18Z, the panel
cases ran from 16:53:32Z to 16:54:40Z, the overlay moved to the left of
the screen at 16:55:08Z, and it was quit from the tray at 16:55:52Z. The
cases: the setting off (the baseline), the inventory held open (the raw
route's positive control), the inventory, the passive tree, the Escape
menu and the stash opened briefly, and the overlay moved off the
inventory.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | HEAD `cd20a66`; both exes written after the head commit (16:29:46Z) |
| `marker` | pass | the test press at 16:40:34.462Z, in The Riverbank |
| `control` | pass | `step/step-3/0` in Reaching Clearfell's evidence after the town entry; `panels: on` at 16:46:20Z and `panels: overlay at x 0.81 to 0.99, y 0.30 to 0.89` at 16:46:25Z |
| `miller-step` | pass | the person: the row showed the Miller's step during the fight, and moved to the town step after his death, not at the kill; the step ticked at 16:43:43Z, 15 s after the press made as he died, and `step/step-2/0` is in the evidence |
| `off-baseline` | pass | no log line at all from 16:44:47Z to 16:46:07Z, around the press made with the inventory open (16:45:57.178Z); the first `panels:` line at 16:46:20Z; the person: the tracker stayed visible |
| `raw-control` | pass | `panels: inventory open` and the line `visibility: hidden (a game panel is open under the overlay)` at 16:47:56Z, and again at 16:48:01Z after another window had been in front; after the first minute of open reads only (to 16:49:20Z, 120 reads, 120 open): `inventory best read: 6 of 6 probes read, 6 in colour, 6 within spread, 6 match, 3 needed`; the person: the tracker disappeared |
| `raw-vs-jpeg` | pass | both grabs at a client of 2560×1440; the inventory's probes on the open grab against the same probes' 23 open samples in the fixture (quality-90 JPEG frames of Lives 12 and 8), shift per channel (B, G, R) and spread ratio: probe 0 +0.2, −0.2, 0.0 and 1.014; probe 1 0.0, +0.2, −0.3 and 1.010; probe 2 +0.5, −0.3, 0.0 and 0.995; probe 3 0.0, +0.2, −0.1 and 0.999; probe 4 0.0, −0.3, −0.1 and 0.989; probe 5 −0.8, 0.0, +0.4 and 1.001; on the closed grab, with the overlay's place left out, 0 of the inventory's probes match, 3 needed |
| `on-inventory` | pass | `panels: inventory open` and the hide line at 16:53:32Z, the press made once it was open at 16:53:35.0Z; `visibility: shown` at 16:53:41Z, the close press at 16:53:41.9Z; the person: it disappeared and came back |
| `on-passive-tree` | pass | `panels: passive-tree open` and the hide line at 16:54:00Z (press 16:54:01.1Z); shown at 16:54:06Z (close press 16:54:07.0Z); the same words |
| `on-escape-menu` | pass | `panels: escape-menu open` and the hide line at 16:54:16Z (press 16:54:16.8Z); shown at 16:54:21Z (close press 16:54:21.9Z); the same words. The owner then took the Escape menu off the list of panels that hide the overlay, and the table that ships has no entry for it (§ "Live 12: the game panels' footprints") |
| `on-stash` | pass | `panels: inventory open` (the inventory's entry stands for the stash) and the hide line at 16:54:34Z (press 16:54:34.7Z); shown at 16:54:40Z (close press 16:54:40.4Z); the same words |
| `left-no-hide` | pass | `panels: overlay at x 0.00 to 0.18, y 0.24 to 0.83` at 16:55:08Z; no hide line from the move to 16:55:25.7Z, 2 s after the inventory's press (16:55:23.7Z), the next one, at 16:55:46Z, another window in front at the tray quit; the person: it stayed visible |
| `panels-busy` | pass | the two minutes spanning the panel cases: 102 reads and `busy` 29250 ms (to 16:54:20Z, the largest), 109 reads and 26721 ms (to 16:55:20Z) |
| `stop-clean` | pass | `stop: tailer, worker and panel watcher ended, progress saved` at 16:55:52Z, after the part minute's line |
| `panels-log` | pass | 110 `panels:` lines, none outside the pinned shapes |

**The raw route.** The table's numbers came from JPEG frames (Live 12),
and this was the first reading of them on the raw GDI copies the watcher
takes. On the inventory's six probes the gap is under a level per
channel and the spreads are the same within 1.4%, far inside the table's
margins (a tolerance of 6 levels per channel, a spread limit of at least
twice the measured spread): the JPEG frames did not move the colours the
table reads. The passive tree's and the Escape menu's probes matched on
raw copies too (their best-read lines in the minute to 16:54:20Z, 4 and
5 match, 3 needed), but no raw grab of them was taken, so their shifts
are not measured.

**Copy time.** Every minute with 120 reads counted a `busy` of about
34.4 s (to 16:49:20Z with the inventory open, to 16:51:20Z with nothing
open, to 16:52:20Z), about 29 copies and 0.29 s a read; the other
minutes, with fewer reads (an idle stretch, a part minute), counted
16.6 to 32.9 s. 19 to 43% of the copies were black in each minute.
Measured on one machine.

**Other observations.** When another window had been in front with the
inventory open, the overlay showed again at 16:48:00Z and hid at
16:48:01Z, so the brief show on coming back lasted under 2 s by the
log's whole-second times. From 16:52:06Z to 16:52:43Z, before the panel
cases' first press and with no press among them, the log has nine
`inventory open` and `inventory closed` pairs, each with its hide and
show; what was open then is not recorded.

### Live 14: version 0.1.1 in the game

Measured 2026-10-28 with the 0.1.1 workorder's two live procedures
(the workorder's live captures, kept on the owner's machine).
`Client.txt`'s local times were UTC+1, aligned with the
overlay's UTC through the `G1_1` entry line (0 s apart).

**Live procedure 1** ran over the game (client 0.5.5e), on a new Warrior
created for it, with the release exe of commit `820ae997` (written after
the head commit, SHA-256 `A676E0E5…E42B`) and a store of its own whose
`settings.json` was a 0.1.0 file with *Read the screen* on and hiding
under game panels off. The overlay started at 11:43:37Z and logged
`panels: on` despite that file. The character entered The Riverbank at
11:44:48Z, and the overlay took it as a new character and set its screen
demand on the Miller's step (his bar and the voiced lines) at 11:44:54Z;
the first `screen: minute:` line, at 11:45:38Z, counted 174 frames. The
person then turned *Read the screen* off (11:46:49Z), and no `screen:`
line followed for the rest of the session. The Miller's first line came
at 11:50:53Z and his last at 11:51:44Z; the level-up to 2 was logged in
that same second, and the overlay named the character by it and logged
the move from the Miller's step to the next in that second too (0 s
after both, at the log's one-second resolution). Mortimer's "Well done!
Please come inside." came at 11:53:01Z, the encampment loaded at
11:53:04Z, and the tracker's next move there was to the town step, not a
second tick of the Miller's. The resize ran in Clearfell Encampment
(11:53:09Z to 11:54:02Z), the scale from 11:54:47Z to 12:00:47Z, a quit
and restart at 12:00:58Z and 12:01:18Z, and the last quit at 12:03:26Z.
Before the character was in the world, the reader twice logged that the
game window was not 16:9 (700×400, then 2576×1479); it read normally
once the character was in The Riverbank.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | the exe written at 11:42:02Z, after the head commit (11:38:49Z) |
| `control` | pass | `start: quest-tracker 0.1.1` naming the session's store and `tray: icon shown` in the launch second |
| `screen-control` | pass | `screen: minute: 174 frames` at 11:45:38Z, in The Riverbank |
| `reading-off` | pass | `screen: off` at 11:46:49Z and no `screen:` line after it until the end |
| `panels-default-on` | pass | `panels: on` at 11:43:37Z, from the 0.1.0 file with hiding off |
| `miller-demand` | pass | `character: a new character (The Riverbank)` and `screen: reading boss bar and voiced lines for reaching-clearfell/step-2`, both at 11:44:54Z |
| `settings-rows` | pass | the person read the settings top to bottom: neither *Click-through* nor *Hide under game panels* among them |
| `play-shows-quests` | pass | after edit mode with Settings open, and again with a quest's detail open, play mode showed the quest list (the person) |
| `panels-hide` | pass | `panels: inventory open` and the hide line at 11:48:47Z, `inventory closed` and `visibility: shown` at 11:48:49Z; the person: it hid and came back |
| `miller-levelup-tick` | pass | the step's move at 11:51:44Z, 0 s after the level-up to 2, with no `screen:` line |
| `miller-before-mortimer` | pass | 77 s before Mortimer's thanks; the person: "quest status changed on kill" |
| `miller-no-double` | pass | after Mortimer's line the next move was to the town step, at the encampment entry |
| `miller-tick-delay` | pass (research) | 0 s from the Miller's last line and 0 s from the level-up, both at one-second resolution |
| `resize-edges` | pass | the person: the resize arrow at the left edge, the bottom edge and the bottom-left corner, and the window resized; `settings.json`'s `window` then held 818 × 808; the overlay's extent over the game went from x 0.81–0.99, y 0.30–0.68 to x 0.67–0.99, y 0.30–0.86 |
| `scale-content-only` | fail | the window stayed 818 × 808 in `settings.json` and about 0.32 × 0.56 of the game's client through Auto, 1.5 and a lower value, but the person saw the panel's frame inside it change against the scale: "lower scale bigger window, bigger scale smaller window" |
| `play-click-through-edge` | pass | in play mode a click just inside the panel's left edge, where the resize arrow had shown, walked the character there (the person) |
| `size-persisted` | pass | after a quit and restart the extent read x 0.69–1.00, y 0.25–0.81, as before the quit; the person: same place, same size |
| `old-key-dropped` | pass | `settings.json` had no `hide_under_panels` key after the restart |
| `stop-clean` | pass | `quit: from the tray` and `stop: tailer, worker and panel watcher ended, progress saved` at 12:03:26Z |

The person's first answer on the scale (the frame "changes size
slightly") was given with the scale still on Auto; the verdict stands on
the second, with the scale at 1.5 and back. Four `mode play` lines
(11:54:02Z, 11:56:37Z, 11:57:27Z, 12:00:47Z) have no `shortcut:` line
before them: edit mode was left without the hotkey, by a control the
log does not name.

**The scale fix.** Measured afterwards in the built app, on an 818 × 808
window, outside the game (`docs/quest-tracker/design/review-resizable-panel.md`,
F4): the webview zoom lays the page out over the whole window at every
scale, but the panel's 12 px margin was in CSS pixels, which the zoom
draws larger, so the frame was 800 × 790 at 0.75, 794 × 784 at 1,
782 × 772 at 1.5 and 770 × 760 at 2. The `scale-fill` change divides the
margin by the zoom the page measures (the window's outer width over its
viewport's), so the margin stays 12 window pixels and the frame keeps
one size at every scale; only the content zooms.

**Live procedure 2** re-checked only that, with no game, on the release
exe of commit `51fcd0ef` (written after it, SHA-256 `85b640de…e636`) and a
fresh store whose `settings.json` set scale 1 and a 600 × 700 window at
1700, 400. The overlay started at 13:05:10Z; the window's extent, read
from outside with `GetWindowRect` at 96 DPI, was 600 × 700 at 1700, 400.
In edit mode the person resized it, to 662 × 766 at 1638, 400, the same
as `settings.json`'s `window`, and that size was the reference from then
on. The scale was moved to 0.75, 1.5 and 2; the extent was read once,
after the person's answer, not after each pause, and `settings.json` then
held 1.25, which the person confirmed and moved to 2. The overlay was
quit at 13:10:15Z, restarted at 13:10:31Z and quit at 13:11:34Z.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | the exe written at 13:02:27Z, after the `scale-fill` commit (12:50:45Z) |
| `control` | pass | `start: quest-tracker 0.1.1` naming the session's store and `tray: icon shown` in the launch second; extent 600 × 700 at 1700, 400, as `settings.json` |
| `frame-control` | pass | the person: the frame reaches the window's edges on every side, the resize arrow on its left edge; the extent was 662 × 766 after the person's own resize, not the procedure's 600 × 700 |
| `scale-content-only` | pass | the person: "panel doesnt move anymore, its perfect"; the extent and `window` stayed 662 × 766 at 1638, 400; `scale` reached 2 only after a second ask |
| `size-persisted` | pass | after the restart the extent was 662 × 766 at 1638, 400, as before the quit, with `scale` 2 and `window` 662 × 766 in `settings.json`; the person: same place and size, the frame filling it |
| `stop-clean` | pass | `quit: from the tray` and the `stop:` line at 13:11:34Z, no process left |

What the two leave open: the Miller's bar and kill remark did not tick
his step in the overlay, because the level-up ticked it first and
*Read the screen* was off by then; the Mortimer route was not run live;
the scale's frame was judged by the person and the window's extent, not
measured on a screen capture of the fixed build.

### Live 15: a quest-moment remark in the game

Measured 2026-10-28 with the `quest-tracker-remarks` workorder's live
procedure (its capture is kept on the owner's machine), to see whether a
character's remark at a quest moment, not a boss's death, moves a quest
on. `Client.txt`'s local times were UTC+1, paired with the overlay's UTC
through each area's `Generating level` line (0 to 1 s apart).

The release exe of commit `8ebcd887` (0.1.3; written at 19:34:55Z, after
that commit's 19:11:15Z, SHA-256 `253449b3…3fe0`) ran in place with a
new store of its own whose `settings.json` turned *Read the screen* on.
The shipped data had no `remark` signal in the Red Vale (`G1_5`), only
The Rust King's `npc` and `kill_remark` signals there. The overlay
started at 19:41:39Z and logged `start: quest-tracker 0.1.3` with that
store and `screen: on (OCR en-US)` in the same second. The person
created a new **Ranger**, the class of the original report.

- **The Riverbank** (`G1_1`, from 19:42:38Z). The overlay took the
  character as new and demanded the Miller's bar and the voiced lines at
  19:42:44Z; its first `screen: minute:` line, at 19:43:39Z, counted 222
  frames. Each of its three minutes there counted the Miller's kill
  remark in 0 reads (of 111, 120 and 84). His step ticked at 19:45:22Z,
  in the second of the level-up to 2, from the level-up, and the reader
  went idle in that second. The two lines the person recalled hearing
  after his death came after that, when nothing was looking for them.
- **The Grelwood** (`G1_4`, from 19:48:50Z). The area line ticked
  Secrets in the Dark's first step, and in the same second the reader
  logged `screen: reading voiced lines for secrets-in-the-dark/step-2`:
  the demand that was missing in the original report. The person then
  walked to the Tree of Souls without summoning Una, the game twice
  leaving the front and edit mode open for 17 s on the way (the reader
  idle each time). The minutes before the tick counted the tree remark
  (`SinTreeSeenComment`) in 0 of 90, 0 of 67 and 0 of 33 reads. At
  19:52:02Z (19:52:02.079Z) the log had `screen: remark
  SinTreeSeenComment (…): ticked secrets-in-the-dark/step-2` and the
  quest's move from step-1 to step-2, live, and the reader went idle;
  the minute that covered it counted the remark in 1 of 44 reads, 1 new.
  The person: the line was said and the quest row changed. Their
  screenshot showed the line in the voiced-lines list at the lower left,
  prefixed with the character's name, its words those of the Ranger's
  row of that key in the `remarks` table. `Client.txt` from the Grelwood
  entry to the tick held no speech line at all, only window-focus lines.
- **Una** (19:54:13Z). Her first line, "What happened here...?", came
  2 min 11 s after the tick and did not tick the step again: the next
  move, at 19:54:19Z with her "I'll wait here..." line, was step-2 to
  step-3, and the overlay had only one step-2 line.
- **The Red Vale** (`G1_5`, from 20:00:37Z, the person stopping at the
  first obelisk). The area line moved the quest to its next step and the
  reader turned to The Rust King's step; its three minutes there counted
  his kill remark in 0 of 7, 120 and 95 reads, with no fight. With no
  `remark` signal shipped in that area, there was no second remark to
  see tick.
- **The reader's cost.** `busy` in the Grelwood's minutes was 16494,
  13420, 7653 and 7709 ms (120, 119, 120 and 44 frames), the voiced lines
  alone; in The Riverbank, with the Miller's bar besides, 28109, 31111
  and 22397 ms.
- The person quit from the tray at 20:03:34Z, and the `stop:` line
  followed in the same second.

| Check | Verdict | Observed |
|---|---|---|
| `build` | pass | the exe written after the head commit `8ebcd887` |
| `control` | pass | `start: quest-tracker 0.1.3` naming the session's store and `screen: on (OCR en-US)` 1 s after launch |
| `screen-control` | pass | `screen: reading boss bar and voiced lines for reaching-clearfell/step-2` at 19:42:44Z, then `screen: minute: 222 frames` |
| `tree-demand` | pass | `area G1_4`, Secrets in the Dark at step-1 and `screen: reading voiced lines for secrets-in-the-dark/step-2`, all at 19:48:50Z |
| `tree-tick` | pass | `screen: remark SinTreeSeenComment (19:52:02.079Z): ticked secrets-in-the-dark/step-2` and the step-1 to step-2 move at 19:52:02Z |
| `tree-route` | pass | the remark in 0 of 90, 0 of 67 and 0 of 33 reads before the tick, then in 1 of 44, 1 new, in the minute covering it |
| `tree-shown` | pass | the person: the line was said and the row changed; the screenshot shows the line in the voiced-lines list |
| `tree-before-una` | pass | no Una line in `Client.txt` before the tick; her first came at 19:54:13Z |
| `no-double` | pass | Una's first line logged, one step-2 line in the overlay, then step-2 to step-3 at 19:54:19Z |
| `stop-clean` | pass | `quit: from the tray` and the `stop:` line at 20:03:34Z |
| `miller-route` | pass (n = 0, research) | 0 of 111, 120 and 84 reads; the step ticked by the level-up at 19:45:22Z |
| `remark-text` | pass (research) | the screenshot's words equal the Ranger's row; the words the person typed were the two lines after the Miller's death |
| `second-area` | not observed (research) | the Red Vale reached at 20:00:37Z; no `remark` signal ships there, and no `screen: remark` line came |
| `busy-voiced` | recorded (research) | 16494, 13420, 7653 and 7709 ms in the Grelwood |

What it leaves open: one class (the Ranger) and one key were seen; the
other classes' tree remarks, the other 25 keys and every area's reading
of the voiced lines other than the Grelwood's rest on the matcher's tests
and poe2db. No kill remark ticked a step, since the Miller's level-up
came first. That the remark plays at the tree's first sight, rather than
somewhere on the walk to it, was not timed against the person's view.

## Changing the log path mid-session

**The report** (owner, 2026-12-14): with the game and the tracker running,
setting the log path in Settings showed the area but no character, "until
the game restarts", and the fix must give the character and the area at
once from the new log's history without replaying old quest progress into
the wrong character.

**The cause** (static reading of the tracker's own code, then measured by
the `qt-app` shell tests below, red before the fix). A path the tracker
never followed has no saved position, so the tailer starts at the end of
the file. Before its first line the shell read back the lines before that
offset for three things only: the current area, the game's pid, and
whether the last session still waited for an area. Nothing named a
character, so from then on the engine knew only what new lines said: with
no pin, a character becomes active at a level-up of a name not seen
joining or leaving, at a `has received` / `has lost` line, or (a new
character) at a level-1 entry to The Riverbank. Client 1.0 logs no reward
line any more ("Rewards the 1.0 client no longer logs"), so in practice
the panel waited for the next level-up, which at higher levels is a long
time.

**What was refuted.** The request supposed the tracker waits for a login
line. No line marking logging in or character select was observed in
818,412 lines ("Character detection"), so there is no such line known to
wait for or to read back. "Until the game restarts" is not
established: by the code a restart names nobody, because the session
marker clears the active character; the one path where a restart shows a
character is a relog into The Riverbank at area level 1, which starts the
new character once its 5 s relog window closes. Whether that is what the
reporter saw is unknown, and it is not written up as the cause.

**A second defect found on the way.** A path change did not end the
engine's session: the old log's active character, the events it still
held for a character, the names seen joining or leaving and an open
Riverbank relog window all stayed. Measured by
`log_switch_ends_the_old_logs_session`: before the fix, an entry to
Clearfell the old log held went to the first character the new log
levelled up, and unlocked a quest for it.

**The rule chosen** (1.0.3). A path change ends the engine's session
first, so the old log's held events are dropped and counted. Then, when the
tailer starts at the end of a log with no saved position (a path set or
changed, or a first run), the same bytes read back for the area (at most
8 MiB) also give who is playing, by the engine's own character rules
(`qt-engine` `history_from_log`): a session per marker; a name seen joining
or leaving in a session is not the player's there, even for a level-up
written before the join; the newest level-up of a name not so excluded, or
reward line, names the character, with the class and level of its newest
level-up, own when a reward line names it. When the newest session names
nobody an earlier session's character is used (the owner's open question
2 runs on that default; the diagnostic line says when it happens). The
engine makes that character active with no evidence, no signal and no
held event (`Engine::seed_character`), so none of the history's quest
progress is applied, and a pin stays current. A start that resumes from a
saved position (a relaunch of the tracker) reads the character back the
same way, from the lines before that position (Amendment 3, after review):
the store keeps the characters and the pin but not which one was current,
so a relaunch otherwise showed nobody until the next level-up. Persisting
the current name was rejected: it needs a new store field, every existing
store would still show nobody on its first 1.0.3 relaunch, and the store
is saved on a throttle and can lag the saved position, while the lines
before that position are the log's own state there. While an unnamed new
character reopened from its record is open at app start, nothing is read
back, since a read character would hide it. A start from offset 0 reads
every line itself.

In a session that has only entered The Riverbank (newest area `G1_1`, no
level-up or reward line in it), a fresh character no line names yet is
standing there, so the owner decided (2026-12-14) that an earlier
character that has progressed beyond The Riverbank must not be shown in
its place. Progression beyond it is stored evidence of a signal tied to
another area or to none, or a level above the quest data's own Riverbank
`level_up` signal (level 2, Reaching Clearfell; 1 when the data has none).
For the history's character there is a third test (Amendment 3): the
session of the lines read back that holds its newest level-up or reward
line has an area line, and its newest one is not `G1_1`, so the log itself
shows it moved on (a level-2 character that went on to Clearfell, which
the level test cannot tell). A session with no area line in the bytes
read back leaves this test unset, not established. A history's character
that has progressed by any of the three tests is also left out of the
stored characters at The Riverbank's stage, or that branch would seed the
very character the first one skipped: its stored level can lag the level
the lines show (a throttled store save behind the saved position, or a
store from another install's log), and re-testing it at the stored level
alone would let it back in.
Then: the history's character if it has not progressed; else the pin;
else the one stored character still at that stage; else nobody until a
level-up names one (`Engine::seed_choice`).

**Rejected.** Replaying the new log's history through the engine (from its
start or its newest marker): the log cannot say which character a session
belongs to (one switch inside a session was observed), so a replay could
put old progress on the wrong character, and it would push a 125 MB log
through the engine on a Settings change. Using the newest session only:
a player who logged in ten minutes ago and has not levelled would still
see no character, which is the complaint.

**Tests.** `crates/qt-app/tests/shell.rs`, red before the fix:
`log_switch_seeds_character_from_history_target`,
`log_switch_applies_no_history_quest_progress` (its positive control: the
same reward line written after the switch counts),
`log_switch_ends_the_old_logs_session`,
`first_start_at_end_seeds_character_from_history_target`,
`log_switch_in_riverbank_shows_none_for_a_character_progressed_elsewhere_target`,
`log_switch_in_riverbank_seeds_the_one_riverbank_stage_character_target`;
green before and after: the `_baseline` tests and
`log_switch_leaves_a_pinned_character_current`. The relaunch (Amendment
3): `resumed_start_seeds_character_from_history_target` red before its
fix; `resumed_start_without_history_evidence_shows_no_character_baseline`
and `resumed_start_keeps_the_reopened_new_character` green before and
after. The reading and the choice are tested in
`crates/qt-engine/tests/history.rs`, the history's own area progression
by `history_identity_reports_its_session_left_riverbank` and the two
`seed_choice_riverbank_*_left_riverbank` tests (red before their fix).

## Steam installs: where the log is

The owner has only a standalone install, and decided on 2026-12-14 that
Steam installs are supported without being measured. So discovery rests on
three kinds of link, each labelled here: measured, static reading, and
reported, not measured on a Steam install.

**Measured on the owner's machine, 2026-12-14** (Steam installed, with
three other games and no Steam copy of Path of Exile 2), with `reg query`
and a `sed` that replaced every value of the library list, so no value was
copied:

- `HKCU\Software\Valve\Steam` holds `SteamPath`, a `REG_SZ` in lower case
  with forward slashes; `HKLM\SOFTWARE\WOW6432Node\Valve\Steam` holds
  `InstallPath`, a `REG_SZ` with backslashes and the folder's own capitals.
  Both name the same folder, so they must compare equal after normalising
  slashes and case.
- The list of libraries is `<Steam folder>\steamapps\libraryfolders.vdf`
  (a byte-identical copy is under `config\`; only the first is read).
- Its shape: plain ASCII, no byte-order mark, LF endings, tab indentation,
  every token quoted; one root key `libraryfolders` holding a block per
  library, keyed by a number in quotes (`0` there); each with the string
  keys `path`, `label`, `contentid`, `totalsize`,
  `update_clean_bytes_tally` and `time_last_update_verified` and a block
  `apps`. Library `0` is the Steam folder itself. The backslashes in `path`
  are doubled.
- A Steam game lives in `<library>\steamapps\common\<install folder>`, its
  app manifest's `installdir` equal to that folder (read for another
  game), and the first Path of Exile's Steam folder there has
  `logs\Client.txt` (another game too).
- A closed log's modified time equals its last line's second; whether it
  advances while the client holds the log open is not established, so
  discovery compares the timestamp of each log's newest line instead.

**Static reading.** The text format, from Valve's own header,
`https://raw.githubusercontent.com/ValveSoftware/source-sdk-2013/master/src/public/tier1/KeyValues.h`,
fetched 2026-12-14, its comment "About KeyValues Text File Format" (in our
words): the braces and the double quote are the only control characters;
a name or value is quoted or bare, a bare one ending at white space, a
brace or a quote; a brace after a name opens its sub-keys, closed by the
matching brace; white space is space, CR, LF and tab; a quoted token may
hold `\n`, `\t`, `\\` and `\"`. The Valve Developer Community page on
KeyValues answered only a bot check that day, so nothing is taken from it.
Path of Exile 2's Steam app id and name are on its store page
(`https://store.steampowered.com/app/2694490/`, fetched 2026-12-14); a
name is not a folder.

**Reported, not measured on a Steam install** (never measured; the code
fails safe on each, and only ever names a file that exists):

- that every Steam machine has `SteamPath` or `InstallPath` (neither gives
  no Steam candidate, and the diagnostic log says so);
- that a second library is another numbered block of the same shape (the
  reader takes every block under the root that has a `path`, whatever its
  key);
- that the game's install folder under `steamapps\common` is named `Path of
  Exile 2` (from the owner's example of a player's path, a report);
- that the Steam build writes `logs\Client.txt` there, in the standalone
  client's line shape;
- comments (`//`) in the list, which the header's note does not mention and
  the measured file does not have: not supported;
- library paths with non-ASCII characters: the list is read as UTF-8,
  lossily, and their encoding is not established.

**What discovery does with them** (`crates/qt-app/src/discover.rs`, 1.0.3):
the standalone log, then for each Steam folder (each once) its own log and
every library's, each library once, then Steam's default path; of those
that exist, the one whose newest timestamped line is newest, ties and logs
with no timestamp keeping that order. A missing, unreadable or malformed
list is reported and the Steam folder's own log is still tried. The
choice, what else was found, the candidates with no log and what each
Steam read found are one `log: discovery` line in the diagnostic log.
If a Steam player reports a different layout, reading the game's app
manifest (`appmanifest_2694490.acf`'s `installdir`) is the first option
for the follow-up.

## Negative results

Each of these is "not observed" in the log measured on 2026-10-24, not "does
not happen".

- No line names a quest, its start, a step or its completion. Among the
  `INFO` system messages there is no quest template at all.
- No line marks character select; one in-session character switch was seen
  in fourteen months.
- The dialogue window's text was not observed in the log; only short voiced
  lines were (see above).
- On client 1.0.0 (2026-12-13, one character): no `has received` line at
  all, and no `P*_` area entered. See "Reward lines on client 1.0.0".
- No line marks the death of Beira of the Rotten Pack, BlackJaw or
  Ignagduk, the Bog Witch, and Candlemass has no voiced line (2026-12-13,
  1.0 and every earlier run); the 1.0 `npctextaudio.datc64` has no death
  text for the three bosses either (static reading; Beira's key
  `CarrionCroneDeath` has no text).
- The Voice of the Emperor's altar line in the Abandoned Prison was not
  logged on 1.0 (three visits, 2026-12-13).
- No guild chat (`&`) line.
- The client executable's ASCII and UTF-16 strings hold quest-flag script
  names but none of the reward or level-up message templates (static
  reading). The level-up template is in the game's data files (the
  `clientstrings.datc64` row `HUDContactCharacterLevelChanged`, static
  reading 2026-12-13); a reward template was not found in the three tables
  read (not observed).
- The source of the passive points in Kingsmarch, and of the single points
  lines in Infested Barrens, Isle of Kin and Volcanic Warrens, is not
  established.

## Patch sensitivity

- **Everything here is English-client text** (static reading). The parser
  reads the English templates (`has received`, `is now level`, `Generating
  level ... area`); another client language is out of scope and would not
  match.
- **Templates can change with a patch** (not established how often). The
  version jump from 4.5.3 to 0.5.5 on 2026-10-19 was followed only by a
  patch check, so no line from the newest client was measured. After a patch
  the parser fixtures and a run of the replay tool over a fresh log are the
  check: an unknown line is ignored, so a changed template shows up as quests
  that stop advancing, not as a crash.
- **Area codes are internal names** (static reading). They have been stable
  across the 4.3.0 to 4.5.3 range in this log (measured), but a campaign
  rework could renumber them; the quest data keys its signals on codes and
  keeps the display names beside them so a renumbering can be spotted.
- **poe2db changes independently of the game** (not established how often).
  The fetch tool records a source URL and fetch date per quest, so a stale
  entry can be found and refetched after a patch.
- **The quest data mixes two patches** (measured 2026-12-13). poe2db,
  fetched 2026-12-11, describes the 1.0 release. The signals of Acts 1 to
  4 were measured on clients 4.3.0 to 4.5.3 and 0.5.5; those of Acts 5 and
  6, and the gates that stand in for the reward lines, on one 1.0.0 run.
  1.0 showed what a patch does to the older signals: every area code, scene
  name and NPC line the 1.0 run met was unchanged, and one whole template,
  the reward line, stopped being logged. A reward or area a patch moves
  shows up as a quest that stops advancing, to be re-measured with the
  replay tool's `scan` over a fresh log.
- **Class remarks have two sources** (static reading). The eight classes'
  rows follow poe2db's pages; the Duelist's and the Shadow's follow the
  game's text tables of client 1.0.0. After a patch that changes remarks,
  re-extract the tables, run `classlines control` (it must still reproduce
  at least 246 of the page rows) and redraft the two classes' rows.
- **The log file** (measured). It only grows and is shared with the client,
  which keeps writing it; the tracker opens it read-only and never moves,
  truncates or locks it.
