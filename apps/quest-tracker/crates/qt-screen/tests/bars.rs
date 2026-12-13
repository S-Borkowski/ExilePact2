//! The boss bars whose going finishes a quest (the bar-gone done gates of
//! `data/quests.json`, 2026-12-13), through the screen reader's
//! [`BarTracker`].
//!
//! The data asks for Blackjaw's and Ignagduk's bars by a short name, because
//! neither bar's text is measured on any client: the tracker matches a name
//! by containment, so the short name is present in a full title and in the
//! bare name alike. The bar lines here are invented, by analogy with
//! Beira's measured title; only the matching is under test.
//!
//! Baseline: a bar of another boss, or an empty band, is never present for
//! them and gives no event. Target: each invented title is read as present,
//! and after it [`GONE_RUN`] absent reads give one `bar_gone`.

use qt_screen::{classify_bar as classify, BarClass, BarTracker, Line, Observation, Rect, Region, ScreenEvent, GONE_RUN};

/// The name where Live 8 read the Miller's, in the bar's name column.
fn name_line(text: &str) -> Line {
    Line::new(text, Rect::new(0.456, 0.047, 0.544, 0.060))
}

/// Reads at 2 Hz from `start` ms, one per entry.
fn reads(start: i64, frames: Vec<Vec<Line>>) -> Vec<Observation> {
    frames
        .into_iter()
        .enumerate()
        .map(|(n, lines)| Observation::visible(Region::BossBar, start + 500 * n as i64, lines))
        .collect()
}

fn run(tracker: &mut BarTracker, obs: &[Observation]) -> Vec<ScreenEvent> {
    obs.iter().filter_map(|o| tracker.observe(o).1).collect()
}

#[test]
fn short_boss_names_match_their_full_bar_titles() {
    // (the name the data asks for, an invented bar line)
    let cases = [
        ("Blackjaw", "BLACKJAW, THE REMNANT"),
        ("Ignagduk", "IGNAGDUK, THE BOG WITCH"),
        ("Ignagduk", "IGNAGDUK"),
    ];
    for (boss, title) in cases {
        let bar = Observation::visible(Region::BossBar, 0, vec![name_line(title)]);
        assert_eq!(classify(boss, &bar), BarClass::Present, "{boss}: {title:?}");

        // Target: the bar up for four reads, then gone.
        let mut t = BarTracker::new(boss);
        let mut frames: Vec<Vec<Line>> = (0..4).map(|_| vec![name_line(title)]).collect();
        frames.extend((0..GONE_RUN as usize + 6).map(|_| Vec::new()));
        let events = run(&mut t, &reads(1_000, frames));
        assert_eq!(
            events,
            [ScreenEvent::BarGone {
                boss: boss.to_string(),
                last_present: 1_000 + 3 * 500,
                at: 1_000 + (3 + GONE_RUN as i64) * 500,
            }],
            "{boss}: {title:?}"
        );

        // One read short of the run is not gone.
        let mut t = BarTracker::new(boss);
        let mut frames: Vec<Vec<Line>> = (0..4).map(|_| vec![name_line(title)]).collect();
        frames.extend((0..GONE_RUN as usize - 1).map(|_| Vec::new()));
        assert!(run(&mut t, &reads(1_000, frames)).is_empty(), "{boss}: {title:?}");
    }

    // Baseline: another boss's bar is not theirs, so its going is no event.
    for (boss, other) in [("Blackjaw", "IGNAGDUK, THE BOG WITCH"), ("Ignagduk", "BLACKJAW, THE REMNANT")] {
        let bar = Observation::visible(Region::BossBar, 0, vec![name_line(other)]);
        assert_ne!(classify(boss, &bar), BarClass::Present, "{boss}: {other:?}");
        let mut t = BarTracker::new(boss);
        let mut frames: Vec<Vec<Line>> = (0..4).map(|_| vec![name_line(other)]).collect();
        frames.extend((0..GONE_RUN as usize + 6).map(|_| Vec::new()));
        assert!(run(&mut t, &reads(1_000, frames)).is_empty(), "{boss}: {other:?}");
    }
}
