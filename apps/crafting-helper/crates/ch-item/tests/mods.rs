//! Modifier sections: the header grammar, kinds and flags by header and by
//! line marker, hybrid modifiers, and the value and template grammar of a
//! modifier line.

mod common;

use ch_item::{Forgemark, Item, Marker, ModKind, Range};
use common::{constructed, parse_ok};

/// A rare with `mod_text` as its modifier section(s).
fn with_mods(mod_text: &str) -> Item {
    parse_ok(&format!(
        "Item Class: Gloves\nRarity: Rare\nGrim Grasp\nPlated Gauntlets\n--------\nItem Level: 50\n--------\n{mod_text}\n"
    ))
}

#[test]
fn header_grammar_reads_kind_name_tier_and_tags() {
    let item = with_mods(
        "{ Prefix Modifier \"Hale\" (Tier: 4) — Life, Defences }\n+62(60-69) to maximum Life",
    );
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
    let m = &item.modifiers[0];
    assert_eq!(m.kind, ModKind::Prefix);
    assert_eq!(m.affix_name.as_deref(), Some("Hale"));
    assert_eq!(m.tier, Some(4));
    assert_eq!(m.tags, vec!["Life".to_string(), "Defences".to_string()]);
    assert_eq!(m.header_line, Some(7));
    assert_eq!(m.lines.len(), 1);
    assert_eq!(m.lines[0].index, 8);
    assert!(!m.fractured && !m.desecrated && !m.unrevealed && !m.crafted);
}

#[test]
fn header_kinds_implicit_rune_enchant() {
    let item = with_mods(
        "{ Implicit Modifier }\n+8(6-10)% to Fire Resistance (implicit)\n--------\n{ Rune Modifier }\n+12% to Cold Resistance (rune)\n--------\n{ Enchant Modifier }\n10% increased Projectile Speed (enchant)\n--------\n{ Suffix Modifier \"of the Bear\" (Tier: 5) }\n+15(13-16) to Strength",
    );
    assert!(item.report.partial.is_empty(), "{:?}", item.report);
    let kinds: Vec<ModKind> = item.modifiers.iter().map(|m| m.kind).collect();
    assert_eq!(
        kinds,
        vec![
            ModKind::Implicit,
            ModKind::Rune,
            ModKind::Enchant,
            ModKind::Suffix
        ]
    );
    assert_eq!(item.modifiers[0].affix_name, None);
    assert_eq!(item.modifiers[0].tier, None);
    assert!(item.modifiers[0].tags.is_empty());
}

#[test]
fn kind_markers_on_lines_without_a_header() {
    let item = with_mods(
        "+8(6-10)% to Fire Resistance (implicit)\n--------\n+12% to Cold Resistance (rune)\n--------\nAllocates Heavy Buffer (enchant)",
    );
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
    let kinds: Vec<ModKind> = item.modifiers.iter().map(|m| m.kind).collect();
    assert_eq!(
        kinds,
        vec![ModKind::Implicit, ModKind::Rune, ModKind::Enchant]
    );
    assert!(item.modifiers.iter().all(|m| m.header_line.is_none()));
    let first = &item.modifiers[0].lines[0];
    assert_eq!(first.markers, vec![Marker::Implicit]);
    assert_eq!(first.template, "+#% to Fire Resistance");
    assert_eq!(
        item.modifiers[2].lines[0].template,
        "Allocates Heavy Buffer"
    );
}

#[test]
fn header_adjectives_set_flags() {
    let item = with_mods(
        "{ Fractured Prefix Modifier \"Hale\" (Tier: 4) }\n+62(60-69) to maximum Life (fractured)\n{ Desecrated Suffix Modifier \"of the Drowned\" (Tier: 2) }\n+24(21-26)% to Cold Resistance (desecrated)\n{ Crafted Suffix Modifier \"of Craft\" (Tier: 1) }\n11(10-12)% increased Cast Speed (crafted)",
    );
    assert!(item.report.partial.is_empty(), "{:?}", item.report);
    let flags: Vec<(bool, bool, bool, bool)> = item
        .modifiers
        .iter()
        .map(|m| (m.fractured, m.desecrated, m.unrevealed, m.crafted))
        .collect();
    assert_eq!(
        flags,
        vec![
            (true, false, false, false),
            (false, true, false, false),
            (false, false, false, true)
        ]
    );
    assert!(item.has_fractured() && item.has_desecrated() && !item.has_unrevealed());
    assert_eq!((item.prefix_count(), item.suffix_count()), (1, 2));
}

#[test]
fn flag_markers_set_flags_without_a_header() {
    let item = with_mods(
        "+62 to maximum Life (fractured)\n+24% to Cold Resistance (desecrated)\n11% increased Cast Speed (crafted)",
    );
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
    assert_eq!(item.modifiers.len(), 3);
    assert!(item.modifiers[0].fractured);
    assert!(item.modifiers[1].desecrated && !item.modifiers[1].unrevealed);
    assert!(item.modifiers[2].crafted);
    assert_eq!(item.modifiers[2].lines[0].markers, vec![Marker::Crafted]);
    assert_eq!(
        item.modifiers[2].lines[0].template,
        "#% increased Cast Speed"
    );
}

#[test]
fn unrevealed_desecrated_modifier_is_flagged() {
    // By header adjective, with no line under the header.
    let item = with_mods(
        "{ Prefix Modifier \"Hale\" (Tier: 4) }\n+62(60-69) to maximum Life\n{ Unrevealed Desecrated Suffix Modifier }",
    );
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
    let m = &item.modifiers[1];
    assert_eq!(m.kind, ModKind::Suffix);
    assert!(m.lines.is_empty());
    assert!(m.unrevealed && m.desecrated);
    assert!(item.has_unrevealed());
    // `Unrevealed` alone implies desecrated.
    let alone = with_mods("{ Unrevealed Prefix Modifier }");
    assert!(alone.modifiers[0].unrevealed && alone.modifiers[0].desecrated);
    // By a line naming an unrevealed modifier, with no header (short form).
    let short = with_mods("+62 to maximum Life\nUnrevealed Desecrated Modifier");
    assert!(short.report.unparsed.is_empty());
    let m = &short.modifiers[1];
    assert!(m.unrevealed && m.desecrated);
    assert_eq!(m.lines[0].template, "Unrevealed Desecrated Modifier");
    assert!(!short.modifiers[0].unrevealed);
    // And in the required fixture.
    let gloves = parse_ok(&constructed("gloves-rare-fractured-desecrated.txt"));
    let last = gloves.modifiers.last().unwrap();
    assert!(last.unrevealed && last.desecrated && last.kind == ModKind::Suffix);
}

#[test]
fn a_veiled_header_over_a_desecrated_side_line_is_an_unrevealed_modifier() {
    // As the game copies one (the owner's body armour, 2026-12-22).
    let item = parse_ok(&constructed("body-armours-rare-veiled-prefix.txt"));
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
    let m = item.modifiers.last().unwrap();
    assert_eq!(m.kind, ModKind::Prefix);
    assert_eq!(m.affix_name.as_deref(), Some("Veiled"));
    assert!(m.unrevealed && m.desecrated && !m.crafted);
    assert_eq!(item.modifiers.iter().filter(|m| m.unrevealed).count(), 1);

    let suffix = with_mods("{ Suffix Modifier \"Veiled\" }\nDesecrated Suffix");
    let m = &suffix.modifiers[0];
    assert!(m.kind == ModKind::Suffix && m.unrevealed && m.desecrated);

    // Control: a revealed desecrated modifier stays revealed.
    let revealed = parse_ok(&constructed("body-armours-rare-revealed-desecrated.txt"));
    assert!(revealed.has_desecrated() && !revealed.has_unrevealed());
}

#[test]
fn a_bloodmark_is_recognised_by_its_measured_form() {
    // The form of the owner's amulet (2026-12-22), beside a plain modifier.
    let item = with_mods(
        "{ Prefix Modifier \"Hale\" (Tier: 4) }\n+62(60-69) to maximum Life\n{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value",
    );
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
    assert!(item.has_bench_mark());
    let [plain, mark] = item.modifiers.as_slice() else {
        panic!("two modifiers: {:?}", item.modifiers);
    };
    assert_eq!(plain.bloodmark, None);
    assert_eq!(mark.bloodmark.as_deref(), Some("Rithva"));
    // The rest of it is read as before.
    assert_eq!((mark.kind, mark.tier), (ModKind::Suffix, Some(1)));
    assert_eq!(mark.affix_name, None);
    assert!(!mark.fractured && !mark.desecrated && !mark.unrevealed && !mark.crafted);
    assert_eq!(mark.lines.len(), 1);
    assert_eq!(mark.lines[0].template, "Bloodmarked by Rithva");

    // Also when another modifier follows it.
    let first = with_mods(
        "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value\n{ Suffix Modifier \"of the Bear\" (Tier: 5) }\n+15(13-16) to Strength",
    );
    let marks: Vec<bool> = first
        .modifiers
        .iter()
        .map(|m| m.bloodmark.is_some())
        .collect();
    assert_eq!(marks, [true, false]);
}

#[test]
fn a_bloodmark_of_another_vial_reads_by_the_same_form() {
    for vial in ["Komaki", "Eldra", "Sevira"] {
        let item = with_mods(&format!(
            "{{ Suffix Modifier \"\" (Tier: 1) }}\nBloodmarked by {vial} — Unscalable Value"
        ));
        assert_eq!(item.modifiers[0].bloodmark.as_deref(), Some(vial));
        assert!(item.has_bench_mark());
    }
}

#[test]
fn a_line_that_only_resembles_a_bloodmark_is_no_mark() {
    const HEADER: &str = "{ Suffix Modifier \"\" (Tier: 1) }";
    const LINE: &str = "Bloodmarked by Rithva — Unscalable Value";
    let marked = |header: &str, lines: &str| {
        let item = with_mods(&format!("{header}\n{lines}"));
        assert_eq!(item.modifiers.len(), 1, "{header} over {lines}");
        item.modifiers[0].bloodmark.is_some()
    };
    // Control: the form itself, through the same check.
    assert!(marked(HEADER, LINE));

    for header in [
        "{ Suffix Modifier \"of Blood\" (Tier: 1) }",
        "{ Suffix Modifier (Tier: 1) }",
        "{ Prefix Modifier \"\" (Tier: 1) }",
        "{ Fractured Suffix Modifier \"\" (Tier: 1) }",
        "{ Desecrated Suffix Modifier \"\" (Tier: 1) }",
        "{ Crafted Suffix Modifier \"\" (Tier: 1) }",
        // A header word the parser does not know, which it notes.
        "{ Foo Suffix Modifier \"\" (Tier: 1) }",
    ] {
        assert!(!marked(header, LINE), "{header}");
    }
    for lines in [
        "Bloodmarked by Rithva",
        "Bloodmarked by 2 Rithva — Unscalable Value",
        "Bloodmarked by — Unscalable Value",
        "Bloodmarked — Unscalable Value",
        "Marked by Rithva — Unscalable Value",
        "Grants Skill: Unleash — Unscalable Value",
        "Bloodmarked by Rithva — Unscalable Value\n+10 to Strength",
        "Bloodmarked by Rithva — Unscalable Value (crafted)",
        // A trailing word the parser does not know, which it notes.
        "Bloodmarked by Rithva (foo) — Unscalable Value",
    ] {
        assert!(!marked(HEADER, lines), "{lines}");
    }
}

/// An item whose one modifier is `line` under an empty-named header on
/// `side`.
fn marked_on(side: &str, line: &str) -> Item {
    let item = with_mods(&format!("{{ {side} Modifier \"\" (Tier: 1) }}\n{line}"));
    assert_eq!(item.modifiers.len(), 1, "{side} over {line}");
    item
}

/// `item`'s one modifier is a Forgemark of `grade` and nothing else, with no
/// note.
fn assert_forgemark(item: &Item, grade: Forgemark) {
    let m = &item.modifiers[0];
    assert_eq!(m.forgemark, Some(grade), "{m:?}");
    assert_eq!((&m.bloodmark, &m.unknown_mark), (&None, &None));
    assert!(item.has_bench_mark());
    assert_eq!(item.unknown_marks().count(), 0);
    assert!(item.report.unparsed.is_empty() && item.report.partial.is_empty());
}

#[test]
fn a_plain_forgemark_is_recognised_by_its_measured_form() {
    // The form of the owner's sword (2026-12-22), beside a plain modifier.
    let item = with_mods(
        "{ Prefix Modifier \"\" (Tier: 1) }\nForgemark — Unscalable Value\n{ Suffix Modifier \"of the Bear\" (Tier: 5) }\n+15(13-16) to Strength",
    );
    assert_forgemark(&item, Forgemark::Plain);
    let [mark, plain] = item.modifiers.as_slice() else {
        panic!("two modifiers: {:?}", item.modifiers);
    };
    assert!(!plain.is_bench_mark());
    // The rest of it is read as for any other modifier.
    assert_eq!((mark.kind, mark.tier), (ModKind::Prefix, Some(1)));
    assert_eq!(mark.affix_name, None);
    assert!(!mark.fractured && !mark.desecrated && !mark.unrevealed && !mark.crafted);
    assert_eq!(mark.lines.len(), 1);
    assert_eq!(mark.lines[0].template, "Forgemark");
}

#[test]
fn an_upgrading_forgemark_is_recognised_by_its_measured_form() {
    let item = marked_on("Suffix", "Upgrading Forgemark — Unscalable Value");
    assert_forgemark(&item, Forgemark::Upgrading);
    assert_eq!(item.modifiers[0].kind, ModKind::Suffix);
}

#[test]
fn greater_and_perfect_forgemarks_read_by_the_assumed_form() {
    // Assumed, not measured (the owner's decision, 2026-12-22): no copy of
    // either grade has been seen. A copy that differs is an unknown mark.
    for (line, grade) in [
        ("Greater Forgemark — Unscalable Value", Forgemark::Greater),
        ("Perfect Forgemark — Unscalable Value", Forgemark::Perfect),
    ] {
        assert_forgemark(&marked_on("Prefix", line), grade);
    }
}

#[test]
fn a_forgemark_reads_on_a_prefix_and_on_a_suffix() {
    for (side, kind) in [("Prefix", ModKind::Prefix), ("Suffix", ModKind::Suffix)] {
        for (words, grade) in [
            ("Forgemark", Forgemark::Plain),
            ("Greater Forgemark", Forgemark::Greater),
            ("Perfect Forgemark", Forgemark::Perfect),
            ("Upgrading Forgemark", Forgemark::Upgrading),
        ] {
            let item = marked_on(side, &format!("{words} — Unscalable Value"));
            assert_forgemark(&item, grade);
            assert_eq!(item.modifiers[0].kind, kind, "{side} {words}");
        }
    }
}

#[test]
fn an_unknown_mark_wording_is_reported_not_guessed() {
    // Made-up wordings under a mark's header, and a Bloodmark on the side it
    // has not been seen on.
    for (side, line) in [
        ("Suffix", "Made-up Forgemark line — Unscalable Value"),
        ("Prefix", "Forgemark (Greater) — Unscalable Value"),
        ("Prefix", "Bloodmarked by Rithva — Unscalable Value"),
        ("Suffix", "Grants 4 Life per Enemy Hit"),
    ] {
        let item = marked_on(side, line);
        let m = &item.modifiers[0];
        assert_eq!((&m.bloodmark, m.forgemark), (&None, None), "{line}");
        assert_eq!(m.unknown_mark.as_deref(), Some(line));
        assert_eq!(item.unknown_marks().collect::<Vec<_>>(), [line]);
        assert!(item.has_bench_mark(), "{line}");
        let noted = |p: &ch_item::Partial| p.reason == "empty affix name, not a known mark";
        assert!(item.report.partial.iter().any(noted), "{line}");
    }

    // Several lines are all kept; with none, the header is what there is.
    let two = marked_on("Suffix", "Forgemark — Unscalable Value\n+10 to Strength");
    assert_eq!(
        two.modifiers[0].unknown_mark.as_deref(),
        Some("Forgemark — Unscalable Value\n+10 to Strength")
    );
    let none = with_mods("{ Suffix Modifier \"\" (Tier: 1) }");
    assert_eq!(
        none.modifiers[0].unknown_mark.as_deref(),
        Some("{ Suffix Modifier \"\" (Tier: 1) }")
    );

    // Controls: a mark the parser knows is no unknown one, and a header that
    // quotes no empty name holds no mark at all.
    let known = marked_on("Suffix", "Bloodmarked by Rithva — Unscalable Value");
    assert!(known.has_bench_mark() && known.unknown_marks().next().is_none());
    for header in [
        "{ Suffix Modifier \"of Blood\" (Tier: 1) }",
        "{ Suffix Modifier (Tier: 1) }",
    ] {
        let item = with_mods(&format!("{header}\nMade-up line — Unscalable Value"));
        assert!(!item.has_bench_mark(), "{header}");
        assert_eq!(item.unknown_marks().count(), 0, "{header}");
    }
}

#[test]
fn a_line_that_only_resembles_a_forgemark_is_no_mark() {
    const HEADER: &str = "{ Prefix Modifier \"\" (Tier: 1) }";
    const LINE: &str = "Forgemark — Unscalable Value";
    // Whether it is a Forgemark; one that is not is an unknown mark exactly
    // when its header quotes an empty name.
    let forgemark = |header: &str, lines: &str| {
        let item = with_mods(&format!("{header}\n{lines}"));
        assert_eq!(item.modifiers.len(), 1, "{header} over {lines}");
        let m = &item.modifiers[0];
        let unknown = m.forgemark.is_none() && header.contains("\"\"");
        assert_eq!(m.unknown_mark.is_some(), unknown, "{header} over {lines}");
        assert_eq!(m.bloodmark, None);
        m.forgemark.is_some()
    };
    // Control: the form itself, through the same check.
    assert!(forgemark(HEADER, LINE));

    for header in [
        "{ Prefix Modifier \"Heavy\" (Tier: 1) }",
        "{ Prefix Modifier (Tier: 1) }",
        "{ Implicit Modifier \"\" (Tier: 1) }",
        "{ Fractured Prefix Modifier \"\" (Tier: 1) }",
        "{ Desecrated Prefix Modifier \"\" (Tier: 1) }",
        "{ Unrevealed Prefix Modifier \"\" (Tier: 1) }",
        "{ Crafted Prefix Modifier \"\" (Tier: 1) }",
        // A header word the parser does not know, which it notes.
        "{ Foo Prefix Modifier \"\" (Tier: 1) }",
    ] {
        assert!(!forgemark(header, LINE), "{header}");
    }
    for lines in [
        "Forgemark",
        "forgemark — Unscalable Value",
        "Forgemarked — Unscalable Value",
        "Lesser Forgemark — Unscalable Value",
        "Greater Upgrading Forgemark — Unscalable Value",
        "Greater  Forgemark — Unscalable Value",
        "2 Forgemark — Unscalable Value",
        "Forgemark of Rithva — Unscalable Value",
        "Forgemark — Unscalable Value — Unscalable Value",
        "Forgemark — Unscalable Value\n+10 to Strength",
        "Forgemark — Unscalable Value (crafted)",
        // A trailing word the parser does not know, which it notes.
        "Forgemark (foo) — Unscalable Value",
    ] {
        assert!(!forgemark(HEADER, lines), "{lines}");
    }
}

#[test]
fn an_empty_affix_name_that_is_no_known_mark_is_noted() {
    let notes = |mods: &str| -> Vec<(usize, String, String)> {
        let item = with_mods(mods);
        assert!(item.report.unparsed.is_empty(), "{:?}", item.report);
        let header = item.modifiers[0].header_line.unwrap();
        let partial = item.report.partial.into_iter();
        partial.map(|p| (p.line - header, p.part, p.reason)).collect()
    };
    let unknown = |line: usize| {
        let reason = "empty affix name, not a known mark".to_string();
        (line, "\"\"".to_string(), reason)
    };
    const HEADER: &str = "{ Suffix Modifier \"\" (Tier: 1) }";
    const LINE: &str = "Bloodmarked by Rithva — Unscalable Value";

    // Controls: a known mark, and a header with no quoted name at all.
    assert_eq!(notes(&format!("{HEADER}\n{LINE}")), []);
    assert_eq!(notes(&format!("{{ Suffix Modifier (Tier: 1) }}\n{LINE}")), []);

    assert_eq!(notes(&format!("{HEADER}\nMade-up Forgemark line")), [unknown(0)]);
    // A Bloodmark's line under a header that says what it replaced: a real
    // mark keeps nothing of that, so this is no mark, and noted.
    for word in ["Desecrated", "Crafted"] {
        let header = format!("{{ {word} Suffix Modifier \"\" (Tier: 1) }}");
        assert_eq!(notes(&format!("{header}\n{LINE}")), [unknown(0)], "{word}");
    }
    // On its own header when another modifier follows, and for each one.
    assert_eq!(
        notes(&format!("{HEADER}\nMade-up line\n{HEADER}\nAnother made-up line")),
        [unknown(0), unknown(2)]
    );
}

#[test]
fn corruption_enhancement_header_is_a_corruption_modifier() {
    // Measured (owner's pastes, 2026-10-28): a header with no `Modifier`
    // word, in its own section above the explicit modifiers.
    let item = with_mods(
        "{ Corruption Enhancement — Elemental, Cold, Resistance }\n+10(5-10)% to Cold Resistance\n--------\n{ Suffix Modifier \"of the Bear\" (Tier: 5) }\n+15(13-16) to Strength",
    );
    assert!(item.report.partial.is_empty(), "{:?}", item.report);
    let m = &item.modifiers[0];
    assert_eq!(m.kind, ModKind::Corruption);
    assert_eq!((m.affix_name.as_deref(), m.tier), (None, None));
    assert_eq!(m.tags.len(), 3);
    assert_eq!(m.lines[0].template, "+#% to Cold Resistance");
    assert_eq!((item.prefix_count(), item.suffix_count()), (0, 1));
    // Negative control: any other header without `Modifier` stays Unknown
    // and reported.
    let other = with_mods("{ Corruption Something }\n+10 to Strength");
    assert_eq!(other.modifiers[0].kind, ModKind::Unknown);
    assert_eq!(other.report.partial.len(), 1);
}

#[test]
fn unknown_header_kind_word_yields_unknown_kind_and_is_reported() {
    let item = with_mods("{ Shimmering Modifier \"Odd\" (Tier: 2) }\n+5 to Strength");
    let m = &item.modifiers[0];
    assert_eq!(m.kind, ModKind::Unknown);
    assert_eq!(m.affix_name.as_deref(), Some("Odd"));
    assert_eq!(m.tier, Some(2));
    assert_eq!(item.report.partial.len(), 1);
    assert_eq!(item.report.partial[0].part, "Shimmering");
    assert!(item.report.unparsed.is_empty());
}

#[test]
fn unknown_header_adjective_is_reported_and_the_kind_kept() {
    let item = with_mods("{ Glorious Prefix Modifier \"Hale\" (Tier: 1) }\n+5 to maximum Life");
    let m = &item.modifiers[0];
    assert_eq!(m.kind, ModKind::Prefix);
    assert_eq!(m.affix_name.as_deref(), Some("Hale"));
    assert_eq!(item.report.partial.len(), 1);
    assert_eq!(item.report.partial[0].part, "Glorious");
    assert_eq!(item.report.partial[0].line, 7);
}

#[test]
fn header_and_marker_disagreement_is_partly_understood() {
    let item = with_mods(
        "{ Prefix Modifier \"Hale\" (Tier: 1) }\n+10 to maximum Life (fractured)\n{ Suffix Modifier \"of Ice\" (Tier: 1) }\n+10% to Cold Resistance (implicit)",
    );
    assert_eq!(item.report.partial.len(), 2, "{:?}", item.report);
    assert!(item.report.unparsed.is_empty());
    assert!(item.modifiers[0].fractured);
    assert_eq!(item.modifiers[1].kind, ModKind::Suffix);
    assert_eq!(item.report.partial[0].part, "(fractured)");
    assert_eq!(item.report.partial[1].part, "(implicit)");
}

#[test]
fn hybrid_modifier_keeps_both_lines() {
    let item = with_mods(
        "{ Prefix Modifier \"Reinforced\" (Tier: 3) — Defences, Armour, Life }\n+38(35-45) to Armour\n+11(10-14) to maximum Life\n{ Suffix Modifier \"of the Bear\" (Tier: 5) }\n+15(13-16) to Strength",
    );
    assert_eq!(item.modifiers.len(), 2);
    let m = &item.modifiers[0];
    assert_eq!(m.lines.len(), 2);
    assert_eq!(m.lines[0].template, "+# to Armour");
    assert_eq!(m.lines[1].template, "+# to maximum Life");
    assert_eq!(item.modifiers[1].lines.len(), 1);
}

#[test]
fn integer_value_with_range_keeps_a_leading_plus_as_text() {
    let item = with_mods("{ Prefix Modifier \"Hale\" (Tier: 4) }\n+14(11-15)% to Fire Resistance");
    let l = &item.modifiers[0].lines[0];
    assert_eq!(l.text, "+14(11-15)% to Fire Resistance");
    assert_eq!(l.template, "+#% to Fire Resistance");
    assert_eq!(l.values.len(), 1);
    assert_eq!(l.values[0].value, 14.0);
    assert_eq!(
        l.values[0].range,
        Some(Range {
            min: 11.0,
            max: 15.0
        })
    );
    assert!(!l.unscalable);
}

#[test]
fn decimal_values_and_ranges() {
    let item = with_mods(
        "{ Suffix Modifier \"of Acclaim\" (Tier: 5) }\n+1.1(0.9-1.2)% to Critical Hit Chance\n{ Prefix Modifier \"Vampiric\" (Tier: 2) }\nLeeches 6.5(5.5-6.9)% of Physical Damage as Life",
    );
    let a = &item.modifiers[0].lines[0];
    assert_eq!(a.template, "+#% to Critical Hit Chance");
    assert_eq!(a.values[0].value, 1.1);
    assert_eq!(a.values[0].range, Some(Range { min: 0.9, max: 1.2 }));
    let b = &item.modifiers[1].lines[0];
    assert_eq!(b.template, "Leeches #% of Physical Damage as Life");
    assert_eq!(b.values[0].value, 6.5);
}

#[test]
fn negative_values_and_ranges() {
    let item = with_mods(
        "{ Suffix Modifier \"of Doubt\" (Tier: 1) }\n-8(-10--6)% to Chaos Resistance\n{ Suffix Modifier \"of Mixed\" (Tier: 1) }\n5(-3-7)% increased Effect",
    );
    let a = &item.modifiers[0].lines[0];
    assert_eq!(a.template, "#% to Chaos Resistance");
    assert_eq!(a.values[0].value, -8.0);
    assert_eq!(
        a.values[0].range,
        Some(Range {
            min: -10.0,
            max: -6.0
        })
    );
    let b = &item.modifiers[1].lines[0];
    assert_eq!(
        b.values[0].range,
        Some(Range {
            min: -3.0,
            max: 7.0
        })
    );
    assert!(item.report.partial.is_empty());
}

#[test]
fn two_values_on_one_line_both_count() {
    let item = with_mods(
        "{ Prefix Modifier \"Glinting\" (Tier: 7) }\nAdds 3(2-4) to 7(6-9) Physical Damage\n--------\nAdds 3-5 Fire Damage",
    );
    let a = &item.modifiers[0].lines[0];
    assert_eq!(a.template, "Adds # to # Physical Damage");
    let got: Vec<(f64, Option<Range>)> = a.values.iter().map(|v| (v.value, v.range)).collect();
    assert_eq!(
        got,
        vec![
            (3.0, Some(Range { min: 2.0, max: 4.0 })),
            (7.0, Some(Range { min: 6.0, max: 9.0 }))
        ]
    );
    // Without ranges, `3-5` is two values separated by a literal dash.
    let short = with_mods("Adds 3-5 Fire Damage");
    let b = &short.modifiers[0].lines[0];
    assert_eq!(b.template, "Adds #-# Fire Damage");
    assert_eq!(b.values.len(), 2);
    assert_eq!((b.values[0].value, b.values[1].value), (3.0, 5.0));
}

#[test]
fn line_without_a_number_has_no_value() {
    let item = with_mods(
        "{ Suffix Modifier \"of Slumber\" (Tier: 1) }\nPlayers are cursed with Drowsiness",
    );
    let l = &item.modifiers[0].lines[0];
    assert!(l.values.is_empty());
    assert_eq!(l.template, "Players are cursed with Drowsiness");
    assert!(item.report.partial.is_empty());
}

#[test]
fn unscalable_value_is_flagged_and_left_out_of_the_template() {
    let item = with_mods("{ Implicit Modifier }\nHas 2 Charm Slots — Unscalable Value (implicit)");
    let l = &item.modifiers[0].lines[0];
    assert!(l.unscalable);
    assert_eq!(l.template, "Has # Charm Slots");
    assert_eq!(l.values[0].value, 2.0);
    assert_eq!(l.values[0].range, None);
    assert_eq!(l.markers, vec![Marker::Implicit]);
    assert!(item.report.partial.is_empty());
}

#[test]
fn paren_after_a_number_that_is_not_a_range_is_partly_understood() {
    let item = with_mods("{ Prefix Modifier \"Odd\" (Tier: 1) }\nGain 5(x) Charges");
    let l = &item.modifiers[0].lines[0];
    assert_eq!(l.template, "Gain #(x) Charges");
    assert_eq!(l.values.len(), 1);
    assert_eq!(l.values[0].range, None);
    assert_eq!(item.report.partial.len(), 1);
    assert_eq!(item.report.partial[0].part, "(x)");
}

#[test]
fn unknown_trailing_marker_stays_in_the_template_and_is_reported() {
    let item = with_mods("{ Prefix Modifier \"Hale\" (Tier: 1) }\n+10 to maximum Life (veiled)");
    let l = &item.modifiers[0].lines[0];
    assert_eq!(l.template, "+# to maximum Life (veiled)");
    assert!(l.markers.is_empty());
    assert_eq!(item.report.partial.len(), 1);
    assert_eq!(item.report.partial[0].part, "(veiled)");
}
