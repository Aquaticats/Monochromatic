//! What:
//!  Tests for `watch` (an absent directory that gets created,
//! and the per-user server) and for a client whose server vanishes in the middle of a request.
//! Why:
//!  Both paths depend on timing and on a peer that misbehaves,
//! so they need a client that can watch in the
//!  background and a fake server that answers the handshake and then hangs up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('watch and disconnects', () => { it('notices a directory being created', async () => { ... }); });
//! ```

use crate::client::{
    ClientOptions,
    connect,
};
use crate::config_decode::ConfigScope;
use crate::config_types::RuleConfig;
use crate::diagnostic::Diagnostic;
use crate::event::{
    CollectingSink,
    Event,
    EventSink,
};
use crate::json_build::object;
use crate::launch::ServerLaunch;
use crate::registry::RuleRegistry;
use crate::rpc_protocol::{
    notification_line,
    result_line,
};
use crate::rule::{
    Change,
    Rule,
    RuleBuilder,
    RulePlan,
};
use crate::server_tests::{
    TestServer,
    short_runtime_dir,
};
use crate::test_support::{
    arm_watch_gap,
    read_text,
    scratch_dir,
    write_files,
};
use crate::view::View;
use connection_between_a_client_and_its_server::messages::write_message;
use serde_json::Value;
use std::io::{
    BufRead,
    BufReader,
    Write,
};
use std::os::unix::net::UnixListener;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
/// Imports `Mutex` from `std::sync`.
/// What:
///     `Mutex` is a lock around one value that threads share (TS has no equivalent).
/// Why:
///     The sink records each event with its arrival time while the test reads the timeline.
use std::sync::Mutex;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::thread::JoinHandle;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long a wait may last before it calls the watch hung.
/// Why:
///  This only ends a hang:
///  a slow machine or a planted twenty-second step still finishes inside it,
///  and the failure names the event,
///  the events seen and each step's time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WATCH_EVENT_HANG_BOUND = 120_000;
/// ```
const WATCH_EVENT_HANG_BOUND: Duration = Duration::from_secs(120);

/// What:
///  One event the watcher sent,
/// with when it arrived and its text.
/// Why:
///  A failed wait reports every event seen,
///  so a lost event is told apart from a slow one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenEvent = { at: number; code: string; message: string };
/// ```
struct SeenEvent {
    /// Time since the watch client started.
    at: Duration,
    /// The event code the test waits for.
    code: String,
    /// The event's message.
    message: String,
}

/// What:
///  An event sink that forwards every event into a channel,
/// and records it in the timeline.
///  `Sender<Event>` is the sending half of a thread-safe queue (TS:
/// an `EventTarget` another thread can dispatch on).
/// Why:
///  The watch request blocks its thread until the server stops,
/// so the test reads events from another thread;
///  the timeline also keeps the events earlier waits already consumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChannelSink implements EventSink { emit(event: Event) { this.seen.push(...); this.sender.send(event); } }
/// ```
struct ChannelSink {
    /// Where events go.
    sender: Sender<Event>,
    /// When this client started,
    /// so each arrival gets a relative time.
    started: Instant,
    /// Every event that arrived,
    /// including those earlier waits consumed.
    seen: Arc<Mutex<Vec<SeenEvent>>>,
}

/// What:
///  The sink's behavior.
/// Why:
///  A closed receiver means the test is over;
/// dropped events are fine then,
///  and the timeline still holds what arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChannelSink { emit(event: Event): void }
/// ```
impl EventSink for ChannelSink {
    /// Send the event;
    /// record it with its arrival time;
    /// ignore a closed channel.
    fn emit(
        &mut self,
        event: Event,
    ) {
        let at = self.started.elapsed();
        let record = SeenEvent {
            at,
            code: event.code.clone(),
            message: event.message.clone(),
        };
        match self.seen.lock() {
            Ok(mut seen) => seen.push(record),
            Err(poisoned) => poisoned.into_inner().push(record),
        }
        let _ = self.sender.send(event);
    }
}

/// What:
///  A `watch` request running on its own thread,
/// and the events it has produced.
/// Why:
///  The test reads events as they arrive and finally waits for the request to end after the server shuts down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchClient = { events: AsyncIterable<Event>; done: Promise<number> };
/// ```
struct WatchClient {
    /// Events in arrival order.
    events: Receiver<Event>,
    /// Every event that arrived,
    /// kept for a failed wait's report.
    seen: Arc<Mutex<Vec<SeenEvent>>>,
    /// How long each wait step took,
    /// in the order the test completed them.
    steps: Mutex<Vec<(String, Duration)>>,
    /// Yields the exit code once the request returns.
    done: Receiver<i32>,
    /// The request thread,
    /// joined at the end.
    thread: Option<JoinHandle<()>>,
}

/// What:
///  Start and stop a watch,
/// and wait for events by code.
/// Why:
///  Every test below needs the same three moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchClient { static start(server, config): WatchClient; waitFor(code, seconds): Event; finish(): number }
/// ```
impl WatchClient {
    /// Connect to the server and send a `watch` request for `config` from a new thread.
    fn start(
        options: &ClientOptions,
        config: &Path,
    ) -> WatchClient {
        return WatchClient::start_with_outputs(options, config, None);
    }

    /// Connect and send a `watch` request that also carries an `outputs` member when given.
    /// Why:
    ///  The guard tests below send a scope the server must refuse.
    fn start_with_outputs(
        options: &ClientOptions,
        config: &Path,
        outputs: Option<&str>,
    ) -> WatchClient {
        let mut connection = connect(options).expect("the watch client handshakes");
        let mut pairs: Vec<(&str, Value)> = vec![
            ("mode", Value::from("write")),
            ("configPath", Value::from(config.display().to_string())),
        ];
        if let Some(scope) = outputs {
            pairs.push(("outputs", Value::from(scope)));
        }
        let params = object(&pairs);
        let (sender, events) = channel();
        let (done_sender, done) = channel();
        let started = Instant::now();
        let seen: Arc<Mutex<Vec<SeenEvent>>> = Arc::new(Mutex::new(Vec::new()));
        let sink_seen = Arc::clone(&seen);
        let thread = std::thread::spawn(move || {
            let code = connection.request(
                "watch",
                params,
                &mut ChannelSink {
                    sender,
                    started,
                    seen: sink_seen,
                },
            );
            let _ = done_sender.send(code);
        });
        return WatchClient {
            events,
            seen,
            steps: Mutex::new(Vec::new()),
            done,
            thread: Some(thread),
        };
    }

    /// What:
    ///  Report the events seen so far as one line of text.
    /// Why:
    ///  A failed wait names which events came and when.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seenList(): string
    /// ```
    fn seen_list(&self) -> String {
        let events = match self.seen.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        return events
            .iter()
            .map(|event| {
                return format!(
                    "{}ms {}: {}",
                    event.at.as_millis(),
                    event.code,
                    event.message.replace('\n', "\\n")
                );
            })
            .collect::<Vec<String>>()
            .join(" | ");
    }

    /// What:
    ///  Report the completed wait steps as one line of text.
    /// Why:
    ///  A failed wait says how long each earlier step took.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stepList(): string
    /// ```
    fn step_list(&self) -> String {
        let steps = match self.steps.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        return steps
            .iter()
            .map(|(name, duration)| return format!("{name}={}ms", duration.as_millis()))
            .collect::<Vec<String>>()
            .join(", ");
    }

    /// What:
    ///  Wait for an event with `code`,
    /// naming the step in a failed wait's report.
    /// Why:
    ///  The hang bound only ends a hang;
    ///  a slow machine still sees every event arrive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitFor(code: string): Event
    /// ```
    fn wait_for(
        &self,
        code: &str,
    ) -> Event {
        return self.wait_for_step(code, code);
    }

    /// What:
    ///  Wait for an event with `code` as one named test step,
    /// returning it and recording how long the step took.
    /// Why:
    ///  A failed wait names the missing event,
    ///  every event seen and each completed step's time on one line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForStep(step: string, code: string): Event
    /// ```
    fn wait_for_step(
        &self,
        step: &str,
        code: &str,
    ) -> Event {
        let wait_started = Instant::now();
        let event = match self.try_wait_for(code, WATCH_EVENT_HANG_BOUND) {
            Ok(event) => event,
            Err(_skipped) => panic!(
                "no {code} event for step {step} within hang bound {}ms; saw [{}]; completed steps [{}]; this step waited {}ms",
                WATCH_EVENT_HANG_BOUND.as_millis(),
                self.seen_list(),
                self.step_list(),
                wait_started.elapsed().as_millis()
            ),
        };
        let waited = wait_started.elapsed();
        let done = (step.to_string(), waited);
        match self.steps.lock() {
            Ok(mut steps) => steps.push(done),
            Err(poisoned) => poisoned.into_inner().push(done),
        }
        return event;
    }

    /// Like `wait_for` but returns the messages of the events skipped on timeout.
    fn try_wait_for(
        &self,
        code: &str,
        limit: Duration,
    ) -> Result<Event, Vec<String>> {
        let deadline = Instant::now() + limit;
        let mut skipped: Vec<String> = Vec::new();
        while Instant::now() < deadline {
            if let Ok(event) = self.events.recv_timeout(Duration::from_millis(100)) {
                if event.code == code {
                    return Ok(event);
                }
                skipped.push(format!("{}: {}", event.code, event.message));
            }
        }
        return Err(skipped);
    }

    /// Wait for the request to return after the server was asked to stop,
    /// and join its thread.
    fn finish(mut self) -> i32 {
        let code = match self.done.recv_timeout(WATCH_EVENT_HANG_BOUND) {
            Ok(code) => code,
            Err(_) => panic!(
                "the watch request did not return within hang bound {}ms; saw [{}]; completed steps [{}]",
                WATCH_EVENT_HANG_BOUND.as_millis(),
                self.seen_list(),
                self.step_list()
            ),
        };
        if let Some(thread) = self.thread.take() {
            thread.join().expect("the watch thread ends cleanly");
        }
        return code;
    }
}

/// What:
///  Run `action` again and again until an event with `code` arrives or twenty seconds pass.
///  `impl FnMut(usize)` is any closure that takes the attempt number and may change what it captured
///  (TS:
/// a callback `(attempt: number) => void`).
/// Why:
///  A file-system change made before the watcher has registered the path is lost,
/// and nothing on the event stream says when registration finished,
/// so the test repeats the change instead of sleeping a fixed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retryUntil(watch: WatchClient, code: string, action: (attempt: number) => void): boolean
/// ```
fn retry_until(
    watch: &WatchClient,
    code: &str,
    mut action: impl FnMut(usize),
) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut attempt = 0;
    while Instant::now() < deadline {
        attempt += 1;
        action(attempt);
        if watch
            .try_wait_for(code, Duration::from_millis(1500))
            .is_ok()
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Shut a test server down through a second connection and wait for its thread.
/// Why:
///  The watch loop only ends when the server's shutdown flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stop(server: TestServer): void
/// ```
fn stop(server: TestServer) {
    drop(server);
}

#[test]
fn watch_notices_an_absent_directory_being_created_and_then_a_file_inside_it() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    // The config lives outside the worktree so that the worktree root is watched only because the absent
    // input's nearest existing ancestor is the root; otherwise the config's own directory would hide a bug there.
    let config_home = scratch_dir();
    let config = config_home.path().join("file-enforcer.config.jsonc");
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "later/in.txt"}]}]}"#;
    write_files(config_home.path(), &[("file-enforcer.config.jsonc", text)]);
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("input-missing");
    // The worktree root is watched only after the first run finishes, so a change made right now can be missed;
    // touching an unrelated file until another run happens proves the root is watched before the real step.
    let root_watched = retry_until(&watch, "input-missing", |attempt| {
        std::fs::write(dir.path().join("probe.txt"), format!("probe {attempt}"))
            .expect("touch an unrelated file");
    });
    assert!(
        root_watched,
        "the worktree root was never watched: it is the nearest existing ancestor of the absent input"
    );
    // Creating the absent directory is a change to that ancestor, which the watch must notice.
    std::fs::create_dir_all(dir.path().join("later")).expect("create the absent directory");
    watch.wait_for("input-missing");
    // The new directory is watched only after the next loop pass, so a write made too early is missed.
    let written = retry_until(&watch, "file-written", |attempt| {
        std::fs::write(
            dir.path().join("later/in.txt"),
            format!("created {attempt}"),
        )
        .expect("write the input");
    });
    assert!(
        written,
        "the file created inside the new directory was never noticed"
    );
    assert!(
        read_text(dir.path(), "out.txt").starts_with("created "),
        "{}",
        read_text(dir.path(), "out.txt")
    );
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A change made the moment the first run reports its write is noticed without the test repeating it.
/// Why:
///  The directories a run read are watched only after that run ends,
/// so a change in that gap produced no event and was lost until the next unrelated change.
/// The server now runs one more cycle after it arms a new watch,
/// which is a condition the test can wait on,
/// not a delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('notices a change made right after the first run', async () => { ... });
/// ```
#[test]
fn a_change_made_right_after_the_first_run_is_not_lost() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "first\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    std::fs::write(dir.path().join("in.txt"), "second\n").expect("rewrite the input");
    watch.wait_for("file-written");
    assert!(
        read_text(dir.path(), "out.txt").contains("second"),
        "{}",
        read_text(dir.path(), "out.txt")
    );
    stop(server);
    assert_eq!(watch.finish(), 0);
}

#[test]
fn watch_on_the_per_user_server_follows_the_user_config() {
    let runtime = short_runtime_dir();
    let home = scratch_dir();
    let config = home.path().join("user.config.jsonc");
    std::fs::write(&config, r#"{"rules": []}"#).expect("the user config");
    let server = TestServer::start_scoped(
        home.path(),
        runtime.path(),
        Duration::from_secs(60),
        ConfigScope::User,
    );
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    // A repository-only kind in the per-user config is a decode problem only the user scope reports.
    let misplaced = r#"{"rules": [{"kind": "mode-only", "id": "m", "path": "x", "mode": "600"}]}"#;
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut seen: Option<Event> = None;
    while seen.is_none() && Instant::now() < deadline {
        std::fs::write(&config, misplaced).expect("rewrite the user config");
        seen = watch
            .try_wait_for("config-invalid", Duration::from_millis(1500))
            .ok();
    }
    let event = seen.expect("changing the per-user config was never noticed");
    assert!(
        event
            .message
            .contains("belongs in the repository config, not the per-user config"),
        "{}",
        event.message
    );
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A source replaced beside and renamed is read whole,
/// a source held open after truncation waits for its close and names the file,
/// and a closed empty source is still copied.
/// Why:
///  In-place editors truncate before they write;
/// the watch must not read the empty gap,
/// and must not treat a finished empty file as unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('waits for an open write to close and copies a closed empty source', () => { ... });
/// ```
#[test]
fn watch_waits_for_an_open_write_to_close_and_copies_a_closed_empty_source() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for_step("watch-started", "watch-started");
    watch.wait_for_step("first-run-file-written", "file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "old\n");
    // A preparatory save after the first run proves the watcher is armed before the timed open write below.
    std::fs::write(dir.path().join("in.txt"), "ready\n").expect("prepare the source");
    watch.wait_for_step("prepared-save-file-written", "file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "ready\n");
    // A save beside the target and a rename carries a whole file, so the copy updates at once.
    let staged = dir.path().join(".in.txt.tmp");
    std::fs::write(&staged, "renamed\n").expect("stage the replacement");
    std::fs::rename(&staged, dir.path().join("in.txt")).expect("atomic replace");
    watch.wait_for_step("atomic-replace-file-written", "file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "renamed\n");
    // An in-place save truncates first and closes after writing; the open gap is not a file to copy.
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("in.txt"))
        .expect("open for an in-place save");
    let waiting = watch.wait_for_step("open-write-source-unsettled", "source-unsettled");
    assert_eq!(waiting.event_type, "waiting");
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("in.txt")
    );
    assert!(waiting.message.contains("in.txt"), "{}", waiting.message);
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "renamed\n",
        "the last whole copy stays while the write is open"
    );
    handle.write_all(b"new\n").expect("finish the write");
    drop(handle);
    watch.wait_for_step("closed-write-file-written", "file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "new\n");
    // A source meant to be empty is closed and then copied as empty.
    std::fs::write(dir.path().join("in.txt"), "").expect("save an empty source");
    watch.wait_for_step("closed-empty-source-file-written", "file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "");
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A watched folder renamed while another source is held open after truncation
/// still waits for that source's close and leaves its copy whole.
/// Why:
///  A replaced watched folder asks for a full rescan of every path;
/// the open write's close is still the only event that proves the source whole,
/// so the rescan must not read the truncated gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps waiting for an open write while a watched folder is renamed', () => { ... });
/// ```
#[test]
fn watch_keeps_waiting_for_an_open_write_while_a_watched_folder_is_renamed() {
    use std::os::unix::fs::PermissionsExt;
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "a", "output": "a/out.txt", "parts": [{"file": "a/in.txt"}]}, {"kind": "mode-only", "id": "m", "path": "optional/in.txt", "mode": "644"}]}"#;
    write_files(
        dir.path(),
        &[
            ("file-enforcer.config.jsonc", text),
            ("a/in.txt", "a-old\n"),
            ("optional/in.txt", "keep\n"),
        ],
    );
    std::fs::set_permissions(
        dir.path().join("optional/in.txt"),
        std::fs::Permissions::from_mode(0o644),
    )
    .expect("the fixture file has a known mode");
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "a/out.txt"), "a-old\n");
    // A preparatory save after the first run proves the watcher is armed before the open write below.
    std::fs::write(dir.path().join("a/in.txt"), "a-ready\n").expect("prepare the source");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "a/out.txt"), "a-ready\n");
    // Pause the watch after it announces the open write but before its next sync checks the folders.
    // That forces the rename below to land before the sync, every time.
    let mut after_waiting = arm_watch_gap(dir.path(), "after-waiting-event");
    // The second control pauses the watch after the rescan dropped the renamed folder's watcher
    // and announced its waiting path, so the source's close below lands inside that gap.
    // The watch must still notice it because the source's own directory stayed armed.
    let mut gap = arm_watch_gap(dir.path(), "after-rescan");
    // Truncate the source in place and keep its descriptor open; the copy must stay whole.
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("a/in.txt"))
        .expect("open for an in-place save");
    let waiting = watch.wait_for("source-unsettled");
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("a/in.txt")
    );
    assert_eq!(
        read_text(dir.path(), "a/out.txt"),
        "a-ready\n",
        "the last whole copy stays while the write is open"
    );
    after_waiting.wait_reached();
    // Rename another watched folder while the watch is paused before its next sync;
    // the rescan this asks for must not read the truncated source, and names the source it still waits for.
    std::fs::rename(dir.path().join("optional"), dir.path().join("moved"))
        .expect("rename the watched folder");
    after_waiting.release();
    let waiting_again = watch.wait_for("source-unsettled");
    assert_eq!(
        waiting_again.fields.get("path").and_then(Value::as_str),
        Some("a/in.txt")
    );
    assert_eq!(
        read_text(dir.path(), "a/out.txt"),
        "a-ready\n",
        "the open write still holds the copy back after a watched folder is renamed"
    );
    gap.wait_reached();
    handle.write_all(b"a-new\n").expect("finish the write");
    drop(handle);
    gap.release();
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "a/out.txt"), "a-new\n");
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A source truncated in place and written in two steps keeps its last whole copy until the writer closes,
/// and is then copied whole.
/// Why:
///  `std::fs::write` and editors truncate before writing;
/// the gap between truncate and the rest is not a source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the copy while a source is truncated and waits for the rest', () => { ... });
/// ```
#[test]
fn watch_keeps_the_copy_while_a_source_is_truncated_and_waits_for_the_rest() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "old\n");
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("in.txt"))
        .expect("open for a truncated in-place write");
    let waiting = watch.wait_for("source-unsettled");
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("in.txt")
    );
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "old\n",
        "the last whole copy stays while the writer has not closed the truncated source"
    );
    handle
        .write_all(b"new\n")
        .expect("write the rest of the source");
    handle
        .sync_all()
        .expect("the rest is whole before the close");
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "old\n",
        "writing the rest without closing is still an open write"
    );
    drop(handle);
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "new\n");
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A source truncated in place between a watch's open-write look and its read keeps the last whole copy
/// and waits for its close.
/// Why:
///  The truncation sends its event only after the watch has decided no write is open;
/// the read of the empty gap must not reach the generated file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the copy when truncation lands between the look and the read', () => { ... });
/// ```
#[test]
fn watch_keeps_the_copy_when_a_source_is_truncated_between_look_and_read() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    std::fs::write(dir.path().join("in.txt"), "ready\n").expect("prepare the source");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "ready\n");
    let mut gap = arm_watch_gap(dir.path(), "before-cycle-read");
    std::fs::write(dir.path().join("in.txt"), "trigger\n").expect("trigger a watch cycle");
    gap.wait_reached();
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("in.txt"))
        .expect("open for a truncated in-place write");
    gap.release();
    let waiting = watch.wait_for("source-unsettled");
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("in.txt")
    );
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "ready\n",
        "the last whole copy stays when truncation lands between the look and the read"
    );
    handle
        .write_all(b"new\n")
        .expect("write the rest of the source");
    drop(handle);
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "new\n");
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A source truncated in place between the settling cycle's open-write look and its read keeps the last whole copy.
/// Why:
///  The cycle run right after arming watches has the same gap as an event-driven one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps the copy when truncation lands in the settling cycle gap', () => { ... });
/// ```
#[test]
fn watch_keeps_the_copy_when_a_source_is_truncated_between_the_settling_look_and_read() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let mut gap = arm_watch_gap(dir.path(), "settling-cycle-before-read");
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    gap.wait_reached();
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("in.txt"))
        .expect("open for a truncated in-place write");
    gap.release();
    let waiting = watch.wait_for("source-unsettled");
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("in.txt")
    );
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "old\n",
        "the last whole copy stays when truncation lands in the settling cycle gap"
    );
    handle
        .write_all(b"new\n")
        .expect("write the rest of the source");
    drop(handle);
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "new\n");
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A writer that keeps its source open forever still reaches its output after the bounded wait.
/// Why:
///  A log or a growing file sends no close event,
/// so waiting only for a close would hold its copy back forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes a change up when the writer never closes', () => { ... });
/// ```
#[test]
fn watch_takes_a_change_up_when_the_writer_never_closes() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    std::fs::write(dir.path().join("in.txt"), "ready\n").expect("prepare the source");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "ready\n");
    let mut handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("in.txt"))
        .expect("open a source that will stay open");
    handle
        .write_all(b"never-closed\n")
        .expect("write without closing");
    handle.sync_all().expect("the written bytes are on disk");
    watch.wait_for("source-unsettled");
    assert_eq!(read_text(dir.path(), "out.txt"), "ready\n");
    let before_bound = watch.try_wait_for("file-written", Duration::from_millis(800));
    assert!(
        before_bound.is_err(),
        "the open write must hold the copy past its short wait: {before_bound:?}"
    );
    let written = watch.try_wait_for("file-written", Duration::from_secs(10));
    assert!(
        written.is_ok(),
        "the bounded wait takes the open writer up: {written:?}"
    );
    assert_eq!(read_text(dir.path(), "out.txt"), "never-closed\n");
    drop(handle);
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A rename onto a source with an open write counts as closed and copies the renamed file whole at once.
/// Why:
///  A staged save replaces the path in one step;
/// the pending open write on that path is superseded by the rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes a rename onto the source as closed', () => { ... });
/// ```
#[test]
fn watch_takes_a_rename_onto_a_source_as_closed() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    std::fs::write(dir.path().join("in.txt"), "ready\n").expect("prepare the source");
    watch.wait_for("file-written");
    let handle = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(dir.path().join("in.txt"))
        .expect("open for an in-place write");
    watch.wait_for("source-unsettled");
    let staged = dir.path().join(".in.txt.tmp");
    std::fs::write(&staged, "renamed\n").expect("stage the replacement");
    std::fs::rename(&staged, dir.path().join("in.txt")).expect("rename onto the source");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "renamed\n");
    drop(handle);
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A closed save reaches its generated output well before the bound for a writer that never closes.
/// Why:
///  Waiting for close must not put the open-write bound on every ordinary save;
/// the time from the write to the output is printed so a change that adds delay shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reaches the output before the open-write bound', () => { ... });
/// ```
#[test]
fn watch_save_reaches_its_output_before_the_open_write_bound() {
    use crate::watch_pending_writes::OPEN_WRITE_SETTLE_BOUND;
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    std::fs::write(dir.path().join("in.txt"), "ready\n").expect("prepare the source");
    watch.wait_for("file-written");
    let written_at = Instant::now();
    std::fs::write(dir.path().join("in.txt"), "saved\n").expect("save the source");
    watch.wait_for_step("closed-save-file-written", "file-written");
    let elapsed = written_at.elapsed();
    eprintln!("watch save to output took {} ms", elapsed.as_millis());
    assert_eq!(read_text(dir.path(), "out.txt"), "saved\n");
    assert!(
        elapsed < OPEN_WRITE_SETTLE_BOUND,
        "a closed save waited {} ms, reaching the {} ms bound of a writer that never closes",
        elapsed.as_millis(),
        OPEN_WRITE_SETTLE_BOUND.as_millis()
    );
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A source holding an unresolved Git conflict marker block keeps its copy as it was,
/// and the watch names the source it waits for until the conflict is resolved.
/// Why:
///  Copying markers into generated files hides the conflict;
///  the marker form is the real three-line block git 2.56.1 wrote on a content conflict on 2026-12-16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('does not copy conflict markers and names the source', () => { ... });
/// ```
#[test]
fn watch_does_not_copy_conflict_markers_and_names_the_source() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[("file-enforcer.config.jsonc", text), ("in.txt", "old\n")],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "old\n");
    // Captured from `git merge` of two one-line branches with conflicting edits on 2026-12-16 (git 2.56.1).
    let conflicted = "<<<<<<< HEAD\nold\n=======\nnew\n>>>>>>> main\n";
    std::fs::write(dir.path().join("in.txt"), conflicted).expect("write the conflict");
    let waiting = watch.wait_for("source-unsettled");
    assert_eq!(waiting.event_type, "waiting");
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("in.txt")
    );
    assert!(waiting.message.contains("in.txt"), "{}", waiting.message);
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "old\n",
        "the copy must not receive conflict markers"
    );
    std::fs::write(dir.path().join("in.txt"), "resolved\n").expect("resolve the conflict");
    watch.wait_for("file-written");
    assert_eq!(read_text(dir.path(), "out.txt"), "resolved\n");
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  One rename arrives as its two halves plus a `Both` summary with the same cookie;
/// ignoring the summary keeps one change per save.
/// Why:
///  Counting the summary again made a second watch cycle on the same hand edit,
///  which sent a second desktop notification when event batches split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores the Both summary of a rename', () => { ... });
/// ```
#[test]
fn a_rename_summary_event_adds_no_change() {
    use crate::watch_changes::collect_changed;
    use notify::event::{
        ModifyKind,
        RenameMode,
    };
    use std::collections::{
        BTreeMap,
        BTreeSet,
    };
    use std::time::Instant;
    let root = Path::new("/repo");
    let mut changed: BTreeSet<String> = BTreeSet::new();
    let mut pending: BTreeMap<String, Instant> = BTreeMap::new();
    let mut announced: BTreeSet<String> = BTreeSet::new();
    let summary = notify::Event::new(notify::EventKind::Modify(ModifyKind::Name(
        RenameMode::Both,
    )))
    .add_path(PathBuf::from("/repo/.out.tmp"))
    .add_path(PathBuf::from("/repo/out.txt"));
    collect_changed(
        root,
        Ok(summary),
        &mut changed,
        &mut pending,
        &mut announced,
        Instant::now(),
    );
    assert!(
        changed.is_empty(),
        "the Both summary must not add a second change: {changed:?}"
    );
    let renamed_to =
        notify::Event::new(notify::EventKind::Modify(ModifyKind::Name(RenameMode::To)))
            .add_path(PathBuf::from("/repo/out.txt"));
    collect_changed(
        root,
        Ok(renamed_to),
        &mut changed,
        &mut pending,
        &mut announced,
        Instant::now(),
    );
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert!(changed.contains("out.txt"), "{changed:?}");
}

/// What:
///  A conflict marker block needs its opening,
///  separator and closing lines in order,
/// with CRLF and diff3 base lines accepted and prose near markers rejected.
/// Why:
///  The marker check decides when a source waits instead of copying markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('needs the three marker lines in order', () => { ... });
/// ```
#[test]
fn conflict_marker_blocks_need_three_lines_in_order() {
    use crate::conflict_markers::has_conflict_markers;
    assert!(has_conflict_markers(
        b"<<<<<<< HEAD\r\nours\r\n=======\r\ntheirs\r\n>>>>>>> main\r\n"
    ));
    assert!(has_conflict_markers(
        b"<<<<<<< HEAD\nours\n||||||| base\nbase\n=======\ntheirs\n>>>>>>> main\n"
    ));
    assert!(!has_conflict_markers(b""));
    assert!(!has_conflict_markers(b"<<<<<<< HEAD\nours\n=======\n"));
    assert!(!has_conflict_markers(
        b"<<<<<<<HEAD\n=======\n>>>>>>> main\n"
    ));
}

/// What:
///  A fake server on `socket`:
/// it answers the handshake,
/// then reads one request and hangs up after `events` events.
///  `UnixListener` is a socket that accepts connections on a file path (TS:
/// `net.createServer().listen(path)`).
/// Why:
///  A server that dies in the middle of a request cannot be produced by the real one on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fakeServer(socket: string, events: number): Promise<void>
/// ```
fn fake_server(
    socket: PathBuf,
    events: usize,
    answer_request: bool,
) -> JoinHandle<()> {
    let listener = UnixListener::bind(&socket).expect("bind the fake server");
    return std::thread::spawn(move || {
        let Ok((stream, _)) = listener.accept() else {
            return;
        };
        let mut reader = BufReader::new(stream.try_clone().expect("clone"));
        let mut writer = stream;
        // The shared listener sends `served` when it takes a connection
        // (`package/connection-between-a-client-and-its-server/core-rust/src/connection_on_unix.rs`).
        write_message(&mut writer, &[b"served"]).expect("the shared greeting");
        let mut line = String::new();
        reader.read_line(&mut line).expect("the handshake request");
        let reply = result_line(
            &Value::from(1),
            object(&[("ok", Value::Bool(true)), ("pid", Value::from(0))]),
        );
        writer
            .write_all(reply.as_bytes())
            .expect("the handshake reply");
        if !answer_request {
            return;
        }
        line.clear();
        reader.read_line(&mut line).expect("the run request");
        for index in 0..events {
            let payload =
                Event::new("progress", "fake-progress", &format!("event {index}")).to_json(0);
            writer
                .write_all(notification_line("event", payload).as_bytes())
                .expect("an event");
        }
    });
}

#[test]
fn a_server_that_hangs_up_mid_request_is_reported_as_disconnected_and_never_replayed() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let socket = runtime.path().join("fake.sock");
    let server = fake_server(socket.clone(), 1, true);
    let launch = ServerLaunch {
        program: PathBuf::from("/bin/false"),
        args: Vec::new(),
    };
    let options = ClientOptions {
        root: dir.path().to_path_buf(),
        socket,
        launch,
        deadline: Duration::from_secs(5),
    };
    let mut connection = connect(&options).expect("the fake server answers the handshake");
    let mut sink = CollectingSink::default();
    let code = connection.request("run", object(&[("mode", Value::from("write"))]), &mut sink);
    server.join().expect("the fake server ends");
    assert_eq!(code, 1);
    let codes: Vec<&str> = sink
        .events
        .iter()
        .map(|event| return event.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec!["fake-progress", "server-disconnected"],
        "events seen before the hang-up are kept: {codes:?}"
    );
    let last = sink.events.last().expect("the disconnect event");
    assert_eq!(last.event_type, "error");
    assert!(
        last.message
            .contains("whether it wrote any file is unknown"),
        "{}",
        last.message
    );
    assert!(
        last.hint
            .as_deref()
            .is_some_and(|hint| return hint.contains("file-enforcer check"))
    );
}

#[test]
fn a_server_that_hangs_up_right_after_the_handshake_is_also_reported() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let socket = runtime.path().join("fake.sock");
    let server = fake_server(socket.clone(), 0, false);
    let launch = ServerLaunch {
        program: PathBuf::from("/bin/false"),
        args: Vec::new(),
    };
    let options = ClientOptions {
        root: dir.path().to_path_buf(),
        socket,
        launch,
        deadline: Duration::from_secs(5),
    };
    let mut connection = connect(&options).expect("the fake server answers the handshake");
    server
        .join()
        .expect("the fake server ends and closes its end");
    let mut sink = CollectingSink::default();
    let code = connection.request("run", object(&[("mode", Value::from("write"))]), &mut sink);
    assert_eq!(code, 1);
    assert_eq!(sink.events.len(), 1, "{:?}", sink.events);
    assert_eq!(sink.events[0].code, "server-disconnected");
}

#[test]
fn a_watch_request_with_an_outputs_member_is_refused_and_writes_no_outputs() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let config = dir.path().join("file-enforcer.config.jsonc");
    let text = r#"{"rules": [
        {"kind": "concat", "id": "c", "output": "out.txt", "parts": ["x"]},
        {"kind": "concat", "id": "l", "output": "out.local.txt", "parts": ["x"]}]}"#;
    write_files(
        dir.path(),
        &[
            (".gitignore", "*.local.*\n"),
            ("file-enforcer.config.jsonc", text),
        ],
    );
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start_with_outputs(&server.client(), &config, Some("committed"));
    let refusal = watch.try_wait_for("server-error", Duration::from_secs(3));
    stop(server);
    let code = watch.finish();
    assert!(
        !dir.path().join("out.txt").exists(),
        "a refused watch request writes nothing"
    );
    assert!(
        !dir.path().join("out.local.txt").exists(),
        "watch never regenerates the local side a refused request did not ask for"
    );
    let event = refusal.expect("the watch request is refused with a server-error event");
    assert!(
        event.message.contains("no outputs member"),
        "{}",
        event.message
    );
    assert_eq!(code, 1, "a refused watch request exits 1");
}

#[test]
fn a_per_user_watch_request_naming_an_outputs_scope_is_refused() {
    let runtime = short_runtime_dir();
    let home = scratch_dir();
    let config = home.path().join("user.config.jsonc");
    std::fs::write(&config, r#"{"rules": []}"#).expect("the user config");
    let server = TestServer::start_scoped(
        home.path(),
        runtime.path(),
        Duration::from_secs(60),
        ConfigScope::User,
    );
    let watch = WatchClient::start_with_outputs(&server.client(), &config, Some("committed"));
    let refusal = watch.try_wait_for("server-error", Duration::from_secs(3));
    stop(server);
    let code = watch.finish();
    let event = refusal.expect("the per-user watch is refused with a server-error event");
    assert!(
        event.message.contains("no outputs member"),
        "{}",
        event.message
    );
    assert_eq!(code, 1, "a refused per-user watch request exits 1");
}

/// What:
///  Replacing a watched folder makes the watch forget its registrations and read everything again.
/// Why:
///  The kernel drops the watch on the old inode;
/// without a full rescan the new folder's source would never be picked up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('rereads after a watched folder is replaced', () => { ... });
/// ```
#[test]
fn watch_rereads_after_a_watched_folder_is_replaced() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": [{"file": "pkg/in.txt"}]}]}"#;
    write_files(
        dir.path(),
        &[
            ("file-enforcer.config.jsonc", text),
            (
                "pkg/in.txt",
                "old
",
            ),
        ],
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let server = TestServer::start(dir.path(), runtime.path(), Duration::from_secs(60));
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "old
"
    );
    let staged = dir.path().join("pkg-next");
    std::fs::create_dir(&staged).expect("stage the replacement folder");
    std::fs::write(
        staged.join("in.txt"),
        "replaced
",
    )
    .expect("write the new source");
    std::fs::rename(dir.path().join("pkg"), dir.path().join("pkg-old"))
        .expect("move the watched folder away");
    std::fs::rename(&staged, dir.path().join("pkg")).expect("move the new folder in");
    watch.wait_for("file-written");
    assert_eq!(
        read_text(dir.path(), "out.txt"),
        "replaced
"
    );
    stop(server);
    assert_eq!(watch.finish(), 0);
}

/// What:
///  A rule that writes fixed bytes and counts each time it plans.
/// Why:
///  Counting plans proves a client request reuses the watch's cached rule instead of planning it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingRule implements Rule { plans: { n: number }; plan(view) { this.plans.n++; ... } }
/// ```
struct CountingRule {
    /// Number of times `plan` ran.
    plans: Arc<AtomicUsize>,
}

/// What:
///  The counting rule's behavior.
/// Why:
///  The control only observes the plan call count and the written file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingRule { id(): string; kind(): string; plan(view: View): RulePlan }
/// ```
impl Rule for CountingRule {
    /// The rule id.
    fn id(&self) -> &str {
        return "counted";
    }

    /// The kind the rule stands in for.
    fn kind(&self) -> &str {
        return "concat";
    }

    /// The count rule writes its whole output.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// Count one plan and write `x` to `out.txt`.
    fn plan(
        &self,
        _view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        self.plans.fetch_add(1, Ordering::SeqCst);
        return Ok(RulePlan {
            changes: vec![Change::Write {
                path: "out.txt".to_string(),
                content: b"x".to_vec(),
                mode: None,
            }],
            outputs: vec!["out.txt".to_string()],
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}

/// What:
///  The builder that hands the server a [`CountingRule`].
/// Why:
///  `TestServer::start_with_registry` builds rules through this builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingBuilder implements RuleBuilder { build(config): Rule }
/// ```
struct CountingBuilder {
    /// The counter every built rule shares.
    plans: Arc<AtomicUsize>,
}

/// What:
///  Builder behavior.
/// Why:
///  The registry calls it once per concat rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingBuilder { build(config: RuleConfig): Rule }
/// ```
impl RuleBuilder for CountingBuilder {
    /// Build the rule around the shared counter.
    fn build(
        &self,
        _config: &RuleConfig,
    ) -> Result<Box<dyn Rule>, Diagnostic> {
        return Ok(Box::new(CountingRule {
            plans: Arc::clone(&self.plans),
        }));
    }
}

/// What:
///  A client write after a watch cycle reuses the watch's cached rule plan.
/// Why:
///  Without sharing the watch cache the client request plans every rule again,
///  which is what made a no-op session-start write wait for a full scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('does not replan a rule for a client write while a watch is attached', () => { ... });
/// ```
#[test]
fn a_client_write_reuses_the_cache_of_an_attached_watch() {
    let runtime = short_runtime_dir();
    let dir = scratch_dir();
    let text = r#"{"rules": [{"kind": "concat", "id": "c", "output": "out.txt", "parts": ["x"]}]}"#;
    write_files(dir.path(), &[("file-enforcer.config.jsonc", text)]);
    let plans = Arc::new(AtomicUsize::new(0));
    let mut registry = RuleRegistry::with_defaults();
    registry.register(
        "concat",
        Box::new(CountingBuilder {
            plans: Arc::clone(&plans),
        }),
    );
    let server = TestServer::start_with_registry(
        dir.path(),
        runtime.path(),
        Duration::from_secs(60),
        registry,
    );
    let config = dir.path().join("file-enforcer.config.jsonc");
    let watch = WatchClient::start(&server.client(), &config);
    watch.wait_for("watch-started");
    watch.wait_for("file-written");
    assert_eq!(
        plans.load(Ordering::SeqCst),
        1,
        "the watch first cycle plans the rule once"
    );
    let mut connection = connect(&server.client()).expect("the client handshakes");
    let mut sink = CollectingSink::default();
    let params = object(&[
        ("mode", Value::from("write")),
        ("configPath", Value::from(config.display().to_string())),
    ]);
    assert_eq!(connection.request("run", params, &mut sink), 0);
    assert_eq!(
        plans.load(Ordering::SeqCst),
        1,
        "a client write while watch is attached reuses the cached rule plan"
    );
    stop(server);
    assert_eq!(watch.finish(), 0);
}
