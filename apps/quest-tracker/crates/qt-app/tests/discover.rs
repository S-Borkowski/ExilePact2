//! Which `Client.txt` the overlay follows: the `--log` option, then the log
//! path setting, then discovery over the standalone folder and every Steam
//! library. Every folder and log is built in a temporary folder, and the
//! registry is replaced: no test reads the real registry or a real install
//! folder. Every path and value is made up.
//!
//! Baseline: the option, then the setting, then discovery; with no Steam,
//! the standalone log. Target: a log in a second Steam library is found, the
//! most recently written log is followed, a tie keeps the candidate order,
//! and the choice says what it found and why, including a registry value or
//! a log it could not read.

use std::fs;
use std::path::{Path, PathBuf};

use qt_app::discover::{self, Candidates, Discovery, Found, LogSource, RegistryRead, RegistryValue, Why};

/// A log line written at `time` (`HH:MM:SS`) on 2026/03/15.
fn log_line(time: &str) -> String {
    format!("2026/03/15 {time} 8005000 5b1c0001 [INFO Client 7120] Connecting to instance server\n")
}

/// Writes a log at `rel` under `root` with one line per time, oldest first.
fn write_log(root: &Path, rel: &str, times: &[&str]) -> PathBuf {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("a parent")).expect("log folder");
    fs::write(&path, times.iter().map(|t| log_line(t)).collect::<String>()).expect("log written");
    path
}

#[test]
fn discovery_order_option_then_setting_then_discovered_baseline() {
    // Two discovered logs, the second written to most recently.
    let dir = tempfile::tempdir().expect("temp dir");
    let a = write_log(dir.path(), "A/Client.txt", &["19:00:00"]);
    let b = write_log(dir.path(), "B/Client.txt", &["18:00:00", "20:00:00"]);
    let candidates = vec![a.clone(), b.clone()];
    let opt = dir.path().join("opt.txt");
    let set = dir.path().join("set.txt");
    let set_text = set.display().to_string();

    // The option wins over the setting and an existing candidate, even when
    // its file is missing; discovery does not run.
    let c = discover::choose_on_disk(Some(opt.as_path()), Some(&set_text), &candidates);
    assert_eq!(c.log, Some((opt.clone(), LogSource::Option)));
    assert!(c.discovery.is_none());
    // Then the setting, also when its file is missing.
    let c = discover::choose_on_disk(None, Some(&set_text), &candidates);
    assert_eq!(c.log, Some((set.clone(), LogSource::Setting)));
    assert!(c.discovery.is_none());
    // A blank setting counts as unset: discovery chooses, and the newest
    // log wins, not the first candidate.
    let c = discover::choose_on_disk(None, Some("  "), &candidates);
    assert_eq!(c.log, Some((b.clone(), LogSource::Discovered)));
    assert_eq!(c.discovery.map(|d| d.why), Some(Why::Newest));
    // With neither, the same.
    let c = discover::choose_on_disk(None, None, &candidates);
    assert_eq!(c.log, Some((b, LogSource::Discovered)));
    // No candidate is a file: no log.
    let gone = vec![dir.path().join("C/Client.txt"), dir.path().join("D/Client.txt")];
    let c = discover::choose_on_disk(None, None, &gone);
    assert_eq!(c.log, None);
    assert_eq!(c.discovery.map(|d| d.why), Some(Why::NoneFound));
    // The built-in candidates with no Steam in the registry (the registry
    // replaced by no values): the standalone client first, then the fixed
    // Steam path.
    let defaults = discover::candidates_with(&[]).paths;
    assert_eq!(defaults[0], PathBuf::from(discover::STANDALONE_LOG));
    assert_eq!(defaults[1], PathBuf::from(discover::STEAM_LOG));
    assert_eq!(defaults.len(), 2);
    assert!(discover::STANDALONE_LOG.ends_with(r"Path of Exile 2\logs\Client.txt"));
}

#[test]
fn discovery_without_steam_finds_standalone_baseline() {
    let dir = tempfile::tempdir().expect("temp dir");
    let standalone = write_log(dir.path(), "Standalone/logs/Client.txt", &["19:00:00"]);
    let steam = dir.path().join("Steam/steamapps/common/Path of Exile 2/logs/Client.txt");
    assert_eq!(
        discover::log_path_on_disk(None, None, &[standalone.clone(), steam]),
        Some((standalone, LogSource::Discovered))
    );
}

#[test]
fn discovery_follows_the_most_recently_written_log_target() {
    let dir = tempfile::tempdir().expect("temp dir");
    let standalone = write_log(dir.path(), "Standalone/logs/Client.txt", &["18:00:00", "19:00:00"]);
    let steam = write_log(dir.path(), "Library/logs/Client.txt", &["18:30:00", "20:00:00"]);
    assert_eq!(
        discover::log_path_on_disk(None, None, &[standalone, steam.clone()]),
        Some((steam, LogSource::Discovered))
    );
}

#[test]
fn discovery_tie_keeps_candidate_order() {
    let dir = tempfile::tempdir().expect("temp dir");
    let standalone = write_log(dir.path(), "Standalone/logs/Client.txt", &["19:00:00"]);
    let steam = write_log(dir.path(), "Library/logs/Client.txt", &["18:00:00", "19:00:00"]);
    assert_eq!(
        discover::log_path_on_disk(None, None, &[standalone.clone(), steam]),
        Some((standalone, LogSource::Discovered))
    );
}

// -- Steam's folders and library list -----------------------------------------

/// A fixture of `fixtures/steam/`, as checked out.
fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/steam").join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `path` as a quoted library list value writes it: backslashes doubled.
fn escaped(path: &Path) -> String {
    path.display().to_string().replace('\\', r"\\")
}

/// A Steam folder at `steam` whose library list is the fixture `name`, its
/// placeholder folders replaced by `steam` and `library`.
fn steam_folder(steam: &Path, library: &Path, name: &str) {
    let text = fixture(name)
        .replace(r"X:\\Fixture\\Steam", &escaped(steam))
        .replace(r"Y:\\Fixture\\SteamLibrary", &escaped(library));
    let list = steam.join(discover::LIBRARY_LIST);
    fs::create_dir_all(list.parent().expect("a parent")).expect("steamapps folder");
    fs::write(list, text).expect("library list written");
}

/// The registry's `SteamPath` value, replaced.
fn steam_path(value: &str) -> RegistryValue {
    RegistryValue {
        name: discover::STEAM_PATH_VALUE,
        read: RegistryRead::Set(value.to_string()),
    }
}

/// The registry's `InstallPath` value, replaced.
fn install_path(value: &str) -> RegistryValue {
    RegistryValue {
        name: discover::INSTALL_PATH_VALUE,
        read: RegistryRead::Set(value.to_string()),
    }
}

#[test]
fn discovery_finds_log_in_second_steam_library_target() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (steam, library) = (dir.path().join("Steam"), dir.path().join("SteamLibrary"));
    steam_folder(&steam, &library, "libraryfolders_multi.vdf");
    let log = write_log(&library, discover::STEAM_GAME_LOG, &["19:00:00"]);

    let c = discover::steam_candidates(&[steam_path(&steam.display().to_string())]);
    assert_eq!(
        c.paths,
        vec![steam.join(discover::STEAM_GAME_LOG), library.join(discover::STEAM_GAME_LOG)]
    );
    assert_eq!(
        discover::log_path_on_disk(None, None, &c.paths),
        Some((log, LogSource::Discovered))
    );
    // The built-in candidates keep the standalone log first and the fixed
    // Steam path last.
    let all = discover::candidates_with(&[steam_path(&steam.display().to_string())]).paths;
    assert_eq!(all.first(), Some(&PathBuf::from(discover::STANDALONE_LOG)));
    assert_eq!(all.last(), Some(&PathBuf::from(discover::STEAM_LOG)));
    assert_eq!(all.len(), 4);
}

#[test]
fn discovery_says_what_it_chose_and_why() {
    let dir = tempfile::tempdir().expect("temp dir");
    let (steam, library) = (dir.path().join("Steam"), dir.path().join("SteamLibrary"));
    steam_folder(&steam, &library, "libraryfolders_multi.vdf");
    let standalone = write_log(dir.path(), "Standalone/logs/Client.txt", &["19:00:00"]);
    let steam_log = write_log(&library, discover::STEAM_GAME_LOG, &["18:00:00", "20:00:00"]);
    let mut c = discover::steam_candidates(&[steam_path(&steam.display().to_string())]);
    c.paths.insert(0, standalone.clone());

    let d = discover::discover(&c.paths);
    assert_eq!((d.chosen.as_ref(), d.why), (Some(&steam_log), Why::Newest));
    assert_eq!(d.found.len(), 2);
    // The Steam folder itself has no copy of the game.
    assert_eq!(d.missing, vec![steam.join(discover::STEAM_GAME_LOG)]);

    let line = qt_app::diag::discovery(&c, &d);
    assert!(line.starts_with(&format!("log: discovery chose {}", steam_log.display())), "{line}");
    for part in [
        "its last line is the newest, 2026/03/15 20:00:00".to_string(),
        format!("also found {} (last line 2026/03/15 19:00:00)", standalone.display()),
        format!("no log at {}", steam.join(discover::STEAM_GAME_LOG).display()),
        "library list read, 2 libraries".to_string(),
    ] {
        assert!(line.contains(&part), "{part:?} not in {line}");
    }
    // A tie says so; so does a choice with no timestamp to compare.
    let same = write_log(dir.path(), "Other/logs/Client.txt", &["20:00:00"]);
    let d = discover::discover(&[same.clone(), steam_log.clone()]);
    assert_eq!((d.chosen, d.why), (Some(same), Why::Tie));
    assert!(qt_app::diag::discovery(&Candidates::default(), &discover::discover(&[steam_log.clone()]))
        .contains("the only log found"));
    let blank = dir.path().join("Blank/Client.txt");
    fs::create_dir_all(blank.parent().unwrap()).unwrap();
    fs::write(&blank, "no timestamp here\n").unwrap();
    let blank2 = dir.path().join("Blank/Client2.txt");
    fs::write(&blank2, "").unwrap();
    let d = discover::discover(&[blank.clone(), blank2]);
    assert_eq!((d.chosen, d.why), (Some(blank.clone()), Why::NoTimestamp));
    // A log with a timestamp beats one without, whatever the order.
    let d = discover::discover(&[blank, standalone.clone()]);
    assert_eq!((d.chosen, d.why), (Some(standalone), Why::Newest));
    // Nothing found: the line says so, and why each Steam step gave nothing.
    let none = discover::steam_candidates(&[]);
    let line = qt_app::diag::discovery(&none, &discover::discover(&none.paths));
    assert!(line.starts_with("log: discovery found no log"), "{line}");
    assert!(line.contains("Steam: not installed by the registry"), "{line}");
}

#[test]
fn steam_roots_from_both_registry_forms_are_one() {
    // The two values name one folder in two forms (measured: the user's in
    // lower case with forward slashes, the machine's with backslashes).
    let roots = discover::steam_roots(&[
        steam_path("x:/fixture/steam"),
        install_path(r"X:\Fixture\Steam\"),
    ]);
    assert_eq!(roots, vec![PathBuf::from(r"x:\fixture\steam")]);
    // Two folders are two roots; blank values are none.
    let roots = discover::steam_roots(&[steam_path("x:/fixture/steam"), install_path(r"Y:\Steam")]);
    assert_eq!(roots.len(), 2);
    assert!(discover::steam_roots(&[steam_path("  ")]).is_empty());

    // Over a real folder, its own log is a candidate once.
    let dir = tempfile::tempdir().expect("temp dir");
    let steam = dir.path().join("Steam");
    steam_folder(&steam, &dir.path().join("unused"), "libraryfolders_single.vdf");
    let forward = steam.display().to_string().replace('\\', "/").to_lowercase();
    let c = discover::steam_candidates(&[
        steam_path(&forward),
        install_path(&steam.display().to_string()),
    ]);
    assert_eq!(c.paths.len(), 1, "{:?}", c.paths);
    assert_eq!(c.steam.len(), 1, "{:?}", c.steam);
}

#[test]
fn library_list_single_library_fixture() {
    assert_eq!(
        discover::library_folders(&fixture("libraryfolders_single.vdf")),
        Ok(vec![PathBuf::from(r"X:\Fixture\Steam")])
    );
}

#[test]
fn library_list_multi_library_fixture() {
    assert_eq!(
        discover::library_folders(&fixture("libraryfolders_multi.vdf")),
        Ok(vec![
            PathBuf::from(r"X:\Fixture\Steam"),
            PathBuf::from(r"Y:\Fixture\SteamLibrary"),
        ])
    );
}

#[test]
fn library_list_unescapes_backslashes() {
    let text = r#""libraryfolders" { "0" { "path" "D:\\Games\\Steam \"Library\"" } }"#;
    assert_eq!(
        discover::library_folders(text),
        Ok(vec![PathBuf::from(r#"D:\Games\Steam "Library""#)])
    );
    // Bare tokens and CRLF white space, and a block keyed by something
    // other than a number: still a library.
    let text = "libraryfolders\r\n{\r\n\tmain\r\n\t{\r\n\t\tpath \"E:\\\\Lib\"\r\n\t}\r\n}\r\n";
    assert_eq!(discover::library_folders(text), Ok(vec![PathBuf::from(r"E:\Lib")]));
}

#[test]
fn library_list_malformed_is_an_error_not_a_panic() {
    assert!(discover::library_folders(&fixture("libraryfolders_malformed.vdf")).is_err());
    let deep = format!("\"libraryfolders\" {}", "{ \"k\" ".repeat(200));
    for bad in [
        "}",
        "{",
        "\"libraryfolders\"",
        "\"libraryfolders\" { \"0\" { \"path\" \"unterminated } }",
        "\"other\" { \"0\" { \"path\" \"C:\\\\x\" } }",
        deep.as_str(),
        "",
    ] {
        assert!(discover::library_folders(bad).is_err(), "{bad:?} parsed");
    }
    // In discovery: reported, and the Steam folder's own log still tried.
    let dir = tempfile::tempdir().expect("temp dir");
    let steam = dir.path().join("Steam");
    steam_folder(&steam, &dir.path().join("unused"), "libraryfolders_malformed.vdf");
    let c = discover::steam_candidates(&[steam_path(&steam.display().to_string())]);
    assert_eq!(c.paths, vec![steam.join(discover::STEAM_GAME_LOG)]);
    assert!(c.steam[0].contains("is malformed"), "{:?}", c.steam);
}

#[test]
fn library_list_missing_still_tries_the_steam_root() {
    let dir = tempfile::tempdir().expect("temp dir");
    let steam = dir.path().join("Steam");
    let log = write_log(&steam, discover::STEAM_GAME_LOG, &["19:00:00"]);
    let c = discover::steam_candidates(&[steam_path(&steam.display().to_string())]);
    assert_eq!(c.paths, vec![log.clone()]);
    assert!(c.steam[0].contains("no library list"), "{:?}", c.steam);
    assert_eq!(
        discover::log_path_on_disk(None, None, &c.paths),
        Some((log, LogSource::Discovered))
    );
}

// -- what discovery could not read --------------------------------------------

/// The registry's `SteamPath` value, read as `read`.
fn steam_path_read(read: RegistryRead) -> RegistryValue {
    RegistryValue {
        name: discover::STEAM_PATH_VALUE,
        read,
    }
}

/// The registry's `InstallPath` value, read as `read`.
fn install_path_read(read: RegistryRead) -> RegistryValue {
    RegistryValue {
        name: discover::INSTALL_PATH_VALUE,
        read,
    }
}

#[test]
fn registry_not_found_is_not_set_other_codes_are_failures() {
    assert_eq!(
        discover::registry_outcome(0, r"X:\Fixture\Steam".to_string()),
        RegistryRead::Set(r"X:\Fixture\Steam".to_string())
    );
    // A value or key that is not there.
    assert_eq!(discover::registry_outcome(2, String::new()), RegistryRead::NotSet);
    // Access denied, a value that is not a plain string, still too short:
    // failures, each with its code.
    for code in [5, 13, 234, 1018] {
        assert_eq!(discover::registry_outcome(code, String::new()), RegistryRead::Failed(code));
    }
}

#[test]
fn steam_registry_read_failure_is_noted_with_its_code() {
    // One value failed with access denied, the other is not set.
    let c = discover::steam_candidates(&[
        steam_path_read(RegistryRead::Failed(5)),
        install_path_read(RegistryRead::NotSet),
    ]);
    // Both are named: the failure with its code, and the unset one in a note
    // that claims only that the registry gave no folder, not that Steam is
    // absent (the failed read leaves that open).
    assert!(c.paths.is_empty(), "{:?}", c.paths);
    assert_eq!(c.steam.len(), 2, "{:?}", c.steam);
    assert!(c.steam[0].contains(discover::STEAM_PATH_VALUE) && c.steam[0].contains('5'), "{:?}", c.steam);
    assert!(!c.steam[0].contains(discover::INSTALL_PATH_VALUE), "{:?}", c.steam);
    assert!(c.steam[1].starts_with("Steam: no folder from the registry"), "{:?}", c.steam);
    assert!(c.steam[1].contains(&format!("{} is not set", discover::INSTALL_PATH_VALUE)), "{:?}", c.steam);
    assert!(!c.steam[1].contains(discover::STEAM_PATH_VALUE), "{:?}", c.steam);
    assert!(!c.steam.iter().any(|n| n.contains("neither") || n.contains("not installed")), "{:?}", c.steam);

    // One failed, the other set: the set one's candidates, and the note.
    let dir = tempfile::tempdir().expect("temp dir");
    let steam = dir.path().join("Steam");
    let log = write_log(&steam, discover::STEAM_GAME_LOG, &["19:00:00"]);
    let c = discover::steam_candidates(&[
        steam_path_read(RegistryRead::Failed(5)),
        install_path(&steam.display().to_string()),
    ]);
    assert_eq!(c.paths, vec![log]);
    assert!(
        c.steam.iter().any(|n| n.contains(discover::STEAM_PATH_VALUE) && n.contains("error 5")),
        "{:?}",
        c.steam
    );
    assert!(!c.steam.iter().any(|n| n.contains("neither")), "{:?}", c.steam);

    // Negative control: both not set is the one "neither" note, no failure.
    let c = discover::steam_candidates(&[
        steam_path_read(RegistryRead::NotSet),
        install_path_read(RegistryRead::NotSet),
    ]);
    assert_eq!(c.steam.len(), 1, "{:?}", c.steam);
    assert!(c.steam[0].contains("neither"), "{:?}", c.steam);
}

#[test]
fn steam_blank_registry_value_is_noted_as_empty() {
    // One value set but blank, the other not set: no folder, and the note
    // says which value is empty instead of calling both not set.
    let c = discover::steam_candidates(&[
        steam_path_read(RegistryRead::Set("  ".to_string())),
        install_path_read(RegistryRead::NotSet),
    ]);
    assert!(c.paths.is_empty(), "{:?}", c.paths);
    assert_eq!(c.steam.len(), 1, "{:?}", c.steam);
    let note = &c.steam[0];
    assert!(note.starts_with("Steam: no folder from the registry"), "{note}");
    assert!(note.contains(&format!("{} is set but empty", discover::STEAM_PATH_VALUE)), "{note}");
    assert!(note.contains(&format!("{} is not set", discover::INSTALL_PATH_VALUE)), "{note}");
    assert!(!note.contains("neither"), "{note}");
}

#[test]
fn steam_blank_registry_value_is_noted_beside_a_failed_one() {
    // One value failed, the other set but blank: both are named, the failure
    // with its code and the blank one as empty, and nothing says "neither".
    let c = discover::steam_candidates(&[
        steam_path_read(RegistryRead::Failed(5)),
        install_path_read(RegistryRead::Set(" \t ".to_string())),
    ]);
    assert!(c.paths.is_empty(), "{:?}", c.paths);
    assert_eq!(c.steam.len(), 2, "{:?}", c.steam);
    assert!(
        c.steam.iter().any(|n| n.contains(discover::STEAM_PATH_VALUE) && n.contains("error 5")),
        "{:?}",
        c.steam
    );
    let blank = c
        .steam
        .iter()
        .find(|n| n.starts_with("Steam: no folder from the registry"))
        .unwrap_or_else(|| panic!("no blank-value note: {:?}", c.steam));
    assert!(blank.contains(&format!("{} is set but empty", discover::INSTALL_PATH_VALUE)), "{blank}");
    assert!(!blank.contains(discover::STEAM_PATH_VALUE), "{blank}");
    assert!(!c.steam.iter().any(|n| n.contains("neither")), "{:?}", c.steam);
}

#[test]
fn discovery_line_names_an_unreadable_log_with_its_error() {
    let dir = tempfile::tempdir().expect("temp dir");
    let readable = write_log(dir.path(), "A/Client.txt", &["19:00:00"]);
    let locked = dir.path().join("B/Client.txt");
    let error = "The process cannot access the file because it is being used by another process. (os error 32)";
    let found = vec![
        Found {
            path: readable.clone(),
            last: discover::last_timestamp(&readable).expect("read"),
            error: None,
        },
        Found {
            path: locked.clone(),
            last: None,
            error: Some(error.to_string()),
        },
    ];
    // Also found: named with its error, not as a log with no timestamp.
    let d = Discovery {
        chosen: Some(readable.clone()),
        found: found.clone(),
        missing: Vec::new(),
        why: Why::Newest,
    };
    let line = qt_app::diag::discovery(&Candidates::default(), &d);
    assert!(line.contains(&format!("also found {} (unreadable: {error})", locked.display())), "{line}");
    assert!(!line.contains("no readable timestamp"), "{line}");
    // Chosen: the same, beside its name.
    let d = Discovery {
        chosen: Some(locked.clone()),
        found: found[1..].to_vec(),
        missing: Vec::new(),
        why: Why::OnlyOne,
    };
    let line = qt_app::diag::discovery(&Candidates::default(), &d);
    assert!(
        line.starts_with(&format!("log: discovery chose {} (unreadable: {error})", locked.display())),
        "{line}"
    );
    // Negative control: a readable log with no timestamp keeps its words.
    let d = Discovery {
        chosen: Some(readable.clone()),
        found: vec![found[0].clone(), Found { path: locked.clone(), last: None, error: None }],
        missing: Vec::new(),
        why: Why::Newest,
    };
    let line = qt_app::diag::discovery(&Candidates::default(), &d);
    assert!(line.contains(&format!("{} (no readable timestamp)", locked.display())), "{line}");
}

#[cfg(windows)]
#[test]
fn discovery_keeps_the_open_error_of_a_locked_log() {
    use std::os::windows::fs::OpenOptionsExt;

    let dir = tempfile::tempdir().expect("temp dir");
    let log = write_log(dir.path(), "Locked/Client.txt", &["19:00:00"]);
    // Held open with no sharing at all: no other handle may read it.
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&log)
        .expect("held open");
    assert!(log.is_file(), "a held file still exists");
    let d = discover::discover(std::slice::from_ref(&log));
    assert_eq!(d.found.len(), 1, "{d:?}");
    assert!(d.found[0].error.is_some(), "{d:?}");
    assert_eq!(d.found[0].last, None);
    // The choice does not change: the only log is still chosen.
    assert_eq!((d.chosen.as_ref(), d.why), (Some(&log), Why::OnlyOne));
    let line = qt_app::diag::discovery(&Candidates::default(), &d);
    assert!(line.contains("(unreadable: "), "{line}");
    drop(held);

    // Negative control: released, it reads.
    let d = discover::discover(std::slice::from_ref(&log));
    assert_eq!(d.found[0].error, None);
    assert!(d.found[0].last.is_some());
}
