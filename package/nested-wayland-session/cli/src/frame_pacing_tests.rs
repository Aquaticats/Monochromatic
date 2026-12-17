//! Stall-detection tests using injected times,
//!  with no display,
//!  sleeping,
//!  or host state.

use super::*;

/// A parent that presented within the threshold keeps ownership of the frame cadence.
#[test]
fn presenting_parent_needs_no_fallback() {
    assert!(!parent_stalled(false, Duration::ZERO));
    assert!(!parent_stalled(false, FRAME_INTERVAL));
    assert!(!parent_stalled(
        false,
        STALL_THRESHOLD - Duration::from_nanos(1)
    ));
}

/// A locked or hidden parent stops presenting;
///  the hosted client must still be paced.
#[test]
fn silent_parent_triggers_fallback_from_the_threshold_on() {
    assert!(parent_stalled(false, STALL_THRESHOLD));
    assert!(parent_stalled(false, Duration::from_secs(3600)));
}

/// While recording,
///  the recorder's own timer defines the cadence,
///  however long the parent is silent.
#[test]
fn recorder_keeps_ownership_of_the_frame_cadence() {
    assert!(!parent_stalled(true, STALL_THRESHOLD));
    assert!(!parent_stalled(true, Duration::from_secs(3600)));
}

/// Only a recording that sees a real change of size or scale sends the callbacks early.
#[test]
fn early_callbacks_follow_a_geometry_change_while_recording() {
    assert!(resize_needs_early_callbacks(true, true));
    // The live redraw path already answers the client after every presentation.
    assert!(!resize_needs_early_callbacks(false, true));
    // A command that leaves the geometry as it was gives the client nothing new to draw.
    assert!(!resize_needs_early_callbacks(true, false));
    assert!(!resize_needs_early_callbacks(false, false));
}

/// The fallback starts once the parent goes silent and stops when the parent presents again.
#[test]
fn fallback_follows_parent_presentation() {
    let start = Instant::now();
    let mut pacing = FramePacing::new(start);
    assert!(!pacing.fallback_due(false, start + FRAME_INTERVAL));
    assert!(pacing.fallback_due(false, start + STALL_THRESHOLD));
    // The fallback's own ticks do not count as presentation, so it keeps pacing every frame.
    assert!(pacing.fallback_due(false, start + STALL_THRESHOLD + FRAME_INTERVAL));
    let resumed = start + Duration::from_secs(5);
    pacing.parent_presented(resumed);
    assert!(!pacing.fallback_due(false, resumed + FRAME_INTERVAL));
    assert!(pacing.fallback_due(false, resumed + STALL_THRESHOLD));
}

/// A time earlier than the last presentation is treated as no silence,
///  never as a panic.
#[test]
fn earlier_time_is_not_a_stall() {
    let start = Instant::now();
    let mut pacing = FramePacing::new(start + Duration::from_secs(1));
    assert!(!pacing.fallback_due(false, start));
}

/// The frame interval is derived from the advertised 60 Hz output refresh.
#[test]
fn frame_interval_matches_the_advertised_refresh() {
    assert_eq!(FRAME_INTERVAL, Duration::from_nanos(16_666_666));
    assert!(STALL_THRESHOLD >= FRAME_INTERVAL * 2);
}

/// Headless has no parent presentation,
///  so a callback is due on every tick from the first one,
///  with no stall threshold and for any amount of elapsed time.
#[test]
fn headless_sends_callbacks_on_every_tick_from_the_start() {
    assert!(callbacks_due(BackendKind::Headless, false, Duration::ZERO));
    assert!(callbacks_due(BackendKind::Headless, false, FRAME_INTERVAL));
    assert!(callbacks_due(
        BackendKind::Headless,
        false,
        Duration::from_secs(3600)
    ));
    let start = Instant::now();
    let mut pacing = FramePacing::for_backend(BackendKind::Headless, start);
    assert!(pacing.fallback_due(false, start));
    assert!(pacing.fallback_due(false, start + FRAME_INTERVAL));
}

/// While recording,
///  the recorder's timer is the only source in headless mode too.
#[test]
fn headless_leaves_the_cadence_to_the_recorder_while_recording() {
    assert!(!callbacks_due(BackendKind::Headless, true, Duration::ZERO));
    assert!(!callbacks_due(
        BackendKind::Headless,
        true,
        Duration::from_secs(3600)
    ));
    let start = Instant::now();
    let mut pacing = FramePacing::for_backend(BackendKind::Headless, start);
    assert!(!pacing.fallback_due(true, start + STALL_THRESHOLD));
    assert!(pacing.fallback_due(false, start + STALL_THRESHOLD));
}

/// The nested window keeps today's decision exactly:
///  due only once the parent has been silent for the threshold.
#[test]
fn nested_window_pacing_is_unchanged() {
    for recording in [false, true] {
        for millis in [0, 16, 49, 50, 51, 3_600_000] {
            let since = Duration::from_millis(millis);
            assert_eq!(
                callbacks_due(BackendKind::NestedWinit, recording, since),
                parent_stalled(recording, since),
                "recording={recording} since={millis}ms",
            );
        }
    }
    let start = Instant::now();
    let mut nested = FramePacing::for_backend(BackendKind::NestedWinit, start);
    assert!(!nested.fallback_due(false, start));
    assert!(nested.fallback_due(false, start + STALL_THRESHOLD));
}

/// A tick made late by the host must not push the frame after it off the 60 Hz grid;
///  a fake client and injected times drive the pacing schedule without a display.
#[test]
fn late_tick_does_not_cost_the_client_the_next_frame() {
    let start = Instant::now();
    let mut pacing = FramePacing::for_backend(BackendKind::Headless, start);
    // Fake client: two frame callbacks are pending after each commit (one from winit and one
    // from Slint), and it commits one millisecond after each answered callback.
    let draw_time = Duration::from_millis(1);
    let late_by = Duration::from_millis(5);
    let callbacks_per_commit = 2usize;
    let mut client_committed_at = start;
    let mut answered_at: Vec<Instant> = Vec::new();
    for tick_index in 0..3 {
        let due = pacing.next_tick();
        // Only the second tick is made late; the first and third are due on the grid.
        let late = if tick_index == 1 {
            late_by
        } else {
            Duration::ZERO
        };
        let ran = due + late;
        assert!(
            client_committed_at <= ran,
            "the fake client must have committed before tick {tick_index}",
        );
        assert!(pacing.fallback_due(false, ran));
        // The client has asked for both callbacks since its last commit.
        answered_at.push(ran);
        client_committed_at = ran + draw_time;
        pacing.tick_completed(due, ran, true, callbacks_per_commit);
    }
    // The first and third ticks are two frame intervals apart on the clock;
    // a late second tick moves neither the third tick nor the frame after it.
    assert_eq!(
        answered_at[2].saturating_duration_since(answered_at[0]),
        FRAME_INTERVAL * 2,
        "the tick after the late tick moved off the 60 Hz grid",
    );
}

/// A client commit that lands after a tick found no pending callback must be answered
///  at the commit rather than waiting another frame interval.
#[test]
fn commit_after_a_missed_tick_is_answered_without_waiting_the_next_tick() {
    let start = Instant::now();
    let mut pacing = FramePacing::for_backend(BackendKind::Headless, start);
    let draw_time = Duration::from_millis(10);
    let late_by = Duration::from_millis(10);
    let first_due = pacing.next_tick();
    assert!(pacing.fallback_due(false, first_due));
    pacing.tick_completed(first_due, first_due, true, 2);
    let second_due = pacing.next_tick();
    assert_eq!(
        second_due.saturating_duration_since(first_due),
        FRAME_INTERVAL,
    );
    // The second tick runs late, and the client commits ten milliseconds after its answer.
    let second_ran = second_due + late_by;
    assert!(pacing.fallback_due(false, second_ran));
    pacing.tick_completed(second_due, second_ran, true, 2);
    let client_commit = second_ran + draw_time;
    let third_due = pacing.next_tick();
    assert!(
        client_commit > third_due,
        "the scenario needs the commit after the next grid tick",
    );
    assert_eq!(
        third_due.saturating_duration_since(first_due),
        FRAME_INTERVAL * 2,
        "the grid tick after the late tick moved off the 60 Hz grid",
    );
    // The third grid tick runs before the client commits and finds nothing to answer.
    assert!(pacing.fallback_due(false, third_due));
    pacing.tick_completed(third_due, third_due, true, 0);
    assert!(
        pacing.commit_should_answer(false, client_commit),
        "the commit after the empty tick was not answered at once",
    );
    // One commit is answered at once; the next one waits for the timer again.
    assert!(!pacing.commit_should_answer(false, client_commit + draw_time));
}

/// A client whose draw takes slightly longer than one refresh must keep drawing near 60 Hz
///  instead of losing every second tick (the 30.5-per-second failure).
#[test]
fn client_drawing_slightly_past_one_refresh_keeps_its_frame_rate() {
    let start = Instant::now();
    let mut pacing = FramePacing::for_backend(BackendKind::Headless, start);
    let draw_time = Duration::from_millis(18);
    let window = Duration::from_secs(4);
    let end = start + window;
    let mut pending_callbacks = false;
    let mut commit_at: Option<Instant> = Some(start);
    let mut answers = 0usize;
    let mut next_tick = pacing.next_tick();
    loop {
        let tick_due = next_tick <= end;
        let commit_due = match commit_at {
            Some(moment) => moment <= end && (!tick_due || moment <= next_tick),
            None => false,
        };
        if !tick_due && !commit_due {
            break;
        }
        if commit_due {
            let moment = commit_at.unwrap_or(next_tick);
            commit_at = None;
            pending_callbacks = true;
            if pacing.commit_should_answer(false, moment) {
                answers += 1;
                pending_callbacks = false;
                commit_at = Some(moment + draw_time);
            }
            continue;
        }
        let due = next_tick;
        assert!(pacing.fallback_due(false, due));
        let answered = if pending_callbacks { 2 } else { 0 };
        if pending_callbacks {
            answers += 1;
            pending_callbacks = false;
            commit_at = Some(due + draw_time);
        }
        next_tick = pacing.tick_completed(due, due, true, answered);
    }
    let rate = answers as f64 / window.as_secs_f64();
    assert!(
        (55.0..=62.0).contains(&rate),
        "a client drawing for 18 ms got {rate:.1} frame callbacks per second; expected 55 to 62",
    );
}
