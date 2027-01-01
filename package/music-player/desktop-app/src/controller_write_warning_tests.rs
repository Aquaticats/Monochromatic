//! The warning about a folder that cannot be written follows what a write really did.

use super::*;
use crate::command::Update;

/// Import the wait after a refused write before the folder is asked again.
/// What:
///     `WAIT_AFTER_A_FAILED_WRITE` is the shared five-minute wait truepeak-core uses after a failed write.
/// Why:
///     the test moves its clock by this same wait,
/// so it states no second wait of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WAIT_AFTER_A_FAILED_WRITE } from "truepeak-core/music_folder_library/when_a_write_is_due";
/// ```
use truepeak_core::music_folder_library::when_a_write_is_due::WAIT_AFTER_A_FAILED_WRITE;

/// A folder with a complete library,
/// and a controller that records whether each warning update said something.
/// `refused` is the switch that refuses writes while it is set,
/// and `refuses_every_write` says whether it refuses every path or only listening writes.
fn controller_over_a_complete_library(
    tag: &str,
    refused: &Arc<AtomicBool>,
    refuses_every_write: bool,
) -> (
    TempTree,
    PathBuf,
    Controller,
    Arc<std::sync::Mutex<Vec<bool>>>,
) {
    crate::session::disposable_session_path();
    let tree = TempTree::new(tag);
    let (root, app, home) = (tree.path("library"), tree.path("app"), tree.path("home"));
    put_fixture(&root.join("a.flac"), "tone.flac");
    write_long_wav(&root.join("b.wav"), 30);
    std::fs::create_dir_all(&home).expect("the home folder");
    seed_library(&root, &app, &home, &["a.flac", "b.wav"], None);
    let notices: Arc<std::sync::Mutex<Vec<bool>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&notices);
    let mut controller = Controller::new(
        Box::new(move |update| {
            if let Update::FolderWriteNotice(view) = update {
                sink.lock().expect("the notices").push(view.is_some());
            }
        }),
        None,
        CacheHandle::open_degraded(),
    );
    controller.music_folder_test_paths = Some((app, home));
    let (append_flag, new_flag) = (Arc::clone(refused), Arc::clone(refused));
    let answer = |flag: &AtomicBool, refuses_every_write: bool, path: &Path| {
        let refused_path: bool =
            refuses_every_write || path.to_string_lossy().contains("listening");
        if flag.load(Ordering::SeqCst) && refused_path {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "stand-in",
            ));
        }
        return Ok(());
    };
    controller.music_folder_test_hooks = Some(Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |path| {
            return answer(&append_flag, refuses_every_write, path);
        })),
        before_new_file: Some(Box::new(move |path| {
            return answer(&new_flag, refuses_every_write, path);
        })),
        on_cache_operation: None,
    }));
    return (tree, root, controller, notices);
}

#[test]
fn a_listening_write_that_fails_warns_and_one_that_works_clears_the_warning() {
    let refused = Arc::new(AtomicBool::new(true));
    let (_tree, root, mut controller, notices) =
        controller_over_a_complete_library("warn-listening", &refused, false);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("b.wav")),
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.source.is_some() && state.music_folder_start.integrated_looks > 0,
        "the track",
    );
    controller.handle_command(Command::Seek(12.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(false),
        "the refusal",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&true),
        "the warning is shown"
    );
    refused.store(false, Ordering::SeqCst);
    controller.handle_command(Command::Seek(14.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(true),
        "a write that worked",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&false),
        "the warning is gone"
    );
}

#[test]
fn an_opening_that_writes_nothing_says_nothing_about_the_folder_and_lets_measuring_begin() {
    let refused = Arc::new(AtomicBool::new(false));
    let (_tree, root, mut controller, notices) =
        controller_over_a_complete_library("warn-empty-flush", &refused, false);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.integrated_looks > 0,
        "the look",
    );
    assert_eq!(
        *notices.lock().expect("the notices"),
        Vec::<bool>::new(),
        "no write, so no word"
    );
    assert!(
        controller.music_folder_start.folder_writable.is_some(),
        "measuring does not wait for a write"
    );
}

/// What:
///     `facts_and_listening_records` reads every fact and listening-state record in `cache_folder`.
/// Why:
///     the test checks what reached the folder's own files,
///     not only what the controller remembers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factsAndListeningRecords(cacheFolder: string): { facts: TrackFact[]; listening: ListeningState[] }
/// ```
fn facts_and_listening_records(
    cache_folder: &Path,
) -> (
    Vec<truepeak_core::appended_records::TrackFact>,
    Vec<ListeningState>,
) {
    let mut facts: Vec<truepeak_core::appended_records::TrackFact> = Vec::new();
    let mut listening: Vec<ListeningState> = Vec::new();
    // What:     `read_dir(...).ok()` gives the entries or nothing when the folder was not made.
    // Why:      a refused first write may leave no cache folder yet; the wait then sees no records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = fs.existsSync(cacheFolder) ? fs.readdirSync(cacheFolder) : [];
    // ```
    let Some(entries) = std::fs::read_dir(cache_folder).ok() else {
        return (facts, listening);
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(parsed) = parse_file_name(&name) else {
            continue;
        };
        let file = match std::fs::File::open(entry.path()) {
            Ok(file) => file,
            Err(_) => continue,
        };
        let outcome = read_records(&file, |record| match record {
            truepeak_core::appended_records::Record::Fact(fact) => facts.push(fact),
            truepeak_core::appended_records::Record::ListeningState(state) => {
                listening.push(state);
            }
        });
        assert!(outcome.is_ok(), "the cache file {parsed:?} was read");
    }
    return (facts, listening);
}

/// What:
///     `has_levels` says whether every named track has a gain in the facts file of `cache_folder`.
/// Why:
///     the test proves the levels kept in the private cache reached the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasLevels(cacheFolder: string, names: string[]): boolean
/// ```
fn has_levels(
    cache_folder: &Path,
    names: &[&str],
) -> bool {
    let (facts, _listening) = facts_and_listening_records(cache_folder);
    return names.iter().all(|name| {
        return facts
            .iter()
            .any(|fact| return fact.path == name.as_bytes() && fact.gain.is_some());
    });
}

/// What:
///     `listening_last_is` says whether `cache_folder` holds the state of `path` at `position_secs`.
/// Why:
///     the test proves the last place reached the folder without the listener acting again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listeningLastIs(cacheFolder: string, path: Uint8Array, positionSecs: number): boolean
/// ```
fn listening_last_is(
    cache_folder: &Path,
    path: &[u8],
    position_secs: f64,
) -> bool {
    let (_facts, listening) = facts_and_listening_records(cache_folder);
    return listening.iter().any(|state| {
        return state.path == path && state.position_secs == position_secs;
    });
}

/// What:
///     `a_folder_that_refuses_the_levels_and_the_place_writes_them_when_it_takes_writes_again`
///     refuses every write for a while,
///     then lets the folder take writes without the listener acting again.
/// Why:
///     a listener must not be left with the warning,
///     nor with kept levels or a kept place that never reach the folder.
#[test]
fn a_folder_that_refuses_the_levels_and_the_place_writes_them_when_it_takes_writes_again() {
    let refused = Arc::new(AtomicBool::new(true));
    let (_tree, root, mut controller, notices) = controller_over_a_complete_library(
        "warn-refuses-everything",
        &refused,
        true,
    );
    controller.listening_test_now_ns = Some(START_NS);
    let cache_folder = root.join(crate::music_folder_cache::CACHE_FOLDER_NAME);
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("b.wav")),
        play: false,
    });
    wait_until(
        &mut controller,
        |state| {
            return state.source.is_some()
                && state.music_folder_start.integrated_looks > 0
                && state.music_folder_start.folder_writable == Some(false)
                && !state.music_folder_start.kept_in_private.is_empty();
        },
        "a level kept in the private cache after a refused write",
    );
    controller.handle_command(Command::Seek(12.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| {
            return state.listening_owed.is_some()
                && state.music_folder_start.folder_writable == Some(false);
        },
        "the kept place after a refused listening write",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&true),
        "the warning is shown"
    );
    refused.store(false, Ordering::SeqCst);
    controller.listening_test_now_ns = Some(START_NS.saturating_add(
        u64::try_from(WAIT_AFTER_A_FAILED_WRITE.as_nanos())
            .expect("the failed-write wait fits in nanoseconds"),
    ));
    wait_until(
        &mut controller,
        |state| {
            return state.music_folder_start.folder_writable == Some(true)
                && state.listening_owed.is_none()
                && state.music_folder_start.last_flush_failure.is_none()
                && has_levels(&cache_folder, &["a.flac", "b.wav"])
                && listening_last_is(&cache_folder, b"b.wav", 12.0);
        },
        "the warning gone, the kept levels and the last place written into the folder",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&false),
        "the warning is gone"
    );
}

/// What:
///     `a_levels_write_that_failed_before_the_listening_writes_does_not_let_the_old_test_end`
///     forces the measuring sweep's facts write to fail while the folder refuses,
///     before the listening writes are asked for.
/// Why:
///     this is the proof that the old warning test could wait its full hang limit every time:
///     the listening success cannot clear a warning the facts write has already taken over.
#[test]
fn a_levels_write_that_failed_before_the_listening_writes_does_not_let_the_old_test_end() {
    let refused = Arc::new(AtomicBool::new(true));
    let (_tree, root, mut controller, notices) = controller_over_a_complete_library(
        "warn-forced-listening",
        &refused,
        true,
    );
    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: Some(root.join("b.wav")),
        play: false,
    });
    wait_until(
        &mut controller,
        |state| {
            return state.source.is_some()
                && state.music_folder_start.integrated_looks > 0
                && state.music_folder_start.folder_writable == Some(false);
        },
        "the measuring sweep's facts write refused before the listening writes",
    );
    controller.handle_command(Command::Seek(12.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(false),
        "the refusal",
    );
    assert_eq!(
        notices.lock().expect("the notices").last(),
        Some(&true),
        "the warning is shown"
    );
    refused.store(false, Ordering::SeqCst);
    controller.handle_command(Command::Seek(14.0));
    controller.handle_command(Command::WindowLostFront);
    wait_until(
        &mut controller,
        |state| return state.music_folder_start.folder_writable == Some(true),
        "a write that worked",
    );
}
