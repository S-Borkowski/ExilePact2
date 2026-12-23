# Product

<!-- impeccable:product-schema 1 -->

> The Crafting Helper's product brief, tracked. Every fact below is taken from
> this repository: [`docs/crafting-helper/ui-design.md`](../../docs/crafting-helper/ui-design.md)
> (its opening, § "Principles", § "Theme", § "Windows", § "Accessibility"),
> the guide's § "Overview" and § "Platforms and prerequisites"
> ([`docs/crafting-helper/README.md`](../../docs/crafting-helper/README.md))
> and [`theme/`](theme/). Nothing here is from Figma: the repository's theme
> and design docs are the design source. Where this brief and `ui-design.md`
> disagree, `ui-design.md` wins; there is no `DESIGN.md`, and
> `ui-design.md` with `theme/tokens.css` and `theme/exile.css` is the one
> design source.

## Platform

web

## Stack

Tauri 2 desktop app for Windows 10 and 11 (64-bit); the UI is Svelte 5 and
TypeScript rendered in the Microsoft Edge WebView2 runtime; the app's logic
is Rust (the `ch-app` and `ch-engine` crates).

## Users

Path of Exile 2 players crafting an item, between attempts: they copy the
item in the game, grab it into the app, and read the route's odds, chance
and cost to decide their next step. Or they have no item yet: they plan the
craft on a base type and look for a base to buy. While a craft is guided they glance at
the current step and whether the last try worked, then go back to the game.
The game runs in English.

## Product Purpose

Plan and guide a craft. The player grabs an item (the game's own copy,
`Ctrl+Alt+C`, then the app's hotkey `Ctrl+Alt+X` or `Ctrl+V` in the
window); the app shows the parsed item, lets the player pick the modifiers
they want with a tier floor each, previews the route the engine chose
(each step's currency, omens and odds, and the fallbacks taken because
something is blocked), and, once accepted, guides the craft one step at a
time, classifying each re-grab as a Hit, a Miss or Unexpected. With
*Show average cost* on, the route also carries its average cost, one
amount carried between the orbs (`1 Divine, 3 Chaos, 15 Exalted`). Two
further buttons open Craft of Exile
and the *Find a base on trade* panel, which builds a trade site search for
a magic base, a rare base with a fractured modifier or a base to finish the
craft, over one base type, several or any of the class. *Plan without an
item* plans the same way from a class, a base type and an item level, for an
item the player does not hold: it shows routes, chance and cost but cannot be
guided, and its main button is *Find a base on trade*. The bought base, once
grabbed, keeps the planned targets.

## Operating Context

- **Three windows.** The main window, the craft window, titled "Crafting
  Helper", resizable and in the taskbar: 960 × 680 by default, usable from
  600 × 480. Two columns from 880 px wide, one column below; the window
  itself never scrolls, only its panes do. A Settings window. A
  click-through overlay, 480 × 168, transparent and always on top, that
  never takes focus and shows the current step only while a craft is
  guided and the game's window is in front.
- **Beside the game.** The game runs in a window or borderless; the player
  reads the app between attempts, not mid-action. While guiding, the
  screen watch can read the hovered item from the game's window (Windows'
  English OCR) and advance the guide; a grab stays the fallback in every
  state.
- **Browser preview.** Outside Tauri (`npm run dev`, port 1422) each page
  renders a view fixture chosen by the query's `state`, and
  `theme=exile|claude` picks the theme; commands are logged, not acted on.

## Capabilities and Constraints

- **Rust decides, the page renders.** Each page shows the view it was sent
  (`ch:view`, `ch:app-settings`) and sends commands; it never checks a
  grab, plans a route, judges an outcome or edits a list itself. Every
  word of a decision (odds, chance, cost, reasons) is Rust's copy; the
  page places it.
- **Never colour alone.** Every state is also told by text or shape: an
  error starts with `!`, an outcome is the word Hit, Miss or Unexpected, a
  met target says "target", the guide's status is a word.
- **Refuse, never guess.** A refused grab, hotkey, list or craft command
  leaves the last good one in place and says why in a status line. Unknown
  odds read "odds unknown", an unknown chance "chance unknown", with the
  reason on demand.
- **Every number carries its label.** Odds, chance, uses and cost each sit
  beside their word (Uses, Chance, Cost), a cost names each orb by its first
  word, and a total built on an estimate or old weights says so in
  the same words as the chance. Odds, tiers, try counts and weights use
  tabular figures.
- **Emphasis.** Text the player acts on or compares (the step's
  instruction, odds and chance, uses, cost amounts, target names, the
  item's modifiers) is primary text at 500 weight or more; a label beside a
  value is secondary (`ui-design.md` § "Emphasis").
- **The clipboard and the screen are the player's.** No page reads the
  clipboard on its own; the app sends the game nothing and reads the screen
  only.
- **Network.** The app opens two outside pages from addresses held in Rust
  (Craft of Exile, the trade site's search), reads nothing back from either,
  and sends one request of its
  own, to GGG's public Currency Exchange data, besides the update check.
- **Sizes.** Usable from 600 × 480; spacing on the 4 px grid; no text
  under 12 px, Cinzel no smaller than 13 px.
- **Motion.** None beyond 120 ms transitions, and none under
  `prefers-reduced-motion`.

## Brand Commitments

- **Two themes**, chosen in Settings, Appearance: **Exile**, the default,
  and **Claude**.
  - **Exile** is the Quest Tracker's steel/masonry kit: `theme/exile.css`
    (a byte copy of the Quest Tracker's), the neutral steel nine-slice
    frame flush with every window edge, charcoal masonry behind the
    content, section panels black at 45 % with a fine steel edge, slate
    controls with a steel edge (never gold or cyan fills), a 2 px ivory
    focus ring, Cinzel 600 for titles and section headings (antique gold
    `#D0BF94` for the titles and main headings), Alegreya Sans for the
    rest. No content paints over the frame's art.
  - **Claude** is the earlier look, pixel for pixel: `theme/tokens.css`, a
    byte copy of the Quest Tracker's tokens, no frame and no masonry,
    square corners, small caps headings.
- **Original work only.** The fonts are Alegreya Sans, Alegreya Sans SC and
  Cinzel under the SIL Open Font Licence (`theme/fonts/`); the art is the
  Quest Tracker's kit and the owner's delivered files in
  `theme/materials/`. No GGG art, logos or fonts.
- Claude's tokens and fonts are the Quest Tracker's, byte for byte, so
  the apps read as one family (`ui-design.md` § "Claude").

## Evidence on Hand

- `ui-design.md`, the direction every component follows, with the craft
  window's modes, Rust-produced copy and states.
- The view fixtures in `fixtures/views/` (each one a browser preview
  state) and `fixtures/catalogue.json`.
- Earlier design reviews in `docs/crafting-helper/design/`
  (`review-direction.md`, `review-overlay.md`, `review-chance-cost.md`,
  `review-steel-masonry.md`, `review-1-0-2.md`).
- Checks: `npm run corner-safety` (frame art, overflow, text size,
  contrast under 4.5:1) and `scripts/scroll-height.mjs` (every fixture at
  960 × 680 and 600 × 480).

## Product Principles

1. The answer of each block is the line the eye lands on: what to do next,
   and how likely it is to work.
2. Rust decides, the page renders.
3. Refuse, never guess: unknown is a visible state with its reason.
4. Never colour alone; every number carries its label.
5. The overlay and the screen watch never get in the way of the game.

## Accessibility & Inclusion

Native controls throughout (button, checkbox, select, text input, list,
`details`); a visible focus ring on every control; the status line is the
one polite live region in the main window; when the mode changes, focus
moves to the new mode's first heading. Text contrast from the tokens,
checked at 4.5:1 or more by `npm run corner-safety`, including at text
200 %.
