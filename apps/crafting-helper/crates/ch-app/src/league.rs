//! The league the trade search opens in (`trade_league`, Settings, Trade)
//! and the list the Settings window offers for it.
//!
//! A league name is 1 to [`MAX_TRADE_LEAGUE_CHARS`] characters with no
//! control character; a patch is trimmed first ([`patch_league`]), a saved
//! value that breaks the rules is [`DEFAULT_TRADE_LEAGUE`]
//! ([`load_league`]). Any valid name is taken, not only one the list offers,
//! so a league saved from an older list is never refused.
//!
//! The list: [`SHIPPED_TRADE_LEAGUES`], then, for this run only (never
//! saved), every league a refresh read from GGG's public exchange data that
//! the list lacks ([`read_feed_leagues`]), then the saved league when the
//! list lacks it ([`offered`]). A refresh adds names and never removes one:
//! the exchange data names a league only when it had a market in the hour
//! asked for (in the hour captured on 2026-12-17, Hardcore had none), so a
//! league missing from one hour is not treated as ended. A saved league in
//! neither the shipped list nor this run's refreshed names is kept and
//! flagged ([`saved_league_ended`], [`ENDED_LEAGUE_NOTE`]): the file cannot
//! tell a league the player chose from an older version's default, so it
//! is never changed for them. The answer is refused whole, keeping the list
//! offered before, for a status other than 200, a body over
//! [`crate::prices::MAX_PRICE_BODY`], JSON that is not the exchange data's
//! (`{"markets": [{"league", ...}, ...]}`), more than [`MAX_TRADE_LEAGUES`]
//! leagues kept, or none kept once the others are skipped: a private league
//! (a name that ends in `(PL` and digits `)`), the two `Early Access` names
//! ([`LEFT_OUT_LEAGUES`]; what they are is not established), and a name that
//! is not a league name as it stands (untrimmed, empty, too long or with a
//! control character). Duplicates collapse; the answer's order is kept.
//! Nothing here names a league in a reason, so the log can carry it.

use serde_json::Value;

use crate::prices::{answer_leagues, status_reason, MAX_PRICE_BODY, NOT_THE_FEED};

/// The `trade_league` key of a patch and of the file.
pub const TRADE_LEAGUE_KEY: &str = "trade_league";
/// The league the search opens in until the player chooses another: the
/// first softcore non-permanent league the trade site listed on 2026-12-17.
pub const DEFAULT_TRADE_LEAGUE: &str = "Conquerors of Wraeclast";
/// The leagues the Settings window offers before any refresh: the trade
/// site's poe2 leagues on 2026-12-17, in its order.
pub const SHIPPED_TRADE_LEAGUES: [&str; 4] = [
    "Conquerors of Wraeclast",
    "HC Conquerors of Wraeclast",
    "Standard",
    "Hardcore",
];
/// Names the exchange data held on 2026-12-17 that the trade site's own
/// list of that day did not: left out of a refresh, since what they are is
/// not established.
pub const LEFT_OUT_LEAGUES: [&str; 2] = ["Early Access", "HC Early Access"];
/// What the Settings window's Trade note and the trade panel's league line
/// say of a saved league [`saved_league_ended`] flags. Names no league.
pub const ENDED_LEAGUE_NOTE: &str =
    "The saved league is not in the current list and may have ended.";
/// The longest league name, in characters.
pub const MAX_TRADE_LEAGUE_CHARS: usize = 64;
/// The most leagues a refresh may keep from one answer.
pub const MAX_TRADE_LEAGUES: usize = 50;

/// Why `name`, as it stands, is not a league name.
fn name_problem(name: &str) -> Option<String> {
    let chars = name.chars().count();
    if chars == 0 {
        return Some("the league name is empty".to_string());
    }
    if chars > MAX_TRADE_LEAGUE_CHARS {
        return Some(format!(
            "the league name is longer than {MAX_TRADE_LEAGUE_CHARS} characters"
        ));
    }
    if name.chars().any(char::is_control) {
        return Some("the league name holds a control character".to_string());
    }
    None
}

/// The league a patch gives, trimmed, or why it is refused.
pub fn patch_league(value: &Value) -> Result<String, String> {
    let name = value
        .as_str()
        .ok_or_else(|| format!("{TRADE_LEAGUE_KEY} is not text"))?
        .trim();
    match name_problem(name) {
        Some(why) => Err(why),
        None => Ok(name.to_string()),
    }
}

/// The league a saved file holds: [`DEFAULT_TRADE_LEAGUE`] unless it is a
/// league name once trimmed.
pub fn load_league(saved: Option<&Value>) -> String {
    saved
        .and_then(|v| patch_league(v).ok())
        .unwrap_or_else(|| DEFAULT_TRADE_LEAGUE.to_string())
}

/// What the Settings window offers: the shipped list, then `refreshed`
/// (this run's names the shipped list lacks), then the saved league when
/// neither holds it.
pub fn offered(refreshed: Option<&[String]>, saved: &str) -> Vec<String> {
    let mut list: Vec<String> = SHIPPED_TRADE_LEAGUES
        .iter()
        .map(|s| s.to_string())
        .collect();
    for name in refreshed.unwrap_or_default() {
        if !list.contains(name) {
            list.push(name.clone());
        }
    }
    if !list.iter().any(|l| l == saved) {
        list.push(saved.to_string());
    }
    list
}

/// Whether `saved` is in neither the shipped list nor this run's refreshed
/// names, so it may have ended. It may also be a private league or one
/// newer than the list, which is why it is only flagged, never replaced.
pub fn saved_league_ended(refreshed: Option<&[String]>, saved: &str) -> bool {
    !SHIPPED_TRADE_LEAGUES.contains(&saved)
        && !refreshed.is_some_and(|list| list.iter().any(|l| l == saved))
}

/// A refresh's names: the leagues kept, in the answer's order, and how many
/// names were skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refreshed {
    pub leagues: Vec<String>,
    pub skipped: usize,
}

/// A private league's name: it ends in ` (PL` and digits `)`.
pub fn is_private_league(name: &str) -> bool {
    name.strip_suffix(')')
        .and_then(|n| n.rsplit_once("(PL"))
        .is_some_and(|(_, digits)| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// Reads the league names of one answer of the exchange data (see the
/// module doc), or says why it is refused, naming no league.
pub fn read_feed_leagues(status: u16, body: &[u8]) -> Result<Refreshed, String> {
    if status != 200 {
        return Err(status_reason(status));
    }
    if body.len() > MAX_PRICE_BODY {
        return Err(format!(
            "the answer is larger than {} MiB",
            MAX_PRICE_BODY / (1024 * 1024)
        ));
    }
    let value: Value = serde_json::from_slice(body).map_err(|_| NOT_THE_FEED.to_string())?;
    let names = answer_leagues(&value)?;
    let mut leagues: Vec<String> = Vec::new();
    for name in &names {
        let kept = !is_private_league(name)
            && !LEFT_OUT_LEAGUES.contains(name)
            && name.trim() == *name
            && name_problem(name).is_none();
        if kept {
            leagues.push(name.to_string());
        }
    }
    if leagues.len() > MAX_TRADE_LEAGUES {
        return Err(format!(
            "the answer names more than {MAX_TRADE_LEAGUES} leagues"
        ));
    }
    if leagues.is_empty() {
        return Err("the answer names no public league".to_string());
    }
    Ok(Refreshed {
        skipped: names.len() - leagues.len(),
        leagues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_patch_is_trimmed_and_checked() {
        assert_eq!(patch_league(&json!("  Standard ")).unwrap(), "Standard");
        assert_eq!(
            patch_league(&json!("x".repeat(64))).unwrap(),
            "x".repeat(64)
        );
        for bad in [
            json!(""),
            json!("   "),
            json!("x".repeat(65)),
            json!("a\u{7}b"),
            json!("a\nb"),
            json!(3),
            json!(null),
        ] {
            assert!(patch_league(&bad).is_err(), "{bad}");
        }
        assert_eq!(load_league(Some(&json!(""))), DEFAULT_TRADE_LEAGUE);
        assert_eq!(load_league(None), DEFAULT_TRADE_LEAGUE);
        assert_eq!(load_league(Some(&json!(" Hardcore "))), "Hardcore");
    }

    #[test]
    fn the_saved_league_is_always_offered() {
        let shipped = offered(None, "Standard");
        assert_eq!(shipped, SHIPPED_TRADE_LEAGUES);
        let old = offered(None, "Old League");
        assert_eq!(old.len(), SHIPPED_TRADE_LEAGUES.len() + 1);
        assert_eq!(old.last().unwrap(), "Old League");
        // Refreshed names are added after the shipped ones, never replace
        // them.
        let refreshed = vec!["A".to_string(), "Standard".to_string(), "B".to_string()];
        let mut want: Vec<String> = SHIPPED_TRADE_LEAGUES.iter().map(|s| s.to_string()).collect();
        want.extend(["A".to_string(), "B".to_string()]);
        assert_eq!(offered(Some(&refreshed), "B"), want);
        want.push("C".to_string());
        assert_eq!(offered(Some(&refreshed), "C"), want);
    }

    #[test]
    fn a_league_in_neither_list_may_have_ended() {
        let refreshed = vec!["A".to_string(), "Standard".to_string()];
        assert!(saved_league_ended(None, "Forbidden Rites"));
        assert!(saved_league_ended(Some(&refreshed), "Forbidden Rites"));
        // A refresh can clear the flag, and either list is enough.
        assert!(saved_league_ended(None, "A"));
        assert!(!saved_league_ended(Some(&refreshed), "A"));
        assert!(!saved_league_ended(Some(&refreshed), DEFAULT_TRADE_LEAGUE));
        for shipped in SHIPPED_TRADE_LEAGUES {
            assert!(!saved_league_ended(None, shipped), "{shipped}");
        }
    }

    #[test]
    fn a_private_league_is_named_by_its_suffix() {
        for private in ["Conquerors of Wraeclast (PL12345)", "x (PL1)", "(PL7)"] {
            assert!(is_private_league(private), "{private}");
        }
        for public in [
            "Conquerors of Wraeclast",
            "x (PL)",
            "x (PL12a)",
            "x (pl12)",
            "x (PL12) ",
            "PL12",
        ] {
            assert!(!is_private_league(public), "{public}");
        }
    }
}
