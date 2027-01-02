//! What:
//!     The unit tests for the frame-time report and the evened game clock,
//!     in the sidecar file `frames_tests.rs`.
//! Why:
//!     They check the lines that tell a player what came late and why,
//!     that repeated pictures are not counted as new frames,
//!     and that ragged screen beats still produce an even clock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `Frame`,
///     `Told`,
///     `tell`,
///     `reading`,
///     `repeats`,
///     `Even` and `Leg` from `frames.rs`.
/// Why:
///     The tests build frame histories and inspect the report and clock functions directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as frames from './frames.ts';
/// ```
use super::*;

/// What:
///     `BEAT` is one screen beat at 60 Hz in milliseconds.
/// Why:
///     The test frames and the fake clock are built from the sixty-hertz beat the game targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAT = 1000.0 / 60.0;
/// ```
const BEAT: f32 = 1000.0 / 60.0;

/// What:
///     `frame` builds a representative flying `Frame` for frame number `n`,
///     with a slight clock drift between the asked time and the begin time.
/// Why:
///     The report tests start from thousands of plausible frames and change only the few they inspect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frame(n: number): Frame { /* fill in the measured fields */ }
/// ```
fn frame(n: u32) -> Frame {
    // The card's clock runs a little differently.
    let asked = n as f64 * BEAT as f64 + 5.0;
    return Frame { n, gap: BEAT, game: 3.0, orders: 2.0, legs: [2.0, 0.5, 0.2, 1.0, 0.3, BEAT - 4.0], window: 0.1, still: 0.1, asked, began: asked * 1.0001 + 7000.5, parts: [1.0, 0.5, 0.0, 1.0], stages: [6.0, 0.5, 1.5, 0.4, 0.6, 3.0], known: true, moves: true, flies: true, way: 0 }
}

/// What:
///     `the_lines_name_what_came_late_and_why` plants several kinds of late frames
///     and checks every line of `tell`'s report and the card reading.
/// Why:
///     The report is what a player sends when the game stutters,
///     so each line must attribute the delay to the right leg and interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the lines name what came late and why', () => { });
/// ```
#[test]
fn the_lines_name_what_came_late_and_why() {
    let told = Told { beat: Some(BEAT), card: "A card (Vulkan)".into(), window: UVec2::new(3840, 2160), full: true, size: [0.75, 0.6, 1.0], changes: 3, auto: true, with: "with glow".into(), notes: vec![(280, "a plane landed")], computer: Vec::new() };
    let mut list: Vec<Frame> = (0..6000).map(frame).collect();
    assert_eq!(tell(&list[..20], &told), "");
    let gap = |mut f: Frame, leg: Leg, ms: f32| {
        f.gap += ms;
        f.legs[leg as usize] += ms;
        return f
    };
    list[100] = Frame { game: 41.0, parts: [2.0, 38.0, 0.0, 1.0], ..gap(list[100], Leg::Game, 33.3) };
    // The card needs too long for one frame, and that shows two later.
    list[198].stages[0] = 16.0;
    list[200] = gap(list[200], Leg::Free, 16.7);
    list[300] = gap(list[300], Leg::Free, 67.0);
    // The card had time and began late.
    list[498].began += 40.0;
    list[500] = gap(list[500], Leg::Free, 33.0);
    list[600] = Frame { still: 300.0, ..gap(list[600], Leg::Orders, 310.0) };
    // Not flying: a long wait there is no matter.
    list[400] = Frame { flies: false, ..gap(list[400], Leg::Free, 900.0) };
    let s = tell(&list, &told);
    println!("{s}");
    for line in [
        "Frames: 5999 in 1:40 of flying, 59.7 a second on a 60 Hz screen.",
        "Late: 5 (0.1%): the game's own work 1, the card's work for the game 1, the card busy with something else 1, the screen or the desktop 1, the whole computer standing still 1.",
        "Shown again because the next picture was not there: 28 times (0.5% of the screen's beats).",
        "Late in each half minute: 5, 0, 0, 0.",
        "- 327 ms at 0:10.5: the whole computer standing still (orders for the card 312, waiting for a free picture 13; the card worked 9, began 0 late and waited 3 for the desktop; a sleeping thread woke 300 late).",
        "- 84 ms at 0:05.1: the screen or the desktop (waiting for a free picture 80; the card worked 9, began 0 late and waited 3 for the desktop; a sleeping thread woke 0 late), just after: a plane landed.",
        "- 50 ms at 0:01.7: the game's own work (waiting for the game 34, waiting for a free picture 13, there most of it the land's map 38; the card worked 9, began 0 late and waited 3 for the desktop; a sleeping thread woke 0 late).",
        "- 50 ms at 0:08.5: the card busy with something else (waiting for a free picture 46; the card worked 9, began 40 late and waited 3 for the desktop; a sleeping thread woke 0 late).",
        "Where the time between two pictures usually goes: orders for the card 2.0, the card's driver 0.5, giving the picture to the screen 0.2, waiting for the game 1.0, taking over from the game 0.3, waiting for a free picture 12.7.",
        "Processor: 3.0 ms a frame, and the slowest in a hundred 3.0: the rules 1.0, the land's map 0.5, its shadows 0.0, the picture 1.0, orders for the card 2.0.",
        "Graphics card: 9.0 ms a frame, and the slowest in a hundred 9.0: land 6.0, blending the land 0.5, planes, shots and smoke 1.5, glow 0.4, last touches and display 0.6.",
        "Drawn by A card (Vulkan) in a full screen of 3840x2160, the land at 75% of that size (automatic, from 60% to 100%, changed 3 times), with glow.",
    ] {
        assert!(s.lines().any(|l| return l == line), "{line}");
    }
    // What the automatic settings hear of the same: the processor's fault is not the card's.
    let r = reading(&list[90..210], BEAT);
    assert_eq!((r.frames, (r.late * 120.0).round() as u32), (120, 1));
    assert!((r.card.unwrap() - 9.0 / BEAT).abs() < 0.01);
}

/// What:
///     `a_late_picture_that_is_made_up_for_is_not_shown_again` feeds `repeats` a screen with slight jitter,
///     a late frame caught up by the next two,
///     and one- and four-beat gaps.
/// Why:
///     The game shows a picture again only when the next one missed its beat,
///     so small drift must not count as a repeated picture while real gaps must.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a late picture that is made up for is not shown again', () => { });
/// ```
#[test]
fn a_late_picture_that_is_made_up_for_is_not_shown_again() {
    // A screen of 59.9 Hz that says 60, and frames that come up to a third of a beat early or late.
    let mut list: Vec<Frame> = (0..9000).map(|n| return Frame { gap: BEAT * 60.0 / 59.9 + if n % 2 == 0 { 5.0 } else { -5.0 }, ..frame(n) }).collect();
    assert_eq!(repeats(&list, BEAT), []);
    // Thirteen milliseconds late, and the next two that much sooner.
    (list[1000].gap, list[1001].gap, list[1002].gap) = (BEAT + 13.0, BEAT - 7.0, BEAT - 6.0);
    assert_eq!(repeats(&list, BEAT), []);
    // One beat without a picture, and four of them.
    list[4000].gap += BEAT;
    list[7000].gap += BEAT * 4.0;
    assert_eq!(repeats(&list, BEAT).iter().map(|r| return r.1).collect::<Vec<_>>(), [1, 4]);
}

/// What:
///     `steps` runs the even clock over `shown` frame durations
///     with deterministic jitter up to `rag` beats and returns each clock step in beats.
/// Why:
///     The clock tests can then assert on the steps directly without repeating the generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function steps(shown: Iterable<number>, rag: number, beat: number, said: number): number[] { /* run Even.step */ }
/// ```
fn steps(shown: impl Iterator<Item = u32>, rag: f64, beat: f64, said: f64) -> Vec<f64> {
    let (mut e, mut t, mut seed) = (Even::default(), 0.0, 7u32);
    let mut out = vec![e.step(0.0, said)];
    for n in shown {
        t += n as f64 * beat;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let r = (seed >> 8) as f64 / 16_777_216.0 - 0.5;
        out.push(e.step(t + r * 2.0 * rag * beat, said));
    }
    return out.windows(2).map(|w| return (w[1] - w[0]) / beat).collect()
}

/// What:
///     `ragged_frames_get_an_even_clock` feeds `steps` jittery frames,
///     a 59.94 Hz screen,
///     frames lasting two beats and one long wait.
/// Why:
///     The game's clock must step evenly,
///     follow the real screen rate,
///     and never run backwards after a long pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('ragged frames get an even clock', () => { });
/// ```
#[test]
fn ragged_frames_get_an_even_clock() {
    let beat = 1.0 / 60.0;
    // Frames that begin up to a fifth of a beat early or late move the picture by whole beats.
    let v = steps((0..2000).map(|_| return 1), 0.2, beat, beat);
    assert!(v[100..].iter().all(|s| return (s - 1.0).abs() < 0.02), "{:?}", v[100..].iter().fold(0.0f64, |a, s| return a.max((s - 1.0).abs())));
    // A screen of 59.94 Hz that says 60: the clock does not run away.
    let missaid = steps((0..60_000).map(|_| return 1), 0.1, 1.0 / 59.94, beat);
    assert!((missaid.iter().sum::<f64>() - 60_000.0).abs() < 0.6);
    // Every third frame shown twice as long.
    let shown_twice = steps((0..3000).map(|i| return 1 + (i % 3 == 0) as u32), 0.2, beat, beat);
    assert!((0..3000).skip(100).all(|i| return (shown_twice[i] - 1.0 - (i % 3 == 0) as u32 as f64).abs() < 0.02));
    // A long wait goes by at once, and time never goes back.
    let long_wait = steps((0..200).map(|i| if i == 100 { return 90 } else { return 1 }), 0.2, beat, beat);
    assert!(long_wait[100] > 88.0 && long_wait.iter().all(|s| return *s >= 0.0));
}

/// What:
///     `a_screen_without_a_beat_gets_the_plain_time` steps `Even` with no declared beat
///     and real times 21 ms apart.
/// Why:
///     When a screen does not report a beat the game must keep the plain elapsed time
///     rather than snapping to whole beats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a screen without a beat gets the plain time', () => { });
/// ```
#[test]
fn a_screen_without_a_beat_gets_the_plain_time() {
    // As with a screen that shows each picture whenever it is done: 21 ms apart, not whole beats.
    let (mut e, beat) = (Even::default(), 1.0 / 60.0);
    let t: Vec<f64> = (0..400).map(|i| return e.step(i as f64 * 0.021, beat)).collect();
    assert!(t.windows(2).skip(200).all(|w| return (w[1] - w[0] - 0.021).abs() < 1e-6));
}
