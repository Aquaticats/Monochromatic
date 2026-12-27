//! Feeds the sound loop in a test as the engine's thread does while music plays,
//! and waits for the thread that reads the songs.
//!
//! A song is read by a thread of its own,
//! and while its next part is not there the sound loop pushes nothing and asks again a moment later.
//! In the player the output needs a second to play the ring out,
//! which is time enough for that thread.
//! A test empties the ring in microseconds,
//! so without a wait it can ask a thousand times before the other thread ran once
//! (six tests on GitHub's Windows machine for ARM,
//! release run 51918166737,
//! 2026-12-26).

/// The span between two looks and the moment the waiting ends.
/// What:
/// `Duration` is a length of time and `Instant` a point of a clock that never goes back.
/// Why:
/// a song that never comes has to fail its test with a sentence instead of holding it forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = performance.now() + 20_000;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The answer a song gives when it is asked whether its next part is there.
/// What:
/// `Readiness` is `Ready`,
/// `Waiting` or `Failing`.
/// Why:
/// only `Waiting` is worth another look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Readiness = "ready" | "waiting" | "failing";
/// ```
use monochromatic_file_read_ahead::Readiness;

/// The part of the player that these tests drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from "./controller";
/// ```
use crate::controller::Controller;

/// How long the reading thread may take for a small file on the machine's own disk before the test fails.
const LONGEST_WAIT: Duration = monochromatic_waiting_in_tests::A_HANG;

/// How long the test sleeps between two looks,
/// so that the reading thread gets a processor even when there is only one.
const BETWEEN_LOOKS: Duration = Duration::from_millis(1);

/// How many blocks one call may push before it counts as a loop that never ends.
const MOST_PUSHES: usize = 10_000;

/// What:
/// `waits_for_the_reader` says whether the sound loop stands still only because a part of a song is not read yet.
/// Why:
/// a full ring,
/// a paused player and the end of a song also push nothing,
/// and for those there is nothing to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForTheReader(controller: Controller): boolean
/// ```
fn waits_for_the_reader(controller: &Controller) -> bool {
    if !controller.audio.is_playing() || controller.clock.is_draining() {
        return false;
    }
    if controller.waiting_for_next {
        return true;
    }
    // What:     `is_some_and` asks the song when there is one and answers `false` when there is none.
    // Why:      without a song nothing is being read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !controller.audio.hasPending() && controller.source?.readiness() === "waiting";
    // ```
    return !controller.audio.has_pending()
        && controller
            .source
            .as_ref()
            .is_some_and(|source| return source.readiness() == Readiness::Waiting);
}

/// What:
/// `pump_all` pumps until the controller has nothing to push and waits for no part of a song.
/// `&mut Controller` lends the controller for changing;
/// `&Controller` would only allow reading.
/// Why:
/// after it the ring is full or the song has ended,
/// whatever the reading thread's turn was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pumpAll(controller: Controller): Promise<void>
/// ```
pub(crate) fn pump_all(controller: &mut Controller) {
    let end: Instant = Instant::now() + LONGEST_WAIT;
    loop {
        let mut pushes: usize = 0;
        while controller.pump_audio() {
            pushes += 1;
            assert!(pushes < MOST_PUSHES, "pumping should settle");
        }
        if !waits_for_the_reader(controller) {
            return;
        }
        assert!(
            Instant::now() < end,
            "the reading thread should deliver the song"
        );
        std::thread::sleep(BETWEEN_LOOKS);
    }
}
