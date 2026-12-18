# Review of the chance, reroll, fractured-search and cost lines

The lines 1.0.1 adds to the Crafting Helper's windows: a step's chance per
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
| 16 | impeccable (critique) | P3 | The league refresh's help line named the trade site, which the cost workorder stops asking. | Applied: the wording from 1.0.1 names GGG's exchange data, says the refresh adds leagues and reads names, never prices. |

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

### Addition, 2026-12-18: a split removal

The one line the run above did not see: a split removal's outcomes. A
removal whose possible takes leave different things behind (the
annulment before a swap that may leave the swap's conflict on the item)
was found after this review (the workorder's Round 0), so the `app` item
wrote its direction into [`../ui-design.md`](../ui-design.md) (§ "Craft
window" › Mode planning, "A split removal", and two rows of the
Rust-produced copy table, "Split removal outcome" and "Reached") and
reviewed it before building it, with the same two skills, in both themes.

**DEGRADED: single-context**, as above (one implementer session, no
sub-agent tool, no way to ask the owner, so the critique's closing
questions were skipped and no `.impeccable/critique/` snapshot was
written). `impeccable` 4.7.1 `critique`: `impeccable context` again loaded
the Quest Tracker's local `PRODUCT.md`, so the brief was `ui-design.md`
and the workorder's context; `impeccable detect --json
docs/crafting-helper/ui-design.md` returned `[]` (exit 0), which says
nothing of a direction with no markup. `taste-skill` 2.1.5
`design-taste-frontend`, app-screen rules (`references/app-screens.md`
§ 2.2, § 7.3–7.5 and § 13): `lint.mjs --app docs/crafting-helper/ui-design.md`
answered "No source files … under: docs/crafting-helper/ui-design.md"
(exit 2 this time); `inspect.mjs` needs a page. No page exists, so no
screenshot was taken; the pictures are `## After the first build`'s, over
the fixture `craft-reroll-split`.

Both themes: no token, colour or element kind is new. The outcome line
takes the primary ink at the step's size, the block's left rule the
step list's divider colour and width, the reach line the secondary
colour, a failed outcome the warning colour, all measured before (the
contrasts above).

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | Each outcome says how often it happens before any of its steps |
| 2 | Match with the real world | 3 | "goes" and "stays" are the Survival line's verbs, the player's own |
| 3 | User control and freedom | 3 | Nothing to choose here: the item decides the outcome, and the guide follows it |
| 4 | Consistency and standards | 3 | Outcome steps drawn exactly as route steps; first drafted with numbers that repeat in one list |
| 5 | Error prevention | 3 | Nothing after a split reads as certain; a failed outcome first drafted in the rejection lines' quiet style |
| 6 | Recognition rather than recall | 3 | The deciding modifier is named in the line, not left to the item panel |
| 7 | Flexibility and efficiency | 3 | No new control |
| 8 | Aesthetic and minimalist design | 2 | Two outcomes of one or two steps add up to six lines to the route part |
| 9 | Error recovery | 3 | A failed outcome says why in Rust's words |
| 10 | Help and documentation | 3 | The share's two forms (fraction and percent) explain each other |
| **Total** | | **29/40** | Good; the repeated numbers and the failed outcome's quiet style were the gaps |

| # | Skill | Severity | Finding | Applied or declined |
|---|---|---|---|---|
| 17 | impeccable (critique) | P1 | Both outcomes' steps numbered on from the split put two "Step 2"s in one numbered list; a screen reader reads them as one list with a repeated number (heuristic 4). | Applied: each outcome is its own numbered list starting at that number, labelled by its outcome line. |
| 18 | impeccable (critique) | P2 | An outcome the route cannot finish from, in the rejection lines' secondary style, reads like any branch, though the attempt ends there (heuristic 5). | Applied: the reason in the warning colour, the words carrying it. |
| 19 | impeccable (critique) | P3 | The reach line repeats the outcome line's share when the swap is the outcome's first step. | Declined: the workorder names the swap's chance of being reached as its own line, and under a nested split it is a product no single heading shows; one secondary line is the cost. |
| 20 | design-taste-frontend (§ 7.4) | P2 | A share in two forms needs one format beside the odds: fixed forms, tabular figures. | Applied: `<a> in <b>, <p>` with `<p>` the odds' own percent forms, tabular figures, the fraction only when exact. |
| 21 | design-taste-frontend (§ 13) | P3 | A vertical bar beside a block is the "left bar on a tinted row" tell when it takes the accent. | Applied as the rule allows: the divider's colour and width, no tint, no accent; a grouping rule like the list's own dividers. |
| 22 | design-taste-frontend (§ 2.2) | P3 | The route part's height at 600 × 480 grows by the outcome blocks; the screen's question (what gets the item its modifiers) must stay first. | Left to the build: the steps already scroll in their column, and the chance and recommendation lines sit above them; measured in `## After the first build`. |

Of these six, four were applied (17, 18, 20, 21), one declined (19) and
one left to the build (22). `ui-design.md` carries the applied ones in
§ "A split removal" and the copy table's two rows.

## After the first build

Run 2026-12-18 by the `app` item over the built pages, with the same two
skills, in both themes, every new line included the split removal.
**DEGRADED: single-context**, as the Direction run (one implementer
session, no sub-agent tool, no owner to ask, so the critique's closing
questions were skipped and no `.impeccable/critique/` snapshot was
written).

How the pages were seen: `npm run dev` served the view fixtures
(`?state=<fixture>&theme=exile|claude`, `src/bridge.ts`), and headless
Microsoft Edge took 1000 × 1800 screenshots of `craft-reroll-split` and
`craft-reroll-choice` in each theme, all four looked at.
`taste-skill`'s `inspect.mjs --app` could not run here ("Chrome exited
early, code 0": no Chrome on this machine), so no measured contrast or
overflow report comes with them; the colours are the tokens the Direction
measured. `craft-reroll-fractured`, `craft-swap-refused`, the fractured
notice (in `craft-essence-swap`) and the overlay's odds row were checked
through the page tests (`src/app.test.ts`, `src/overlay/overlay.test.ts`),
not pictures. `impeccable detect --json` over `src/craft/RoutePreview.svelte`,
`src/craft/StepFacts.svelte` and `src/overlay/Overlay.svelte` returned `[]`
(exit 0); `design-taste-frontend`'s `lint.mjs --app` over the same files
returned `0 FAIL, 0 WARN`.

What the pictures show: the Route part reads in the Direction's order
(Recommended, the select with each route's short chance, the source,
Chance, the average uses, Targets, the steps); the risk line is the only
coloured line of the belt's route, in each theme's warning colour (Exile's
parchment gold, Claude's red), its words carrying it; the split removal's
two outcomes sit under the annulment, indented by the marker's width with
the divider-coloured rule beside every step they hold, each list starting
at 2.

| # | Skill | Severity | Finding | Applied or declined |
|---|---|---|---|---|
| 23 | impeccable (critique, heuristic 2) | P2 | The Chance line's label for an estimate met only after a miss read `an estimate: a step the route reaches on a miss counts one`: it says what counts, not what is estimated. | Applied: `an estimate: a step reached after a miss has estimated odds`. |
| 24 | design-taste-frontend (§ 7.3) | P2 | Under Exile, each outcome's first step drew the step list's top divider right under the outcome line, cutting the line from the steps it heads (the Claude picture shows it fainter). | Applied: no divider above an outcome's first step; the rule beside the block groups them. |
| 25 | impeccable (critique, heuristic 8) | P3 | The swap inside the split's first outcome shows the engine's basis with a data id (`Essence of Hysteria adds suffix-increased-mana-regeneration-rate`). | Declined here: it is the essence step's existing basis, on every essence step since 0.2.0, not a line of this workorder; changing it changes every essence fixture. Left for the engine's own wording. |
| 26 | impeccable (critique, heuristic 6) | P3 | The select shows ` · recommended` only in its open list; closed, it shows the previewed route alone. | Declined: the Recommended line above the select names the route by number, so the closed select hides nothing the page does not say. |
| 27 | impeccable (critique) | P3 | The split's Reached line repeats the outcome's share for a first step (finding 19, seen again in the pictures). | Declined, as in the Direction: one secondary line, and the reach is the product under a nested split. |
| 28 | design-taste-frontend (§ 13) | — | The outcome block's left rule and the step dividers are 1 px rules in the divider token, on an app screen: allowed (row rules), no accent, no tint. | Applied as built: nothing to change. |
| 29 | design-taste-frontend (§ 2.2) | P3 | Finding 22's height: the split's two outcomes add six lines to the route part at 1000 px; the chance and the recommendation stay above the steps, so the screen's question is still read first. | Left as built: the steps scroll in their column. |

Of these seven, two were applied (23, 24), three declined (25, 26, 27),
one needed nothing (28) and one was left as built (29).

`ui-design.md` now says what was built where the build differs from the
direction: a split's outcomes sit inside its step's body, under its facts;
an outcome's first step draws no divider; the guide's risk line has no
route sentence (the guide follows one route); `Average uses` counts
catalogue items only (a reveal at the Well of Souls is no currency); the
Chance line's estimate words.

## Cost build

Run 2026-12-18 by the `pages` item of `crafting-helper-1-0-cost` over the
built pages, with the same two skills, `impeccable` (critique) and
`design-taste-frontend` (its app-screen rules), in the Exile and the
Claude theme. **DEGRADED: single-context**, as the two runs above (one
implementer session, no sub-agent tool, no owner to ask: the critique's
closing questions were skipped and no `.impeccable/critique/` snapshot was
written).

What was looked at: every place a cost, a stamp, the "no prices" line, the
Base price field or the two Settings rows appear. `npm run dev`'s fixtures
(`?state=<fixture>&theme=exile|claude`) were opened in headless Microsoft
Edge through the app's own `playwright-core`, and screenshots of
`cost-base-price`, `cost-priced`, `cost-partial`, `cost-no-trades` and
`cost-old-league` (the main window at 1000 px wide, scrolled to the cost
block) and of Settings' `cost-turned-on` (440 px) were taken in each
theme, twelve in all, and looked at; then the League row of Settings'
`trade-league` under Exile at scale 2. The guide's card (a step's cost in
guiding) and the overlay (which shows no cost) were checked through the
page tests (`src/cost.test.ts`), not pictures; no view fixture is in
guiding with prices. Measured: `npm run corner-safety` (Exile only) read
every text run of `cost-base-price` and of Settings' `cost-turned-on` as
readable at every scale it runs, the stamp's muted text included; the
Claude theme's colours are the tokens the Direction measured, not
measured again here. `impeccable detect --json` over
`src/craft/RoutePreview.svelte`, `src/craft/StepFacts.svelte`,
`src/settings/CostSection.svelte` and `src/settings/TradeSection.svelte`
returned `[]` (exit 0); `design-taste-frontend`'s `lint.mjs --app` over the
same files returned `0 FAIL, 0 WARN`. Its `inspect.mjs --app` was not run:
it serves a static page, and these pages read their fixtures only through
the dev server.

What the pictures show: under the average uses (under the Chance line when
the chance is unknown), the "Cost" label in the Chance label's small caps,
Rust's line in the primary ink, the thin mark and the stamp below it in
the secondary and muted inks, then the Base price row; the step list
carries each step's cost as one more secondary line after the average
tries, before the Note. A "no prices" answer is one labelled line in the
secondary ink, with no number, no stamp and no field. In Settings the
Cost section sits between Trade and Updates with one switch, the help line
and, turned on, Rust's note.

| # | Skill | Severity | Finding | Applied or declined |
|---|---|---|---|---|
| 30 | impeccable (critique, heuristic 4) | P1 | Under Exile the League row's refresh icon drew as a 2 px sliver: the kit's button padding (14 px each side, `steel.css`) outweighed the 32 px button's own padding. Not a line of this workorder, but on the row this item renamed. | Applied: the icon's rule is scoped under its row so it outweighs the kit; the mark is whole again (looked at, Exile, scale 2). |
| 31 | impeccable (critique, heuristic 8) | P2 | The Cost line repeats the Chance line's whole bracket (`(an estimate: the first option one of 7 exclusive prefix modifiers; …)`), so on an estimated route the cost runs to five lines. | Declined: the design asks a total built on an estimate to say so in the chance's own words, and the words are Rust's; shortening them is the engine's wording, not the page's. |
| 32 | impeccable (critique, heuristic 5) | P3 | The Base price field is offered on routes where it changes no number on this route: a certain route (`cost-priced`) and an unknown one (`cost-partial`) have no per-item line. | Declined: the base price is kept for the craft, counts in the cost comparison of the reroll routes and in any route the player picks next, so the field stays where the cost is; it is hidden only on a "no prices" line, where nothing could count it. |
| 33 | impeccable (critique, heuristic 6) | P3 | A step's cost line has no label, unlike Uses or Note. | Declined: the line says what it is (`about 3 Exalted Orbs on average`), as the average tries above it do; a label would add a sixth label kind to a step. |
| 34 | design-taste-frontend (§ 8.1) | P3 | Its forms put the label above the field; the Base price label sits beside it. | Declined: the app's other numeric field, the trade panel's Minimum item level, puts its label beside the field, and the design places the field beside the cost line; one pattern in the app beats the study's. |
| 35 | design-taste-frontend (§ 7.4) | P3 | Costs carry different decimals (`about 3`, `about 7.6`, `about 12.5`). | Declined: they are Rust's, in the tries' form the design fixes for every average (`On average 8.3 tries.`), and each is labelled "about"; fixed decimals would invent precision on a small number. |
| 36 | design-taste-frontend (§ 8.2) | P3 | The Cost and Trade help lines run to five lines at 440 px, the longest in the window. | Declined: each clause is a promise the Privacy section relies on (the host named, when it is asked, which hour, that nothing is sent off); the two words that lengthen them are the re-plan's defaults (the host contacted, the hour as `hour_to_ask` picks it). |
| 37 | design-taste-frontend (§ 8.2, one save model) | — | The switch saves itself like every other Settings control and shows the view's value, not the click's. | Applied as built: nothing to change. |
| 38 | impeccable (critique, heuristic 1) | — | "No prices" is a sentence, never a blank, a dash or a zero, and the stamp names the league and the hour beside every number; after a league change it names the old league. | Applied as built: nothing to change. |

Of these nine, one was applied (30), six declined (31 to 36) and two
needed nothing (37, 38).

`ui-design.md` now says what was built: § "Average cost" (the paragraph
"As built"), § "Settings window" (the refresh's and the Cost section's
words, with the two defaults that changed them), § "UI-owned copy", §
"States", § "Browser preview" and § "Accessibility".
