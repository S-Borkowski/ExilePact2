# Serialised Settings window views

One file per check state (`update.state`: `idle`, `checking`, `up-to-date`,
`available`, `no-release`, `failed`) and per install state (`install.state`,
the files named `install-<state>`: `install-unsigned`,
`install-downloading`, `install-verifying`, `install-restarting`,
`install-failed`), then `hotkey-refused` (`set_hotkey` asked for the game's
own Ctrl+Alt+C), `blocked-currencies` (a list of three catalogue ids) and
`overlay-settings` (the overlay at `bottom-right`, not the default
`top-center`, and the screen watch off; every other view has the defaults),
then the Trade section's four: `trade-league` (`HC Conquerors of
Wraeclast` chosen, not the default `Conquerors of Wraeclast`, the shipped
list offered, no note),
`trade-league-refreshing` (`refresh_trade_leagues` answered at once while
the fake shell holds the request to GGG's exchange data in flight:
refreshing, the list as it was), `trade-league-refreshed` (that refresh
ended: the two leagues the hour named that the shipped list lacks are added
after it, and the note says `Refreshed: 3 leagues, 2 of them added from
GGG's exchange data.`) and `trade-league-refresh-refused` (the exchange
data answered 503: the note says so, the shipped list and the league kept).
Every other view has the default league, the shipped list, no refresh
running and no note. Then the Cost section's two: `cost-on` (*Show average
cost* saved on: `show_cost` true, no note) and `cost-turned-on` (turned on
in this run: `show_cost` true and `show_cost_note` `Prices are asked for
the next time the helper opens.`); every other view has it off and no
note.
Each is a `SettingsView` exactly as `ch-app` serialises it and the shell
sends it as `ch:app-settings`: `ep-update`'s `AppSettingsView` fields
(`version`, `check_updates`, `update`, `install`) with `hotkey`,
`hotkey_status`, `blocked_currencies`, `overlay_position`,
`screen_watch`, `trade_league`, `trade_leagues`,
`trade_leagues_refreshing`, `trade_league_note`, `show_cost` and
`show_cost_note` beside them. Nothing
else may be here:
`fixtures_are_current` fails on any other JSON file. The install state
`none` is `idle.json`'s, and `ready` is `available.json`'s.

The views are made by `crates/ch-app/tests/fixtures.rs`
(`fixtures_are_current`) by driving the app through runs with a fake
transport and the shared signature fixtures (`apps/shared/fixtures/signing/`):
a fixed synthetic running version, 1.2.0, never the crate's, so a release
bump does not stale them, and 1.3.0 as the newer release. `failed` comes
after `available`, so it carries the newer version a failed check keeps;
`install-failed` is a signature by another key. No view carries a URL. The
test fails when a file differs from what the Rust types serialise; after a
deliberate change, regenerate them and review the diff:

```sh
CH_FIXTURES=1 cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-app --locked --test fixtures
```

The Settings window's UI tests read them, which keeps the TypeScript view in
step with the Rust one.
