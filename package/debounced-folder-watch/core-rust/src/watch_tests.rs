// What:     Integration test for `watch.rs`, pulled in by
//           `#[cfg(test)] #[path = "watch_tests.rs"] mod tests;` at the bottom of
//           `watch.rs`. Compiles only under `cargo nextest run` / `cargo test`.
// Why:      Cross the real notify->callback boundary: a FolderWatcher over a throwaway
//           directory must call its change callback when a file appears, proving the live
//           watcher actually fires (not just that it compiles).

// What:     `use super::*;` bring the parent `watch` module's items (FolderWatcher,
//           Duration) into scope.
// Why:      The test constructs a `FolderWatcher` and uses `Duration`.
use super::*;

// What:     `use crate::change_set::DirtyPaths;` brings the set of named paths.
// Why:      The scripted debounce tests build the same `Change::Paths` values the watcher sends.
use crate::change_set::DirtyPaths;

// What:     `use std::ffi::OsStr;` brings the type of one folder name.
// Why:      The questions that say which folders are ignored take one.
use std::ffi::OsStr;

// What:     `use std::collections::VecDeque;` is a first-in, first-out queue.
// Why:      The scripted quiet source hands the debounce loop its answers in order.
use std::collections::VecDeque;

// What:     `use std::sync::mpsc;`. Channel module.
// Why:      The change callback signals the test thread over a channel.
use std::sync::mpsc;

// What:     `use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};`. Clock, deadline and epoch reference.
// Why:      Build a unique throwaway directory name, and bound a retry that waits for a plain write.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

// What:     `#[test] fn watcher_fires_on_file_creation()`. Watch a temp dir and assert the
//           callback runs after a file is created in it.
// Why:      Verify the notify + debouncer pipeline delivers a change to our callback.
#[test]
fn watcher_fires_on_file_creation() {
    // What:     `let nanos = ...as_nanos();`. Unique suffix for the throwaway directory.
    // Why:      Isolate this run's scratch root (THR: verify on a throwaway).
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    // What:     `let dir = crate::test_scratch::scratch_root().join(format!("mp_watch_{nanos}"));`. The dir
    //           to watch.
    // Why:      A real directory the OS watcher can observe.
    let dir = crate::test_scratch::scratch_root().join(format!("mp_watch_{nanos}"));
    // What:     Create the source root before watching it.
    // Why:      The watch target must exist.
    std::fs::create_dir_all(&dir).expect("watch fixture directory should be created");

    // What:     `let (tx, rx) = mpsc::channel::<()>();`. A unit-signal channel.
    // Why:      The callback sends `()` so the test can wait for a change.
    let (tx, rx) = mpsc::channel::<()>();
    // What:     `let mut watcher = FolderWatcher::new(IgnoredFolders::NONE, move |_change| { let _ = tx.send(()); }).expect("watcher");`.
    //           Build the watcher with a callback that signals the channel; `.expect` fails
    //           the test if the OS watcher cannot start.
    // Why:      Exercise the real constructor and handler wiring.
    let mut watcher = FolderWatcher::new(IgnoredFolders::NONE, move |_change| {
        let _ = tx.send(());
    })
    .expect("OS watcher should start");
    // What:     `watcher.watch(&dir);`. Start watching the throwaway directory.
    // Why:      Arm the watch before creating a file.
    watcher.watch(&dir);
    assert!(
        watcher.wait_until_handled(1, Duration::from_secs(10)),
        "the watch should be registered"
    );

    // What:     `std::thread::sleep(Duration::from_millis(ARM_SLACK_MS));`. Brief pause so the
    //           inotify/FSEvents watch is fully armed before the write.
    // Why:      A file created in the gap between watch() and the kernel arming the watch can
    //           be missed; this avoids that race in the test.
    const ARM_SLACK_MS: u64 = 200;
    std::thread::sleep(Duration::from_millis(ARM_SLACK_MS));
    // What:     Create an audio file in the watched directory.
    // Why:      The change the watcher should report.
    std::fs::write(dir.join("new.flac"), b"x").expect("watched fixture should be written");

    // What:     `let got = rx.recv_timeout(Duration::from_secs(WAIT_SECS));`. Wait (bounded)
    //           for the callback. The debounce window is 500ms; the timeout is generous.
    // Why:      A bounded wait is the correct way to await an inherently async OS event.
    const WAIT_SECS: u64 = 10;
    let got = rx.recv_timeout(Duration::from_secs(WAIT_SECS));
    // What:     `assert!(got.is_ok(), ...)`. The callback must have fired.
    // Why:      Proves the notify -> debouncer -> callback path delivers a change.
    assert!(
        got.is_ok(),
        "expected a change callback after creating a file in the watched root"
    );

    // What:     `drop(watcher);` then `std::fs::remove_dir_all(&dir).ok();`. Stop the watcher
    //           and clean up the scratch directory.
    // Why:      Release the OS watch and leave no test droppings.
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     Reading a watched directory does not request a rescan, and a real change afterwards does.
// Why:      The rescan's own walk reads every directory. When reads counted as changes each rescan requested another,
//           and at one million tracks that kept a core busy. The change at the end is the positive control: it proves
//           the watcher was able to report anything at all during the quiet period.
#[test]
fn reading_a_watched_directory_is_not_a_change_but_writing_is() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("mp_watch_reads_{nanos}"));
    std::fs::create_dir_all(dir.join("sub")).expect("watch fixture directory should be created");
    std::fs::write(dir.join("sub").join("a.flac"), b"x").expect("fixture file should be written");
    let (tx, rx) = mpsc::channel::<()>();
    let mut watcher = FolderWatcher::new(IgnoredFolders::NONE, move |_change| {
        let _ = tx.send(());
    })
    .expect("OS watcher should start");
    watcher.watch(&dir);
    assert!(
        watcher.wait_until_handled(1, Duration::from_secs(10)),
        "the watch should be registered"
    );
    assert!(
        rx.recv_timeout(Duration::from_secs(10)).is_ok(),
        "the registration asks for one catch-up rescan"
    );
    for _ in 0..3 {
        let walked: usize = std::fs::read_dir(&dir).expect("root reads").count()
            + std::fs::read_dir(dir.join("sub"))
                .expect("subfolder reads")
                .count();
        assert_eq!(walked, 2);
        let contents: Vec<u8> = std::fs::read(dir.join("sub").join("a.flac")).expect("file reads");
        assert_eq!(contents, b"x");
    }
    let during_reads = rx.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
    assert!(
        during_reads.is_err(),
        "reading directories and files must not request a rescan, but one arrived: {during_reads:?}"
    );
    std::fs::write(dir.join("sub").join("b.flac"), b"y")
        .expect("watched fixture should be written");
    assert!(
        rx.recv_timeout(Duration::from_secs(10)).is_ok(),
        "a created file must request a rescan"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     `struct ScriptedQuietEvents` is a `QuietEvents` source whose answers the test
//           gives in advance.
// Why:      Its events and its quiet timeout happen in the order the test wrote, so the
//           debounce result never depends on thread scheduling or filesystem event delivery.
struct ScriptedQuietEvents {
    // What:     `steps: VecDeque<Result<Change, mpsc::RecvTimeoutError>>`. The scripted
    //           answers in order; `Ok` is a change and `Err` is a timeout or a close.
    // Why:      One queue serves both the first read and each wait within the quiet window.
    steps: VecDeque<Result<Change, mpsc::RecvTimeoutError>>,
}

// What:     `impl QuietEvents for ScriptedQuietEvents`.
// Why:      Lets the debounce loop run over the scripted answers exactly as over a channel.
impl QuietEvents for ScriptedQuietEvents {
    // What:     `fn next(&mut self) -> Result<Change, mpsc::RecvTimeoutError>`. Take the
    //           next scripted answer, or `Disconnected` when the script is empty.
    // Why:      An empty script ends the debounce loop like a closed channel.
    fn next(&mut self) -> Result<Change, mpsc::RecvTimeoutError> {
        // What:     `return self.steps.pop_front().unwrap_or(Err(Disconnected));`. Pop the
        //           first answer or substitute the absent case of `Option`.
        // Why:      The loop needs a result and the script is finite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return steps.shift() ?? "closed";
        // ```
        return self
            .steps
            .pop_front()
            .unwrap_or(Err(mpsc::RecvTimeoutError::Disconnected));
    }

    // What:     `fn next_within(&mut self, _patience: Duration) -> Result<Change, mpsc::RecvTimeoutError>`.
    //           Take the next scripted answer, or `Timeout` when the script is empty.
    // Why:      The script, not a clock, decides whether the quiet window ends.
    fn next_within(
        &mut self,
        _patience: Duration,
    ) -> Result<Change, mpsc::RecvTimeoutError> {
        // What:     `return self.steps.pop_front().unwrap_or(Err(Timeout));`. Pop the first
        //           answer or substitute a quiet timeout.
        // Why:      An empty script means the burst settled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return steps.shift() ?? "timeout";
        // ```
        return self
            .steps
            .pop_front()
            .unwrap_or(Err(mpsc::RecvTimeoutError::Timeout));
    }
}

// What:     `fn collect_reports(source: ScriptedQuietEvents) -> Vec<Change>`. Run the debounce
//           loop over the script and return every report it calls back with.
// Why:      Both deterministic burst tests read the reports the same way.
fn collect_reports(source: ScriptedQuietEvents) -> Vec<Change> {
    // What:     `let (tx, rx) = mpsc::channel::<Change>();`. A channel carries the loop's reports.
    // Why:      The debounce loop runs to completion on this thread and then the test counts them.
    let (tx, rx) = mpsc::channel::<Change>();
    // What:     `debounce_loop_with(source, move |change| { let _ = tx.send(change); });`.
    //           Run the real debounce loop over the scripted source.
    // Why:      The test exercises the same merge and reporting code as production.
    debounce_loop_with(source, move |change| {
        let _ = tx.send(change);
    });
    // What:     `let mut reports: Vec<Change> = Vec::new();`. Collect every report.
    // Why:      A second report from one burst is what the test looks for.
    let mut reports: Vec<Change> = Vec::new();
    // What:     `while let Ok(change) = rx.try_recv() { reports.push(change); }`. Drain the channel.
    // Why:      The loop has finished and dropped its sender.
    while let Ok(change) = rx.try_recv() {
        reports.push(change);
    }
    // What:     `return reports;`. Hand the collected reports to the assertion.
    // Why:      The caller checks how many there are and what they name.
    return reports;
}

// What:     A burst of changes requests one rescan, not one per change.
// Why:      Copying an album writes many files; each rescan walks the whole library.
//           The quiet events are scripted so the test holds whatever timing it needs.
#[test]
fn a_burst_of_changes_requests_one_rescan() {
    // What:     `let dir = crate::test_scratch::scratch_root();`. A folder the test only makes
    //           path names under; no files are written.
    // Why:      The debounce merges paths, not filesystem state.
    let dir = crate::test_scratch::scratch_root();
    // What:     `let mut steps: VecDeque<Result<Change, mpsc::RecvTimeoutError>> = VecDeque::new();`.
    //           The scripted burst: twenty written files then a quiet timeout.
    // Why:      The test controls the order instead of hoping the OS delivers them together.
    let mut steps: VecDeque<Result<Change, mpsc::RecvTimeoutError>> = VecDeque::new();
    // What:     `for number in 0..20 { steps.push_back(Ok(...)); }`. One plain-write change per file.
    // Why:      This is the burst the old watcher test hoped would arrive inside one quiet window.
    for number in 0..20 {
        steps.push_back(Ok(Change::Paths(DirtyPaths::single(
            dir.join(format!("mp_watch_burst_{number}.flac")),
            false,
        ))));
    }
    // What:     `steps.push_back(Err(mpsc::RecvTimeoutError::Timeout));`. End the burst with the
    //           quiet timeout.
    // Why:      The debounce loop emits its one report then.
    steps.push_back(Err(mpsc::RecvTimeoutError::Timeout));
    // What:     `let reports = collect_reports(ScriptedQuietEvents { steps });`. Run the debounce
    //           loop and read its reports.
    // Why:      The loop runs deterministically with no wall-clock wait.
    let reports = collect_reports(ScriptedQuietEvents {
        steps,
    });
    // What:     `assert_eq!(reports.len(), 1, ...);`. A burst is one report.
    // Why:      One report means one rescan request, not one per event.
    assert_eq!(reports.len(), 1, "a burst is one rescan");
    // What:     `let Change::Paths(set) = &reports[0] else { panic!(...) };`. The report must name
    //           paths rather than everything.
    // Why:      These writes were ordinary file writes.
    let Change::Paths(set) = &reports[0] else {
        panic!("a burst of paths is not everything")
    };
    // What:     `assert_eq!(set.len(), 20);`. Every written file is in the union once.
    // Why:      Merging keeps all named paths.
    assert_eq!(set.len(), 20, "all twenty files are named");
}

// What:     Registering a watch is followed by exactly one rescan request, with no change made.
// Why:      A change made while the registration was still running is not seen by the watch; at one million tracks the
//           registration ends long after the scan, so the one rescan catches up. A second request would mean the
//           rescan's own reads are being counted as changes again.
#[test]
fn a_registration_is_followed_by_exactly_one_catch_up_rescan() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("mp_watch_catchup_{nanos}"));
    std::fs::create_dir_all(dir.join("sub")).expect("watch fixture directory should be created");
    std::fs::write(dir.join("sub").join("a.flac"), b"x").expect("fixture file should be written");
    let (tx, rx) = mpsc::channel::<()>();
    let mut watcher = FolderWatcher::new(IgnoredFolders::NONE, move |_change| {
        let _ = tx.send(());
    })
    .expect("OS watcher should start");
    watcher.watch(&dir);
    assert!(
        rx.recv_timeout(Duration::from_secs(10)).is_ok(),
        "one catch-up rescan follows the registration"
    );
    // The rescan this triggers reads every directory, as the real one does.
    assert_eq!(
        std::fs::read_dir(dir.join("sub"))
            .expect("subfolder reads")
            .count(),
        1
    );
    let second = rx.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
    assert!(
        second.is_err(),
        "and no second one, but this arrived: {second:?}"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     `fn watched(tag, files) -> (PathBuf, FolderWatcher, Receiver<Change>)`. A throwaway library with the given
//           files, a watcher on it, and the changes it reports, after the catch-up that follows the registration.
// Why:      The tests below read what the real notify backend names for each kind of change.
fn watched(
    tag: &str,
    files: &[&str],
) -> (std::path::PathBuf, FolderWatcher, mpsc::Receiver<Change>) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("mp_watch_{tag}_{nanos}"));
    for file in files {
        std::fs::create_dir_all(dir.join(file).parent().expect("a file has a folder"))
            .expect("watch fixture directory should be created");
        std::fs::write(dir.join(file), b"first").expect("fixture file should be written");
    }
    let (tx, rx) = mpsc::channel::<Change>();
    let mut watcher = FolderWatcher::new(IgnoredFolders::NONE, move |change| {
        let _ = tx.send(change);
    })
    .expect("OS watcher should start");
    watcher.watch(&dir);
    assert!(
        watcher.wait_until_handled(1, Duration::from_secs(10)),
        "the watch should be registered"
    );
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(10)),
        Ok(Change::Everything),
        "the registration asks for one catch-up of everything"
    );
    return (dir, watcher, rx);
}

// What:     `assert_names_only_plain_writes_to(named, files)` checks that a report names each of `files` as a plain write and
//           nothing else. On Windows the report may also name a folder that holds one of the files, as a plain write too,
//           because Windows reports a folder whose entries were just written as modified; elsewhere the report is exactly
//           the files.
// Why:      The refresh looks at the named paths only, so a stray structural entry would read a whole folder.
fn assert_names_only_plain_writes_to(
    named: &[(std::path::PathBuf, bool)],
    files: &[std::path::PathBuf],
) {
    if !cfg!(windows) {
        let expected: Vec<(std::path::PathBuf, bool)> = files
            .iter()
            .map(|file| return (file.clone(), false))
            .collect();
        assert_eq!(named, expected.as_slice());
        return;
    }
    for file in files {
        assert!(
            named.contains(&(file.clone(), false)),
            "{} is named as a plain write: {named:?}",
            file.display()
        );
    }
    for (path, structural) in named {
        assert!(
            !structural,
            "{} is a plain write, not structural: {named:?}",
            path.display()
        );
        assert!(
            files.iter().any(|file| return file.starts_with(path)),
            "{} is one of the files or a folder holding one: {named:?}",
            path.display()
        );
    }
}

/// What:
/// `A_HANG` bounds how long the plain-write retry waits for the macOS create flag to fade.
/// Why:
/// D184 in `design/decisions.md` holds a wait for another thread or the system open only until a hang,
/// so a loaded machine does not fail a valid run.
const A_HANG: Duration = Duration::from_secs(300);

// What:     A file written in place is reported by its own path and as a write, not as everything.
// Why:      D113: the refresh looks at the named path only, so one replaced file must not name the library.
#[test]
fn a_file_written_in_place_is_reported_by_its_own_path() {
    let (dir, watcher, rx) = watched("write", &["sub/a.flac", "sub/b.flac"]);
    let target = dir.join("sub").join("a.flac");
    // macOS adds the "created" flag of a file made moments ago to the event of a later write, so the first writes
    // read as structural. Repeat the write until a report is a plain write instead of sleeping a fixed 35 s.
    let deadline = Instant::now() + A_HANG;
    let named = loop {
        std::fs::write(&target, b"second, longer").expect("the file is replaced");
        let change = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("a change is reported");
        let Change::Paths(set) = change else {
            panic!("a write is not everything: {change:?}")
        };
        let named = set.sorted();
        let plain = named
            .iter()
            .any(|(path, _structural)| return path == &target)
            && named.iter().all(|(_path, structural)| return !structural);
        if plain || Instant::now() >= deadline {
            break named;
        }
    };
    assert_names_only_plain_writes_to(&named, &[target]);
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     A file replaced by a rename is reported by the target path, as an entry that appeared.
// Why:      Editors and downloaders write a temporary file and rename it over the target.
#[test]
fn a_file_replaced_by_a_rename_is_reported_by_the_target_path() {
    let (dir, watcher, rx) = watched("rename", &["a.flac"]);
    std::fs::write(dir.join("a.flac.tmp"), b"replacement").expect("the temporary file is written");
    std::fs::rename(dir.join("a.flac.tmp"), dir.join("a.flac")).expect("renamed over the target");
    let change = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("a change is reported");
    let Change::Paths(set) = change else {
        panic!("a rename is not everything: {change:?}")
    };
    let named = set.sorted();
    assert!(
        named.contains(&(dir.join("a.flac"), true)),
        "the target is named: {named:?}"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     A folder that is created and filled is reported by the folder, and a file removed by its path.
// Why:      The watch of a new folder does not exist yet when its files are written, so the folder is what is named.
#[test]
fn a_new_folder_and_a_removed_file_are_reported_as_entries_that_appeared_and_went() {
    let (dir, watcher, rx) = watched("folder", &["a.flac", "b.flac"]);
    std::fs::create_dir_all(dir.join("album")).expect("the folder is created");
    std::fs::write(dir.join("album").join("x.flac"), b"x").expect("the file is written");
    std::fs::remove_file(dir.join("b.flac")).expect("the file is removed");
    let change = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("a change is reported");
    let Change::Paths(set) = change else {
        panic!("not everything: {change:?}")
    };
    let named = set.sorted();
    assert!(
        named.contains(&(dir.join("album"), true)),
        "the new folder is named: {named:?}"
    );
    assert!(
        named.contains(&(dir.join("b.flac"), true)),
        "the removed file is named: {named:?}"
    );
    assert!(
        !named
            .iter()
            .any(|(path, _)| return path.file_name().is_some_and(|name| return name == "a.flac")),
        "an untouched file is not named"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     Reading the files and folders of a watched library reports nothing, and a write afterwards does.
// Why:      The refresh's own reads must never request another refresh; the write at the end is the positive control.
#[test]
fn reads_report_no_change_but_the_write_after_them_does() {
    let (dir, watcher, rx) = watched("reads", &["sub/a.flac"]);
    for _ in 0..3 {
        assert_eq!(
            std::fs::read_dir(dir.join("sub")).expect("reads").count(),
            1
        );
        assert_eq!(
            std::fs::read(dir.join("sub").join("a.flac")).expect("reads"),
            b"first"
        );
        assert!(std::fs::symlink_metadata(dir.join("sub").join("a.flac")).is_ok());
    }
    let during_reads = rx.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
    assert!(
        during_reads.is_err(),
        "reads are not changes, but this arrived: {during_reads:?}"
    );
    std::fs::write(dir.join("sub").join("a.flac"), b"changed").expect("the file is written");
    assert!(matches!(
        rx.recv_timeout(Duration::from_secs(10)),
        Ok(Change::Paths(_))
    ));
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     A burst of writes to the same few files is one report that names each file once.
// Why:      The debounce merges the burst into the union of what was named.
//           The quiet events are scripted so a held-back delivery cannot split the burst
//           into two reports and the test does not depend on scheduling luck.
#[test]
fn a_burst_of_writes_is_one_report_naming_each_file_once() {
    // What:     `let dir = crate::test_scratch::scratch_root();`. The folder the fake paths sit in.
    // Why:      The debounce merges path values; no files need writing.
    let dir = crate::test_scratch::scratch_root();
    // What:     `let first: PathBuf = dir.join("a.flac");` and `let second: PathBuf = dir.join("b.flac");`.
    //           The two written files of the burst.
    // Why:      The assertions compare the report against these exact paths.
    let first: PathBuf = dir.join("mp_watch_burst_a.flac");
    let second: PathBuf = dir.join("mp_watch_burst_b.flac");
    // What:     `let mut steps: VecDeque<Result<Change, mpsc::RecvTimeoutError>> = VecDeque::new();`.
    //           The scripted burst: fifty rounds of writing both files, then the quiet timeout.
    // Why:      The order is fixed by the test rather than by the OS watcher's delivery time.
    let mut steps: VecDeque<Result<Change, mpsc::RecvTimeoutError>> = VecDeque::new();
    // What:     `for _round in 0..50 { ... }`. Script each write as a plain-write path change.
    // Why:      Every path is named many times; the union must still name each once.
    for _round in 0..50 {
        steps.push_back(Ok(Change::Paths(DirtyPaths::single(first.clone(), false))));
        steps.push_back(Ok(Change::Paths(DirtyPaths::single(second.clone(), false))));
    }
    // What:     `steps.push_back(Err(mpsc::RecvTimeoutError::Timeout));`. End the burst with the
    //           quiet timeout.
    // Why:      The debounce loop emits its one report then.
    steps.push_back(Err(mpsc::RecvTimeoutError::Timeout));
    // What:     `let reports = collect_reports(ScriptedQuietEvents { steps });`. Run the debounce
    //           loop and read its reports.
    // Why:      The loop runs deterministically with no wall-clock wait.
    let reports = collect_reports(ScriptedQuietEvents {
        steps,
    });
    // What:     `assert_eq!(reports.len(), 1, "and only one report");`. One burst is one report.
    // Why:      This is the assertion the old wall-clock test made and could not guarantee.
    assert_eq!(reports.len(), 1, "and only one report");
    // What:     `let Change::Paths(set) = &reports[0] else { panic!(...) };`. The report must
    //           name plain-write paths.
    // Why:      A plain write needs no folder look.
    let Change::Paths(set) = &reports[0] else {
        panic!("a write is not everything")
    };
    // What:     `assert_names_only_plain_writes_to(&set.sorted(), &[first, second]);`. The one
    //           report names each file once as a plain write.
    // Why:      It verifies both the union and the classification.
    assert_names_only_plain_writes_to(&set.sorted(), &[first, second]);
}

// What:     The name the tests below ignore.
// Why:      A program's own folder, which must wake nothing.
fn is_own(name: &OsStr) -> bool {
    return name == ".own";
}

// What:     A real write into an ignored folder reports nothing, and a write beside it afterwards does.
// Why:      The unit tests of `change_set.rs` show what is left out; this shows that the running watcher leaves it out.
//           The write at the end is the positive control.
#[test]
fn the_running_watcher_reports_nothing_of_an_ignored_folder() {
    for ignored in [
        IgnoredFolders {
            anywhere: is_own,
            ..IgnoredFolders::NONE
        },
        IgnoredFolders {
            below_the_watched_folder: is_own,
            ..IgnoredFolders::NONE
        },
    ] {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        let dir = crate::test_scratch::scratch_root().join(format!("watch_ignored_{nanos}"));
        std::fs::create_dir_all(dir.join(".own"))
            .expect("watch fixture directory should be created");
        let (tx, rx) = mpsc::channel::<Change>();
        let mut watcher = FolderWatcher::new(ignored, move |change| {
            let _ = tx.send(change);
        })
        .expect("OS watcher should start");
        watcher.watch(&dir);
        assert!(watcher.wait_until_handled(1, Duration::from_secs(10)));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(10)),
            Ok(Change::Everything)
        );
        std::fs::write(dir.join(".own").join("a"), b"x").expect("the file is written");
        let ignored_write = rx.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
        assert!(
            ignored_write.is_err(),
            "a write into an ignored folder is no change, but this arrived: {ignored_write:?}"
        );
        std::fs::write(dir.join("b"), b"y").expect("the file is written");
        let change = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("a change is reported");
        let Change::Paths(set) = change else {
            panic!("a write is not everything: {change:?}")
        };
        assert!(
            set.sorted()
                .iter()
                .all(|(path, _)| return !path.starts_with(dir.join(".own"))),
            "nothing of the ignored folder is named: {set:?}"
        );
        drop(watcher);
        std::fs::remove_dir_all(&dir).ok();
    }
}

// What:     After `unwatch` a change is not reported; after a `watch` of a folder that is not there, nothing is either.
// Why:      The watch is taken away for a drive that is leaving, and a failed registration must not ask for a look.
#[test]
fn an_unwatched_folder_and_a_folder_that_is_not_there_report_nothing() {
    let (dir, mut watcher, rx) = watched("unwatch", &["a"]);
    watcher.unwatch();
    assert!(watcher.wait_until_handled(2, Duration::from_secs(10)));
    std::fs::write(dir.join("a"), b"unwatched").expect("the file is written");
    let unwatched = rx.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
    assert!(
        unwatched.is_err(),
        "nothing is watched, but this arrived: {unwatched:?}"
    );
    watcher.watch(&dir.join("not-there"));
    assert!(watcher.wait_until_handled(3, Duration::from_secs(10)));
    assert!(
        !watcher.wait_until_handled(4, Duration::from_millis(1)),
        "a request that was never given is never handled"
    );
    std::fs::write(dir.join("a"), b"changed").expect("the file is written");
    let after = rx.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
    assert!(
        after.is_err(),
        "nothing is watched, but this arrived: {after:?}"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

// What:     the tests of `watch_as_read`: a program that reads the folder itself tells each folder before it lists it.
//
// In TS you'd write (pseudocode):
// ```ts
// // as_read.test.ts
// ```

/// A fresh fixture folder,
/// a watcher of it that sends what it is told,
/// and the receiving end.
fn read_folder_fixture(name: &str) -> (std::path::PathBuf, FolderWatcher, mpsc::Receiver<Change>) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!("mp_{name}_{nanos}"));
    std::fs::create_dir_all(dir.join("album")).expect("watch fixture directory should be created");
    let (tx, rx) = mpsc::channel::<Change>();
    let watcher = FolderWatcher::new(IgnoredFolders::NONE, move |change| {
        let _ = tx.send(change);
    })
    .expect("OS watcher should start");
    return (dir, watcher, rx);
}

/// Whether a report naming `path` arrives before the changes go quiet.
fn is_told_of(
    changes: &mpsc::Receiver<Change>,
    path: &std::path::Path,
) -> bool {
    while let Ok(change) = changes.recv_timeout(Duration::from_secs(3)) {
        let Change::Paths(paths) = change else {
            continue;
        };
        if paths.sorted().iter().any(|(told, _)| return told == path) {
            return true;
        }
    }
    return false;
}

#[test]
fn a_folder_that_is_read_needs_no_catch_up_and_its_changes_are_told() {
    let (dir, mut watcher, changes) = read_folder_fixture("as_read");
    let known = watcher.watch_as_read(&dir);
    known.about_to_list(&dir);
    known.about_to_list(&dir.join("album"));
    // FSEvents also tells what was made shortly before its stream began, here the fixture's own folders:
    // those are real changes and no catch-up, which is a report of everything.
    let early = changes.recv_timeout(Duration::from_millis(2 * DEBOUNCE_MS + 500));
    let only_the_fixtures_folders = matches!(&early, Ok(Change::Paths(made))
        if made.sorted().iter().all(|(path, _)| return *path == dir || *path == dir.join("album")));
    assert!(
        early.is_err() || (!crate::as_read::ONE_FOLDER_AT_A_TIME && only_the_fixtures_folders),
        "nothing is reported for the registration itself: {early:?}"
    );
    let song = dir.join("album").join("new.flac");
    std::fs::write(&song, b"x").expect("fixture file should be written");
    assert!(
        is_told_of(&changes, &song),
        "a song in a folder that was told is reported"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_song_added_below_the_folder_just_after_the_walk_is_told() {
    let (dir, mut watcher, changes) = read_folder_fixture("just_after_the_walk");
    let known = watcher.watch_as_read(&dir);
    known.about_to_list(&dir);
    known.about_to_list(&dir.join("album"));
    // No pause before the write.
    // Where folders are watched one by one, this fails when the walk's folder is not watched by then.
    // FSEvents tells a change made shortly before its stream too, so it cannot show the wait on macOS.
    let song = dir.join("album").join("new.flac");
    std::fs::write(&song, b"x").expect("fixture file should be written");
    assert!(
        is_told_of(&changes, &song),
        "a song added just after the walk is reported"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_folder_that_appears_later_is_watched_with_what_lies_below_it() {
    let (dir, mut watcher, changes) = read_folder_fixture("appears");
    let known = watcher.watch_as_read(&dir);
    known.about_to_list(&dir);
    let new = dir.join("new album");
    std::fs::create_dir_all(new.join("disc")).expect("fixture folder should be created");
    assert!(is_told_of(&changes, &new), "the new folder is reported");
    while changes.recv_timeout(Duration::from_secs(2)).is_ok() {}
    let song = new.join("disc").join("one.flac");
    std::fs::write(&song, b"x").expect("fixture file should be written");
    assert!(
        is_told_of(&changes, &song),
        "a song deep in the new folder is reported"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

/// What:
///     How many inotify watches this test process holds.
///     `/proc/self/fdinfo/<n>` has one line starting `inotify wd:` for each watch of an inotify file descriptor.
/// Why:
///     The test proves that a folder appearing under a named-only watch adds no kernel watch,
///     which a report alone would not show because an unwatched folder simply stays quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inotifyWatchesOfThisProcess(): number { /* read /proc/self/fdinfo */ }
/// ```
#[cfg(target_os = "linux")]
fn inotify_watches_of_this_process() -> usize {
    // `0usize` is a whole number starting at zero, the count of watches.
    let mut total: usize = 0;
    // `read_dir` lists every open file descriptor of this test process.
    let entries = std::fs::read_dir("/proc/self/fdinfo").expect("list this process's fdinfo");
    for entry in entries.flatten() {
        // `read_to_string` reads one descriptor's info; a descriptor closed between the listing and the read is skipped.
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        // `.lines()` walks each line and `.starts_with` keeps the ones that name a watch of an inotify descriptor.
        total += text
            .lines()
            .filter(|line| return line.starts_with("inotify wd:"))
            .count();
    }
    return total;
}

#[test]
#[cfg(target_os = "linux")]
fn a_folder_appearing_later_adds_no_watch_when_only_named_folders_are_watched() {
    let (dir, mut watcher, changes) = read_folder_fixture("named_only");
    // This watch is told of `dir` and `album` only, and leaves every folder that merely appears unwatched.
    let known = watcher.watch_as_read_only_named_folders(&dir);
    known.about_to_list(&dir);
    known.about_to_list(&dir.join("album"));
    let before = inotify_watches_of_this_process();
    // One folder with two hundred folders nested below it, as a clone in the home folder makes.
    let new = dir.join("new music");
    let mut deepest = new.clone();
    for number in 0..200 {
        // `format!` builds each nested folder's name; `.join` appends it.
        deepest = deepest.join(format!("disc-{number}"));
    }
    std::fs::create_dir_all(&deepest).expect("the nested fixture folders should be created");
    // Wait until the watcher has reported the new top folder, so any watch the old behaviour made stands.
    assert!(
        is_told_of(&changes, &new),
        "the new folder in the watched folder is reported"
    );
    let after = inotify_watches_of_this_process();
    assert_eq!(
        after, before,
        "a folder appearing with everything in it adds no watch: {before} before, {after} after"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_renamed_folder_is_told_under_its_new_name_only() {
    let (dir, mut watcher, changes) = read_folder_fixture("renamed");
    let known = watcher.watch_as_read(&dir);
    known.about_to_list(&dir);
    known.about_to_list(&dir.join("album"));
    std::fs::rename(dir.join("album"), dir.join("renamed"))
        .expect("fixture folder should be renamed");
    while changes.recv_timeout(Duration::from_secs(3)).is_ok() {}
    std::fs::write(dir.join("renamed").join("one.flac"), b"x")
        .expect("fixture file should be written");
    let mut told: Vec<std::path::PathBuf> = Vec::new();
    while let Ok(Change::Paths(paths)) = changes.recv_timeout(Duration::from_secs(3)) {
        told.extend(paths.sorted().into_iter().map(|(path, _)| return path));
    }
    assert!(
        told.contains(&dir.join("renamed").join("one.flac")),
        "told under the new name: {told:?}"
    );
    assert!(
        !told
            .iter()
            .any(|path| return path.starts_with(dir.join("album"))),
        "not under the old one: {told:?}"
    );
    drop(watcher);
    std::fs::remove_dir_all(&dir).ok();
}
