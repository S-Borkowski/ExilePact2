# Review of the 1.0.2 screens

Crafting Helper 1.0.2 asks for the app's important text to be drawn in the
primary text colour, and adds the short odds and chance, the cost in three
currencies, the fractured-base note and the trade panel filled from the
craft. The direction the screens follow is
[`../ui-design.md`](../ui-design.md); the rule this review set is its
§ "Accessibility" › "Emphasis", whose table `src/emphasis.test.ts` reads.
This file holds two runs, in the form of
[review-chance-cost.md](review-chance-cost.md): `## Emphasis audit`, over
the screens as 1.0.1 shipped them, and `## 1.0.2 build`, over the changed
screens.

## Emphasis audit

Run: 2026-12-18, by the `ui-audit` lane of `crafting-helper-1-0-2`, with
`impeccable` 4.7.1 (`critique`, then `audit`) and `taste-skill` 2.1.5's
`design-taste-frontend` with its app-screen rules (`references/app-screens.md`:
§ 2.2 "Name the screen's one question", § 2.7 "The check", § 7.4 "Figures
and alignment", § 7.5 "Ink inside rows", § 9.3 "Colour on dark screens",
§ 13 "House rules for app screens"), in both themes (Exile, the default,
and Claude).

**DEGRADED: single-context** (one implementer session, no sub-agent tool
and no owner to ask: the critique's Assessment A and its detector run were
done one after the other, its closing questions were skipped and no
`.impeccable/critique/` snapshot was written). `impeccable context` loaded
a local `PRODUCT.md` that describes the Quest Tracker, not this app, and
no `DESIGN.md`; the brief was `ui-design.md`, the workorder's goal and the
owner's request that the important text stop being "gray on gray".

How the evidence was gathered:

- **Pictures.** `npm run dev`'s fixtures were opened in headless Microsoft
  Edge through the app's own `playwright-core` and photographed whole, in
  each theme: `craft-planning`, `craft-guiding`, `craft-fallback`,
  `craft-reroll-choice`, `craft-done`, `cost-priced`, `cost-partial`,
  `trade-picking` and `trade-fractured` (the main window at 960 or 1000 px
  wide), Settings' `cost-on` (440 px) and the overlay's `overlay-active`
  over the bright and the dark scene (480 × 168); 24 images, each looked at.
- **Every text colour rule** of the components' `<style>` blocks, `app.css`,
  `steel.css` and `settings.css` was listed with its selector (179 rules),
  and each one that draws text in the secondary or muted colour (84) was
  read against the element it colours.
- **Contrast, computed** (WCAG 2) from `theme/tokens.css` and
  `theme/exile.css`. Exile: primary #E4E6E7 is 15.6:1 on `--color-panel-bg`,
  12.1:1 on `--color-panel-raised`, 6.9:1 on `--color-row-active-bg` and
  7.6:1 on `--color-material-stone`; secondary and muted (one value there,
  #A9AFB3) are 8.8:1, 6.8:1, **3.9:1** and **4.3:1**. Claude: primary is
  13.6–15.6:1 on its panel, raised and sunken grounds, secondary 8.4–9.6:1,
  muted 5.3–6.1:1. Under Exile the ground behind the text is the well
  texture through a black veil; sampled in the pictures, it is #111416 to
  #181B1C, so the grey reads at 7.8–8.3:1 there.
- **Detector:** `impeccable detect --json` over `src/craft`, `src/overlay`,
  `src/trade`, `src/settings`, `src/components` and `src/App.svelte`
  returned `[]` (exit 0).
- **taste-skill's tools:** `lint.mjs --app apps/crafting-helper/src` ended
  `6 FAIL, 7 WARN` (finding 12); `inspect.mjs --app` was not run: it serves
  a static page, and these pages read their fixtures only through the dev
  server.

What the pictures show. The contrast is not the fault: every grey line
passes 4.5:1 on the ground it is drawn on today. The fault is that the
grey carries what the player compares. On the craft window the step's
percent, its average tries and its cost sit in the same grey as the
"Uses" line and the long basis bracket after them, and an unknown chance
in the muted grey reads as a footnote; on the trade panel the weight, the
number the list is ranked by, is grey beside a primary name; on the
overlay the odds are grey on the one row the player glances at for a
number. Under Exile, secondary and muted are one colour, so a value drawn
in either looks exactly like a label or a source line. The screens' one
question (craft window: what do I do next and how likely is it; trade
panel: which modifiers make this base rare; overlay: this step and its
chance) is answered by text drawn in the ink of its footnotes.

### Design health (Nielsen, 0–4)

| Heuristic | Score | Why |
|---|---|---|
| 1 Visibility of system status | 3 | Status line, guide word and outcome words are clear; an error's words are in the warning hue, which under Exile is close to the gold of headings. |
| 2 Match with the real world | 4 | The game's names, currencies and tiers, as the player reads them in game. |
| 3 User control | 3 | Unchanged by this audit. |
| 4 Consistency and standards | 2 | The same kind of text (a value the player compares) is primary in one place (the route chance, a target name) and grey in the next (the step odds, the weight, the overlay odds). |
| 5 Error prevention | 3 | Unchanged by this audit. |
| 6 Recognition over recall | 3 | Labels name each line; their grey is the values' grey under Exile. |
| 7 Flexibility | n/a | Not looked at. |
| 8 Aesthetic and minimalist design | 2 | Long basis brackets in the same ink as the number they explain. |
| 9 Help with errors | 3 | Errors start with `!` and say what to do. |
| 10 Help and documentation | 3 | Help lines on every field. |

### Findings and what changed

| # | Skill | Priority | Finding | Fix |
|---|---|---|---|---|
| 1 | impeccable (critique, heuristic 4) | P1 | A step's odds, average tries and cost (`StepFacts.svelte`: `.odds`, `.tries`, `.step-cost`) are drawn in the paragraph's secondary grey, the same as the "Uses" line beside them, in the route's step list and on the guide's card. | Applied: the three lines take `--color-text-primary` at 500 weight; Uses, reach and the labels stay grey. Unknown odds keep the primary colour at 400 weight: the words say "odds unknown", so the weight, not a fainter grey, sets them apart. |
| 2 | impeccable (critique, heuristic 4) | P1 | The route's average uses are secondary, an unknown chance muted and a cost without a full total secondary (`RoutePreview.svelte`), while a known chance and a full cost are primary: the same line changes ink with its value. | Applied: `.chance .line`, `.average-uses` and `.cost-line .line` are primary, at 500 weight when they hold a number; the muted and secondary overrides on the unknown chance and the partial cost are gone (the words carry it). |
| 3 | design-taste-frontend (§ 7.5, § 7.4) | P1 | On the trade panel the weight, the key number of each row and the one the search ranks by, is secondary; § 7.5 gives the identity and the key number the primary ink. | Applied: `TradeModifiers.svelte` `.weight` is primary at 500 weight; the weight's source line and the "default" tag stay muted. |
| 4 | impeccable (critique, heuristic 1) | P1 | The overlay's odds (row 3) are secondary, on the row a player reads in under a second over the game. | Applied: `Overlay.svelte` `.odds` is primary at 500 weight; a risk keeps `--color-warning` (the words carry it); the overlay's instruction now sets its primary colour itself rather than inheriting it. |
| 5 | impeccable (audit, accessibility) | P2 | Status errors (the main window's status line, Settings' Grab and Trade status lines, the trade panel's "why not" line) draw their words in the warning hue; under Exile that hue (#CAB990) sits close to the gold of the headings, so an error reads as decoration. | Applied: the words are primary at 500 weight and the `!` mark before them keeps `--error`, so the error is still told by its mark and words, and the colour still repeats it. |
| 6 | design-taste-frontend (§ 13, small labels) | P2 | The labels beside a value are muted (`.label` in the step card, the route, the step facts and the overlay: Uses, Chance, Cost, Screen, Last; the trade panel's League label), the colour of the help and source lines; the rule keeps muted for meta lines and labels in secondary. Under Exile nothing changes (one grey); under Claude the labels gain about 1.6:1 over the help lines. | Applied: those rules take `--color-text-secondary`. The Claude theme's group labels inside a section (Prefixes, Chosen), Settings' group labels and the currency picker's legend stay muted: they are the lower step of the heading pair § "Theme" sets (heading secondary, group label muted), structure rather than a label read with a value. |
| 7 | impeccable (critique, heuristic 6) | P2 | A History entry's instruction is muted, the colour of its source word, though it is the entry's content. | Applied: `History.svelte` `.instruction` is secondary; the source stays muted. |
| 8 | impeccable (critique, heuristic 6) | P3 | The target choices' "best T1" is muted, the help lines' colour, though it is a value. | Applied: `Targets.svelte` `.best` is secondary. |
| 9 | impeccable (audit, accessibility) | P2 | Under Exile the grey (#A9AFB3) falls to 3.9:1 on `--color-row-active-bg` (the pressed and selected fills) and 4.3:1 on `--color-material-stone`. No grey text is drawn on either today (the pressed Find a base on trade, the selected route and the switches were checked: their text is primary or there is none), but nothing stopped a later change from doing it. | Applied: `ui-design.md` § "Emphasis" lists every emphasised line with its surface, and `src/emphasis.test.ts` checks that each takes the primary token and that the token reaches 4.5:1 on each listed surface in both themes, with a synthetic muted rule as its negative control. |
| 10 | impeccable (audit, theming) | P2 | Under Exile, muted equals secondary, so the theme has one grey; a fainter tier would have to come from the tokens. | Declined: the tokens are byte-identical copies of the Quest Tracker's (`theme.test.ts`, `steel-kit.test.ts`) and out of this workorder's scope; emphasis is set in the component CSS by token and weight instead. |
| 11 | impeccable (critique, heuristic 8) | P2 | The step odds and the route chance carry their whole basis in brackets (sources, dates, weight sums, not-established links), two or three lines long, before the next step. | Left to the join of this workorder: 1.0.2 shows the short form (a percentage or a word) and puts the basis behind a control. |
| 12 | design-taste-frontend (`lint.mjs --app`) | P3 | 6 FAIL (`gradient`: the kit's steel buttons and radio in `steel.css`, the update download bar in `UpdatesSection.svelte`) and 7 WARN (`mono` on the grabbed text, the hotkey, the trade link; a `padStart` in a test; two kit `box-shadow`s). | Declined: the gradients and shadows are the steel/masonry kit's own art and the download bar's fill ([review-steel-masonry.md](review-steel-masonry.md)); the monospace sets literal data (item text, a key, a URL). None is emphasis. |
| 13 | impeccable (critique, heuristic 4) | P3 | A modifier's tier on the item card is secondary for the modifiers that are not targets. | Declined: a target's tier is in `--want` at 700 weight; the other tiers are context, and their grey is what makes the target's tier the one that stands out. |
| 14 | design-taste-frontend (§ 2.2) | — | The trade panel's "Search for" offers the fractured base with a "not verified on results" tag and help line. | Applied: the owner checked the search on 2026-12-18 ("it does work, just tested it"); the tag, its line, its CSS and its `aria-describedby` part are gone. |

Of these fourteen, ten were applied (1 to 9, 14), three declined (10, 12,
13) and one left to the join (11).

## 1.0.2 build

Run: 2026-12-18, by the join of `crafting-helper-1-0-2`, over the screens
the 1.0.2 pages changed: the route preview's short chance and its detail,
the cost line in three units and its breakdown, the fractured-base note,
each step's short odds and their detail (preview and guide card), the
flexible floor's label, the trade panel's "From the craft" group, and the
overlay's short odds. With `impeccable` 4.7.1 (`critique`, then `audit`)
and `taste-skill` 2.1.5's `design-taste-frontend`, app-screen rules
(`references/app-screens.md` § 2.2, § 2.7, § 7.2 "Header", § 7.4 "Figures
and alignment", § 7.5 "Ink inside rows", § 13), in both themes.

**DEGRADED: single-context** (one session with no sub-agent tool: the
critique's design review was written from the pictures first, then the
detector was run; its closing questions were skipped and no
`.impeccable/critique/` snapshot was written). `impeccable context` loaded
the same local `PRODUCT.md` as the first pass (the Quest Tracker's) and no
`DESIGN.md`; the brief was `ui-design.md` and the workorder's goal.

How the evidence was gathered:

- **Pictures.** `npm run dev`'s fixtures in headless Microsoft Edge through
  the app's `playwright-core`, the main window at 1000 px, each theme:
  `cost-fractured-base`, `cost-partial` and `craft-planning` photographed
  twice (disclosures closed, then every route disclosure opened),
  `craft-flexible`, `craft-guiding`, `trade-from-craft`, and the overlay's
  `overlay-active` over the bright scene; 20 images, each looked at, then
  taken again after the fixes.
- **Detector:** `impeccable detect --json` over `src/craft`, `src/trade`
  and `src/overlay` returned `[]` (exit 0).
- **taste-skill's lint:** `lint.mjs --app` over `RoutePreview.svelte`,
  `StepFacts.svelte` and `TradeModifiers.svelte`: 0 FAIL, 0 WARN.
  `inspect.mjs --app` was not run, for the first pass's reason (the pages
  read their fixtures only through the dev server).
- **Emphasis.** The new lines the player compares were added to
  `ui-design.md` § "Emphasis" (the cost amounts, the breakdown's share,
  the fractured-base note's target and result) and `src/emphasis.test.ts`
  holds them to the primary token at 4.5:1 or more in both themes.

What the pictures show. Each screen's one question now reads first: the
route's chance is one figure (`~75%`) beside its label, the cost is one
line whose three amounts are the heaviest text on it, and a step's odds
are a figure, not a paragraph. The detail that used to fill those lines
is one click away under each, in the caption-sized grey of a control, so
the step list is about a third shorter. The fractured-base note is its
own block under the cost, ruled off like the steps, so it reads as a
comparison rather than part of the route.

### Design health (Nielsen, 0–4)

| Heuristic | Score | Why |
|---|---|---|
| 1 Visibility of system status | 3 | The trade panel's status line says it was filled from the craft and how many picks; a partial cost says "at least" in its first word. |
| 2 Match with the real world | 4 | Orb names in full, as the game writes them. |
| 3 User control | 3 | Every detail is a native disclosure; the fill keeps an edited selection on reopen. |
| 4 Consistency and standards | 3 | Odds, chance and the fractured-base results share one short form and one disclosure pattern; the basis words ("per attempt" beside "per finished item") are Rust's and differ by route (finding 6). |
| 5 Error prevention | 3 | Unchanged. |
| 6 Recognition over recall | 3 | The flexible floor's label names the accepted tier. |
| 7 Flexibility | n/a | Not looked at. |
| 8 Aesthetic and minimalist design | 3 | The basis brackets are gone from the figures; the breakdown is a table. |
| 9 Help with errors | 3 | Unknown odds and chance say why, behind "Why … unknown". |
| 10 Help and documentation | 3 | Unchanged. |

### Findings and what changed

| # | Skill | Priority | Finding | Fix |
|---|---|---|---|---|
| 1 | impeccable (critique, heuristic 8) | P1 | The fractured-base note ran its target into its result ("fractured at T5:about 50 Exalted Orbs"): the space after the colon was dropped, because the page set it as white space at the edge of an element, which Svelte trims. | Applied: the separator is set as an expression (`{': '}`), and the same class was fixed everywhere it occurred: the cost line's `·` separators and the step facts' Targets separators (`StepFacts.svelte`, whose separator was set the same way since 1.0.1). Read back from the rendered page: "fractured at T5: about 50 Exalted Orbs · 17 Chaos Orbs · …". |
| 2 | design-taste-frontend (§ 7.2) | P2 | In the cost breakdown the Uses, Price and Share headers were left-aligned over right-aligned figures, three edges in one header row. | Applied: numeric headers take `text-align: right` and sit flush with their figures. |
| 3 | design-taste-frontend (§ 7.5) | P2 | Every breakdown cell was primary, so the row's answer (its share of the total) had no more weight than the price and uses that explain it. | Applied: the share is primary at 500; uses and price take the label's grey; the currency name stays primary at 400. The Emphasis row names `.breakdown .share`. |
| 4 | design-taste-frontend (§ 7.4, a breakdown in a narrow line) | P2 | The three amounts could wrap with a `·` left dangling at a line's end. | Applied: each separator rides inside the `nowrap` amount it introduces, so a wrapped line starts with `· 25 Chaos Orbs`; the test pins it. |
| 5 | impeccable (audit, accessibility) | P2 | The detail under the odds, the chance, the cost and the fractured-base note had to be reachable by keyboard and never by colour alone. | Applied by construction: each is a native `<details>`/`<summary>` (focusable, toggled by Enter and Space), its summary says what it opens ("How the odds are counted", "Why the chance is unknown", "Breakdown", "The other targets: 2"), and the page tests open one and check the words are Rust's. |
| 6 | impeccable (critique, heuristic 4) | P3 | The fractured-base headline can read "per attempt" under a route cost that reads "per finished item", which invites a comparison of unlike amounts. | Declined: both are Rust's words and each is right for its own route (a certain route's attempt is its finished item); changing the basis is the cost spec's call, not the page's. |
| 7 | impeccable (critique, heuristic 8) | P3 | With the cost off, the fractured-base note sits between the chance and the route's targets and steps, pushing the steps down. | Declined: the context places the note under the route's cost, where the player compares totals; it is one ruled block and its others are closed by default. |
| 8 | design-taste-frontend (§ 13, small labels) | P3 | The "From a fractured base" label repeats the caption-size label style of Recommended, Chance and Cost. | Kept: it is the same kind of label beside a value, in the label's secondary grey. |

Of these eight, five were applied (1 to 5), two declined (6, 7) and one
kept as it is (8).
