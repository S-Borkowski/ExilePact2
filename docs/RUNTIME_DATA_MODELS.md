# Runtime data models

This file collects what the mods in this repository have learned about Path
of Exile 2 itself: where a piece of game state lives, what shape it has, what
the game writes and when. Each mod's research note argues its findings out;
the facts that every mod can use are copied here, in our own words, each
labelled **measured** (with the date) or **static reading**, and linked back
to the note that holds the evidence. No decompiled or disassembled text
belongs here (AGENTS.md § "Legal").

## Client log (Client.txt)

Source: [`docs/quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md),
which holds the counts, the negative results and the reasoning. Every fact
below was measured on 2026-10-24 from one player's log of 818,412 lines
(2025-08-04 to 2026-10-19, client versions 4.3.0 to 4.5.3), read read-only.

- **Location** (measured 2026-10-24). For the standalone client,
  `C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt`.
  `LatestClient.txt` beside it holds only the latest launch and is rewritten
  on each one. For a Steam install, each part labelled by how it is known:
  - Where Steam is installed: the registry values `SteamPath` under
    `HKCU\Software\Valve\Steam` (lower case, forward slashes) and
    `InstallPath` under `HKLM\SOFTWARE\WOW6432Node\Valve\Steam`
    (backslashes, the folder's own capitals), both `REG_SZ` naming the same
    folder. Measured on a machine with Steam, 2026-12-14. That every Steam
    machine has either is reported, not measured on a Steam install other than that one.
  - Steam's list of libraries: `<Steam folder>\steamapps\libraryfolders.vdf`
    (a byte-identical copy sits under `config\`). Measured on the same
    machine, 2026-12-14: plain ASCII, no byte-order mark, LF line endings,
    tab indentation, every token quoted; one root key `libraryfolders`
    holding one block per library, keyed by a number in quotes, each with
    the string keys `path`, `label`, `contentid`, `totalsize`,
    `update_clean_bytes_tally` and `time_last_update_verified` and a block
    `apps`; library `0` is the Steam folder itself; backslashes in `path`
    are doubled. One library only there.
  - The text format: static reading of Valve's `KeyValues.h` (source SDK
    2013, its "About KeyValues Text File Format" comment, fetched
    2026-12-14): braces and the double quote are the only control
    characters, tokens quoted or bare, white space is space, CR, LF and
    tab, and a quoted token may hold `\n`, `\t`, `\\` and `\"`.
  - A Steam game's folder is `<library>\steamapps\common\<installdir>`,
    `installdir` being the value in its `steamapps\appmanifest_<appid>.acf`:
    measured for another game on the same machine, 2026-12-14. Path of
    Exile 2's own `installdir` (app 2694490) is not measured.
  - A second library as another numbered block of the same shape, the
    game's folder `steamapps\common\Path of Exile 2` under a library, and
    that the Steam build writes `logs\Client.txt` there in the standalone
    client's line shape: reported, not measured on a Steam install (the
    machine read has no Steam copy of the game; the folder name is a
    player's report). The quest tracker relies on them and fails safe
    ([`quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
    § "Steam installs: where the log is").
- **Encoding** (measured 2026-10-24). UTF-8, CRLF line endings. The file only
  grows (125 MB after fourteen months); a reader follows it from the end or a
  remembered offset, read-only, while the client keeps writing it. A closed
  log's modified time equals the second of its last line (measured on the
  owner's machine, 2026-12-14); whether the modified time advances while
  the client holds the log open is not established, so a reader choosing
  the most recently written of several logs compares their last lines'
  timestamps instead
  ([`quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
  § "Steam installs: where the log is").
- **Line shape** (measured 2026-10-24).
  `YYYY/MM/DD HH:MM:SS <ms counter> <hex> [<LEVEL> Client <pid>] <message>`,
  with levels `INFO`, `DEBUG`, `WARN` and `CRIT`. Lines without a timestamp
  are continuations of multi-line warnings and carry nothing to read.
- **The `<ms counter>`** (measured once, 2026-10-26, the research note's
  "Client.txt line format"). It counts the milliseconds
  since the system started: one line's value was 1.3 to 2.3 s below the
  time since the machine's boot computed for that line's second (one
  comparison), far from any since-client-start value; a tool converting it
  to UTC should pair a `GetTickCount64` reading with the UTC clock in the
  same session rather than rely on a boot time.
- **The `<pid>` in the header** (measured 2026-10-25, in Live 2). It is
  the process id of the running game client: the session's `[INFO Client
  <pid>]` lines carried the same number that Windows' task list gave the
  `PathOfExile` process (one session). The session marker line has no
  header and so no pid.
- **Session marker** (measured 2026-10-24).
  `YYYY/MM/DD HH:MM:SS ***** LOG FILE OPENING *****`, once per launch, but a
  launch can write it two or three times within seconds.
- **Client version** (measured 2026-10-24).
  `[HTTP2] User agent: PoE poe2_production/tags/<version> Windows x64`.

Event lines a mod can read, all measured 2026-10-24:

| Event | Message (after the `]` of the prefix) | Notes |
|---|---|---|
| Area entered | `Generating level <level> area "<code>" with seed <n>` (`DEBUG`) | One per instance join, as many as `Connecting to instance server`. Towns and hideouts have seed 1. Campaign codes `G1_*` through `G6_*` — `G5_*` and `G6_*` are the area codes of the acts added in 1.0 (measured 2026-12-13: one character's run on client 1.0.0 entered all 26 of them, each under the scene name the area table gives) — plus `G<n>_town`. |
| Area display name | `[SCENE] Set Source [<name>]` (`INFO`) | The first one 3-16 lines after the area line, after a `[SCENE] Set Source [(null)]`. `(null)`, `(unknown)` and `Act <n>` are not names; strip trailing spaces. |
| NPC or boss voiced line | `<Speaker>: <text>` (`INFO`) | Short voiced lines; the dialogue window's text was not observed. Local chat and client lines such as `Queue file to download: ...` have the same shape: only an allowlist of speakers tells an NPC. |
| Chat | `#`, `$`, `%`, `@` (and `&`, not seen) before the speaker | Other players' messages; a mod drops them. |
| Permanent reward | `: <character> has received <stat>.` | Markup `[Group\|Shown]` or `[Shown]`; show the part after `\|`. Not observed on client 1.0.0 (2026-12-13: one character through Acts 1 to 6, no such line, while the passive points lines still came; the last one in the log is of 2026-10-28, client 0.5.5). Not "removed": one character, one client. |
| Reward swapped | `: <character> has lost <stat>.` | When a swappable boon is changed. |
| Passive points | `: You have received <n> Passive Skill Points.` / `... Weapon Set Passive Skill Points.` | Names no character. |
| Level-up | `: <character> (<class>) is now level <n>` | Party members too. `<class>` is the base class until the character ascends and the ascendancy's name after (measured 2026-12-13: 22 lines as `Duelist`, then 43 as `Master at Arms`, on one character; nine ascendancy names in the log in all). The name can have spaces. |
| Death | `: <character> has been slain.` | Party members too. |
| Party | `: <name> has joined the area.` / `: <name> has left the area.` | Identifies party members, not own characters. |

Not observed in that log (measured 2026-10-24, a negative, not proof of
absence): any line naming a quest, its start, a step or its completion; any
line marking character select; the dialogue window's text.

The Riverbank (`G1_1`) and new characters (measured 2026-10-25, the research
note's "Character detection"): every one of the log's 12 entries to
The Riverbank is generated at area level 1. Level 1 is that area's level,
not a sign of a new character. The 12 entries generate 8 instances, one per
character. Seven are a single entry each. The eighth, on 2026-05-29, was
entered five times in five consecutive sessions, all by the same character:
its first entry is the new character, and entries 2 to 5 are four relogs at
level 1. Eight entries (the seven, and that instance's fifth) are followed
in the same session by the character's first level-up to level 2, 23 to 110
lines later. A relog inside The Riverbank generates `G1_1` again, so an
existing character re-entering `G1_1` was observed, four times. A
`[WARN] Character <name> has unknown build of path: None` line named the
character 1 to 2 s after that instance's entries 1 to 4: its first entry and
3 of the 4 relogs, not the fifth entry. For the 7 other new characters no
line but the character's own chat named it before the level-up. That
`[WARN]` line is **neither a new-character nor a relog signal**: the log's
27 such lines all name that one character, it did not follow the fourth
relog, and it never came for the 7 other new characters (nor, below, for
Live 3's two relogs). Where it comes, it names who entered; its absence says
nothing. A `G1_1` entry alone therefore does not tell a new character from a
relog.

The Riverbank's seed on a relog (measured 2026-10-25, the same log up to
the end of Live 3; the research note's
[§ "Character detection"](quest-tracker/quest-tracker-research.md#character-detection)): its 16
`G1_1` entries generate 10 distinct seeds, one instance per character, each
followed by that character's first level-up. The 6 other entries are
relogs that come back to an earlier entry's instance with the **same
seed**, each straight after a session marker: four in one character's
consecutive sessions at level 1, and Live 3's two, one at level 1 and one
after the level-up to 2, the first relog past level 1 observed. No relog
into a new seed was observed. The `[WARN] ... unknown build of path` line
followed 3 of the 6 relogs (and that one instance's first entry) and
neither of Live 3's. The client line `Requesting to complete all tutorials
due to the client setting` followed 8 of the 10 new instances (0 to 2 s
after the entry in 7 of them) and none of the relogs; it names no
character and follows the client's setting, so it is no character signal.
The `level 1` in the entry line is the area's level in every case,
including Live 3's level-2 relog, and the entry line names no character.

The first level-up and The Bloated Miller (read from the owner's log on
2026-10-28, its lines from 2025-08 to 2026-10; the research note's
[§ "The Bloated Miller: what ticks his step"](quest-tracker/quest-tracker-research.md#the-bloated-miller-what-ticks-his-step)):
every visit to The Riverbank (`G1_1`) that held a level-up held exactly
one, to level 2, of the character its level-up line names, and it came
after the Miller's first voiced line and 0 to 9 s after his last, 17 of
17. In all 17 it came before Mortimer's thanks ("Well done! Please come
inside.") and before the encampment entry. Timed against the kill once,
in Live 8's capture (a key press made as he died), it came at the kill.
A first level-up before his death in The Riverbank was not observed (not
proof that it cannot happen). The quest tracker ticks "Slay the Bloated
Miller" on it since its 0.1.1.

The same, in the game (measured 2026-10-28, Live 14, one new Warrior; the
research note's
[§ "Live 14: version 0.1.1 in the game"](quest-tracker/quest-tracker-research.md#live-14-version-011-in-the-game)):
the character's level-up to 2 was logged in The Riverbank in the same
second as the Miller's last voiced line (0 s after it, at the log's
one-second resolution) and 77 s before Mortimer's thanks (the player had
been asked to stay out of the encampment for a while after the kill); the
encampment loaded 3 s after the thanks. The kill itself was not timed by a press in that session.

A boss's reward (measured 2026-10-25, the research note's "Rewards after a
boss kill"): a quest boss's `has received` reward line never came with the
boss's last voiced line. It came 5 to 465 s later, twice in the next area.
For Beira of the Rotten Pack it came when the player used the item she
dropped (measured, one session: 465 s after her last line, across an area
change), and no line about picking that item up or using it was observed
(one session, not proof that it is never logged).
For other bosses the last voiced line can be a combat bark during the
fight, so a gap of seconds does not show by itself whether the reward
waits on a later action. Beira's first line in each of the 9 sessions
with her lines is "Sleep in ice, wake in snow. Sleep my pretties as you
grow...", and the rest are combat barks. No line marking her defeat was
observed (between her last line and the next area or the reward, only
chat, window-focus and client lines), but that negative is not
controlled: no reading was timed against a known kill, and the owner
reports she was not defeated in the live sessions. Her reward came 7 to
44 s after her last line in 6 sessions and in the Mud Burrow in 2; in
Live 3 none came. Live 4 (measured 2026-10-26, one kill) controls that
negative: against the person's kill time, 11:28:17 local, her last line
was the bark "Swell!" at 11:28:04, and the 30 s after the kill held only a
window focus loss, a kind seen earlier in her fight, while the controls in
the same reading (the area entry, her first line, the next area's entry)
were all present. The reward came at 11:30:53, after the item was used.
Her defeat is therefore not observed in the log, with a control, from one
kill; her death cry has no text (poe2db's `CarrionCroneDeath`, the
research note's "Seeing a voiced line from outside the game").

Town dialogue (measured 2026-10-25, the research note's "Town dialogue"): in
Clearfell Encampment (`G1_town`), all 44 distinct lines logged from Una,
Finn, Renly and Mortimer are vendor, gambling or farewell lines; no quest's
talk was observed among them (the other towns' NPC lines were counted, not
classified). A 3.5-minute visit to Clearfell Encampment in which the player
talked to its NPCs recorded no NPC line at all: a talk in a dialogue window
was not observed to leave anything in the log. Live 3 repeated it: a visit
of about 3 minutes in which the player picked up a quest from Renly held
only chat, client, scene and window-focus lines (two visits, not proof that
a talk is never logged).

Una in the Grelwood and the Grim Tangle (measured 2026-10-25, the
research note's "Per-quest detection"; 7 sessions of the log up to Live 2
hold her Grelwood lines, and Live 3 an eighth with her first line only).
Her voiced lines there came in the same order in each of the 7 sessions. In the
Grelwood (`G1_4`), her first line each time is "What happened here...?",
when she is summoned at the Tree of Souls; in 4 sessions (from December
2025 on) "I'll wait here. The old magicks will protect me." followed it 2
to 8 s later. That wait line came after a talk with her (Live 2, where the
person had talked to her) and did not come after a summon alone (Live 3:
the game closed about 2.5 minutes after her first line with no wait line),
two sessions read against what the person did. "Good.
Now the others!" came in the Grelwood in 6 sessions, each time after that
session's visits to the Red Vale (`G1_5`). In the Grim Tangle (`G1_6`),
"The old magicks still thrive! The way is open. Please, hurry." came in 6
sessions, each time after "Good. Now the others!". Which quest step each
line stands for is the quest tracker's reading of that order (research
note), not part of the measurement.

Character remarks (measured 2026-10-25, the research note's
[§ "Character remarks"](quest-tracker/quest-tracker-research.md#character-remarks)):
poe2db lists each class's voiced remarks in a "Text Audio" table on the class
page, each keyed by the moment that plays it (entering an area, killing a
quest boss). None of the Mercenary's or the Warrior's remark texts was found
in the log, with a speaker or without one, while the same match found 19 of
Una's lines from her poe2db table (positive control). No speaker in the log
is named after a class, and a character's name appears as a speaker only in
typed local chat. When a Mercenary killed The Bloated Miller, a moment
poe2db lists a remark for, the next 60 s held no line but a window-focus
line. In Live 3 the person named four remarks they heard by the minute;
the log for those minutes held, besides chat, only window-focus lines, the
lines of the NPCs nearby (the Wounded Man's three, heard by the person,
are the positive control), a level-up and client lines, and every voiced
speaker in that session was an NPC or a boss. The own character's remarks
were therefore not observed in the log (the whole log and two sessions
with a person listening; not proof that they are never logged).
A remark at a quest moment other than a kill is not observed either
(2026-10-28, the research note's
[§ "Remarks at every quest moment"](quest-tracker/quest-tracker-research.md#remarks-at-every-quest-moment)):
in a Ranger's session that reached the Tree of Souls in the Grelwood
(`G1_4`), where poe2db lists every class's remark on first seeing the tree
(key `SinTreeSeenComment`), the log from the Grelwood entry to the game's
close held only chat, window-focus lines, one shop request and the close.
That session had no control that the remark played, and none that a
voiced line there reaches the log: no voiced NPC line was logged in that
window either, as Una was never summoned; Live 15 later logged Una's line
in the Grelwood, the same-area control. Live 15 (measured
2026-10-28, a new Ranger, the research note's
[§ "Live 15: a quest-moment remark in the game"](quest-tracker/quest-tracker-research.md#live-15-a-quest-moment-remark-in-the-game))
had one: the remark showed on screen at the tree and the person heard it,
and `Client.txt` from the Grelwood entry to it held only window-focus
lines.

NPC lines and the dialogue option (measured 2026-10-26, Live 8, the
research note's
[§ "Live 8: on-screen text on a fresh character"](quest-tracker/quest-tracker-research.md#live-8-on-screen-text-on-a-fresh-character)):
Renly's vendor greetings do not depend on `output_all_dialogue_to_chat`,
as far as measured; boss combat lines and quest NPCs' lines (the quest
tracker's `npc` signals) were not measured with the option off. The
greetings, in Clearfell Encampment, were logged as `Renly: <text>` with the option on (3 of 3), turned off in the running
game (3 of 3), on again (2 of 2), and in a client started with the file
reading `false` (2 of 2), each 1 to 2.3 s before the person's press. Only
vendor greetings were measured. In the same session, with the option on,
Renly's quest talk in a dialogue window after The Bloated Miller left no
line in the log (the third visit to show it, after Lives 1 and 3), the
Miller's combat lines were logged with his name as speaker, and the
character's own shouts and two kill remarks were not logged, while the
level-up line at the kill was.

### Russian log messages

**Measured on 2026-12-26, client 1.0.1.** Russian level, death, passive
point and NPC messages can occur alongside the usual English area
generation records. The area code remains a useful language-independent
key. NPC text may include grammatical markers before the visible words.
See the [Russian client log note](quest-tracker/quest-tracker-research.md#russian-client-log)
for the scope and limits of this observation.

**Quest objectives.** In Act 2, `Abyss_Intro` and `Abyss_Hub` identify
Lightless Passage and The Well of Souls. A single quest title can refer
to different chains across acts. A Russian map entry can omit the target
and numeric supplies visible on the HUD. See the same note for the
measured screen layout and the limits of completion detection.

## Game files (Content.ggpk)

Source: [`docs/quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
§ "Where the client keeps its audio (static reading)" and § "Live 6: three
instruments, one kill". The static readings are of 2026-10-26: a read-only
walk of the GGPK's directory records, headers only, with the game closed.
The last bullet was measured against the running game, from outside it,
in Live 6.

- **Where it is** (static reading, 2026-10-26). For the standalone client,
  `Content.ggpk` sits in the install folder beside `PathOfExile.exe` and
  `logs\`. On the machine read it was 154,759,947,271 bytes, GGPK version
  3, whose names are UTF-16.
- **Bundles** (static reading, 2026-10-26). `/Bundles2` holds 67,533 files
  (131.2 GB), with the bundle index in `_.index.bin` (115,154,591 bytes)
  and two 74-byte files, `_.index.low.bin` and `_.index.high.bin`. A
  bundle is split into 256 KiB blocks, compressed, with a table of the
  blocks' sizes in its header. Which bundle holds a given game file is
  written only in the index; bundle names do not say. Offsets move with
  each patch.
- **Audio** (static reading, 2026-10-26). The FMOD banks are plain GGPK
  files under `/FMOD/Desktop/`, not in bundles: 2,937 of them (15.5 GB),
  among them `CarrionCrone.bank` (15,376,384 bytes, Beira of the Rotten
  Pack's), `Una.bank`, `Master Bank.bank` and `Master Bank.strings.bank`.
  Voiced dialogue is in bundles under
  `/Bundles2/Streaming/Folders/audio/dialogue/`: `4.0/` holds 965 bundles
  named only by category (`npc.*`, `characters.*`, `monsters.*`,
  `mtx.*`), and `npc/` 88 bundles named by speaker.
- **Nothing loose** (static reading, 2026-10-26). The install folder holds
  no loose `Bundles2` folder and no Oodle DLL; `fmod.dll` and
  `fmodstudio.dll` sit beside the exe.
- **How the client reads it** (static reading of the exe, not of the GGPK,
  2026-10-26): on the paths followed, through a memory mapping; see
  § "Audio (FMOD)" below.
- **Read timing** (measured 2026-10-26, Live 6, a Windows file-I/O trace
  of one session from a cold boot, about 10 minutes in town, Clearfell and
  the Grelwood). All 62,562 reads of `Content.ggpk` by the game's process
  were paging reads, with no read call among them, so the game reaches
  the file through its memory map and a page shows in a trace only when it
  comes from disk. Most reads are of 64 KiB (52,196), and they
  map to bundle data (59,951), plain GGPK files such as the FMOD banks
  (3,236) and record headers. Audio is read when it plays, not at an
  area's load: see § "Audio (FMOD)". The GGPK's directory did not change
  over the session.

### Balance data tables (.datc64, static reading 2026-12-11)

Selectively extracted with `zao/ooz` (`bun_extract_file`) and read locally;
the files stay out of version control. `data/balance/*.datc64` are compiled
binary balance tables with UTF-16LE string columns; the `.datcl64` twin holds
localization references, not the strings.

- **Area codes are authoritative here** (`worldareas.datc64`). The campaign
  codes are `G1_*`–`G6_*`: Act 5 is `G5_1`…`G5_16` (with `G5_3_1`/`G5_3_2` and
  `G5_8_1`/`G5_8_2` splits) plus `G5_town` "The Hideaway", and Act 6 is the
  dream sequence `G6_1`…`G6_7` (`G6_6_1`/`G6_6_2`) plus `G6_town` "All That
  Remains". No `G7_*` area exists. These differ from poe2db's numbering, which
  this repo previously shipped; the `quests.json` area table was corrected to
  these codes on 2026-12-11.
- **Quest-event flags** (`questflags.datc64`) name what the game tracks per
  area: `Visited-<code>` for area visits, `<code><event>BossKilled` /
  `<code><event>Complete` for step events (e.g. `G5_4DenOfPleasureBossKilled`,
  `G6_2UniqueGiftTaken`, `G6_6_2_StrongboxesCompleted`), and
  `LeagueSpecificReward<...>G<act>_<n>` per area. These are the semantic
  events, but they are flags — whether each also emits a `Client.txt` line,
  and its exact text, is not established from the data alone.
- **Log format strings**: `Generating level ` (the area-entered prefix) is a
  UTF-16 string in `PathOfExile.exe`; `has received` and `is now level` are
  not in the exe. Corrected 2026-12-13 (static reading, client 1.0.0): the
  level-up template is a table row, `clientstrings.datc64`'s
  `HUDContactCharacterLevelChanged`, `{0} is now level {1}`; which row
  builds its `<name> (<class>)` argument is not established. No string with
  `has received` is in `clientstrings.datc64`, `clientstrings2.datc64` or
  `notifications.datc64` (not observed). That absence is not evidence about
  the reward line: `has been slain` is in none of the three either, and the
  1.0 client logged that line 16 times in the same run, so these tables do
  not hold every log line's template. Where the reward and death templates
  live is not established.
- **Table format** (static reading 2026-12-11). A `*.datc64` table is a u32
  record count, then `count` fixed-width rows, an 8-byte `0xbb` fill, then a
  UTF-16LE string section; there are no in-file column definitions. The row
  width is recovered from the fill (`(fill_start - 4) / count`), string
  columns are u32 offsets relative to the fill start (the first string sits at
  offset 8), and foreign keys are u64 row indexes (the `queststates` ->
  `quest` link is a u32 at byte 0). `tools/quest_tracker/outside/datc64.py`
  reads them (`--schema`, `--find`, `--fk`).
- **Field map** (static reading 2026-12-11). Each field's storage, pinned by
  a first and a second known value: the quest name and its internal key live
  in `quest.datc64` (name at string column byte 12, key at byte 0); step
  title and step text in `queststates.datc64` (byte 61 and byte 44); the
  reward text appears inside the last step's "Quest Complete" summary string
  rather than as its own column; boss names in `npcs.datc64` (byte 8, bosses
  are NPC rows); NPC lines in `npctextaudio.datc64` (byte 16), NPC names
  there as substrings of callout keys and audio file paths; and each
  `questflags.datc64` row is one flag-name string (byte 0).
- **Quest -> state -> flag graph** (static reading 2026-12-11). A
  `queststates.datc64` row points at its quest through the byte-0 u32 row
  index, and a quest's flags are matched to its zones by name (`Visited-<code>`,
  `<code><event>BossKilled`, `<code><event>Complete`), not by row index. The
  Acts 5-6 gates in `quests.json` are read from this graph: `Visited-<code>`
  -> area-entered (unlock and done), `*BossKilled` -> `screen`/`bar_gone`
  plus `kill_remark`, `*Complete` -> `screen`/`quest_complete`. A flag name is
  not proof of a `Client.txt` line, so where none is established the gate
  stays empty and the quest is marked `not-established`.
- **Interludes in 1.0** (static reading 2026-12-13, client 1.0.0).
  `quest.datc64` holds none of Clearing the Way, Howling Winds or the three
  Recruit quests, and `queststates.datc64` none of their step texts
  (positive controls: Saving the Sekhema, "Enter Asala's Dream"). The
  owner's 1.0 run entered no `P*_` area (not observed). See
  [quest-tracker-research.md § "Per-quest detection"](quest-tracker/quest-tracker-research.md#per-quest-detection).
- **Classes and ascendancies** (static reading 2026-12-13, client 1.0.0).
  `characters.datc64` has 12 rows of 672 bytes, one per class, the name at
  string column byte 8: the ten playable classes plus the Marauder and the
  Templar. `ascendancy.datc64` has 37 rows of 165 bytes: a key
  `<Class><n>` at byte 0, the class as a `characters` row index at byte 12
  and the ascendancy's name at byte 44. A name that opens with a square
  bracket is a development marker, not an ascendancy; the others agree name
  for name with poe2db's Ascendancy page (for example `Duelist1` is Master
  at Arms), one row being keyed `Witch3b`.
- **Class remarks: three tables and their join** (static reading
  2026-12-13, client 1.0.0; this corrects the 2026-12-11 entry, which read
  only the NPC tables and placed the remark text in the audio banks).
  `characteraudioevents.datc64` (1,889 rows of 200 bytes) has one row per
  remark moment, its key at byte 0: the names poe2db's class pages print
  (`MillerKillComment`). `charactertextaudio.datc64` (25,770 rows of 40
  bytes) has one row per spoken line: its own key at byte 0, the text at
  byte 8, the sound file at byte 16, for ten classes including the Duelist
  and the Shadow. `charactereventtextaudio.datc64` (13,176 rows of 68
  bytes, no strings) links them: a moment's row index at byte 0, a class's
  at byte 16, a count at byte 32 and at byte 40 an offset, relative to the
  fill, of that many 16-byte entries, each opening with a text row index.
  The join is **proved by a control**, not only read: rebuilt through it,
  262 of the 282 class remarks the quest tracker already shipped from
  poe2db's pages come back with the same class, key and text
  (`tools/quest_tracker/outside/classlines.py control`). The 20 that do
  not, 18 of them the Warrior's, are listed in
  [`quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
  § "Character remarks"; why they differ is not established.
- **What `npctextaudio.datc64` row keys name** (static reading 2026-12-13).
  A row's key (byte 0) names the moment its line is spoken: the end of a
  test (`Hinekora_TawhoaTestEnd`), a boss's death
  (`TheKingInTheMists_Treant_Death...`), an altar choice
  (`IzaroPrisonLifeChoice`), and, where a line has one variant per class,
  the class (`Midwife_Duelist_Player_1`). A key is a name, not a
  measurement: the line keyed `KingInTheMists_PlayerDies` was logged at the
  King's own death each time the log had it, with the character alive
  (measured 2026-12-13, six fights before 1.0 and one on 1.0).

## Audio (FMOD)

Source: [`docs/quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
§ "How the client loads its audio (static reading)", which names the build
read and how the call sites were found, and § "Live 6: three instruments,
one kill". Each bullet below is labelled: the static readings are of the
client's executable (2026-10-26); the Live 6 bullet was measured from
outside the game.

- **Banks reach FMOD through the client's callbacks** (static reading,
  2026-10-26). The client loads banks with
  `Studio::System::loadBankCustom`, the only bank loader it links, from
  one call site, passing the bank's
  path `FMOD/Desktop/<name>` as the bank's user data and its own open,
  close, read and seek callbacks. The read callback copies the bytes out of
  the client's memory map of `Content.ggpk`; it does not end in `ReadFile`.
- **Voiced lines are streamed through the same callbacks** (static reading,
  2026-10-26). The one `System::createStream` call site is the client's
  handler for FMOD's programmer-sound callback: it looks the event's name
  up in the audio table, opens it as a stream with the client's file
  callbacks; the call site sets no open-from-memory flag itself, but the
  mode comes from the audio table's answer (`getSoundInfo`), and whether
  that carries a memory flag is not established, and a flag in the event's
  user data makes the client pass no file callbacks at all, leaving the
  file to FMOD. Where neither applies, FMOD is expected (not established)
  to pull the line's bytes as it plays. A line inside a bundle is served
  by decompressing the 256 KiB
  blocks each read covers.
- **`Content.ggpk` is memory-mapped on the path followed** (static
  reading, 2026-10-26). On the one construction followed, the client opens
  a file (`Content.ggpk` going by its context, the path argument not
  traced), asking for read and write access and sharing read only, creates
  one file mapping over the whole file and maps views of it; on the bank
  and stream paths followed, a file's bytes are read through a pointer to
  its `FILE` record in that mapping. So a file trace is expected (not
  established) to see the game's audio reads only as paging reads of pages
  not already in memory. The exe's `ReadFile` call sites were not traced,
  so a `ReadFile` route to the GGPK is not excluded.
- **Decompressed bundle blocks are not kept** on the read path (static
  reading, 2026-10-26): each read decompresses into a temporary buffer and
  frees it. Whether the decompressor caches blocks itself is not
  established.
- **What the exe imports for audio** (static reading, 2026-10-26, the
  import tables and a string search of `PathOfExile.exe` on disk, names
  only). `fmod.dll` and `fmodstudio.dll` are delay-loaded. Besides
  `loadBankCustom` and `createStream` it links
  `EventDescription::isStream` and `getSoundInfo`; `loadBankMemory`,
  `loadBankFile`, `createSound`, `setFileSystem` and `loadSampleData` are
  neither imported nor present as strings (a name built at run time would
  not show). From kernel32 it imports both `ReadFile` and
  `CreateFileMappingW`/`MapViewOfFile(Ex)`.
- **Beira's death cry** (static reading of poe2db, fetched 2026-10-26).
  Its key is `CarrionCroneDeath`, its text field holds only that key, and
  its audio path ends in
  `monsters/part1/act1/carrioncrone/carrioncronedeath.ogg`. A line with no
  text was not observed in `Client.txt` (§ "Client log (Client.txt)").
- **When the audio is read** (measured 2026-10-26, Live 6, one Beira kill
  after a cold boot, a file-I/O trace of the game's paging reads of
  `Content.ggpk`). `CarrionCrone.bank` was read during play, not at the
  area's load or at her first line: 136 paging reads from her second line
  until about 1 s after her death, in bursts every 1 to 4 s, and none
  after. Her `monsters.D1` dialogue bundle was read at her first three
  lines, an `npc.12` dialogue bundle 0.02 s after Una's line, and a read
  followed both of a town NPC's lines. At her death, and at no other time in
  the session, the client read `BossKill.bank` and the dialogue bundle
  `monsters.F4`, then a `characters.*` bundle 0.1 s before the player
  character's spoken remark showed as a subtitle. Which bundle holds
  `carrioncronedeath.ogg` is not established (no decoded index), and
  whether a second kill in the same boot reads anything from disk is not
  measured: a page still in memory leaves no read. The game's own audio,
  recorded alone by process loopback, held a burst at 3 of her 4 lines
  and at Una's line, and the person heard a cry at her death; whether the
  burst rule found the cry itself is not established (the one onset it
  found was about 5 s after her death).

## Client configuration file

Source: [`docs/quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
§ "The line the log does not carry". A static reading of one player's file
on 2026-10-26; what each option does in the game is read from its name,
not measured, unless a bullet says otherwise.

- **Location** (static reading, 2026-10-26).
  `Documents\My Games\Path of Exile 2\poe2_production_Config.ini` under the
  user's profile; where Windows redirects `Documents` (to OneDrive, on the
  machine read), the file follows it. Plain `key=value` lines.
- **Dialogue and subtitles** (static reading, 2026-10-26).
  `enable_subtitles` and `output_all_dialogue_to_chat` (both `true` on the
  machine read). `output_all_dialogue_to_chat` did not change whether
  Renly's vendor greetings reach `Client.txt` (Live 8, below); whether it
  gates boss or quest NPC lines is not established.
- **Sound** (static reading, 2026-10-26). `mute_in_background` (`true` on
  the machine read; going by the name, the game is silent while it is not
  focused, not measured), `dialogue_sound_volume2` (100) beside the
  master volume (48) and the music and effects volumes (41 each).
- **Window and chat** (static reading, 2026-10-26).
  `borderless_windowed_fullscreen` and `fullscreen` (`true` and `false`,
  at 2560×1440 on the machine read); `renderer_type` (`Vulkan` on the
  machine read); `chat_box_width`, `chat_box_height` (1040 and 640) and
  `show_chat_timestamps` (`true`). The panel key bindings sit in
  `[ACTION_KEYS]` as Windows virtual-key codes; on the file read they are
  I (inventory), C (character panel), P (passive tree), U (world map) and
  Tab (map overlay), with Options on O.
- **How the client reads the dialogue option** (static reading,
  2026-10-26; [§ "The dialogue setting (static reading)"](quest-tracker/quest-tracker-research.md#the-dialogue-setting-static-reading)).
  The file is UTF-8 with a byte-order mark and LF line endings;
  `output_all_dialogue_to_chat` is in `[UI]` and `enable_subtitles` in
  `[GENERAL]`. The client looks the option up in its in-memory options
  every time it is used rather than keeping a start-up copy, so a change
  in Options should apply from the next line (a prediction, not measured).
  With the option off, at least two places that would hand a voiced line
  to the chat skip it; whether the part that writes `Client.txt` is
  downstream of them is not established.
- **What the dialogue option changes** (measured 2026-10-26, Live 8).
  In Options it is labelled "Output Dialogue To Chat", in the UI tab. It
  did not change whether Renly's vendor greetings reach `Client.txt`, nor
  whether they show on screen: with it off they were logged and shown as
  with it on, both after the in-game toggle and in a client started with
  the file reading `false`. So whether the toggle applies from the next
  line on is not shown by greetings. Which lines the option does change is
  not established (only greetings were measured).
- **When the client writes the file** (measured 2026-10-26, Lives 7 and
  8). In Live 8 the running client wrote the file within the stage of each
  change in Options, at once and without an exit (the toggle off, read
  back as `false`; the toggle on, 3.3 s before the next greeting), and
  wrote it again at the exit, with the same contents as after the toggle
  off; no edit by hand was needed. In Live 7 the file read `mute_in_background=false` and a
  different `league_selected` after the game's exit, against the backup
  taken before the session.

## On-screen text (boss bar and subtitles)

Source: [`docs/quest-tracker/quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
§ "Live 6: three instruments, one kill" and § "Live 8: on-screen text on a
fresh character". Screen captures at 2 Hz of the borderless window
(2560×1440, English client), OCR'd offline with Windows' own OCR; the
game's process was not touched. Positions are fractions of the client
rect.

- **The boss bar names the boss, and the name goes at the kill**
  (measured 2026-10-26, Live 6, one Beira kill). In the top-centre band,
  "Beira of the Rotten Pack" OCR'd in 12 of 23 frames during her fight
  and in 12 of the 20 frames in the 10 s before the kill marker, and in
  none of the 18 frames from 1 s to 10 s after it. The last frame with it
  was within about 0.5 s of her death as the level-up line and the file
  reads place it. Only about half the frames read the name while the bar
  is up.
- **Subtitles OCR** (measured 2026-10-26, Live 6). Her four lines, two
  town NPC lines and Una's line read at a score of at least 0.8 in the
  chat band within 4 s of their log lines. None of 2,110 GDI captures of
  the borderless window was black (the config file named
  `renderer_type=Vulkan`, last written before the session; other
  renderers not tested).
- **The character's own remark at a boss kill is shown but not logged**
  (measured 2026-10-26, one kill). About 1.5 s after Beira's death the
  player character's spoken remark appeared as a subtitle, prefixed with
  the character's name, and `Client.txt` has no line for it. Whether it
  follows every boss kill is not established.
- **The boss bar under each panel** (measured 2026-10-26, Live 8, The
  Bloated Miller alive, the player keeping its distance). The name sits
  at x 0.456 to 0.544, y 0.047 to 0.060, and read in 29 of 29 frames with
  no panel open. It still read with the inventory, the character panel,
  the Escape menu (the screen darkened) or the map overlay open. It did
  not with the passive tree open (a full-screen panel whose title takes
  the band, 0 of 7 frames) or the world map (its heading drawn over the
  band, 1 of 11). In that session the band with the bar up had a median
  luma of about 17 mean and 22 standard deviation, the band with the bar
  gone about 15 and 8 with no text, and the band under those two panels
  26 to 29 and 35 to 39 with the panel's text. After the player walked
  away, the boss alive, the name was in no frame from 1 s to 6 s after
  the press that marked it, so the bar's going is not a kill by itself.
- **Voiced lines show in one list at the lower left** (measured
  2026-10-26, Live 8). The boss's combat lines, an NPC's vendor
  greetings, the character's shouts and kill remarks and the level-up
  message each showed as one line, `<speaker>: <text>` for the voiced
  ones, from x 0.03, the newest at about y 0.72, older lines moving up
  about 0.02 per line. Greetings showed there the same with
  `output_all_dialogue_to_chat` off. Whether the list is the chat's
  recent-message display or the subtitle display is not established. The
  character's combat shouts carry the same name prefix as its kill
  remarks, so only the text tells a kill remark; at the Miller's kill the
  two remarks the person heard came 0.4 s and 3.0 s after their press.
- **A quest-moment remark shows in the same list** (measured 2026-10-28,
  Live 15, one new Ranger, the quest tracker's reader copying the
  voiced-lines region from the running window;
  [`quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
  § "Live 15: a quest-moment remark in the game"). The character's
  remark on reaching the Tree of Souls in the Grelwood (`G1_4`, poe2db
  key `SinTreeSeenComment`), not a kill remark, showed in the lower-left
  voiced-lines list as `<character name>: <text>`, the character's name
  as its prefix, the text word for word poe2db's Ranger line for that key
  (a screenshot by the person). The reader matched it at the first of
  its reads that showed it, before Una was summoned there, and stopped
  reading at the tick, so how many reads would have caught it is not
  measured. Other classes' lines and
  other quest moments are not measured.
- **A quest dialogue window** (measured 2026-10-26, Live 8, Renly's talk
  after The Bloated Miller). Drawn in the centre: the NPC's name as a
  heading, the text at x 0.42 to 0.66, y 0.51 to 0.61 (moved left while
  the inventory is open, to take a reward), a reward choice above it, a
  "QUEST COMPLETE" banner and then the next quest's banner at y 0.78, and
  the topic list at the end. OCR read the name at 1.00 and 16 lines of 3 or
  more words. Its lines carry no speaker prefix, are not repeated in the
  lower-left list as the NPC's lines, and are not in `Client.txt`.
- **The client's own quest panel** (read 2026-10-26 from Live 8's OCR
  cache after the session, not a check). The panel the `quest_tracking`
  option in `[UI]` shows sits at the right, at x 0.82 to 0.98, y 0.28 to
  0.35. It names the tracked quest ("Reaching Clearfell", later
  "Treacherous Ground") and its current objectives ("Kill the Bloated
  Miller and end his rage"; then "Search Clearfell for the entrance to the
  Mud Burrow" and "Slay the Devourer in its lair"). No tool reads it.
- **What else the bar's band shows** (read 2026-10-26 from Live 8's and
  Live 6's OCR cache and frame index after the sessions, not a check).
  With the inventory open, the boss's name read at x 0.28 instead of
  0.456, so it moves with that panel. The passive tree's title ("PASSIVE
  SKILLS", x 0.46 to 0.54, y 0.02 to 0.04) and the world map's headings
  ("WORLD" at y 0.02 to 0.04, "ACT 1" at x 0.49 to 0.51, y 0.06 to 0.07)
  sit over the name's column. The scene draws text in the band too: after
  Beira's death a "CHECKPOINT" label read at x 0.30 to 0.35, its height
  moving with the camera, so other text in the band does not by itself
  mean a panel; after the walk away from the Miller the band held no OCR
  line. The band's luma does not separate the bar from its absence: its
  spread was 11 to 16 after Beira's death, and 10 to 11 after the Miller's
  kill, rising to 26 within 10 s with no bar, so the spread of about 8
  recorded above for the bar gone was one spot. The overlay's reader classes the band by OCR text and
  position, never luma ([`quest-tracker/README.md`](quest-tracker/README.md)
  § "How detection works").
- **Beira's bar under the passive tree and at her kill, read live**
  (measured 2026-10-27, Live 9, one fight; the overlay's own reader
  copying the band about twice a second from the running window,
  [`quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
  § "Live 9: the screen reader in the overlay"). With the passive tree
  open for about 12.5 s during her fight, her bar was never read as gone,
  and her name read again once the tree closed, as the Miller's did under
  the same panel in Live 8. Her name's last read was 1.4 s before a press
  made as she died.
- **The QUEST COMPLETE banner in Renly's window, read live** (measured
  2026-10-27, Lives 9 to 11, one talk each, same source). After the reward
  was taken the banner was read once per session in the dialogue window's
  region, 0.75 s and 0.5 s before a press made as it showed (Lives 10 and
  11). A strip of the window's top, x 0.22 to 0.70, y 0.24 to 0.31, read
  Renly's name as its heading before the banner (Live 10).
- **Where the game's panels draw** (measured 2026-10-27, Live 12, a no-kill
  session in a town, each panel opened twice over two backgrounds, whole
  client frames at 4 Hz, 2560×1440;
  [`quest-tracker-research.md`](quest-tracker/quest-tracker-research.md)
  § "Live 12: the game panels' footprints"). As fractions of the client
  area, each panel's own extent as its frames show it: the inventory (I)
  a panel on the right, x 0.65 to 1.0, y 0 to 0.845; the passive tree (P),
  the microtransactions shop (M) and the world map (U) the whole client;
  the Escape menu dims the whole client (its mean luma 0.58 of the frames
  before it), its menu box in the centre, the box's top at about x 0.44
  to 0.53, y 0.28 to 0.37; the options (O) a panel on the left, x 0 to
  0.345, y 0 to 0.8; the stash and a merchant's trade window open the
  inventory on the right, as above, beside a window of their own on the
  left (within about x 0 to 0.50), the stash's drawing a header where
  the options panel draws its own; the character panel (C) sits on the
  left. A frame-difference footprint does not give these: the town's
  background and the HUD change while a panel is open, so every panel's
  changed area was the whole client or nearly. The inventory's header
  plate, the passive tree's title plate and the top of the Escape menu's
  box kept their colours in Live 8, another character's session in The
  Riverbank. All of it read from quality-90 JPEG frames. A raw GDI copy
  of the client matched them (measured 2026-10-27, Live 13, 2560×1440,
  the inventory open, another new character in Clearfell Encampment): on
  each of the inventory header plate's six 16 px patches the mean per
  channel sat within 0.8 levels of the same patch's mean over 23 open
  quality-90 JPEG frames, and its luma spread at 0.989 to 1.014 times
  theirs; with the inventory closed, none of the six held its open
  colour. Read on raw copies by the overlay's watcher, the passive tree's
  title plate and the top of the Escape menu's box also kept their
  colours in Live 13; their raw copies were not compared patch by patch.

## Item search box (stash and vendor)

Source: [`docs/waystone-roller/waystone-roller-research.md`](waystone-roller/waystone-roller-research.md)
§ "Search syntax" and § "poe2db Waystones page". The search box of the
stash and of a vendor highlights the items whose text matches what is typed.
Each fact is labelled with its source: measured in the waystone roller's
Live procedure 1 on 2026-10-28 (eight waystones in a stash tab: Normal,
Magic, Rare and corrupted Rare at a low tier and at tier 15), (P) the
public tool poe2.re's practice (its shipped JavaScript, read 2026-10-28),
or (O) the owner.

- **The box takes at most 250 characters**: a 250-character paste is
  accepted whole, a 251-character paste is refused whole (the box stays
  empty), not truncated (measured 2026-10-28; O, P).
- **Matching ignores case** (measured 2026-10-28; P).
- **A space separates terms, and an item must match every term**
  (measured 2026-10-28; P).
- **`"..."` makes one term of text that holds spaces** (measured
  2026-10-28; P).
- **`|` inside a term means or, and a leading `!` negates the term**:
  `"!a|b"` hides the items that match a or b (measured 2026-10-28; P).
- **A term is a regular expression**: character classes `[..]` and escapes
  such as `\)` work (measured 2026-10-28: `"r 2\)"` and `"y: [nr]"`; P).
- **The box searches the advanced item text, roll ranges included**: a
  mod's number shows with its range, as in `+14(11-15)%`, and `"15\)"` lit a
  tier-2 waystone through it (measured 2026-10-28). A term meant for the
  name line's `(Tier 15)` therefore needs the letters before the number
  (`"r 15\)"`).
- **The item text has a rarity line `Rarity: Magic`** (and Normal, Rare),
  so `"y: m"` finds magic items (measured 2026-10-28; P).
- **A corrupted item's text carries `Corrupted`**, so `corr` and `!corr`
  split corrupted from uncorrupted items (measured 2026-10-28; P).
- **A waystone's name line carries `(Tier N)`**: `"r 2\)"` lit exactly the
  tier-2 waystones (measured 2026-10-28; poe2db's base type `Waystone
  (Tier 15)`).
- **A waystone's item text** (measured 2026-10-28, copied in the advanced
  form): `Item Class: Waystones`, the rarity line, a rare's random name, the
  name line (a magic waystone's affix names around `Waystone (Tier N)`),
  summary lines (`Revives Available`, `Item Rarity`, `Pack Size`, `Monster
  Rarity`, `Monster Effectiveness`, `Waystone Drop Chance`, each ending in
  `(augmented)` when a mod raised it), `Item Level`, a header
  `{ Prefix Modifier "<affix name>" (Tier: N) }` (or `Suffix`) above each
  mod's lines, each number followed by its roll range, a mod line that
  cannot roll ending in `— Unscalable Value`, the Map Device description
  and, last, `Corrupted`.
- **A waystone mod's reward lines** ("15% more Waystones found in Area")
  were not observed in the item text of the measured waystones (measured
  2026-10-28): none of the copied advanced texts of the magic and rare
  waystones held a reward line, although poe2db lists reward lines on every
  regular mod they carried, and the search `"waystones found"` matched none
  of them. Other waystones, and other text forms, were not checked.
- **`Ctrl+Alt+W`, registered by another program through `RegisterHotKey`,
  reaches that program while the game is in front** (measured 2026-10-28,
  waystone roller Live 2, which registers it with
  `tauri_plugin_global_shortcut`; research note § "The built app in the
  game (Live 2)"). Not measured: other key combinations, other ways of
  catching keys (a low-level keyboard hook), and whether the game also sees
  the keystroke.
- **The game's window is titled `Path of Exile 2`**, process name
  `PathOfExile` (measured 2026-10-28, waystone roller Live 3, read from
  outside with `Get-Process`; research note § "The auto-paste in the game
  (Live 3)").
- **The focused search box takes injected `Ctrl+A` then `Ctrl+V` and
  replaces its text**: with `xyz` typed in the stash search box, keys sent
  through the Windows input queue (`Ctrl` down, `A`, `Ctrl` up, then the
  same with `V`) after another program put `corr` on the clipboard left the
  box holding exactly `corr`, and a second time still `corr` once
  (measured 2026-10-28, waystone roller Live 3). So the box treats
  `Ctrl+A` as select-all and `Ctrl+V` as a paste over the selection.
- **With no text field focused, a shortcut press that sent Ctrl+A then
  Ctrl+V was followed by game key bindings firing (not separated: Ctrl+A,
  Ctrl+V or the Ctrl+Alt+W press itself); with the chat open, the injected
  Ctrl+V pasted into the chat's input line** (measured 2026-10-28,
  waystone roller Live 3, the owner's report: "buttons were pressed", and
  the text was pasted into open chat). Which binding
  fired, and for which of `Ctrl+A`, `Ctrl+V` or the `Ctrl+Alt+W` press
  itself, was not separated.
- Not established: whether lookahead (`(?=`, `(?!`) works
  (`"way(?=stone)"` lit every waystone: accepted or ignored); any way to
  count modifiers. Plain `Ctrl+C` copies the same advanced text as
  `Ctrl+Alt+C` (measured 2026-10-28 on one rare gloves; § "Item text
  (Ctrl+Alt+C and Ctrl+C)" below).

## Item text (Ctrl+Alt+C and Ctrl+C)

Source: the owner's six in-game copies of equipment, 2026-10-28, kept byte
for byte in
[`apps/crafting-helper/crates/ch-item/fixtures/real/`](../apps/crafting-helper/crates/ch-item/fixtures/real/README.md)
(a rare gloves copied with `Ctrl+Alt+C` and again with `Ctrl+C`; a normal
ring, a magic boots, a rare crossbow and a corrupted rare jewel, each in the
advanced form, copy key not stated). The crafting helper's item text parser,
`ch-item`, reads this layout; its tests assert each file. Everything below
is measured from those texts (owner's copies, 2026-10-28) unless it says
otherwise, and adds to the waystone text layout in § "Item search box
(stash and vendor)" above.

- **Plain `Ctrl+C` gives the advanced form**: the gloves copied with
  `Ctrl+C` and with `Ctrl+Alt+C` gave identical text, headers and roll
  ranges included (one item; the owner confirmed which key each copy used).
- **Class strings**: `Item Class: Gloves`, `Boots`, `Rings`, `Crossbows`,
  `Jewels` (the plural class name, as `Waystones`).
- **The item classes of 1.0** (documented: GGG's 1.0.0 patch notes,
  https://pathofexile2.com/community/post/683, posted 2026-12-08, read
  2026-12-17; not measured). The Shields class is gone: it was split into
  Tower Shields, Crest Shields and Targes, existing items moved, and all
  three still count as shields, as Bucklers do. One Hand Swords, Two Hand
  Swords, Daggers and Traps are new; Traps count as martial weapons
  (https://pathofexile2.com/community/post/12865, posted and read
  2026-12-17). What the game prints after `Item Class:` is measured for one of
  these seven, `Two Hand Swords` (the owner's sword, 2026-12-22, below); for
  the other six, and for the word on the tooltips of all seven, it is not
  established. The crafting helper expects poe2db's plural names in the copy
  (`Tower Shields`, `One Hand Swords`, `Traps`) and one item of them on the
  tooltip (`Tower Shield`).
- **Requirements are one line**: `Requires: Level 80, 101 Int`,
  `Requires: Level 79, 89 Str, 89 (unmet) Dex`, or `Requires: Level 20`
  alone, in their own section. An attribute the copying character does not
  meet carries `(unmet)` between its number and its name. A jewel's text
  has no requirements line.
- **Sockets**: `Sockets: S ` (with a trailing space) for one socket holding
  a rune, in its own section.
- **Properties**: armour pieces show their defence (`Energy Shield: 276
  (augmented)`, `Evasion Rating: 362 (augmented)`); a weapon shows
  `Physical Damage: 77-304 (augmented)`, an elemental damage line ending in
  its type, `Fire Damage: 59-104 (fire)`, `Critical Hit Chance: 8.33%
  (augmented)`, `Attacks per Second: 1.65` and, on a crossbow, `Reload Time:
  0.75`. `Quality: +20% (augmented)` is a property line too.
- **A rune's line, an implicit and a corruption's enhancement each have
  their own section**, after `Item Level` and before the explicit
  modifiers, which share one section. No text showed two of the three, so
  their order among themselves is not established. A rune's line ends
  `(rune)` and has no header.
- **`{ Implicit Modifier }`** heads an implicit, with family tags
  (`{ Implicit Modifier — Chaos, Resistance }`) or without; it has no affix
  name and no tier, and the line under it carries no `(implicit)` marker.
- **`{ Corruption Enhancement — Elemental, Cold, Resistance }`** heads a
  modifier on a corrupted jewel: a header without the word `Modifier`, in
  its own section, with a roll range on its line (`+10(5-10)%`).
- **Explicit headers carry family tags after an em dash**:
  `{ Prefix Modifier "Tyrannical" (Tier: 2) — Damage, Physical, Attack }`;
  a header may carry none (`{ Prefix Modifier "Hummingbird's" (Tier: 1) }`).
- **A revealed desecrated modifier** has the word `Desecrated` before
  `Prefix` or `Suffix` in its header (`{ Desecrated Suffix Modifier "of
  Exile" (Tier: 2) — Chaos, Resistance }`), and no marker on its line.
- **A modifier with two lines** sits under one header (`Hummingbird's`:
  evasion and stun threshold); **a line with two values** carries a range
  after each (`Adds 59(56-70) to 104(84-107) Fire Damage`); **a decimal
  value** has a decimal range (`+3.33(3.11-3.8)%`).
- **A jewel's text** ends with its description line, a separator and
  `Corrupted` when corrupted.
- **The header's `Tier:` equals poe2db's tier order** (measured, four
  items: the boots, crossbow, gloves and jewel above; the ring carries only
  an implicit, which is not joined). Numbering a modifier's tiers on the
  item's base variant from the highest item level down (tier 1 the best),
  as the crafting helper's data does, gave the same number as the header on
  all 18 explicit modifiers the four items carry, on poe2db's pages of
  2026-10-28; test
  `real_fixture_tiers_equal_game_tiers` in
  `apps/crafting-helper/crates/ch-data/tests/data.rs`. On poe2db's 1.0 pages
  (2026-12-17) 16 of the 18 still join, at the same tiers; the other two are
  lines 1.0 reworded or removed, and how 1.0 shows them on an item made
  before it is not established. Rings, the other
  classes and the other modifiers have not been compared.
- **A revealed desecrated modifier can be a normal-pool modifier**
  (measured, five items, two carrying one): the crossbow's `Incinerating`
  (Tier 4) and the gloves' `of Exile` (Tier 2) join to modifiers in poe2db's
  normal section, not its desecrated one, at those tiers; test
  `desecrated_mods_join_to_normal_section` in the same file. So a reveal
  may yield a normal-pool modifier; how many options a reveal offers is not
  established.
- **A Bloodmark not yet forged** (measured, one item: the owner's Magic Jade
  Amulet of item level 79, 2026-12-22,
  `fixtures/real/amulets-magic-bloodmark-advanced.txt`; copy key not
  stated) is a suffix header with an empty name, `{ Suffix Modifier ""
  (Tier: 1) }`, no family tags, over one line that names the vial and has no
  value: `Bloodmarked by Rithva — Unscalable Value`. The amulet's name line
  (`Jade Amulet`) carries no affix name for it. So a Bloodmark needs no Rare
  item. Only Rithva's vial has been copied; that Komaki's, Eldra's and
  Sevira's copy in the same form, each with its own name, is not measured.
  A Forgemark or Bloodmark placed on a desecrated or a crafted modifier
  replaces it whole and keeps nothing of what it was, so its header has
  neither the word `Desecrated` nor `Crafted` (the owner's account from play,
  2026-12-22; no copy of such an item is kept).
- **A Forgemark not yet forged** is the same header, on a prefix or on a
  suffix, over one line that names its grade, not its currency (measured, one
  item: the owner's Magic two hand sword of item level 24, 2026-12-22, copy
  key not stated). An Upgrading Forgemark is `{ Suffix Modifier "" (Tier: 1)
  }` over `Upgrading Forgemark — Unscalable Value`
  (`fixtures/real/two-hand-swords-magic-upgrading-forgemark-advanced.txt`);
  the line does not say which modifier it stands for. The next copy adds a
  second mark on the prefix, `{ Prefix Modifier "" (Tier: 1) }` over
  `Forgemark — Unscalable Value`
  (`fixtures/real/two-hand-swords-magic-forgemarks-advanced.txt`): the
  physical damage prefix it replaced was gone at once, with its effect
  (Physical Damage 44-81 to 30-55). That the bare word is the plain grade's
  is inferred, not measured: which currency was used was not said. The
  inference rests on the sword's item level, 24. poe2db documents that a
  currency with a Minimum Modifier Level cannot be used on an item whose item
  level is below it, and gives a Greater Forgemark the minimum 35 and a
  Perfect one 50 (https://poe2db.tw/us/Minimum_Modifier_Level, fetched
  2026-10-28 for the rule, 2026-12-17 for the rule and the two marks), so
  neither could have been put on this sword.
  That the rule holds for the currencies that place those two marks is our
  reading: the page states it for currency with a minimum, and gives the 35
  and the 50 to the marks. What the forge made of the mark, a modifier of
  modifier level 16 in poe2db's data, does not tell the grades apart: a
  modifier type the minimum would rule out entirely is excepted from it (the
  same page), and whether that exception carries to a Forgemark is not
  established.
  So a Forgemark needs no Rare item, and
  two of different kinds sit together. One on a Rare item, or on a desecrated
  or crafted modifier, has not been copied.
- **A Greater and a Perfect Forgemark** are assumed, not measured, to copy as
  `Greater Forgemark — Unscalable Value` and `Perfect Forgemark — Unscalable
  Value` under the same header (the owner's decision, 2026-12-22; the words of
  Craft of Exile 2's importer, two of whose four are confirmed by the sword
  and whose word for a Bloodmark is wrong). `ch-item` keeps any other text
  under an empty-named header as an unknown mark. One case it cannot catch: a
  higher grade that copied as the bare `Forgemark` would be read as plain. The
  sword does not show that the other two grades do not copy bare. `ch-engine`
  catches part of it: the plain grade's currencies work up to item level 64
  (simulator, Craft of Exile 2, not measured in game; that the limit is the
  plain grade's alone, and that Raw Bloodstone on Jewels has none, is our
  reading), so above that level, on any class but Jewels, it takes a bare
  `Forgemark` to be of an unknown grade. At item level 64 or below, or on a
  Jewel, the case stays uncaught.
- **The same Bloodmark forged** (measured, the same amulet, 2026-12-22,
  `fixtures/real/amulets-magic-bloodforged-advanced.txt`) is a fractured
  suffix with a name of its own: `{ Fractured Suffix Modifier "of Blood"
  (Tier: 1) }` over `Grants Skill: Unleash — Unscalable Value`. The header
  word `Fractured` stands before `Suffix`, the line under it carries no
  `(fractured)` marker, and nothing marks it crafted. The item's text then
  ends with a section of its own, `Fractured Item`; the name line ends `of
  Blood`; and the skill the modifier grants also has a section between the
  implicit and the explicit modifiers (`Grants Skill: Level 18 Unleash`).
- **The same Forgemarks forged** (measured, the same sword, 2026-12-22,
  `fixtures/real/two-hand-swords-magic-forgemarks-forged-advanced.txt`): one
  forge finished both marks at once, each on its own side, as a fractured
  modifier with its own name and family tags, neither marked crafted, and
  `Fractured Item` ends the text. The Forgemark became `{ Fractured Prefix
  Modifier "Smoking" (Tier: 8) … }`, a modifier of another family than the
  one it had replaced. The Upgrading one became `{ Fractured Suffix Modifier
  "of Regrowth" (Tier: 2) … }`, one tier above the tier 3 it was before the
  mark (the owner's account). That tier has modifier level 30 in poe2db's
  data, above the sword's item level, so the result was not held to the item
  level (seen once; nothing documents it).
- **A requirement can be marked `(augmented)`** (measured, the same three
  copies): `Requires: Level 27, 50 (augmented) Str, 36 (augmented) Dex`. Why
  it is marked is not established. `Item Class: Two Hand Swords` is measured
  by the same copies.
- **A crafted modifier** has the word `Crafted` before `Suffix` in its
  header, and no marker on its line (measured from a paste of the owner's, a
  rare body armour, 2026-12-22; the text itself is not kept, the constructed
  `fixtures/constructed/body-armours-rare-hybrid-evasion-life.txt` follows it
  and holds one crafted modifier, a suffix). That a crafted prefix copies the
  same way is not measured.
- Not established (no real text has shown it): a Greater or a Perfect
  Forgemark (assumed, above); a Forgemark on a Rare item or on a desecrated
  or crafted modifier; a modifier
  fractured by a Fracturing Orb, one that is both fractured and crafted
  (1.0's Essence of the Breach and Liquid Contempts add such a modifier:
  documented, GGG's 1.0.0 notes and https://poe2db.tw/us/Essence, read
  2026-12-17), an enchant, `Mirrored`, `Unidentified`, the class strings of
  the other equipment classes, a requirements block, negative roll ranges,
  and any text form without headers and roll ranges (no copy key has been
  seen to give one). An unrevealed desecrated modifier and a high-to-low
  range have since been copied: § "Item tooltip (on screen)" below.

## Item tooltip (on screen)

Source: the owner's fourteen screenshots of the game's window with the
hovered item's `Ctrl+Alt+C` copy beside each, 2026-10-29, and a fifteenth
after Live 1's first run, shot 13 (2560 x 1440
fullscreen and 1920 x 1080 windowed, HUD scale middle, UI text size
medium), read with Windows' OCR (en-US). The images stay on the owner's
machine; the method, the numbers per shot and the tests are in
[`crafting-helper/crafting-helper-research.md`](crafting-helper/crafting-helper-research.md)
§ "Item tooltip on screen". Every fact below is measured from those
screenshots and copies (2026-10-29) unless it says otherwise; the last
bullet but one was measured in the game, in the crafting helper's Live 1.
Nothing here was read from the game's code.

- **Placement**: the tooltip draws beside the hovered item. In ten of the
  15 measured tooltips it lay flush against the client's left edge and in
  five within ten pixels of its top, whole each time; a tooltip at the
  right or bottom edge, or one cut by the window's edge, was not observed.
  Hovering a weapon once drew the
  equipped weapon's tooltip beside it as a second box; when the game does
  that is not established.
- **Size scales with the client**: 663 to 877 pixels wide and 194 to 631
  high at 2560 x 1440; the same item's box is the same fraction of a 1920 x
  1080 client.
- **Header**: opaque. A frame line along its top (a bright row, two darker
  rows, two bright rows, even in colour along the line), a dark band with
  the name lines, a frame line along its bottom about 42 pixels lower for
  one name line and about 69 for two (at 1440; three quarters of that at
  1080), and corner ornaments a quarter of that wide. Frame colour by
  rarity: gold (RGB about 176, 155, 85) for rare, blue-grey for magic, grey
  for normal, pale brown for currency.
- **Name colours** (RGB): rare 254, 224, 85; magic 122, 151, 254; normal
  200, 200, 200; currency 170, 158, 130. Unique: not established.
- **Body**: no border; it darkens the scene behind it to about a fifth
  (median 0.19 against the same scene with no tooltip) and draws every line
  centred.
- **Plain lines**: the name lines; the item class in the singular
  (`Amulet`, `Quarterstaff`, `Two Hand Mace`); the properties; the
  requirements without `(unmet)`; a rune's line; the implicit; each
  explicit modifier's line with its value, without header or range. No item
  level, no `Item Class:` or `Rarity:` line.
- **Alt held**: the ranges appear, the class line becomes `Amulet: Item
  Level 12`, and the side (`Implicit`, `Prefix`, `Suffix`) and the tier
  (`T12`) sit at the body's left and right edges. No header lines.
- **Key hints**: a small separate panel near the item, over the tooltip or
  below it: `Alt Inspect`, `Shift Compare`, `Ctrl Quick Move`, `Shift Alt
  Price Check`; `Use` on currency.
- **An unrevealed desecrated modifier** shows as a row of green glyphs,
  then the line `Take this item to the Well of Souls to reveal the
  Desecrated Modifier`; its copy writes `{ Prefix Modifier "Veiled" }` then
  `Desecrated Prefix` (no tier, no values). A fractured modifier: not
  established.
- **A reducing modifier's range runs high to low** in the copy, best to
  worst: `12(15-10)% reduced Charm Charges used`. A suffix may copy with no
  `(Tier: n)`: `{ Suffix Modifier "of the Parasite" — Life, Physical, Attack
  }`.
- **A belt** (shot 13, a rare `Utility Belt`, measured from the owner's
  screenshot, 2026-10-29): the plain tooltip names the class `Belt`, then
  a `Charm Slots` line, the requirement, the flask implicit and each
  modifier line, as for the other gear. OCR broke the requirement line's
  first word into two mangled pieces while reading its colon, `Level` and
  the value intact, so a reader cannot rely on the word before that colon;
  why OCR broke it on this shot alone is not established. Research:
  [`crafting-helper/crafting-helper-research.md`](crafting-helper/crafting-helper-research.md)
  § "Item tooltip on screen", shot 13.
- **A tier above the item level**: a level 43 item carried `Gleaming`,
  whose item level in the crafting helper's data (from poe2db) is 46.
- **In the game** (measured 2026-10-29, Live 1, the crafting helper's
  release build beside the game, 2560 x 1440, English client; research:
  [`crafting-helper/crafting-helper-research.md`](crafting-helper/crafting-helper-research.md)
  § "Live 1"): a GDI copy of the game's client reads at its physical size
  (2560 x 1440), and Windows' OCR read the hovered tooltip live: a rare
  belt hovered with nothing used read as unchanged, an item of another
  kind as another item, the cursor off any item as no tooltip, and the
  belt after an Exalted Orb as changed, classified as a miss about 1 s
  later. A copy and its locating cost about 50 ms with no tooltip in view;
  a minute of hovering cost up to about 8 s of copy and OCR (82 copies and
  19 OCR reads, or 73 and 13). A global `Ctrl+Alt+X` registered by another
  app reaches it with the game in front. Not observed: a black copy, and
  which tooltip state holds while Alt is held (no time was taken for Alt).
- Not established: whether the plain tooltip sums two modifiers' identical
  stat lines into one (no item in the shots had two), a unique's tooltip,
  how it draws a Forgemark or Bloodmark not yet forged, and how a tooltip
  looks over a bright scene.
