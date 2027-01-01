//! What:
//!  Tests for one watch cycle's choice between a hand edit and the watch's own write.
//! Why:
//!  The watch's write and a source change can arrive in one event batch;
//! a generated file that still holds the watch's own bytes is not an edit by hand,
//! while an edit by hand right after that write is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('watch cycle', () => { it('does not call its own write a hand edit', () => { ... }); });
//! ```

/// Imports `ConfigScope` from `crate::config_decode`.
use crate::config_decode::ConfigScope;
/// Imports `Event` from `crate::event`.
use crate::event::Event;
/// Imports `OutputScope` from `crate::output_scope`.
use crate::output_scope::OutputScope;
/// Imports `read_text`,
/// `scratch_dir`,
/// `write_files` from `crate::test_support`.
use crate::real_fs_stamp::stamp_of;
/// Imports `RuleRegistry` from `crate::registry`.
use crate::registry::RuleRegistry;
/// Imports `RunMode`,
/// `RunRequest`,
/// `WatchPaths` from `crate::run`.
use crate::run::{
    RunMode,
    RunRequest,
    WatchPaths,
};
/// Imports `ServerOptions`,
/// `Shared` from `crate::server`.
use crate::server::{
    ServerOptions,
    Shared,
};
/// Imports `RpcSink` from `crate::server_connection`.
use crate::server_connection::RpcSink;
/// Imports `read_text`,
/// `scratch_dir`,
/// `write_files` from `crate::test_support`.
use crate::test_support::{
    read_text,
    scratch_dir,
    write_files,
};
/// Imports `Observed` from `crate::view_types`.
use crate::view_types::Observed;
/// Imports `DependencyStamp`,
/// `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::{
    DependencyStamp,
    WatchCache,
};
/// Imports `run_cycle_after_look`,
/// `source_baselines_before_look` from `crate::watch_cycle_guard`,
/// which take source stamp baselines and hold a raced source like an open write.
use crate::watch_cycle_guard::{
    run_cycle_after_look,
    source_baselines_before_look,
};
/// Imports `WatchNotifier` from `crate::watch_notification`.
use crate::watch_notification::WatchNotifier;
/// Imports `cycle` from `crate::watch_round`.
use crate::watch_round::cycle;
/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
///  `BTreeMap` is a sorted map from owned text to a value
/// (TS:
/// a `Map`,
/// iterated in key order).
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `ErrorKind` from `std::io`.
use std::io::ErrorKind;
/// Imports `Read` from `std::io`.
use std::io::Read;
/// Imports `UnixStream` from `std::os::unix::net`.
use std::os::unix::net::UnixStream;
/// Imports `Mutex` from `std::sync`.
use std::sync::Mutex;
/// Imports `AtomicBool`,
/// `AtomicUsize` from `std::sync::atomic`.
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
};
/// Imports `Duration`,
/// `Instant` from `std::time`.
use std::time::{
    Duration,
    Instant,
};
/// Imports `TempDir` from `tempfile`.
use tempfile::TempDir;

/// The config whose single rule copies `AGENTS.md` into `CLAUDE.md` behind a fixed heading.
const CONFIG: &str = r#"{"rules": [{"kind": "concat", "id": "claude", "output": "CLAUDE.md", "parts": ["head\n", {"file": "AGENTS.md"}]}]}"#;

/// What:
///  One scratch worktree and the server state one watch keeps between cycles.
/// Why:
///  Calling `cycle` directly sets the changed paths of one round by hand,
/// so a test makes the watch's own write and a source change share one round every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CycleHarness { dir: TempDir; shared: Shared; base: RunRequest; paths: WatchPaths; notifier: WatchNotifier; sink: RpcSink; peer: UnixStream }
/// ```
struct CycleHarness {
    /// The disposable worktree.
    dir: TempDir,
    /// The in-process server state the cycle locks and runs against.
    shared: Shared,
    /// The request every cycle copies,
    /// with the write or check mode replaced.
    base: RunRequest,
    /// The watched paths the last cycle read.
    paths: WatchPaths,
    /// The state each generated path was left in by the watch's last write.
    last_written: BTreeMap<String, Observed>,
    /// The copies and rule plans kept between cycles.
    cache: Mutex<WatchCache>,
    /// The desktop notifier the cycle starts after a hand edit.
    notifier: WatchNotifier,
    /// The server side of a socket pair that receives emitted events.
    sink: RpcSink,
    /// The test side of the socket pair that reads emitted events.
    peer: UnixStream,
}

/// What:
///  Building a harness and running one cycle on a chosen changed set.
/// Why:
///  Each test sets up the same concat fixture and reads the events a round emitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CycleHarness { round(changed: Set<string>): Event[] }
/// ```
impl CycleHarness {
    /// Build the fixture and a `Shared` value whose cycle needs no listening socket.
    fn new() -> CycleHarness {
        let dir = scratch_dir();
        write_files(
            dir.path(),
            &[
                ("file-enforcer.config.jsonc", CONFIG),
                ("AGENTS.md", "old\n"),
            ],
        );
        let config_path = dir.path().join("file-enforcer.config.jsonc");
        let shared = Shared {
            options: ServerOptions {
                root: dir.path().to_path_buf(),
                scope: ConfigScope::Repository,
                socket: dir.path().join("unused.sock"),
                idle: Duration::from_secs(60),
            },
            registry: RuleRegistry::with_defaults(),
            run_lock: Mutex::new(()),
            shutdown: AtomicBool::new(false),
            connections: AtomicUsize::new(0),
            last_activity: Mutex::new(Instant::now()),
            worktree: Value::Null,
            build: String::new(),
            watch_cache: Mutex::new(None),
        };
        let base = RunRequest {
            root: dir.path().to_path_buf(),
            config_path,
            scope: ConfigScope::Repository,
            mode: RunMode::Write,
            outputs: OutputScope::All,
        };
        let (sink_stream, peer) = UnixStream::pair().expect("a socket pair is creatable");
        peer.set_nonblocking(true)
            .expect("the reading end can be non-blocking");
        return CycleHarness {
            dir,
            shared,
            base,
            paths: WatchPaths::default(),
            last_written: BTreeMap::new(),
            cache: Mutex::new(WatchCache::default()),
            notifier: WatchNotifier::default(),
            sink: RpcSink::new(sink_stream),
            peer,
        };
    }

    /// Run one cycle with `changed` and return the events it emitted.
    fn round(
        &mut self,
        changed: &BTreeSet<String>,
    ) -> Vec<Event> {
        let baselines =
            source_baselines_before_look(self.dir.path(), &self.paths, changed, &self.cache);
        let raced = cycle(
            &self.shared,
            &mut self.sink,
            &self.base,
            changed,
            &mut self.paths,
            &mut self.notifier,
            &mut self.last_written,
            &self.cache,
            &baselines,
        );
        assert!(
            raced.is_empty(),
            "no source changed during this cycle: {raced:?}"
        );
        return emitted_events(&mut self.peer);
    }

    /// What:
    ///  Give the cache's copies of `path` the file's current metadata stamp while keeping old bytes and plans.
    /// Why:
    ///  A same-size write inside the filesystem's timestamp tick keeps the same stamp,
    /// so pinning the cached stamp reproduces that timing without racing the clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forceStampCollision(path: string): void { ... }
    /// ```
    fn force_stamp_collision(
        &mut self,
        path: &str,
    ) {
        let metadata =
            std::fs::symlink_metadata(self.dir.path().join(path)).expect("the changed file exists");
        let stamp = stamp_of(&metadata);
        let mut cache = self.cache.lock().expect("the watch cache is not poisoned");
        if let Some(entry) = cache.files.get_mut(path) {
            entry.stamp = Some(stamp);
        }
        for rule in cache.rules.iter_mut().flatten() {
            for (dependency_path, dependency) in rule.files.iter_mut() {
                if dependency_path == path {
                    *dependency = DependencyStamp::Known(Some(stamp));
                }
            }
        }
    }
}

/// What:
///  The events the server wrote into the reading end of the socket pair since the last read.
/// Why:
///  A socket pair lets a test capture a cycle's events without starting a client or a real server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emittedEvents(stream: UnixStream): Event[] { return stream.readAll().split('\n').map(parseEvent); }
/// ```
fn emitted_events(stream: &mut UnixStream) -> Vec<Event> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut buffer: [u8; 4096] = [0; 4096];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => bytes.extend_from_slice(&buffer[..count]),
            Err(error) if error.kind() == ErrorKind::WouldBlock => break,
            Err(error) => panic!("reading the event socket failed: {error}"),
        }
    }
    let text = String::from_utf8(bytes).expect("events are UTF-8");
    let mut events: Vec<Event> = Vec::new();
    for line in text.lines() {
        let message: Value = serde_json::from_str(line).expect("each line is a JSON-RPC message");
        if message["method"] != "event" {
            continue;
        }
        let event =
            Event::from_json(&message["params"]).expect("an event notification carries an event");
        events.push(event);
    }
    return events;
}

/// What:
///  A source change that lands in the same round as the watch's own write is not a hand edit.
/// Why:
///  The own write puts the generated path in `changed` while the source change makes it drift,
/// and the old cycle told the desktop and the output that it was edited by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('does not call the watch own write a hand edit', () => { ... });
/// ```
#[test]
fn watch_own_write_and_source_change_in_one_round_are_not_a_hand_edit() {
    let mut harness = CycleHarness::new();
    let initial = harness.round(&BTreeSet::new());
    assert!(
        initial
            .iter()
            .any(|event| return event.code == "file-written"),
        "the first cycle writes the generated file: {initial:?}"
    );
    assert_eq!(read_text(harness.dir.path(), "CLAUDE.md"), "head\nold\n");
    std::fs::write(harness.dir.path().join("AGENTS.md"), "new\n").expect("the source is writable");
    let mut changed: BTreeSet<String> = BTreeSet::new();
    changed.insert("AGENTS.md".to_string());
    changed.insert("CLAUDE.md".to_string());
    let events = harness.round(&changed);
    let warnings: Vec<&Event> = events
        .iter()
        .filter(|event| return event.code == "generated-file-edited")
        .collect();
    assert!(
        warnings.is_empty(),
        "the watch's own write and the source change share one round and are not a hand edit: {events:?}"
    );
    assert_eq!(read_text(harness.dir.path(), "CLAUDE.md"), "head\nnew\n");
}

/// What:
///  A hand edit that comes right after the watch's own write is still reported and reverted.
/// Why:
///  Excluding the watch's own write must not hide a person's change to the generated file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a hand edit right after the watch write', () => { ... });
/// ```
#[test]
fn a_hand_edit_right_after_the_watch_write_is_still_reported() {
    let mut harness = CycleHarness::new();
    harness.round(&BTreeSet::new());
    std::fs::write(harness.dir.path().join("CLAUDE.md"), "edited by hand\n")
        .expect("the generated file is writable");
    let mut changed: BTreeSet<String> = BTreeSet::new();
    changed.insert("CLAUDE.md".to_string());
    let events = harness.round(&changed);
    assert!(
        events
            .iter()
            .any(|event| return event.code == "generated-file-edited"),
        "a hand edit right after the watch write is reported: {events:?}"
    );
    assert_eq!(read_text(harness.dir.path(), "CLAUDE.md"), "head\nold\n");
}

/// What:
///  A hand edit in the same round as a source change is still reported.
/// Why:
///  A guard that ignored every output path in a round that also changed a source would hide this edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports a hand edit beside a source change in one round', () => { ... });
/// ```
#[test]
fn a_hand_edit_beside_a_source_change_in_one_round_is_still_reported() {
    let mut harness = CycleHarness::new();
    harness.round(&BTreeSet::new());
    std::fs::write(harness.dir.path().join("AGENTS.md"), "new\n").expect("the source is writable");
    std::fs::write(harness.dir.path().join("CLAUDE.md"), "edited by hand\n")
        .expect("the generated file is writable");
    harness.force_stamp_collision("AGENTS.md");
    let mut changed: BTreeSet<String> = BTreeSet::new();
    changed.insert("AGENTS.md".to_string());
    changed.insert("CLAUDE.md".to_string());
    let events = harness.round(&changed);
    assert!(
        events
            .iter()
            .any(|event| return event.code == "generated-file-edited"),
        "a hand edit beside a source change is reported: {events:?}"
    );
    assert_eq!(read_text(harness.dir.path(), "CLAUDE.md"), "head\nnew\n");
}

/// What:
///  A conflicted source change names that source,
///  not the output the watch wrote in its previous round.
/// Why:
///  The watch's own write leaves the output's cached stamp behind;
/// the next round's race check must not turn that output into a pending path named before the conflicted source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the conflicted source, not the output it just wrote', () => { ... });
/// ```
#[test]
fn watch_names_the_conflicted_source_and_not_the_output_it_just_wrote() {
    let mut harness = CycleHarness::new();
    let initial = harness.round(&BTreeSet::new());
    assert!(
        initial
            .iter()
            .any(|event| return event.code == "file-written"),
        "the first cycle writes the generated file: {initial:?}"
    );
    // Captured from `git merge` of two one-line branches with conflicting edits on 2026-12-16 (git 2.56.1).
    let conflicted = "<<<<<<< HEAD\nold\n=======\nnew\n>>>>>>> main\n";
    std::fs::write(harness.dir.path().join("AGENTS.md"), conflicted)
        .expect("write the conflict");
    let mut changed: BTreeSet<String> = BTreeSet::new();
    changed.insert("AGENTS.md".to_string());
    let mut pending = BTreeMap::new();
    let mut announced: BTreeSet<String> = BTreeSet::new();
    run_cycle_after_look(
        harness.dir.path(),
        Some("file-enforcer.config.jsonc"),
        &harness.shared,
        &mut harness.sink,
        &harness.base,
        &mut changed,
        &mut harness.paths,
        &mut harness.notifier,
        &mut harness.last_written,
        &harness.cache,
        &mut pending,
        &mut announced,
        true,
        false,
    );
    // The next loop pass announces any path the round put in `pending` without running another cycle.
    run_cycle_after_look(
        harness.dir.path(),
        Some("file-enforcer.config.jsonc"),
        &harness.shared,
        &mut harness.sink,
        &harness.base,
        &mut changed,
        &mut harness.paths,
        &mut harness.notifier,
        &mut harness.last_written,
        &harness.cache,
        &mut pending,
        &mut announced,
        false,
        false,
    );
    let events = emitted_events(&mut harness.peer);
    let waiting = events
        .iter()
        .find(|event| return event.code == "source-unsettled")
        .unwrap_or_else(|| panic!("no source-unsettled event: {events:?}"));
    assert_eq!(
        waiting.fields.get("path").and_then(Value::as_str),
        Some("AGENTS.md"),
        "{events:?}"
    );
    assert_eq!(
        read_text(harness.dir.path(), "CLAUDE.md"),
        "head\nold\n",
        "the copy must not receive conflict markers"
    );
}
