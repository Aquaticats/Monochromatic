//! What:
//!     The unit tests for the automatic quality pacing and settings file,
//!     in the sidecar file `settings_tests.rs`.
//! Why:
//!     They drive `Pace` with fake cards and frame histories to check that
//!     a slow card lowers the land quality and keeps it,
//!     a fast card restores everything,
//!     hand-set values stay and old settings files still parse.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `Pace`,
///     `Load`,
///     `Open`,
///     `Reading`,
///     `Quality`,
///     `Want`,
///     `read` and `write` from `settings.rs`.
/// Why:
///     The tests simulate `Pace::step` with synthetic `Reading` values and round-trip the settings file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as settings from './settings.ts';
/// ```
use super::*;

/// What:
///     `Card` is a fake graphics card on a screen that shows only whole frames,
///     described by how many beats each part of a frame needs and how it varies.
/// Why:
///     The pacing tests need controllable card speeds that are faster or slower than each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Card = { full: number; fixed: number; extras: [number, number]; rag: number; tells: boolean; lazy: boolean };
/// ```
#[derive(Clone, Copy)]
struct Card {
    /// What:
    ///     `full` is the beats the land needs at size 1,
    ///     and what does not go with the size goes into `fixed`.
    /// Why:
    ///     Scaling the land dominates the frame cost when it is drawn at full size.
    full: f32,
    /// What:
    ///     `fixed` is the beats per frame that stay the same at every land size.
    /// Why:
    ///     The fake card needs a cost floor that scaling cannot remove.
    fixed: f32,
    /// What:
    ///     `extras` holds the beats each optional extra adds;
    ///     the second one also scales with the land size squared.
    /// Why:
    ///     The pacing drops extras before coarsening the land,
    ///     so the simulation must price them separately.
    extras: [f32; 2],
    /// What:
    ///     `rag` is how much single frames vary around their mean cost.
    /// Why:
    ///     The pacing must tolerate realistic frame-to-frame jitter without changing quality.
    rag: f32,
    /// What:
    ///     `tells` says whether this fake card reports how long its slowest recent frames took.
    /// Why:
    ///     The tests run both with and without the card's timing report.
    tells: bool,
    /// What:
    ///     `lazy` makes the fake card work slower while it has little to do.
    /// Why:
    ///     A card that underclocks at low load gives different timings from one that does not.
    lazy: bool,
}

/// What:
///     `ALL` is an `Open` setting that lets the game change both the land size and two extras.
/// Why:
///     Most tests start from the default open policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL: Open = { scale: true, extras: 2 };
/// ```
const ALL: Open = Open { scale: true, extras: 2 };

/// What:
///     `at` builds a `Load` with the given land scale and number of extras.
/// Why:
///     Test assertions compare whole `Load` values,
///     so a short constructor keeps them readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function at(scale: number, extras: number): Load { return { scale, extras }; }
/// ```
fn at(scale: f32, extras: usize) -> Load {
    return Load { scale, extras }
}

/// What:
///     `play` simulates `seconds` of play with a fake card,
///     calling `Pace::step` once per second and returning the final load,
///     how often it changed and the share of late frames in the second half.
/// Why:
///     The pacing tests need to observe long-run settling and change counts from one loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function play(p: Pace, load: Load, open: Open, card: Card, seconds: number): [Load, number, number] { /* run one-second steps */ }
/// ```
fn play(p: &mut Pace, mut load: Load, open: Open, card: &Card, seconds: u32) -> (Load, u32, f32) {
    let (mut n, mut seed) = (0, 99u32);
    let (mut late_all, mut all) = (0, 0);
    for second in 0..seconds {
        let (mut t, mut frames, mut late, mut said) = (0.0, 0, 0, Vec::new());
        while t < 60.0 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let rag = 1.0 + ((seed >> 8) as f32 / 16_777_216.0 - 0.5) * 2.0 * card.rag;
            let s2 = load.scale * load.scale;
            let more = [0.0, card.extras[0], card.extras[0] + card.extras[1] * s2][load.extras];
            let needs = (card.full * s2 + card.fixed + more) * rag;
            let beats = needs.ceil().max(1.0);
            (t, frames) = (t + beats, frames + 1);
            late += (beats > 1.0) as u32;
            said.push(if card.lazy { needs.max(0.85) } else { needs });
        }
        if second > seconds / 2 {
            (late_all, all) = (late_all + late, all + frames);
        }
        let r = Reading { frames, late: late as f32 / frames as f32, card: card.tells.then(|| return frames::below(&mut said, 0.75)) };
        if let Some(l) = p.step(1.0, &r, load, open) {
            load = l;
            n += 1;
        }
    }
    return (load, n, late_all as f32 / all as f32)
}

/// What:
///     `SLOW` is the reference slow `Card` the tests copy and change one field of.
/// Why:
///     Copying a baseline card keeps each test's difference visible in its own initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW: Card = { full: 1.7, fixed: 0.2, extras: [0.05, 0.4], rag: 0.12, tells: true, lazy: false };
/// ```
const SLOW: Card = Card { full: 1.7, fixed: 0.2, extras: [0.05, 0.4], rag: 0.12, tells: true, lazy: false };

/// What:
///     `a_slow_card_gets_the_land_it_can_draw_and_keeps_it` plays a slow card for ten minutes
///     with and without its timing report.
/// Why:
///     The pacing must find a land size the slow card can draw without many late frames
///     and then stop changing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a slow card gets the land it can draw and keeps it', () => { });
/// ```
#[test]
fn a_slow_card_gets_the_land_it_can_draw_and_keeps_it() {
    for tells in [true, false] {
        let slow = Card { tells, ..SLOW };
        let (l, n, late) = play(&mut Pace::default(), at(0.5, 0), ALL, &slow, 600);
        assert!((0.47..0.70).contains(&l.scale), "{tells}: {l:?}");
        assert!(n < 16, "{tells}: {n} changes");
        assert!(late < 0.02, "{tells}: {late} late");
    }
}

/// What:
///     `a_quick_card_gets_everything_soon` plays a fast card and checks it reaches full land
///     and both extras,
///     then stays there with no changes or late frames.
/// Why:
///     The automatic pacing must not leave quality lowered on a card that handles everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a quick card gets everything soon', () => { });
/// ```
#[test]
fn a_quick_card_gets_everything_soon() {
    for tells in [true, false] {
        let quick = Card { full: 0.35, fixed: 0.1, extras: [0.03, 0.1], tells, ..SLOW };
        let mut p = Pace::default();
        let (l, n, _) = play(&mut p, at(0.5, 0), ALL, &quick, if tells { 20 } else { 120 });
        assert_eq!(l, at(1.0, 2), "{tells}");
        assert!(n < 12);
        assert_eq!(play(&mut p, l, ALL, &quick, 600), (at(1.0, 2), 0, 0.0));
    }
}

/// What:
///     `extras_go_first_when_the_card_falls_behind` starts at full quality
///     and plays a card that can no longer keep up when a fight fills the screen.
/// Why:
///     The mirrors and glow must be dropped before the land turns coarser than it was with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('extras go first when the card falls behind', () => { });
/// ```
#[test]
fn extras_go_first_when_the_card_falls_behind() {
    // It could do everything, and then a fight fills the screen.
    for tells in [true, false] {
        let fight = Card { full: 0.75, fixed: 0.45, extras: [0.05, 0.3], tells, ..SLOW };
        let mut p = Pace::default();
        let mut l = at(0.8, 2);
        let mut seen = vec![l];
        for _ in 0..20 {
            l = play(&mut p, l, ALL, &fight, 1).0;
            seen.push(l);
        }
        println!("{tells}: {seen:?}");
        assert!(l.extras < 2 && l.scale >= 0.48, "{tells}: {l:?}");
        // The mirrors in the water are gone before the land is coarser than it is with them.
        assert!(seen.iter().all(|load| return load.extras < 2 || load.scale > 0.63));
    }
}

/// What:
///     `a_few_late_frames_are_enough` plays a card with four in ten frames late
///     for three seconds and then for fifteen minutes.
/// Why:
///     A few late frames must trigger a quality drop at once,
///     after which the late share stays under one percent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a few late frames are enough', () => { });
/// ```
#[test]
fn a_few_late_frames_are_enough() {
    // Four in ten late: the old rule let that pass for good.
    for tells in [true, false] {
        let near = Card { full: 0.83, fixed: 0.05, extras: [0.05, 0.05], tells, ..SLOW };
        let (l, _, _) = play(&mut Pace::default(), at(1.0, 2), ALL, &near, 3);
        assert!(l != at(1.0, 2), "{tells}");
        let (_, n, late) = play(&mut Pace::default(), at(1.0, 2), ALL, &near, 900);
        assert!(late < 0.01 && n < 16, "{tells}: {late} late, {n} changes");
    }
}

/// What:
///     `a_card_that_takes_its_time_still_gets_everything` plays a card that underclocks at low load.
/// Why:
///     A lazy card reports longer frame times at low load,
///     yet the pacing must still restore both extras and full land size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a card that takes its time still gets everything', () => { });
/// ```
#[test]
fn a_card_that_takes_its_time_still_gets_everything() {
    let lazy = Card { full: 0.4, fixed: 0.1, extras: [0.05, 0.1], rag: 0.05, tells: true, lazy: true };
    assert_eq!(play(&mut Pace::default(), at(0.5, 0), ALL, &lazy, 700).0, at(1.0, 2));
}

/// What:
///     `what_was_set_by_hand_stays` plays with the land size fixed,
///     with one extra fixed and with no extras open.
/// Why:
///     The game must change only the settings the player left automatic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what was set by hand stays', () => { });
/// ```
#[test]
fn what_was_set_by_hand_stays() {
    // The size by hand: only extras go. One extra by hand: only one is left to the game.
    let (l, ..) = play(&mut Pace::default(), at(0.8, 2), Open { scale: false, extras: 2 }, &SLOW, 60);
    assert_eq!(l, at(0.8, 0));
    let quick = Card { full: 0.2, fixed: 0.1, ..SLOW };
    assert_eq!(play(&mut Pace::default(), at(0.3, 0), Open { scale: false, extras: 1 }, &quick, 60).0, at(0.3, 1));
    assert_eq!(play(&mut Pace::default(), at(0.5, 0), Open { scale: true, extras: 0 }, &quick, 60).0, at(1.0, 0));
}

/// What:
///     `what_the_card_cannot_help_changes_nothing` feeds `Pace::step` many late frames
///     caused outside the graphics card,
///     then a single late frame every so often.
/// Why:
///     Processor or screen delays must not lower quality when the card has spare time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('what the card cannot help changes nothing', () => { });
/// ```
#[test]
fn what_the_card_cannot_help_changes_nothing() {
    // Frames come late, and the card has time to spare.
    let mut p = Pace::default();
    let r = Reading { frames: 50, late: 0.2, card: Some(0.4) };
    assert!((0..60).all(|_| return p.step(1.0, &r, at(0.8, 2), ALL).is_none()));
    // A single late frame now and then takes nothing away.
    let rare_late = Reading { frames: 60, late: 1.0 / 60.0, card: Some(0.75) };
    assert!((0..20).all(|_| return p.step(1.0, &rare_late, at(0.8, 2), ALL).is_none_or(|l| return l.scale > 0.8)));
}

/// What:
///     `settings_from_before_the_extras_are_read` parses an old settings file with reflections and glow values,
///     sets two fields and writes it again.
/// Why:
///     A player's existing settings file must keep loading and round-trip through `write` and `read`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('settings from before the extras are read', () => { });
/// ```
#[test]
fn settings_from_before_the_extras_are_read() {
    let (q, f, _) = read("size = 0.67\nreflections = on\nglow = off\nfull screen = on\n");
    assert_eq!((q.auto, q.scale, q.reflections, q.glow, f.0), (false, 0.67, Want::Auto, Want::Off, true));
    let changed = Quality { reflections: Want::On, glow: Want::Auto, ..q };
    assert_eq!(read(&write(&changed, &f, &Auto(false))).0, changed);
}
