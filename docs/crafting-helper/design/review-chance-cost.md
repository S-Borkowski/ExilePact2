# Review of the chance, reroll, fractured-search and cost lines

The lines 1.1.0 adds to the Crafting Helper's windows: a step's chance per
try and average tries, the route's chance or the step that makes it
unknown, the two Chaos reroll routes and their recommendation, the risk
before a removal that may take a target, the fractured non-target notice,
the refused swap, the trade panel's fractured search and its weight help
line, and, for `crafting-helper-1-0-cost`, the average cost, the base
price, the *Show average cost* switch and the league refresh's wording.
The direction they follow is [`../ui-design.md`](../ui-design.md). This
file holds three runs: `## Direction` (before any page is built),
`## After the first build` and `## Cost build`, in the form of
[review-direction.md](review-direction.md) and
[review-craft-window.md](review-craft-window.md).

## Direction

Run: 2026-12-17, `impeccable` 4.7.1, `critique` of the written direction
in [`../ui-design.md`](../ui-design.md): § "Craft window" (Mode planning's
new part "Chance, tries and the reroll routes" and its Average cost, Mode
guiding's step card, the two copy tables), § "Windows" › "Overlay" (row 3),
§ "Find a base on trade" (Search for, the weight help line, Each state, its
two copy tables), § "Settings window" (the Cost section and the Trade
refresh's wording) and § "States" (the four new fixtures). Alongside it,
`taste-skill` 2.1.5's `design-taste-frontend` with its app-screen rules
(`references/app-screens.md`: § 2.2 "Name the screen's one question",
§ 7.4 "Figures and alignment", § 7.5 "Ink inside rows", § 8 "Forms and
settings", § 11 "Empty, zero, loading and error states", § 13 "House rules
for app screens"). Both looked at every new line, not only the listed
instances, in both themes (Exile, the default, and Claude).

**DEGRADED: single-context** (the critique ran inside one implementer
session that has no sub-agent tool and no way to ask the owner, so
Assessment A and the detector run were done one after the other, and the
critique's closing questions were skipped). `impeccable context` loaded a
local `PRODUCT.md` that describes the Quest Tracker, not this app, and no
`DESIGN.md`; the brief was `ui-design.md` itself, the workorder's goal
and decisions (the owner's answers of 2026-12-17: chance always shown with
no setting, cost behind one switch that is off by default, leagues from
GGG's documented feed), and the two earlier reviews beside this file. How
the evidence was gathered:

- **No page exists yet**, so no browser was opened and no screenshot was
  taken: the lines were read as text against the layout the direction
  already fixes (the main window's 960 × 680 and 600 × 480, the overlay's
  480 × 168 with seven one-line rows, the Settings window's 440 × 720).
  The pictures come in `## After the first build`, over the fixtures
  `craft-reroll-fractured`, `craft-reroll-choice`, `craft-swap-refused`
  and `trade-fractured`.
- **Detector:** `impeccable detect --json docs/crafting-helper/ui-design.md`
  returned `[]` (exit 0). There is no markup yet, so the scan says nothing
  about this run.
- **taste-skill's tools:** `lint.mjs --app docs/crafting-helper/ui-design.md`
  answered "No source files … under: docs/crafting-helper/ui-design.md"
  (exit 0); `inspect.mjs` needs a page. Its § 2.7 questions were answered
  against the text instead.
- **Both themes:** no new token, colour or element kind is introduced; the
  new labels are the Fallback label's (small caps under Claude, bold
  Alegreya Sans under Exile), and the lines take the existing primary,
  secondary, muted and warning colours, whose contrast the earlier audits
  measured: under Claude, secondary 8.4–9.7:1, muted 5.3–6.1:1, warning
  7.1–8.1:1 ([review-craft-window.md](review-craft-window.md)); under
  Exile, the 4.5:1 readability check on every case of the corner-safety
  runner ([review-steel-masonry.md](review-steel-masonry.md)). Whether the
  longer route part still leaves the steps in reach at 600 × 480 is a
  question for the build (below).

Mode: **Operate**. The screen's one question in planning stays *"what will
get this item the modifiers I want?"*; the chance turns it into *"and how
likely, at what spend"*, answered by the route's Chance line directly
under the route select. In guiding it stays *"what do I do next, and did
the last try work?"*; the average tries add *"how long should this take"*
beside the card's own try count.

### Design health (Nielsen, 0–4)

Scored on the direction as first drafted, before the changes below.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | Average tries beside "try <n>" shows how far into a step the player is; the overlay said nothing of a removal's risk |
| 2 | Match with the real world | 3 | "Average tries", "per finished item" and "Exalted Orbs" are the player's words; "weakest link" labels need the source written out, as the odds do |
| 3 | User control and freedom | 2 | Switching the trade panel to a fractured search could have dropped the extra picks |
| 4 | Consistency and standards | 3 | Every new line reuses the Fallback label and the existing colours; the overlay first got a second form for tries |
| 5 | Error prevention | 3 | The risk line before any removal that may take a target; a refused swap is never offered as a step |
| 6 | Recognition rather than recall | 2 | Two routes' chances could be compared only by selecting each in turn |
| 7 | Flexibility and efficiency | 3 | The recommendation names the route number, and the select reaches it in one choice |
| 8 | Aesthetic and minimalist design | 3 | The route part grows by up to four lines; the overlay keeps its seven rows |
| 9 | Error recovery | 3 | A refused swap says what would make it usable; an unknown chance names the step and its reason |
| 10 | Help and documentation | 3 | The recommendation states its assumption; the trade help line now says where weights come from |
| **Total** | | **28/40** | Good; gaps in comparing routes, in the overlay's view of risk and in the fractured mode's switch |

### What works

- **Unknown is a sentence, never a number or a dash.** The route's chance
  names the step that makes it unknown, its reason and the partial total;
  a step with unknown odds gets no average tries.
- **The recommendation shows its working.** Both routes' numbers and the
  assumption behind them sit in the one sentence, so the player can
  disagree with our rule on the facts.
- **Cost stays out of sight until asked for.** With *Show average cost* off
  no cost element is drawn, not even empty, and no price request is sent:
  the owner's promise holds on the screen as in the network.

### Findings and what changed

| # | Skill | Severity | Finding | Applied or declined |
|---|---|---|---|---|
| 1 | impeccable (critique) | P1 | Comparing the routes' chances meant choosing each route in the select and reading its Chance line in turn (heuristic 6). | Applied: each option of the route select carries the route's short chance ("Route 2 · ~34%", "chance unknown"), and the recommended one "· recommended". |
| 2 | impeccable (critique) | P1 | The risk line was in the main window only, but a guided player looks at the overlay when acting; an annulment's instruction names only the unwanted modifiers. | Applied: on a step with a risk, the overlay's row 3 leads its odds with `takes a target <h> in <n>; ` and takes the warning colour, words first. No row is added. |
| 3 | impeccable (critique) | P2 | Switching the trade panel to the fractured search with several picks could drop all but one: a slip of a radio losing work (heuristic 3). | Applied: the picks are kept; the Search button is disabled beside `! A fractured search takes one modifier: remove <n>.`; switching back restores the magic search. |
| 4 | impeccable (critique) | P2 | A modifier with no fractured stat would vanish from the list in the fractured mode, and the player could not tell why. | Applied: the row stays, disabled, with Rust's reason as tooltip and description, as a full side's choice in the craft window. |
| 5 | impeccable (critique) | P2 | "Not verified on results" as a sentence alone reads as fine print; as a colour it would read as an error. | Applied: an outlined caption-size tag after the choice's label (the "default" tag's style) and one muted line saying what to check. |
| 6 | impeccable (critique) | P2 | The refused swap's label nested inside the reason's brackets (`… (simulator (Craft of Exile 2), not measured in game)`) read as noise. | Applied: the label is its own sentence, "The refusal is a simulator reading (Craft of Exile 2), not measured in game." |
| 7 | impeccable (critique) | P2 | The fractured non-target notice in the warning colour whether or not the targets fit would cry wolf on every bought fractured base. | Applied: secondary text while the targets fit; the warning colour and `!` only when they no longer do. |
| 8 | impeccable (critique) | P3 | The overlay's tries first had a form of their own, unlike the main window's line. | Applied: Rust puts the tries right after the percent, before the basis, so the ellipsis cuts the basis and keeps both numbers, in the same words as the main window. |
| 9 | design-taste-frontend (§ 7.4) | P2 | Numbers in the new lines need one format: fixed decimals, tabular figures, units. | Applied: tries, uses and costs share one form (one decimal under 10, whole numbers from 10, thousands separators past 999), tabular figures, the unit always written out ("Exalted Orbs", never "ex"). |
| 10 | design-taste-frontend (§ 11, stale data) | P3 | Prices need a freshness stamp: their league and hour. | Applied: `Prices: <league>, the hour to <hh>:00 UTC, <date>.` in muted text under the cost, and after a league change the stamp says the prices are the old league's. |
| 11 | design-taste-frontend (§ 11, error) | P2 | A failed price fetch should show inside the block, with a Retry button. | Applied in part: the reason is in the cost block, not a banner. Declined: the Retry button, because the owner's rule is one price request per open and none after a failure; the line says when prices are asked for again. |
| 12 | design-taste-frontend (§ 8.2) | P3 | "Show what the setting produces": a switch whose effect is a network request should say so beside it. | Applied: the *Show average cost* help line says what it sends, to whom, how often and what it shows, and that off sends nothing; turned on mid-run, a line says prices come at the next open. |
| 13 | design-taste-frontend (§ 13) | P3 | A chance meter, a bar at the route's chance, would make the number scannable. | Declined: a bar at a chance reads as progress, and § 11's bar is for limits; the percent in tabular figures with its label is the answer, in a window whose height is the scarcer room. |
| 14 | design-taste-frontend (§ 13) | P3 | The "recommended" route could take the accent or a pill. | Declined: the recommendation is our rule, not a fact about the game, and the accent belongs to the one primary action; it is a label and words, and the option's text. |
| 15 | impeccable (critique) | P3 | The route's chance and the reroll recommendation could be repeated in the guide's card. | Declined: the guide's question is the next step; the chance from the current item changes every try and would read as a forecast of this try. The card shows the step's average tries, risk and note. |
| 16 | impeccable (critique) | P3 | The league refresh's help line named the trade site, which the cost workorder stops asking. | Applied: the wording from 1.1.0 names GGG's exchange data, says the refresh adds leagues and reads names, never prices. |

`ui-design.md` carries findings 1–12 and 16 in the sections they change:
the route select's options and the part "Chance, tries and the reroll
routes" in Mode planning, the overlay's row 3 and its copy row, Search
for and Each state in the trade panel, the Cost section and the refresh's
wording in Settings, and the copy tables.

### Checked and left as is

- **Chance has no setting.** The owner's answer 3: it needs no network,
  so it is always shown; the review did not reopen it.
- **The overlay's row budget.** Seven one-line rows in 168 px are the
  screen watch's constraint (a taller window covers more tooltip); every
  new line fits into an existing row or stays in the main window.
- **The route part's height at 600 × 480.** Up to four new lines (notice,
  recommendation, chance, uses) sit above the steps. In one column the
  choices already scroll in their own box; whether the first step stays
  within reach is measured on the build, not guessed here.
- **Never colour alone.** Risk, the fractured notice's failure and the
  refused swap are words with numbers; the warning colour repeats them.
- **Accessibility.** No new control but the trade panel's radio group
  (native, labelled, its lines tied to each choice), the base price field
  (a native number field with a visible label) and the Cost switch
  (Updates' switch); the disabled fractured rows keep `aria-describedby`.
- **App-screen house rules.** No gradient, glow, icon chip, pill above a
  heading, emoji or new typeface; the labels are the existing small caps
  (Claude) and bold caption face (Exile); one primary per mode as before.

### Personas

- **Power user (Alex):** wants the likeliest route fast. The select's
  options now show each route's chance, so one look ranks them; the
  recommendation's numbers say how much it matters.
- **First-timer (Jordan):** does not know what a fractured modifier does
  for a reroll. The trade choice's line says it ("so a Chaos reroll keeps
  it"), the fractured notice says the slot is held for good, the risk line
  says in numbers what an annulment may take before any is used, and the
  cost's unit is spelled out.
- **Accessibility (Sam):** every new line is text in the reading order of
  its step; risk and failure are words; the fractured mode's disabled rows
  say why to a screen reader; no new live region beyond the Cost switch's
  status line.
