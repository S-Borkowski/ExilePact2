//! The *Find a base on trade* panel (`ui-design.md` § "Find a base on
//! trade"): the selection the player makes (an item class, its base types or
//! any of them, an optional minimum item level, the modifiers wanted with
//! their floors, what to search for), in memory only and never saved, its
//! view, and the trade site's search links built from it.
//!
//! A link is [`TRADE_SEARCH_URL`], the league percent-encoded, `?q=` and
//! the search's JSON (`ch-data`'s [`base_query`]) percent-encoded, so that
//! only `A-Z a-z 0-9 - . _ ~` stay literal ([`percent_encode`]): a league of
//! `../x?y#z` cannot leave its path segment. The search for a base to finish
//! a craft also leaves the query's `:` and `,` literal
//! ([`trade_link_light`]), or six picks would not fit. A link over
//! [`MAX_TRADE_LINK_CHARS`] is refused. Nothing here talks to the trade
//! site; `App::open_trade_search` and `App::open_trade_base` hand a link
//! built here to the shell's browser.
//!
//! One search names one base type, so each chosen base (at most
//! [`MAX_TRADE_BASES`]) has its own link ([`TradeView::searches`]); a base
//! that cannot take every pick keeps its entry and says which it lacks.
//! *Any* base is one link by the class's category, with the kinds of base to
//! skip by eye, or one link per base for jewels only some of which fit
//! (`ch-data`'s [`any_base`]). The modifiers offered are those of every
//! chosen base together, each naming the bases that lack it.
//!
//! The picked floors suggest a minimum item level (`ch-data`'s
//! [`suggested_item_level_over`]: the level the most demanding floor tier
//! needs). With the item level field blank the search uses the suggestion;
//! a typed level always wins, and the suggestion is still shown beside it.
//! In the search for a base to finish a craft the craft's own targets count
//! too, those no search can carry included: the base must still take them.
//!
//! `set_trade_search` takes the whole selection, never an address: a new
//! class starts its bases and picks over; other base types or a new item
//! level keep the picks the bases still offer (a floor it no longer reaches goes back to
//! "any tier") and drops the rest, and says how many; anything else wrong
//! (an unknown class or base type, an eleventh base type, an item level
//! outside 1 to 100, a ninth pick, a modifier picked twice, one the base does not offer or the site
//! cannot search, a floor not reachable) is refused with nothing changed.
//! Each refusal carries the words for the status line and a reason for the
//! log that names no league, base or modifier ([`TradeRefusal::log`]).
//!
//! *Search for* ([`TradeSearchFor`]): a magic base (the default), a base to
//! finish a craft (below), or, since 1.0.1, a rare base with one modifier
//! fractured, searched by the pick's fractured stat id (`ch-data`'s fractured search). Switching
//! keeps every pick: with more than one, the fractured search has no link and
//! says how many to remove. In that mode a new pick of a modifier the site
//! lists no fractured stat for is refused; every row says whether it has one
//! ([`TradeModView::fractured_reason`]), so the page can disable it.
//!
//! *A base to finish this craft*: an unspoilt base that already carries a
//! pick or two and, by the strength ([`StartStrength`]), is worth at least
//! as much as the hardest of them. Which rarities it asks for is the
//! engine's answer ([`Engine::start_kinds`]): for Magic and for Rare, the
//! base is built with one pick at a time and the craft's targets planned on
//! it (with no craft of that class, the picks are the targets). When magic is
//! left out only because the engine does not make a magic base rare whose
//! wanted prefix is weak, the note names those picks and the tier that brings
//! magic bases back ([`weak_magic_note`]). Which tiers are weak goes by the
//! item level, and the search lists every level from the one it asks for up:
//! so the kinds are decided at a level that reaches every tier, whatever the
//! craft's own is. A weak magic start is asked again at the lowest level, and
//! when magic bases work there the panel says so beside it
//! ([`lower_levels_note`]). Asking takes up to three plans per pick, so it is
//! asked only when what it rests on changes ([`Trade::ask_starts`]), and the
//! answer is kept. For any base one ordinary base of each fitting kind stands
//! for the kind.
//!
//! *Filled from the craft* (1.0.2): opening the closed panel while the craft
//! is planning or guiding with a target ([`CraftTargets`]) fills the
//! selection from it when its class, base type, targets or floors differ
//! from what the last fill used: the item's class, its base type when the
//! class's list has it, one pick per target the base offers and the site
//! can search (list order, at most [`MAX_TRADE_PICKS`]) at its floor in
//! force, no item level, *Search for* and *Match* as they were, but a craft
//! planned on an item nobody holds sets *Search for* to a base to finish
//! it; the status line says how many were filled and why any were left out. Otherwise the
//! stored selection is kept, so an edited one survives a close and reopen.
//! With no craft, opening works as before. While the panel's class is the
//! craft item's, the view lists the craft's targets the base offers as
//! their own list ([`TradeView::craft_mods`]), rarest first by the start
//! weight at the craft's floor in force, a default weight last; those rows
//! leave the Prefixes and Suffixes lists.

use ch_engine::ch_data::{
    affix_limits, any_base, base_query, class_data_by_name, index, item_affix_limits,
    start_weight_over, suggested_item_level_over, trade_fits, trade_offer_over, AffixLimits,
    AnyBase, BaseSearch, ClassData, Kind, Odds, OfferedMod, SearchMode, Section, StartRarity,
    TradeOfferOver, TradePick, TradeQuery, TradeScope, WeightSource, MAX_TRADE_PICKS,
    NO_FRACTURED_STAT,
};
use ch_engine::ch_item::Rarity;
use ch_engine::{
    default_item_level, planned_item, CarriedMod, Engine, StartKinds, StartRoutes, Switches,
    Target, WeakMagicPick,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::craft::word_list;
use crate::view::{FloorOption, ModSide, StatusLine};

/// How much of the picks a base to finish a craft must already carry.
pub use ch_engine::ch_data::StartStrength;

/// The trade site's search page for Path of Exile 2; the league and the
/// query follow. The second address the app opens, from
/// `open_trade_search` and `open_trade_base` alone.
pub const TRADE_SEARCH_URL: &str = "https://www.pathofexile.com/trade2/search/poe2/";
/// The longest link opened: Windows' shell URL limits sit near 2,048.
pub const MAX_TRADE_LINK_CHARS: usize = 2_000;
/// The highest minimum item level the panel takes (the lowest is 1).
pub const MAX_TRADE_ITEM_LEVEL: u32 = 100;
/// The most base types one selection holds, each a search of its own.
pub const MAX_TRADE_BASES: usize = 10;

/// One picked modifier, as `set_trade_search` sends it: a data modifier id
/// and its floor (a tier number, 1 the best; `None` for any tier).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradePickChoice {
    pub mod_id: String,
    pub floor: Option<u32>,
}

/// *Search for*: what the panel looks for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeSearchFor {
    /// A magic base carrying the picks.
    #[default]
    Magic,
    /// A rare base with the one pick fractured.
    Fractured,
    /// A base to finish the craft whose targets are the picks.
    CraftStart,
}

/// The panel's whole selection: what `set_trade_search` takes and what the
/// view sends back. No field names an address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeSelection {
    /// The panel shows in place of the craft area.
    pub open: bool,
    /// As the `Item Class:` line writes it (`Rings`).
    pub class: Option<String>,
    /// The base types (`Sapphire Ring`), at most [`MAX_TRADE_BASES`]; empty
    /// with `any_base`.
    pub bases: Vec<String>,
    /// Any base type of the class, in place of `bases`.
    pub any_base: bool,
    pub item_level: Option<u32>,
    pub picks: Vec<TradePickChoice>,
    /// *Both slots* (the default), of the magic search: ask for a prefix
    /// and a suffix when the picks have both; off is *At least one*.
    pub both_slots: bool,
    pub search_for: TradeSearchFor,
    /// Of the search for a base to finish a craft.
    pub strength: StartStrength,
}

impl Default for TradeSelection {
    fn default() -> TradeSelection {
        TradeSelection {
            open: false,
            class: None,
            bases: Vec::new(),
            any_base: false,
            item_level: None,
            picks: Vec::new(),
            both_slots: true,
            search_for: TradeSearchFor::default(),
            strength: StartStrength::default(),
        }
    }
}

impl TradeSelection {
    /// The bases chosen; `None` with none.
    fn scope(&self) -> Option<TradeScope> {
        if self.any_base {
            Some(TradeScope::Any)
        } else if self.bases.is_empty() {
            None
        } else {
            Some(TradeScope::Bases(self.bases.clone()))
        }
    }

    fn picked(&self) -> Vec<TradePick> {
        self.picks
            .iter()
            .map(|p| TradePick {
                id: p.mod_id.clone(),
                floor: p.floor,
            })
            .collect()
    }
}

/// Where a shown weight came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeWeightSource {
    /// The data's spawn weights.
    Spawn,
    /// The data gives no usable weight; the stated default stands in.
    Default,
}

/// One searchable modifier the base offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeModView {
    /// The data modifier id `set_trade_search` sends.
    pub mod_id: String,
    pub side: ModSide,
    /// As the data writes it (`+# to maximum Life`).
    pub text: String,
    /// `Any tier`, then `At least T<n>` per tier reachable at the item
    /// level, best first.
    pub floors: Vec<FloorOption>,
    pub picked: bool,
    /// The pick's floor; `None` for any tier (and when not picked).
    pub floor: Option<u32>,
    /// The rarity weight, one decimal (`12.4`): about 1 in that many adds
    /// to this side of the base is this modifier, at the floor or better.
    /// At the pick's floor when picked, any tier otherwise.
    pub weight: String,
    pub weight_source: TradeWeightSource,
    /// For a default weight: why the data has none here, and what the
    /// default is.
    pub default_reason: Option<String>,
    /// For a real weight: where its pool's weights come from and when,
    /// from the weights the odds counted (`weight: pre-1.0, poe2db fetched
    /// 2026-12-17`, without the `pre-1.0` for a class that came with 1.0,
    /// `weight: Craft of Exile 2 read 2026-12-17, poe2db shows
    /// only its placeholder`); `None` for a default.
    pub weight_from: Option<String>,
    /// Why the fractured search cannot take this modifier
    /// ([`NO_FRACTURED_STAT`]); `None` when the site lists a fractured stat
    /// for it. Set in either mode.
    pub fractured_reason: Option<String>,
    /// With several base types, those that cannot roll it; with any base,
    /// the kinds of base (`Armour and Evasion`). Empty when all can.
    pub lacked_by: Vec<String>,
}

/// One base type's search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeBaseView {
    /// The base type, as `open_trade_base` takes it.
    pub base: String,
    /// The link its button opens.
    pub link: Option<String>,
    /// Why it has none, as a sentence (`Cannot roll +# to Armour.`).
    pub why_not: Option<String>,
    /// In the search for a base to finish a craft, what this link asks for
    /// that another base's may not: `Rare only, a sum of 122 or more`.
    pub asks: Option<String>,
}

/// A modifier the base offers that the trade site cannot search for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeUnsearchableView {
    pub mod_id: String,
    pub side: ModSide,
    /// Its lines, joined by ` / `.
    pub text: String,
    pub reason: String,
}

/// The trade panel's part of the main view. With the panel closed it
/// carries the selection and the league (with its note) alone, every list
/// empty and no link; open, everything below.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeView {
    pub selection: TradeSelection,
    /// Every item class, in the data's order.
    pub classes: Vec<String>,
    /// The chosen class's base types, in the data's order, each once.
    pub bases: Vec<String>,
    /// Another base type may be chosen: fewer than [`MAX_TRADE_BASES`].
    pub can_add_base: bool,
    /// `At most 10 base types in one search.` once 10 are chosen.
    pub base_limit: Option<String>,
    pub prefixes: Vec<TradeModView>,
    pub suffixes: Vec<TradeModView>,
    /// The base's modifiers the site cannot search for, prefixes first.
    pub not_searchable: Vec<TradeUnsearchableView>,
    /// While the panel's class is the craft item's and the craft has
    /// targets: the targets the base offers, as rows of their own, rarest
    /// first (the highest 1-in-N start weight at the craft's floor in force
    /// and item level, the fractured-base note's measure, whatever floor
    /// the row's pick has), a default weight last, ties in target order.
    /// These rows are not in `prefixes` or `suffixes`. Empty otherwise.
    pub craft_mods: Vec<TradeModView>,
    /// The craft list's help line in the fractured search
    /// ([`CRAFT_MODS_FRACTURED_HELP`]); `None` otherwise, or with no list.
    pub craft_mods_help: Option<String>,
    /// Another modifier may be picked: fewer than [`MAX_TRADE_PICKS`].
    pub can_pick: bool,
    /// `At most 8 modifiers in one search.` once 8 are picked.
    pub pick_limit: Option<String>,
    /// What the search asks for, and why, once something is picked.
    pub count_line: Option<String>,
    /// What to know beside it in the search for a base to finish a craft:
    /// a rarity left out or a route not found, why no minimum sum is asked
    /// for, and what to look at before buying. Empty in the other two.
    pub search_notes: Vec<String>,
    /// The item level the picked floors need (the most demanding floor
    /// tier's); `None` with no floor picked. The search uses it while the
    /// item level field is blank; a typed level wins. In the search for a
    /// base to finish a craft, every target of the craft counts too.
    pub suggested_item_level: Option<u32>,
    /// The league the search opens in (Settings, Trade).
    pub league: String,
    /// Says the league may have ended ([`crate::league::ENDED_LEAGUE_NOTE`]);
    /// `None` while the shipped or the refreshed list holds it.
    pub league_note: Option<String>,
    /// The search of each chosen base type, in the order chosen, and of each
    /// that fits where any jewel is asked for and only some do. Empty until
    /// something is picked, and for any base in one search.
    pub searches: Vec<TradeBaseView>,
    /// Any base: the kinds of base the site still shows that cannot take
    /// every pick, for the player to skip.
    pub skip_line: Option<String>,
    /// The link the search button opens: the only one there is. `None` with
    /// several, each opened by its base type.
    pub link: Option<String>,
    /// `open_trade_search` would open the link.
    pub can_search: bool,
    /// Why there is no link at all: info while something is still to choose, an
    /// error when the selection cannot make one.
    pub why_not: Option<StatusLine>,
}

/// Why a trade command changed or opened nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradeRefusal {
    /// For the status line and the panel, lower case, without a final stop
    /// (`Rings has no base type Iron Mitts`).
    pub text: String,
    /// For `diag.log`: what kind of refusal, naming no league, class, base
    /// or modifier (`unknown base type`).
    pub log: &'static str,
    /// Something is still to choose, rather than wrong.
    pub to_choose: bool,
}

fn refuse(text: impl Into<String>, log: &'static str) -> TradeRefusal {
    TradeRefusal {
        text: text.into(),
        log,
        to_choose: false,
    }
}

fn to_choose(text: &str, log: &'static str) -> TradeRefusal {
    TradeRefusal {
        text: text.to_string(),
        log,
        to_choose: true,
    }
}

impl TradeRefusal {
    /// As a sentence of its own: `Choose an item class.`
    pub fn sentence(&self) -> String {
        let mut chars = self.text.chars();
        match chars.next() {
            Some(first) => format!("{}{}.", first.to_uppercase(), chars.as_str()),
            None => String::new(),
        }
    }
}

/// A search ready to open: the link and what it asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradeLink {
    pub link: String,
    /// How many modifiers are picked.
    pub picks: usize,
    /// How many of them the item must carry.
    pub at_least: u32,
    pub search_for: TradeSearchFor,
    pub any_base: bool,
    /// How many base types are searched for, each with a link of its own.
    pub searches: usize,
}

impl TradeLink {
    /// What `diag.log` says of opening it: counts and kinds, never a name.
    pub fn log_line(&self) -> String {
        let mut line = format!(
            "trade: opened, {} modifier{}, at least {}",
            self.picks,
            plural(self.picks),
            self.at_least
        );
        if self.search_for == TradeSearchFor::CraftStart {
            line.push_str(", a base to finish a craft");
        }
        if self.any_base {
            line.push_str(", any base");
        }
        if self.searches > 1 {
            line.push_str(&format!(", one of {} base types", self.searches));
        }
        line
    }
}

/// `s` with every byte but `A-Z a-z 0-9 - . _ ~` written `%XX` (UTF-8,
/// upper-case hex).
pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The trade search link for `league` and the search JSON `query`:
/// [`TRADE_SEARCH_URL`], the league and `?q=` and the query, both
/// percent-encoded. Refused for a league that would be a dot segment of its
/// own (`.` or `..`, which a browser resolves away) and for a link over
/// [`MAX_TRADE_LINK_CHARS`].
pub fn trade_link(league: &str, query: &Value) -> Result<String, TradeRefusal> {
    link_of(league, percent_encode(&query.to_string()))
}

/// [`trade_link`] with the query's `:` and `,` left literal, which a query
/// may hold, so that more picks fit. The site took two links in this form
/// (measured: the owner, 2026-12-23).
pub fn trade_link_light(league: &str, query: &Value) -> Result<String, TradeRefusal> {
    let q = percent_encode(&query.to_string());
    link_of(league, q.replace("%3A", ":").replace("%2C", ","))
}

fn link_of(league: &str, query: String) -> Result<String, TradeRefusal> {
    if league == "." || league == ".." {
        return Err(refuse(
            "the league name cannot be . or .. in a link: choose another in Settings",
            "the league is a dot segment",
        ));
    }
    let link = format!("{TRADE_SEARCH_URL}{}?q={query}", percent_encode(league));
    if link.len() > MAX_TRADE_LINK_CHARS {
        return Err(refuse(
            "too many modifiers for one link: remove one",
            "the link is too long",
        ));
    }
    Ok(link)
}

/// The craft list's help line in the fractured search: the list leads with
/// the rarest target, and which fracture gives the best route is the craft
/// window's fractured-base note's to say (`crate::craft`), not this list's.
pub const CRAFT_MODS_FRACTURED_HELP: &str =
    "The rarest leads this list. The craft window's fractured-base note names the fracture with the best route.";

/// The reason a craft's essence-only target (1.0.2: a modifier only an
/// essence adds, a Perfect essence's own among them) is in `not_searchable`
/// and left out of a fill: the trade site's stat list, as shipped, has no id
/// for it.
pub const ESSENCE_ONLY_NO_SEARCH_ID: &str =
    "Only an essence adds it, and the trade site's stat list has no id for it.";

/// The same for a modifier only an alloy adds (1.0.7).
pub const ALLOY_ONLY_NO_SEARCH_ID: &str =
    "Only an alloy adds it, and the trade site's stat list has no id for it.";

/// Whether an alloy, not an essence, alone adds the modifier.
fn alloy_only(data: &ClassData, mod_id: &str) -> bool {
    data.only_source(mod_id).is_some_and(|e| e.alloy == Some(true))
}

/// What the craft hands the trade panel: its item's class and base type
/// and its targets, each with its floor in force, in list order
/// (`crate::craft`'s planning or guiding item).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CraftTargets {
    /// As the `Item Class:` line writes it.
    pub class: String,
    pub base: Option<String>,
    /// (data modifier id, floor in force), in list order; never empty.
    pub targets: Vec<(String, u32)>,
    /// The craft item's level: the "From the craft" rows rank by the start
    /// weight at it, as the fractured-base note does. Not part of what a
    /// fill compares ([`CraftTargets::same_fill`]).
    pub item_level: Option<u32>,
    /// Planned on an item nobody holds: the panel looks for its base.
    pub imaginary: bool,
    /// What the engine plans the craft with.
    pub plan: CraftPlan,
}

/// What the engine plans a craft with, for the question of which bases
/// finish it. Not part of what a fill compares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CraftPlan {
    /// Every target, its floor in force written in, those the panel is not
    /// filled with included.
    pub targets: Vec<Target>,
    pub blocked: Vec<String>,
    pub switches: Switches,
}

impl CraftTargets {
    /// Whether a fill from `other` would fill the same selection: the same
    /// class, base type, targets and floors, both on an item nobody holds
    /// or neither.
    pub fn same_fill(&self, other: &CraftTargets) -> bool {
        self.class == other.class
            && self.base == other.base
            && self.targets == other.targets
            && self.imaginary == other.imaginary
    }
}

/// Everything the engine's answer on the kinds of start rests on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct StartQuestion {
    class: String,
    scope: TradeScope,
    /// The item level the search asks for, which decides the bases it has.
    asked: Option<u32>,
    /// The item level the bases are built at: one that reaches every tier,
    /// as the highest the search lists does. The best tiers a weak magic
    /// start is measured against only get better with the level, so a pick
    /// that is not a weak one here is not one at any lower level.
    level: u32,
    /// The lowest item level a listed base can finish the craft at: the one
    /// asked for, or what the picks and targets need when that is higher.
    least: u32,
    picks: Vec<CarriedMod>,
    plan: CraftPlan,
}

/// Which rarities one search asks for, and what stands behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct StartAnswer {
    rarity: StartRarity,
    notes: Vec<String>,
}

impl StartAnswer {
    /// The answer for a search over bases of `data`'s class. `by_level` is
    /// for magic left out by a weak magic start alone: the lower item level
    /// at which magic works, and the one at which it does not.
    fn new(
        data: &ClassData,
        routes: Result<StartRoutes, String>,
        by_level: Option<(u32, u32)>,
    ) -> StartAnswer {
        let routes = match routes {
            Ok(routes) => routes,
            Err(why) => return StartAnswer::unknown(&why),
        };
        let (rarity, note) = match routes.kinds {
            StartKinds::Both => (StartRarity::NonUnique, None),
            StartKinds::Magic => (StartRarity::Magic, Some(left_out("Rare"))),
            StartKinds::Rare if routes.magic_otherwise => {
                (StartRarity::Rare, Some(left_out("Magic")))
            }
            StartKinds::Rare => (
                StartRarity::Rare,
                Some(weak_magic_note(data, &routes.weak_magic)),
            ),
            StartKinds::NoneFound => (
                StartRarity::NonUnique,
                Some("No route was found from a base with one of your picks: check the routes after you grab the base you buy.".to_string()),
            ),
        };
        let by_level = by_level.map(|(least, level)| lower_levels_note(least, level));
        StartAnswer {
            rarity,
            notes: note.into_iter().chain(by_level).collect(),
        }
    }

    /// The question could not be asked.
    fn unknown(why: &str) -> StartAnswer {
        StartAnswer {
            rarity: StartRarity::NonUnique,
            notes: vec![format!(
                "Whether a magic or a rare base has a route could not be checked: {why}."
            )],
        }
    }
}

fn left_out(rarity: &str) -> String {
    format!("{rarity} bases are left out: not every one of your picks can start this craft on one.")
}

/// Why magic bases are left out when a weak magic start is the only cause,
/// and what brings them back: each of `weak` by the panel's name for it, at
/// the worst tier that would do, picks with the same tier named together.
fn weak_magic_note(data: &ClassData, weak: &[WeakMagicPick]) -> String {
    let mut by_tier: Vec<(Option<u32>, Vec<String>)> = Vec::new();
    for pick in weak {
        let name = data
            .find_mod(&pick.mod_id)
            .map_or_else(|| pick.mod_id.clone(), |m| m.lines.join(" / "));
        let tier = pick.top.last().copied();
        match by_tier.iter_mut().find(|(t, _)| *t == tier) {
            Some((_, names)) => names.push(name),
            None => by_tier.push((tier, vec![name])),
        }
    }
    let asks: Vec<String> = by_tier
        .iter()
        .map(|(tier, names)| {
            let tier = match tier {
                Some(t) => format!("T{t} or better"),
                None => "a better tier".to_string(),
            };
            format!("{tier} on {}", word_list(names, "and"))
        })
        .collect();
    format!(
        "Magic bases are left out: the helper does not make a magic base rare when its wanted prefix is below its two best tiers. Ask for {} to include them.",
        word_list(&asks, "and")
    )
}

/// Beside [`weak_magic_note`], when it holds at item level `level` but every
/// pick can start the craft on a magic base of item level `least`, which the
/// search would list too. The kind stays left out: the link sends no highest
/// item level; whether the site takes one is not checked. A base of the
/// higher level has no route.
fn lower_levels_note(least: u32, level: u32) -> String {
    format!(
        "That is so at item level {level}. At item level {least} a magic base can start this craft with your picks as they are, but the search asks only for a lowest item level, so it leaves those out too."
    )
}

/// What two answers say together: a kind counts when it counts in both, and
/// a pick that is a weak magic start in both needs the better of its tiers.
fn both_routes(a: StartRoutes, b: StartRoutes) -> StartRoutes {
    let mut weak_magic = a.weak_magic;
    for pick in b.weak_magic {
        match weak_magic.iter_mut().find(|p| p.mod_id == pick.mod_id) {
            Some(same) if pick.top.last() < same.top.last() => *same = pick,
            Some(_) => {}
            None => weak_magic.push(pick),
        }
    }
    StartRoutes {
        kinds: both_kinds(a.kinds, b.kinds),
        weak_magic,
        magic_otherwise: a.magic_otherwise || b.magic_otherwise,
    }
}

/// [`both_routes`] for the kinds.
fn both_kinds(a: StartKinds, b: StartKinds) -> StartKinds {
    let magic = |k| matches!(k, StartKinds::Both | StartKinds::Magic);
    let rare = |k| matches!(k, StartKinds::Both | StartKinds::Rare);
    match (magic(a) && magic(b), rare(a) && rare(b)) {
        (true, true) => StartKinds::Both,
        (true, false) => StartKinds::Magic,
        (false, true) => StartKinds::Rare,
        (false, false) => StartKinds::NoneFound,
    }
}

impl StartQuestion {
    /// The answer for each search of the question's scope: by base type, or
    /// `None` for any base in one search.
    fn ask(&self, engine: Option<&Engine>) -> Vec<(Option<String>, StartAnswer)> {
        let Some(data) = class_data_by_name(&self.class) else {
            return Vec::new();
        };
        let picks: Vec<TradePick> = self
            .picks
            .iter()
            .map(|p| TradePick {
                id: p.mod_id.clone(),
                floor: p.tier,
            })
            .collect();
        // Bases of one kind that hold as many modifiers get one answer at an
        // item level: the engine reads nothing else of a white base.
        type Known = ((BaseKind, u32), Result<StartRoutes, String>);
        let mut known: Vec<Known> = Vec::new();
        let mut routes = |base: &str, level: u32| -> Result<StartRoutes, String> {
            let engine = engine.ok_or("the shipped blueprints did not load")?;
            let kind = (BaseKind::of(data, base, level)?, level);
            if let Some((_, answer)) = known.iter().find(|(k, _)| *k == kind) {
                return answer.clone();
            }
            let white = planned_item(&self.class, base, level, Rarity::Normal, &[])?;
            let plan = &self.plan;
            let answer = engine.start_kinds(
                &white,
                &plan.targets,
                &plan.blocked,
                plan.switches,
                &self.picks,
            );
            known.push((kind, answer.clone()));
            answer
        };
        // One search's answer, over the bases that stand for it.
        let mut answer = |bases: &[&str]| -> StartAnswer {
            let mut at = |level| {
                bases
                    .iter()
                    .map(|base| routes(base, level))
                    .reduce(|a, b| Ok(both_routes(a?, b?)))
                    .unwrap_or_else(|| Err("no base takes the picks".to_string()))
            };
            let high = at(self.level);
            // The tiers a weak magic start is measured against are those the
            // item level reaches, so a lower one can answer differently.
            let weak_alone = high
                .as_ref()
                .is_ok_and(|r| r.kinds == StartKinds::Rare && !r.magic_otherwise);
            let by_level = (weak_alone && self.least < self.level)
                .then(|| at(self.least))
                .and_then(Result::ok)
                .filter(|low| matches!(low.kinds, StartKinds::Both | StartKinds::Magic))
                .map(|_| (self.least, self.level));
            StartAnswer::new(data, high, by_level)
        };
        let names = match &self.scope {
            TradeScope::Bases(_) => trade_fits(&self.class, &self.scope, self.asked, &picks)
                .unwrap_or_default()
                .into_iter()
                .filter(|f| f.lacks.is_empty())
                .map(|f| f.name)
                .collect(),
            TradeScope::Any => match any_base(&self.class, self.asked, &picks) {
                Err(_) => Vec::new(),
                Ok(AnyBase::Each(names)) => names,
                Ok(AnyBase::Class { fitting, .. }) => {
                    let bases: Result<Vec<&str>, String> = fitting
                        .iter()
                        .map(|v| ordinary_base(data, v, self.level))
                        .collect();
                    let all = match bases {
                        Ok(bases) => answer(&bases),
                        Err(why) => StartAnswer::unknown(&why),
                    };
                    return vec![(None, all)];
                }
            },
        };
        names
            .into_iter()
            .map(|name| {
                let answer = answer(&[&name]);
                (Some(name), answer)
            })
            .collect()
    }
}

/// What decides how a white base crafts: its modifier pool, and how many
/// modifiers it holds as a magic and as a rare item.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BaseKind {
    variant: &'static str,
    magic: Option<AffixLimits>,
    rare: Option<AffixLimits>,
}

impl BaseKind {
    fn of(data: &'static ClassData, base: &str, level: u32) -> Result<BaseKind, String> {
        let white = planned_item(&data.class, base, level, Rarity::Normal, &[])?;
        Ok(BaseKind {
            variant: data
                .variant_for_base(base)
                .ok_or_else(|| format!("{} has no base type {base}", data.class))?,
            magic: item_affix_limits(&white, &Rarity::Magic),
            rare: item_affix_limits(&white, &Rarity::Rare),
        })
    }
}

/// The first base of `variant` that holds the ordinary number of modifiers
/// (a Gloam Ring does not), to stand for its kind in a search for any base.
fn ordinary_base(
    data: &'static ClassData,
    variant: &str,
    level: u32,
) -> Result<&'static str, String> {
    for base in data.bases.iter().filter(|b| b.variant == variant) {
        let white = planned_item(&data.class, &base.name, level, Rarity::Normal, &[])?;
        let ordinary =
            |rarity| item_affix_limits(&white, &rarity) == affix_limits(&rarity, &white.class);
        if ordinary(Rarity::Magic) && ordinary(Rarity::Rare) {
            return Ok(&base.name);
        }
    }
    Err(format!("{} has no ordinary {variant} base", data.class))
}

/// The engine's answer, kept until the question changes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Starts {
    question: StartQuestion,
    answers: Vec<(Option<String>, StartAnswer)>,
}

/// One search the selection makes.
struct Search {
    /// Its base type; `None` for any base of the class.
    base: Option<String>,
    made: Result<Made, TradeRefusal>,
}

/// A search that could be built: its query, and its link unless that is
/// refused.
struct Made {
    query: TradeQuery,
    /// In the search for a base to finish a craft.
    start: Option<StartAnswer>,
    link: Result<String, TradeRefusal>,
}

impl Search {
    /// Its link, or why it has none.
    fn link(&self) -> Result<&str, &TradeRefusal> {
        let made = self.made.as_ref()?;
        made.link.as_deref()
    }
}

/// The panel's state: the selection, in memory only, the craft the last fill
/// read, and the engine's answer on what the search for a base to finish a
/// craft asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trade {
    sel: TradeSelection,
    filled: Option<CraftTargets>,
    starts: Option<Starts>,
}

impl Trade {
    pub fn selection(&self) -> &TradeSelection {
        &self.sel
    }

    /// `set_trade_search` with the craft at hand: opening the closed panel
    /// with a craft whose class, base, targets or floors differ from the
    /// last fill's fills the selection from it ([`Trade::fill`]); anything
    /// else is [`Trade::set`].
    pub fn set_with_craft(
        &mut self,
        next: &TradeSelection,
        craft: Option<&CraftTargets>,
    ) -> Result<Option<String>, TradeRefusal> {
        if let Some(c) = craft.filter(|c| next.open && !self.sel.open && !c.targets.is_empty()) {
            if !self.filled.as_ref().is_some_and(|f| f.same_fill(c)) {
                return Ok(Some(self.fill(next, c)));
            }
        }
        self.set(next)
    }

    /// The selection filled from `craft` (see the module doc): its class,
    /// its base type when the class lists it, a pick per target the base
    /// offers and the site can search at its floor in force, at most
    /// [`MAX_TRADE_PICKS`], no item level; *Search for*, *Match* and the
    /// strength from `next`, but a base to finish the craft for one planned
    /// on an item nobody holds. Returns the status line's words.
    fn fill(&mut self, next: &TradeSelection, craft: &CraftTargets) -> String {
        let mut sel = TradeSelection {
            open: true,
            class: Some(craft.class.clone()),
            both_slots: next.both_slots,
            search_for: if craft.imaginary {
                TradeSearchFor::CraftStart
            } else {
                next.search_for
            },
            strength: next.strength,
            ..TradeSelection::default()
        };
        self.filled = Some(craft.clone());
        let data = class_data_by_name(&craft.class);
        let base = craft
            .base
            .as_ref()
            .filter(|b| data.is_some_and(|d| d.bases.iter().any(|x| &x.name == *b)));
        let Some(base) = base else {
            self.sel = sel;
            return format!(
                "Filled from the craft: {}; its base type is not in the {} list, so no modifier was picked.",
                craft.class, craft.class
            );
        };
        sel.bases = vec![base.clone()];
        let scope = TradeScope::Bases(sel.bases.clone());
        let offer = trade_offer_over(&craft.class, &scope, None).ok();
        let (mut desecrated, mut unsearchable, mut over) = (0, 0, 0);
        let (mut essence_only, mut alloy_only_targets) = (0, 0);
        for (id, floor) in &craft.targets {
            let m = offer.as_ref().and_then(|o| offered(o, id));
            match m {
                None => {
                    // Desecration alone places it, an essence or an alloy
                    // alone adds it, or the base does not offer it: either
                    // way the search cannot ask for it.
                    match data.and_then(|d| d.find_mod(id)).map(|m| m.section) {
                        Some(Section::Desecrated) => desecrated += 1,
                        Some(Section::Essence) if data.is_some_and(|d| alloy_only(d, id)) => {
                            alloy_only_targets += 1;
                        }
                        Some(Section::Essence) => essence_only += 1,
                        _ => unsearchable += 1,
                    }
                }
                Some(m) if !m.search.searchable => unsearchable += 1,
                Some(_) if sel.picks.len() >= MAX_TRADE_PICKS => over += 1,
                Some(m) => sel.picks.push(TradePickChoice {
                    mod_id: id.clone(),
                    floor: m.tiers.contains(floor).then_some(*floor),
                }),
            }
        }
        let n = sel.picks.len();
        self.sel = sel;
        let mut line = format!(
            "Filled from the craft: {n} modifier{} at {} floor{}.",
            plural(n),
            if n == 1 { "its" } else { "their" },
            plural(n)
        );
        let mut left = Vec::new();
        if desecrated > 0 {
            left.push(format!("{desecrated} desecrated"));
        }
        if essence_only > 0 {
            left.push(format!("{essence_only} only an essence adds"));
        }
        if alloy_only_targets > 0 {
            left.push(format!("{alloy_only_targets} only an alloy adds"));
        }
        if unsearchable > 0 {
            left.push(format!("{unsearchable} the trade site cannot search"));
        }
        if over > 0 {
            left.push(format!("{over} past {MAX_TRADE_PICKS} in one search"));
        }
        if !left.is_empty() {
            line.push_str(&format!(" Left out: {}.", left.join(", ")));
        }
        line
    }

    /// `set_trade_search`: takes `next` (see the module doc). Returns what
    /// the status line should say about something dropped, or the refusal,
    /// with nothing changed.
    pub fn set(&mut self, next: &TradeSelection) -> Result<Option<String>, TradeRefusal> {
        let mut next = next.clone();
        if next.any_base {
            next.bases.clear();
        }
        let mut bases: Vec<String> = Vec::new();
        for base in std::mem::take(&mut next.bases) {
            if !bases.contains(&base) {
                bases.push(base);
            }
        }
        next.bases = bases;
        if next.bases.len() > MAX_TRADE_BASES {
            return Err(refuse(
                format!("at most {MAX_TRADE_BASES} base types in one search"),
                "too many base types",
            ));
        }
        if let Some(level) = next.item_level {
            if !(1..=MAX_TRADE_ITEM_LEVEL).contains(&level) {
                return Err(refuse(
                    format!(
                        "the minimum item level is a whole number from 1 to {MAX_TRADE_ITEM_LEVEL}"
                    ),
                    "item level out of range",
                ));
            }
        }
        if next.picks.len() > MAX_TRADE_PICKS {
            return Err(refuse(
                format!("at most {MAX_TRADE_PICKS} modifiers in one search"),
                "too many picks",
            ));
        }
        for (i, pick) in next.picks.iter().enumerate() {
            if next.picks[..i].iter().any(|p| p.mod_id == pick.mod_id) {
                return Err(refuse(
                    "a modifier is picked twice",
                    "a modifier picked twice",
                ));
            }
        }

        // A new class: its bases and picks start over.
        if next.class != self.sel.class {
            if let Some(class) = &next.class {
                if class_data_by_name(class).is_none() {
                    return Err(refuse(
                        format!("{class} is not an item class the helper knows"),
                        "unknown item class",
                    ));
                }
            }
            let cleared = self.sel.picks.len();
            next.bases.clear();
            next.any_base = false;
            next.picks.clear();
            self.sel = next;
            return Ok((cleared > 0).then(|| {
                format!(
                    "Item class changed: {cleared} pick{} cleared.",
                    plural(cleared)
                )
            }));
        }

        let Some(scope) = next.scope() else {
            if !next.picks.is_empty() {
                if self.sel.scope().is_none() {
                    return Err(to_choose("choose a base type first", "no base type"));
                }
                let n = next.picks.len();
                next.picks.clear();
                self.sel = next;
                return Ok(Some(format!(
                    "No base type: {n} pick{} cleared.",
                    plural(n)
                )));
            }
            self.sel = next;
            return Ok(None);
        };
        let Some(class) = next.class.clone() else {
            return Err(to_choose("choose an item class first", "no item class"));
        };
        let data = class_data_by_name(&class).ok_or_else(|| {
            refuse(
                format!("{class} is not an item class the helper knows"),
                "unknown item class",
            )
        })?;
        let unknown = |base: &&String| !data.bases.iter().any(|b| b.name == **base);
        if let Some(base) = next.bases.iter().find(unknown) {
            return Err(refuse(
                format!("{class} has no base type {base}"),
                "unknown base type",
            ));
        }
        let offer = trade_offer_over(&class, &scope, next.item_level)
            .map_err(|e| refuse(e, "the base's modifiers could not be read"))?;
        let words = ScopeWords::of(&next);

        let moved = next.scope() != self.sel.scope() || next.item_level != self.sel.item_level;
        let mut note = None;
        if moved {
            // Keep what the bases still offer at this level.
            let before = next.picks.len();
            next.picks
                .retain(|p| offered(&offer, &p.mod_id).is_some_and(|m| m.search.searchable));
            let dropped = before - next.picks.len();
            let mut reset = 0;
            for pick in &mut next.picks {
                let tiers = offered(&offer, &pick.mod_id).map(|m| &m.tiers);
                if let (Some(floor), Some(tiers)) = (pick.floor, tiers) {
                    if !tiers.contains(&floor) {
                        pick.floor = None;
                        reset += 1;
                    }
                }
            }
            let mut parts = Vec::new();
            if dropped > 0 {
                parts.push(format!(
                    "{dropped} pick{} dropped: {} cannot roll on {} at this item level.",
                    plural(dropped),
                    if dropped == 1 { "it" } else { "they" },
                    words.on
                ));
            }
            if reset > 0 {
                parts.push(format!(
                    "{reset} floor{} back to Any tier: not reachable at this item level.",
                    plural(reset)
                ));
            }
            if !parts.is_empty() {
                note = Some(parts.join(" "));
            }
        } else {
            for pick in &next.picks {
                let Some(m) = offered(&offer, &pick.mod_id) else {
                    return Err(refuse(
                        format!(
                            "{} is not a modifier {} at this item level",
                            pick.mod_id, words.offers
                        ),
                        "a modifier the base does not offer",
                    ));
                };
                if !m.search.searchable {
                    return Err(refuse(
                        format!(
                            "{} cannot be searched on the trade site: {}",
                            m.lines.join(" / "),
                            unsearchable_reason(m.search.reason.as_deref())
                        ),
                        "a modifier the trade site cannot search",
                    ));
                }
                // A pick already held stays when the mode switches; only a
                // new one is refused.
                let held = self.sel.picks.iter().any(|p| p.mod_id == pick.mod_id);
                if next.search_for == TradeSearchFor::Fractured
                    && m.search.fractured.is_empty()
                    && !held
                {
                    return Err(refuse(
                        format!(
                            "{} cannot be searched fractured: {NO_FRACTURED_STAT}",
                            m.lines.join(" / ")
                        ),
                        "a modifier with no fractured stat",
                    ));
                }
                if let Some(floor) = pick.floor {
                    if !m.tiers.contains(&floor) {
                        return Err(refuse(
                            format!(
                                "T{floor} is not a tier of {} {} at this item level",
                                m.lines.join(" / "),
                                words.reaches
                            ),
                            "a floor the base does not reach",
                        ));
                    }
                }
            }
        }
        self.sel = next;
        Ok(note)
    }

    /// `craft` while the panel's class is its class.
    fn craft_here<'a>(&self, craft: Option<&'a CraftTargets>) -> Option<&'a CraftTargets> {
        craft.filter(|c| self.sel.class.as_deref() == Some(c.class.as_str()))
    }

    /// The item level the picked floors need, or `None` with no class, base
    /// type or floor. A base to finish a craft needs what every target of
    /// `craft` needs too, those left out of the search included.
    pub fn suggested_item_level(&self, craft: Option<&CraftTargets>) -> Option<u32> {
        let sel = &self.sel;
        let mut picks = sel.picked();
        if sel.search_for == TradeSearchFor::CraftStart {
            let targets = self.craft_here(craft).map_or(&[][..], |c| &c.targets);
            picks.extend(targets.iter().map(|(id, floor)| TradePick {
                id: id.clone(),
                floor: Some(*floor),
            }));
        }
        suggested_item_level_over(sel.class.as_deref()?, &sel.scope()?, &picks)
    }

    /// The item level the searches ask for: the typed one, or the suggested
    /// one when the field is blank.
    fn asked_item_level(&self, craft: Option<&CraftTargets>) -> Option<u32> {
        self.sel
            .item_level
            .or_else(|| self.suggested_item_level(craft))
    }

    /// What the engine is asked about the selection and `craft`; `None` when
    /// the panel searches for something else or is not filled in.
    /// `blocked` is the Settings list, which stands with no craft.
    fn start_question(
        &self,
        craft: Option<&CraftTargets>,
        blocked: &[String],
    ) -> Option<StartQuestion> {
        let sel = &self.sel;
        if sel.search_for != TradeSearchFor::CraftStart || sel.picks.is_empty() {
            return None;
        }
        let (class, scope) = (sel.class.clone()?, sel.scope()?);
        let craft = self.craft_here(craft);
        let asked = self.asked_item_level(craft);
        // Not the craft's own item level: the search has no highest one, so
        // it lists bases of every level up to where all tiers can roll.
        let level = default_item_level().max(asked.unwrap_or(0));
        // "Any tier" is the worst one, where the engine reads no floor as the
        // best.
        let offer = trade_offer_over(&class, &scope, Some(level)).ok()?;
        let worst = |id: &str| offered(&offer, id).and_then(|m| m.tiers.last().copied());
        let wanted: Vec<Target> = sel
            .picks
            .iter()
            .map(|p| Target::new(p.mod_id.as_str(), p.floor.or_else(|| worst(&p.mod_id))))
            .collect();
        let plan = match craft {
            Some(c) => c.plan.clone(),
            // No craft: the picks are what the player wants.
            None => CraftPlan {
                targets: wanted.clone(),
                blocked: blocked.to_vec(),
                switches: Switches::default(),
            },
        };
        let needs: Vec<TradePick> = wanted
            .iter()
            .chain(&plan.targets)
            .map(|t| TradePick {
                id: t.mod_id.clone(),
                floor: t.floor,
            })
            .collect();
        let least = suggested_item_level_over(&class, &scope, &needs)
            .max(asked)
            .unwrap_or(level);
        Some(StartQuestion {
            class,
            scope,
            asked,
            level,
            least,
            picks: sel
                .picks
                .iter()
                .map(|p| CarriedMod::new(p.mod_id.as_str(), p.floor))
                .collect(),
            plan,
        })
    }

    /// Asks the engine which rarities the search for a base to finish a
    /// craft should ask for, when what the answer rests on changed since the
    /// last time; the answer is kept for every view and link until then.
    /// Returns whether it asked. `App` calls it before an open panel's view
    /// and before a link is opened.
    pub fn ask_starts(
        &mut self,
        engine: Option<&Engine>,
        craft: Option<&CraftTargets>,
        blocked: &[String],
    ) -> bool {
        let Some(question) = self.start_question(craft, blocked) else {
            return false;
        };
        if self.starts.as_ref().is_some_and(|s| s.question == question) {
            return false;
        }
        let answers = question.ask(engine);
        self.starts = Some(Starts { question, answers });
        true
    }

    /// The searches the selection makes in `league`, one per chosen base
    /// type or one for any base; `Err` when something is still to choose or
    /// no base of the class takes the picks.
    fn searches(
        &self,
        league: &str,
        craft: Option<&CraftTargets>,
    ) -> Result<Vec<Search>, TradeRefusal> {
        let sel = &self.sel;
        let Some(class) = &sel.class else {
            return Err(to_choose("choose an item class", "no item class"));
        };
        let Some(scope) = sel.scope() else {
            return Err(to_choose("choose a base type", "no base type"));
        };
        if sel.picks.is_empty() {
            return Err(to_choose(
                "pick at least one modifier",
                "no modifier picked",
            ));
        }
        let picks = sel.picked();
        let level = self.asked_item_level(craft);
        let bases: Vec<Option<String>> = match &scope {
            TradeScope::Bases(names) => names.iter().cloned().map(Some).collect(),
            TradeScope::Any => match any_base(class, level, &picks)
                .map_err(|e| refuse(e, "no base type takes the picks"))?
            {
                AnyBase::Class { .. } => vec![None],
                AnyBase::Each(names) => names.into_iter().map(Some).collect(),
            },
        };
        // Among several, a base that lacks a pick says which.
        let fits = if bases.len() > 1 {
            trade_fits(class, &scope, level, &picks).unwrap_or_default()
        } else {
            Vec::new()
        };
        Ok(bases
            .into_iter()
            .map(|base| {
                let lacks = fits
                    .iter()
                    .find(|f| Some(&f.name) == base.as_ref() && !f.lacks.is_empty());
                let made = match lacks {
                    Some(fit) => Err(refuse(
                        cannot_roll(class, fit.variant, &fit.lacks, &picks),
                        "a base type that lacks a pick",
                    )),
                    None => self.make(league, class, base.as_deref(), level, &picks),
                };
                Search { base, made }
            })
            .collect())
    }

    /// One search: `base`'s, or any base's of `class`.
    fn make(
        &self,
        league: &str,
        class: &str,
        base: Option<&str>,
        item_level: Option<u32>,
        picks: &[TradePick],
    ) -> Result<Made, TradeRefusal> {
        let sel = &self.sel;
        let start = (sel.search_for == TradeSearchFor::CraftStart).then(|| {
            let answers = self.starts.iter().flat_map(|s| &s.answers);
            answers
                .into_iter()
                .find(|(b, _)| b.as_deref() == base)
                .map_or_else(
                    || StartAnswer::unknown("the craft was not planned yet"),
                    |(_, answer)| answer.clone(),
                )
        });
        let mode = match (sel.search_for, &start) {
            (TradeSearchFor::Fractured, _) => SearchMode::Fractured,
            (_, Some(start)) => SearchMode::CraftStart {
                strength: sel.strength,
                rarity: start.rarity,
            },
            (_, None) => SearchMode::Magic {
                both_slots: sel.both_slots,
            },
        };
        let query = base_query(&BaseSearch {
            class: class.to_string(),
            base: base.map(str::to_string),
            item_level,
            picks: picks.to_vec(),
            mode,
        })
        .map_err(|e| refuse(e, "the search could not be built"))?;
        let link = if start.is_some() {
            trade_link_light(league, &query.query)
        } else {
            trade_link(league, &query.query)
        };
        Ok(Made { query, start, link })
    }

    /// `search`, ready to open; `all` are the selection's searches.
    fn ready(&self, search: &Search, all: &[Search]) -> Result<TradeLink, TradeRefusal> {
        let made = search.made.as_ref().map_err(Clone::clone)?;
        Ok(TradeLink {
            link: made.link.clone()?,
            picks: self.sel.picks.len(),
            at_least: made.query.count,
            search_for: self.sel.search_for,
            any_base: self.sel.any_base,
            searches: all.len(),
        })
    }

    /// The link `open_trade_search` opens for `league`: the only one there
    /// is, or why there is none or not one alone.
    pub fn link(
        &self,
        league: &str,
        craft: Option<&CraftTargets>,
    ) -> Result<TradeLink, TradeRefusal> {
        let all = self.searches(league, craft)?;
        let mut linked = all.iter().filter(|s| s.link().is_ok());
        match (linked.next(), linked.next()) {
            (Some(only), None) => self.ready(only, &all),
            (Some(_), Some(_)) => Err(refuse(
                "each base type has its own search: open one of them",
                "more than one search",
            )),
            (None, _) => Err(no_link(&all)),
        }
    }

    /// The link `open_trade_base` opens for `league`: the one built here for
    /// the base type `base`. Any other value is refused, without repeating
    /// it.
    pub fn base_link(
        &self,
        league: &str,
        base: &str,
        craft: Option<&CraftTargets>,
    ) -> Result<TradeLink, TradeRefusal> {
        let all = self.searches(league, craft)?;
        let search = all.iter().find(|s| s.base.as_deref() == Some(base));
        let search = search.ok_or_else(|| {
            refuse(
                "that base type is not one of the searches",
                "not a base type of the searches",
            )
        })?;
        self.ready(search, &all)
    }

    /// The panel's view with the search opening in `league`, its line saying
    /// `league_note`; the craft's targets lead as their own list while the
    /// panel's class is `craft`'s.
    pub fn view(
        &self,
        league: &str,
        league_note: Option<String>,
        craft: Option<&CraftTargets>,
    ) -> TradeView {
        let sel = &self.sel;
        let mut view = TradeView {
            selection: sel.clone(),
            classes: Vec::new(),
            bases: Vec::new(),
            can_add_base: sel.bases.len() < MAX_TRADE_BASES,
            base_limit: (sel.bases.len() >= MAX_TRADE_BASES)
                .then(|| format!("At most {MAX_TRADE_BASES} base types in one search.")),
            prefixes: Vec::new(),
            suffixes: Vec::new(),
            not_searchable: Vec::new(),
            craft_mods: Vec::new(),
            craft_mods_help: None,
            can_pick: sel.picks.len() < MAX_TRADE_PICKS,
            pick_limit: (sel.picks.len() >= MAX_TRADE_PICKS)
                .then(|| format!("At most {MAX_TRADE_PICKS} modifiers in one search.")),
            count_line: None,
            search_notes: Vec::new(),
            suggested_item_level: None,
            league: league.to_string(),
            league_note,
            searches: Vec::new(),
            skip_line: None,
            link: None,
            can_search: false,
            why_not: None,
        };
        if !sel.open {
            return view;
        }
        view.classes = index().classes.iter().map(|c| c.class.clone()).collect();
        view.suggested_item_level = self.suggested_item_level(craft);
        let scope = sel.scope();
        if let Some(data) = sel.class.as_deref().and_then(class_data_by_name) {
            for b in &data.bases {
                if !view.bases.contains(&b.name) {
                    view.bases.push(b.name.clone());
                }
            }
            let offer = scope.as_ref().and_then(|scope| {
                Some((
                    scope,
                    trade_offer_over(&data.class, scope, sel.item_level).ok()?,
                ))
            });
            if let Some((scope, offer)) = offer {
                for m in offer.prefixes.iter().chain(&offer.suffixes) {
                    let side = side_of(m.kind);
                    if !m.search.searchable {
                        view.not_searchable.push(TradeUnsearchableView {
                            mod_id: m.id.to_string(),
                            side,
                            text: m.lines.join(" / "),
                            reason: unsearchable_reason(m.search.reason.as_deref()),
                        });
                        continue;
                    }
                    let pick = sel.picks.iter().find(|p| p.mod_id == m.id);
                    let floor = pick.and_then(|p| p.floor);
                    // A picked floor counts down to that tier.
                    let weight = match floor {
                        Some(_) => {
                            start_weight_over(&data.class, scope, sel.item_level, m.id, floor)
                                .unwrap_or_else(|_| m.weight.clone())
                        }
                        None => m.weight.clone(),
                    };
                    let row = TradeModView {
                        mod_id: m.id.to_string(),
                        side,
                        text: m.lines.join(" / "),
                        floors: floor_options(&m.tiers),
                        picked: pick.is_some(),
                        floor,
                        weight: format!("{:.1}", weight.weight),
                        weight_source: match weight.source {
                            WeightSource::Spawn => TradeWeightSource::Spawn,
                            WeightSource::Default => TradeWeightSource::Default,
                        },
                        default_reason: weight.reason.clone(),
                        weight_from: match weight.source {
                            WeightSource::Spawn => weight_from(&weight.odds),
                            WeightSource::Default => None,
                        },
                        fractured_reason: m
                            .search
                            .fractured
                            .is_empty()
                            .then(|| NO_FRACTURED_STAT.to_string()),
                        lacked_by: m.lacked_by.clone(),
                    };
                    match m.kind {
                        Kind::Prefix => view.prefixes.push(row),
                        Kind::Suffix => view.suffixes.push(row),
                    }
                }
            }
        }
        if let Some(c) = self.craft_here(craft) {
            // The craft's essence- or alloy-only targets: no stat id to search.
            if let Some(data) = class_data_by_name(&c.class) {
                for (id, _) in &c.targets {
                    let Some(m) = data.find_mod(id).filter(|m| m.section == Section::Essence)
                    else {
                        continue;
                    };
                    view.not_searchable.push(TradeUnsearchableView {
                        mod_id: m.id.clone(),
                        side: side_of(m.kind),
                        text: m.lines.join(" / "),
                        reason: if alloy_only(data, &m.id) {
                            ALLOY_ONLY_NO_SEARCH_ID
                        } else {
                            ESSENCE_ONLY_NO_SEARCH_ID
                        }
                        .to_string(),
                    });
                }
            }
            let order = |id: &str| c.targets.iter().position(|(t, _)| t == id);
            let mut rows: Vec<TradeModView> = Vec::new();
            for list in [&mut view.prefixes, &mut view.suffixes] {
                let (craft_rows, rest): (Vec<_>, Vec<_>) =
                    list.drain(..).partition(|r| order(&r.mod_id).is_some());
                *list = rest;
                rows.extend(craft_rows);
            }
            // Rarest first by the start weight at the craft's floor in force
            // and its item level, the fractured-base note's own measure, not
            // the row's shown weight (which follows the pick's floor); a
            // default or unknown weight last. Target order first, so a tie
            // keeps it.
            let rank = |r: &TradeModView| -> Option<f64> {
                let (_, floor) = c.targets.iter().find(|(t, _)| *t == r.mod_id)?;
                start_weight_over(
                    &c.class,
                    scope.as_ref()?,
                    c.item_level,
                    &r.mod_id,
                    Some(*floor),
                )
                .ok()
                .filter(|w| w.source != WeightSource::Default && w.weight.is_finite())
                .map(|w| w.weight)
            };
            rows.sort_by_key(|r| order(&r.mod_id));
            let keys: Vec<(String, Option<f64>)> =
                rows.iter().map(|r| (r.mod_id.clone(), rank(r))).collect();
            let key = |r: &TradeModView| {
                let w = keys
                    .iter()
                    .find(|(id, _)| *id == r.mod_id)
                    .and_then(|(_, w)| *w);
                (w.is_none(), -w.unwrap_or(0.0))
            };
            rows.sort_by(|a, b| {
                let (ka, kb) = (key(a), key(b));
                ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
            });
            if sel.search_for == TradeSearchFor::Fractured && !rows.is_empty() {
                view.craft_mods_help = Some(CRAFT_MODS_FRACTURED_HELP.to_string());
            }
            view.craft_mods = rows;
        }
        match self.searches(league, craft) {
            Ok(all) => self.show_searches(&mut view, &all),
            Err(r) => view.why_not = Some(why_not(&r)),
        }
        view
    }

    /// The view's part on the searches: what they ask for, each base type's
    /// link, and the one link when there is one alone.
    fn show_searches(&self, view: &mut TradeView, all: &[Search]) {
        let sel = &self.sel;
        let made: Vec<(&Search, &Made)> = all
            .iter()
            .filter_map(|s| Some((s, s.made.as_ref().ok()?)))
            .collect();
        if let Some((_, first)) = made.first() {
            view.count_line = Some(match sel.search_for {
                TradeSearchFor::Magic => count_line(&first.query, sel.both_slots).to_string(),
                TradeSearchFor::Fractured => first.query.count_line.clone(),
                TradeSearchFor::CraftStart => craft_start_line(&made),
            });
            if !first.query.skip.is_empty() {
                view.skip_line = Some(format!(
                    "Skip these in the results, which cannot roll every pick: {}.",
                    first.query.skip.join("; ")
                ));
            }
            if sel.search_for == TradeSearchFor::CraftStart {
                view.search_notes = craft_start_notes(&made);
            }
        }
        for s in all {
            let Some(base) = &s.base else { continue };
            view.searches.push(TradeBaseView {
                base: base.clone(),
                link: s.link().ok().map(str::to_string),
                why_not: s.link().err().map(TradeRefusal::sentence),
                asks: s.made.as_ref().ok().and_then(asks),
            });
        }
        let links: Vec<&str> = all.iter().filter_map(|s| s.link().ok()).collect();
        match links.as_slice() {
            [] => view.why_not = Some(why_not(&no_link(all))),
            [only] => {
                view.link = Some(only.to_string());
                view.can_search = true;
            }
            _ => {}
        }
    }
}

/// Why none of `all`, one search or more, has a link: their one reason, or
/// that they differ.
fn no_link(all: &[Search]) -> TradeRefusal {
    let mut reasons = all.iter().filter_map(|s| s.link().err());
    match reasons.next() {
        Some(first) if reasons.all(|r| r == first) => first.clone(),
        _ => refuse(
            "none of the chosen base types can roll every pick",
            "no base type takes the picks",
        ),
    }
}

/// How the lines name the bases of a selection.
struct ScopeWords {
    /// `cannot roll on <this base>`
    on: &'static str,
    /// `is not a modifier <this base offers>`
    offers: &'static str,
    /// `is not a tier of ... <this base reaches>`
    reaches: &'static str,
}

impl ScopeWords {
    fn of(sel: &TradeSelection) -> ScopeWords {
        let (on, offers, reaches) = if sel.any_base {
            (
                "any base of this class",
                "a base of this class offers",
                "a base of this class reaches",
            )
        } else if sel.bases.len() > 1 {
            (
                "any of these bases",
                "one of these bases offers",
                "one of these bases reaches",
            )
        } else {
            ("this base", "this base offers", "this base reaches")
        };
        ScopeWords {
            on,
            offers,
            reaches,
        }
    }
}

/// `cannot roll <modifier>`, each of `lacks` by its text, joined by `or`:
/// with its floor and the item level where the base has it at another one.
fn cannot_roll(class: &str, variant: &str, lacks: &[String], picks: &[TradePick]) -> String {
    let data = class_data_by_name(class);
    let names: Vec<String> = lacks
        .iter()
        .map(|id| {
            let Some(m) = data.and_then(|d| d.find_mod(id)) else {
                return id.clone();
            };
            let text = m.lines.join(" / ");
            if m.tiers_on(variant).is_empty() {
                return text;
            }
            match picks.iter().find(|p| p.id == *id).and_then(|p| p.floor) {
                Some(floor) => format!("{text} at T{floor} at this item level"),
                None => format!("{text} at this item level"),
            }
        })
        .collect();
    format!("cannot roll {}", names.join(" or "))
}

/// What the search for a base to finish a craft asks for, in plain words;
/// what differs between the base types is each one's own ([`asks`]).
fn craft_start_line(made: &[(&Search, &Made)]) -> String {
    let same = |a: &dyn Fn(&Made) -> String| {
        let first = a(made[0].1);
        made.iter().all(|(_, m)| a(m) == first).then_some(first)
    };
    let rarity = same(&|m| rarity_words(m).0.to_string());
    let count = if made[0].1.query.count == 2 {
        "at least two of your picks, each at its floor or better"
    } else {
        "at least one of your picks at its floor or better"
    };
    let mut line = format!(
        "The search asks for {} with {count}",
        rarity.as_deref().unwrap_or("a base")
    );
    if made.iter().any(|(_, m)| m.query.minimum_sum.is_some()) {
        let sum = same(&|m| {
            m.query
                .minimum_sum
                .map(|s| s.to_string())
                .unwrap_or_default()
        });
        line.push_str(", worth at least as much as the hardest of them alone: ");
        match sum {
            Some(sum) => line.push_str(&format!("a weighted sum of {sum} or more")),
            None => line.push_str("a least weighted sum, for each base type its own"),
        }
        let weighed = |(_, m): &(&Search, &Made)| {
            let entries = &m.query.entries;
            entries
                .iter()
                .all(|e| e.weight.source != WeightSource::Default)
        };
        line.push_str(if made.iter().all(weighed) {
            ". The hardest is the pick worth the most at its floor"
        } else {
            ". The odds of these modifiers are not known, so each counts the same"
        });
    }
    line.push_str(". Results come cheapest first.");
    line
}

/// The rarity a search for a base to finish a craft asks for: in the line,
/// and beside its base type.
fn rarity_words(made: &Made) -> (&'static str, &'static str) {
    match made.start.as_ref().map(|s| s.rarity) {
        Some(StartRarity::Magic) => ("a magic base", "Magic only"),
        Some(StartRarity::Rare) => ("a rare base", "Rare only"),
        _ => ("a magic or rare base", "Magic or rare"),
    }
}

/// [`TradeBaseView::asks`].
fn asks(made: &Made) -> Option<String> {
    made.start.as_ref()?;
    let rarity = rarity_words(made).1;
    Some(match made.query.minimum_sum {
        Some(sum) => format!("{rarity}, a sum of {sum} or more"),
        None => rarity.to_string(),
    })
}

/// What to look at before buying a base to finish a craft: what the search
/// cannot rule out.
pub const CRAFT_START_CHECK: &str = "Before you buy, look at the base's other modifiers: the search does not ask for free slots, and a low tier of one of your picks still adds a little to the sum but blocks that modifier.";

/// [`TradeView::search_notes`]: each search's own notes, named by its base
/// type unless every search has the note, then [`CRAFT_START_CHECK`].
fn craft_start_notes(made: &[(&Search, &Made)]) -> Vec<String> {
    let own = |m: &Made| -> Vec<String> {
        let start = m.start.iter().flat_map(|s| s.notes.clone());
        start.chain(m.query.minimum_note.clone()).collect()
    };
    let mut notes: Vec<String> = Vec::new();
    for (search, m) in made {
        for note in own(m) {
            let shared = made.iter().all(|(_, other)| own(other).contains(&note));
            let line = match &search.base {
                Some(base) if !shared => format!("{base}: {note}"),
                _ => note,
            };
            if !notes.contains(&line) {
                notes.push(line);
            }
        }
    }
    notes.push(CRAFT_START_CHECK.to_string());
    notes
}

fn why_not(r: &TradeRefusal) -> StatusLine {
    if r.to_choose {
        StatusLine::info(r.sentence())
    } else {
        StatusLine::error(r.sentence())
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}

fn offered<'a>(offer: &'a TradeOfferOver<'static>, id: &str) -> Option<&'a OfferedMod<'static>> {
    offer
        .prefixes
        .iter()
        .chain(&offer.suffixes)
        .find(|m| m.id == id)
}

fn side_of(kind: Kind) -> ModSide {
    match kind {
        Kind::Prefix => ModSide::Prefix,
        Kind::Suffix => ModSide::Suffix,
    }
}

/// `Any tier`, then `At least T<n>` per reachable tier, best first.
fn floor_options(tiers: &[u32]) -> Vec<FloorOption> {
    let mut options = vec![FloorOption {
        floor: None,
        label: "Any tier".to_string(),
    }];
    options.extend(tiers.iter().map(|t| FloorOption {
        floor: Some(*t),
        label: format!("At least T{t}"),
    }));
    options
}

/// Where a real weight's pool weights come from, read from the weights the
/// odds counted (`ch-data`'s `WeightSources`), never from its basis text:
/// poe2db's weights with their fetch date, called pre-1.0 where they are,
/// then each other source with the date it was read, and whether poe2db shows
/// only its placeholder for the pool or a counted weight is an estimate.
/// `None` for odds that count no weight.
fn weight_from(odds: &Odds) -> Option<String> {
    let weights = odds.weights().filter(|w| !w.is_empty())?;
    let mut parts: Vec<String> = Vec::new();
    if let Some(poe2db) = &weights.poe2db {
        let age = if poe2db.pre_1_0 { "pre-1.0, " } else { "" };
        parts.push(format!("{age}poe2db fetched {}", poe2db.fetched));
    }
    for source in &weights.overrides {
        parts.push(format!("{} read {}", source.name, source.read));
    }
    let mut line = format!("weight: {}", parts.join("; "));
    if weights.poe2db_has_none() {
        line.push_str(", poe2db shows only its placeholder");
    }
    if weights.estimate {
        line.push_str(", some of them an estimate");
    }
    Some(line)
}

/// The mapping's reason in the panel's words.
fn unsearchable_reason(reason: Option<&str>) -> String {
    match reason {
        Some("hybrid") => "more than one line; the trade site lists each line as its own stat",
        Some("no trade stat") => "no trade site stat for this text",
        Some(other) => other,
        None => "no trade site stat for this text",
    }
    .to_string()
}

/// What the search asks for, and why when it differs from the choice.
fn count_line(query: &TradeQuery, both_slots: bool) -> &'static str {
    let has = |kind: Kind| query.entries.iter().any(|e| e.kind == kind);
    match (has(Kind::Prefix), has(Kind::Suffix), both_slots) {
        (true, true, true) => "The search asks for two: one prefix and one suffix.",
        (_, _, false) => "The search asks for at least one of your picks.",
        (true, false, true) => {
            "Your picks are all prefixes and a magic item holds one, so the search asks for one."
        }
        _ => "Your picks are all suffixes and a magic item holds one, so the search asks for one.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unreserved_bytes_stay_literal() {
        assert_eq!(percent_encode("Forbidden Rites"), "Forbidden%20Rites");
        assert_eq!(percent_encode("AZaz09-._~"), "AZaz09-._~");
        assert_eq!(percent_encode("../x?y#z"), "..%2Fx%3Fy%23z");
        assert_eq!(percent_encode("a+b%c&d=e"), "a%2Bb%25c%26d%3De");
        assert_eq!(percent_encode("é"), "%C3%A9");
        assert_eq!(percent_encode(r#"{"a":1}"#), "%7B%22a%22%3A1%7D");
    }

    /// The line under a picked modifier names what its weight counts: poe2db's
    /// weights as pre-1.0 only where they are, and poe2db as having none only
    /// where it has none.
    #[test]
    fn a_weight_names_its_true_source() {
        use ch_engine::ch_data::{CountedSource, Poe2dbWeights, WeightSources};
        let line = |poe2db: Option<bool>, patched: Option<bool>| {
            weight_from(&Odds::known(1, 4, "weight").with_weights(WeightSources {
                poe2db: poe2db.map(|pre_1_0| Poe2dbWeights {
                    fetched: "2026-12-24".into(),
                    pre_1_0,
                }),
                overrides: patched
                    .map(|patched| CountedSource {
                        name: "Test Source".into(),
                        read: "2026-12-18".into(),
                        patched,
                    })
                    .into_iter()
                    .collect(),
                estimate: false,
            }))
        };
        let said = |text: &str| Some(text.to_string());
        assert_eq!(line(Some(true), None), said("weight: pre-1.0, poe2db fetched 2026-12-24"));
        assert_eq!(line(Some(false), None), said("weight: poe2db fetched 2026-12-24"));
        assert_eq!(
            line(Some(true), Some(true)),
            said("weight: pre-1.0, poe2db fetched 2026-12-24; Test Source read 2026-12-18")
        );
        assert_eq!(
            line(None, Some(false)),
            said("weight: Test Source read 2026-12-18, poe2db shows only its placeholder")
        );
        assert_eq!(line(None, Some(true)), said("weight: Test Source read 2026-12-18"));
        assert_eq!(line(None, None), None);
    }

    /// The engine is asked when the selection or the craft changes, and its
    /// answer kept: no view and no link asks it again.
    #[test]
    fn the_kinds_of_start_are_asked_once_per_change() {
        const LIFE: &str = "prefix-to-maximum-life";
        const FIRE: &str = "suffix-to-fire-resistance";
        let engine = Engine::shipped().expect("the shipped blueprints");
        let sel = TradeSelection {
            open: true,
            class: Some("Rings".to_string()),
            bases: vec!["Sapphire Ring".to_string()],
            picks: vec![TradePickChoice {
                mod_id: LIFE.to_string(),
                floor: Some(3),
            }],
            search_for: TradeSearchFor::CraftStart,
            ..TradeSelection::default()
        };
        let mut trade = Trade {
            sel,
            ..Trade::default()
        };
        let mut craft = CraftTargets {
            class: "Rings".to_string(),
            base: Some("Sapphire Ring".to_string()),
            targets: vec![(LIFE.to_string(), 3)],
            item_level: Some(82),
            imaginary: true,
            plan: CraftPlan {
                targets: vec![Target::new(LIFE, Some(3))],
                ..CraftPlan::default()
            },
        };
        let ask = |t: &mut Trade, c: &CraftTargets| t.ask_starts(Some(&engine), Some(c), &[]);
        assert!(ask(&mut trade, &craft), "the first time");
        assert!(!ask(&mut trade, &craft), "nothing changed");
        trade.view("Standard", None, Some(&craft));
        assert!(!ask(&mut trade, &craft), "after a view");
        // The strength is no part of the question; the craft's targets, its
        // blocked list, the picks and the level are.
        trade.sel.strength = StartStrength::TwoOrMore;
        assert!(!ask(&mut trade, &craft));
        craft.plan.targets.push(Target::new(FIRE, Some(3)));
        assert!(ask(&mut trade, &craft), "a target more");
        craft.plan.blocked.push("omen-of-whittling".to_string());
        assert!(ask(&mut trade, &craft), "a currency blocked");
        trade.sel.picks[0].floor = Some(2);
        assert!(ask(&mut trade, &craft), "another floor");
        trade.sel.item_level = Some(80);
        assert!(ask(&mut trade, &craft), "another level");
        assert!(!ask(&mut trade, &craft));
        // The other two searches never ask.
        trade.sel.search_for = TradeSearchFor::Magic;
        trade.sel.picks.clear();
        assert!(!ask(&mut trade, &craft));
    }

    /// The search lists every item level from the one it asks for up, so the
    /// kinds are decided at the highest, whatever the craft's own level is.
    /// Physical damage at T3 is below the two best tiers a ring of item level
    /// 75 or more rolls and among those of one of item level 60: the note
    /// says which level it speaks for.
    #[test]
    fn a_magic_base_that_works_only_at_a_lower_item_level_is_said() {
        const PHYS: &str = "prefix-adds-to-physical-damage-to-attacks";
        const LIFE: &str = "prefix-to-maximum-life";
        const FIRE: &str = "suffix-to-fire-resistance";
        let engine = Engine::shipped().expect("the shipped blueprints");
        let answers = |bases: &[&str], item_level, picks: &[(&str, u32)], craft: Option<u32>| {
            let sel = TradeSelection {
                class: Some("Rings".to_string()),
                bases: bases.iter().map(|b| b.to_string()).collect(),
                any_base: bases.is_empty(),
                item_level,
                picks: picks
                    .iter()
                    .map(|(id, floor)| TradePickChoice {
                        mod_id: id.to_string(),
                        floor: Some(*floor),
                    })
                    .collect(),
                search_for: TradeSearchFor::CraftStart,
                ..TradeSelection::default()
            };
            let craft = craft.map(|level| CraftTargets {
                class: "Rings".to_string(),
                base: Some("Sapphire Ring".to_string()),
                targets: picks.iter().map(|(id, f)| (id.to_string(), *f)).collect(),
                item_level: Some(level),
                imaginary: true,
                plan: CraftPlan {
                    targets: picks
                        .iter()
                        .map(|(id, f)| Target::new(*id, Some(*f)))
                        .collect(),
                    ..CraftPlan::default()
                },
            });
            let mut trade = Trade {
                sel,
                ..Trade::default()
            };
            assert!(trade.ask_starts(Some(&engine), craft.as_ref(), &[]));
            let starts = trade.starts.expect("an answer");
            starts
                .answers
                .into_iter()
                .map(|(_, a)| a)
                .collect::<Vec<_>>()
        };
        let weak = |picks: &str| {
            format!("Magic bases are left out: the helper does not make a magic base rare when its wanted prefix is below its two best tiers. Ask for T2 or better on {picks} to include them.")
        };
        const PHYS_NAME: &str = "Adds # to # Physical Damage to Attacks";
        let lower = "That is so at item level 82. At item level 60 a magic base can start this craft with your picks as they are, but the search asks only for a lowest item level, so it leaves those out too.";

        // The two levels answer differently: with and without a craft, for
        // one base, several, and any.
        let both = [(PHYS, 3), (FIRE, 3)];
        for bases in [&["Sapphire Ring"][..], &["Sapphire Ring", "Ruby Ring"], &[]] {
            for craft in [None, Some(60), Some(70), Some(74), Some(82)] {
                let got = answers(bases, None, &both, craft);
                assert_eq!(got.len(), bases.len().max(1));
                for answer in got {
                    assert_eq!(answer.rarity, StartRarity::Rare);
                    assert_eq!(answer.notes, [weak(PHYS_NAME), lower.to_string()]);
                }
            }
        }
        // The tier to ask for is the one that would do at every level the
        // search lists. At item level 70 alone T3 of the damage would.
        let low = [(PHYS, 4), (FIRE, 3)];
        let at_70 = answers(&["Sapphire Ring"], None, &low, Some(70));
        assert_eq!(at_70[0].rarity, StartRarity::Rare);
        assert_eq!(at_70[0].notes[0], weak(PHYS_NAME));
        // What the notes say, from the engine: T3 of the damage has a route
        // on a magic ring of item level 60 and none on one of 75.
        let targets = both.map(|(id, floor)| Target::new(id, Some(floor)));
        let picks = both.map(|(id, floor)| CarriedMod::new(id, Some(floor)));
        for (level, kinds) in [
            (60, StartKinds::Both),
            (74, StartKinds::Both),
            (75, StartKinds::Rare),
            (82, StartKinds::Rare),
        ] {
            let white = planned_item("Rings", "Sapphire Ring", level, Rarity::Normal, &[]);
            let routes = engine
                .start_kinds(&white.unwrap(), &targets, &[], Switches::default(), &picks)
                .unwrap();
            assert_eq!(routes.kinds, kinds, "item level {level}");
        }

        // The controls: no lower level is listed; life at T3 is weak at 60
        // too; and with the tier the note names, nothing is left out.
        let high = answers(&["Sapphire Ring"], Some(82), &both, None);
        assert_eq!(high[0].notes, [weak(PHYS_NAME)]);
        let life = answers(&["Sapphire Ring"], None, &[(LIFE, 3), (FIRE, 3)], None);
        assert_eq!(life[0].notes, [weak("+# to maximum Life")]);
        for craft in [None, Some(70)] {
            let better = answers(&["Sapphire Ring"], None, &[(PHYS, 2), (FIRE, 3)], craft);
            assert_eq!(better[0].rarity, StartRarity::NonUnique);
            assert!(better[0].notes.is_empty());
        }
    }

    /// Picks whose best two tiers differ each get their own tier in the
    /// note; picks with the same one are named together.
    #[test]
    fn a_weak_magic_note_names_each_tier_with_its_picks() {
        let data = class_data_by_name("Rings").expect("the rings");
        let weak = |mod_id: &str, top: [u32; 2]| WeakMagicPick {
            mod_id: mod_id.to_string(),
            tier: 5,
            top: top.to_vec(),
        };
        let life = weak("prefix-to-maximum-life", [1, 2]);
        let mana = weak("prefix-to-maximum-mana", [1, 2]);
        let damage = weak("prefix-adds-to-physical-damage-to-attacks", [2, 3]);
        let asks = |picks: &[WeakMagicPick]| {
            let note = weak_magic_note(data, picks);
            let (_, asks) = note.split_once("Ask for ").expect("what to ask for");
            asks.to_string()
        };
        assert_eq!(
            asks(&[life.clone(), damage.clone()]),
            "T2 or better on +# to maximum Life and T3 or better on Adds # to # Physical Damage to Attacks to include them."
        );
        assert_eq!(
            asks(&[life, damage, mana]),
            "T2 or better on +# to maximum Life and +# to maximum Mana and T3 or better on Adds # to # Physical Damage to Attacks to include them."
        );
    }

    #[test]
    fn a_refusal_reads_as_a_sentence() {
        assert_eq!(
            to_choose("choose an item class", "no item class").sentence(),
            "Choose an item class."
        );
    }
}
