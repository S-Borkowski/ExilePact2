//! Prices from GGG's public Currency Exchange feed: the hour the app asks
//! for ([`hour_to_ask`]), the feed's id of each catalogue item
//! ([`price_ids`], from `data/price-ids.json`), and the rule that turns one
//! hour's answer into a price in Exalted Orbs ([`price_table`], our rule,
//! written out in `docs/models/crafting-cost-spec.md` § "From the answer to
//! a price" and held to that spec's cases by the `prices` test).
//!
//! When the app asks: once per open, from [`crate::App::start`], and only
//! with the `show_cost` setting on at that moment; never on a timer, after a
//! failure, on a league change or when the switch is turned on mid-run (the
//! next open asks). The request runs on its own thread, through
//! [`crate::Shell::fetch_exchange_hour`]; `ep-net` sends it. The answer is
//! read for the Settings league of that moment, and the prices keep that
//! league and the hour ([`Prices`]): after a league change they say they
//! are the old league's until the next open.
//!
//! Every reason here names no league, so the log can carry it.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::Value;

use crate::view::{PricesState, PricesView};

/// `apps/crafting-helper/data/price-ids.json`, embedded as the class data
/// is: one row per catalogue id with the feed's base item id, read from the
/// item's poe2db page, or the reason it has none.
pub const PRICE_IDS_JSON: &str = include_str!("../../../data/price-ids.json");

/// An hour of the feed, in seconds: an hour's id is the unix time it
/// starts at, a multiple of this.
pub const FEED_HOUR: u64 = 3600;

/// How long after an hour ends the app waits before asking for it.
///
/// The rule is `docs/crafting-helper/price-feed-research.md` § "The hour
/// the app asks for": the app asks for the hour before the last ended one,
/// the latest hour that ended at least this long ago (one hour), so the
/// hour asked for is one to two hours past its end. The probe did not
/// decide between that and the last ended hour, so the app keeps the rule
/// fixed for that case: the same margin `price_feed.py` keeps
/// (`SETTLE_SECONDS`) and `ep-net` holds where the request is built
/// (`EXCHANGE_SETTLE`). Our margin, not a time GGG states.
pub const ASK_AFTER_END: u64 = FEED_HOUR;

/// The earliest hour the app asks for: 2026-12-13 18:00 UTC, the earliest
/// hour this project measured the feed to answer (our floor, not GGG's). A
/// clock that gives an earlier hour asks nothing.
pub const FEED_FLOOR: u64 = 1_797_184_800;

/// An item with fewer than this many traded in the hour is thinly traded
/// (the planner's default; the mark changes no number).
pub const THIN_BELOW: u64 = 10;

/// The largest answer read, decompressed: `ep-net`'s cap on the feed,
/// checked again here.
pub const MAX_PRICE_BODY: usize = 16 * 1024 * 1024;

/// The three quote currencies, by catalogue id: every price is in Exalted
/// Orbs, and the Chaos and Divine Orb are worth what their own market
/// against the Exalted Orb traded at.
pub const EXALTED_ORB: &str = "exalted-orb";
pub const CHAOS_ORB: &str = "chaos-orb";
pub const DIVINE_ORB: &str = "divine-orb";

/// The hour the app asks for at `now` (UTC, unix seconds): the hour before
/// the last ended one, the latest hour that ended at least
/// [`ASK_AFTER_END`] (an hour) ago, never the running one, or `None` before
/// [`FEED_FLOOR`] (`docs/crafting-helper/price-feed-research.md` § "The
/// hour the app asks for").
pub fn hour_to_ask(now: u64) -> Option<u64> {
    let ended_by = now.checked_sub(ASK_AFTER_END)?;
    let end = ended_by - ended_by % FEED_HOUR;
    let hour = end.checked_sub(FEED_HOUR)?;
    (hour >= FEED_FLOOR).then_some(hour)
}

/// `hh:00 UTC, yyyy-mm-dd` of the end of the hour starting at `hour`: the
/// words "the hour to" go before it.
pub fn hour_end_words(hour: u64) -> String {
    let end = hour.saturating_add(FEED_HOUR);
    let days = end / 86_400;
    let hh = (end % 86_400) / 3600;
    let (y, m, d) = civil_from_days(days);
    format!("{hh:02}:00 UTC, {y:04}-{m:02}-{d:02}")
}

/// The calendar date `days` after 1970-01-01 (proleptic Gregorian).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    // Howard Hinnant's days-to-civil, for days on or after the epoch.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (y, m, d)
}

// ---------------------------------------------------------------------------
// The feed's id of each catalogue item.

#[derive(Debug, Deserialize)]
struct PriceIdFile {
    schema: u32,
    rows: Vec<PriceIdRow>,
}

/// One row of `price-ids.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct PriceIdRow {
    /// The catalogue id.
    pub id: String,
    /// The feed's base item id; `None` with [`PriceIdRow::why`].
    pub base_item: Option<String>,
    /// The poe2db page it was read from, and when.
    pub source: Option<String>,
    pub read: Option<String>,
    /// Whether it was a market key in the recorded hour; `None` when no
    /// hour was given.
    pub seen: Option<bool>,
    /// Why an item has no id.
    #[serde(default)]
    pub why: Option<String>,
}

/// Every row of `price-ids.json`, or why the file did not load.
pub fn price_ids() -> Result<&'static [PriceIdRow], &'static str> {
    static ROWS: OnceLock<Result<Vec<PriceIdRow>, String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let file: PriceIdFile = serde_json::from_str(PRICE_IDS_JSON)
            .map_err(|e| format!("the helper's table of price ids did not load ({e})"))?;
        if file.schema != 1 {
            return Err("the helper's table of price ids has another schema".to_string());
        }
        Ok(file.rows)
    })
    .as_ref()
    .map(Vec::as_slice)
    .map_err(String::as_str)
}

/// The feed's id of a catalogue item, when it has one.
pub fn feed_id(catalogue_id: &str) -> Option<&'static str> {
    price_ids()
        .ok()?
        .iter()
        .find(|r| r.id == catalogue_id)
        .and_then(|r| r.base_item.as_deref())
}

// ---------------------------------------------------------------------------
// From one answer to a price (our rule).

/// The feed ids of the three quote currencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quotes<'a> {
    pub exalted: &'a str,
    pub chaos: &'a str,
    pub divine: &'a str,
}

/// Why an item has no price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPrice {
    /// The league traded nothing in the hour: nothing has a price.
    LeagueNotTraded,
    /// No market of the league pairs it with a quote.
    NoMarket,
    /// Its markets with the quotes are listed, none with volume.
    NoVolume,
    /// It traded only against a quote that has no rate.
    NoRate,
}

impl NoPrice {
    /// The spec's name for it (the case files' `reason`).
    pub fn name(self) -> &'static str {
        match self {
            NoPrice::LeagueNotTraded => "league-not-traded",
            NoPrice::NoMarket => "no-market",
            NoPrice::NoVolume => "no-volume",
            NoPrice::NoRate => "no-rate",
        }
    }
}

/// One item's price in Exalted Orbs, or why it has none.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemPrice {
    /// Never zero: no volume is no price.
    pub price: Option<f64>,
    /// The units of the item its price is built from (for the Chaos and
    /// Divine Orb, their units in their market with the Exalted Orb);
    /// `None` for the Exalted Orb itself.
    pub traded: Option<u64>,
    /// Fewer than [`THIN_BELOW`] traded.
    pub thin: bool,
    pub reason: Option<NoPrice>,
}

impl ItemPrice {
    fn none(reason: NoPrice) -> ItemPrice {
        ItemPrice {
            price: None,
            traded: Some(0),
            thin: false,
            reason: Some(reason),
        }
    }

    fn priced(price: f64, traded: u64) -> ItemPrice {
        ItemPrice {
            price: Some(price),
            traded: Some(traded),
            thin: traded < THIN_BELOW,
            reason: None,
        }
    }
}

/// What [`price_table`] read from one answer for one league.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceTable {
    /// The league's markets, and how many of them traded (both sides with
    /// volume).
    pub markets: usize,
    pub traded_markets: usize,
    /// The Chaos and Divine Orb's rates in Exalted Orbs; `None` without one.
    pub chaos_rate: Option<f64>,
    pub divine_rate: Option<f64>,
    /// Per item asked about, by the id it was asked by.
    pub items: BTreeMap<String, ItemPrice>,
}

/// What every malformed answer is called. Names no league.
pub const NOT_THE_FEED: &str = "the answer is not GGG's exchange data";

/// One market of the league: its pair and the units of each side traded.
struct Volume<'a> {
    a: &'a str,
    b: &'a str,
    va: u64,
    vb: u64,
}

fn volume(market: &Value) -> Result<Volume<'_>, String> {
    let bad = || NOT_THE_FEED.to_string();
    let pair = market
        .get("market_pair")
        .and_then(Value::as_array)
        .ok_or_else(bad)?;
    let volumes = market
        .get("volume_traded")
        .and_then(Value::as_object)
        .ok_or_else(bad)?;
    let [a, b] = pair.as_slice() else {
        return Err(bad());
    };
    let (Some(a), Some(b)) = (a.as_str(), b.as_str()) else {
        return Err(bad());
    };
    if a == b {
        return Err(bad());
    }
    let units = |id: &str| -> Result<u64, String> {
        match volumes.get(id) {
            None => Ok(0),
            Some(n) => n.as_u64().ok_or_else(bad),
        }
    };
    Ok(Volume {
        a,
        b,
        va: units(a)?,
        vb: units(b)?,
    })
}

/// The prices of `items` (feed ids) in Exalted Orbs from one answer of the
/// feed, reading the markets of `league` alone, compared character for
/// character (spec § "From the answer to a price"). A body that is not an
/// object with a list of `markets`, or a market of the league that is not a
/// pair with volumes, is refused whole with [`NOT_THE_FEED`].
pub fn price_table(
    answer: &Value,
    league: &str,
    quotes: &Quotes<'_>,
    items: &[&str],
) -> Result<PriceTable, String> {
    let markets = answer
        .get("markets")
        .and_then(Value::as_array)
        .ok_or_else(|| NOT_THE_FEED.to_string())?;
    let mine: Vec<Volume<'_>> = markets
        .iter()
        .filter(|m| m.get("league").and_then(Value::as_str) == Some(league))
        .map(volume)
        .collect::<Result<_, _>>()?;
    let traded: Vec<&Volume<'_>> = mine.iter().filter(|m| m.va > 0 && m.vb > 0).collect();

    // The units of `item` and of `other` over the rows that pair them.
    let against = |item: &str, other: &str, rows: &[&Volume<'_>]| -> (u64, u64) {
        rows.iter().fold((0, 0), |(mine, theirs), m| {
            if (m.a, m.b) == (item, other) {
                (mine + m.va, theirs + m.vb)
            } else if (m.b, m.a) == (item, other) {
                (mine + m.vb, theirs + m.va)
            } else {
                (mine, theirs)
            }
        })
    };
    let listed = |item: &str, other: &str| {
        mine.iter()
            .any(|m| (m.a == item && m.b == other) || (m.b == item && m.a == other))
    };

    // Each quote's rate in Exalted Orbs, and its units in its market with
    // the Exalted Orb.
    let rate_of = |quote: &str| -> (Option<f64>, u64) {
        let (units, exalted) = against(quote, quotes.exalted, &traded);
        ((units > 0).then(|| exalted as f64 / units as f64), units)
    };
    let (chaos_rate, chaos_units) = rate_of(quotes.chaos);
    let (divine_rate, divine_units) = rate_of(quotes.divine);
    let rates = [
        (quotes.exalted, Some(1.0)),
        (quotes.chaos, chaos_rate),
        (quotes.divine, divine_rate),
    ];

    let mut out = BTreeMap::new();
    for &item in items {
        let price = if traded.is_empty() {
            ItemPrice::none(NoPrice::LeagueNotTraded)
        } else if item == quotes.exalted {
            ItemPrice {
                price: Some(1.0),
                traded: None,
                thin: false,
                reason: None,
            }
        } else if item == quotes.chaos || item == quotes.divine {
            let (rate, units) = if item == quotes.chaos {
                (chaos_rate, chaos_units)
            } else {
                (divine_rate, divine_units)
            };
            match rate {
                Some(rate) => ItemPrice::priced(rate, units),
                None if listed(item, quotes.exalted) => ItemPrice::none(NoPrice::NoVolume),
                None => ItemPrice::none(NoPrice::NoMarket),
            }
        } else {
            let (mut value, mut units) = (0.0_f64, 0_u64);
            let (mut seen, mut had_volume) = (false, false);
            for (quote, rate) in rates {
                seen = seen || listed(item, quote);
                let (n, paid) = against(item, quote, &traded);
                had_volume = had_volume || n > 0;
                if let Some(rate) = rate {
                    value += paid as f64 * rate;
                    units += n;
                }
            }
            if units > 0 {
                ItemPrice::priced(value / units as f64, units)
            } else if had_volume {
                ItemPrice::none(NoPrice::NoRate)
            } else if seen {
                ItemPrice::none(NoPrice::NoVolume)
            } else {
                ItemPrice::none(NoPrice::NoMarket)
            }
        };
        out.insert(item.to_string(), price);
    }
    Ok(PriceTable {
        markets: mine.len(),
        traded_markets: traded.len(),
        chaos_rate,
        divine_rate,
        items: out,
    })
}

// ---------------------------------------------------------------------------
// The app's prices.

/// One hour's prices for one league, by catalogue id: what the app keeps
/// from an answer (never the answer itself).
#[derive(Debug, Clone, PartialEq)]
pub struct Prices {
    /// The Settings league when the request was sent.
    pub league: String,
    /// The hour's id (the unix time it starts at).
    pub hour: u64,
    /// Every catalogue item with a feed id, by catalogue id; one without an
    /// id is absent (no price).
    pub items: BTreeMap<String, ItemPrice>,
    /// The league's markets in the hour, and how many traded.
    pub markets: usize,
    pub traded_markets: usize,
}

impl Prices {
    /// The league had a market with volume in the hour.
    pub fn traded(&self) -> bool {
        self.traded_markets > 0
    }

    /// How many catalogue items have a price.
    pub fn priced(&self) -> usize {
        self.items.values().filter(|p| p.price.is_some()).count()
    }
}

/// The reason of an answer that is not a usable one, by its status: a 429
/// is a reason like any other, never a retry.
pub(crate) fn status_reason(status: u16) -> String {
    match status {
        429 => "GGG's exchange data asked for fewer requests (it answered 429)".to_string(),
        404 => "GGG's exchange data has no answer for that hour yet (it answered 404)".to_string(),
        s => format!("GGG's exchange data answered {s}"),
    }
}

/// Reads one answer of the feed into the prices of every catalogue item
/// with a feed id, for `league` and `hour`, or says why it gives none,
/// naming no league: a status other than 200, a body over
/// [`MAX_PRICE_BODY`] or one that is not the feed's shape.
pub fn read_prices(status: u16, body: &[u8], league: &str, hour: u64) -> Result<Prices, String> {
    if status != 200 {
        return Err(status_reason(status));
    }
    if body.len() > MAX_PRICE_BODY {
        return Err(format!(
            "the answer is larger than {} MiB",
            MAX_PRICE_BODY / (1024 * 1024)
        ));
    }
    let rows = price_ids().map_err(str::to_string)?;
    let quote = |id: &str| -> Result<&'static str, String> {
        feed_id(id).ok_or_else(|| format!("the helper has no price id for {id}"))
    };
    let quotes = Quotes {
        exalted: quote(EXALTED_ORB)?,
        chaos: quote(CHAOS_ORB)?,
        divine: quote(DIVINE_ORB)?,
    };
    let answer: Value = serde_json::from_slice(body).map_err(|_| NOT_THE_FEED.to_string())?;
    let asked: Vec<(&str, &str)> = rows
        .iter()
        .filter_map(|r| r.base_item.as_deref().map(|b| (r.id.as_str(), b)))
        .collect();
    let feed_ids: Vec<&str> = asked.iter().map(|(_, b)| *b).collect();
    let table = price_table(&answer, league, &quotes, &feed_ids)?;
    let items = asked
        .iter()
        .filter_map(|(id, b)| table.items.get(*b).map(|p| (id.to_string(), p.clone())))
        .collect();
    Ok(Prices {
        league: league.to_string(),
        hour,
        items,
        markets: table.markets,
        traded_markets: table.traded_markets,
    })
}

/// Where this open's prices stand, in the app's state.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PriceState {
    /// *Show average cost* was off at start: nothing is asked this open.
    NotAsked,
    /// The request is out, for this league and hour.
    Asking { league: String, hour: u64 },
    /// The answer was read (a league with no trades in the hour included).
    Read(Prices),
    /// No prices, and why (naming no league); the hour when one was asked.
    Failed { reason: String, hour: Option<u64> },
}

/// The reason no request is sent when the clock reads a time before
/// [`FEED_FLOOR`].
pub const CLOCK_REASON: &str =
    "this computer's clock reads a time before the first hour the helper asks for";

/// The tail of every "No prices" line.
const ASKED_AGAIN: &str = "They are asked for again the next time the helper opens.";

impl PriceState {
    /// The prices read at this open, a league with no trades in the hour
    /// included; `None` while asking, after a failure or with nothing
    /// asked.
    pub(crate) fn read(&self) -> Option<&Prices> {
        match self {
            PriceState::Read(p) => Some(p),
            _ => None,
        }
    }

    /// The main view's part, with the switch `on` now and the Settings
    /// `league` now: `None` with the switch off or nothing asked this open.
    pub(crate) fn view(&self, on: bool, league: &str) -> Option<PricesView> {
        if !on {
            return None;
        }
        let changed = |asked: &str| {
            (asked != league)
                .then(|| format!(" (prices from {asked}; the next open asks for {league})"))
                .unwrap_or_default()
        };
        Some(match self {
            PriceState::NotAsked => return None,
            PriceState::Asking { league: asked, hour } => PricesView {
                state: PricesState::Asking,
                line: format!(
                    "Prices: asking GGG's exchange data for the hour to {}.",
                    hour_end_words(*hour)
                ),
                league: Some(asked.clone()),
                hour: Some(*hour),
                league_changed: asked != league,
                priced: 0,
            },
            PriceState::Read(p) if p.traded() => PricesView {
                state: PricesState::Ready,
                line: format!(
                    "Prices: {}, the hour to {}{}.",
                    p.league,
                    hour_end_words(p.hour),
                    changed(&p.league)
                ),
                league: Some(p.league.clone()),
                hour: Some(p.hour),
                league_changed: p.league != league,
                priced: u32::try_from(p.priced()).unwrap_or(u32::MAX),
            },
            PriceState::Read(p) => PricesView {
                state: PricesState::NoTrades,
                line: format!(
                    "No prices: there were no trades in {} in the hour to {}{}. {ASKED_AGAIN}",
                    p.league,
                    hour_end_words(p.hour),
                    changed(&p.league)
                ),
                league: Some(p.league.clone()),
                hour: Some(p.hour),
                league_changed: p.league != league,
                priced: 0,
            },
            PriceState::Failed { reason, hour } => PricesView {
                state: PricesState::None,
                line: format!("No prices: {reason}. {ASKED_AGAIN}"),
                league: None,
                hour: *hour,
                league_changed: false,
                priced: 0,
            },
        })
    }
}

/// The leagues one answer of the feed names (its markets' `league`), in the
/// answer's order, each once, as [`crate::league::read_feed_leagues`] reads
/// them; or [`NOT_THE_FEED`].
pub(crate) fn answer_leagues(answer: &Value) -> Result<Vec<&str>, String> {
    let markets = answer
        .get("markets")
        .and_then(Value::as_array)
        .ok_or_else(|| NOT_THE_FEED.to_string())?;
    let mut names: Vec<&str> = Vec::new();
    for m in markets {
        let name = m
            .get("league")
            .and_then(Value::as_str)
            .ok_or_else(|| NOT_THE_FEED.to_string())?;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_an_hour_is_written_in_utc() {
        // 1797526800 is 2026-12-17 17:00 UTC.
        assert_eq!(hour_end_words(1_797_526_800), "18:00 UTC, 2026-12-17");
        assert_eq!(hour_end_words(1_797_526_800 + 6 * 3600), "00:00 UTC, 2026-12-18");
        assert_eq!(hour_end_words(0), "01:00 UTC, 1970-01-01");
        // A leap day.
        assert_eq!(hour_end_words(1_709_164_800), "01:00 UTC, 2024-02-29");
    }

    #[test]
    fn the_price_ids_load() {
        let rows = price_ids().unwrap();
        assert!(!rows.is_empty());
        for id in [EXALTED_ORB, CHAOS_ORB, DIVINE_ORB] {
            assert!(feed_id(id).is_some(), "{id}");
        }
        assert_eq!(feed_id("not-an-item"), None);
    }
}
