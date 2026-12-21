# Review of the cost line, the fracture offer and the better route

Three surfaces 1.0.2 adds to or changes in the Crafting Helper's craft
window (`crafting-helper-1-0-2-fracture`): the route's Cost block with the
total on its own line, the fracture offer in planning's Route part, and
the better-route proposal while guiding. The direction they follow is
[`../ui-design.md`](../ui-design.md); the rule behind the proposal is
[the slot spec](../../models/crafting-slots-spec.md) § "A better route
while guiding". This file holds two runs, in the form of
[review-1-0-2.md](review-1-0-2.md) and
[review-chance-cost.md](review-chance-cost.md): `## Direction`, over the
written direction before anything is built, and `## Build`, over the
built screens.

## Direction

Run: 2026-12-20, `impeccable` 4.7.1, `critique` then `audit`, of the
written direction in [`../ui-design.md`](../ui-design.md): § "Layout"
(the better route across both columns), § "Mode planning" (the Route
part's order, the Cost line, the fracture offer), § "Mode guiding" (A
better route), the two copy tables, § "Accessibility", § "Emphasis" and §
"Browser preview". Alongside it, `taste-skill` 2.1.5's
`design-taste-frontend` with its app-screen rules
(`references/app-screens.md`: § 2.2 "Name the screen's one question", §
2.7 "The check", § 7.4 "Figures and alignment", § 7.5 "Ink inside rows",
§ 8.3 "Buttons", § 13 "House rules for app screens"). Both in both
themes (Exile, the default, and Claude).

**DEGRADED: single-context** (the review ran inside one implementer
session with no sub-agent tool and no way to ask the owner, so the
critique's design review was written first and the detector run after
it, and the critique's closing questions were skipped; no
`.impeccable/critique/` snapshot was written).

**The brief.** `impeccable context --target
apps/crafting-helper/src/craft/RoutePreview.svelte` loaded
`apps/crafting-helper/PRODUCT.md`, the app's own tracked brief (its
`RESOLVED_CONTEXT` printed `"productPath":
"apps\\crafting-helper\\PRODUCT.md"`, `"designPath": null`), and `impeccable
doctor --json --target apps/crafting-helper` printed the same
`productPath` with `"isMonorepo": false` and no findings. So, unlike both
1.0.2 runs before it, this one ran on the Crafting Helper's brief, not
the root's Quest Tracker one, through the launcher; no `DESIGN.md` exists
and none is written (`ui-design.md` and `theme/` are the design source).
The workorder's goal and the owner's answer of 2026-12-20 on short orb
names were the rest of the brief.

How the evidence was gathered:

- **No new surface exists yet**, so the offer and the proposal were read
  as text against the layout the direction fixes. The incumbent screens
  the direction extends were photographed: `npm run dev`'s fixtures
  (`vite` on a spare port) in headless Microsoft Edge through the app's
  own `playwright-core`, `cost-priced`, `cost-compared`,
  `craft-reroll-choice` and `craft-miss` at 960 × 680, 880 × 680 and
  600 × 480, in both themes (24 pictures), and `cost-priced` again with
  the stress amounts (`at least 1,250,000 · 12,500,000 · 5,100`) written
  into its amount elements (6 pictures), with each cost line's width and
  line count read from the page. Five pictures were looked at closely
  (`cost-compared` under Claude at 960, `craft-miss` under Exile at 960,
  `craft-reroll-choice` under Exile at 600, the stress total under both
  themes at 880); the rest were read through their measured
  widths. The script was a throwaway in the session's scratch directory,
  not kept, and the line of text along the foot of the stress pictures
  is its own measuring copy of the total, not the page;
  `scripts/cost-line.mjs` (the `cost-line` item) is the kept instrument.
- **What the pictures measured.** The cost block is 481, 437 and 536 px
  wide under Exile and 487, 443 and 560 px under Claude, at 960 × 680,
  880 × 680 and 600 × 480. The shipped fixtures' totals (359 and 366 px)
  sit on one line at all six. The written-out stress total, basis left
  out, is 457 px wide and 360 px with the orbs' first words: at 880 × 680
  in both themes it no longer fits the block, and the picture shows its
  basis wrapping onto a second line under the amounts, while at 960 and
  600 it fits. That is where the short names are needed, and why the
  switch is by the block's own width (the 600 px window has a wider pane
  than the 880 px one).
- **The route part's height.** In `cost-compared` at 960 × 680 the
  recommendation, the select, the source, the chance, the average uses
  and the cost block already fill the pane; From a fractured base starts
  at its foot and the steps are below it. The offer goes between the two.
- **The guiding card's height.** In `craft-miss` at 960 × 680 the step
  card already runs the left column's full height.
- **Detector:** `impeccable detect --json docs/crafting-helper/ui-design.md`
  returned `[]` (exit 0), and over the incumbent `apps/crafting-helper/src/craft`
  `[]` (exit 0). There is no markup for the new surfaces, so the scan says
  nothing about them.
- **taste-skill's tools:** `lint.mjs --app` over `RoutePreview.svelte` and
  `CurrentStep.svelte`, the two components the surfaces grow from: 0
  FAIL, 0 WARN. `inspect.mjs --app` was not run: the pages read their
  fixtures only through the dev server and the new surfaces are not built.
- **Both themes:** no new token, colour or element kind is introduced; the
  labels are Chance's (small caps under Claude, bold Alegreya Sans under
  Exile), the lines take the existing primary, secondary, muted and
  warning colours whose contrast `src/emphasis.test.ts` and `npm run
  corner-safety` already hold.

Mode: **Operate**. Planning's question stays *"what will get this item
the modifiers I want, how likely, at what spend?"*; the offer adds *"could
I gamble on this item instead, and what do I lose if it misses?"*,
answered by its odds line and its miss line. Guiding's question stays
*"what do I do next, and did the last try work?"*; the proposal asks,
only after a windfall, *"is there now a better way from here?"*, answered
by each alternative's `better` line, read before its numbers.

### Design health (Nielsen, 0–4)

Scored on the direction as first drafted, before the changes below.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | The status line announces a raised proposal and says where it is; an overlay-only player still has to look at the window |
| 2 | Match with the real world | 3 | "Finish this route", "Fracture <modifier>", "On a miss" are the player's words; the gamble is called a gamble |
| 3 | User control and freedom | 3 | The route changes only on the player's choice; Keep dismisses; a switch cannot be undone except by ending the craft |
| 4 | Consistency and standards | 3 | Labels, disclosures, the miss's warning ink and the cost line reuse the route part's forms |
| 5 | Error prevention | 3 | The miss line before any Preview; the note says before the click that a switch clears the history |
| 6 | Recognition rather than recall | 3 | The routes side by side with their rows lined up; first drafted, a four-line uses list broke the alignment |
| 7 | Flexibility and efficiency | 3 | One click previews an offered route; the select still reaches every route |
| 8 | Aesthetic and minimalist design | 2 | The offer's one row per target and the proposal's uses list grow two surfaces that already fill their panes |
| 9 | Error recovery | 3 | A refused switch says why and leaves the craft and the proposal as they were |
| 10 | Help and documentation | 3 | Every odds and chance has its "how it is counted" on demand, the simulator label written out |
| **Total** | | **29/40** | Good; the gaps are height: the proposal above fixed columns, and the lines the two new blocks add |

### What works

- **Rust decides, the page renders.** The offer appears exactly when the
  engine's plan holds a route that begins with the fracture, and the
  proposal exactly when Rust found a better route; the page counts
  nothing and holds no state, so there is no second reading to drift.
- **Better is said in words with its evidence.** Each alternative's
  `better` line names how it is better and gives both numbers ("~62%
  against ~34%"), so a player can disagree on the facts (app-screens §
  2.2, "show the evidence beside the answer").
- **A gamble reads as a gamble.** The offer gives the odds, each target's
  share and, in the Risk line's ink, what a miss leaves for good; the
  simulator label is one click away. It takes no accent and no
  "recommended" mark.

### Findings and what changed

| # | Source | Severity | Finding | What changed |
|---|---|---|---|---|
| 1 | impeccable (critique) | P1 | The proposal, across both columns from 880 px, can run past half of a 680 px window (heading, sentence, up to eight rows per column, the note), and the columns under it scroll on their own, so the step card would be squeezed into a sliver and the window cannot scroll. | Applied: while the proposal is shown the craft area scrolls as one, as below 880 px, with the End bar fixed at the window's foot (§ "Layout"). |
| 2 | impeccable (critique) | P2 | Each column's average uses run to four lines (seen in `cost-compared`'s uses line) and push the rows under them out of line with the other columns (heuristic 6). | Applied: `uses` sits under a closed "Average uses" disclosure in each column. |
| 3 | impeccable (critique) | P2 | One row per target makes the offer up to nine lines in a Route part that already scrolls before its steps at 960 × 680 (heuristic 8). | Applied: the targets and their shares are one inline run that wraps between entries, the `·` riding with the next one as in the cost line. |
| 4 | impeccable (audit, responsive) | P1 | The short orb names keyed to the window's width would be wrong: the 600 × 480 window's cost block (536–560 px) is wider than the 880 × 680 one's (437–443 px). | Applied (written into the first draft during the run): the switch is by the cost block's own width, at the width `cost-line.mjs` measures for the stress total. |
| 5 | impeccable (audit, a11y) | P2 | The proposal's heading levels were not set; a screen reader user navigating by heading could not tell the block from a column. | Applied: the block's heading at the Current step heading's level, each column's one below. |
| 6 | impeccable (critique) | P2 | A switch clears the history and cannot be taken back; End craft asks in place before it clears the history. | Declined: a switch keeps the item and the craft and only changes the route, the note says before the click that it clears the history, and a second question would slow the one choice the block exists for. |
| 7 | impeccable (critique) | P3 | The miss line in the warning colour on every offer might cry wolf, as the fractured notice once did. | Declined: a miss fractures a non-target for good, the same kind of loss the Risk line marks in that ink on every step that may take a target; the words lead and the colour repeats them. |
| 8 | impeccable (critique) | P2 | A player who watches only the overlay learns of a proposal from the status line alone, which the overlay does not show. | Left: the overlay shows nothing of the proposal (the owner's decision, "The overlay and the proposal"); the status line's pointer is the whole of it in 1.0.2. A later change may give the overlay a one-line hint. |
| 9 | design-taste-frontend (§ 7.5) | P3 | Too much primary ink in a column: the instruction at 500 beside the `better` line, the chance and the amounts. | Applied: the first step at 400; the 500 and 600 weights stay with what is compared. |
| 10 | design-taste-frontend (§ 8.3) | P3 | One filled primary per screen: the proposal's Switch could take the accent. | Declined as offered, and the direction already says why: Keep and Switch are both secondary, because the app proposes and the player chooses; the accent stays with the mode's one primary. |
| 11 | design-taste-frontend (§ 7.4) | P3 | Figures compared across columns would be right-aligned in a table. | Declined: the columns are routes side by side with mixed rows (words, a figure, a total, an instruction), lined up by row; the figures are tabular and left-aligned with their labels, as the route part's lines are. |
| 12 | design-taste-frontend (§ 2.2) | P3 | The screen's answer should be read first: in an alternative column, why it is better. | Checked: the `better` line is the row right under the column's title, before the chance. |
| 13 | design-taste-frontend (§ 13) | P3 | The orb names on a narrow total could be icons with the name on hover (the owner's answer allows it). | Left: the game's orb art is an extracted game asset, so an icon needs original art, a later change with its own decision; the short names stand. |

`ui-design.md` carries findings 1–5 and 9 in the sections they change: §
"Layout" (1), Mode guiding's "A better route" (2, 5, 9), Mode planning's
fracture offer (3) and Cost line (4), and the UI-owned copy ("Average
uses").

### Checked and left as is

- **The offer's place in the Route part.** Under the cost block and above
  From a fractured base: the route previewed keeps the top of the part,
  and the item in hand comes before a base the player would have to buy.
  It changes no ranking, recommendation or route previewed first.
- **The basis under the total, the label above it.** Read in order the
  block still says `cost.text` word for word; a label on the total's line
  would take the width the 880 × 680 pane lacks.
- **Never colour alone.** The miss, better and a refused switch are
  words; the warning colour repeats the miss's words only.
- **Focus.** A raised proposal never takes focus (the player is usually in
  the game); Keep and a switch move it to the Current step's heading, a
  Preview to the route select, a refused switch leaves it on its button.
- **App-screen house rules.** No gradient, glow, icon chip, pill above a
  heading, emoji or new typeface; the labels are the existing small caps
  (Claude) and bold caption face (Exile).

### Personas

- **Power user (Alex):** wants to know at once whether to switch. The
  `better` line is the first thing under each alternative's title, with
  both numbers; Keep and Switch are one click each.
- **First-timer (Jordan):** does not know what fracturing risks. The offer
  says it is each modifier as likely, names what a miss fractures for good
  in the Risk line's ink, and the detail says the odds are a simulator
  reading.
- **Accessibility (Sam):** both blocks are labelled groups with real
  headings, every button names or is described by its route, and the
  status line announces a raised proposal without stealing focus.

## Build

Run: 2026-12-20, by the `polish` item of `crafting-helper-1-0-2-fracture`,
over the three surfaces as the `cost-line`, `app` and `ui` items built
them: the route's Cost block with the total on its own line
(`RoutePreview.svelte`), the fracture offer (`FractureOffer.svelte`) and
the better route above the guide's columns (`BetterRoute.svelte`, placed
by `CraftArea.svelte`). With `impeccable` 4.7.1, `critique`, then
`audit`, then `polish`, and `taste-skill` 2.1.5's `design-taste-frontend`
with its app-screen rules (`references/app-screens.md` § 2.2 "Name the
screen's one question", § 2.7 "The check", § 4.2 "One left edge, one
right edge", § 7.4 "Figures and alignment", § 7.5 "Ink inside rows", §
8.3 "Buttons", § 13 "House rules for app screens"). Both themes, Exile
(the default) and Claude, at 960 × 680 and 600 × 480.

**DEGRADED: single-context** (the run was one implementer session with no
sub-agent tool and no way to ask the owner: the critique's design review
was written from the pictures first and the detector run after it; the
critique's closing questions were skipped, "Questions skipped: no way to
reach the owner from inside the item", and no `.impeccable/critique/`
snapshot was written, so `polish` read none).

**The brief.** `impeccable context --target
apps/crafting-helper/src/craft/RoutePreview.svelte` loaded
`apps/crafting-helper/PRODUCT.md` again (its `RESOLVED_CONTEXT` printed
`"productPath": "apps\\crafting-helper\\PRODUCT.md"`, `"designPath":
null`, `"projectRoot"` the app's folder), the Crafting Helper's own
tracked brief, not the root's Quest Tracker one. No `DESIGN.md`:
`ui-design.md` and `theme/` stayed the design source, and the brief's
standing rules (Rust decides and the page renders, never colour alone,
every number carries its label, usable from 600 × 480) were the bar.

How the evidence was gathered:

- **Pictures.** A throwaway script in the session's scratch directory, not
  kept, started the installed Vite on a spare port and drove headless
  Microsoft Edge through the app's own `playwright-core`, as the earlier
  reviews did: `?state=` with each fixture and `&theme=exile` or
  `&theme=claude`, the block under review scrolled to the top of its
  pane. Before the changes, `cost-priced`, `cost-compared`, `cost-partial`
  and `cost-base-price` (the route part with the cost on),
  `craft-reroll-choice` (the offer with the cost off), `craft-better-route`
  and `cost-better-route` (the proposal, cost off and on), each at
  960 × 680 and 600 × 480 in both themes, 28 pictures, then `cost-compared`
  again with the offer scrolled to the top, 4 more; after them, the four
  states the changes touch again, 16. All 48 were looked at, twelve
  singly and all of them again as one sheet per state (the four pictures of a
  state side by side, laid out with Pillow), and with each the script
  read from the page every cost total's width, its box's width and its
  line count, each proposal column's box, and the page's scroll width.
- **What the pictures measured.** Every cost total, the route's and each
  proposal column's, is one line as wide as its box: 481 and 487 px at
  960 × 680, 536 and 560 px at 600 × 480 (Exile, Claude) for the route,
  440 and 452 px, then 536 and 560 px for a column. No page is wider than
  its window (scroll width 960 and 600). At 960 × 680 the proposal is
  380–450 px tall and its two columns sit side by side (440 and 452 px
  wide); at 600 × 480 they stack, the alternative's column starting 470 to
  514 px down. `node apps/crafting-helper/scripts/cost-line.mjs`, the kept
  instrument, measures the same totals and the stress total at 960, 880
  and 600 px in both themes.
- **Detector:** `impeccable detect --json apps/crafting-helper/src/craft`
  returned `[]` (exit 0), before and after the changes. A positive
  control on 2026-12-20 showed the detector flags a `.svelte` file, so
  that `[]` is a clean result: `BetterRoute.svelte` copied into a
  throwaway folder under `%TEMP%` (outside any checkout, deleted after),
  with one element injected whose inline style draws gradient text
  (`background-clip: text` over a `linear-gradient`), reported 1 finding
  (`gradient-text`, exit 2). The control's limit: a 4 px coloured
  `border-left` rule injected into the copy's `<style>` block first was
  not flagged (`[]`), so the clean result covers the patterns the
  detector reads in a `.svelte` file, not every ban. Rerun over
  `apps/crafting-helper/src/craft` after the control: `[]` (exit 0).
- **taste-skill's tools:** `lint.mjs --app` over `FractureOffer.svelte`,
  `BetterRoute.svelte`, `RoutePreview.svelte` and `CraftArea.svelte`: 0
  FAIL, 0 WARN. `inspect.mjs --app` was tried against the dev server's
  `?state=cost-better-route&theme=exile` and could not start its browser
  (`Chrome exited early, code 0`, with its own browser search and again
  with `CHROME_PATH` set to Edge), so it measured nothing; the pictures
  above stand in for it.
- **Emphasis.** The new surfaces' values (the offer's odds and target
  rows, each column's `better` line, chance, cost, uses, first step and
  the gamble's odds) were not yet rows of `ui-design.md` § "Emphasis";
  they are now, and `src/emphasis.test.ts` holds each to the primary
  token at 4.5:1 or more in both themes.

What the pictures show. Each block's answer is the line the eye lands on.
The cost block is three short lines, the amounts the heaviest text in
it. The offer reads as a gamble from its first line, `~25%` in bold
leading Rust's sentence; the target and its own share follow, the miss
in the Risk line's ink, and the routes that fracture first, each with
its Preview. In the proposal each alternative's `better` line (`More
likely: certain against ~85% to finish this route.`) sits right under
its title, and the rows line up across the columns at 960 × 680 (Chance
at 203 px in both, Cost at 251 px, First step at 343 px under Exile), so
the eye compares along a row. Nothing in the three takes the accent;
Keep and Switch are the same secondary button.

The fracture column, photographed afterwards (2026-12-20, the `findings`
item, on the launch-2 reviewer's finding that the run above never drew
it). Until then no view fixture held a proposal with a fracture
alternative, so the row-alignment sentence above covered two columns
only. `cost-better-route-fracture` is that view: the Chaos reroll on
constructed Cavalry Boots whose slam landed Fire Resistance, the cost on,
three columns (finish this route; `Fracture +#% to Fire Resistance`,
`Cheaper: about 144 against about 222 Exalted Orbs per finished item,
whichever target the orb fractures.`; another route from this item, also
cheaper). That `better` sentence was lengthened afterwards (2026-12-20,
the `findings-2` item, on the launch-3 reviewer's finding that it read as
the gained target's alone), and the pictures were not retaken: they show
the shorter sentence, and the longer one wraps within its column onto
the grid's shared Better row, so the row tops below were read with the
shorter one. The same throwaway script
and method as above, the proposal scrolled to the top, at 960 × 680 and
600 × 480 in both themes, 4 pictures, then the same four with the
fracture column scrolled to the top, 4 more; all 8 were looked at, and
with each the script read every cost total's width and line count, each
column's box, the tops of each column's rows and the page's scroll width.

- **The Fracture row and the grid's extra row.** The fracture column
  carries one row the others do not: `Fracture ~20%` in bold, then Rust's
  sentence (`that a Fracturing Orb fractures +#% to Fire Resistance;
  certain that it fractures a target.`) and its "How the odds are
  counted" detail, under First step and above the column's button. The
  other two columns keep that grid row empty, so their buttons sit level
  with the fracture column's.
- **Alignment at 960 × 680.** The three columns do not sit in one row:
  the current route and the fracture column sit side by side (440 px
  wide each under Exile, 452 px under Claude), and the third column,
  another route, wraps under the current route, the right half beside it
  left empty. Across the first two the rows line up: Better, Chance,
  Cost, Uses, First step, Fracture and the button at the same tops (166,
  194, 242, 310, 334, 382 and 450 px under Exile; 156, 182, 228, 290,
  314, 358 and 422 px under Claude). The third column's rows line up only
  with themselves, and at 960 × 680 it starts below the fold (494 px
  down under Exile, 462 px under Claude), reached by scrolling the guide.
- **Stacking at 600 × 480.** One column each, in order: the current
  route, the fracture column (starting 482 px down under Exile, 442 px
  under Claude), then the other route (849 and 767 px). By the rows' tops
  the Fracture row takes two lines under Exile (68 px down to the button)
  and one under Claude (46 px; seen so in its picture), and its detail
  stays closed until asked.
- **Nothing wider than its window.** Every cost total in the three
  columns is one line as wide as its box (440 and 452 px at 960 × 680,
  536 and 560 px at 600 × 480); the page's scroll width is the window's
  (960 and 600). The one inner box wider than itself is the grabbed
  text's own scrolling box, which scrolls by design. The kept
  instrument, `node apps/crafting-helper/scripts/cost-line.mjs`, now
  measures the new view's totals with the others: 48 pages (8 states,
  2 themes, 3 sizes), 132 totals, 0 failing.

So the row-alignment claim above holds for a fracture column beside the
current route; it does not hold across all three columns at 960 × 680,
where the third wraps under the first. That is how the grid lays out
three columns in this width today; it is recorded here for the owner's
check, not changed (the `findings` item changes no layout).

### Design health (Nielsen, 0–4)

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | The status line says a better route is proposed and where; the block is the first thing in the craft area |
| 2 | Match with the real world | 3 | "Fracture this item", "On a miss", "Finish this route", the orbs written out |
| 3 | User control and freedom | 3 | The route changes only on Switch; Keep dismisses; the offer only previews |
| 4 | Consistency and standards | 3 | The columns reuse the route part's Chance and Cost forms; their bases can differ (`per finished item` beside `per attempt`, finding 4) |
| 5 | Error prevention | 3 | The miss before any Preview; the note says before the click that a switch clears the history |
| 6 | Recognition rather than recall | 3 | Rows lined up across the columns; stacked at 600 px the comparison needs a scroll (finding 5) |
| 7 | Flexibility and efficiency | 3 | One click previews an offered route; Keep and Switch are one click |
| 8 | Aesthetic and minimalist design | 3 | The offer is five short lines and its rows; the proposal is tall, by the direction's choice (finding 6) |
| 9 | Error recovery | 3 | A refused switch says why and leaves the block (pinned by the page tests; not photographed) |
| 10 | Help and documentation | 3 | Every odds and chance has its "how it is counted" on demand, the simulator label written out |
| **Total** | | **30/40** | Good; one point up on the direction, from the offer's compact run and the lined-up rows |

`audit`, on the five technical dimensions: accessibility 3 (labelled
groups, real headings, buttons described by their column; the new values
were missing from the Emphasis table, finding 3), performance 4 (no
motion, no layout read in a loop), theming 3 (tokens throughout; Exile's
padding mirrors `steel.css`'s literal 14 × 12 px, and the short-name
switch is written in two container queries, finding 7), responsive 3 (one
line per total and no sideways scroll at both sizes; the answer below
the first screen at 600 × 480, finding 5), implementation integrity 4
(the detector and the lint clean, every word Rust's or the copy table's):
**17/20**.

### Findings and what changed

| # | Source | Severity | Finding | What changed |
|---|---|---|---|---|
| 1 | design-taste-frontend (§ 4.2, one left edge) | P2 | Under Exile the better route was padded 16 × 20 px while the columns under it are padded 14 × 12 px (`steel.css`), so its heading and its columns started 8 px right of the Current step and Item now (column left edge 40 px against 32 px, at 960 × 680 and 600 × 480). | Applied: `CraftArea.svelte` pads the block 14 × 12 px under Exile; measured again, every column starts at 32 px, the Current step's edge. Claude was already aligned (20 px). |
| 2 | design-taste-frontend (§ 7.4, one edge per row) | P3 | The offer's Preview buttons started where each route's name ended, so two rows' buttons stood on different edges (`Route 3 · chance unknown` and `Route 5 · ~75%`: 599 and 539 px in `craft-reroll-choice` at 960 × 680 under Exile). | Applied: the rows share two columns (each row a subgrid), so every button, or "previewed", starts on one edge; a name too long for its column wraps inside it. Seen in all 16 pictures after. |
| 3 | impeccable (audit, accessibility) | P2 | The new values the player compares were drawn in the primary ink, but none was a row of the Emphasis table, so `src/emphasis.test.ts` did not hold them and a later grey would pass unnoticed. | Applied: ten rows, `FractureOffer.svelte`'s `.offer-odds`, `.offer-targets .target-text` and `.target-odds`, `BetterRoute.svelte`'s `.column-better`, `.chance-line .line`, `.cost-line .line`, `.cost-line .amount`, `.uses-detail .detail`, `.column-first-step .line` and `.gamble-odds`; the test passes on them in both themes. |
| 4 | impeccable (critique, heuristic 4) | P2 | In `cost-better-route` the current column's total reads `per finished item` and the alternative's `per attempt`; side by side they invite comparing unlike amounts. | Declined: the basis words are Rust's cost words, which this workorder does not change, and each is right for its route (the alternative is certain, so its attempt is its finished item); the `better` line compares on one basis. The same finding as [review-1-0-2.md](review-1-0-2.md)'s 1.0.2 build finding 6, left to the cost spec. |
| 5 | design-taste-frontend (§ 2.2, the answer read first) | P2 | At 600 × 480 the columns stack and the alternative's `better` line, the block's answer, starts below the first screen (470–514 px down in a 480 px window), under the whole current-route column. | Left: current first is the direction's order, which the page test `proposal_shows_the_routes_side_by_side` pins; the heading already says a better route exists and the status line points to it. Naming the better route in the top sentence would be a change to Rust's `text`, for the owner to weigh at the owner check below, and then a later change. |
| 6 | impeccable (critique, heuristic 8) | P3 | At 960 × 680 the proposal takes 380–450 px of the window, so the Current step's card starts at the fold under it. | Declined: the direction's finding 1 chose one scroll for the block and the columns; the block shows only after a windfall and goes with Keep or Switch. |
| 7 | impeccable (audit, theming) | P3 | The short-name switch (408 px) is written twice, in the route's and the columns' container queries. | Declined: a container query's condition cannot read a custom property; both copies carry the same comment, and `cost-line.mjs` measures every `.cost-total` on the page, the columns' included, against the switch. |
| 8 | design-taste-frontend (§ 13, § 2.7 blank bands) | P3 | The current column's empty `better` row leaves a line's height blank under "Finish this route". | Kept: it keeps the rows lined up with the alternatives' side by side; stacked at 600 px it is a 24 px band, under the 40 px a blank band inside a block may take. |
| 9 | impeccable (critique, consistency) | P3 | Under Exile "A better route" is set in bold Alegreya Sans, not the gold Cinzel of Prefixes and Targets. | Kept after a look: it is a mode-level heading in the Current step heading's style (the item's name above the card), and `steel.css` keeps gold for the window titles and section headings; no change. |

Of these nine, three were applied (1–3), three declined (4, 6, 7), one
left (5, to the owner check) and two kept as they are (8, 9).
`ui-design.md` carries 1 (§ "Mode guiding", A better route's Where), 2 (§
"Mode planning", the fracture offer's routes) and 3 (§ "Accessibility" ›
"Emphasis"), and § "Browser preview" now names the states that carry the
offer as built (`cost-priced` and `cost-partial` carry none).

`polish`, over the whole path: the pictures after the changes show the
three blocks aligned with their neighbours in both themes at both sizes,
the cost totals on one line, nothing wider than its window; the page
tests (`npm test`'s `app`, `cost`, `emphasis` and `ui-spacing` files)
pass. No other surface, token or existing copy was changed.

## Owner check

Start the preview (`npm --prefix apps/crafting-helper run dev`) at
`?state=cost-priced`, `?state=craft-reroll-choice`,
`?state=cost-better-route` and `?state=cost-better-route-fracture` (the
proposal with a fracture column, three columns), each with `&theme=exile` and `&theme=claude`,
at the default size and at 600 × 480, and look at whether the cost total
sits on one line, the fracture offer reads as a gamble with its odds, and
the proposal's columns sit side by side with the better one said in
words and nothing switching until a button is pressed (and, at 600 × 480,
whether finding 5's scroll to the better line is acceptable).

Checked: the owner, 2026-12-21, in the browser preview of `cost-better-route-fracture`, `cost-better-route-destructive`, `cost-better-route` and `craft-better-route` (exile theme), after the follow-ups the check asked for (commits 4f3ea69e to 92de7c52: the best route first and marked, the chance as "always finishes", the least and the average to finish, the uses folded, the verdict alone): "Looks good, record it".
