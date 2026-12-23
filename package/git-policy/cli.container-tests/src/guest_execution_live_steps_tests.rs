//! Sidecar tests for the live-step registry state over a recording backend.

use super::*;

/// What the recording backend saw,
/// in call order.
#[derive(Default)]
struct RecordingBackend {
    /// Calls in the order the registry made them.
    events: Vec<String>,
    /// Lines printed to standard error,
    /// without newlines.
    lines: Vec<String>,
    /// Whether a watch is installed right now.
    watched: bool,
}

impl LiveSignalBackend for RecordingBackend {
    /// Record that the watch was installed.
    fn watch(&mut self) {
        self.watched = true;
        self.events.push(String::from("watch"));
    }
    /// Record that the watch was removed.
    fn unwatch(&mut self) {
        self.watched = false;
        self.events.push(String::from("unwatch"));
    }
    /// Record one stopped process group.
    fn stop_group(
        &mut self,
        pid: u32,
    ) {
        self.events.push(format!("stop-group:{pid}"));
    }
    /// Record that the process ended by the signal.
    fn end_as(
        &mut self,
        signal: InterruptSignal,
    ) {
        self.events
            .push(format!("end-as:{}", signal.name()));
    }
    /// Record one printed line.
    fn write_line(
        &mut self,
        line: &str,
    ) {
        self.lines.push(line.to_owned());
    }
}

#[test]
fn watch_lifecycle_keeps_one_watch_until_every_token_is_released() {
    let mut steps: LiveSteps<RecordingBackend> = LiveSteps::new(RecordingBackend::default());
    assert!(!steps.watch_is_installed());
    let watch_token: u64 = steps.keep_watch_while_a_step_starts();
    assert!(steps.watch_is_installed());
    let step_entry: u64 = steps.hold_live_step(7001, String::from("step one"));
    assert!(steps.watch_is_installed());
    assert!(steps.release_step(step_entry));
    assert!(steps.watch_is_installed());
    assert!(steps.release_watch(watch_token));
    assert!(!steps.watch_is_installed());
    assert!(!steps.release_watch(watch_token));
    let backend: RecordingBackend = steps.backend;
    assert_eq!(backend.events, vec!["watch", "unwatch"]);
}

#[test]
fn stop_line_names_no_step_when_none_is_live() {
    assert_eq!(
        stopped_line(InterruptSignal::Interrupt, &[]),
        "git-policy guest step: SIGINT, and this run had no step command still running"
    );
}

#[test]
fn stop_line_joins_every_stopped_group_in_insertion_order() {
    let stopped: Vec<String> = vec![
        String::from("step one (process group 7001)"),
        String::from("step two (process group 7002)"),
    ];
    assert_eq!(
        stopped_line(InterruptSignal::Terminate, stopped.as_slice()),
        "git-policy guest step: SIGTERM, so this run stopped every step command it had started and still had running: step one (process group 7001); step two (process group 7002)"
    );
}

#[test]
fn interrupt_stops_each_group_prints_one_line_and_ends_as_the_signal() {
    let mut steps: LiveSteps<RecordingBackend> = LiveSteps::new(RecordingBackend::default());
    let first: u64 = steps.hold_live_step(7001, String::from("step one"));
    let second: u64 = steps.hold_live_step(7002, String::from("step two"));
    assert!(steps.release_step(first));
    let _second = second;
    steps.stop_every_live_step_and_end_as_the_signal_ends(InterruptSignal::Hangup);
    let backend: RecordingBackend = steps.backend;
    assert_eq!(
        backend.events,
        vec![
            "watch",
            "stop-group:7002",
            "end-as:SIGHUP",
        ]
    );
    assert_eq!(
        backend.lines,
        vec![
            "git-policy guest step: SIGHUP, so this run stopped every step command it had started and still had running: step two (process group 7002)"
        ]
    );
}

#[test]
fn signal_names_and_raw_numbers_round_trip() {
    for signal in InterruptSignal::watched() {
        assert_eq!(InterruptSignal::from_raw(signal.raw()), Some(signal));
    }
    assert_eq!(InterruptSignal::from_raw(0), None);
    assert_eq!(InterruptSignal::Terminate.name(), "SIGTERM");
}
