# Crafting Helper — UI Design

The Crafting Helper is an ordinary desktop window (Tauri 2, Svelte 5,
TypeScript) with a Settings window and a click-through overlay. The main
window is the craft window: the player copies an item in the game with
`Ctrl+Alt+C` and grabs it with the app's hotkey (`Ctrl+Alt+X` by default) or
`Ctrl+V` in the window; the window shows the parsed item, lets the player
pick the modifiers they want with a tier floor each, previews the route the
engine chose (each step's currency, omens and odds, and the fallbacks taken
because something is blocked), and once accepted guides the craft one step
at a time, classifying each re-grab as a hit, a miss or unexpected. While
a craft is guided, the app can also read the hovered item from the game's
window (the screen watch, `screen_watch`) and advance the guide by itself,
and a click-through overlay over the game shows the current step. A button
in every state opens Craft of Exile in the default browser, and another
opens the *Find a base on trade* panel, which builds a trade site search
for a base to start or finish a craft from (magic, rare with a fractured
modifier, or a base to finish this craft) and opens it in the browser. A
craft can also be planned without an item, from a class, a base type and an
item level. This document is the direction the components follow.

What each window does, and every command and event, is in the guide's
Command reference ([`README.md`](README.md)). The direction was critiqued
before any component existed: [`design/review-direction.md`](design/review-direction.md)
for the craft window, [`design/review-overlay.md`](design/review-overlay.md)
for the overlay, the screen watch's lines and the Settings window's
Overlay section. The chance, reroll, refused-swap, fractured-search and
cost lines of 1.0.1 were reviewed the same way before they were built:
[`design/review-chance-cost.md`](design/review-chance-cost.md).

The [proposed shared UI design system](../ui-design-system.md) explores a
future visual direction. This document's app-specific behavior and export
contracts remain authoritative; the proposal is not a shipped restyle.

## Principles

- **Rust decides, the UI renders.** The shell sends one `View` (event
  `ch:view`, command `get_view`) to the main window and the overlay, and
  one `SettingsView` (event `ch:app-settings`) to the Settings window. A
  page shows what it was sent and sends commands; it never checks a grab,
  validates a hotkey, plans a route, judges an outcome or edits a list
  itself, and waits for the next view instead of patching its copy. The
  only state a page keeps is the text of its filter fields (the target
  filter, the currency filter and the trade panel's modifier filter), as
  the waystone roller's mod filter.
- **The clipboard is the player's.** No page reads it on its own: the main
  window takes the text of a paste the player made (the paste event's
  `clipboardData`), and nothing else. There is no "Read clipboard" button.
  A paste into a text field is that field's, never a grab.
- **Never colour alone.** Every state is also told by text or shape: an
  error status starts with `!`, an available update says its version in
  words beside the green dot, the grab's source is a word ("from the
  hotkey", "from a paste"), a modifier that meets a target says "target",
  an outcome is the word Hit, Miss or Unexpected, and the guide's status is
  a word.
- **Refuse, never guess.** A refused grab, hotkey, list or craft command
  leaves the last good one in place and says why in a status line.
- **Fixed addresses, from Rust.** The app opens two outside pages, Craft
  of Exile and the trade site's search, each from an address held in Rust
  (the trade link is Rust's fixed prefix with the league and the query
  appended); a page sends a command that carries no address, and shows the
  trade link as text, never as a link it follows. Besides the update check
  (Settings, Updates), the app sends one request of its own, to GGG's
  public Currency Exchange data (`web.poecdn.com`), for one ended hour:
  when the player clicks the refresh icon beside League in Settings
  (league names only), and, with *Show average cost* on (off by default),
  once each time the helper opens (prices).
- **The overlay never gets in the way.** It does not take focus, lets
  every click through, and shows only while a craft is guided and the
  game's window is in front.
- **The screen is read, never touched.** The app sends the game nothing:
  the player takes the step and hovers the item themselves, without Alt
  (the plain tooltip is the one the app reads best). A
  read the app cannot trust changes nothing and says to grab the item,
  which stays the fallback in every state.

## Theme

Two themes, chosen in the Settings window's Appearance section (one select,
"Theme": **Exile** or **Claude**) and saved as `theme` in `settings.json`
(`exile` or `claude`). A missing, `null`, non-text or unknown saved value
loads Exile; `update_settings` takes exactly `exile` or `claude` and refuses
anything else whole. A change is saved by the debounced saver and reaches
all three windows once: the main window and the overlay through `ch:view`
(`View.theme`), the Settings window through `ch:app-settings`
(`SettingsView.theme`). Each page marks its document `data-theme` from the
view it receives (`src/theme.ts`), Exile until the first view arrives; the
browser previews take `theme=exile|claude` in the query, over the fixture's
own.

### Exile (the default)

The Quest Tracker's steel/masonry kit
([`docs/quest-tracker/design/steel-masonry-kit/`](../quest-tracker/design/steel-masonry-kit/HANDOFF.md)):

- **Tokens.** `theme/exile.css` is a byte copy of the Quest Tracker's (the
  kit palette scoped to `:root[data-theme='exile']`, the Cinzel face), and
  `src/steel-kit.test.ts` holds the copy to the original. The app's own
  Exile rules are `src/steel.css`, imported after each page's stylesheet,
  every selector scoped to `:root[data-theme='exile']`; the test holds every
  colour in them to the kit palette, the kit components' colours, black and
  white.
- **Frame.** The kit's neutral steel PNG, unchanged
  (`theme/materials/raster/frame-neutral-steel.png`), drawn by
  `src/components/MaterialFrame.svelte` as the Quest Tracker draws it: a
  nine-slice of 224 source px a side at 48 px, the centre empty, fixed to
  the window, its art meeting every window edge (flush). The main window,
  the Settings window and the overlay (while it shows a step) carry it.
- **Masonry.** The kit's charcoal masonry
  (`theme/materials/raster/masonry-charcoal.png`), one cover crop per well
  at 38 % over `#090D10`, behind the live content of each window. The
  section panels on it (the grabbed item's card, the chosen targets, the
  modifier and trade lists, the currency list, blocked for this craft, the
  current step's card)
  are black at 45 % with a fine steel edge, so the stone shows through
  them; the modifier lists keep that edge at every window width.
- **Corner safety.** No content paints over the frame's art: the content
  sits 20 px in from the sides, 14 px down and 21 px up; the title bar and
  the status line keep 10 px further in, between the corner knots; only the
  panes scroll, inside the rails. When the text is so large that the panes
  would keep under 160 px, the main window's content scrolls as a whole
  instead (`.app-body[data-scroll='whole']`), held clear of the knots. The
  Settings window's sections scroll between its title and its credit.
- **Type.** Cinzel (600) for the window titles and section headings, at
  13 px and up, in antique gold `#D0BF94` for the titles and the main
  sections' headings only; group labels in Cinzel, muted. Everything else
  in Alegreya Sans, at least 12 px; caption-sized labels (status words,
  outcome words, tags) in Alegreya Sans bold, never small caps. The grabbed
  text and the hotkey keep the system monospace; in Exile the grabbed text
  wraps and grows with its pane rather than scrolling in its own block.
- **Controls.** The kit's treatments on the existing controls: slate
  buttons with a steel edge and a fine top highlight, steel grey `#424D54`
  when primary or pressed and `#536169` when hovered (never gold or cyan
  fills); sunken slate fields and selects with the kit's chevron; the kit's
  square checkbox and pill switch; the kit's keycap; 8 px slate scrollbars;
  a 2 px ivory `#E6E5DE` focus ring drawn inside the control. A wanted
  result (a hit, a target met, done) reads ivory.
- **Overlay.** The main window's kit frame, as the Quest Tracker's overlay
  is framed (the owner's choice, 2026-11-02, over the compact frame he had
  been asked for): while a step shows, the frame and the 0.92 ground with
  the masonry well behind it fill the whole 480 × 168 window, flush with
  its edge. The rows sit inside the frame's reading inset (14 px top, 20 px
  sides, 21 px bottom), anchored to the top or the bottom as the position
  says, 18 px apart with 3 px between groups, so the seven rows of an
  active guide fit at text 100 %; the first and last rows keep a further
  10 px from each side, between the corner knots. When the rows outgrow the
  inset (large text), they scroll as a whole (`.panel[data-scroll='whole']`)
  in the well inset (16 px top, 24 px sides, 33 px bottom), clear of the
  knots, with no scrollbar (the window is click-through). The window's
  size, place and click-through are unchanged.
- **Requested art, delivered.** Five elements have no kit art: the trade
  panel's radio buttons, a compact overlay frame, the grabbed item's card,
  the route's step number plate and the update mark.
  [`design/ASSET-REQUESTS.md`](design/ASSET-REQUESTS.md) asked the owner for
  them, and the owner delivered all eight files (2026-11-02), stored as
  delivered in `theme/materials/requested/`. Exile draws them in place of
  the marked kit-palette placeholders (`data-art-placeholder="<id>"`), which
  stay as the fallback for a missing file: the radios from four 16 px SVGs
  (off, on, focus, disabled; under keyboard focus the focus ring, clear in
  the centre, is layered over the off or on base, so the selection stays
  visible, which `scripts/radio-focus.mjs` checks), the grabbed item's
  card in the card frame (32 source px to 16 px), the step number on the
  steel plate, and the update mark as a round ivory jewel. The compact
  overlay frame (`frame-overlay-compact.png`) stays delivered but is not
  drawn, superseded by the kit frame (above). `src/requested-art.ts` finds
  each file and marks the page (`theme/materials/requested/manifest.json`),
  with no code per file.
- **Checks.** `npm run corner-safety` (`scripts/corner-safety.mjs`, adapted
  from the Quest Tracker's) renders every window's preview in headless Edge
  at device scales 0.75, 1, 1.33 and 2 and at text 200 %, every scroll
  position, and fails on content over frame art, sideways overflow, a box
  never fully visible, a focus ring cut or over art, a frame not flush, text
  under 12 px, Cinzel under 13 px, faux small caps, a weight under 400, wide
  tracking or contrast under 4.5:1. `--legacy-base <ref>` compares Claude
  with a git ref pixel for pixel. The review:
  [`design/review-steel-masonry.md`](design/review-steel-masonry.md).

### Claude

Today's look, pixel for pixel. A byte-identical copy of the quest tracker's `theme/tokens.css` and
`theme/fonts/` (Alegreya Sans, Alegreya Sans SC; SIL Open Font Licence), so
the three apps read as one family. The test `theme_tokens_match_quest_tracker`
(`src/theme.test.ts`) holds the copy to the original. The pages use the
waystone roller's token mapping ([`docs/waystone-roller/ui-design.md`](../waystone-roller/ui-design.md)
§ "Theme"):

| Use | Token |
|---|---|
| Window background | `--color-panel-bg` |
| Sunken surfaces (the grabbed text, inputs, the current step, lists that scroll) | `--color-panel-sunken` |
| Dividers, borders | `--color-panel-divider`, `--color-panel-border` |
| Text | `--color-text-primary`, `-secondary`, `-muted` |
| An available update (the dot and its words) | `--color-status-available` |
| An error status's `!` mark (its words are `--color-text-primary` since 1.0.2), a Miss or Unexpected outcome's word, the "stuck" and "replan" status words | `--color-warning` |
| Focus ring (2 px), the download bar, the primary button's border | `--color-edit-accent` |
| Headings, group labels, the status word | `--font-family-caps` (small caps) |
| A section's heading (Targets, Route, History) / a group label inside it (Prefixes, Chosen) | `--color-text-secondary` / `--color-text-muted` |
| Corners | square, as the tracker |

Monospace (the grabbed text, the hotkey): the system's
`ui-monospace, "Cascadia Mono", Consolas, monospace`; no font is added.
Spacing on the 4 px grid (`--space-unit`). Odds, tiers, try counts and the
trade panel's weights use tabular figures (`font-variant-numeric: tabular-nums`) so a column of them
lines up. The Claude look draws no frame and no masonry; every Exile rule is
scoped away from it, and `npm run corner-safety -- --legacy-base <ref>`
compares it with the base tag pixel for pixel.

## Windows

### Main window

Titled "Crafting Helper", resizable, in the taskbar. **960 × 680 by
default, usable from 600 × 480** (M3's 720 × 640 and 480 × 400 grow: the
item, the target list and the route do not fit side by side in 720, and a
route of eight steps with their odds does not fit in 400; 680 high still
fits a 1366 × 768 screen with the taskbar). A column of three parts:

- **The header**: the title "Crafting Helper" in small caps, then at the
  right end the **Find a base on trade** button (§ "Find a base on
  trade"), the **Explore more crafting on Craft of Exile** button and the
  **Settings** button, which sends `open_settings`. When a check this run
  found a newer version (the view's `update_available`), the Settings
  button names it after a divider, "Settings | Update 1.3.0", with a small
  green square beside the version; its accessible name is then "Settings,
  update 1.3.0 available". Below 760 px wide the header wraps: the title
  and Settings keep the first row, and the Find a base on trade and Craft
  of Exile buttons take their own row under it, in that order.
- **The craft area**, which takes the rest of the window and shows one of
  the craft part's four modes (§ "Craft window"), or, while it is open,
  the trade panel in its place (§ "Find a base on trade").
- **The status line** last (`role="status"`, polite): the app's last
  message; an error starts with `!` and takes the error colour.

A `Ctrl+V` anywhere in the window but a text field sends `grab_text` with
the paste's text, and nothing else. The hotkey's grab and a paste are the
same grab in every mode.

### Overlay

`overlay.html`: the current step of a guided craft, over the game, so the
player reads what to do and where a hit or a miss goes without looking
away from the game. Its one question is *"what do I do now, and did the
last try work?"*; everything else (the route's steps, the fallbacks, the item, the
history, every control) stays in the main window. This direction was
critiqued before the page was built:
[`design/review-overlay.md`](design/review-overlay.md).

**The window.** Transparent, undecorated, always on top, off the taskbar,
not resizable, **480 × 168** at scale 1 (the glue writes this size to
`tauri.conf.json`). It never takes focus (it is shown with
`SW_SHOWNOACTIVATE`, and is not focusable) and lets every click and the
cursor through to the game; nothing on the page can be selected, focused
or clicked. M3's placeholder line, "Next step: shown here while a craft is
active.", is gone.

**When it shows.** While the craft is guiding, in any guide status
(Crafting, Stuck, Replan, Done), **and** the game's window is in front
(its title is `Path of Exile 2`); hidden otherwise. It hides at once when
guiding ends (End craft) and when the game is not in front: another
window, the app's own windows included, or the game minimized. Rust
decides (`view.overlay.visible`) and the shell shows or hides the window;
the page never decides it. Each change is one diagnostic line:
`overlay: shown`, `overlay: hidden (not guiding)`, `overlay: hidden (game
not in front)`.

**Where it sits.** Inside the game's client area, at the edge or corner
the player chose in Settings (`overlay_position`): `top-left`,
`top-center` (the default), `top-right`, `bottom-left`, `bottom-center`,
`bottom-right`. The window is inset 12 physical pixels from the client's
edges (12 from the top and centred across for `top-center`, and so on),
from the overlay's size as the shell reports it in physical pixels, so the
inset holds at every display scale. A client smaller than the overlay and
its insets puts it at the client's top-left corner. Rust computes the
place (a pure `ch-app` function, tested) and the shell only moves the
window; it is placed again when the client rect or the setting changes,
never on every tick, with `overlay: placed <position>`.

**The panel.** One panel of the theme, as wide as the window and only as
tall as its rows, anchored to the window's edge nearest the game's edge
(its top for the three `top-*` positions, its bottom for the `bottom-*`
ones; the view carries the position), so the inset is the panel's visible
inset and the rest of the window is empty and click-through. The ground is
`--color-panel-bg` at `--opacity-default` (0.92), the tracker's overlay
ground: no blur, no glass, no gradient. A 1 px `--color-panel-border` edge
keeps it apart from a dark scene. Over a white scene the ground blends to
`#252729` (computed), which keeps primary text at 12:1, secondary at 7.4:1,
the warning colour at 6.3:1 and muted text at 4.7:1; over black they are
higher still. So the panel reads over a bright scene and a dark one alike;
muted text is kept to the source words, and labels are secondary
(§ "Accessibility" › "Emphasis"). Square
corners, `--space-panel-pad` (8 px) above and below and `--space-row-pad`
(12 px) at the sides, so no line starts at the panel's edge over a busy
scene (the audit's finding 1), no shadow (the window has none to draw it
in). That is the Claude theme's panel; under Exile the ground and the kit's
window frame fill the whole window instead, and the rows keep the frame's
reading inset (§ "Theme", Overlay).

**The rows**, top to bottom, at most seven, each one line high and cut
with an ellipsis at its end when too long (the page never wraps a row, so
the panel never grows past 168):

1. **Header**: the guide's status word ("Crafting", "Stuck", "Replan",
   "Done") as the main window's outlined caption-size label, then "Step
   <n> · try <n>" in tabular figures (`--color-text-secondary`). No
   blueprint name: the route is the app's recipe, not the player's.
2. **Instruction**: the step's instruction as Rust sends it, which for a
   step that places a target names the currency, its omens, the side and
   the target modifiers, and for a removal step the currency (Omen of
   Whittling or Orb of Annulment, as the app decided) and the modifier it
   removes (§ "Rust-produced copy"); `--size-title` (16 px)
   at `--font-weight-title`, `--color-text-primary`: the row the eye lands
   on. The overlay has no separate targets row: the instruction carries
   them.
3. **Uses**: the label "Uses" (small caps, secondary), the currency and omen
   names, then the odds as Rust sends them, in `--color-text-primary` at
   500 weight since 1.0.2 (`~14% (9000 of 63700
   weight, pre-1.0 weights from poe2db fetched 2026-12-24)`, a reveal's
   estimate `~12% (an estimate: …)` since 0.3.0, `odds unknown: <reason>`);
   the odds lead with the percent, so an ellipsis keeps the number. No
   fallback line: it is in the main window. Since 1.0.1, on a step the
   route repeats, Rust puts the average tries right after the percent and
   before the basis (`~14%, on average 7.1 tries (9000 of 63700 weight,
   …)`), so the ellipsis cuts the basis and keeps both numbers. On a
   removal or swap that may take a target, the risk is read where the
   player acts: Rust leads the odds with its short form, `takes a target 1
   in 3; ~33% (…)`, and the row takes `--color-warning` (the words carry
   it; the colour repeats them). The overlay gains no row: the route's
   chance, the full risk and note lines and the average cost stay in the
   main window, and the panel keeps its seven rows in 168 px.
4. `On a hit: <where it goes>`, as Rust sends it.
5. `On a miss: <where it goes>`, as Rust sends it.
6. **Last**: once a change has been observed, "Last:", the outcome word
   (Hit, Miss, Unexpected; Miss and Unexpected in `--color-warning`, the
   word carries it), its source in muted words ("from the screen" or "from
   a grab") and the summary as sent, which carries no outcome word, so the
   word is said once. Before the first: "No step taken yet." in muted
   text.
7. **Screen**: the label "Screen" (small caps, secondary) and the watch line
   as Rust sends it (§ "The screen watch's line"). In
   `--color-text-secondary` while it only reports, in `--color-warning`
   when it asks the player to do something (Rust says which); the words
   say what to do either way.

Rows 1–2 and 3–5 and 6–7 are three groups, 4 px apart; rows inside a group
sit on `--line-step` (18 px), the header and the instruction on
`--line-title` (20 px).
Body text is `--size-step` (14 px); labels and the status word are
`--font-family-caps` at `--size-caption`.

**Each status:**

- **Crafting** (active): all seven rows.
- **Stuck**: the header says "Stuck"; row 3 becomes "Why:" and the first
  reason as Rust sends it, and rows 4–7 stay, so the step and both branches
  stay in view while the player fixes it in the app.
- **Replan**: header "Replan"; row 2 "End the craft in the app to plan
  again from this item."; row 3 "Why:" and the first reason; then Last.
  The branch rows and the Screen row are left out (nothing is read).
- **Done**: header "Done"; row 2 "The craft is done."; then Last. Nothing
  else.

The screen watch reads the hovered item's tooltip, and **the overlay can
cover it**: a tooltip the overlay's window overlaps is never read in part
(a hidden line would read as a lost modifier), and the Screen row says so
and names the fix, moving the overlay in Settings or grabbing the item.
The reader counts the overlay's whole window as covering, its empty part
included (it reads the window's rect, not the panel's), which is why the
window is no taller than seven rows need (about 156 px of panel in 168).
Where the game draws a
tooltip depends on where the item sits and is not established here;
`top-center` is the owner's default. In Live 1 (2026-10-29, 2560 x 1440)
the overlay showed there, at the top middle over the game, and the
crafted belt's tooltip was read with it in place; no `tooltip covered by
the overlay` line was logged, so whether `top-center` ever covers a
crafted item's tooltip, at that or another resolution, is not observed.

**Not in this version:** hiding under the game's panels (a craft is taken
with the stash and the inventory open, so it would hide the overlay
throughout), dragging or editing it in place, a scale setting, motion of
any kind (rows change in place, without a transition, so nothing moves
over the game), and exclusive fullscreen.

The page is not a live region and has no accessible role beyond its
text: the main window's status line already announces each outcome, and a
second announcement from a window the player cannot focus would repeat it.

## Craft window

The craft area of the main window. The view's craft part is always present
and in one of four modes; the page picks its layout from the mode and never
infers one from the other fields. Everything below that is in quotes as
`code` is sent by Rust (§ "Rust-produced copy"); plain quotes are the page's
own words (§ "UI-owned copy").

### Layout

From 880 px of window width the craft area is **two columns**, about 45 %
and 55 %, each scrolling on its own; below 880 px it is **one column** that
scrolls as a whole, in the order the columns list them, left first.

| Mode | Left column | Right column |
|---|---|---|
| none | The grab prompt, then *Plan without an item*, across both columns | |
| refused | The refusal, the grab prompt, *Plan without an item* and the grabbed text, across both columns | |
| planning | Item, *Plan without an item* folded away, then Targets | Blocked for this craft (a disclosure), then Route preview; the Start bar fixed at the column's foot |
| guiding | Current step (with its End bar at the foot) | Item now, then History |

At the minimum size (600 × 480, one column) planning reads Item, *Plan without
an item* (folded away), Targets, Blocked for this craft, Route preview, and the
Start bar stays fixed at the window's foot above the status line, so the action
is never scrolled away.
Guiding reads Current step, Item now, History, with the End bar fixed the
same way.

While guiding shows **a better route** (since 1.0.2, § "Mode guiding"),
that block sits above both columns and across them from 880 px, as mode
none's prompt spans them, so its routes have room side by side. It can
be taller than half the window, so while it is shown the craft area
scrolls as one, as it does below 880 px: the block, then the two columns
side by side under it, with the End bar fixed at the window's foot above
the status line. When it goes, each column scrolls on its own again.
Below 880 px it is the first block of the one column, above the Current
step. The offer to mark a missed modifier (since 1.0.4) and the last-resort
offer (since 1.0.5), of which one is up at a time, sit and scroll the same
way, under a better route when both are shown.

**The window itself never scrolls**, at any size: only the columns (or the
one column) do, and each scrolls no further than the bottom of its own
content and padding (since 0.2.0). Before, a visually hidden element
(`.visually-hidden`, `position: absolute`, with no positioned ancestor)
laid out far down a long list stood outside its pane's clipping and
stretched the page, so the window scrolled up to 2,222 px into empty
space. `.visually-hidden` is pinned to its containing block's top left
corner, and anything positioned out of the flow must either be held by a
positioned box inside its scroll pane or be pinned the same way.
`src/scroll.test.ts` pins that rule in jsdom, and
`scripts/scroll-height.mjs` measures every view fixture in headless Edge
at 960 × 680 and 600 × 480.

### Mode none: nothing grabbed

"Nothing grabbed yet. To grab an item:" and two numbered steps, "In the
game, hover the item and press `Ctrl+Alt+C`" and "Press `<hotkey>`, or press
`Ctrl+V` in this window", the hotkey taken from the view. This is M3's empty
state. Under it stands the picker below.

**Plan without an item** (`craft/PlanBase.svelte`,
`crafting-helper-imaginary-base`): a craft on an item the player does not
hold yet, chosen here rather than grabbed. A section headed "Plan without an
item", the help line "Choose a base type to plan a craft on an item you do
not hold yet, then look for that base on trade.", then:

- **Item class**, a native select: "Choose a class", then the view's classes
  (`craft.plan_base.classes`). Choosing one sends `plan_base { class, base:
  null, level }`, because Rust then lists that class's base types; nothing is
  planned yet. The select shows the view's class until the next view.
- **Base type**, once a class is chosen: a filter field "Filter base types"
  over a list of native radios in a box that scrolls past 168 px, since a
  class can have over a hundred names. The chosen name is also written above
  the filter, "Chosen: Sapphire Ring", where neither the filter nor the
  scroll hides it. With no match: "No base type matches “<text>”."
- **Item level**, a number field holding the view's level (82, the level at
  which every tier can roll), with the help line "From 1 to 100. At 82 every
  tier can roll." Empty is the default, shown as the placeholder.
- **Plan this base**, the primary button here, which sends `plan_base {
  class, base, level }`. Disabled, it says why beside it: "Choose an item
  class first.", "Choose a base type first." or "The item level is a whole
  number."

The base type and the level are the page's own until that press, which sends
one command. So an arrow key moving through the radios plans nothing on its
way, and a view that changes neither (the prices arriving, a status) leaves
both as the player set them. A level out of range is Rust's to refuse, in the
status line. Planning moves the focus to the planned item's title, as any
change of mode does.

### Mode refused: the grab cannot be planned

The heading "Can't plan this item", the reason as Rust sent it (a parse
failure, a text that is not `Ctrl+Alt+C`'s, or the engine's refusal, in
words), then the two grab steps of mode none headed "Grab another item:",
*Plan without an item* as mode none has it, and the **Grabbed text**
disclosure open (since 1.0.5 a mark in a wording the
helper does not know ends here: the reason quotes the line, says nothing is
planned on the item, and asks the player to report the line at the
repository's issues page, named in words, not as a link; the text below it
holds the line to copy): the line count and source ("27
lines, from a paste") and the text in M3's sunken monospace block, which
scrolls and is focusable so the keyboard can scroll it.

### Mode planning

**Item** (left). The item's title heads the panel (its name, else its
base type), then one line of facts:
rarity, base type, class and "item level 82" ("Rare · Sapphire Ring · Ring ·
item level 82"). The explicit modifiers follow in two labelled lists,
"Prefixes" and "Suffixes", each modifier as its lines (a hybrid modifier's
lines stay together), its tier at the right ("T3", or "—" with the
accessible name "no tier" when the data has none), and tags in words after
the lines: "fractured", "desecrated", "unrevealed", and "target" when it
meets a chosen target at or above its floor (the tag carries a check mark
shape too). Since 1.0.5 a Forgemark or Bloodmark on the item is named by a
tag too, Rust's `mark` (`Forgemark`, `Greater Forgemark`, `Perfect
Forgemark`, `Upgrading Forgemark`, `Bloodmark`), with a muted line under it
saying what the Forgemaster's Bench does with it (`The forge turns it into a
random suffix, fractured.`): the copied line alone (`Forgemark — Unscalable
Value`) does not. An item with no explicit modifier says "No explicit modifiers."
Under the lists, the **Grabbed text** disclosure, closed.

**An item nobody holds** (planned by *Plan without an item*; the view's
`planning.imaginary`) is marked in words under its facts: the tag "Planned
base", then Rust's `routes_note` ("You do not hold this item. These routes
start from a white one: a base you buy gets its own routes when you grab
it."). It has no grabbed text. The rest of planning is a grabbed item's:
targets, blocked currencies, the route, its chance and cost.

**Changing what is planned** (left, between the item and the targets). The
picker of § "Mode none" folded into a disclosure, closed. On a grabbed item
its summary is "Plan without an item" and its help line "Planning a base
replaces the item above. Targets that still fit are kept."; on an item nobody
holds, "Change the base or item level" and "Targets that still fit are
kept.", with the planned base and level filled in. *Plan this base* is a
secondary button there. While guiding there is none: the app refuses it.

**Targets** (left, under the item). The heading "Targets" and the help
line "T1 is the best tier; a floor keeps a roll at that tier or better.",
then:

- **Chosen**: the chosen targets, each on one row with its text (which
  wraps when long), its floor select and a **Remove** button ("Remove
  <modifier text>" to a screen reader), and a
  **Clear targets** button (disabled with none chosen). With none: "Pick
  the modifiers you want from the list below."
- A filter field, "Filter modifiers", which narrows the list below by text
  as the player types; the page's own state. With no match: "No modifier
  matches “<text>”."
- The choices for this base in groups, "Prefixes", "Suffixes",
  "Desecrated", since 1.0.2 "Added only by an essence or alloy" ("Added only
  by an essence" until 1.0.7; each row naming its essence or alloy) and since
  1.0.5 "Bloodforged" (below), each heading with its count of
  chosen targets ("Prefixes · 1 chosen"); a group with no choice for this
  base is left out. Each choice
  is a checkbox labelled with the modifier's text and "best T<n>" after it.
  Checking adds it with the default floor; unchecking removes it. A checked
  choice also shows its **floor select**, labelled "Floor for <modifier
  text>", whose options are Rust's: `As high as possible (T<best>)` first
  (the default), then `At least T<n>` per tier this item level reaches.
  In one column (below 880 px) the groups scroll together in a
  sunken box past 240 px, so the route under them is not a whole base's
  modifier list away.

**A Bloodforged modifier as a target** (since 1.0.5; the rule is
[the slot spec](../models/crafting-slots-spec.md) § "A Bloodforged
target"). The class's Bloodforged modifiers are the last group,
`choices.bloodforged`, drawn as the essence group is and absent for a class
that has none. Under its heading Rust's `note`, in the help line's style:
each needs a Bloodmark, which a Bloodvial leaves on a suffix once every
other target is in place and the Forgemaster's Bench turns into one of
these at random, forging is final, and choosing one turns the last resort
on for the craft. A row is the checkbox, the modifier's text and, where
another row has "best T<n>", Rust's `odds unknown`: no source counts how
often a Bloodmark becomes which, so no number stands anywhere for it. It
has one tier, so no floor select; the Chosen row and the Route panel's
target list show `odds unknown` in the floor's place. A row that cannot be
chosen is disabled as below, with the engine's reason (the item level, a
second one while one is chosen, a target of its family, a fractured
modifier on the item) before its side's. Choosing one adds to the status
line that it needs a Bloodmark and that forging is final.

**A full side's choices are disabled, not hidden** (0.1.2). Each choice
carries Rust's `disabled`: none when it can be chosen, otherwise the reason
its side has no room, `Prefixes full: 2 on the item + 1 chosen = 3 of 3`
(§ "Rust-produced copy"). Rust counts the side against the item's limit as
a rare, read from the item (its base implicit or a Contempt emotion may
raise or lower it): the chosen targets on that side, a desecrated choice on
the side its modifier belongs to, plus the item's modifiers no target names
that a route cannot take off (fractured, unrevealed). Every unchosen choice
on a side at its limit is disabled, the desecrated group's included; a
chosen one never is, so it can always be unticked, and unticking it sends
the shorter list, whose view re-enables the side. A disabled row stays
listed and filterable; its name takes the theme's muted text colour, the
row the not-allowed cursor, its checkbox is disabled, and the reason is the
row's tooltip (`title`) and the checkbox's accessible description
(`aria-describedby`, to a visually hidden copy of the text). The page adds
no words of its own.

**Prefilled targets.** A grab that enters planning arrives with the
item's own explicit prefixes and suffixes already chosen, each with its
floor at the tier it has ("At least T5" for a T5 modifier), so each is
ticked in its group, its count is in the group heading, and the item panel
tags it "target": the player only adds the new modifier. A modifier the
craft cannot keep at that tier is left unticked, without a message. After a
grab that enters planning again, the list is the targets chosen before that
still fit the new item, in their order while their side has room under its
limit, then the new item's own modifiers not already in it that still fit.
The one exception is the first successful grab after an item nobody holds:
that is the bought base, and none of its own modifiers is ticked, since they
are not what the craft was planned for. Only the planned targets that still
fit it are kept, and the status line counts the dropped ones. A refused grab
in between does not use this up, and the grab after it ticks an item's own
modifiers as before.
The list is Rust's; the page sends nothing for it, and unticking works
as for any target. An item with no explicit modifier starts with none.

Every change (check, uncheck, a floor, Remove, Clear targets) sends
`set_targets { targets: [{ mod_id, floor }] }` with the whole list, `floor`
none for "as high as possible". A refusal leaves the list as it was and
says why in the status line; a list that takes a side past its limit is
refused whole (`Prefixes over the limit: …`). When a re-grab drops targets
that do not fit the new item or its limits, the status line says how many
(Rust's words).

**Blocked for this craft** (right, above the route). A disclosure whose
summary always shows the count, "Blocked for this craft: 3", so the player
sees what the route was planned around without opening it. It is closed by
default and open when the previewed route has a fallback line or there is
no route, the two cases where the blocked list is the likely fix; the
player's own opening or closing then holds until the mode changes. Inside:
the help line "Changes here apply to this craft only; Settings keeps your
usual list." and the **currency picker** (§ "The currency picker") over the
effective list: each blocked entry is tagged "Settings" or "this craft",
and each Settings entry the player allowed for this craft is listed
unchecked under its name with the tag "allowed for this craft". Every
change sends `set_craft_blocked { blocked: [ids] }` with the whole
effective list; Settings is never changed from here.

**Route preview** (right, under the blocked list). The heading "Route",
then:

- With no target: "Pick a target to see a route." and nothing else.
- With a route: its source (the blueprint's source line, muted:
  attribution; Rust sends it without the web addresses a blueprint's
  source names, so no view carries an address). The blueprint's name is
  not shown: the route ("close the finished side, then slam the open
  one") is the app's recipe, not something the player has to read. With more than one applicable route, a select
  labelled "Route" lists every one (the view's `routes`), its option
  reading "Route <n>" and, since 1.0.1, the route's chance in Rust's short
  form after a middle dot ("Route 2 · ~34%", "Route 3 · chance unknown",
  and "· recommended" after the one the reroll recommendation names, §
  "Chance, tries and the reroll routes" below), so routes are compared
  without opening each one, with `<n>` the route's `number` from Rust (its place
  in the engine's order, from 1), in that order, the previewed one
  selected where it stands; each option's value is its blueprint id, and
  its change sends `choose_route { blueprint }`. A route keeps its number
  whichever is previewed (since 0.2.0; before, the previewed route was
  listed first as Route 1, so a route's number changed with the choice
  and choosing Route 2 could flip back to the first), and choosing the
  previewed one again sends nothing. Then what the
  craft targets: the sub-heading "Targets" and one row per chosen target,
  its text and its floor in Rust's words (the floor select's label, "At
  least T3"). The panel says what is targeted and what to do; the
  blueprint's notes (the reasoning behind the technique) are not sent and
  not shown. Then the steps as a
  numbered list (for a state-ordered route, the projection: the steps the
  craft takes if each one hits, from the item as it stands, so a step may
  come twice); each step shows its instruction (Rust's, naming the
  step's target modifiers, § "Rust-produced copy"), a "Targets" line with
  the target modifiers a hit of the step may place (left out for a step
  that places none, such as a quality or removal step; on a slam or a
  desecration tied to one side, that side's targets alone, after 1.0.7), a
  "Uses" line with
  the currency and omen names, its odds as sent (`~14% (9000 of 63700
  weight, pre-1.0 weights from poe2db fetched 2026-12-24)`, a reveal's
  estimate `~12% (an estimate: …; rests on the not-established …)` since
  0.3.0, or `odds unknown: <reason>` with the words "odds unknown" kept,
  never a blank or a dash), on a reveal that a same-side exalt follows the
  **blocker line** under the odds, labelled "Blocker" (small caps, as
  Fallback), as sent (since 0.2.0: which desecrated modifier to take if the
  target is not offered, and the exalt's chance before and after, §
  "Rust-produced copy"; null and not drawn on every other step), on a
  state-ordered essence or alloy swap whose removal may take an unrevealed desecrated
  modifier the **survival line** under the odds, labelled "Survival" (small
  caps, as Blocker), as sent (since 0.2.0: that modifier's chance of
  surviving the swap and the next step if it stays and if it goes; null and
  not drawn on every other step), and, when an earlier alternative was
  passed over, the fallback line under the label "Fallback" (small caps), as
  sent: `<used name> instead of <first alternative's name>: <names> blocked`
  (§ "Rust-produced copy" for a state-ordered step's). On a state-ordered
  route the same line says why a step was taken in place of the last
  target's desecration (0.1.2): when the item is rare with no desecrated
  modifier and one target missing, the route desecrates for it on its side
  and reveals it, and where it cannot, the step it takes instead reads
  `<used, with its omens> instead of a desecration: <reason>` (`Perfect
  Exalted Orb instead of a desecration: Omen of Sinistral Necromancy
  blocked`). No new element: the existing "Fallback" line carries it, and
  the blocked list above opens for it as for any fallback line.
- With no route: "No route reaches these targets.", then the **tier
  relaxation** when the view's `relaxation` carries one (since 0.2.0),
  then one line per
  rejected blueprint, the rejection alone in Rust's words (no blueprint
  name), in Rust's order. The blocked list above is open, so the
  player can unblock what a rejection names. The relaxation is the
  engine's one-target proposal: lowering one target's floor to the tier
  an unblocked essence, alloy or liquid emotion adds it at lets a route
  through that currency exist. It shows, above a divider line, Rust's
  text (`Lower +#% to Fire Resistance from T2 to T3: Greater Essence of
  Insulation adds it at T3, which unlocks a route.`, § "Rust-produced
  copy") and two buttons: the primary **Lower to T<b>**, which sends
  `set_targets` with the whole list and that one target's floor changed
  to `T<b>` (the view's `to`), and **Keep T<a>** (the view's `from`),
  which sends nothing and hides the proposal until the view proposes a
  different one (another target, tier or currency). Rust never proposes
  while a route exists, two targets at once or a raised floor.

**Chance, tries and the reroll routes** (since 1.0.1). Chance is always
shown: it needs no network and has no Settings row (the owner's answer of
2026-12-17). Every line below is Rust's, in the forms of § "Rust-produced
copy"; the page places them, adds the labels and judges nothing. No new
token, colour or element kind comes with them: the labels are the
Fallback label's (small caps under Claude, bold Alegreya Sans under
Exile, § "Theme"), the lines take the existing text colours and the
warning colour, and numbers use tabular figures, so both themes carry
them as they carry the Blocker and Survival lines. The order in the Route
part, top to bottom:

1. **The fractured notice**, only when the item holds a fractured modifier
   that is not a target: Rust's line saying which modifier holds which
   side's slot for good and whether the targets still fit beside it (`+10
   to Dexterity is fractured and not a target: it holds a suffix slot for
   good. Your targets still fit: 2 of the 3 suffixes.`). In
   `--color-text-secondary` while they fit; in `--color-warning`, starting
   with `!`, when they do not, and then the route part shows no route, as
   for any list that cannot be reached. The item panel's "fractured" tag
   stays as it is.
2. **The recommendation**, only when the two reroll routes of an item with
   no fractured modifier are both offered: the label "Recommended" (small
   caps, as Fallback) and Rust's sentence naming the route by its number
   and what it does, the numbers that decided it for both routes, and the
   assumption behind them (`Route 4, fracture a target first: on average
   23 currency uses per finished item, against 41 for Route 5, annul down
   to one modifier. A failed attempt counts as starting again on a like
   item.`). When either route's chance or uses are unknown the label is
   "No recommendation" and the sentence says what is missing for which
   route and gives the other's numbers. The page previews nothing on its
   own: the select is how the player takes either route, and the
   recommended one's option carries "· recommended". Never coloured: it is
   our rule, not a fact about the game, and the sentence says so by
   giving its numbers.
3. The source line and the route select, as above.
4. **The route's chance**: the label "Chance" (small caps, as Fallback)
   and Rust's line, the chance that the craft finishes with misses and
   loops counted, then the label its weakest link gives, in brackets
   (`~34% that the craft finishes, misses and loops counted (pre-1.0
   weights from poe2db fetched 2026-12-24)`). When a step's odds are
   unknown the line names that step by its number and instruction, the
   reason, and the partial total, the average uses up to the first time
   the route reaches it (`unknown: step 3, Chaos Orb for +# to maximum Life
   (prefix), has odds unknown: <reason>. Up to step 3, on average: 2 Orb
   of Annulment, 1 Fracturing Orb.`). "unknown" is a word, never a dash or
   a blank, as for a step's odds.
5. **Average uses**: under the chance, Rust's line of the average number
   of each currency and omen one attempt spends (`On average per attempt:
   8.3 Chaos Orb, 2 Orb of Annulment, 1 Fracturing Orb.`), in
   `--color-text-secondary`; left out with the chance unknown, where the
   partial total says it. The cost workorder's lines go under it, only
   with *Show average cost* on (§ "Average cost" below).
6. **The cost block**, only with *Show average cost* on: the label "Cost"
   on a line of its own, the total on its own line, the basis under it
   (since 1.0.2; the Cost line under "Short odds, the cost and the
   fractured base" below).
7. **The fracture offer** (since 1.0.2), only when the plan holds a route
   whose first step is the Fracturing Orb, then **From a fractured base**
   when the view carries it, each ruled off by the steps' divider (both
   under "Short odds, the cost and the fractured base"
   below). The item in hand comes before a base the player would have to
   buy.
8. The route's Targets and its steps, as above.

Each **step** gains, under its odds (which stay the chance of one try, in
the form they have today):

- the **average tries**, on a step the route repeats until it lands (a
  Chaos Orb reroll of the one free modifier, any step the chain returns
  to): Rust's `On average 7.1 tries.` in `--color-text-secondary`, with
  tabular figures. A step taken once, a certain step or one with unknown
  odds has none: an unknown never becomes a number.
- the **risk line**, on a removal or a swap that may take a target:
  labelled "Risk" (small caps, as Fallback), Rust's line in
  `--color-warning` with the chance in words and numbers and the targets
  it may take, then the alternative that keeps them or why this point of
  the route was chosen (`Takes a target 1 in 3: +# to maximum Life or +#%
  to Fire Resistance. Route 2 keeps them.`). The words carry it; the
  colour only repeats them. Nothing is annulled on a route without it.
- the **note line**, on a step that rests on a simulator reading or is
  refused for now: labelled "Note" (small caps, as Fallback), Rust's
  sentence with the label `simulator (Craft of Exile 2), not measured in
  game` written out (a Fracturing Orb's step: every class is taken as
  fracturable on that reading; a swap Rust refuses: what would make it
  usable). In `--color-text-secondary`.

A **swap currency that is refused** (its modifier's family is already on
the item) is never a step. Where it was the route's first choice, the
step taken instead carries the Fallback line in its existing form, the
reason Rust's; where no route is left, the refusal is one of the
rejection lines under "No route reaches these targets.", saying which
modifier blocks it, that removing that modifier first makes it usable (or
that a fractured one makes it unusable on this item for good), and the
label as a sentence of its own (`Essence of Hysteria is refused while
+15% increased Mana Regeneration Rate is on the item: they share a
family. Remove that modifier first to use it. The refusal is a simulator
reading (Craft of Exile 2), not measured in game.`).

On a **reroll route** with a fractured target, the removal steps name the
fractured modifier as staying, in the swap's existing form (`…; +23(21-25)%
to Fire Resistance is fractured and stays`), and the Chaos Orb step that
follows carries the average tries.

**A split removal** (since 1.0.1; direction added 2026-12-18, before the
build, § "Direction" of [the review](design/review-chance-cost.md)). A
removal whose possible takes leave different things behind (an
annulment that may take, or leave, a modifier sharing a family with the
swap a later step uses) is never shown as one fixed path. It is a step of
the list like any other, numbered, with its facts; the list ends with it,
and under its facts, inside its step (as built), the page draws one block
per outcome, in Rust's order:

- the **outcome line**, Rust's, saying what the removal took or left and
  how often, its share in words and numbers (`If 24(20-29)% increased Mana
  Regeneration Rate goes (1 in 2, ~50%):`, `If 24(20-29)% increased Mana
  Regeneration Rate stays (1 in 2, ~50%):`), in
  `--color-text-primary` at the step's size, tabular figures;
- then that outcome's steps, numbered on from the split (both outcomes of
  a split at step 1 start at step 2), drawn exactly as the route's steps
  (instruction, Targets, Uses, odds, average tries, risk, note), inside a
  block indented by the step marker's width with a left rule of
  `--border-width` in `--color-panel-divider`, so every step below a
  split sits visibly under the line that says how often it applies. Each
  block is its own numbered list starting at that number and labelled by
  its outcome line, so a number that repeats across two outcomes is read
  under its own condition, never as a second step with that number. The
  outcome line heads its steps: no divider is drawn above an outcome's
  first step (the second review's finding 24);
- on a swap inside an outcome, under its odds, Rust's **reach line** in
  `--color-text-secondary`: `Reached on ~50% of attempts.` (the product of
  the shares on the way to it);
- an outcome from which the route cannot finish shows Rust's reason
  instead of steps, in `--color-warning` (the words say the attempt ends
  there; the colour repeats them).

A split inside an outcome nests the same way, one more indent. Nothing
after a split reads as if it always happens: no step below it is outside
an outcome block. The precedent is the Survival line's "If it stays, …
If it goes, …" (§ "Rust-produced copy"): the same verbs, followed; it
departs from that one sentence because an outcome's route may run
several steps, each with its own odds. Guiding needs no new line: the
guide reads the item after the removal and shows the swap or the Chaos
Orb (ADR 0001). The overlay shows no outcome: it shows the current step.
No new token, colour or element kind; both themes carry the rule and the
indent as they carry the step list's dividers.

**Average cost** (`crafting-helper-1-0-cost`; shown only with *Show
average cost* on in Settings, and with it off no element of it is drawn,
not even an empty one). Rust's words, the page placing them:

- **One amount, carried between the orbs** (since 1.0.5; the rule is the
  cost spec's [§ "The cost as one carried
  amount"](../models/crafting-cost-spec.md), Rust's to work out). A cost
  is written the way coins are counted out, `1 Divine, 3 Chaos, 15
  Exalted`: whole Divine Orbs first, then whole Chaos Orbs, the rest in
  Exalted Orbs rounded to a whole one, each part its number and the orb's
  first word, a part of 0 left out (`1 Divine`). An amount that rounds to
  nothing, below half an Exalted Orb, is `less than 1 Exalted`, or for a
  partial total `at least a fraction of 1 Exalted` (a lower bound of an
  unknown cost must not read as a small one).
  It is written once: no line gives the same total a second
  time in another orb (from 1.0.2 to 1.0.4 it stood in all three). Every
  cost of the window is written so: the route's Cost line, each step's,
  the comparison of the two reroll routes, the fractured-base note's
  results, both Cost lines and the lead line of *A better route*, and
  both costs of the offers to mark a missed modifier and to mark one as a
  last resort.
- **No "about".** The words after the amount already say it is an average
  (`on average`, `per finished item`, `per attempt`, `On average, to
  finish`). `at least` stays in front of a total that leaves something out.
- **An orb left out.** The Chaos or the Divine Orb has no part when it has
  no price that hour, or was worth no more than the orb below it; the
  detail under the Cost line names it and why (`No Divine Orb amount: no
  market against the Exalted Orb in the league that hour.`, `No Divine Orb
  amount: it was worth no more than the Chaos Orb that hour.`).
- **One hour's rates.** Every amount of a view is converted at the prices
  of the one hour its stamp names, each from its own unrounded number, so
  the steps' amounts need not add up to the route's.
- **In Exalted Orbs as before**: the breakdown's prices and shares (the
  arithmetic behind the amount), the Base price field, and Settings' price
  list.
- Under the average uses, labelled "Cost" (small caps, as Fallback): the
  route's cost, per finished item with the base price counted when the
  chance is known and below certain, else per attempt (`1 Divine, 3 Chaos,
  15 Exalted per finished item`), then
  where the prices are from, as a freshness stamp in muted text: `Prices:
  Conquerors of Wraeclast, the hour to 15:00 UTC, 2026-12-17.` A partial
  total is a lower bound (`at least 3 Chaos, 6 Exalted per attempt`, `at
  least a fraction of 1 Exalted per attempt` where it rounds to nothing) and
  its detail names what it leaves out (`Not counting 1 Omen of Whittling
  (no price) and everything from step 3 (odds unknown).`). A league with no
  trades that hour, or a failed fetch, gives
  no number and one line saying so and when prices are asked for again
  (`No prices: <reason>. They are asked for again the next time the helper
  opens.`); after a league change the stamp says the prices belong to the
  old league. A total built on an estimate or on pre-1.0 weights says so
  in the same words as the chance.
- **Base price**: a number field labelled "Base price (Exalted Orbs)"
  beside the cost line, empty by default, not saved; the help line "What
  you paid for the base. Counted once per finished item." Empty counts as
  no base price, and the per-item line says it leaves the base out.
- On each step, after its average tries, Rust's `1 Chaos, 5 Exalted on
  average` in `--color-text-primary` at 500 weight (secondary before
  1.0.2); a step with an unpriced currency
  names it instead of a number.

As built (`crafting-helper-1-0-cost`, the `pages` item; the review of the
built pages is § "Cost build" of [the review](design/review-chance-cost.md)):

- The cost block sits right under the average uses (under the Chance line
  when the chance is unknown and there is no average uses line), above
  the Targets, and is drawn exactly when the view carries `prices` (the
  switch on and a request made at this open). With the switch off, or
  turned on in this run, there is no element of it.
- Its first line is labelled "Cost" (small caps, as Chance) and carries
  the route's `cost.text` in `--color-text-primary` at 500 weight with
  tabular figures; a partial total (`complete` false) is drawn the same
  way since 1.0.2 (it was `--color-text-secondary`), the words saying
  what it leaves out. With no
  route cost, the same labelled line carries the view's prices line
  instead: `No prices: <reason>. They are asked for again the next time
  the helper opens.` after a failed request or an hour with no trades, or
  Rust's `Prices: asking GGG's exchange data for the hour to <hh>:00 UTC,
  <date>.` while the request runs. So "no prices" is one line, never a
  number and never an empty block.
- Under it, the thin mark when Rust sends one (`Thinly traded in the hour:
  Perfect Chaos Orb (4 traded).`, `--color-text-secondary`), then the
  stamp, the prices line, in `--color-text-muted` (`Prices: Conquerors of
  Wraeclast, the hour to 18:00 UTC, 2026-12-17.`; after a league change
  Rust adds `(prices from <old league>; the next open asks for <new
  league>)`, and the element carries `data-league-changed`). The stamp is
  drawn only with a cost, since the "no prices" line already names the
  hour.
- The **Base price** field follows, as a row: the label "Base price
  (Exalted Orbs)" and a text field 8em wide (`inputmode="decimal"`, tabular
  figures), the help line "What you paid for the base. Counted once per
  finished item." under both, in `--color-text-muted`. It is drawn with a
  route cost or while the request runs (a price typed then counts when
  the prices come), not on a "no prices" line, where nothing would count
  it. It shows the view's `base_price` (empty with none); a change sends
  `set_base_price` with the number, or `null` when emptied, and the field
  goes back to the view's value until the next view says otherwise. The
  same value again, a negative number or no number sends nothing.
- Each step's cost is a line of `StepFacts` after the average tries, so
  the guide's card shows the current step's cost too; a step Rust gives
  no cost draws no line. The recommendation's words are Rust's; by cost,
  they say so. The overlay shows no cost in any state.

**Short odds, the cost and the fractured base** (since
1.0.2, [ADR 0004](../adr/0004-crafting-helper-short-chance-flexible-floor-three-units.md);
the review of the built pages is [review-1-0-2.md](design/review-1-0-2.md)
§ "1.0.2 build"). Every word is still Rust's; the page places it.

- **A step's odds** (`StepFacts.svelte`, so the preview's steps and the
  guide's card alike) are Rust's short form alone, `~14%`, `under 1%`,
  `certain`, `no chance` or `odds unknown` (a removal that may take a
  target keeps `takes a target 2 in 3;` before it), in
  `--color-text-primary` at 500 weight, 400 for `odds unknown`. When the
  view carries `odds_detail`, a native disclosure follows the odds: its
  summary "How the odds are counted", or "Why the odds are unknown" for
  unknown odds, in `--color-text-secondary` at caption size; open, Rust's
  detail in `--color-text-muted` (the basis, the weights' sources and
  dates, `estimate`, the reason). Closed by default, reached by Tab,
  toggled by Enter or Space.
- **The route's Chance line** is Rust's `chance_words`: the short form
  (`~75%`, `no chance`, `chance unknown`, as in the route select), but for
  a certain route `always finishes (misses are retried)`, `always finishes
  (a missed fracture still leaves room)` when a Fracturing Orb that can
  miss is followed to the end on every pick, both in one bracket (`misses
  are retried; a missed fracture still leaves room`), or `always finishes`
  when no step can miss its first try (the owner, 2026-12-20: "certain"
  read as if no step could fail; the route select's option keeps
  `certain`). Only a certain chance says `always finishes`: a route with
  a step whose miss ends the attempt (a Fracturing Orb that can fracture
  a non-target leaving a target no room, which the chance counts as the
  try failing) is below certain and shows its percent, and a chance short
  of certain that would round to `~100%` reads `over 99%` (the owner,
  2026-12-21: "when one of the step is potentially destructive ... the
  chance cant be it always finishes"). With the same
  disclosure under it: "How the chance is counted" or "Why the chance is
  unknown", holding `chance_detail` (what 1.0.1's line said after the
  figure: the label of its weakest link, or the unknown step, its reason
  and the partial uses).
- **The Cost line**: the total sits on its own line (since 1.0.2,
  `crafting-helper-1-0-2-fracture`; before, the label, the total and the
  basis shared one line, and the amounts could wrap onto a second one).
  Three lines, which read in order say what `cost.text` says, word for
  word:
  - the label "Cost" (small caps, as Chance) on a line of its own, in
    `--color-text-secondary`;
  - the **total line**: Rust's `at least` for a partial total in 400
    weight, then `cost.amounts`, the parts of the one carried amount
    (§ "Average cost" above) in the order Divine, Chaos, Exalted, each a
    `.amount` span, value at 600 and the orb's first word at 500, all
    `--color-text-primary` with tabular figures, the comma riding with the
    amount before it. This line never wraps and never overflows its pane,
    in both themes, at 960 × 680, 880 × 680 (the narrowest two-column
    layout) and 600 × 480, with the stress total `at least 1,250,000
    Divine, 12,500 Chaos, 1,250 Exalted` too (`scripts/cost-line.mjs`
    measures both). The container query that shortened the orbs' names in
    a narrow block (1.0.2 to 1.0.4) went with the full names. An
    orb icon instead of the word is not built: it needs original
    art (the owner's answer of 2026-12-20);
  - the basis (`per finished item`, `per attempt`) at 400 in
    `--color-text-secondary`, on the line under the total.

  Without amounts (`cost.text` alone: why there is no number, or the hour
  being asked for) the line under the label is prose and wraps as before.
  Under the basis a disclosure "Breakdown"
  opens a table, headed Currency, Uses, Price and Share (the numeric
  headers right-aligned over their figures): each row the currency or
  omen in primary ink, its uses and price in `--color-text-secondary`,
  its share in primary at 500, tabular figures; then each of Rust's
  `detail` lines (what a partial total leaves out, an orb the amount
  leaves out and why, the chance's label), and the thin mark. The stamp and the Base
  price field follow as before.
- **From a fractured base**, a block under the cost block (under the
  Chance and average uses with the cost off), ruled off by the steps'
  divider, drawn only when the view carries `fractured_base` (planning,
  with a route, an item with no fractured modifier). The label "From a
  fractured base" (small caps, as Cost), then the headline: Rust's text
  (`From a base with #% increased Flask Mana Recovery rate fractured at
  T5`) in primary, `: ` in secondary, its result (the cost as one
  carried amount, the short chance, or `no route`) in primary at 500. Then a
  disclosure "The other targets: <n>" listing the others the same way
  ("Each target: <n>" when there is no headline), and Rust's note (`Not
  counted: the fractured base's price, and the annulments to clear an
  item down to it.`) in `--color-text-secondary`. A group with
  `aria-labelledby` its label.
- **The fracture offer** (since 1.0.2, `crafting-helper-1-0-2-fracture`),
  a block drawn only when the view carries `fracture_offer`: in planning,
  when the engine's plan for the item holds a route whose first step is
  the Fracturing Orb (a rare with no fractured modifier, four modifiers
  the orb can fracture and a target among them, the orb not blocked, the
  targets fitting). The page never works that out itself. It sits under
  the cost block (under the Chance and average uses with the cost off)
  and above From a fractured base, ruled off by the steps' divider as
  that note is. It is an offer of a gamble and reads as one, top to
  bottom:
  - the label "Fracture this item" (small caps, as Chance);
  - the answer line: Rust's `odds` in the short form (`~50%`, `certain`,
    `odds unknown`) in `--color-text-primary` at 600 with tabular
    figures (400 for `odds unknown`), then Rust's `text` at 400 in the
    same ink (`~50% that a Fracturing Orb fractures a target: 2 of the 4
    modifiers it can fracture are targets, each as likely.`);
  - the targets among them (`targets`), one inline run that wraps
    between entries, never inside one while the pane is wide enough for
    it (an entry wider than the whole pane, a long modifier at text 200 %,
    wraps inside its own box, its share never split): each entry its text in primary at
    500 and its own share, Rust's short form, tabular, the next entry's
    `·` riding with it as the cost amounts' does (`+#% to Fire
    Resistance ~25% · +# to Armour ~25%`). One run rather than a row
    each, because the Route part already scrolls before its steps at 960
    × 680;
  - Rust's `miss` (`On a miss: +10 to Dexterity or +#% to Cold Resistance
    is fractured instead, for good, and holds its slot.`) in
    `--color-warning`, as the Risk line is: a miss cannot be undone. The
    words carry it; the colour only repeats them. Not drawn when every
    modifier the orb can fracture is a target;
  - the disclosure "How the odds are counted" ("Why the odds are
    unknown" when Rust gives the odds as unknown, which no item reaches
    for the orb since 1.0.3: the Mark of the Abyssal Lord counts like any
    other modifier), closed by default, as
    a step's: open, Rust's `detail` in `--color-text-muted`, which says
    each pick is taken as equally likely and that this is `simulator
    (Craft of Exile 2), not measured in game`, and what the orb's pool
    leaves out and how that is known;
  - one row per route in `routes` (the routes whose first step is the
    fracture, in their route-number order): "Route <n> · <chance>", the
    route select's own words, then a secondary button **Preview Route
    <n>**, which sends the existing `choose_route { blueprint }`; the
    route already previewed shows the muted word "previewed" in place of
    the button. The rows share two columns, so every button (or
    "previewed") starts on one left edge however long the route's chance
    reads (the build review's finding 2); a name too long for its column
    wraps inside it. No new command. After the click focus moves to the
    route select, which now holds that route, and the status line says
    `Route chosen.` as it does for the select.

  The offer changes nothing else: which route is previewed first, the
  ranking, the recommendation, the fractured notice and the fractured-base
  note are as without it. It takes no accent and no "recommended" mark,
  because it is a gamble, not our recommendation. A group with
  `aria-labelledby` its label; the keyboard reaches its disclosure, then
  each Preview button, in reading order.
- **The floor select's** "As high as possible" option carries Rust's
  label, which since 1.0.2 names a tier a guaranteed currency lowers it
  to: `As high as possible (T2, T3 accepted)`.

**The Start bar** (fixed at the right column's foot). On an item nobody holds
its primary button is **Find a base on trade**, which opens the trade panel as
the header's button does, and **Start crafting** stands after it as a
secondary button, always disabled beside Rust's `start_off` ("There is no item
to guide yet: buy the base, then grab it."). On a grabbed item: the primary
button **Start crafting**, which sends `accept_craft {}`, enabled only when the
view's `can_accept` is true; while it is disabled, a line beside it says
why ("Pick a target first." with no target, "No route to start." with no
route).

### Mode guiding

**Current step** (left). The item's title heads it, as the Item panel
titles it (its name, else its base type), with the guide's status as a
word beside it: "Crafting" (active), "Stuck", "Replan" or "Done". The
blueprint's name is not shown here or anywhere in the guide. Then, once a
change has been observed, the **last outcome** line, where the player's
eyes already are after a re-grab: "Last:" and the newest History entry's
outcome word, its source ("from the screen" or "from a grab", muted) and
summary (the page shows that entry; it judges nothing). The summary
carries no outcome word of its own, so the word is said once. Then, for
active and stuck, a sunken card with:

- "Step <n>" and the try count ("try 2"); the instruction, larger than the
  body text, which names the step's target modifiers, or for a removal
  step the currency and the modifier it removes (a whittle-or-annul step
  of a listed route names Omen of Whittling or Orb of Annulment, as the app
  decided from the modifier levels, § "Rust-produced copy"); the "Targets" line
  (the target modifiers a hit may place, as in the route's step list); the
  "Uses" line; the odds as sent; the blocker line when the current step
  is a reveal that a same-side exalt follows (as in the route's step
  list; the overlay does not show it); the survival line when the
  current step is an essence or alloy swap that may take an unrevealed
  desecrated modifier (as in the route's step list; the overlay does not
  show it); the fallback line when there is one. Since 1.0.1, as in the
  route's step list: the average tries under the odds on a step the route
  repeats, beside the card's own "try <n>", so the player sees how far
  into an average run of the step this try is; the risk line before a
  removal or swap that may take a target; the note line; and, with *Show
  average cost* on, the step's average cost. The route's chance and the
  reroll recommendation are planning's and are not repeated here.
  In a state-ordered route the engine picks each step from the item, so
  "Step <n>" counts the steps in the order this craft takes them, not
  their place in the blueprint or the preview: the first is 1, a step taken
  again right after itself keeps its number (the try count goes up), and
  any other step is the next number. A History entry keeps the number its
  step had when it was shown.
- The two branch lines as sent: `On a hit: <where it goes>` and `On a miss:
  <where it goes>`, where Rust names the next step by its instruction or
  says this step again, start over, give the item up, or the craft is done
  (a state-ordered route's lines: § "Rust-produced copy").
- The **watch line**: the label "Screen" (small caps, secondary) and the
  screen watch's line as Rust sends it (§ "The screen watch's line"), in
  `--color-text-secondary` while it only reports and `--color-warning`
  when it asks the player to act. It is the same line the overlay's Screen
  row shows, so the two never disagree.
- The prompt "Take this step in the game, copy the item with `Ctrl+Alt+C`,
  then press `<hotkey>` or `Ctrl+V` here." It stays in every watch state:
  the grab is the fallback the watch line points to.

When stuck or replan, the reasons follow as a list under "Why:"; replan
adds "End the craft to plan again from this item." Done replaces the card
with "The craft is done." and the last summary.

**A better route** (since 1.0.2, `crafting-helper-1-0-2-fracture`; the
rule is [the slot spec](../models/crafting-slots-spec.md) § "A better
route while guiding"). Drawn only when the view carries `proposal`: after
a hit or a miss gained a target the step was not aiming at (or the harder
of the targets it aimed at), and a route from the item as it now is would
be more likely or cheaper than finishing this one. Rust decides all of
it; the page keeps no state about it and judges nothing.

- **Where.** Above the Current step and Item now, across both columns
  from 880 px; below 880 px the first block of the one column (§
  "Layout"). A group, `aria-labelledby` its heading, set off from the
  columns by the steps' divider under it, and padded as the columns are
  in each theme (under Exile 14 px by 12 px, as `steel.css` pads them), so
  its text keeps the columns' left edge (the build review's finding 1).
- **Top.** The heading "A better route" (as the panel headings, at the
  Current step heading's level; each column's heading one level below),
  then Rust's `lead` in primary at 500, the answer first (since the
  owner's 2026-12-20 "it's not obvious which route is the better one"):
  `Best: Another route from this item, 3 Chaos, 1 Exalted against 1 Divine,
  7 Chaos, 1 Exalted per finished item.` when the alternatives are ranked by cost,
  `Best: <title>, always finishes, against ~85% to finish this route.`
  when by chance (`<p>, against this route, which always finishes` when
  the current route does); then Rust's `text` in primary (`+#% to Fire Resistance (T3)
  landed, and this step was not aiming at it.`), why a proposal appeared.
  The view's `gained` is not drawn on its own: the sentence names it, and
  the Item now panel tags it "target".
- **The columns**, side by side: the current route first, then each
  alternative in Rust's order, the best first (the slot spec's § "A
  better route while guiding", The best first: by cost per finished item
  when the cost is on, every alternative has one and one is cheaper than
  finishing the route, else by chance), two or three in all. Every column
  holds the same rows in the same order, lined up across the columns (a
  grid whose rows the columns share), so the eye compares along a row:
  1. its `title` as the column's heading (`Finish this route`, `Fracture
     +#% to Fire Resistance`, `Another route from this item`); on the
     first alternative alone, Rust's `mark` after the heading as a word
     tag (the app's `.tag`: a caption-size word in a thin neutral border,
     never the accent), `Cheapest`, `Cheapest, less likely` or `Most
     likely`, outside the heading so the heading stays the title;
  2. for an alternative, Rust's `better` in primary at 500, the verdict
     alone (`More likely`, `Cheaper` or `More likely and cheaper`; the
     owner, 2026-12-21: not "the whole odyssey", the numbers being the
     Chance and Cost rows'): why it is better, in
     words, never by colour or a mark alone. The current column holds
     Rust's `current_line`, `The route you are on.`, in secondary at 400
     (the owner, 2026-12-21: the empty row read as a gap under its
     title);
  3. "Chance" and Rust's `chance_words` in primary at 600, tabular (the
     short form, but `always finishes` and why for a certain route, as
     the route's Chance line; a route whose miss can end the attempt
     shows its percent), with the
     disclosure "How the chance is counted" ("Why the chance is unknown")
     holding `chance_detail`;
  4. with *Show average cost* on, "Cost" and two labelled lines (the
     owner, 2026-12-20: a lone total with `per try` under it read as the
     price of one try with no average beside it): `least` then, a
     unit's space below, `to_finish`. Each line's `label` and a colon
     (`If every step lands first time:`, `On average, to finish:`) in the
     row labels' style, on
     a line of its own above its total; the total one carried amount
     as planning's Cost line has it, which never wraps and never overflows
     its column; no basis under it. The first is the least
     it can cost (the owner, 2026-12-21: "so player can see whats the
     minimum he will have to pay and what on average it will cost if he
     didnt get lucky on first try"): one pass down the route with every
     step landing on its first use, `If every step lands first time:
     3 Exalted`; then `On average, to finish: 3 Chaos, 1 Exalted`, misses,
     retries and
     restarts counted. Wherever a step can miss the first is the lower,
     a certain route's too; equal only when no step can miss. Both lines
     are amounts, `at least` when something on the
     path has no price; only a route that never finishes has words, `On
     average, to finish: never, this route does not finish`. The panel
     shows no per-attempt figure. With no number, the
     column's `cost.text` in their place. No Breakdown here: the note
     below says what is left out. With the cost off the row stays in
     every column (the owner, 2026-12-21, read its absence as the price
     missing): "Cost" and, under it in the labels' grey at caption size,
     Rust's `cost_off`, `Off. Turn on Show average cost in Settings to see
     the least it can cost and the average to finish.`, once per column so each row
     reads on its own;
  5. the average uses, folded: a disclosure closed by default (the
     owner, 2026-12-21: "the list can get quite long"), its summary
     `Average uses, <uses_basis>` (`Average uses, to finish`: one
     attempt's uses over the chance, as the cost to finish counts them)
     in the summaries' style; opened, each of Rust's `average_uses` on a
     line of its own, its `count` at 600 then its `name` (`11 Perfect
     Exalted Orb`), in primary. Opened, the row grows in that column and
     the shared rows below it with it;
  6. "First step" and Rust's `first_step`, the instruction the column
     would take next, in primary at 400 (the 500 and 600 weights stay
     with the `better` line, the chance and the amounts, the figures
     compared);
  7. in a fracture column, "Fracture" and the gamble: Rust's `odds` (the
     chance the orb fractures the gained target) in primary at 600, then
     its `text` (`~25% that a Fracturing Orb fractures +#% to Fire
     Resistance; ~50% that it fractures a target.`), and the disclosure
     "How the odds are counted" holding its `detail` (`simulator (Craft of
     Exile 2), not measured in game`, what the orb's pool leaves out);
  8. the column's control: in the current column the secondary button
     **Keep this route**, which sends `keep_route {}`; in each
     alternative the secondary button **Switch to this route**, which
     sends `switch_route { blueprint }` with that column's blueprint.
     Each button is described by its column's title, the best
     alternative's by its title and its mark. Neither is the
     primary button and nothing in the block takes the accent: the app
     proposes, the player chooses. With a fracture column, the other
     columns' Fracture row is empty, so their buttons stay level with
     the fracture column's, a gap above them as tall as the gamble.
- **Bottom.** Rust's `note` in `--color-text-secondary` (`Not counted:
  the item's base price, already paid. A failed attempt counts as
  starting again on a like item. The route changes only if you choose;
  switching clears this craft's history.`).
- **When the columns do not fit side by side.** A column is never
  narrower than its own cost total on one line;
  when the block cannot hold the columns side by side they wrap onto
  rows, in the same order, current first, each keeping its rows in the
  same order. At 600 × 480 that is one column per row. Nothing scrolls
  sideways.
- **Announcement and focus.** The block does not take focus when it
  appears: the player is usually in the game, and focus moving on a view
  would take keys from whatever they were doing. The status line, the
  one polite live region, announces it: Rust's status after such an
  outcome ends with `A better route is proposed in the helper's
  window.`, which also tells an overlay user, since the overlay shows
  nothing of it. The keyboard order is the reading order, column by
  column, current first: each column's disclosures, then its button.
  **Keep this route** dismisses the block and moves focus to the Current
  step's heading. **Switch to this route** starts that route on the item
  as it now is, the history cleared (Rust's status: `Route switched:
  <title>. This craft's history is cleared.`), and moves focus to the
  Current step's heading, as a mode change does. A refused switch (`!
  Can't switch route: <reason>.`) leaves the craft and the block as they
  were, focus on the button.
- **What clears it.** Keep this route; the next kept outcome, which
  replaces it when it raises another and clears it otherwise; a switch;
  End craft. The guide's route never changes any other way. The overlay
  shows nothing of it.

**The offer to mark a missed modifier** (since 1.0.4,
`crafting-helper-marks`; the rule is
[the slot spec](../models/crafting-slots-spec.md) § "Marks as recovery").
Drawn only when the view carries `mark_offer`: after a hit or a miss left
the item with a missed desecrated or crafted modifier that the guide's
route could turn into a Forgemark next (since 1.0.5; a Bloodmark until
then, and since then only with every Forgemark that fits blocked), if the
craft's marks switch were
on. The switch is off when a craft starts, is the craft's alone, and has
no other control. Rust decides all of it; the page keeps no state about
it and judges nothing. The words are Rust's, and no line of the app's says
a bare "the mark": it is a Forgemark, by its grade where the currency that
leaves it is named (`a Greater Forgemark`), or a Bloodmark, never the Mark
of the Abyssal Lord.

- **Where.** In *A better route*'s place and padding, across both columns
  from 880 px, the first block of the one column below it; the craft area
  scrolls as one while it is shown, as with *A better route*. With both
  shown, *A better route* first, a divider, then this.
- **One question, not columns.** The player decides one thing, whether to
  spend a currency and go on, so it is a group of short labelled lines and one
  row of two buttons, not a grid of cards. `aria-labelledby` its heading,
  "Mark the missed modifier" (the verb), at *A better route*'s heading
  level and size.
- **The lines**, in this order, each a label (the row labels' style) and
  Rust's words in primary at 400, the first without a label at 500 as the
  answer:
  1. `lead`: what is marked and with which currency (`Auric Gold turns
     10(8-12)% increased Cooldown Recovery Rate into a Greater Forgemark.`);
  2. "Frees" and `frees`: what comes free, and that the slot does not
     (`The item's one desecrated place, so a bone fits again. The
     Forgemark keeps the suffix slot.`);
  3. "Then" and `retry`: the instruction of the step that uses the freed
     place;
  4. "Risk" and `risks`: each later step of that route, every step a hit,
     that could take the Forgemark, by what it uses, with its chance in
     words and numbers and its labels; or `If every step hits, no later step
     can take the Forgemark. A step after a miss might, and says so when it
     comes.` in primary. A chance takes the warning colour, as a step's Risk line
     does; the words carry it;
  5. "Last" and `last`: the bench;
  6. "Final" and `warning` (since 1.0.5; before, a part of `last`), in the
     warning colour as a forge step's: the modifier is gone the moment it is
     marked, what it becomes, and that forging finishes every mark at once,
     fractures each result and leaves nothing on the item that can be marked;
  7. "Cost": with *Show average cost* on, two entries, `marked` (`With the
     Forgemark:`) then `kept` (`This route without it:`), each Rust's
     label on a line of its own above its cost, both to finish from the
     item now as one carried amount, in *A better route*'s Cost style; under
     each a disclosure, "What it counts", with Rust's lines: the base left
     out, each currency with no price by name, that the bench is not
     counted, and the chance's label. A partial total says `at least`; a
     route with no number says why in words. With the prices not read, the
     prices' line. With the setting off, Rust's `cost_off`, as there.
- **The one control.** **Mark it and go on**, a secondary button that
  sends `switch_route { blueprint }` with the block's `blueprint`, the
  guide's own: with the offer shown that turns the marks switch on for
  this craft and plans again from the item as it is, as *Switch to this
  route* does (the history cleared; Rust's status: `Marking missed
  modifiers is on for this craft. This craft's history is cleared.`). Beside it **Keep this
  route**, which sends `keep_route {}` and dismisses what is offered,
  a better route shown with it included. Both are described by the heading.
  Nothing takes the accent.
- **Bottom.** Rust's `note` in `--color-text-secondary`: that nothing is
  marked unless the player chooses, that the choice holds for this craft
  only, and that taking it clears the history.
- **Announcement and focus.** As *A better route*: no focus when it
  appears; the status line after the outcome ends with `A Forgemark is
  offered in the helper's window.`; after either button the focus moves to
  the Current step's heading; a refusal leaves everything as it was, focus
  on the button.
- **What clears it.** Either button; the next kept outcome, which replaces
  or clears it; a switch; End craft. The overlay shows nothing of it.

**The last-resort offer** (since 1.0.5; the rule is
[the slot spec](../models/crafting-slots-spec.md) § "The last-resort
mark"). Drawn only when the view carries `last_resort_offer`: after a hit or
a miss left the item with no safe way on (a target missing, its side full, a
removal that could take a target next), where the craft's last-resort
switch would mark an unwanted modifier and leave the target to the forge.
The switch is a second one, off when a craft starts, the craft's alone; a
Bloodforged target starts the craft with it on. The same block as the offer
above, in its place, with its buttons, focus, announcement and clearing;
one of the two is up at a time, the missed modifier's first, since that one
frees a place and this one stakes the craft. What differs:

- **The heading**: "Mark a modifier as a last resort".
- **The lines**: `lead` (`Eternal Gold turns +90(80-107) to Evasion Rating
  into a Perfect Forgemark.`); "Chance" and `chance`, at 500 (`~6.6% that the
  forge turns it into +# to Accuracy Rating at tier 3 or better.`, or `odds
  unknown whether …`), with `chance_detail` in a disclosure under it, the
  step odds' own ("How the odds are counted", "Why the odds are unknown");
  "Miss" and `miss`, in the warning colour (`Any other result is fractured
  and holds the prefix slot for good, and the craft has failed.`); "Final"
  and `warning`; "Cost" as above, `With the Forgemark:` beside `This route
  without it:`.
- **Accepting** turns the last-resort switch on for this craft and plans
  again from the item (Rust's status: `Last resort is on for this craft.
  This craft's history is cleared.`). Its mark step is then the current one.
- **The status line** after the outcome ends with `A last-resort Forgemark
  is offered in the helper's window.`
- **Not offered** while the route it would lead to does not finish from the
  item, since accepting would leave the craft with no route, or finishes but,
  planned afresh, begins with another step. `diag.log` says which of the two.

**A step beside a Forgemark or Bloodmark** (since 1.0.4), in the step's
facts wherever a step is shown, all of it Rust's:

- a step before the forge whose removal can take one: a second "Risk"
  line, `mark_loss`, in the warning colour (`May take the Forgemark 1 in 4
  (~25%): <what it counts, with its labels>. If it goes, its slot is free
  again and the craft goes on.`; `May take the Forgemark, odds unknown:
  <reason>.`);
- the forge step: "Final" and the engine's warning in the warning colour,
  then "Outcome" and one line per Forgemark or Bloodmark on the item
  (`Bloodmark on a suffix (Bloodvial of Rithva): odds unknown: <reason>.`;
  for a Forgemark the number of modifiers it may become, the likeliest
  with their chances, and what they rest on). Where a target waits for the
  forge (since 1.0.5) the step names it under "Targets", its odds are the
  forge's chance of it, and the warning and the miss line both say that a
  miss ends the craft;
- since 1.0.5 a step that leaves a Forgemark or Bloodmark: "Final" and
  `mark_warning`, in the warning colour, the words of its offer;
- since 1.0.5 a last-resort mark step, before its "Final": "Chance" and
  "Miss" as in the offer, the chance's detail on demand. Its own odds are
  `certain`: the currency always leaves the Forgemark;
- a mark step and the forge step say in their instruction to grab the item
  after them, since the watch cannot read one (§ "The screen watch's
  line").

The overlay shows the step's instruction, uses and odds, and none of the
other lines.

**The End bar** (fixed at the left column's foot): **End craft**, which
sends `end_craft {}` in any status and returns to planning on the latest
item with the targets and this craft's blocked changes kept and the
history cleared. In done and replan it is the primary button and acts at
once. In active and stuck, where it would throw away a craft in progress,
it is a secondary button that first asks in place, without a dialog: "End
this craft? Its history is cleared." with **End craft** (sends the
command) and **Keep crafting** (closes the question; focus returns to the
first button). A view that changes the mode closes the question.

**Item now** (right): the item panel of planning, for the item as last
grabbed, with the same "target" tags.

**History** (right, under the item): "History", then an ordered list,
oldest first, one entry per observed change: "Step <n>", the instruction
(secondary), the outcome as a word ("Hit", "Miss", "Unexpected"; Miss and
Unexpected take the warning colour, the word carries it), set as an
outlined caption-size label like the guide's status word (the "Last:" line
sets it the same way), the entry's **source** in muted words after it,
"from the screen" or "from a grab" (the view's source for the entry; the
page maps it to these words and judges nothing), and the summary
as sent, which carries no outcome word (the label before it says it once)
and names the targets gained or lost with their tier, a below-floor roll,
or the reasons.
With none yet: "No step taken yet." The history is not a live region; the
status line announces each outcome.

A grab while guiding is the step's result; a grab of the same item as the
step was shown on, or of text that is not a plannable item, changes nothing
and the status line says why (Rust's words). With the screen watch on, the
player can skip the grab: after the step, hovering the item lets the app
read it, and a hit or a miss read twice alike is kept as a grab's would be
(a History entry from the screen, the item now replaced). A change the
guide did not expect is **not** kept from the screen: the guide and the
item stay, and the status line and the watch line say to grab the item to
check. A grab always wins over a read in flight. A grab of the item a
screen read already gave (same rarity and explicit modifiers) is not a new
outcome: `craft: grab matches the screen`, and the grabbed text replaces
the read item.

### The screen watch's line

One line, Rust's copy, the same in the guiding card and the overlay's
Screen row: what the watch sees and what to do. Each form names the next
action in words, and the ones that ask the player to act are marked by
Rust to take the warning colour. Rust's words; the
`ch-app` tests pin each form.

| The watch | The line | Warning colour |
|---|---|---|
| Reading, no tooltip | `Watching: after the step, hover the item in the game.` | |
| The item unchanged | `Watching: the item has not changed yet.` | |
| Another item hovered | `Watching: that is another item; hover the one you are crafting.` | |
| A change, read once | `Checking the change: keep hovering the item.` | |
| Unreadable | `Can't read the item (<reason>): hover it without Alt, or grab it.` | yes |
| Unreadable because of the item itself | `Can't read the item (<reason>): grab the item after each step.` | yes |
| The item holds a Forgemark or Bloodmark, or the step leaves or finishes one (since 1.0.4): before any tooltip, and for one it cannot read | `Can't read the item (a Forgemark or Bloodmark): grab the item after each step.` | yes |
| Under the overlay | `The overlay covers the item: move it in Settings, or grab the item.` | yes |
| An unexpected change | `The item changed in a way the guide did not expect: grab it to check.` | yes |
| 10 black copies in a row | `Can't copy the game's window: grab the item after each step.` | yes |
| No English OCR | `Can't read the screen (no English OCR): grab the item after each step.` | yes |
| The game's window call fails | `Can't read the screen (<call> failed): grab the item after each step.`, in place of the paused lines | yes |
| A copy or the OCR call fails | `Can't read the screen (<call> failed): grab the item after each step.` | yes |
| `screen_watch` off | `Screen reading is off: grab the item after each step.` | |
| No screen backend | `Screen reading is not available: grab the item after each step.` | |
| The game not in front | `Paused: the game is not in front.` | |
| The game minimized | `Paused: the game is minimized.` | |
| Stuck | `Paused: the guide is stuck.` | |
| Replan or done | none: the row and the line are left out | |

`<reason>` is the matcher's reason in words: `a line it does not know`,
`two tiers fit`, `the rarity is unclear`, `the item has no base type`,
`it may be cut off at the window's edge`, `a modifier it does not know`.
The reason comes from the item itself, so hovering differently cannot
help, when it is `a modifier it does not know`, or when the tier cannot be
told and the crafted item's own copy has an unrevealed or a fractured
modifier; then the line says to grab the item instead. Rust decides which
from the item it is guiding; a reason the read itself brought keeps the
first form. Since 1.0.4 a Forgemark or Bloodmark on the item (since 1.0.5 one
in an unknown wording too), or a step
that leaves or finishes one, asks for the grab in the same words, and
before the player hovers anything, since no hover can give that step's
result.
Since 1.0.4 a line that fits more than one modifier is settled, where it
can be, by what the step shown can add and remove. A hover settled that
way assumes the player took that step and no other; a grab reads the
item itself and assumes nothing.
`<call>` is the system call that failed, as the one-time `error: watch:
<call> failed: <error>` line names it; the line stays until a call
succeeds or the craft stops guiding. A failed window call never reads as
`Paused: the game is not in front.`: whether the game is in front is not
known. None of these lines, nor any other, carries OCR text, a pixel or
a window title.

### The currency picker

One component, used by the craft window's Blocked for this craft and the
Settings window's Blocked currencies: the player picks by name from the
catalogue (`get_catalogue`: groups by kind, each with its heading label and
its entries, id and name, sorted by name); there is no field to type an id.

- A filter field, "Filter currencies", narrowing the list by name as the
  player types (the page's own state); with no match, "No currency matches
  “<text>”."
- A **Blocked only** checkbox that hides the unchecked entries.
- The list, scrolling past 240 px in the craft window and past 136 px
  (about six names) in the Settings window, whose fixed 440 × 720 must
  also hold Updates: each group's heading (Rust's label, small caps), then
  one checkbox per entry labelled with its name, checked when blocked, and
  the tag the caller gives (none in Settings).
- Each time the list comes into view (the window opens, or Blocked for
  this craft opens), it scrolls itself to its first checked entry when
  that entry is out of sight, so what is blocked shows without a search;
  once per showing, and never after the player has scrolled it.

The list can hold the whole catalogue; there is no other limit.

### Rust-produced copy

The page renders these as sent; `ch-app`'s tests pin each form.

| What | Form |
|---|---|
| An item nobody holds (`crafting-helper-imaginary-base`) | `planning.imaginary`: `routes_note`, `You do not hold this item. These routes start from a white one: a base you buy gets its own routes when you grab it.`, and `start_off`, `There is no item to guide yet: buy the base, then grab it.`; the status line `Planning without an item: Sapphire Ring, item level 82.`, and with a class alone `Rings: choose a base type.` |
| Known odds | `~14% (9000 of 63700 weight, pre-1.0 weights from poe2db fetched 2026-12-24)`: the percent as an integer from 10 up, with one decimal from 1 to under 10, `under 1%` above 0 and under 1; then the basis in brackets. 100 % is `certain (<basis>)`. Since 1.0.1 a basis that counts poe2db's weights says they are from before 1.0 (since 1.0.7 not on a class 1.0 added: `weights from poe2db fetched <date>`) and when the page was fetched, and one that counts a weight from another source says `<n> of <m> tier weights from <source> read <date>` (`36 of 178 tier weights from Craft of Exile 2 read 2026-12-24`). A flux's and a Fracturing Orb's chance counts modifiers, not weights, and its basis says what it leaves out. Since 1.0.7 an exalt with Omen of Catalysing Exaltation counts the catalyst's favour, its basis naming the catalyst, the average count, the item level that count is from and the two simulator facts (`…, Tul's Catalyst to 20% quality, 16.8 on average (counted at item level 82, not at this item's 76), every modifier of its `cold` tag weighing 5 times (…)`); where no favour can be counted (a jewel, a target no usable catalyst favours) the plain slam's odds say `the catalyst's favour is not counted (Omen of Catalysing Exaltation)` and why. Since 0.3.0 a Well of Souls reveal shows an estimate in the same form, its basis saying so, naming the not-established facts it rests on and, when an ordinary target counts, also giving that Exalted Orb draw's weight count and where its weights come from (`~12% (an estimate: the first option one of 12 exclusive suffix modifiers; …, each a target 3.19% of the time (2000 of 62700 weight, pre-1.0 weights from poe2db fetched 2026-12-24); …; rests on the not-established reveal-exclusive-row, reveal-ordinary-exalt-weights)`); it is styled like any other known odds |
| Average tries (since 1.0.1) | a step line's `tries`, on a step the route repeats until it lands: `On average <n> tries.`, `<n>` the solver's expected tries for the step, one decimal under 10, a whole number from 10 up with a thousands separator past 999 (`On average 8.3 tries.`, `On average 145 tries.`). Null on a step taken once, a certain step and a step with unknown odds |
| Route chance (since 1.0.1) | the preview's `chance`: `~<p> that the craft finishes, misses and loops counted (<label>)`, `<p>` in the odds' percent forms (`certain` without `~`), `<label>` the weakest link of every chance it counts, in the odds' own words for their sources (as the Blocker line ends): `an estimate: <what>`, then weights from Craft of Exile 2 (with poe2db's own where both are counted, joined by `; `), then `pre-1.0 weights from poe2db fetched <date>` (`weights from poe2db fetched <date>` on a class 1.0 added). An estimate met only after a miss, on no step of the list, is `an estimate: a step reached after a miss has estimated odds`. Unknown: `unknown: step <n>, <instruction>, has odds unknown: <reason>. Up to step <n>, on average: <uses>.`; for a step of the list whose odds are known but whose chain is not (a loop that never ends), `unknown: step <n>, <instruction>: <reason>.`; for a step off the list, `unknown: a step off this list (<the blueprint's words>): <reason>.`; for a reason of the route's own (a listed route, more than <cap> states), `unknown: <reason>.` (`unknown: a listed route follows its blueprint's transitions, and the route chance is worked only for a route that picks its next step from the item.`). The route select's short form is `~<p>`, `certain` or `chance unknown`. Since 1.0.2 the line itself is that short form, and what followed it is the route's `chance_detail`, shown on demand; the line shows the route's `chance_words`, the short form but `always finishes (misses are retried)` for a certain route with a step that can miss its first try, `always finishes` for one with none |
| Average uses (since 1.0.1) | `On average per attempt: <n> <name>, …` over every catalogue item one attempt spends (a reveal at the Well of Souls is no catalogue item and is not counted), omens counted once per use of their currency, in the route's order of first use, the numbers in the tries' form (`On average per attempt: 8.3 Chaos Orb, 2 Orb of Annulment, 1 Fracturing Orb.`); null with the chance unknown (the partial total says it) |
| Recommendation (since 1.0.1) | the preview's `recommendation`, only with both reroll routes of an unfractured item offered: `Route <a>, <what it does>: on average <x> currency uses per finished item, against <y> for Route <b>, <what it does>. A failed attempt counts as starting again on a like item.`; with a number missing, the label "No recommendation" and `Route <a>'s chance is unknown (<why>). Route <b>: on average <y> currency uses per finished item.`; the route numbers are the select's. Both known and equal (no recommendation): `Route <a>, <what it does> and Route <b>, <what it does>: on average <x> currency uses per finished item each. …`. What each route does: `fracture a target first` for the one with a fracture step, else `annul down to one modifier` |
| Fractured not a target (since 1.0.1) | `<modifier> is fractured and not a target: it holds a <prefix or suffix> slot for good. Your targets still fit: <a> of the <limit> <side>s.`, or `! <modifier> is fractured and not a target: it holds a <prefix or suffix> slot for good, and your targets need <a> of the <limit> <side>s, so they no longer fit.`; with a family conflict (a target of its family, its own modifier at a better tier included), `! <modifier> is fractured and not a target: it holds a <prefix or suffix> slot for good, and it shares a family with <target>, which can no longer be added.` A fractured modifier that meets a target makes no notice |
| Risk (since 1.0.1) | a step line's `risk`, on a removal or swap that may take a target: `Takes a target <h> in <n>: <targets>.` (`<targets>` joined by `or`) then `Route <k> keeps them.` (the first other state-ordered route that finishes with no step that may take a target), `No route keeps them.`, or for a swap placed at the least risky point of its route `No point of the route leaves only non-targets for it to take; this one risks least.` In the guiding card the first sentence alone, or with the least-risk one: the guide follows one route, so no other is named. Null on every other step |
| Note (since 1.0.1) | a step line's `note`: a sentence naming a fact the step rests on that is a simulator reading, with `simulator (Craft of Exile 2), not measured in game` written out (`That every class can be fractured is a simulator reading (Craft of Exile 2), not measured in game.`) |
| Split removal outcome (since 1.0.1) | an outcome's `text`, heading its steps under a split removal: `If <modifier> goes (<share>):` for the outcome that took the modifier deciding the split, `If <modifier> stays (<share>):` for the one that left it (`and` between several, which then `stay`), each modifier by its text on the item without its `(fractured)` marker; `Outcome <k> of <n> (<share>):` when no modifier on the item decides it. `<share>` is `<a> in <b>, <p>` with `<a> in <b>` the share as a fraction with a denominator up to 12 and `<p>` the odds' percent form (`1 in 2, ~50%`), the percent alone when no such fraction is exact. An outcome the route cannot finish from has `rejected`, Rust's reason, in place of steps |
| Reached (since 1.0.1) | a step line's `reach`, on a swap inside an outcome of a split removal: `Reached on <p> of attempts.`, `<p>` the odds' percent form of the product of the shares on the way to it. Null on every other step |
| Refused swap (since 1.0.1) | the reason in a Fallback line or a rejection: `<currency> is refused while <modifier> is on the item: they share a family. Remove that modifier first to use it. The refusal is a simulator reading (Craft of Exile 2), not measured in game.`; with the modifier fractured, `<currency> cannot be used on this item: <modifier> is fractured and shares a family with its modifier. The refusal is a simulator reading (Craft of Exile 2), not measured in game.` |
| Average cost (`crafting-helper-1-0-cost`) | only with *Show average cost* on: every cost one amount carried between the orbs since 1.0.5 (`<d> Divine, <c> Chaos, <e> Exalted`, whole numbers, a part of 0 left out, `less than 1 Exalted` for one that rounds to nothing (below half an Exalted Orb), `a fraction of 1 Exalted` after a partial total's `at least`); the route's `<amount> per finished item` when the chance is known and below certain, else `<amount> per attempt`; a step's `<amount> on average`; a partial total `at least <amount> …`, its detail `Not counting <names> (no price) and everything from step <n> (odds unknown).`; an orb left out, in the detail, `No <orb> amount: <why>.`; the stamp `Prices: <league>, the hour to <hh>:00 UTC, <date>.`, `(prices from <old league>; the next open asks for <new league>)` after a league change; `No prices: <reason>. They are asked for again the next time the helper opens.`. The breakdown's numbers in the tries' form, in Exalted Orbs written out. The route's cost also carries `amounts` (the shown parts of the amount, `unit` `Divine`, `Chaos` or `Exalted` and `amount` its number, or for one that rounds to nothing `less than 1` or a partial total's `a fraction of 1`), its `basis`, `at_least`, the `breakdown` rows (name, uses, price, share) and `detail` lines. The fractured-base note's headline is `From a base with <modifier> fractured at T<n>`, its result that cost, the route's short chance or `no route`, and its note `Not counted: the fractured base's price, and the annulments to clear an item down to it.` |
| Fracture offer (1.0.2) | the preview's `fracture_offer`, only when the plan holds a route whose first step is the Fracturing Orb: `odds` in the short form (`~50%`, `certain`, `odds unknown`); `text`, the rest of the answer line, `that a Fracturing Orb fractures a target: <t> of the <n> modifiers it can fracture <is a target or are targets>, each as likely.` (when Rust gives the odds as unknown, `whether a Fracturing Orb fractures a target: <the engine's reason>.`; since 1.0.3 no item reaches that form for the orb, the Mark of the Abyssal Lord counting like any other modifier); `targets`, each target the orb can fracture as the item shows it, with its own share in the short form (one over their number); `miss`, `On a miss: <a>, <b> or <c> is fractured instead, for good, and holds its slot.`, none when every modifier the orb can fracture is a target; `detail`, one sentence each: `Each modifier it can fracture is taken as equally likely: simulator (Craft of Exile 2), not measured in game.`, then what the orb's pool leaves out in the words the route's fracture step already uses, or why the odds are unknown; `routes`, each route whose first step is the fracture, its `number` and short `chance` as in the route select, and whether it is the one `previewed` |
| Better route proposal (1.0.2) | the guide's `proposal`, only after a windfall and with an alternative better than finishing the route ([the slot spec](../models/crafting-slots-spec.md) § "A better route while guiding"): `lead`, naming the first alternative, `Best: <title>, <x> against <y> per finished item.` (each one carried amount) when the alternatives are ranked by cost, `Best: <title>, <p>, against <q> to finish this route.` when by chance (`<p>, against this route, which always finishes` when the current route does); `alternatives` best first (by cost per finished item when the cost is on, every alternative has one and one is cheaper than finishing the route; else by chance, an unknown one last; ties in plan order), the first alone with `mark` `Cheapest`, `Cheapest, less likely` (another column more likely) or `Most likely`, the others `null`; `text`, `<modifier> (T<n>) landed, and this step was not aiming at it.`, or for the harder of two aims `<modifier> (T<n>) landed: the harder of the targets this step aimed at (1 in <a>, against 1 in <b> for <other modifier>; <sources>).`, `<sources>` naming where both weights come from as the odds-advice line does (`pre-1.0 weights from poe2db fetched <date>`, `weights from <source> read <date>`, each once, joined by `; `, then `, some of them an estimate` when either weight is flagged one); each column's `title`, `Finish this route`, `Fracture <modifier>` or `Another route from this item`; `current_line`, `The route you are on.`, the current column's line where an alternative has `better`; with *Show average cost* off, `cost_off`, `Off. Turn on Show average cost in Settings to see the least it can cost and the average to finish.`, every column's Cost row (absent with it on); its `chance` in the short form, `chance_words` and `chance_detail` as the route's Chance line has them; `uses_basis` (`to finish`: one attempt's expected uses over the chance; `per try` for a route that never finishes; the page's summary `Average uses, <uses_basis>`) and `average_uses`, each currency and omen it spends with its `name` and `count` in the tries' form, in the route's order of first use; `first_step` as a step instruction; `cost` as a route's cost with no base price (its `detail` says the base price is not counted; its `text` stands in the Cost row when it has no number); with a number, `least` and `to_finish`, the Cost row's two lines, each a `label` (`If every step lands first time`, `On average, to finish`), `amounts` (the shown parts of one carried amount), `at_least`, `words` and `text` (`If every step lands first time: 3 Exalted`, `On average, to finish: 3 Chaos, 1 Exalted`): `least` the least it can cost, one pass down the hit path (each step's currency and omens once; at a split removal the outcome whose pass costs least), `at least …` with a currency on it unpriced, absent with nothing on it priced; `to_finish` the route's total per finished item (one attempt for a route that always finishes); both in amounts, `words` only for one that never finishes, `On average, to finish: never, this route does not finish`; an alternative's `better`, the verdict alone, `More likely`, `Cheaper` or `More likely and cheaper` (no colon, nothing after it; the fracture column's too, its Fracture row saying what the orb can fracture); a fracture column's `odds` (the gained target's share), `text` `that a Fracturing Orb fractures <modifier>; <p> that it fractures a target.` and `detail` as the offer's; `note`, `Not counted: the item's base price, already paid. A failed attempt counts as starting again on a like item. The route changes only if you choose; switching clears this craft's history.`. The status line: after an outcome that raised it, the outcome's line then `A better route is proposed in the helper's window.`; `switch_route`, `Route switched: <title>. This craft's history is cleared.`, or refused, `! Can't switch route: <reason>.` (no proposal shown, a route it does not propose, or the engine's refusal of the start); `keep_route`, `Kept the current route.`. Every `odds` and `chance` in either keeps the short forms; the sentence in `lead` says `always finishes` for a certain chance (`always finishes, against ~85%`), the Chance row's words without their bracket; longer words go under `text`, `detail` and `chance_words` |
| The offer to mark a missed modifier (1.0.4) | the guide's `mark_offer`, only after an outcome that left a missed desecrated or crafted modifier the route could turn into a Forgemark or, with every one that fits blocked, a Bloodmark next (§ "Mode guiding"; since 1.0.5 every line names the kind, and `lead` a Forgemark's grade): `lead`, `<currency> turns <modifier> into a Greater Forgemark.`; `frees`, `The item's one desecrated place, so a bone fits again. The Forgemark keeps the <side> slot.`, or `The item's one crafted place, so an essence, an alloy or a liquid emotion fits again. …`; `retry`, a step instruction; `risks`, each `<used> may take the Forgemark <a> in <b> (~<p>%): <what the chance counts, with its labels>.` (`odds unknown: <reason>` with no chance), or the one line `If every step hits, no later step can take the Forgemark. A step after a miss might, and says so when it comes.`; `last`, the bench step's words; `warning`, the engine's, that the mark and the forge are final; with *Show average cost* on and prices read, `marked` and `kept`, each a `label` (`With the Forgemark`, `This route without it`), `text` as a route's Cost line and `detail`, the lines of what it counts; off, `cost_off`; `note`. The status line: after an outcome that raised it, the outcome's line then `A Forgemark is offered in the helper's window.`; `switch_route` with the guide's own blueprint, `Marking missed modifiers is on for this craft. This craft's history is cleared.`; `keep_route`, `Kept the current route.` |
| The last-resort offer (1.0.5) | the guide's `last_resort_offer`, never beside `mark_offer` (§ "Mode guiding"): `lead`, `<currency> turns <modifier> into a Perfect Forgemark.` (its grade); `chance`, `<odds> that the forge turns it into <target> at tier <n> or better.`, or `odds unknown whether the forge turns it into <target>.`; `chance_detail`, the odds' detail; `miss` and `warning`, the engine's; `marked`, `kept`, `cost_off` and `note` as the row above. The status line: `A last-resort Forgemark is offered in the helper's window.`; accepted, `Last resort is on for this craft. This craft's history is cleared.` |
| A mark on the item (1.0.5) | an item modifier's `mark`: `name` (`Forgemark` by its grade, or `Bloodmark`) and `text`, `The forge turns it into a random <prefix or suffix>, fractured.`, `The forge turns it into one of the item class's Bloodforged modifiers, fractured.`, or for an Upgrading one `The forge raises the modifier it stands for by one tier; the copied text does not say which modifier that is.` A bare `Forgemark` above item level 64, except on a Jewel, adds that its grade is not known and asks for a report; the item is planned with: `The forge turns it into a random <prefix or suffix>, fractured. Odds unknown: its grade is not known: the line <line> is taken to be the plain grade's, but <the class's plain currency>, which leaves that one, works up to item level 64, and this item is item level <n>. Please report that line, so the helper can learn it: github.com/S-Borkowski/ExilePact2/issues` A mark in an unknown wording refuses the item: `the item holds what looks like a Forgemark or Bloodmark in a wording the helper does not know: <line>. Nothing is planned on this item, because the helper would have to guess what the forge makes of it. Please report that line, so the helper can learn it: github.com/S-Borkowski/ExilePact2/issues` |
| Bloodforged targets (1.0.5) | `choices.bloodforged`: its `note`, and per row `text`, `odds` (`odds unknown`) and `disabled`, the engine's reason or the full side's; a chosen one's `odds`. The status line when one is chosen: `<n> targets chosen. <modifier> needs a Bloodmark, and forging is final.` |
| Beside a Forgemark or Bloodmark (1.0.4) | a step line's `mark_loss` and `forge` (`warning`, `outcomes`), and since 1.0.5 `mark_warning` and `last_resort` (`chance`, `chance_detail`, `miss`): the forms in § "Mode guiding", "A step beside a Forgemark or Bloodmark". A mark step's instruction is `<currency> on <modifier> (<side>), which becomes a Greater Forgemark; then grab the item`, a last-resort one's `… which becomes a Perfect Forgemark for <target>; then grab the item`; an essence swap that may take a Forgemark names it among what it removes (`it removes <modifier> or the Forgemark, one at random`). With *Show average cost* on, the lines under a route's cost that ends at the bench say `The Forgemaster's Bench is not counted: whether it charges anything is not established.` |
| Unknown odds | `odds unknown: <reason>`. Since 1.0.1 a side with a modifier that has no real weight reads `odds unknown: no real weight for <n> of the <m> tiers the add can roll, such as <modifier id> tier <t> (poe2db shows its placeholder 1)`. Since 1.0.2 a step's `odds` is the short form alone (`odds unknown`), and the reason is its `odds_detail` |
| Fallback | `<used name> instead of <first alternative's name>: <names> blocked`, or `<used name> instead of <first alternative's name>: does not fit this item` when no passed-over alternative names a blocked id. None on a whittle-or-annul step the app named by the modifier levels: the whittle it passed over is not blocked. A state-ordered step's engine passes alternatives over by its own rules too (a whittle that is not certain, a Sinistral or Dextral omen with nothing on the other side to protect), and that is no fallback: the line shows only when a blocked id made it pass one over, which Rust tells by asking the engine for the same step with those ids unblocked, and reads `<used, with its omens> instead of <that alternative, with its omens>: <names> blocked` (`Orb of Annulment instead of Orb of Annulment with Omen of Sinistral Annulment: Omen of Sinistral Annulment blocked`). A state-ordered step taken in place of the last target's desecration (a rare with no desecrated modifier, an unrevealed one included, and exactly one target missing; since 0.1.2) reads `<used, with its omens> instead of a desecration: <reason>` (`Perfect Exalted Orb instead of a desecration: Omen of Sinistral Necromancy blocked`), the reason the engine's: `no desecrated <prefix or suffix> modifier on <class> at item level <n>` when the class has no desecrated modifier on that side at the item's level (`no desecrated prefix modifier on Body Armours at item level 82`), `<names> blocked` when the bone or the Necromancy omen is (`a`, `a and b`, `a, b and c`), otherwise the engine's own reason. With a passed-over alternative's line too, the desecration's comes first, joined by `; `. A reveal, Omen of Light or a removal that comes before the desecration clears the way for it and carries no such line |
| Target choice disabled | `<Prefixes or Suffixes> full: <a> on the item + <b> chosen = <a+b> of <limit>` (`Prefixes full: 2 on the item + 1 chosen = 3 of 3`): a choice's `disabled`, the row's tooltip and the checkbox's description. `<a>` counts the chosen targets already on the item and the item's unchosen modifiers on that side a route cannot take off (fractured, unrevealed — an unrevealed one only when no chosen target missing on its side takes its slot); `<b>` the chosen targets not on the item; `<limit>` the item's limit on that side as a rare, read from the item. None on a chosen choice, or on one whose ticking would not raise the count (an unticked fractured target) |
| Target list over a limit | `<Prefixes or Suffixes> over the limit: <a> on the item + <b> chosen = <a+b> of <limit>`, the status line when `set_targets` refuses a list whole |
| Whittle or annul | in a listed blueprint, a removal step that offers Chaos Orb with Omen of Whittling and then a plain Orb of Annulment (the retired fill route's two clean-up steps, kept as `ch-engine`'s listed-order test blueprint) is named by the app from the modifier levels, on the item the step is shown on: Chaos Orb with Omen of Whittling when the whittle is a certain hit (the single lowest-level removable modifier is unwanted), else Orb of Annulment, its action and odds the engine's. With Orb of Annulment blocked for the craft the whittle stays, with its odds as they are; with Whittling or the Chaos Orb blocked the engine itself takes the annulment and the Fallback line shows. A grab or a screen read is judged against the way the app named the step, and the next step is decided again on the next item. Only in a listed blueprint in which every step that names Omen of Whittling is such a step. A state-ordered step is the engine's pick, never renamed: the engine takes the whittle only when it is certain to take a non-target on the blocked side and an annulment that fits could take a target, else the annulment, with Omen of Sinistral or Dextral Annulment when the other side holds a target |
| Floor options | `As high as possible (T<best>)` (the default), then `At least T<n>` per reachable tier |
| Step instruction | for a step that places a target: `<currency> for <targets>` with each target as `<text> (<side>)` (`Chaos Orb for +#% to Fire Resistance (suffix) or +#% to Cold Resistance (suffix)`); with omens, `<currency> with <omen> and <omen> for …`; for a step tied to one side, `<currency> on the <prefix or suffix> side for <targets>` (`Chaos Orb with Omen of Whittling on the suffix side for …`), except that an Exalted Orb of any grade or a desecration leaves the side out, since its free slots or side omen already decide it (since 0.3.0, issue #49): `Perfect Exalted Orb with Omen of Greater Exaltation for …`, with no `(prefix)` marker on its targets in its place. A slam with Omen of Catalysing Exaltation (since 1.0.7) leads with its catalysts, one instruction for the whole step: `<catalyst>s to 20% quality (<n> on average), then <currency> with <omens> for …` (`Flesh Catalysts to 20% quality (16.8 on average), then Greater Exalted Orb with Omen of Catalysing Exaltation for +# to maximum Life`); its Uses line names the catalyst first, and its odds detail the item level the average was counted at. Lists read `a`, `a or b`, `a, b or c`. A removal step names the currency with its omens and the modifier it removes, by its text as the item shows it: the whittle `Chaos Orb with Omen of Whittling to remove <modifier>, the lowest-level modifier` (or `to remove the lowest-level modifier: <a> or <b>` when several share the level), the annulment `Orb of Annulment to remove <a> or <b>; it takes one modifier at random`, naming the unwanted modifiers; a side annulment names only those on its side, `Orb of Annulment with Omen of Sinistral Annulment to remove <a>; it takes one modifier at random`. A `fill` step with a currency names it, its omens and the side it fills, any modifier being its aim: `<currency> on the <prefix or suffix> side, for any modifier` (`<currency>, for any modifier` with no side, and since 0.3.0 for an Exalted Orb of any grade: `Exalted Orb with Omen of Greater Exaltation and Omen of Dextral Exaltation, for any modifier`), in every blueprint, listed included. A desecration whose action carries Omen of Sinistral or Dextral Necromancy (every desecration that has to land on one side; since 0.2.0) leads with the omen and says the side: `Use Omen of <Sinistral or Dextral> Necromancy, then apply the <bone>; the desecrated modifier will be a <prefix or suffix>, for <targets>` (`Use Omen of Dextral Necromancy, then apply the Preserved Collarbone; the desecrated modifier will be a suffix, for +#% to Cold Resistance`), any other omen after the bone (`then apply the <bone> with <omen>`), a target of the other side marked with its side. Since 0.2.0 (issue #40) a desecration aimed at one lord's desecrated modifier on a weapon, ring or amulet names that lord's omen (Omen of the Sovereign, the Liege or the Blackblooded) beside the Necromancy omen, both before the bone: `Use Omen of Sinistral Necromancy and Omen of the Sovereign, then apply the Preserved Collarbone; the desecrated modifier will be a prefix, for #% increased Attack Damage while on Low Life`; its Uses line lists both omens after the bone. With the Necromancy omen blocked, the plain bone a whittle or `essence-desecrate-double-slam` falls back to names the lord's omen alone, in the ordinary form without a side (`Preserved Collarbone with Omen of the Sovereign for #% increased Attack Damage while on Low Life`; before 0.3.0 `… on the prefix side for …`); while that step still waits for its last target it names no lord omen, and the guide names it once a single target is left. A listed whittle's desecration planned while targets on both sides are missing, whose omen waits for the last target's side, reads `Use Omen of Sinistral Necromancy if the last target is a prefix, or Omen of Dextral Necromancy if it is a suffix, then apply the <bone>, for <targets>`, each target with its side; with a lord's desecrated target among them, `, with <lord omen> if it is <target>` follows the two Necromancy omens, once per such target, before `, then apply`; its Uses line is the bone alone, and the guide names the one omen (and the lord omen) once a single target is left. A branch line that names such a step lower-cases the leading `Use`. A state-ordered essence swap (since 0.2.0), or an alloy's (since 1.0.7), adds what its removal may take and the fractured modifiers it leaves, after `; `: `it removes <a> or <b>, one at random; <fractured> is fractured and stays` (`Essence of Hysteria for #% increased Mana Regeneration Rate (suffix); it removes the unrevealed desecrated suffix or +10(9-12) to Dexterity, one at random; +23(21-25)% to Fire Resistance is fractured and stays`), each by its text on the item without its `(fractured)` marker, an unrevealed one as `the unrevealed desecrated <prefix or suffix>`, one an earlier step of the preview adds as `the <prefix or suffix> an earlier step adds`; `, one at random` only with more than one, `<a> and <b> are fractured and stay` with several, and nothing after the instruction when it may take none. Every other step keeps the blueprint's `say` text: a `remove-desecrated`, quality or manual step, a removal step with no action, and a step that places a target when no target is left for it. The same function makes it for the route's step list, the current step, the overlay and a History entry |
| Step targets | each step line's target modifiers, as the planning list writes them; empty when the step places none; on a last-resort mark step and the forge after it (1.0.5), the target the forge is asked for |
| Blocker (since 0.2.0) | a step line's `blocker`, on a state-ordered route's reveal that an Exalted Orb add on the same side follows (the preview's reveal line, and the guide's current step when that is the reveal; null on every other step, and on listed routes): `If <target> is not offered, take <modifiers> (keeps out <ordinary modifiers>): the <prefix or suffix> exalt's chance of a target goes from <before> to <after>`, then `; else <modifiers> (keeps out …): from <before> to <after>` for each further pick, best first, at most three desecrated modifiers in all, equal chances in one pick (`a or b`), `(keeps out …)` left out when a pick keeps nothing out. Since 1.0.1 the whole line ends with ` (<source>)`, where the weights its chances count come from, in the odds' own words (`pre-1.0 weights from poe2db fetched 2026-12-24`): each source said once, two joined by `; `, and no brackets when no chance in the line counts a weight. `<before>` and `<after>` are the odds' percent forms (`~17%`, `~5.0%`, `under 1%`, `certain`). Only desecrated modifiers that raise the exalt's chance are named; with none the line is null (`If +#% to Cold Resistance is not offered, take +# to Strength and Dexterity or +# to Strength and Intelligence (keeps out +# to Strength): the suffix exalt's chance of a target goes from ~17% to ~20% (pre-1.0 weights from poe2db fetched 2026-12-24)`) |
| Survival (since 0.2.0) | a step line's `survival`, on a state-ordered essence swap, or an alloy's since 1.0.7, whose removal may take an unrevealed desecrated modifier (the preview's step line, and the guide's current step when that is the swap; null on every other step): `The unrevealed desecrated <prefix or suffix> survives the swap <h> in <n> (each modifier it may take equally likely: not established; that it can take this one: simulator (Craft of Exile 2), not measured in game, tried with Essence of Hysteria and Swift Alloy).`, `<n>` the modifiers the removal may take and `<h>` one fewer; then `If it stays, <instruction>.` and `If it goes, <instruction>`, each the instruction of the step the engine takes next on that outcome, composed on the item the outcome leaves (the stays item without the first ordinary non-target the removal may take, the goes item without the unrevealed modifier). When the goes step is a removal with known odds (the side's annulment, Omen of Sinistral or Dextral Annulment), it goes on `, so it spares <the swap's own modifier> <h> in <n>; if it takes it, the route re-plans when the item is read again.`, else `.`. With no next step on an outcome, `If it stays, read the item again for the next step.` (and the same for goes) (`The unrevealed desecrated suffix survives the swap 1 in 2 (each modifier it may take equally likely: not established; that it can take this one: simulator (Craft of Exile 2), not measured in game, tried with Essence of Hysteria and Swift Alloy). If it stays, Reveal at the Well of Souls with Omen of Abyssal Echoes for +#% to Cold and Chaos Resistances (suffix). If it goes, Orb of Annulment with Omen of Dextral Annulment to remove +10(9-12) to Dexterity; it takes one modifier at random, so it spares #% increased Mana Regeneration Rate 1 in 2; if it takes it, the route re-plans when the item is read again.`) |
| Tier relaxation (since 0.2.0) | the preview's `relaxation` text, with no route only: `Lower <target> from T<a> to T<b>: <currency> adds it at T<b>, which unlocks a route.` (`Lower +#% to Fire Resistance from T2 to T3: Greater Essence of Insulation adds it at T3, which unlocks a route.`); the view also carries the modifier id, `from`, `to` and the currency's name, which the buttons use |
| Branches | `On a hit: …` and `On a miss: …`, naming the next step by its instruction as composed for the route on this item (a step the route left out by the blueprint's text), or this step again, start over, give the item up, or the craft is done; a step with a condition, `this step again until its condition holds, then <next>`. A miss that leads to a removal step says `the new modifier is removed next; the step says how once it is shown`: the modifier does not exist yet, so whittle or annul is decided when that step is shown. A state-ordered route has no transitions: the hit line names the projection's next step by its composed instruction, or says `the craft is done` when the step is the projection's last. The projection is the route the engine previews from the item the step is shown on; when no start of the route fits that item (both sides full, a magic route's item made rare), the one made when the craft started, while every step so far hit; with neither, `On a hit: the next step is picked from the item after the hit`. The miss line is `On a miss: the next step is picked from the item after the miss`, and since 1.0.5, on a forge a target waits for, `On a miss: the craft has failed, and what came instead is fractured for good` |
| History summary | no outcome word: the targets gained or lost with their tier, a below-floor roll, or the reasons (`gained +#% to Fire Resistance (T3)`). The page puts the word before it; the status line, which shows the summary alone, adds it itself (`Hit: gained +#% to Fire Resistance (T3).`) |
| Refusal, rejection, stuck and replan reasons, the status line | Rust's words. No status line names the blueprint (`Route chosen.`, `Craft started.`) |
| Catalogue group labels and currency names | Rust's (English) |
| The watch line (guiding card and overlay) | § "The screen watch's line", with whether it takes the warning colour |
| The overlay's rows | the step number and try count, the instruction, the uses, the odds, both branch lines, the last outcome's word, source and summary, the stuck and replan reason and the watch line: Rust's, in the overlay part of the view; whether it shows and its position too. The blocker and survival lines are not among them. Since 1.0.1 the overlay's odds carry the average tries after the percent, `~12%, on average 8.3 tries (<basis>)`, on a step that has them, and a step with a risk leads them with `takes a target <h> in <n>; ` and the view marks the row for the warning colour; the full risk line, the note, the route chance and the cost lines are not among the rows |

### UI-owned copy

Headings: "Can't plan this item", "Grab another item:", "Grabbed text",
"Prefixes", "Suffixes", "Desecrated", "Targets", "Chosen", "Route",
"Blocked for this craft: <n>", "History", "Why:". Buttons: "Explore more
crafting on Craft of Exile", "Settings", "Start crafting", "End craft",
"Keep crafting", "Remove", "Clear targets", the relaxation's "Lower to
T<n>" and "Keep T<n>" (their numbers the view's `to` and `from`). Since
1.0.2: the fracture offer's label "Fracture this item", its buttons
"Preview Route <n>" (`<n>` Rust's route number) and the word "previewed";
the better route's heading "A better route", its labels "First step" and
"Fracture" (beside "Chance", "Cost" and the disclosures' existing
summaries), its disclosure "Average uses, <basis>" (the basis Rust's), and its buttons "Keep this route" and "Switch to this route"
(the Cost lines' labels `If every step lands first time` and `On average, to finish` are Rust's).
Since 1.0.4: the heading "Mark the missed modifier", its labels "Frees",
"Then", "Risk", "Last" and "Cost", its disclosure "What it counts" and its
buttons "Mark it and go on" and "Keep this route"; a forge step's labels
"Final" and "Outcome". Since `crafting-helper-imaginary-base`: the heading
"Plan without an item", its summaries "Plan without an item" and "Change the
base or item level", its labels "Item class", "Base type", "Filter base types",
"Chosen: <name>" and "Item level", its button "Plan this base", its help and
reason lines (§ "Mode none", § "Mode planning"), and the tag "Planned base".
Since 1.0.5: the heading "Mark a modifier as a last
resort", the labels "Chance", "Miss" and "Final" in both offers and on a mark
step, and the group heading "Bloodforged".
Labels: "Filter modifiers",
"Filter currencies", "Blocked only", "Floor for <modifier text>", "Route",
the route select's options "Route <n>" (`<n>` Rust's route number) with " · " and Rust's short chance after it and " · recommended" after the recommended one, "Uses", "Targets" (a step's line), "Blocker", "Survival", "Fallback", since 1.0.1 "Recommended", "No recommendation", "Chance", "Risk" and "Note", and with *Show average cost* on "Cost", "Base price (Exalted Orbs)" and its help line "What you paid for the base. Counted once per finished item.", "Last:", "best T<n>", "Step <n>", "try <n>", the tags "fractured", "desecrated",
"unrevealed", "target", "Settings", "this craft", "allowed for this craft",
the status words "Crafting", "Stuck", "Replan", "Done", the watch line's
label "Screen", the sources "from the screen" and "from a grab", and the
overlay's "Step <n> · try <n>", "Why:" and "End the craft in the app to
plan again from this item.". The Settings window's Overlay section:
"Overlay", "Position", the six position names, "Read the item from the
screen" and their help lines (§ "Settings window"). Empty prompts
and hints: "Nothing grabbed yet. To grab an item:", "Pick the modifiers you
want from the list below.", "Pick a target to see a route.", "No route
reaches these targets.", "Pick a target first.", "No route to start.", "No
modifier matches “<text>”.", "No currency matches “<text>”.", "No explicit
modifiers.", "No step taken yet.", "The craft is done.", "End the craft to
plan again from this item.", "Changes here apply to this craft only;
Settings keeps your usual list.", "T1 is the best tier; a floor keeps a
roll at that tier or better.", "End this craft? Its history is cleared."
and the take-this-step prompt.

### Explore more crafting on Craft of Exile

A native button in the header, in every main-window state, with the visible
text `Explore more crafting on Craft of Exile` (the owner's words) and an
outward-arrow mark after it (hidden from screen readers); its accessible
description is "Opens Craft of Exile in your web browser". It is styled as
a secondary button (border, no accent fill), as Settings is, so it never
competes with the area's one primary action (Start crafting, on an item
nobody holds Find a base on trade, or the trade
panel's search button while that panel is open with one search; with a search
for each base type the panel has no primary action). Its click sends
`open_craft_of_exile {}` with no arguments, and Rust opens its one fixed
address, `https://beta.craftofexile.com/?game=poe2`, in the default
browser. The page holds no address: no `<a href>` to an outside page, no
`window.open`, no change of `location`. A failure to open shows in the
status line with `!`.

## Find a base on trade

A panel of the main window for starting a craft from a bought base: the
player picks an item class, one base type, several or any, an optional
minimum item level and the modifiers they want, sees how rare each is to
roll, and opens a trade site search in the browser (one button, or one for
each of several base types). By default it searches for a **magic** item
carrying them, ranked by their rarity; the question is then *"which magic
bases on trade already carry what I want?"*. Since 1.0.1 it can instead
search for a **rare** base with one chosen modifier **fractured**, the
start of a Chaos reroll route, or, since `crafting-helper-imaginary-base`,
for a **base to finish this craft**: one that already carries some of the
targets, cheapest first (measured on two links: owner, 2026-12-23; § "The
controls", Search for). The app sends the trade site nothing for it: Rust
builds each link from its fixed prefix, the league (Settings, Trade) and
the query, and the default browser loads it. The panel never buys,
whispers, copies to the clipboard or touches the game.

### Opening and closing

The header's **Find a base on trade** button (§ "Main window") is a
secondary button, as Settings is, with no outward-arrow mark: it opens a
panel in the app, not the browser. It sends `set_trade_search` with the
view's current selection and `open: true`; Rust sends a view whose trade
part is open, and the page shows **the panel in place of the craft area**.
While the panel is open the header button carries `aria-pressed="true"`
and pressing it again closes the panel.

**Back to the craft**, the panel's first control (a secondary button with
a left-arrow mark hidden from screen readers), sends `set_trade_search`
with `open: false`; the craft area comes back as the craft now stands.

**The craft is untouched underneath.** Opening the panel changes nothing
of the craft, its guide, the screen watch or the overlay: a guided craft
stays guided, the overlay keeps showing over the game, the screen watch
keeps reading and advancing the guide, and a grab (the hotkey, or
`Ctrl+V` outside a text field) goes to the craft as in any mode, the
status line saying what it did; the panel stays open. The selection lives
in Rust's memory for this run, kept while the panel is closed (reopening
shows it as it was) and never saved.

Focus: opening moves focus to the panel's heading; closing, either way,
moves it to the header's Find a base on trade button. Opened from the Start
bar of an item nobody holds (§ "Mode planning"), it goes back to that button
while it is still there.

**Filled from the craft** (since 1.0.2). Opening the panel while a craft
is planning or guiding with a target, Rust fills the selection: the
item's class, its base type when the class's list has it, and each
target the base offers and the site can search, at most 8, at its floor
in force; the status line says how many and what was left out. An edited
selection is kept across a close and reopen until the craft's class,
base, targets or floors change, or until a grabbed base takes the place of
one planned without an item, even with all four the same. The page sends
nothing new: the fill is Rust's answer to the same `set_trade_search` with
`open: true`. From an item nobody holds, *Search for* arrives on "A base to
finish this craft"; from a grabbed one, on the magic search as before.

### Layout

The panel takes the craft area's place and its rules: from 880 px wide,
**two columns**, about 45 % and 55 %, each scrolling on its own; below,
**one column** scrolling as a whole. Across the top, above the columns:
**Back to the craft**, then the heading "Find a base on trade" (small caps,
as the craft area's headings).

| Width | Left column | Right column |
|---|---|---|
| from 880 px (960 × 680 by default) | Base, Search for, then Match (or It must carry), then League and the Trade link; the Search bar fixed at the column's foot | Modifiers |
| below 880 px (down to 600 × 480) | Base, Search for, Modifiers, Match (or It must carry), League and the Trade link, in that order; the Search bar fixed at the window's foot above the status line | |

At 960 × 680 the left column scrolls under the Search bar, which stays in
view (its groups fitted without scrolling until the base types became a
list), and the right column holds the modifier list.
At 600 × 480 the Modifiers groups scroll together in a sunken box past
200 px, so Match and the link are not a whole base's list away, and the
Search bar stays in view, as the craft's Start bar does.

**Spacing** (the UI polish audit, 2026-10-30), every value from the
theme's spacing scale (`--space-unit` and its multiples): the head, each
column and the Search bar share one 20 px left edge; groups sit 16 px
apart and a group's heading 8 px above its first control, a `legend`
(Match, Prefixes, Suffixes) included; each modifier row has 4 px above
and below its 28 px line, so its text clears the divider lines, and the
checkbox, the text and the weight column are centred on the row's
height. The checkbox and the Match radios drop their native margins, so
they start at the column's edge as the headings do. A row's text breaks
anywhere rather than overflow its box at 600 px.

### The controls

Every change sends `set_trade_search { search: { open, class, bases,
any_base, item_level, picks: [{ mod_id, floor }], both_slots, search_for,
strength } }` with the **whole selection**, as `set_targets` sends the whole
target list: `class` is `null` until chosen, `bases` is empty until one is
and with `any_base`, `item_level` is `null` for none, `floor` is `null` for
"Any tier". No field names an address, and the page sends
no link. Rust validates and sends the next view; a refusal leaves the
selection as it was and says why in the status line with `!`.

**Base** (a group headed "Base"):

- **Item class**, a native select labelled "Item class": first the
  placeholder option "Choose a class", then the view's class list in its
  order (Rust's names: "Rings", "Gloves", "Jewels", …). Choosing a class
  clears the base and the picks (Rust does it, and the status line says
  how many picks were cleared, so a slip of the select is not silent).
- **Base types**, a group of native checkboxes (one select of one base
  until `crafting-helper-imaginary-base`). Before a class is chosen: "Choose
  an item class to see its base types." Then **Any base type**, and under it
  the class's base types in the view's order, in the list of § "Mode none"
  (`components/BaseList.svelte`: the filter "Filter base types", the box that
  scrolls past 168 px, "Chosen: Ancient Mitts, Bolstered Mitts" above them).
  Checking a name adds it, unchecking drops it; checking *Any base type*
  clears the names, and checking a name clears *Any base type*. Each box shows
  the view's choice until the next view. At most **10**: then Rust's line `At
  most 10 base types in one search.` shows above the list and the unchecked
  names are disabled with it as their description. The modifiers offered are
  those any chosen base rolls. A change keeps the picks still offered and
  drops the rest, and with no base type left the picks are cleared; the status
  line says how many (Rust's words). To move from one base to another without
  losing the picks, check the new one before unchecking the old.
- **Minimum item level**, a number field labelled "Minimum item level",
  with the help line "Optional. Empty searches any item level; a higher
  level reaches better tiers." It sends on change (Enter, or leaving the
  field), not on every key; empty sends `null`. Rust takes a whole number
  from 1 to 100 and refuses anything else; on a refusal the field shows
  the view's value again. The level also sets which tiers each modifier's
  floor offers. Once a pick has a floor (`At least T<n>`), the view carries
  the item level the most demanding floor tier needs
  (`suggested_item_level`, since 0.1.4; boots movement speed at least T2
  gives 65): the blank field shows it as its placeholder, the search uses
  it while the field is blank, and a typed level replaces it. While there
  is one, the help line reads "Optional. Empty searches item level <n> and
  up, which your tier floors need; a higher level reaches better tiers."
  and never says a blank field searches any item level.

**Modifiers** (right column, heading "Modifiers"): the help line "Weight:
higher is rarer. 12.0 means about 1 in 12 modifiers added to that side of
this base is this one, at the floor or better. The search ranks results by
these weights. Most weights are poe2db's, from before 1.0 except on the
classes 1.0 added. Where poe2db has none, or still shows one that patch 1.0.1
changed, they are Craft of Exile 2's. A picked modifier says which." (the
design critique's finding: a bare number has no scale, and 1 in N is what the
weight is; since 1.0.1 the sentences about the sources, because the weights
now come from two) and a filter field "Filter modifiers" that narrows the rows by
text as the player types (the page's own state, as the craft's filter;
with no match, "No modifier matches “<text>”."). Then two groups,
"Prefixes" and "Suffixes", each heading with its count of picks
("Prefixes · 1 picked"), the rows in the view's order. Since 1.0.2,
while the panel's class is the craft item's, a first group **From the
craft** comes before them: the view's `craft_mods`, the craft's targets,
rarest first (a default weight last), each row as below, and those rows
leave the Prefixes and Suffixes groups; under its heading Rust's
`craft_mods_help` when it sends one (in the fractured search: "Fracture
the rarest one: it leads this list, and every other target is easier to
add."). A group with no rows is not drawn. Each searchable row
is one line:

- a **checkbox** labelled with the modifier's text as the data writes it
  (`+# to maximum Life`); checking picks it with floor "Any tier",
  unchecking drops it;
- at the row's right end, the **weight column**: the rarity weight as
  Rust sends it, one decimal (`12.4`), right-aligned in tabular figures, so
  the column lines up (room for six characters, `1234.5`, and, in a list
  with any "default" tag, a row without one keeps the tag's room empty, so
  every number ends on one right edge); unpicked rows show theirs too, so
  the player can compare before picking;
- when the weight is the **default** (some modifier of that side has no
  real spawn weight on this base, so since 1.0.1 every row of the side has
  the same `1.0`: every jewel, the seven classes new in 1.0, one side of most
  other classes), the word
  "default" after the number, as an outlined caption-size tag (the
  "target" tag's style), never a colour or a mark alone.

With several base types or any, a row that not all of them can roll says so
under its text, picked or not, as the checkbox's description: "Not on Barbed
Bracers", or with any base type the kinds of base, "Not on these kinds of
base: Evasion; Energy Shield" (the view's `lacked_by`).

A picked row adds, under its text:

- its **floor select**, labelled "Floor for <modifier text>", whose
  options are Rust's: `Any tier` (the default), then `At least T<n>` per
  tier reachable at the item level. A stricter floor raises the row's
  weight (a better tier is rarer), so the number changes with the floor;
- since 1.0.1, for a real weight, the line `weight: <source>` in muted
  text, Rust's (`weight: pre-1.0, poe2db fetched 2026-12-24`, without `pre-1.0,`
  on a class 1.0 added, `weight:
  Craft of Exile 2 read 2026-12-24, poe2db shows only its placeholder`),
  so the help line's "a picked modifier says which" holds;
- for a default weight, the line `default: <reason>` in muted text, the
  reason as Rust sends it (why the data has no weight here). Above the
  groups, when any row's weight is the default, one muted line explains
  the word: "“default” marks a side where some modifier has no known
  weight, so all its modifiers count the same; a picked modifier says why."

At most **8 picks**: with 8, the view says no further pick is allowed, the
unpicked checkboxes are disabled and Rust's line `At most 8 modifiers in
one search.` shows above the groups.

**Not searchable** rows (the view marks them, with a reason: a modifier
with more than one line, whose lines the trade site lists as separate
stats, or one with no trade site stat) are not mixed into the groups. They
sit in one disclosure after the two groups, "Not searchable on trade: <n>",
closed by default and narrowed by the same filter, each entry its text,
its side ("prefix", "suffix") and
Rust's reason, with no checkbox, so the keyboard never stops on a row it
cannot pick. A base with none leaves the disclosure out.

**Search for** (since 1.0.1; a group headed "Search for", a native radio
group in the Base column, under Minimum item level): "A magic base" (the
default, the search as it was), "A rare base with a fractured modifier" and,
since `crafting-helper-imaginary-base`, "A base to finish this craft", each
with a muted line under its label, "Carries your picks; you craft it from
magic.", "Has your one pick fractured, so a Chaos reroll keeps it." and
"Already carries one or more of your picks; you craft the rest.". Its value
rides in `set_trade_search` as `search_for` (`magic`, `fractured` or
`craft_start`; a `fractured` switch before). In 1.0.1 the fractured choice carried a tag saying
its results were not yet checked, and a line saying what to check; the owner
checked the search on 2026-12-18 ("it does work, just tested it"), and
1.0.2 drops both, so the choice is its name and its line like the magic
one.

In the fractured mode:

- the search is for a **rare**, fractured item and uses the fractured stat
  of **one** pick; the **Match** group is left out (one pick has no
  slots to match) and the count line says what the search asks for
  (`The search asks for a rare item with +# to maximum Life fractured.`);
- switching keeps the picks: with more than one, nothing is dropped, the
  Search button is disabled and the line beside it is Rust's `! A fractured
  search takes one modifier: remove <n>.`, so a slip of the radio loses
  nothing and switching back restores the magic search as it was;
- a row whose modifier has no fractured stat on the trade site is
  disabled, not hidden, as a full side's choice is in the craft window:
  muted name, the not-allowed cursor, its checkbox disabled, and Rust's
  reason `no fractured stat for this modifier on the trade site` as the
  row's tooltip and the checkbox's description;
- the weights, the floors, the item level and the league work as in the
  magic search, and the link and the Search button are the same controls.

In the search for a **base to finish this craft**, the Match group gives its
place to **It must carry**, a native radio group sent as `strength`:

- "At least one of them" ("Any one of your picks, however common.");
- "As good as the hardest one", the default ("One of your picks or more,
  together worth your hardest one.");
- "Two or more" ("Two of your picks, together worth your hardest one.").

Under it Rust's count line says what is asked for, the minimum sum, what
"hardest" means and that results come cheapest first, and Rust's
`search_notes` follow, a line each: a rarity left out and, where a better tier
would bring it back, which; that magic bases of a lower item level would do
with the picks as they are, when they would; a route not found, or a check
that could not be made and why; why there is no minimum sum; and what to look
at before buying. The Modifiers' help line then says "The trade site shows
a result's total of them as its Weighted Sum." where the other searches say
the search ranks by the weights.

With **any base type**, Rust's `skip_line` stands under the count line in
every mode when the site still shows kinds of base that cannot roll every
pick, naming them to skip.

**Match** (a group headed "Match", a native radio group): "Both slots"
(the default) and "At least one", each with a muted line under its label
that says what it asks for, "A prefix and a suffix from your picks." and
"Any one of your picks.", so the choice reads without the help. A magic
item holds one prefix and one suffix, so "Both slots" asks for two of the
picks, one on each side; "At least one" asks for one. Under the group,
Rust's **count line**, which says what the search will ask for and, when
it differs from the choice, why: with picks on both sides and Both slots,
two; with At least one, one; with picks on one side only, one, because a
magic item holds a single modifier of that side (§ "The trade panel's
Rust-produced copy"). No count line before the first pick.

**League**: one line, "League" (small caps, secondary) and the view's league,
then a small secondary **Change** button that sends `open_settings {}`
(the league is set in Settings, Trade; the panel holds no league field).
While the saved league is in neither the shipped nor the refreshed list, the
view carries a `league_note` (since 1.0.1), Rust's line, shown under the two
on a line of its own in muted label-size text, with no mark and no control of
its own: the search still works.

**Trade link**, shown only when the view carries a link: the label "Trade
link", then the link in a **read-only** multi-line field (a `textarea` with
`readonly`, three rows, the system monospace, a sunken surface, breaking
anywhere, focusable and selectable so the keyboard can scroll it), and the
help line "Select it and press Ctrl+C to copy it." The page never makes
it a link: no `<a href>`, no `window.open`, no change of `location`; the
app writes nothing to the clipboard. With a search for each base type the
links are folded into one closed disclosure, "Trade links: <n>", each field
labelled "Trade link for <base type>", under the help line "Select one and
press Ctrl+C to copy it."

**The Search bar**: with one search, the window's primary button for as long
as the panel is open, **Search on the trade site**, with an outward-arrow mark after
the text (hidden from screen readers) and the accessible description
"Opens the trade site in your web browser". It sends `open_trade_search
{}`, with no arguments; Rust opens the link it built from its own state in
the default browser. It is enabled only when the view says a search can
be opened; while disabled, the line beside it says why, as Rust sends it.
A failure to open shows in the status line with `!`.

**A search for each base type.** One link names one base type (as far as
anything read of the site's search shows; a static reading), so with several
(or with any jewel, where only some kinds fit) the bar holds a button for each
of the view's `searches` in place of that one button: the line "One search for
each base type:", then "Search <base type>" with the same outward arrow and
description, side by side while they fit. Each sends `open_trade_base { base
}`, the name alone, and opens one page. A base type that cannot take the picks
is not dropped: its button is disabled beside Rust's reason (`Cannot roll #%
increased Armour.`), which is also its description. In the search for a base
to finish the craft each button has Rust's `asks` beside it (`Rare only, a sum
of 257 or more`), since the bases may differ. They are equal choices, so they
are secondary buttons and the bar has no primary one. They scroll past four
rows, and past two below 880 px, so ten of them never take the pane.

### Each state

- **No class** (the panel just opened, the default): Item class on
  "Choose a class", Base types saying "Choose an item class to see its base
  types."; the Modifiers column says "Choose
  an item class to see its modifiers."; no count line, no link; the
  Search button disabled beside Rust's `Choose an item class.`
- **No base**: a class chosen, no base type checked; Modifiers
  says "Choose a base type to see its modifiers."; disabled beside
  `Choose a base type.`
- **No pick**: the base's rows, each with its weight, none checked; no
  count line, no link; disabled beside `Pick at least one modifier.`
- **Picks on one side only**: the link shown and the button enabled; the
  count line says the search asks for one, and why.
- **A floor picked, the level blank**: the field shows the suggested item
  level as its placeholder, the help line says the search uses it, and the
  link's item-level filter is that level.
- **A refusal**: a `set_trade_search` Rust refuses (a base the class does
  not have, a modifier the base does not offer or cannot search, a ninth
  pick, an item level out of range) changes nothing: the panel shows the
  last view, and the status line says why with `!`. A selection Rust
  cannot make a link for (the link would pass 2,000 characters) shows no
  link, and the line beside the disabled button is Rust's reason, starting
  with `!` and in the warning colour.
- **Link ready**: a prefix and a suffix picked, Both slots on: the count
  line asks for two, the link is shown, the Search button is enabled. Its
  click writes `trade: opened, <n> modifiers, at least <k>` to the
  diagnostic log (counts only) and the status line says the search opened
  in the browser.
- **Fractured, one pick** (since 1.0.1; the view fixture
  `trade-fractured`): "A rare base with a fractured modifier" chosen, no
  Match group, rows
  without a fractured stat disabled with their reason, one pick: the count
  line asks for that modifier fractured, the link is shown and the Search
  button is enabled.
- **Fractured, several picks**: the same, with the Search button disabled
  beside Rust's `! A fractured search takes one modifier: remove <n>.` and
  no link; the picks are all kept.
- **A base to finish this craft** (`trade-craft-start`): the panel opened from
  an item nobody holds: the third choice, It must carry on "As good as the
  hardest one", the count line, the notes, the link and the Search button.
- **Several base types** (`trade-several-bases`): a button for each in the
  Search bar, one greyed with its reason, the links folded away.
- **Any base type** (`trade-any-base`): one link and the one Search button, the
  kinds of base to skip named under the count line.
- **Any base type, none fits** (`trade-any-none-fits`): no link; disabled
  beside Rust's `! No Gloves base can roll all 2 modifiers together: remove
  one.`

### The trade panel's Rust-produced copy

The page renders these as sent; `ch-app`'s tests pin each form.

| What | Form |
|---|---|
| Class and base names | Rust's, from the shipped data (`Rings`, `Sapphire Ring`) |
| Modifier text | as the data writes it, a line each (`+# to maximum Life`) |
| Weight | one decimal, `12.4`; the source `spawn` or `default`, and for a default its reason. Since 1.0.1 a real weight's source line, `weight: pre-1.0, poe2db fetched <date>` (`weight: poe2db fetched <date>` on a class 1.0 added), with `; Craft of Exile 2 read <date>` when both are counted, or `weight: Craft of Exile 2 read <date>, poe2db shows only its placeholder` |
| Fractured search (since 1.0.1) | the count line `The search asks for a rare item with <modifier> fractured.`; why there is no link, `! A fractured search takes one modifier: remove <n>.`; a disabled row's reason, `no fractured stat for this modifier on the trade site` |
| Floor options | `Any tier` (the default), then `At least T<n>` per reachable tier |
| Suggested item level | a whole number, the level the most demanding picked floor tier needs (`65`); none with no floor picked. The page writes it into the field's placeholder and the help line |
| Not searchable reason | `more than one line; the trade site lists each line as its own stat`, `no trade site stat for this text` |
| Count line | `The search asks for two: one prefix and one suffix.`, `The search asks for at least one of your picks.`, `Your picks are all suffixes and a magic item holds one, so the search asks for one.` (prefixes alike) |
| Why there is no link | `Choose an item class.`, `Choose a base type.`, `Pick at least one modifier.`, `! Too many modifiers for one link: remove one.` |
| Pick limit | `At most 8 modifiers in one search.` |
| Base limit | `At most 10 base types in one search.` |
| Base to finish the craft, count line | `The search asks for a rare base with at least one of your picks at its floor or better, worth at least as much as the hardest of them alone: a weighted sum of 257 or more. The hardest is the pick worth the most at its floor. Results come cheapest first.`; `a magic base` or `a magic or rare base` alike, `at least two of your picks, each at its floor or better`, `a least weighted sum, for each base type its own` when they differ, no sum in "At least one of them", and `The odds of these modifiers are not known, so each counts the same` in place of what "hardest" means with a default weight |
| Base to finish the craft, notes | `Magic bases are left out: the helper does not make a magic base rare when its wanted prefix is below its two best tiers. Ask for T2 or better on +# to maximum Life and Adds # to # Physical Damage to Attacks to include them.` when a wanted prefix below its two best tiers is the only cause: each such pick by its name in the panel, with the lowest tier that would do, picks with different tiers each with their own (`T2 or better on <pick> and T3 or better on <pick>`). The tiers are those of item level 82, where every tier can roll (or of the level asked for, when higher), whatever the craft's own level is. When every pick can start the craft on a magic base of the lowest item level that can take the picks and the targets, or of the level asked for when that is higher, a second line follows: `That is so at item level 82. At item level 60 a magic base can start this craft with your picks as they are, but the search asks only for a lowest item level, so it leaves those out too.` For any other cause, `Magic bases are left out: not every one of your picks can start this craft on one.` (`Rare bases` alike), `No route was found from a base with one of your picks: check the routes after you grab the base you buy.`, or, when the engine cannot be asked, `Whether a magic or a rare base has a route could not be checked: <why>.`; when a minimum sum is wanted and cannot be asked for, `No minimum worth is asked for: a chosen modifier has no number the trade site could add up.` or `No minimum worth is asked for: some of the chosen modifiers have no known weight, so the hardest one cannot be told.`; then always `Before you buy, look at the base's other modifiers: the search does not ask for free slots, and a low tier of one of your picks still adds a little to the sum but blocks that modifier.`; a note of some base types alone starts with the name |
| What one base type's search asks for | `Rare only, a sum of 257 or more`, `Magic only`, `Magic or rare` |
| Why a base type has no search | `Cannot roll #% increased Armour.` |
| Kinds of base to skip | `Skip these in the results, which cannot roll every pick: Armour and Evasion; Armour and Energy Shield.` |
| Any base, none fits | `! No Gloves base can roll all 2 modifiers together: remove one.` |
| League | the saved league's id (`Conquerors of Wraeclast`) |
| League note (since 1.0.1) | `The saved league is not in the current list and may have ended.`; null while a list holds the league. It names no league |
| The link | `https://www.pathofexile.com/trade2/search/poe2/<league>?q=<query>`, both percent-encoded; in the search for a base to finish a craft the query's `:` and `,` stay literal |
| Status lines | `Opened the trade search in your browser.`, `! Couldn't open the browser: <error>`, the refusal reasons, the count of picks a new base dropped |
| Settings, Trade note | `Refreshed: 6 leagues from the trade site.`, `Refreshed: 5 leagues from the trade site; 1 skipped.`, `! Not refreshed: <reason>. The list and your league are unchanged.`, `! League not saved: <reason>.`; while the saved league may have ended, the league note above, alone or after one of these |

### The trade panel's UI-owned copy

Buttons: "Find a base on trade", "Back to the craft", "Search on the trade
site", "Search <base type>", "Change". Headings and labels: "Find a base on
trade", "Base", "Item class", "Base types", "Any base type", "Filter base
types", "Chosen: <names>", "One search for each base type:", "Trade links:
<n>", "Trade link for <base type>", "Minimum item level", "Modifiers", "Filter
modifiers", "Prefixes", "Suffixes", "<n> picked", "Floor for <modifier
text>", the tag "default", "Not searchable on trade: <n>", "prefix",
"suffix", "Match", "Both slots", "At least one", "League", "Trade link",
and since 1.0.1 "Search for", "A magic base", "A rare base with a
fractured modifier", and the lines "Carries your picks; you craft it
from magic." and "Has your one pick fractured, so a Chaos reroll keeps
it.", and since `crafting-helper-imaginary-base` "A base to finish this
craft", "Already carries one or more of your picks; you craft the rest.", "It
must carry", "At least one of them", "As good as the hardest one", "Two or
more" and their three lines (§ "The controls"), "Not on <base types>" and "Not
on these kinds of base: <kinds>" (1.0.1's tag on the fractured choice and its line are gone since
1.0.2).
Placeholders, hints and help: "Choose a class", "Choose an item class to see
its base types.", "No base type matches “<text>”.", "Select one and press
Ctrl+C to copy it.", "The trade site shows a result's total of them as its
Weighted Sum.", "Optional.
Empty searches any item level; a higher level reaches better tiers." (no
floor picked), "Optional. Empty searches item level <n> and up, which your
tier floors need; a higher level reaches better tiers." (a suggestion
shown, `<n>` the view's `suggested_item_level`, also the field's
placeholder),
"A prefix and a suffix from your picks.", "Any one of your picks.",
"Weight: higher is rarer. 12.0 means about 1 in 12 modifiers added to that
side of this base is this one, at the floor or better. The search ranks
results by these weights. Most weights are poe2db's, from before 1.0 except
on the classes 1.0 added. Where poe2db has none, or still shows one that patch
1.0.1 changed, they are Craft of Exile 2's. A picked modifier says which.", "“default” marks a side where some modifier
has no known weight, so all its modifiers count the same; a picked modifier
says why.", "Choose an item class to see its modifiers.",
"Choose a base type to see its modifiers.", "No modifier matches
“<text>”.", "Select it and press Ctrl+C to copy it.", and the accessible
description "Opens the trade site in your web browser". The Settings
window's Trade section: "Trade", "League", the refresh button's
accessible name "Refresh the league list from GGG's exchange data" (from
the trade site until `crafting-helper-1-0-cost`), "Refreshing the league
list…" and its help line; and the Cost section's "Cost", "Show average
cost" and its help line (§ "Settings window"). The Cost section's note,
"Prices are asked for the next time the helper opens.", is Rust's
(`show_cost_note`).

## Settings window

A second, small window (`settings.html`, `src/settings/`), adapted from the
waystone roller's and drawn from the same tokens: 440 × 720 at scale 1, not
resizable, titled "Crafting Helper Settings", opened from the header's
button. It renders the shell's `SettingsView` and keeps no copy of its own;
every control sends one command and waits for the next view. Its sections
are listed in `sections.ts`, in order, each with its heading, its region and
the divider before it; a later setting is a new entry there.

From the top:

- **Settings** (the window's `h1`, small caps).
- **Appearance**: one native select labelled "Theme", "Exile" or "Claude",
  sending `update_settings { theme }` with `exile` or `claude` (§ "Theme");
  the view's value is selected (`exile` by default). The section carries
  `data-theme-setting`, which the legacy pixel comparison removes.
- **Grab**: the current hotkey in a `kbd`, the help line "Press Ctrl+Alt+C
  in the game to copy an item, then this hotkey to grab it. It cannot be
  Ctrl+Alt+C, the game's own copy.", a text field ("e.g. Ctrl+Alt+G") with
  **Set** (Enter sets it too; disabled while the field is empty), and the
  status of the last change (`hotkey_status`, polite live region; an error
  starts with `!`). The field is cleared on Set; the hotkey shown is always
  the view's.
- **Overlay**: two controls, each saving itself (one save model, as the
  rest of the window):
  - **Position**, a native select labelled "Position" with the six places
    in reading order, "Top left", "Top center", "Top right", "Bottom
    left", "Bottom center", "Bottom right", sending `update_settings {
    overlay_position }` with `top-left` … `bottom-right`; the view's value
    is selected (`top-center` by default). Help line: "Where the step
    panel sits in the game's window while a craft is guided."
  - **Read the item from the screen**, a switch styled as Updates' switch,
    sending `update_settings { screen_watch }`; on by default. Help line:
    "After each step, hover the item in the game and the helper reads it.
    Copies of the screen stay in memory; nothing is saved or sent. Off:
    grab the item after each step."
  The select offers only the six names the app takes, so the page cannot
  send a position the app refuses; should the shell refuse a change all the
  same, the saved value stays, the next view shows it and the bridge logs
  Rust's reason, as it does for the blocked list (the view carries no
  status line for this section; the audit's finding 3). The section sits
  after Grab because both shape
  the craft loop; the page grows past the window's 720 px with it, and
  scrolls as a whole (as it already does in `install-downloading`), so
  Updates, the least-used section, is the one below the fold.
- **Blocked currencies**: the help line "Currencies the helper never
  suggests. Pick them by name.", the count ("3 blocked", or "No currency is
  blocked."), and the currency picker (§ "The currency picker") over the
  saved list, without tags. Every change sends the whole list of ids with
  `update_settings`. Every id must be one of the catalogue's, with no
  repeats, so the list holds at most the whole catalogue; a saved id the
  catalogue no longer holds is dropped at load and counted in the status.
- **Trade**: the league the trade panel's search opens in (§ "Find a base
  on trade"). One row, then a help line and a note line:
  - **League**, a native select labelled "League", and beside it, on the
    same row, the **refresh icon button**. The select's options are the
    view's offered leagues, in the view's order, each option's text and
    value the league's id as the site writes it ("Conquerors of Wraeclast",
    "HC Conquerors of Wraeclast"); the saved `trade_league` is selected. A
    change sends `update_settings { trade_league }`. The row is the theme's
    40 px row height; the select stretches to the icon button's 32 px, so
    the two controls share one height, 8 px apart.
  - What the select offers, all Rust's: **before any refresh**, the four
    leagues this version shipped with (`SHIPPED_TRADE_LEAGUES`: Conquerors of
    Wraeclast, HC Conquerors of Wraeclast, Standard,
    Hardcore, in the site's order); **after a refresh**, the site's poe2
    leagues from the answer, in its order, for this run only (the list is
    never saved; the next start offers the shipped four again and sends
    nothing). In both, **the saved league is always offered**: appended
    last when the list lacks it, so a league saved from an older list
    never disappears and is never refused for being missing.
  - The **refresh icon button**: a secondary button, 32 × 32 px, square,
    with a circular-arrow mark drawn in SVG (hidden from screen readers;
    no icon font) and no visible text; its accessible name is "Refresh
    the league list from GGG's exchange data", and the same words are its
    `title`, so a mouse user who does not know the mark can hover it. Its click sends
    `refresh_trade_leagues {}`, with no arguments. **Busy**: while the
    view says the list is refreshing, the button is disabled and carries
    `aria-busy="true"`, the mark stays still (no spinner; § "Accessibility",
    motion), and the note line reads "Refreshing the league list…". Rust
    returns the view at once marked refreshing and sends the next one when
    the answer is in; a click while one runs sends no second request (Rust
    refuses it even if the page let it through). The select stays usable
    meanwhile.
  - The help line: "The league the trade search opens in, and the one
    prices are for. The refresh button asks GGG's public exchange data
    (web.poecdn.com) which leagues traded in a recent full hour, and adds
    them to the list; it reads league names, never prices. Nothing is sent
    until you click it, and the new list lasts until the app closes."
  - The **note line** (polite live region, as Grab's status): empty until
    something happens this run, unless the saved league may have ended: then
    it carries the league note from the start, unmarked (since 1.0.1); after
    a refresh, Rust's note, how many leagues the list now holds and how many
    entries were skipped (§ "The trade panel's Rust-produced copy"); after a
    refused refresh, Rust's reason starting with `!` and in the warning
    colour, saying the list and the league are unchanged. A refused
    `trade_league` patch (a name over 64 characters, empty after trimming,
    or with a control character; the select cannot send one, but the shell
    refuses it all the same) shows its reason here too, and the saved league
    stays selected.
  **Nothing is requested until the icon is clicked**: not at start, not
  on opening Settings or the trade panel, not on a timer, after an update
  check or on a settings patch. The section sits after Blocked
  currencies and before Updates, so Updates stays the last section.
  - **The refresh's wording as built** (`crafting-helper-1-0-cost`,
    which moves the refresh to GGG's documented exchange data and reads
    league names only): the name and the help line above. Two words
    differ from the reviewed direction, on the re-plan's two defaults:
    the host named is the one contacted, `web.poecdn.com`, where the
    direction said "(pathofexile.com)"; and the hour is "a recent full
    hour", where the direction said "the last full hour", because
    `ch-app`'s `hour_to_ask` asks for the hour before the last ended one
    (the latest hour that ended at least an hour ago), the rule of
    `price-feed-research.md` § "The hour the app asks for". Rust's note says what was added, not
    replaced (`Refreshed: 9 leagues, 2 of them added from GGG's exchange
    data.`, or `…from GGG's exchange data, none of them new.`), and a
    refused refresh keeps its form with the new source's reason
    (`Not refreshed: GGG's exchange data answered 503. …`). Busy, the
    mark, the row and the note line stay as above. The list offered is
    the shipped one, then what this run's refreshes added
    (`trade-league-refreshed`).
- **Cost** (`crafting-helper-1-0-cost`; after Trade, before Updates): one
  switch row, *Show average cost*, styled as Updates' switch and saving
  itself like every other control here, **off by default** and off
  unless saved as on. Its help line, as built: "Off: the helper sends no
  price request and shows no cost. On: each time the helper opens, it
  asks GGG's public exchange data (web.poecdn.com) once for a recent full
  hour, and shows the average cost at your trade league's prices in that
  hour beside each step and the craft." (the host and the hour as in Trade's help line; the league is
  where the prices are read, not something the request sends). Turned on
  mid-run, the line under it (polite live region, as Grab's status, and
  part of the switch's description) reads Rust's "Prices are asked for
  the next time the helper opens."; saved on, or off, it is empty. The
  switch shows the view's value, not the click's, until the next view.
  The price fetch's failure is not shown here but beside the costs.
  Chance has no row: it is always shown.
- **Updates**: the waystone roller's section, word for word with the app's
  name: the *Automatically check for updates* switch (off), its help line,
  the check's and the install's status lines, the download bar with its
  numbers and **Cancel**, the install's one button, **Check now**, and
  "Version <running version>"
  ([`docs/waystone-roller/ui-design.md`](../waystone-roller/ui-design.md)
  § "Settings window" has each state).
- **Created by ST4H**, the window's footer, plain text.

No button, link or state of the Settings window opens a release page or a
browser. The app opens two pages, both from the main window: Craft of
Exile, from its header button, and the trade site's search, from the trade
panel's search button (§ "Find a base on trade"). Two sections here send
requests: Updates (its check and its install), and Trade, whose refresh
icon asks GGG's exchange data (`web.poecdn.com`) for one hour and reads
its league names (the trade site's league list until
`crafting-helper-1-0-cost`). Cost's switch, when on, adds one price
request each time the helper opens; with it off, the refresh stays the
only thing that contacts that data. The window names that host, and no
other, in the Trade and Cost help lines, as plain words, never a link.

## States

Each state is a fixture, written by `ch-app`'s `tests/fixtures.rs` by
driving the app, and rendered by the page's tests. The catalogue the
pickers read is `fixtures/catalogue.json`, written by the same test.

| Main window (`fixtures/views/`) | What it shows |
|---|---|
| `empty` | Nothing grabbed: the two steps, the default hotkey, no status; craft mode none |
| `grabbed-item` | A hotkey grab of an item's text, "from the hotkey"; the craft part as that grab leaves it |
| `grab-refused` | A later press found an empty clipboard: the last grab kept, `!` the reason |
| `grabbed-not-item` | A paste of text that is not an item, "from a paste", `!` the warning; craft mode refused |
| `hotkey-taken` | Another program holds `Ctrl+Alt+X` at the start: `!` the status naming it |
| `overlay-active` | Guiding with the game in front: the overlay is visible with every row of an active guide, `top-center` |
| `overlay-not-in-front` | Guiding with another window in front: the overlay is hidden |
| `craft-prefilled` | Planning right after the grab: the item's own two modifiers ticked as targets at their tier and tagged "target", the route the engine previews for them |
| `craft-planning` | Targets chosen with their floors, listed again above the route's steps; steps that name their target modifiers and show their odds, all unknown since the 1.0 data (a ring suffix has a modifier with no real weight); Start crafting enabled |
| `craft-fallback` | A blocked currency and the step's fallback line; Blocked for this craft open, the entry tagged with its source |
| `craft-no-route` | Targets no blueprint reaches (Chaos Orbs and Orbs of Annulment blocked): one line per rejected blueprint; Start crafting disabled with its reason |
| `craft-close-side` | The owner's 2P/1S belt on the state-ordered `close-a-side`: the fill step `Exalted Orb with Omen of Greater Exaltation and Omen of Dextral Exaltation, for any modifier`, then the slam on the one open side with no side omen and no side phrase (`Perfect Exalted Orb for +# to Armour`), Omen of Sinistral Necromancy blocked for the craft, so each step carries the Fallback line `… instead of a desecration: Omen of Sinistral Necromancy blocked`; the source line without its web addresses |
| `craft-last-desecration` | The same belt with nothing blocked: Armour, the last target missing, is desecrated on the prefix side (`Use Omen of Sinistral Necromancy, then apply the Preserved Collarbone; the desecrated modifier will be a prefix, for +# to Armour`), then revealed with Omen of Abyssal Echoes; the desecration "odds unknown", and the reveal too since the 1.0 data (a belt prefix has a modifier with no real weight), no Fallback line |
| `craft-side-full` | The belt right after its targets are set: two prefixes on it and Armour chosen fill the prefix side, so every other prefix choice, desecrated prefixes included, is greyed with the tooltip `Prefixes full: 2 on the item + 1 chosen = 3 of 3`; the chosen prefixes and every suffix choice stay enabled. The state to look at the greyed rows in |
| `craft-relaxation` | A magic Heavy Belt with Fire, Cold and Lightning Resistance at T2: no route, and under "No route reaches these targets." the tier relaxation `Lower +#% to Fire Resistance from T2 to T3: Greater Essence of Insulation adds it at T3, which unlocks a route.` with **Lower to T3** and **Keep T2**, above the rejections |
| `craft-blocker` | The same belt with the relaxation accepted (Fire at T3) and the essence-and-desecration route chosen: the reveal step's Blocker line under its odds, naming the two Strength desecrated suffixes and the suffix exalt's chance before and after; every other step without one. Every belt suffix has a real weight, so this is the view with known odds: the reveal's estimate (`~12% (an estimate: …)`), the exalt's chance and the Blocker line, all three saying `pre-1.0 weights from poe2db` |
| `craft-essence-swap` | A rare ring whose suffix side is full (a fractured Fire Resistance, an unrevealed desecrated suffix, Dexterity) on the fractured essence swap: the essence step names what it removes and the fractured suffix that stays, and its Survival line under its odds gives the unrevealed suffix's 1 in 2 and the step if it stays and if it goes; the reveal step without one. Since 1.0.1, the fractured notice at the top of the route part (`+23(21-25)% to Fire Resistance is fractured and not a target: it holds a suffix slot for good. Your targets still fit: 3 of the 3 suffixes.`), the one view that carries it |
| `craft-reroll-fractured` (since 1.0.1) | A rare with a fractured target: the Chaos reroll route, its annulment steps naming the fractured modifier that stays, the Chaos Orb step with its average tries, the route's Chance line and its Average uses line |
| `craft-reroll-choice` (since 1.0.1) | A rare with no fractured modifier and a target at its floor: both reroll routes in the select with their short chances and "· recommended" on one, the Recommended line with both routes' numbers and its assumption, the annul-down route previewed, so its third annulment's Risk line names the fracture-first route as the one that keeps the target. The Fracturing Orb step's Note line is on the other route, which `crates/ch-app/tests/route_chance.rs` previews |
| `craft-reroll-split` (since 1.0.1) | The ring of `ch-engine`'s `reroll-safe-swap` (a fractured Mana target; a lower tier of the missing Mana Regeneration Rate and a Lightning Resistance) on the Chaos reroll: the annulment as step 1, then the split removal's two outcomes, each with its line and share: where the lower tier went, Essence of Hysteria as step 2 with its Reached line; where it stayed, the Chaos Orb as step 2 with its average tries |
| `craft-swap-refused` (since 1.0.1) | A swap currency whose modifier's family is on the item: the step taken instead with the Fallback line naming the refusal, what would make it usable and the simulator label |
| `craft-refused` | A grab the engine refuses: "Can't plan this item", the reason, the grabbed text |
| `craft-guiding` | The guide on its first step: instruction, odds, both branch lines, try 1, "No step taken yet." |
| `craft-miss` | After a miss: the "Last:" line and History's Miss entry with its summary, the step the miss led to |
| `craft-miss-clean` | The belt's craft after the slam on its open side missed: Step 3, the engine's Orb of Annulment with Omen of Sinistral Annulment (a whittle would take a target), its odds, no Fallback line, both branch lines saying the item picks the next step; since 1.0.5 the last-resort offer above it, the removal being one that may take a target |
| `craft-replan` | Status Replan with its reasons; End craft primary |
| `craft-done` | Status Done: "The craft is done.", the whole history |
| `craft-watching` | Guiding with the screen watch reading and no tooltip: the watch line `Watching: …` |
| `craft-screen-hit` | A hit read from the screen: "Last:" and History's entry "from the screen", the next step |
| `craft-screen-unexpected` | An unexpected change read and not applied: the step and item kept, the watch line in the warning colour |
| `craft-watch-off` | `screen_watch` off: `Screen reading is off: …`; grabs drive the guide as in M5 |
| `craft-watch-unavailable` | No English OCR: `Can't read the screen (no English OCR): …` |
| `craft-mark-offer`, `craft-mark-step`, `craft-forge` (since 1.0.4) | A missed reveal with the offer to mark it (cost off); the offer taken, the mark step current and the history empty; the forge step with its final warning and one Bloodmark's outcome |
| `craft-last-resort-offer`, `craft-last-resort-step`, `craft-forge-awaited` (since 1.0.5) | The prefixes full with a target missing, and the last-resort offer (cost off); the offer taken, the mark step current with its chance, miss and final warning; the Forgemark on the item, named, and the forge its target waits for, whose miss ends the craft |
| `craft-bloodforged-target` (since 1.0.5) | An amulet with a Bloodforged modifier chosen: the picker's last group with its note, every other row disabled with its reason, `odds unknown` for it in the picker, the chosen list, the route's target list and its mark and forge steps |
| `craft-imaginary` (`crafting-helper-imaginary-base`) | A white Sapphire Ring at item level 82 planned without an item, no target yet: "Planned base" and the note under its facts, the picker folded under it, *Find a base on trade* the main button, Start crafting disabled with Rust's reason |
| `craft-imaginary-targets` (`crafting-helper-imaginary-base`) | The same with the three resistances as targets: the route, chance and tries a white ring has; Start crafting still disabled |
| `grab-unknown-mark` (since 1.0.5) | A mark in a wording the helper does not know: the item refused, the line quoted and where to report it |
| `trade-empty` | The trade panel just opened over a planning craft: no class chosen, the Search button disabled with `Choose an item class.` |
| `trade-picking` | Rings, Sapphire Ring, item level 75, one prefix and one suffix picked at Any tier, Both slots: the count line asks for two, every row's weight (each suffix's the default, with the picked one's reason), the link shown, Search enabled |
| `trade-one-side` | Two suffixes picked: the count line says the search asks for one and why; the link shown |
| `trade-default-weight` | A jewel base: every weight tagged "default", the picked rows' `default: <reason>` lines, the legend above the groups |
| `trade-floor` | Boots, Bangled Sandals, the item level blank, movement speed picked at least T2: the field's placeholder `65`, the help line saying the search uses item level 65 and up, the link's item-level filter 65 |
| `trade-refused` | After `trade-picking`, a `set_trade_search` naming a base the class does not have: `!` the reason in the status line, the selection and the link kept |
| `trade-fractured` (since 1.0.1) | "A rare base with a fractured modifier" with one pick: no Match group, the count line asking for it fractured, the link shown, rows without a fractured stat disabled with their reason |
| `trade-from-craft` (since 1.0.2) | The panel opened over a planning craft and filled from it: the three resistances at their floors, leading as "From the craft" |
| `trade-craft-start` (`crafting-helper-imaginary-base`) | Opened over an item nobody holds, four targets at T3: "A base to finish this craft", It must carry on "As good as the hardest one", the count line with the sum, the note that magic bases are left out and what to look at before buying |
| `trade-several-bases` (`crafting-helper-imaginary-base`) | Three Gloves base types, two picks: a button for each, Barbed Bracers' greyed beside `Cannot roll #% increased Armour.`, two links folded away, that row's "Not on Barbed Bracers" |
| `trade-any-base` (`crafting-helper-imaginary-base`) | The same picks with *Any base type*: one link by the class, the kinds of base to skip |
| `trade-any-none-fits` (`crafting-helper-imaginary-base`) | Any Gloves with two picks no kind of base rolls together: no link, the Search button disabled beside `!` the reason |
| `prices-asking`, `prices-ready`, `prices-none` (`crafting-helper-1-0-cost`) | *Show average cost* saved on and nothing grabbed: the price request in flight, read, and failed. The page draws nothing of them without a route |
| `cost-priced` | The fractured target's Chaos reroll, priced: the Cost line per attempt, the thin mark, the stamp, the empty Base price field, each step's cost |
| `cost-compared` | Both reroll routes priced: the recommendation compares cost per finished item, the base not counted |
| `cost-base-price` | A base price of 5 typed: the per-item cost with the base counted, the field showing `5` |
| `cost-partial` | The blocker's belt with an omen in no market and an unknown step: the partial total, two steps with no cost line |
| `cost-no-trades` | No trades in the league that hour: the Cost line says `No prices: …`, no number, no field, no step's cost; the recommendation by uses |
| `cost-old-league` | The league changed after the prices were read: the costs stay, the stamp names the old league |

| Settings window (`fixtures/app-settings/`) | What it shows |
|---|---|
| `idle`, `checking`, `up-to-date`, `available`, `no-release`, `failed` | Each state of the update check |
| `install-unsigned`, `install-downloading`, `install-verifying`, `install-restarting`, `install-failed` | Each state of the install |
| `hotkey-refused` | `Ctrl+Alt+C` asked for: `!` the refusal, the old hotkey kept |
| `blocked-currencies` | Three catalogue items blocked, checked by name in the picker |
| `overlay-settings` | The Overlay section with a position other than `top-center` and the screen watch off |
| `trade-league` | The Trade section with a league other than the default selected, the shipped list offered, no note |
| `trade-league-refreshing` | A refresh running: the refresh button disabled and busy, "Refreshing the league list…" |
| `trade-league-refreshed` (`crafting-helper-1-0-cost`) | A refresh that added two leagues after the shipped four: Rust's note says how many and how many added |
| `trade-league-refresh-refused` | A refused refresh: `!` the reason in the note line, the list offered before and the saved league kept |
| `cost-on` (`crafting-helper-1-0-cost`) | *Show average cost* saved on: the switch on, no note |
| `cost-turned-on` | Turned on in this run: the switch on and "Prices are asked for the next time the helper opens." |

Every view fixture carries the overlay part, the watch line and the trade
part (closed in every fixture but the `trade-*` ones), and every settings
fixture `overlay_position`, `screen_watch`, `trade_league` and the offered
leagues, so the page tests render the new fields in every state. The overlay page renders any view
fixture: `overlay-active` for an active guide, `craft-replan` and
`craft-done` for those statuses.

## Browser preview

Outside Tauri (`npm run dev`, port 1422) each page renders a fixture chosen
by the query's `state`: `http://127.0.0.1:1422/?state=empty` (default
`grabbed-item`; the craft window's states are `?state=craft-planning` and
the other `craft-*` names, where *Plan this base* and its class select log
`plan_base`),
`http://127.0.0.1:1422/overlay.html?state=overlay-active` (the default; any
view fixture's name works, `craft-done` for instance, and `scene=bright` or
`scene=dark` paints a flat white or near-black stand-in for the game behind
the panel, in the preview only, so its legibility over both can be
checked; the preview draws the page at the window's 480 × 168 inside a
dashed outline, so the panel's height and anchoring show), and
`http://127.0.0.1:1422/settings.html?state=install-downloading&scale=2`
(default `idle`; `scale` zooms the page as the webview's scale would). The
pickers read `fixtures/catalogue.json`. Commands are logged, not acted on: a
paste is not shown as a grab, a target change does not re-plan, the
Craft of Exile button logs `open_craft_of_exile` and opens nothing, the
trade panel's states are `?state=trade-picking` and the other `trade-*`
names (a pick logs `set_trade_search`, the Search button logs
`open_trade_search`, and each base type's button in `trade-several-bases`
logs `open_trade_base`, all opening nothing), and the Settings window's
`?state=trade-league` and the other `trade-league-*` names show the Trade
section, whose refresh button logs `refresh_trade_leagues` and requests
nothing. The average cost's states are `?state=cost-priced` and the other
`cost-*` names (the Base price field logs `set_base_price`), and the
Settings window's `?state=cost-on` and `?state=cost-turned-on` show the
Cost section. Since 1.0.2 the fracture offer shows in `?state=craft-reroll-choice`
(cost off) and `?state=cost-compared`, `?state=cost-base-price`,
`?state=cost-fractured-base`, `?state=cost-no-trades` and
`?state=cost-old-league` (cost on, the same belt; `cost-priced` and
`cost-partial` carry none, their items being ones the orb's offer rules
out),
its Preview buttons logging `choose_route`; the better route shows in
`?state=craft-better-route` (cost off) and `?state=cost-better-route`
(cost on), `?state=cost-better-route-fracture` is the cost-on
proposal with a fracture column (three columns), and
`?state=cost-better-route-destructive` the cost-on proposal whose current
route still holds a Fracturing Orb that can end the attempt (its Chance
row a percent, its two cost lines different), its buttons logging `keep_route` and `switch_route` and the
block staying as it is. Since 1.0.4 `?state=craft-mark-offer` shows the
offer to mark a missed modifier (cost off), `?state=craft-mark-step` the
mark step after it and `?state=craft-forge` the forge step; since 1.0.5
`?state=craft-last-resort-offer`, `?state=craft-last-resort-step` and
`?state=craft-forge-awaited` the last resort's three,
`?state=craft-bloodforged-target` the picker's Bloodforged group and
`?state=grab-unknown-mark` the refusal of an unknown mark. The
fixtures are reached only on the dev server, so the release bundle carries
none.

## Accessibility

- Native controls throughout (button, checkbox, select, text input, list,
  `details`) so keyboard and screen reader behaviour comes from the
  platform. The target choices and the currency picker are checkbox lists
  in labelled groups, not custom widgets.
- Every floor select is labelled with its modifier ("Floor for <modifier
  text>"); every Remove button names what it removes.
- A visible focus ring (`--color-edit-accent`) on every control, the
  grabbed text block included.
- The status line is the one polite live region in the main window (and
  the Settings window's status lines in theirs); an error is told by `!`
  and words, an outcome and a guide status by a word, not colour alone.
- When the mode changes (Start crafting, End craft, a grab that starts
  planning), focus moves to the new mode's first heading, so a keyboard
  user is not left on a control that is gone.
- The Craft of Exile button says it opens the web browser (its visible
  mark and its accessible description), and so does the trade panel's
  Search on the trade site; Find a base on trade, which opens a panel in
  the app, carries no such mark and says whether the panel is open
  (`aria-pressed`).
- Opening the trade panel moves focus to its heading; closing it moves
  focus back to the button that opened it, the header's or the Start bar's
  (the header's when that one is gone).
- *Plan without an item* is native controls in tab order: the class select,
  the filter, the base types as one radio group (one tab stop, the arrow keys
  move in it and send nothing), the level, Plan this base. The disabled button
  says why in text beside it. An item nobody holds is told by the words
  "Planned base" and Rust's note, not by a colour.
- The trade panel's base types are native checkboxes in a labelled group,
  *Any base type* first, each a tab stop that Space toggles; the filter before
  them shortens the way, and "Chosen: …" names what is checked. At the limit
  the disabled ones are described by Rust's line.
- The buttons of several base types are a group labelled by its line. Each
  names its base type and says it opens the web browser; a disabled one is
  described by its reason, which also stands beside it.
- The trade panel's modifier rows are checkboxes in two labelled groups;
  each row's weight sits inside its label, so a screen reader hears "+# to
  maximum Life, weight 12.4" (", default" after a default weight). Rows
  that cannot be searched carry no checkbox. The trade link is a read-only
  field the keyboard can reach and select, never a link.
- The Trade section's refresh button is an icon with an accessible name
  ("Refresh the league list from GGG's exchange data"; "…from the trade
  site" before `crafting-helper-1-0-cost`), disabled and `aria-busy` while
  refreshing; its note line is a polite live region.
- The Cost section's *Show average cost* is a native checkbox with
  `role="switch"`, named by its label and described by its help line and
  its note line, a polite live region. The Base price field is a text field
  with `inputmode="decimal"`, labelled "Base price (Exalted Orbs)" and
  described by its help line.
- The fracture offer (since 1.0.2) is a group labelled by "Fracture this
  item"; its odds disclosure is a native `details`, and each Preview
  Route button names its route. After a Preview, focus moves to the route
  select, which then holds that route; the status line announces it.
- The better route (since 1.0.2) is a group labelled by its heading, each
  column's heading a real heading, and each Keep or Switch button
  described by its column's title. It never takes focus when it appears;
  the status line announces it. Keep and a switch move focus to the
  Current step's heading; a refused switch leaves focus on its button.
- The offer to mark a missed modifier (since 1.0.4) and the last-resort
  offer (since 1.0.5) are each a group labelled by its heading, which
  describes both its buttons; the cost and chance disclosures are
  native `details`. Announcement and focus are the better route's.
- A disabled Start crafting says why in text beside it, on an item nobody
  holds too, where the reason is Rust's.
- End craft's in-place question is a group with its sentence as the label;
  focus moves to its Keep crafting button when it opens, so a second
  Enter does not end the craft.
- The watch line and the overlay's warning rows are told by their words
  (each says what to do), not by the warning colour alone; a History
  entry's source is a word, not a mark.
- The overlay cannot take focus and is not a live region; everything it
  shows is also in the main window, where the status line announces it.
- The Settings window's Position and League selects and screen-reading
  switch are native controls with visible labels; the switch's state is its checked
  state, as Updates' switch.
- Text contrast from the tracker's tokens; on the overlay over a white
  scene, 12:1 for primary text and 4.7:1 for muted text (computed from
  the tokens at the panel's 0.92 opacity).
- No motion beyond transitions of 120 ms (colours, the switch, the
  download bar), and none under `prefers-reduced-motion`.

### Emphasis

The 1.0.2 audit ([review-1-0-2.md](design/review-1-0-2.md) § "Emphasis
audit") set one rule for text colour. Text the player acts on or compares
is drawn in `--color-text-primary`, at 500 weight or more where it is a
value: the step's instruction, the odds and the chance, the average tries
and uses, the cost amounts, target names, the item's name and modifiers,
the trade panel's weights, and the words of a status error (whose `!`
mark keeps the error colour, so the colour still repeats what the mark
and the words say). A label beside a value (Uses, Chance, Cost, Screen,
League, Last) is `--color-text-secondary`; section headings and the group
labels inside them keep the tones § "Theme" gives them.
`--color-text-muted` is otherwise only for meta lines: sources, dates,
stamps, help lines and disabled entries. Under Exile the secondary and muted tokens are
one grey (#A9AFB3), so a value drawn in either would look like a label,
and that grey falls below 4.5:1 on Exile's pressed and selected fills (`--color-row-active-bg`, 3.9:1) and on its stone
(`--color-material-stone`, 4.3:1), so no grey text goes there. The tokens
themselves are the Quest Tracker's and are not changed here; emphasis is
set in each component's CSS.

The emphasised text, one row per rule (component paths under
`apps/crafting-helper/src/`; the surface is the ground the text is drawn
on, the Exile theme's well texture counted as its `--color-panel-bg`):

| Component | Selector | Token | Surface |
|---|---|---|---|
| `craft/CurrentStep.svelte` | `.guide-title` | `--color-text-primary` | `--color-panel-bg` |
| `craft/CurrentStep.svelte` | `.instruction` | `--color-text-primary` | `--color-panel-sunken` |
| `craft/StepFacts.svelte` | `.step-targets .target` | `--color-text-primary` | `--color-panel-bg`, `--color-panel-sunken` |
| `craft/StepFacts.svelte` | `.odds` | `--color-text-primary` | `--color-panel-bg`, `--color-panel-sunken` |
| `craft/StepFacts.svelte` | `.tries` | `--color-text-primary` | `--color-panel-bg`, `--color-panel-sunken` |
| `craft/StepFacts.svelte` | `.step-cost` | `--color-text-primary` | `--color-panel-bg`, `--color-panel-sunken` |
| `craft/RoutePreview.svelte` | `.instruction` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.route-targets .target-text` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.chance .line` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.average-uses` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.cost-line .line` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.cost-line .amount` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.breakdown .share` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.fb-text` | `--color-text-primary` | `--color-panel-bg` |
| `craft/RoutePreview.svelte` | `.fb-result` | `--color-text-primary` | `--color-panel-bg` |
| `craft/FractureOffer.svelte` | `.offer-odds` | `--color-text-primary` | `--color-panel-bg` |
| `craft/FractureOffer.svelte` | `.offer-targets .target-text` | `--color-text-primary` | `--color-panel-bg` |
| `craft/FractureOffer.svelte` | `.offer-targets .target-odds` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.column-better` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.chance-line .line` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.cost-line .line` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.cost-line .amount` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.uses-detail .uses-list` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.column-first-step .line` | `--color-text-primary` | `--color-panel-bg` |
| `craft/BetterRoute.svelte` | `.gamble-odds` | `--color-text-primary` | `--color-panel-bg` |
| `craft/StepFacts.svelte` | `.forge-outcomes ul` | `--color-text-primary` | `--color-panel-bg`, `--color-panel-sunken` |
| `craft/StepFacts.svelte` | `.last-chance .line` | `--color-text-primary` | `--color-panel-bg`, `--color-panel-sunken` |
| `craft/MarkOffer.svelte` | `.mark-lead` | `--color-text-primary` | `--color-panel-bg` |
| `craft/MarkOffer.svelte` | `.line` | `--color-text-primary` | `--color-panel-bg` |
| `craft/Targets.svelte` | `.target-text` | `--color-text-primary` | `--color-panel-raised` |
| `craft/ItemPanel.svelte` | `.item-title` | `--color-text-primary` | `--color-panel-bg` |
| `craft/ItemPanel.svelte` | `.line` | `--color-text-primary` | `--color-panel-bg` |
| `components/BaseList.svelte` | `.names` | `--color-text-primary` | `--color-panel-bg` |
| `components/BaseList.svelte` | `.name` | `--color-text-primary` | `--color-panel-sunken` |
| `trade/TradeModifiers.svelte` | `.name` | `--color-text-primary` | `--color-panel-sunken` |
| `trade/TradeModifiers.svelte` | `.weight` | `--color-text-primary` | `--color-panel-sunken` |
| `overlay/Overlay.svelte` | `.instruction` | `--color-text-primary` | `--color-panel-bg` |
| `overlay/Overlay.svelte` | `.names` | `--color-text-primary` | `--color-panel-bg` |
| `overlay/Overlay.svelte` | `.odds` | `--color-text-primary` | `--color-panel-bg` |
| `components/StatusLine.svelte` | `.status[data-kind='error']` | `--color-text-primary` | `--color-panel-bg` |
| `settings/GrabSection.svelte` | `.status[data-kind='error']` | `--color-text-primary` | `--color-panel-bg` |
| `settings/TradeSection.svelte` | `.status[data-kind='error']` | `--color-text-primary` | `--color-panel-bg` |
| `trade/TradePanel.svelte` | `.why[data-kind='error']` | `--color-text-primary` | `--color-panel-bg` |

`src/emphasis.test.ts` reads this table. For each row it finds the rule
in the component's `<style>` block whose selector list holds the row's
selector, and checks that its last colour is `var(<token>)`, and that no
Exile rule in `steel.css` (`:root[data-theme='exile'] <selector>`) sets
another; it computes the token's contrast on each listed surface from
`theme/tokens.css` and `theme/exile.css` and asks at least 4.5:1 in both
themes; and a synthetic rule that draws a row in the muted token, or puts
the muted token on Exile's stone, must be reported (its negative control).
A warning state on a row (a risk on the overlay's odds, a Miss) keeps
`--color-warning`, which its words carry; the table checks the row's own
rule, not those states. `npm run corner-safety` keeps its 12 px and 4.5:1
floors as the rendered check.

Since 1.0.2 the fracture offer's odds and target rows, and in the better
route each column's `better` line, chance, cost amounts, uses and first
step, are values under this rule: primary ink, 500 weight or more where
the direction above says so. Their rows are in the table above
(`FractureOffer.svelte` and `BetterRoute.svelte`, added by the build
review, [review-1-0-2-fracture.md](design/review-1-0-2-fracture.md) §
"Build"), because the test reads each row's selector in its component's
styles; the offer's miss line keeps `--color-warning`, as the Risk line
does.

### Spacing and alignment

The UI review of 2026-10-30 (the `impeccable` audit and polish, and
`taste-skill`'s app-screen review, over the main window, the overlay and
the Settings window) set two rules, each pinned by a page test in
`src/ui-spacing.test.ts`:

- **Minimum inner padding.** Every button and text control (`.btn`,
  `.field`: text and search fields, selects, the trade link's text area)
  keeps at least one space unit (4 px) above and below its text and two
  (8 px) at each side, so no letter meets an edge, the lines of a wrapped
  label included. A button that shows only an icon (the Trade section's
  refresh) keeps 4 px on every side. A standard control stays 28 px high:
  its one 18 px line (`--line-step`), the padding and its two borders make
  the 28. The trade panel's small Change button holds a 16 px line and is
  26 px high.
- **A checkbox lines up with its label.** The box sits inside its label
  row, which centres it on the text's line (`align-items: center`); the
  box drops the browser's own margins, so it starts on the group heading's
  edge, and its name starts two space units (8 px) after it. The currency
  picker's entries, its "Blocked only" toggle, the target choices, the base
  types (radios and checkboxes) and the trade panel's modifier rows all
  follow it.

Fixed by the review:

- The currency picker (Settings' Blocked currencies and the craft
  window's Blocked for this craft): the boxes kept the browser's margins,
  so they sat 4 px in from the group heading, the entries' text aligned
  by baseline while the box was centred, and "Blocked only" had a 6 px
  gap against the entries' 8 px. Now the shared row above
  (`currency_filter_checkboxes_align_with_their_labels`).
- The target choices: the same baseline row and native margins (`target_checkboxes_align_with_their_labels`).
- Buttons and text controls had no padding above and below their text, so
  a label that wrapped (the header's buttons beside an update notice, a
  larger system text size) put its lines on the top and bottom border; the
  trade panel's Change button and the refresh icon likewise
  (`button_text_keeps_its_inner_padding`).

The tests read the declarations jsdom receives from the shipped styles
(`vite.config.ts` keeps the components' styles and `app.css` under
Vitest) and resolve them against the shared tokens; jsdom does no layout,
so a box is never measured.
