//! Which `Client.txt` the overlay follows: the `--log` option, else the
//! `log_path` setting, else discovery. The option and the setting are taken
//! as given even when the file is not there yet (the tailer waits for it);
//! discovery only names a file that exists.
//!
//! Discovery's candidates ([`candidates_with`]) are, in order: the
//! standalone client's log; then, for each Steam install folder the
//! registry names (`HKCU` `SteamPath` and `HKLM` `InstallPath`, compared
//! after normalising slashes and case, each folder once), the log under that
//! folder and under every library its library list
//! (`steamapps\libraryfolders.vdf`) names, each library once; then the fixed
//! Steam path discovery tried before, so nothing it found is lost. Among the
//! candidates that are files, [`discover`] follows the one whose last line
//! carries the newest timestamp, reading only the end of each, read-only; a
//! tie, or a log with no readable timestamp, falls back to the candidate
//! order, where a log with a timestamp beats one without. It reports what it
//! chose, what else it found and why, and every refusal on the way (no
//! registry value, a registry value that could not be read, with its code,
//! a list missing, unreadable or malformed, a library without the game, a
//! log that exists but could not be read, with its error) says why.
//!
//! What is measured and what is not (`docs/quest-tracker/quest-tracker-research.md`
//! § "Steam installs: where the log is"): both registry values, the list's
//! place and its single-library shape, and the doubled backslashes in its
//! `path` values were measured on the owner's machine on 2026-12-14, where
//! Steam has no copy of the game; the text format is a static reading of
//! Valve's own `KeyValues.h`. The rest of the Steam layout (a second
//! library's block, the game's folder name under `steamapps\common`, and
//! that the Steam build writes `logs\Client.txt` there) is
//! reported, not measured on a Steam install.
//! Every such link fails safe: no value, no
//! list or a malformed one, or a library without the game gives no
//! candidate and a reason, never a panic.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use qt_logline::Timestamp;

/// The standalone client's log (measured, `docs/RUNTIME_DATA_MODELS.md`).
pub const STANDALONE_LOG: &str =
    r"C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt";

/// The Steam client's log in Steam's default folder: the one Steam path
/// discovery tried before it read the library list, kept as the last
/// candidate. Reported, not measured on a Steam install.
pub const STEAM_LOG: &str =
    r"C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\Client.txt";

/// The game's log under a Steam library folder. Reported, not measured on a
/// Steam install: the folder name comes from a player's report, and that the
/// Steam build writes its log there is not established.
pub const STEAM_GAME_LOG: &str = r"steamapps\common\Path of Exile 2\logs\Client.txt";

/// Steam's list of libraries under its install folder (measured on the
/// owner's machine, 2026-12-14; a byte-identical copy under `config\` is
/// not read).
pub const LIBRARY_LIST: &str = r"steamapps\libraryfolders.vdf";

/// The registry value naming Steam's folder for the user (measured: lower
/// case, forward slashes).
pub const STEAM_PATH_VALUE: &str = r"HKCU\Software\Valve\Steam\SteamPath";

/// The registry value naming Steam's folder for the machine (measured:
/// backslashes, the folder's own capitals).
pub const INSTALL_PATH_VALUE: &str = r"HKLM\SOFTWARE\WOW6432Node\Valve\Steam\InstallPath";

/// The most bytes read from the end of a candidate for its newest timestamp.
pub const TAIL_BYTES: u64 = 64 * 1024;

/// Library lists nested deeper than this are refused as malformed.
const MAX_DEPTH: usize = 32;

/// The Win32 code `RegGetValueW` returns for a value or key that is not
/// there (Microsoft's documentation; not measured here).
pub const ERROR_FILE_NOT_FOUND: u32 = 2;

/// One registry value that names Steam's install folder, and what reading
/// it gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryValue {
    /// Which value: [`STEAM_PATH_VALUE`] or [`INSTALL_PATH_VALUE`].
    pub name: &'static str,
    pub read: RegistryRead,
}

/// What reading one registry value gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryRead {
    /// The value is set: its string.
    Set(String),
    /// The value, or its key, is not there.
    NotSet,
    /// The read failed with this Win32 code (access denied, a value that is
    /// not a plain string, ...).
    Failed(u32),
}

/// What a registry read's return `code` means: success is the value read,
/// [`ERROR_FILE_NOT_FOUND`] is not set, and every other code is a failure
/// with that code. Pure, on every platform, so a test reaches it.
pub fn registry_outcome(code: u32, value: String) -> RegistryRead {
    match code {
        0 => RegistryRead::Set(value),
        ERROR_FILE_NOT_FOUND => RegistryRead::NotSet,
        other => RegistryRead::Failed(other),
    }
}

/// The install locations discovery tries, and what reading Steam's files
/// found on the way (one sentence each, for the diagnostic log).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Candidates {
    pub paths: Vec<PathBuf>,
    pub steam: Vec<String>,
}

impl FromIterator<PathBuf> for Candidates {
    fn from_iter<I: IntoIterator<Item = PathBuf>>(iter: I) -> Candidates {
        Candidates {
            paths: iter.into_iter().collect(),
            steam: Vec::new(),
        }
    }
}

/// Where the followed log came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogSource {
    Option,
    Setting,
    Discovered,
}

impl LogSource {
    pub fn as_str(self) -> &'static str {
        match self {
            LogSource::Option => "--log",
            LogSource::Setting => "the log path setting",
            LogSource::Discovered => "discovery",
        }
    }
}

/// A candidate that is a file, with the timestamp of its newest whole line
/// (`None` when none could be read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    pub last: Option<Timestamp>,
    /// Why the log could not be opened or read, when it could not; it is
    /// then ordered as a log with no timestamp.
    pub error: Option<String>,
}

/// Why [`discover`] chose what it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// No candidate is a file.
    NoneFound,
    /// One candidate is a file.
    OnlyOne,
    /// Its last line is newer than every other found log's.
    Newest,
    /// Two or more found logs share the newest last line: the first of them
    /// in candidate order.
    Tie,
    /// No found log has a readable timestamp: the first in candidate order.
    NoTimestamp,
}

/// What discovery found and chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    pub chosen: Option<PathBuf>,
    /// Every candidate that is a file, in candidate order.
    pub found: Vec<Found>,
    /// Every candidate that is not (a library without the game, or no
    /// install there).
    pub missing: Vec<PathBuf>,
    pub why: Why,
}

/// The log to follow and, when discovery chose it, what it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub log: Option<(PathBuf, LogSource)>,
    /// `None` when the option or the setting named the log.
    pub discovery: Option<Discovery>,
}

/// Why a library list could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VdfError(pub String);

impl std::fmt::Display for VdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for VdfError {}

/// The option, else the setting (blank counts as unset).
fn explicit(option: Option<&Path>, setting: Option<&str>) -> Option<(PathBuf, LogSource)> {
    if let Some(p) = option.filter(|p| !p.as_os_str().is_empty()) {
        return Some((p.to_path_buf(), LogSource::Option));
    }
    setting
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| (PathBuf::from(s), LogSource::Setting))
}

/// The option, else the setting, else [`discover`] over the real file
/// system, with its report. Discovery opens files, so it runs only when
/// neither the option nor the setting names the log.
pub fn choose_on_disk(option: Option<&Path>, setting: Option<&str>, candidates: &[PathBuf]) -> Choice {
    if let Some(log) = explicit(option, setting) {
        return Choice {
            log: Some(log),
            discovery: None,
        };
    }
    let d = discover(candidates);
    Choice {
        log: d.chosen.clone().map(|p| (p, LogSource::Discovered)),
        discovery: Some(d),
    }
}

/// [`choose_on_disk`] without its report.
pub fn log_path_on_disk(
    option: Option<&Path>,
    setting: Option<&str>,
    candidates: &[PathBuf],
) -> Option<(PathBuf, LogSource)> {
    choose_on_disk(option, setting, candidates).log
}

/// Of `candidates` that are files, the one whose newest whole line carries
/// the newest timestamp ([`last_timestamp`]); a tie, or no readable
/// timestamp, keeps the candidate order, a log with a timestamp before one
/// without.
pub fn discover(candidates: &[PathBuf]) -> Discovery {
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for c in candidates {
        if c.is_file() {
            let (last, error) = match last_timestamp(c) {
                Ok(last) => (last, None),
                Err(e) => (None, Some(e.to_string())),
            };
            found.push(Found {
                path: c.clone(),
                last,
                error,
            });
        } else {
            missing.push(c.clone());
        }
    }
    let newest = found.iter().filter_map(|f| f.last).max();
    let (chosen, why) = match (found.len(), newest) {
        (0, _) => (None, Why::NoneFound),
        (1, _) => (Some(found[0].path.clone()), Why::OnlyOne),
        (_, None) => (Some(found[0].path.clone()), Why::NoTimestamp),
        (_, Some(t)) => {
            let first = found.iter().find(|f| f.last == Some(t)).expect("the max is one of them");
            let ties = found.iter().filter(|f| f.last == Some(t)).count();
            (
                Some(first.path.clone()),
                if ties > 1 { Why::Tie } else { Why::Newest },
            )
        }
    };
    Discovery {
        chosen,
        found,
        missing,
        why,
    }
}

/// The timestamp of the newest whole line in the last [`TAIL_BYTES`] of the
/// log at `path` that starts with one (continuation lines carry none), read
/// read-only and shared as the tailer opens the log; `None` when there is
/// none. An unfinished last line is left out.
pub fn last_timestamp(path: &Path) -> io::Result<Option<Timestamp>> {
    let mut file = qt_tailer::open_read_only(path)?;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(TAIL_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(len - start).read_to_end(&mut bytes)?;
    let Some(end) = bytes.iter().rposition(|&b| b == b'\n') else {
        return Ok(None);
    };
    let mut lines: Vec<&[u8]> = bytes[..end].split(|&b| b == b'\n').collect();
    if start > 0 && !lines.is_empty() {
        // The first line may be cut by the window's start.
        lines.remove(0);
    }
    Ok(lines.iter().rev().find_map(|raw| {
        let text = String::from_utf8_lossy(raw);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        text.get(..19).and_then(Timestamp::parse)
    }))
}

/// A folder as discovery compares it: backslashes, no trailing separator,
/// lower case.
fn folder_key(path: &str) -> String {
    path.trim()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// The Steam install folders the registry values name, each once, in the
/// order given; values not set, failed or blank are skipped.
pub fn steam_roots(values: &[RegistryValue]) -> Vec<PathBuf> {
    let mut keys: Vec<String> = Vec::new();
    let mut roots = Vec::new();
    for v in values {
        let RegistryRead::Set(value) = &v.read else {
            continue;
        };
        let key = folder_key(value);
        if key.is_empty() || keys.contains(&key) {
            continue;
        }
        keys.push(key);
        roots.push(PathBuf::from(value.trim().replace('/', "\\")));
    }
    roots
}

/// One token of a KeyValues text file.
#[derive(Debug, PartialEq)]
enum Token {
    Open,
    Close,
    Text(String),
}

/// Splits a KeyValues text into tokens (Valve's `KeyValues.h`, "About
/// KeyValues Text File Format"): the braces and the double quote are the
/// only control characters; a token is quoted or bare, a bare one ending at
/// white space, a brace or a quote; white space is space, CR, LF and tab; a
/// quoted token may hold `\n`, `\t`, `\\` and `\"`.
fn tokens(text: &str) -> Result<Vec<Token>, VdfError> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\r' | '\n' | '\t' | '\u{feff}' => {}
            '{' => out.push(Token::Open),
            '}' => out.push(Token::Close),
            '"' => {
                let mut s = String::new();
                loop {
                    match chars.next() {
                        None => return Err(VdfError("a quoted token is not closed".to_string())),
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('\\') => s.push('\\'),
                            Some('"') => s.push('"'),
                            Some(other) => {
                                s.push('\\');
                                s.push(other);
                            }
                            None => {
                                return Err(VdfError("a quoted token is not closed".to_string()))
                            }
                        },
                        Some(other) => s.push(other),
                    }
                }
                out.push(Token::Text(s));
            }
            first => {
                let mut s = String::from(first);
                while let Some(&n) = chars.peek() {
                    if matches!(n, ' ' | '\r' | '\n' | '\t' | '{' | '}' | '"') {
                        break;
                    }
                    s.push(n);
                    chars.next();
                }
                out.push(Token::Text(s));
            }
        }
    }
    Ok(out)
}

/// A KeyValues value: a string, or a list of sub-keys.
#[derive(Debug)]
enum Node {
    Text(String),
    Block(Vec<(String, Node)>),
}

/// The keys and values from `at` up to the brace closing this block (or the
/// end of the text at depth 0).
fn block(toks: &[Token], at: &mut usize, depth: usize) -> Result<Vec<(String, Node)>, VdfError> {
    if depth > MAX_DEPTH {
        return Err(VdfError(format!("blocks nested deeper than {MAX_DEPTH}")));
    }
    let mut out = Vec::new();
    loop {
        let Some(t) = toks.get(*at) else {
            return if depth == 0 {
                Ok(out)
            } else {
                Err(VdfError("a block is not closed".to_string()))
            };
        };
        *at += 1;
        let key = match t {
            Token::Close if depth > 0 => return Ok(out),
            Token::Close => return Err(VdfError("a closing brace with no block open".to_string())),
            Token::Open => return Err(VdfError("a block where a key was expected".to_string())),
            Token::Text(k) => k.clone(),
        };
        let value = match toks.get(*at) {
            Some(Token::Text(v)) => {
                *at += 1;
                Node::Text(v.clone())
            }
            Some(Token::Open) => {
                *at += 1;
                Node::Block(block(toks, at, depth + 1)?)
            }
            Some(Token::Close) | None => {
                return Err(VdfError(format!("the key {key:?} has no value")))
            }
        };
        out.push((key, value));
    }
}

/// The library folders a `libraryfolders.vdf` text names: the `path` of
/// every block directly under the root key `libraryfolders` that has one
/// (keys compared without regard to case, as Valve's are). The block keys
/// themselves are not relied on. A text that does not parse, or has no
/// `libraryfolders` block, is an error.
pub fn library_folders(text: &str) -> Result<Vec<PathBuf>, VdfError> {
    let toks = tokens(text)?;
    let mut at = 0;
    let root = block(&toks, &mut at, 0)?;
    let libraries = root
        .iter()
        .find_map(|(k, v)| match v {
            Node::Block(b) if k.eq_ignore_ascii_case("libraryfolders") => Some(b),
            _ => None,
        })
        .ok_or_else(|| VdfError("no \"libraryfolders\" block".to_string()))?;
    Ok(libraries
        .iter()
        .filter_map(|(_, v)| match v {
            Node::Block(b) => b.iter().find_map(|(k, v)| match v {
                Node::Text(p) if k.eq_ignore_ascii_case("path") && !p.trim().is_empty() => {
                    Some(PathBuf::from(p.trim()))
                }
                _ => None,
            }),
            Node::Text(_) => None,
        })
        .collect())
}

/// The candidates for the Steam folders `values` name: the standalone log,
/// then [`steam_candidates`], then [`STEAM_LOG`] unless already among them.
pub fn candidates_with(values: &[RegistryValue]) -> Candidates {
    let mut c = steam_candidates(values);
    c.paths.insert(0, PathBuf::from(STANDALONE_LOG));
    let fixed_key = folder_key(STEAM_LOG);
    if !c
        .paths
        .iter()
        .any(|p| folder_key(&p.to_string_lossy()) == fixed_key)
    {
        c.paths.push(PathBuf::from(STEAM_LOG));
    }
    c
}

/// The Steam candidates alone: each Steam folder's own log, then its
/// libraries' (read from its library list), each library once. What each
/// list read found, or why it failed, is in [`Candidates::steam`], as is
/// each registry value whose read failed, with its code. Reads only the
/// library lists, read-only.
pub fn steam_candidates(values: &[RegistryValue]) -> Candidates {
    let mut paths = Vec::new();
    let mut steam = Vec::new();
    let mut failed = false;
    for v in values {
        if let RegistryRead::Failed(code) = v.read {
            failed = true;
            steam.push(format!(
                "Steam: the registry value {} could not be read (Win32 error {code})",
                v.name
            ));
        }
    }
    let roots = steam_roots(values);
    if roots.is_empty() {
        // Only both values not set says Steam is not installed. A blank value
        // or a failed read leaves that open, so the note then claims only that
        // the registry gave no folder, and names every value that was read:
        // blank ones as empty, missing ones as not set. A failed value has its
        // own note above.
        let blank = values
            .iter()
            .any(|v| matches!(v.read, RegistryRead::Set(_)));
        if !blank && !failed {
            steam.push(format!(
                "Steam: not installed by the registry (neither {STEAM_PATH_VALUE} nor {INSTALL_PATH_VALUE} is set)"
            ));
        } else {
            let said: Vec<String> = values
                .iter()
                .filter_map(|v| match v.read {
                    RegistryRead::Set(_) => Some(format!("{} is set but empty", v.name)),
                    RegistryRead::NotSet => Some(format!("{} is not set", v.name)),
                    RegistryRead::Failed(_) => None,
                })
                .collect();
            if !said.is_empty() {
                steam.push(format!(
                    "Steam: no folder from the registry ({})",
                    said.join(", ")
                ));
            }
        }
    }
    let mut libraries: Vec<String> = Vec::new();
    for root in roots {
        let list = root.join(LIBRARY_LIST);
        let mut folders = vec![root.clone()];
        match fs::read(&list) {
            Ok(bytes) => match library_folders(&String::from_utf8_lossy(&bytes)) {
                Ok(found) => {
                    steam.push(format!(
                        "Steam at {}: library list read, {} libraries",
                        root.display(),
                        found.len()
                    ));
                    folders.extend(found);
                }
                Err(e) => steam.push(format!(
                    "Steam at {}: library list {} is malformed ({e}); only the Steam folder is tried",
                    root.display(),
                    list.display()
                )),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => steam.push(format!(
                "Steam at {}: no library list at {}; only the Steam folder is tried",
                root.display(),
                list.display()
            )),
            Err(e) => steam.push(format!(
                "Steam at {}: library list {} unreadable ({e}); only the Steam folder is tried",
                root.display(),
                list.display()
            )),
        }
        for folder in folders {
            let key = folder_key(&folder.to_string_lossy());
            if !libraries.contains(&key) {
                libraries.push(key);
                paths.push(folder.join(STEAM_GAME_LOG));
            }
        }
    }
    Candidates { paths, steam }
}

/// The install locations discovery tries on this machine: [`candidates_with`]
/// over the registry's values ([`registry_values`]).
pub fn default_candidates() -> Candidates {
    candidates_with(&registry_values())
}

/// The registry values that name Steam's install folder, in order
/// ([`STEAM_PATH_VALUE`], then [`INSTALL_PATH_VALUE`]), each with what
/// reading it gave ([`registry_outcome`]): a value not there is not set, and
/// one that could not be read (access denied, not a plain string) keeps its
/// code. Read-only; nothing is written.
#[cfg(windows)]
pub fn registry_values() -> Vec<RegistryValue> {
    use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn read(root: HKEY, key: &str, value: &str) -> RegistryRead {
        let (key, value) = (wide(key), wide(value));
        let mut buf: Vec<u16> = vec![0; 512];
        for _ in 0..2 {
            let mut bytes = (buf.len() * 2) as u32;
            // SAFETY: `key` and `value` are NUL-terminated UTF-16 strings
            // that outlive the call; `buf` is writable for `bytes` bytes,
            // and the call writes at most that many, reporting the size it
            // needs instead when it is short (`ERROR_MORE_DATA`).
            let rc = unsafe {
                RegGetValueW(
                    root,
                    key.as_ptr(),
                    value.as_ptr(),
                    RRF_RT_REG_SZ,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr().cast(),
                    &mut bytes,
                )
            };
            match rc {
                ERROR_SUCCESS => {
                    let n = (bytes as usize / 2).min(buf.len());
                    let s = String::from_utf16_lossy(&buf[..n]);
                    return registry_outcome(rc, s.trim_end_matches('\0').to_string());
                }
                ERROR_MORE_DATA => buf = vec![0; bytes as usize / 2 + 1],
                _ => return registry_outcome(rc, String::new()),
            }
        }
        // Still short after growing to the size it asked for: a failure, with
        // the code of the last answer.
        RegistryRead::Failed(ERROR_MORE_DATA)
    }

    vec![
        RegistryValue {
            name: STEAM_PATH_VALUE,
            read: read(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        },
        RegistryValue {
            name: INSTALL_PATH_VALUE,
            read: read(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        },
    ]
}

/// No registry off Windows: no Steam folder.
#[cfg(not(windows))]
pub fn registry_values() -> Vec<RegistryValue> {
    Vec::new()
}
