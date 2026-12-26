// What:     Scale test of one refresh event at 1,000,000 tracks, pulled in by `lib.rs` for test builds.
//           The queue is a million synthetic tracks in the walk's order under a throwaway folder; the folder holds only the
//           files the test changes. The test times the whole controller handler for one `SourceChanged` (planning, queue
//           edit and the start of the sweep), the way the engine thread runs it, and the time until the new measure arrives.
// Why:      1,000 artists and 1,000,000 tracks are normal operation (D112), so the normal suite holds this test. A refresh
//           after one replaced file used to walk and stat the whole library (seconds of the engine thread and tens of
//           CPU seconds); it must cost milliseconds, and the run-to-run spread is printed so a bar is read against it.

use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use crate::change_plan::{
    Plan,
    apply_plan,
};
use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::page_index::PageIndex;
use crate::peakcache::CacheHandle;
use crate::prepared_track_list::PreparedList;
use crate::refresh_scale_support::{
    ROOT,
    million_library,
};
use crate::relpath::display_names_below;
use crate::sweep_report::SweepReport;
use monochromatic_debounced_folder_watch::{
    Change,
    DirtyPaths,
};

/// The runs per measurement:
/// the host is shared,
/// so the spread of five runs shows how far a median can be trusted.
/// A debug build runs three,
/// because its timings are informational and the suite must stay short.
const RUNS: usize = if cfg!(debug_assertions) { 3 } else { 5 };

/// The runs of the add and delete measurement:
/// each rebuilds the list and announces it,
/// which takes seconds without optimization.
const LIST_RUNS: usize = if cfg!(debug_assertions) { 2 } else { 5 };

/// What:
/// the bar for the engine-thread cost of one replaced file.
/// Why:
/// measured in release at 1,000,000 tracks the handler takes about a millisecond;
/// the bar is tens of times that,
/// so host noise does not fail it and a return of the walk (more than a second) does.
/// The debug bar allows unoptimized code.
const REPLACE_BAR: Duration = if cfg!(debug_assertions) {
    Duration::from_millis(500)
} else {
    Duration::from_millis(50)
};

/// The bar for the longest turn of the engine's thread while a change is taken in:
/// until that turn ends no press is answered.
/// A turn takes about what the change costs,
/// whatever the size of the library,
/// so a list made or gone through on that thread fails it in either build.
const TURN_BAR: Duration = if cfg!(debug_assertions) {
    Duration::from_millis(400)
} else {
    Duration::from_millis(50)
};

/// The most tracks a turn of the engine's thread may go through while a change of a thousand files is taken in.
/// It counts what `crate::walked::note` is told,
/// which is the same in a debug build as in a release build.
/// A turn that goes through the list is told a million.
const TURN_WALKED_BAR: u64 = 10_000;

/// What:
/// `spread` prints the median with the minimum and maximum of the samples in milliseconds and returns the median.
/// Why:
/// the report quotes the spread of the runs.
fn spread(
    label: &str,
    samples: &mut [Duration],
) -> Duration {
    samples.sort();
    let ms = |value: Duration| return value.as_secs_f64() * 1000.0;
    let median = samples[samples.len() / 2];
    println!(
        "REFRESH {label}: median {:.3} ms, min {:.3} ms, max {:.3} ms over {} runs",
        ms(median),
        ms(samples[0]),
        ms(samples[samples.len() - 1]),
        samples.len()
    );
    return median;
}

/// What:
/// `Scale` is a controller over a million-track queue,
/// the folder holding the files the test changes,
/// and what the controller's sweeps reported.
/// Why:
/// each measurement needs the controller,
/// the folder and the reports to hand back to it.
struct Scale {
    controller: Controller,
    folder: PathBuf,
    tracks: Vec<PathBuf>,
    reports: Arc<Mutex<Vec<SweepReport>>>,
    updates: Arc<Mutex<Vec<Update>>>,
    pumped: usize,
}

/// Methods of `Scale`.
impl Scale {
    /// What:
    /// `new` builds the controller with the library moved under a fresh folder.
    /// Why:
    /// the planner asks the real disk about named paths,
    /// so the changed files must exist there.
    fn new(tag: &str) -> Scale {
        crate::logging::init();
        let nanos: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| return elapsed.as_nanos());
        let folder = crate::test_scratch::scratch_root().join(format!(
            "mp-refresh-scale-{}-{nanos}-{tag}",
            std::process::id()
        ));
        std::fs::create_dir_all(&folder).expect("the folder is created");
        let tracks: Vec<PathBuf> = million_library()
            .into_iter()
            .map(|path| return folder.join(path.strip_prefix(ROOT).expect("below the root")))
            .collect();
        let reports: Arc<Mutex<Vec<SweepReport>>> = Arc::new(Mutex::new(Vec::new()));
        let updates: Arc<Mutex<Vec<Update>>> = Arc::new(Mutex::new(Vec::new()));
        let update_sink = Arc::clone(&updates);
        let mut controller = Controller::new(
            Box::new(move |update| {
                if matches!(update, Update::Measures(_)) {
                    update_sink
                        .lock()
                        .expect("the sink is not poisoned")
                        .push(update);
                }
            }),
            None,
            CacheHandle::open_degraded(),
        );
        let report_sink = Arc::clone(&reports);
        controller.sweep_sink = Arc::new(move |report| {
            report_sink
                .lock()
                .expect("the sink is not poisoned")
                .push(report);
        });
        controller.source_root = Some(folder.clone());
        // The queue names its rows from the opened folder, as it does once the player has opened one.
        // Without this every list made for the folder is made again on the engine's thread.
        controller.queue.set_display_root(Some(folder.clone()));
        controller.queue.set_tracks(tracks.clone());
        controller.queue.clear_selection();
        return Scale {
            controller,
            folder,
            tracks,
            reports,
            updates,
            pumped: 0,
        };
    }

    /// What:
    /// `put` writes a real fixture file at the track's path.
    /// Why:
    /// a replaced or added file has to exist for the planner to find it.
    fn put(
        &self,
        path: &PathBuf,
        fixture: &str,
    ) {
        std::fs::create_dir_all(path.parent().expect("a track has a folder"))
            .expect("the folder is created");
        std::fs::copy(PathBuf::from("fixture").join(fixture), path).expect("the fixture is copied");
    }

    /// What:
    /// `pump` hands the controller the sweep reports that arrived since the last call.
    /// Why:
    /// the end of a sweep is how the next one is allowed to start.
    fn pump(&mut self) {
        let waiting: Vec<SweepReport> =
            self.reports.lock().expect("the sink is not poisoned")[self.pumped..].to_vec();
        for report in waiting {
            self.pumped += 1;
            self.controller.handle_command(Command::SweepReport(report));
        }
    }

    /// What:
    /// `wait_for_measure` pumps until a measure with a peak arrived for the path,
    /// and says how long it took.
    /// Why:
    /// the person sees the new peak when that update arrives.
    fn wait_for_measure(
        &mut self,
        path: &PathBuf,
        started: Instant,
    ) -> Duration {
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            self.pump();
            let seen = self.updates.lock().expect("the sink is not poisoned").iter().any(|update| {
                return matches!(update, Update::Measures(list) if list.iter().any(|(found, measure)| return found == path && measure.peak_dbtp.is_some()));
            });
            if seen {
                return started.elapsed();
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        panic!("the measure of {} did not arrive", path.display());
    }

    /// What:
    /// `wait_idle` pumps until the coalescer has no sweep running.
    /// Why:
    /// the next run starts a fresh sweep,
    /// so the previous one must have ended.
    fn wait_idle(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            self.pump();
            if self.controller.refresh.is_idle() {
                return;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        panic!("the refresh sweep did not end");
    }
}

/// What one change cost:
/// the longest turn of the engine's thread,
/// the most tracks a turn went through,
/// and how long it took until the window was told the list.
struct Taken {
    longest_turn: Duration,
    walked: u64,
    listed_after: Duration,
}

impl Taken {
    /// Run one call of the controller as the engine's thread would and keep it if it is the longest so far.
    ///
    /// `impl FnOnce(&mut Controller)` accepts any closure that is lent the controller and runs once;
    /// `&mut` lends a value so that it can be changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// turn(controller: Controller, call: (controller: Controller) => void): void
    /// ```
    fn turn(
        &mut self,
        controller: &mut Controller,
        call: impl FnOnce(&mut Controller),
    ) {
        // Forget what was counted before this turn.
        let _before: u64 = crate::walked::taken();
        let started = Instant::now();
        call(controller);
        // `.max` answers the larger of two values.
        self.longest_turn = self.longest_turn.max(started.elapsed());
        self.walked = self.walked.max(crate::walked::taken());
    }
}

/// Methods of `Scale` that drive it as the engine's thread does.
impl Scale {
    /// Report the named paths as the watcher would and take turns until the answer is applied.
    /// Unlike `handle_command` in the other tests,
    /// nothing here waits on the engine's thread for the thread that asks the drive,
    /// so a turn holds only what the engine's thread does itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// change(label: string, named: string[]): Taken
    /// ```
    fn change(
        &mut self,
        label: &str,
        named: &[PathBuf],
    ) -> Taken {
        let mut change: Change = Change::Paths(DirtyPaths::default());
        for path in named {
            // `.clone()` copies the path, and `merge` joins two changes into one.
            change = change.merge(Change::Paths(DirtyPaths::single(path.clone(), true)));
        }
        let mut taken: Taken = Taken {
            longest_turn: Duration::ZERO,
            walked: 0,
            listed_after: Duration::ZERO,
        };
        let started = Instant::now();
        // `move` gives the closure its own `change`.
        taken.turn(&mut self.controller, move |controller| {
            controller.handle_command(Command::SourceChanged(change));
        });
        let deadline = Instant::now() + Duration::from_secs(120);
        while !self.controller.folder_questions.is_idle() {
            assert!(Instant::now() < deadline, "no answer for {label}");
            taken.turn(&mut self.controller, |controller| {
                // Whether anything was handled does not matter here.
                let _handled: bool = controller.poll_folder_answers();
            });
            std::thread::sleep(Duration::from_micros(200));
        }
        taken.listed_after = started.elapsed();
        // The sweep the change started ends before the next change.
        let reports = Instant::now() + Duration::from_secs(120);
        while !self.controller.refresh.is_idle() {
            assert!(Instant::now() < reports, "the sweep of {label} did not end");
            let waiting: Vec<SweepReport> =
                self.reports.lock().expect("the sink is not poisoned")[self.pumped..].to_vec();
            for report in waiting {
                self.pumped += 1;
                taken.turn(&mut self.controller, move |controller| {
                    controller.handle_command(Command::SweepReport(report));
                });
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        println!(
            "REFRESH {label}: longest turn of the engine's thread {:.3} ms, {} tracks gone through, listed after {:.0} ms",
            taken.longest_turn.as_secs_f64() * 1000.0,
            taken.walked,
            taken.listed_after.as_secs_f64() * 1000.0,
        );
        return taken;
    }
}

/// Removes the folder when the test ends.
impl Drop for Scale {
    /// What:
    /// `drop` removes the folder.
    /// Why:
    /// tests leave no files behind.
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.folder).ok();
    }
}

#[test]
fn one_replaced_file_in_a_million_tracks_costs_milliseconds_not_a_walk() {
    let mut scale = Scale::new("replace");
    assert_eq!(scale.controller.queue.len(), 1_000_000);
    let fixtures = ["tone.wav", "tone.mp3", "tone.opus", "tone.ogg", "tone.flac"];
    let mut handler: Vec<Duration> = Vec::new();
    let mut shown: Vec<Duration> = Vec::new();
    for run in 0..RUNS {
        let path: PathBuf = scale.tracks[scale.tracks.len() * (run + 1) / (RUNS + 1)].clone();
        scale.put(&path, fixtures[run % fixtures.len()]);
        scale
            .updates
            .lock()
            .expect("the sink is not poisoned")
            .clear();
        let started = Instant::now();
        scale
            .controller
            .handle_command(Command::SourceChanged(Change::Paths(DirtyPaths::single(
                path.clone(),
                false,
            ))));
        handler.push(started.elapsed());
        shown.push(scale.wait_for_measure(&path, started));
        scale.wait_idle();
    }
    let median = spread(
        "one replaced file at 1,000,000 tracks: engine-thread handler",
        &mut handler,
    );
    spread(
        "one replaced file at 1,000,000 tracks: handler until the new peak is shown",
        &mut shown,
    );
    assert!(
        median <= REPLACE_BAR,
        "the handler took {median:?} for one replaced file; a walk of the library would take over a second"
    );
    assert_eq!(
        scale.controller.queue.len(),
        1_000_000,
        "the list did not change"
    );
}

#[test]
fn one_added_and_one_deleted_file_in_a_million_tracks_edit_the_list_in_place() {
    // Wine can keep a just-deleted file's name visible while a handle to it closes,
    // so the next change still sees the added track.
    if crate::wine_for_tests::runs_under_wine() {
        eprintln!(
            "skipped: under Wine a deleted open file's name can stay visible until its handle closes"
        );
        return;
    }
    let mut scale = Scale::new("add-delete");
    // The thread that asks the drive is not waited for on the engine's thread.
    scale
        .controller
        .folder_questions
        .answers_are_polled_in_a_test = true;
    let mut added: Vec<Duration> = Vec::new();
    let mut deleted: Vec<Duration> = Vec::new();
    // How long until the window is told the list: printed, and no press waits for it.
    let mut listed: Vec<Duration> = Vec::new();
    for run in 0..LIST_RUNS {
        let neighbour: PathBuf =
            scale.tracks[scale.tracks.len() * (run + 1) / (LIST_RUNS + 1)].clone();
        let path: PathBuf = neighbour.with_file_name(format!("zz added {run}.wav"));
        scale.put(&path, "tone.wav");
        // `std::slice::from_ref` lends one value as a list of one.
        let addition: Taken = scale.change("an added file", std::slice::from_ref(&path));
        added.push(addition.longest_turn);
        listed.push(addition.listed_after);
        assert_eq!(
            scale.controller.queue.len(),
            1_000_000 + 1,
            "the file is listed"
        );
        std::fs::remove_file(&path).expect("removed");
        let deletion: Taken = scale.change("a deleted file", std::slice::from_ref(&path));
        deleted.push(deletion.longest_turn);
        listed.push(deletion.listed_after);
        assert_eq!(scale.controller.queue.len(), 1_000_000, "and unlisted");
    }
    let added_median = spread(
        "one added file at 1,000,000 tracks: longest turn of the engine's thread",
        &mut added,
    );
    let deleted_median = spread(
        "one deleted file at 1,000,000 tracks: longest turn of the engine's thread",
        &mut deleted,
    );
    spread(
        "one added or deleted file at 1,000,000 tracks: until the window is told the list",
        &mut listed,
    );
    assert!(
        added_median <= TURN_BAR,
        "an added file took {added_median:?}"
    );
    assert!(
        deleted_median <= TURN_BAR,
        "a deleted file took {deleted_median:?}"
    );
}

/// Where the time of the thread that makes a list goes:
/// each step of one added file,
/// timed on its own.
/// `#[ignore]` leaves it out of a run unless it is asked for by name.
#[test]
#[ignore = "a measurement, run by name on a release build"]
fn measure_the_parts_of_a_list_with_one_more_track() {
    let folder: PathBuf = PathBuf::from(ROOT);
    let tracks: Vec<PathBuf> = million_library();
    let added: PathBuf = tracks[tracks.len() / 2].with_file_name("zz added.wav");
    // `Plan { .. }` builds the record; `..Default::default()` leaves the other fields empty.
    let plan: Plan = Plan {
        added: vec![added],
        ..Plan::default()
    };
    for run in 0..5 {
        let started = Instant::now();
        let copy: Vec<PathBuf> = tracks.to_vec();
        let copied = started.elapsed();
        let edited: Vec<PathBuf> = apply_plan(copy, &folder, &plan);
        let applied = started.elapsed();
        let unnamed: PreparedList = PreparedList::prepare_unnamed(edited, Some(&folder));
        let paged = started.elapsed();
        let names: Vec<String> = display_names_below(&unnamed.tracks, unnamed.index.prefix_len);
        let named = started.elapsed();
        let index: PageIndex = PageIndex::build(&names);
        let indexed = started.elapsed();
        println!(
            "REFRESH parts, run {run}: copy {} ms, edit {} ms, pages and order {} ms, names {} ms, page index of the names {} ms, {} pages",
            copied.as_millis(),
            (applied - copied).as_millis(),
            (paged - applied).as_millis(),
            (named - paged).as_millis(),
            (indexed - named).as_millis(),
            index.page_count(),
        );
    }
}

/// The changes a person makes to a library,
/// each taken in without holding the engine's thread.
#[test]
fn no_change_in_a_million_tracks_holds_the_engines_thread() {
    let mut scale = Scale::new("turns");
    // The thread that asks the drive is not waited for on the engine's thread.
    scale
        .controller
        .folder_questions
        .answers_are_polled_in_a_test = true;
    // `.to_path_buf()` makes an owned copy of the borrowed folder of a track.
    let artist: PathBuf = scale.tracks[scale.tracks.len() / 2]
        .parent()
        .expect("a track has a folder")
        .to_path_buf();
    // The first folder below the root that holds this track: the whole of one artist.
    let below: PathBuf = scale.tracks[scale.tracks.len() / 4]
        .strip_prefix(&scale.folder)
        .expect("below the root")
        .to_path_buf();
    // `.components().next()` is the first part of the path.
    let gone_artist: PathBuf = scale
        .folder
        .join(below.components().next().expect("a folder"));
    let mut listed: usize = scale.controller.queue.len();
    let mut all: Vec<(&str, Taken)> = Vec::new();

    let one: PathBuf = artist.join("zz one.wav");
    scale.put(&one, "tone.wav");
    all.push((
        "one file added",
        scale.change("one file added", std::slice::from_ref(&one)),
    ));
    listed += 1;
    assert_eq!(scale.controller.queue.len(), listed);

    let renamed: PathBuf = artist.join("zz one renamed.wav");
    std::fs::rename(&one, &renamed).expect("renamed");
    all.push((
        "one file renamed",
        scale.change("one file renamed", &[one.clone(), renamed.clone()]),
    ));
    assert_eq!(scale.controller.queue.len(), listed);
    assert!(
        scale.controller.queue.position_of_path(&renamed).is_some(),
        "the new name is listed"
    );

    std::fs::remove_file(&renamed).expect("removed");
    all.push((
        "one file deleted",
        scale.change("one file deleted", std::slice::from_ref(&renamed)),
    ));
    listed -= 1;
    assert_eq!(scale.controller.queue.len(), listed);

    let mut many: Vec<PathBuf> = Vec::new();
    for number in 0..1_000 {
        let path: PathBuf = artist.join(format!("zz many {number:04}.wav"));
        // `b""` is an empty string of bytes: an empty file is listed like any other.
        std::fs::write(&path, b"").expect("written");
        many.push(path);
    }
    all.push((
        "1,000 files added",
        scale.change("1,000 files added", &many),
    ));
    listed += 1_000;
    assert_eq!(scale.controller.queue.len(), listed);

    let album: PathBuf = artist.join("zz album");
    std::fs::create_dir_all(&album).expect("the folder is created");
    for number in 0..12 {
        std::fs::write(album.join(format!("{number:02}.wav")), b"").expect("written");
    }
    scale.change("an album of 12 added", std::slice::from_ref(&album));
    listed += 12;
    assert_eq!(scale.controller.queue.len(), listed);
    let other: PathBuf = artist.join("zz album renamed");
    std::fs::rename(&album, &other).expect("renamed");
    all.push((
        "a folder of 12 renamed",
        scale.change("a folder of 12 renamed", &[album, other.clone()]),
    ));
    assert_eq!(scale.controller.queue.len(), listed);
    assert!(
        scale
            .controller
            .queue
            .position_of_path(&other.join("00.wav"))
            .is_some(),
        "under the new name"
    );

    // The artist's folder was never written to the disk, so naming it says that it is gone.
    let under: usize = scale
        .tracks
        .iter()
        .filter(|track| return track.starts_with(&gone_artist))
        .count();
    all.push((
        "a folder deleted",
        scale.change("a folder deleted", std::slice::from_ref(&gone_artist)),
    ));
    listed -= under;
    println!("REFRESH the deleted folder held {under} tracks");
    assert_eq!(scale.controller.queue.len(), listed);

    for (label, taken) in all {
        assert!(
            taken.walked <= TURN_WALKED_BAR,
            "{label}: a turn of the engine's thread went through {} tracks",
            taken.walked
        );
        assert!(
            taken.longest_turn <= TURN_BAR,
            "{label}: a turn of the engine's thread took {:?}",
            taken.longest_turn
        );
    }
}
