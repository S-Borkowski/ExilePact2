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
