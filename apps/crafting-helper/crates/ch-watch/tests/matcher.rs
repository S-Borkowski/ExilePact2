//! The matcher, over tooltip lines built from the whittled ring's texts
//! (`ch-engine/tests/items/gear/rings-resist-whittle/`): each read is
//! classified against the item the step was shown on.

mod common;

use ch_engine::ch_data;
use ch_engine::ch_item::{Item, ModKind, Rarity};
use ch_watch::{
    classify, classify_step, item_key, ItemKey, MostChange, ReadKind, StepChange, TooltipBox,
    TooltipRead, Unreadable,
};
use common::{parse, ring, ring_text, tooltip, Tip};

fn read_of(tips: &[&Tip]) -> TooltipRead {
    TooltipRead::Boxes(tips.iter().map(|t| t.boxed()).collect())
}

fn changed(kind: ReadKind) -> Item {
    match kind {
        ReadKind::Changed(item) => *item,
        other => panic!("not a change: {other:?}"),
    }
}

fn key(item: &Item) -> ItemKey {
    item_key(item).expect("every explicit modifier joins")
}

fn has(key: &ItemKey, id: &str, tier: u32) -> bool {
    key.mods.iter().any(|(m, t)| m == id && *t == tier)
}

/// The start ring with its Strength suffix swapped for `with` (a header and
/// its lines).
fn start_with_suffix(with: &str) -> String {
    let text = ring_text("01-start");
    let lion = "{ Suffix Modifier \"of the Lion\" (Tier: 5) — Attribute }\n+18(17-20) to Strength";
    assert!(text.contains(lion));
    text.replace(lion, with)
}

#[test]
fn plain_tooltip_lines_match_the_items_mods() {
    let steps = [
        ("01-start", "02-chaos-fire"),
        ("02-chaos-fire", "03-whittle-cold"),
        ("03-whittle-cold", "05-revealed-lightning"),
        ("02-chaos-fire", "06-chaos-below-floor"),
        ("05-revealed-lightning", "07-revealed-wrong"),
    ];
    for (before, after) in steps {
        let tip = tooltip(&ring_text(after), false);
        let read = changed(classify(&read_of(&[&tip]), &ring(before)));
        assert_eq!(key(&read), key(&ring(after)), "{before} -> {after}");
    }
    // The plain form has no header to lean on: the sides and tiers come from
    // the templates and the values alone.
    let tip = tooltip(&ring_text("02-chaos-fire"), false);
    assert!(tip
        .lines
        .iter()
        .all(|l| !l.contains("Modifier") && !l.contains('(')));
    let read = changed(classify(&read_of(&[&tip]), &ring("01-start")));
    let k = key(&read);
    assert!(has(&k, "prefix-to-maximum-mana", 5), "{k:?}");
    assert!(has(&k, "suffix-to-fire-resistance", 3), "{k:?}");
    assert_eq!(k.mods.len(), 2);
}

#[test]
fn alt_tooltip_headers_give_side_and_tier() {
    // 13% increased Rarity fits a prefix tier and a suffix tier alike: the
    // plain form cannot tell them apart, the Alt form's header can.
    let raiding = start_with_suffix(
        "{ Suffix Modifier \"of Raiding\" (Tier: 2) — Drop }\n13(11-14)% increased Rarity of Items found",
    );
    let start = ring("01-start");
    assert_eq!(
        classify(&read_of(&[&tooltip(&raiding, false)]), &start),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    let read = changed(classify(&read_of(&[&tooltip(&raiding, true)]), &start));
    assert!(has(
        &key(&read),
        "suffix-increased-rarity-of-items-found",
        2
    ));
    assert_eq!(key(&read), key(&parse(&raiding)));

    let collector = raiding.replace(
        "Suffix Modifier \"of Raiding\" (Tier: 2) — Drop",
        "Prefix Modifier \"Collector's\" (Tier: 2) — Drop",
    );
    let read = changed(classify(&read_of(&[&tooltip(&collector, true)]), &start));
    assert!(has(
        &key(&read),
        "prefix-increased-rarity-of-items-found",
        2
    ));
    let side = read
        .modifiers
        .iter()
        .find(|m| m.affix_name.as_deref() == Some("Collector's"))
        .map(|m| m.kind);
    assert_eq!(side, Some(ModKind::Prefix));

    // A header's tier and the values agree: the revealed desecrated suffix
    // reads as its tier.
    let alt = tooltip(&ring_text("05-revealed-lightning"), true);
    let read = changed(classify(&read_of(&[&alt]), &ring("03-whittle-cold")));
    assert_eq!(key(&read), key(&ring("05-revealed-lightning")));

    // What an unrevealed modifier shows is not established yet: unreadable.
    let alt = tooltip(&ring_text("04-desecrated"), true);
    assert_eq!(
        classify(&read_of(&[&alt]), &ring("03-whittle-cold")),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
}

#[test]
fn ocr_confusions_are_tolerated() {
    let tip = tooltip(&ring_text("02-chaos-fire"), false)
        .replace("Doom Loop", "D00m Loop")
        .replace("Amethyst Ring", "Amethyst R1ng")
        .replace("Requires: Level 20", "REQUIRES: Level 2O")
        .replace("Item Level: 76", "ltem Level:76")
        .replace("+7% to Chaos Resistance", "7% to Chaos Resistance.")
        .replace("+95 to maximum Mana", "+95 to rnaximum  Mana")
        .replace("+33% to Fire Resistance", "+3l to F1re resistance");
    let read = changed(classify(&read_of(&[&tip]), &ring("01-start")));
    assert_eq!(key(&read), key(&ring("02-chaos-fire")));
    let fire = read
        .modifiers
        .iter()
        .find(|m| m.affix_name.as_deref() == Some("of the Volcano"))
        .expect("the fire suffix");
    assert_eq!(fire.lines[0].values[0].value, 31.0);

    // Tolerance stops short of a different modifier: Cold is not Fire.
    let cold = tooltip(&ring_text("02-chaos-fire"), false)
        .replace("+33% to Fire Resistance", "+33% to Cold Resistance");
    let read = changed(classify(&read_of(&[&cold]), &ring("01-start")));
    assert!(has(&key(&read), "suffix-to-cold-resistance", 3));
}

#[test]
fn hybrid_mod_lines_match_one_modifier() {
    let hearth = start_with_suffix(
        "{ Suffix Modifier \"of the Hearth\" (Tier: 1) — Mana }\n18(18-22)% increased Mana Regeneration Rate\n15(15-15)% increased Light Radius",
    );
    let hybrid = parse(&hearth);
    assert!(has(
        &key(&hybrid),
        "suffix-increased-mana-regeneration-rate-2",
        1
    ));
    let tip = tooltip(&hearth, false);
    let read = changed(classify(&read_of(&[&tip]), &ring("01-start")));
    assert_eq!(key(&read), key(&hybrid));
    let suffix = read
        .modifiers
        .iter()
        .find(|m| m.kind == ModKind::Suffix)
        .expect("the hybrid suffix");
    assert_eq!(suffix.lines.len(), 2);
    assert_eq!(classify(&read_of(&[&tip]), &hybrid), ReadKind::Unchanged);
}

/// `ch-item`'s constructed crossbow with a hybrid Physical Damage and
/// Accuracy prefix beside the plain Physical Damage prefix, LF endings.
fn hybrid_crossbow_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ch-item/fixtures/constructed/crossbows-rare-hybrid-physical.txt"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.replace("\r\n", "\n")
}

/// The plain tooltip of a crossbow text with the plain and the hybrid
/// `#% increased Physical Damage` lines shown as one line of their sum, in
/// the plain one's place, and the hybrid's Accuracy line on its own.
fn summed_tooltip(text: &str, plain: &str, hybrid: &str, sum: &str) -> Tip {
    let mut tip = tooltip(text, false);
    let at = tip
        .lines
        .iter()
        .position(|l| l == plain)
        .expect("plain line");
    tip.lines[at] = sum.to_string();
    let hybrid_at = tip
        .lines
        .iter()
        .position(|l| l == hybrid)
        .expect("hybrid line");
    tip.lines.remove(hybrid_at);
    tip
}

#[test]
fn a_summed_hybrid_line_never_reads_as_another_item() {
    // What the plain tooltip shows for two modifiers with the same line is
    // not measured; if it sums them, the sum (92 + 28) is a tier of the plain
    // modifier and the hybrid's Accuracy alone a tier of the plain Accuracy
    // prefix, three prefixes the item could hold. That reading is not the
    // item: unreadable, never a change.
    let text = hybrid_crossbow_text();
    let crossbow = parse(&text);
    let own = key(&crossbow);
    assert!(has(&own, "prefix-increased-physical-damage", 5), "{own:?}");
    assert!(
        has(&own, "prefix-increased-physical-damage-2", 6),
        "{own:?}"
    );

    // Positive control: each modifier on its own line reads unchanged.
    let separate = tooltip(&text, false);
    assert_eq!(
        classify(&read_of(&[&separate]), &crossbow),
        ReadKind::Unchanged
    );

    let summed = summed_tooltip(
        &text,
        "92% increased Physical Damage",
        "28% increased Physical Damage",
        "120% increased Physical Damage",
    );
    assert!(summed.lines.contains(&"+55 to Accuracy Rating".to_string()));
    // The same lines, read as an item of their own, are a different item:
    // the summed line is the plain prefix's tier 4, the Accuracy line the
    // Accuracy prefix's tier 9.
    let read = classify(&read_of(&[&summed]), &crossbow);
    assert_eq!(
        read,
        ReadKind::Unreadable(Unreadable::Ambiguous),
        "summed line read as {read:?}"
    );

    // A sum past every plain tier (154 + 28) is unreadable too. Not by the
    // hybrid guard: no tier of the plain modifier holds 182, so the line
    // reads as no modifier at all.
    let high = text.replace(
        "{ Prefix Modifier \"Vicious\" (Tier: 5) — Damage, Physical, Attack }\n92(85-109)%",
        "{ Prefix Modifier \"Cruel\" (Tier: 3) — Damage, Physical, Attack }\n154(135-154)%",
    );
    assert_ne!(high, text);
    let high_item = parse(&high);
    let summed = summed_tooltip(
        &high,
        "154% increased Physical Damage",
        "28% increased Physical Damage",
        "182% increased Physical Damage",
    );
    let read = classify(&read_of(&[&summed]), &high_item);
    assert!(
        matches!(read, ReadKind::Unreadable(_)),
        "summed line read as {read:?}"
    );
}

#[test]
fn a_held_plain_pair_with_a_hybrids_lines_reads_as_a_change() {
    // The crossbow with the Reaver's hybrid swapped for a plain Accuracy
    // prefix: it holds plain %Physical (tier 5) and plain Accuracy (tier 8),
    // the two lines of the Physical Damage and Accuracy hybrid, and no
    // modifier shares a line with another.
    let reavers = "{ Prefix Modifier \"Reaver's\" (Tier: 6) — Damage, Physical, Attack }\n28(25-34)% increased Physical Damage\n+55(47-72) to Accuracy Rating\n";
    let focused =
        "{ Prefix Modifier \"Focused\" (Tier: 8) — Attack }\n+70(61-84) to Accuracy Rating\n";
    let calamity = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
    let text = hybrid_crossbow_text();
    assert!(text.contains(reavers) && text.contains(calamity));
    let after = text.replace(reavers, focused);
    let before = after.replace(calamity, "");
    let prior = parse(&before);
    let own = key(&prior);
    assert!(has(&own, "prefix-increased-physical-damage", 5), "{own:?}");
    assert!(has(&own, "prefix-to-accuracy-rating", 8), "{own:?}");
    assert!(prior.modifiers.iter().all(|m| m.lines.len() == 1));

    // The step adds "of Calamity": both carriers are held by the item before
    // it, so no summed hybrid line can hide in the read, which is the
    // change it is in either form.
    for alt in [false, true] {
        let read = changed(classify(&read_of(&[&tooltip(&after, alt)]), &prior));
        assert_eq!(key(&read), key(&parse(&after)), "alt={alt}");
        assert!(
            has(&key(&read), "suffix-increased-critical-hit-chance", 3),
            "alt={alt}"
        );
    }
}

#[test]
fn unchanged_item_reads_as_unchanged() {
    for name in ["01-start", "02-chaos-fire", "08-whittle-lightning"] {
        let item = ring(name);
        for alt in [false, true] {
            let tip = tooltip(&ring_text(name), alt);
            assert_eq!(
                classify(&read_of(&[&tip]), &item),
                ReadKind::Unchanged,
                "{name} alt={alt}"
            );
        }
    }
    // Ids, tiers and rarity decide, not the desecrated mark: the whittled
    // ring after 05's reveal reads the same.
    let tip = tooltip(&ring_text("08-whittle-lightning"), false);
    assert_eq!(
        classify(&read_of(&[&tip]), &ring("05-revealed-lightning")),
        ReadKind::Unchanged
    );
}

#[test]
fn an_item_whose_key_does_not_join_never_reads_as_a_change() {
    // The start ring with its Strength suffix swapped for one the data does
    // not hold: the item has no key, so no read can say it changed.
    let unknown = parse(&start_with_suffix(
        "{ Suffix Modifier \"of Nowhere\" (Tier: 5) — Attribute }\n+18(17-20) to Nonsense",
    ));
    assert!(!unknown.has_unrevealed() && !unknown.has_fractured());
    assert_eq!(item_key(&unknown), None);
    for after in ["01-start", "02-chaos-fire"] {
        for alt in [false, true] {
            let tip = tooltip(&ring_text(after), alt);
            assert_eq!(
                classify(&read_of(&[&tip]), &unknown),
                ReadKind::Unreadable(Unreadable::UnknownModifier),
                "{after} alt={alt}"
            );
        }
    }
    // Positive control: the same reads against the start ring itself.
    let start = ring("01-start");
    let tip = tooltip(&ring_text("01-start"), false);
    assert_eq!(classify(&read_of(&[&tip]), &start), ReadKind::Unchanged);
    let tip = tooltip(&ring_text("02-chaos-fire"), false);
    assert_eq!(
        key(&changed(classify(&read_of(&[&tip]), &start))),
        key(&ring("02-chaos-fire"))
    );
}

#[test]
fn another_base_reads_as_another_item() {
    let start = ring("01-start");
    let ruby = tooltip(&ring_text("01-start"), false).replace("Amethyst Ring", "Ruby Ring");
    assert_eq!(classify(&read_of(&[&ruby]), &start), ReadKind::AnotherItem);

    let orb = TooltipBox::from_text(
        &["Exalted Orb"],
        &[
            "Stack Size: 3/20",
            "Augments a Rare item with a new random modifier",
        ],
        Some(Rarity::Other("Currency".into())),
    );
    let currency = TooltipRead::Boxes(vec![orb.clone()]);
    assert_eq!(classify(&currency, &start), ReadKind::AnotherItem);

    // Beside another item's tooltip, the item's own is read.
    let fire = tooltip(&ring_text("02-chaos-fire"), false);
    let both = TooltipRead::Boxes(vec![orb, fire.boxed()]);
    let read = changed(classify(&both, &start));
    assert_eq!(key(&read), key(&ring("02-chaos-fire")));

    // Two tooltips that both carry the base: which is the item is not known.
    let two = read_of(&[&fire, &tooltip(&ring_text("01-start"), false)]);
    assert_eq!(
        classify(&two, &start),
        ReadKind::Unreadable(Unreadable::SeveralTooltips)
    );

    // An item with no base type cannot be matched at all.
    let mut no_base = start.clone();
    no_base.base_type = None;
    assert_eq!(
        classify(&read_of(&[&fire]), &no_base),
        ReadKind::Unreadable(Unreadable::NoBaseType)
    );

    // No tooltip, a black copy and the overlay are their own answers.
    assert_eq!(
        classify(&TooltipRead::NoTooltip, &start),
        ReadKind::NoTooltip
    );
    assert_eq!(classify(&TooltipRead::Black, &start), ReadKind::NoTooltip);
    assert_eq!(classify(&TooltipRead::Covered, &start), ReadKind::Covered);
}

#[test]
fn an_unaccounted_line_makes_the_read_unreadable() {
    let start = ring("01-start");
    let fire = tooltip(&ring_text("02-chaos-fire"), false);
    assert!(matches!(
        classify(&read_of(&[&fire]), &start),
        ReadKind::Changed(_)
    ));

    let mut junk = fire.clone();
    junk.lines.push("Grants Skill: Level 5 Fireball".into());
    assert_eq!(
        classify(&read_of(&[&junk]), &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );

    // A known template with a value no tier holds is not accounted for.
    let too_high = fire
        .clone()
        .replace("+33% to Fire Resistance", "+80% to Fire Resistance");
    assert_eq!(
        classify(&read_of(&[&too_high]), &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );

    // A cut tooltip is never trusted.
    let mut cut = fire.boxed();
    cut.touches_edge = true;
    assert_eq!(
        classify(&TooltipRead::Boxes(vec![cut]), &start),
        ReadKind::Unreadable(Unreadable::Cut)
    );

    // A missing implicit line is not taken for a lost modifier.
    let mut no_implicit = fire;
    no_implicit.lines.retain(|l| l != "+7% to Chaos Resistance");
    assert_eq!(
        classify(&read_of(&[&no_implicit]), &start),
        ReadKind::Unreadable(Unreadable::MissingLine)
    );
}

#[test]
fn an_ambiguous_tier_makes_the_read_unreadable() {
    let start = ring("01-start");
    let base = tooltip(&ring_text("01-start"), false);
    // 11 to 20 lies in both tier 2 (10-15 to 18-26) and tier 3 (7-11 to
    // 14-20).
    let both = base.clone().replace(
        "+95 to maximum Mana",
        "Adds 11 to 20 Physical Damage to Attacks",
    );
    assert_eq!(
        classify(&read_of(&[&both]), &start),
        ReadKind::Unreadable(Unreadable::AmbiguousTier)
    );
    // 16 to 30 lies in tier 1 alone.
    let one = base.replace(
        "+95 to maximum Mana",
        "Adds 16 to 30 Physical Damage to Attacks",
    );
    let read = changed(classify(&read_of(&[&one]), &start));
    assert!(has(
        &key(&read),
        "prefix-adds-to-physical-damage-to-attacks",
        1
    ));
}

#[test]
fn rarity_is_read_or_the_read_is_unreadable() {
    let start = ring("01-start");
    let fire = tooltip(&ring_text("02-chaos-fire"), false);

    // No colour read.
    let mut unknown = fire.boxed();
    unknown.rarity = None;
    assert_eq!(
        classify(&TooltipRead::Boxes(vec![unknown]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A rare's colour with one name line.
    let mut one_line = fire.clone();
    one_line.name_lines.remove(0);
    assert_eq!(
        classify(&read_of(&[&one_line]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A magic item: one name line holding the base, one prefix, one suffix.
    let magic = Tip {
        rarity: Rarity::Magic,
        name_lines: vec!["Gentian Amethyst Ring of the Volcano".into()],
        lines: fire.lines.clone(),
    };
    let read = changed(classify(&read_of(&[&magic]), &start));
    assert_eq!(read.rarity, Rarity::Magic);
    assert_eq!(key(&read).rarity, Rarity::Magic);
    assert_eq!(key(&read).mods, key(&ring("02-chaos-fire")).mods);

    // A magic item with two suffixes, a normal item with a modifier: not
    // what the colour says.
    let mut two_suffixes = magic.clone();
    two_suffixes.lines.push("+32% to Cold Resistance".into());
    assert_eq!(
        classify(&read_of(&[&two_suffixes]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );
    let normal_with_mods = Tip {
        rarity: Rarity::Normal,
        name_lines: vec!["Amethyst Ring".into()],
        lines: fire.lines.clone(),
    };
    assert_eq!(
        classify(&read_of(&[&normal_with_mods]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A normal item with no explicit modifier reads as normal.
    let normal = Tip {
        rarity: Rarity::Normal,
        name_lines: vec!["Amethyst Ring".into()],
        lines: fire.lines[..3].to_vec(),
    };
    let read = changed(classify(&read_of(&[&normal]), &start));
    assert_eq!(read.rarity, Rarity::Normal);
    assert!(key(&read).mods.is_empty());
}

#[test]
fn the_read_item_joins_to_the_read_mods() {
    let start = ring("01-start");
    let after = ring("02-chaos-fire");
    let tip = tooltip(&ring_text("02-chaos-fire"), false);
    let read = changed(classify(&read_of(&[&tip]), &start));

    let joined = ch_data::join(&read);
    assert_eq!(joined.variant, Ok("all".to_string()));
    let mut ids: Vec<(String, u32)> = joined
        .mods
        .iter()
        .map(|m| {
            let found = m.matched().expect("every read modifier joins");
            (found.mod_id.clone(), found.tier)
        })
        .collect();
    ids.sort();
    assert_eq!(ids, key(&after).mods);

    // Every other field is the step's item's.
    assert_eq!(read.rarity, Rarity::Rare);
    assert_eq!(read.base_type, start.base_type);
    assert_eq!(read.name, start.name);
    assert_eq!(read.item_level, start.item_level);
    assert_eq!(read.requirements, start.requirements);
    let implicit = |item: &Item| {
        item.modifiers
            .iter()
            .filter(|m| m.kind == ModKind::Implicit)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(implicit(&read), implicit(&start));

    // The lines are the data's templates with the read values.
    let texts: Vec<&str> = read
        .modifiers
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Prefix | ModKind::Suffix))
        .flat_map(|m| m.lines.iter().map(|l| l.text.as_str()))
        .collect();
    assert_eq!(texts, ["+95 to maximum Mana", "+33% to Fire Resistance"]);
}

#[test]
fn measured_tooltip_lines_are_accounted_for() {
    // What the owner's screenshots show besides the item text (2026-10-29):
    // the class above the requirements, and the key hints the game draws
    // over the box, OCR spacing their small letters.
    let start = ring("01-start");
    let mut tip = tooltip(&ring_text("01-start"), false);
    tip.lines.insert(0, "RING".to_string());
    tip.lines.push("ALT INSPECT".to_string());
    tip.lines.push("P R t C E CHEC K".to_string());
    assert_eq!(classify(&read_of(&[&tip]), &start), ReadKind::Unchanged);

    // A line that only looks like a hint is still unaccounted for.
    let mut odd = tip.clone();
    odd.lines.push("ALT INSPECTION OF RINGS".to_string());
    assert_eq!(
        classify(&read_of(&[&odd]), &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );

    // The note under an unrevealed modifier, whose own line OCR does not
    // read: never read as the item without it.
    let mut veiled = tip.clone();
    veiled
        .lines
        .push("TAKE THIS ITEM TO THE WELL OF SOULS TO REVEAL THE DESECRATED MODIFIER".to_string());
    assert_eq!(
        classify(&read_of(&[&veiled]), &start),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
    // Nor is an item that has one, whatever its tooltip shows.
    let plain = tooltip(&ring_text("04-desecrated"), false);
    assert_eq!(
        classify(&read_of(&[&plain]), &ring("04-desecrated")),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
}

#[test]
fn a_belt_with_charm_slots_and_a_flask_implicit_reads_unchanged() {
    // A rare belt of the shape Live 1 could not read (2026-10-29): a charm
    // slot block, a requirement, a flask implicit, two prefixes and a
    // suffix. Its name and values are its own.
    let text = "Item Class: Belts\n\
        Rarity: Rare\n\
        Bramble Clasp\n\
        Utility Belt\n\
        --------\n\
        Charm Slots: 1\n\
        --------\n\
        Requires: Level 55\n\
        --------\n\
        Item Level: 79\n\
        --------\n\
        { Implicit Modifier }\n\
        20% of Flask Recovery applied Instantly\n\
        --------\n\
        { Prefix Modifier \"Virile\" (Tier: 3) — Life }\n\
        +131(120-139) to maximum Life\n\
        { Prefix Modifier \"Cobalt\" (Tier: 8) — Mana }\n\
        +19(15-24) to maximum Mana\n\
        { Suffix Modifier \"of the Goliath\" (Tier: 4) — Attribute }\n\
        +26(25-27) to Strength\n";
    let belt = parse(text);
    let k = key(&belt);
    assert!(has(&k, "prefix-to-maximum-life", 3), "{k:?}");
    assert!(has(&k, "prefix-to-maximum-mana", 8), "{k:?}");
    assert!(has(&k, "suffix-to-strength", 4), "{k:?}");

    // The plain tooltip names the class above the charm slots, as the shot
    // shows it.
    let mut tip = tooltip(text, false);
    tip.lines.insert(0, "BELT".to_string());
    assert_eq!(classify(&read_of(&[&tip]), &belt), ReadKind::Unchanged);
    assert_eq!(
        classify(&read_of(&[&tooltip(text, true)]), &belt),
        ReadKind::Unchanged
    );

    // Shot 13's requirement line as OCR read it over the stash (measured,
    // 2026-10-29): its first word split in two and mangled, the colon, the
    // level and its value intact. The part after the colon says what it is.
    let mangled = tip
        .clone()
        .replace("Requires: Level 55", "RQUEl S: LEVEL 55");
    assert_eq!(classify(&read_of(&[&mangled]), &belt), ReadKind::Unchanged);
    let with_attributes = tip
        .clone()
        .replace("Requires: Level 55", "RQUEl S: Level 55, 40 Str, 12 Int");
    assert_eq!(
        classify(&read_of(&[&with_attributes]), &belt),
        ReadKind::Unchanged
    );
    // Without the colon, or with more than a level and attributes after it,
    // the line is still unaccounted for.
    for odd in [
        "RQUEl S LEVEL 55",
        "RQUEl S: LEVEL 55 of all Spell Skills",
        "RQUEl S: 55",
    ] {
        let line = tip.clone().replace("Requires: Level 55", odd);
        assert_eq!(
            classify(&read_of(&[&line]), &belt),
            ReadKind::Unreadable(Unreadable::UnaccountedLine),
            "{odd}"
        );
    }

    // Negative control: one more Strength reads as the next tier up, a change.
    let stronger = tip.clone().replace("+26 to Strength", "+31 to Strength");
    let read = changed(classify(&read_of(&[&stronger]), &belt));
    assert!(has(&key(&read), "suffix-to-strength", 2));
}

/// A belt that rolled before 1.0 moved the tiers: its life prefix keeps its
/// name, and its value lies outside that tier's range now.
fn belt_with_life(name: &str, tier: u32, life: u32) -> String {
    format!(
        "Item Class: Belts\n\
        Rarity: Rare\n\
        Bramble Clasp\n\
        Utility Belt\n\
        --------\n\
        Item Level: 79\n\
        --------\n\
        {{ Prefix Modifier \"{name}\" (Tier: {tier}) — Life }}\n\
        +{life} to maximum Life\n\
        {{ Suffix Modifier \"of the Goliath\" (Tier: 4) — Attribute }}\n\
        +26(25-27) to Strength\n"
    )
}

#[test]
fn a_held_roll_outside_its_tiers_range_reads_unchanged() {
    // 107 lies in another tier's range (tier 4 since 1.0), 500 in none.
    for life in [107, 500] {
        let text = belt_with_life("Virile", 3, life);
        let belt = parse(&text);
        assert!(has(&key(&belt), "prefix-to-maximum-life", 3), "{life}");
        assert_eq!(
            classify(&read_of(&[&tooltip(&text, false)]), &belt),
            ReadKind::Unchanged,
            "{life}"
        );
    }
}

#[test]
fn a_new_roll_beside_a_held_one_outside_its_range_is_still_told() {
    let text = belt_with_life("Virile", 3, 107);
    let belt = parse(&text);
    let tip = |life: &str| tooltip(&text, false).replace("+107 to maximum Life", life);
    // One point off the held value: the value alone gives the tier.
    let read = changed(classify(&read_of(&[&tip("+108 to maximum Life")]), &belt));
    assert!(has(&key(&read), "prefix-to-maximum-life", 4));
    // A value the item does not hold and no tier has accounts for nothing.
    assert_eq!(
        classify(&read_of(&[&tip("+500 to maximum Life")]), &belt),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );
}

/// The owner's body armour after a desecration was revealed (2026-12-21,
/// constructed from their advanced copy in `ch-item`'s
/// `fixtures/constructed/`): a plain `#% increased Armour` prefix held from
/// before the step, a revealed desecrated `+# to maximum Life` prefix, and
/// two suffixes, one crafted.
fn revealed_armour_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ch-item/fixtures/constructed/body-armours-rare-revealed-desecrated.txt"
    );
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

const ATHLETES: &str = "{ Desecrated Prefix Modifier \"Athlete's\" (Tier: 5) — Life }\n+153(140-159) to maximum Life\n";

#[test]
fn a_revealed_desecrated_life_prefix_beside_a_held_armour_prefix_reads() {
    // Body armours roll the hybrid `#% increased Armour` with `+# to
    // maximum Life` (at most 42% and +49). The held 105% cannot carry a sum
    // (its value is unchanged) and no hybrid tier holds 105%, so the new
    // Life line is the plain modifier: the read is the revealed item, not
    // "the lines read more than one way".
    let after_text = revealed_armour_text();
    assert!(after_text.contains(ATHLETES));
    let after = parse(&after_text);
    let before = parse(&after_text.replace(ATHLETES, ""));
    for alt in [false, true] {
        let tip = tooltip(&after_text, alt);
        let read = changed(classify(&read_of(&[&tip]), &before));
        assert_eq!(key(&read), key(&after), "alt {alt}");
        assert_eq!(read.modifiers.iter().filter(|m| m.unrevealed).count(), 0);
        if alt {
            // The Alt form's header says the Life prefix is desecrated.
            let life = read
                .modifiers
                .iter()
                .find(|m| m.lines.iter().any(|l| l.template == "+# to maximum Life"))
                .expect("the Life prefix");
            assert!(life.desecrated, "{life:?}");
        }
    }
    // The revealed item itself reads unchanged.
    let tip = tooltip(&after_text, false);
    assert_eq!(classify(&read_of(&[&tip]), &after), ReadKind::Unchanged);
}

#[test]
fn a_held_armour_prefix_inside_the_hybrids_range_still_refuses_a_new_life_line() {
    // The control: a held `Layered` 40% Armour lies inside the hybrid's top
    // tier (39-42%), so it and a new Life line may be that one hybrid in
    // place of the plain prefix: still refused.
    let after_text = revealed_armour_text().replace(
        "{ Prefix Modifier \"Impenetrable\" (Tier: 1) — Armour }\n105(101-110)% increased Armour",
        "{ Prefix Modifier \"Layered\" (Tier: 7) — Armour }\n40(27-42)% increased Armour",
    );
    assert!(after_text.contains("Layered"));
    let before = parse(&after_text.replace(ATHLETES, ""));
    let tip = tooltip(&after_text, false);
    assert_eq!(
        classify(&read_of(&[&tip]), &before),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

/// The owner's body armour whose one prefix is the hybrid `#% increased
/// Evasion Rating` with `+# to maximum Life` (2026-12-22, constructed from
/// their advanced copy in `ch-item`'s `fixtures/constructed/`), its values
/// inside the plain modifiers' ranges too.
fn evasion_life_armour_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ch-item/fixtures/constructed/body-armours-rare-hybrid-evasion-life.txt"
    );
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

const STAGS: &str = "{ Prefix Modifier \"Stag's\" (Tier: 1) — Life, Evasion }\n41(39-42)% increased Evasion Rating\n+42(42-49) to maximum Life\n";
const POLAR_BEAR: &str = "{ Crafted Suffix Modifier \"of the Polar Bear\" (Tier: 3) — Elemental, Cold, Resistance }\n+32(31-35)% to Cold Resistance";

#[test]
fn a_held_hybrid_whose_lines_fit_two_plain_modifiers_reads_unchanged() {
    let text = evasion_life_armour_text();
    let item = parse(&text);
    for alt in [false, true] {
        let tip = tooltip(&text, alt);
        assert_eq!(
            classify(&read_of(&[&tip]), &item),
            ReadKind::Unchanged,
            "alt {alt}"
        );
    }
}

#[test]
fn a_step_beside_a_held_hybrid_reads_as_that_steps_change() {
    // The step that added the Cold Resistance suffix.
    let text = evasion_life_armour_text();
    assert!(text.contains(POLAR_BEAR));
    let before = parse(&text.replace(POLAR_BEAR, ""));
    let read = changed(classify(&read_of(&[&tooltip(&text, false)]), &before));
    assert_eq!(key(&read), key(&parse(&text)));
}

#[test]
fn a_hybrids_lines_the_item_does_not_hold_as_that_hybrid_stay_ambiguous() {
    let text = evasion_life_armour_text();
    assert!(text.contains(STAGS));
    let tip = tooltip(&text, false);
    let plain_evasion =
        "{ Prefix Modifier \"Plain\" (Tier: 7) — Evasion }\n41(27-42)% increased Evasion Rating\n";
    for (what, before) in [
        // One step may land the hybrid, another the two plain prefixes.
        ("no prefix", text.replace(STAGS, "")),
        // The hybrid with another value is not the one held.
        ("another value", text.replace("+42(42-49)", "+45(42-49)")),
        // The hybrid beside a plain prefix with one of its lines: that
        // prefix removed, or the hybrid swapped for a plain Life prefix.
        (
            "a held plain part",
            text.replace(STAGS, &format!("{STAGS}{plain_evasion}")),
        ),
    ] {
        assert_eq!(
            classify(&read_of(&[&tip]), &parse(&before)),
            ReadKind::Unreadable(Unreadable::Ambiguous),
            "{what}"
        );
    }
}

/// A step that can add at most `adds` modifiers and remove at most
/// `removes`.
fn at_most(adds: usize, removes: usize) -> StepChange {
    StepChange {
        most: Some(MostChange { adds, removes }),
        ..StepChange::default()
    }
}

/// A step that leaves a Forgemark or Bloodmark, or forges one.
const MARKS_OR_FORGES: StepChange = StepChange {
    most: None,
    marks_or_forges: true,
};

/// A plain Evasion prefix with the value of the hybrid's Evasion line.
const PLAIN_EVASION: &str =
    "{ Prefix Modifier \"Plain\" (Tier: 7) — Evasion }\n41(27-42)% increased Evasion Rating\n";

#[test]
fn a_step_that_adds_one_modifier_settles_a_newly_landed_hybrid() {
    let text = evasion_life_armour_text();
    let before = parse(&text.replace(STAGS, ""));
    let read = read_of(&[&tooltip(&text, false)]);
    // The two plain prefixes would take two adds: told nothing, both
    // readings stand.
    assert_eq!(
        classify(&read, &before),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // An add, and a swap that may take another modifier.
    for step in [at_most(1, 0), at_most(1, 1)] {
        let after = changed(classify_step(&read, &before, step));
        assert_eq!(key(&after), key(&parse(&text)), "{step:?}");
        assert!(
            after
                .modifiers
                .iter()
                .any(|m| m.kind == ModKind::Prefix && m.lines.len() == 2),
            "{step:?}"
        );
    }
    // Values count: a held hybrid with another value is removed for the read
    // one to be there, which a swap can do and an add cannot. The same
    // hybrid at the same tier is the same item to the guide.
    let other_value = parse(&text.replace("+42(42-49)", "+45(42-49)"));
    assert_eq!(
        classify_step(&read, &other_value, at_most(1, 0)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    assert_eq!(
        classify_step(&read, &other_value, at_most(1, 1)),
        ReadKind::Unchanged
    );
}

#[test]
fn a_step_that_can_add_two_keeps_a_newly_landed_hybrid_ambiguous() {
    let text = evasion_life_armour_text();
    let before = parse(&text.replace(STAGS, ""));
    let read = read_of(&[&tooltip(&text, false)]);
    assert_eq!(
        classify_step(&read, &before, at_most(2, 0)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // Nor does a step that can produce neither reading settle one.
    assert_eq!(
        classify_step(&read, &before, at_most(0, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

#[test]
fn a_bound_both_readings_fit_stays_ambiguous() {
    // A swap on an item that holds the plain Evasion prefix: it may add a
    // plain Life prefix, or take the Evasion prefix and land the hybrid.
    let text = evasion_life_armour_text();
    let before = parse(&text.replace(STAGS, PLAIN_EVASION));
    let read = read_of(&[&tooltip(&text, false)]);
    assert_eq!(
        classify_step(&read, &before, at_most(1, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // A step that takes a held hybrid with another value and may add two:
    // the read hybrid, or the two plain prefixes. Either alone would be
    // trusted, so neither is preferred for changing less.
    let other_value = parse(&text.replace("+42(42-49)", "+45(42-49)"));
    assert_eq!(
        classify_step(&read, &other_value, at_most(2, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

#[test]
fn a_bound_does_not_lift_the_summed_line_refusals() {
    // The bound leaves one reading, the plain Life prefix beside the held
    // plain Evasion, but two modifiers carrying the hybrid's two lines are
    // still not trusted.
    let armour = evasion_life_armour_text();
    let before = parse(&armour.replace(STAGS, PLAIN_EVASION));
    assert_eq!(
        classify_step(
            &read_of(&[&tooltip(&armour, false)]),
            &before,
            at_most(1, 0)
        ),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );

    // The crossbow's plain and hybrid Physical Damage shown as one sum, read
    // against the item that holds both and the item before the hybrid.
    let text = hybrid_crossbow_text();
    let reavers = "{ Prefix Modifier \"Reaver's\" (Tier: 6) — Damage, Physical, Attack }\n28(25-34)% increased Physical Damage\n+55(47-72) to Accuracy Rating\n";
    assert!(text.contains(reavers));
    let summed = read_of(&[&summed_tooltip(
        &text,
        "92% increased Physical Damage",
        "28% increased Physical Damage",
        "120% increased Physical Damage",
    )]);
    for before in [parse(&text), parse(&text.replace(reavers, ""))] {
        for step in [at_most(1, 0), at_most(1, 1), at_most(2, 1), at_most(0, 0)] {
            assert_eq!(
                classify_step(&summed, &before, step),
                ReadKind::Unreadable(Unreadable::Ambiguous),
                "{step:?}"
            );
        }
    }

    // An item two of whose modifiers share a line reads unchanged or not at
    // all, a plain removal told as one included.
    let calamity = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
    assert!(text.contains(calamity));
    let removed = read_of(&[&tooltip(&text.replace(calamity, ""), false)]);
    assert_eq!(
        classify_step(&removed, &parse(&text), at_most(0, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );

    // Nor any other reason: a tier that cannot be told stays untold.
    let start = ring("01-start");
    let two_tiers = tooltip(&ring_text("01-start"), false).replace(
        "+95 to maximum Mana",
        "Adds 11 to 20 Physical Damage to Attacks",
    );
    assert_eq!(
        classify_step(&read_of(&[&two_tiers]), &start, at_most(1, 1)),
        ReadKind::Unreadable(Unreadable::AmbiguousTier)
    );
    // And it adds none: a tooltip with one reading is that reading.
    let fire = read_of(&[&tooltip(&ring_text("02-chaos-fire"), false)]);
    assert_eq!(
        classify_step(&fire, &start, at_most(0, 0)),
        classify(&fire, &start)
    );
}

/// One of `ch-item`'s real amulets: the one with a Bloodmark, or the same
/// one forged.
fn real_amulet_text(name: &str) -> String {
    let path = format!(
        "{}/../ch-item/fixtures/real/amulets-magic-{name}-advanced.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

const BLOODMARK: &str =
    "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value";

#[test]
fn an_item_with_a_bloodmark_is_unreadable_on_hover() {
    let text = real_amulet_text("bloodmark");
    assert!(text.contains(BLOODMARK));
    let without = text.replace(BLOODMARK, "");
    let marked = parse(&text);
    assert!(marked.has_bench_mark());
    // Whether the tooltip shows the Bloodmark as the copy does, or OCR reads
    // nothing of it, and whatever is known of the step.
    for shown in [&text, &without] {
        for alt in [false, true] {
            let read = read_of(&[&tooltip(shown, alt)]);
            for step in [StepChange::default(), at_most(1, 1), MARKS_OR_FORGES] {
                assert_eq!(
                    classify_step(&read, &marked, step),
                    ReadKind::Unreadable(Unreadable::NotEstablished),
                    "alt {alt}, {step:?}"
                );
            }
        }
    }
    // Positive control: the same amulet without it reads.
    assert_eq!(
        classify(&read_of(&[&tooltip(&without, false)]), &parse(&without)),
        ReadKind::Unchanged
    );
}

/// The start ring, a mark of `line` in its suffix's place, unreadable on
/// hover however its tooltip draws the mark; and the same ring without it,
/// which reads.
fn assert_a_mark_is_unreadable(line: &str) -> Item {
    let mark = format!("{{ Suffix Modifier \"\" (Tier: 1) }}\n{line}");
    let text = start_with_suffix(&mark);
    let without = start_with_suffix("");
    let marked = parse(&text);
    assert!(marked.has_bench_mark(), "{line}");
    for shown in [&text, &without] {
        for alt in [false, true] {
            let read = read_of(&[&tooltip(shown, alt)]);
            for step in [StepChange::default(), at_most(1, 1), MARKS_OR_FORGES] {
                assert_eq!(
                    classify_step(&read, &marked, step),
                    ReadKind::Unreadable(Unreadable::NotEstablished),
                    "{line}: alt {alt}, {step:?}"
                );
            }
        }
    }
    assert_eq!(
        classify(&read_of(&[&tooltip(&without, false)]), &parse(&without)),
        ReadKind::Unchanged
    );
    marked
}

/// Every grade, the owner's own copy of a plain and an Upgrading one among
/// them; the words the player reads name a Forgemark.
#[test]
fn an_item_with_a_forgemark_is_unreadable_on_hover() {
    for grade in ["", "Greater ", "Perfect ", "Upgrading "] {
        let marked = assert_a_mark_is_unreadable(&format!("{grade}Forgemark — Unscalable Value"));
        assert!(marked.modifiers.iter().any(|m| m.forgemark.is_some()), "{grade}");
    }
    let path = format!(
        "{}/../ch-item/fixtures/real/two-hand-swords-magic-forgemarks-advanced.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let sword = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    assert_eq!(
        classify(&read_of(&[&tooltip(&sword, false)]), &parse(&sword)),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
    assert!(Unreadable::NotEstablished.as_str().contains("a Forgemark"));
}

/// A mark in a wording the item reader does not know is a mark all the same.
#[test]
fn an_item_with_an_unknown_mark_is_unreadable_on_hover() {
    let marked = assert_a_mark_is_unreadable("Grand Forgemark — Unscalable Value");
    assert_eq!(marked.unknown_marks().count(), 1);
    assert!(Unreadable::NotEstablished.as_str().contains("a mark in an unknown wording"));
}

#[test]
fn a_read_after_a_mark_or_forge_step_is_never_a_change() {
    let start = ring("01-start");
    // What the tooltip draws for a mark is not established: OCR may read
    // the marked suffix as gone, or a line of the mark's own.
    let gone = read_of(&[&tooltip(&start_with_suffix(""), false)]);
    let mut drawn = tooltip(&start_with_suffix(""), false);
    drawn.lines.push("Bloodmarked by Rithva".to_string());
    let drawn = read_of(&[&drawn]);
    let other = read_of(&[&tooltip(&ring_text("02-chaos-fire"), false)]);
    // Without the step's word the first is a change, the second a line
    // nothing accounts for.
    assert!(matches!(classify(&gone, &start), ReadKind::Changed(_)));
    assert_eq!(
        classify(&drawn, &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );
    for read in [&gone, &drawn, &other] {
        for step in [
            MARKS_OR_FORGES,
            StepChange {
                marks_or_forges: true,
                ..at_most(1, 1)
            },
        ] {
            assert_eq!(
                classify_step(read, &start, step),
                ReadKind::Unreadable(Unreadable::NotEstablished),
                "{step:?}"
            );
        }
    }
    // The item before the step still reads unchanged, and what is no read of
    // the item is what it was.
    let same = read_of(&[&tooltip(&ring_text("01-start"), false)]);
    assert_eq!(
        classify_step(&same, &start, MARKS_OR_FORGES),
        ReadKind::Unchanged
    );
    let ruby = tooltip(&ring_text("01-start"), false).replace("Amethyst Ring", "Ruby Ring");
    for (read, kind) in [
        (TooltipRead::NoTooltip, ReadKind::NoTooltip),
        (TooltipRead::Covered, ReadKind::Covered),
        (read_of(&[&ruby]), ReadKind::AnotherItem),
    ] {
        assert_eq!(classify_step(&read, &start, MARKS_OR_FORGES), kind);
    }
    // The forge, on the owner's amulet.
    let forged = read_of(&[&tooltip(&real_amulet_text("bloodforged"), false)]);
    assert_eq!(
        classify_step(
            &forged,
            &parse(&real_amulet_text("bloodmark")),
            MARKS_OR_FORGES
        ),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
}

/// The game may spell a line with other letter case than the data
/// (`Cooldown Uses`, `Cooldown uses`): the copy, the tooltip and the data
/// may each differ, and the item is still itself.
#[test]
fn a_trap_line_reads_in_either_letter_case() {
    const ID: &str = "desecrated-prefix-skills-which-throw-traps-have-cooldown-uses";
    let trap = |uses: &str| {
        format!(
            "Item Class: Traps\nRarity: Rare\nGale Snare\nConduit Trap\n--------\n\
             Item Level: 82\n--------\n\
             {{ Desecrated Prefix Modifier \"Kurgal's\" (Tier: 1) }}\n\
             Skills which Throw Traps have +1 Cooldown {uses}\n\
             {{ Suffix Modifier \"of the Lamprey\" (Tier: 2) — Life, Physical, Attack }}\n\
             Leeches 8.4(8-8.9)% of Physical Damage as Life\n"
        )
    };
    for copied in ["Uses", "uses"] {
        let held = parse(&trap(copied));
        assert!(has(&key(&held), ID, 1), "{copied}");
        for shown in ["Uses", "uses"] {
            for alt in [false, true] {
                let tip = tooltip(&trap(shown), alt);
                assert_eq!(
                    classify(&read_of(&[&tip]), &held),
                    ReadKind::Unchanged,
                    "{copied} {shown} {alt}"
                );
            }
        }
    }
}

/// The owner's gloves (2026-12-26), as copied after the essence step.
const VAAL_MITTS: &str = "Item Class: Gloves
Rarity: Rare
Storm Vise
Vaal Mitts
--------
Quality: +20% (augmented)
Armour: 440 (augmented)
--------
Requires: Level 75, 94 Str
--------
Sockets: S 
--------
Item Level: 81
--------
{ Prefix Modifier \"Encased\" (Tier: 1) — Armour }
+188(160-190) to Armour
{ Crafted Prefix Modifier \"Rotund\" (Tier: 3) — Life }
+107(100-119) to maximum Life
{ Suffix Modifier \"of Dueling\" (Tier: 1) — Attack }
+2 to Level of all Melee Skills
";

/// `text` without its quality line and its sockets section.
fn without_quality_and_sockets(text: &str) -> String {
    let out = text
        .replace("Quality: +20% (augmented)\n", "")
        .replace("Sockets: S \n--------\n", "");
    assert!(!out.contains("Quality") && !out.contains("Sockets"));
    out
}

#[test]
fn quality_and_a_socket_added_during_the_craft_are_accounted_for() {
    let grabbed = without_quality_and_sockets(VAAL_MITTS);
    let life = "{ Crafted Prefix Modifier \"Rotund\" (Tier: 3) — Life }\n+107(100-119) to maximum Life\n";
    assert!(grabbed.contains(life));
    for alt in [false, true] {
        let tip = tooltip(VAAL_MITTS, alt);
        assert!(tip.lines.iter().any(|l| l.starts_with("Quality")));
        // Positive control: grabbed with the quality and the socket on it.
        assert_eq!(
            classify(&read_of(&[&tip]), &parse(VAAL_MITTS)),
            ReadKind::Unchanged
        );
        // Grabbed before they were added: the same modifiers, and the
        // essence's one still read as the change.
        assert_eq!(
            classify(&read_of(&[&tip]), &parse(&grabbed)),
            ReadKind::Unchanged
        );
        let read = changed(classify(
            &read_of(&[&tip]),
            &parse(&grabbed.replace(life, "")),
        ));
        assert_eq!(key(&read), key(&parse(VAAL_MITTS)));
    }
}
