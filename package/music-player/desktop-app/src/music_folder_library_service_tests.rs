//! Tests of the desktop worker over real folders under the test scratch root.

use super::*;
use crate::folder_write_failure::FolderWriteFailureSituation;
use crate::refresh_test_support::TempTree;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};
use truepeak_core::DecisionKind;
use truepeak_core::appended_records::{
    FileKind,
    Record,
    TrackFact,
    parse_file_name,
    read_records,
};
use truepeak_core::facts_of_a_library::{
    Level,
    LookReport,
    ObservedFile,
    TakeOverReport,
};

#[path = "music_folder_library_writes_while_measuring_tests.rs"]
mod writes_while_measuring;

const TIME_A: i128 = 1_700_000_000_123_456_789;
const TIME_B: i128 = 1_700_000_100_987_654_321;

fn identity() -> CacheIdentity {
    return crate::peakcache::cache_identity();
}

fn observed(
    path: &[u8],
    size: u64,
    time: i128,
) -> ObservedFile {
    return ObservedFile {
        path: path.to_vec(),
        size,
        time_nanos: time,
    };
}

fn decision(
    gain: f32,
    kind: DecisionKind,
) -> Decision {
    return Decision {
        gain,
        kind,
        measured_peak: 0.8,
        duration_secs: 120.0,
    };
}

fn look(files: Vec<ObservedFile>) -> FolderLook {
    return FolderLook {
        opened_folder: Vec::new(),
        files,
        ended_without_error: true,
    };
}

fn base_request(
    tree: &TempTree,
    opened: &Path,
    app: &Path,
) -> OpenRequest {
    let home = tree.path("home");
    fs::create_dir_all(&home).expect("home fixture");
    return OpenRequest {
        saved_folder: None,
        opened_folder: opened.to_path_buf(),
        app_folder: app.to_path_buf(),
        home_folder: home,
        identity: identity(),
    };
}

fn wait_event(library: &MusicFolderLibrary) -> MusicFolderEvent {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        // The answer a folder without a cache sends before it is ready is passed over.
        if let Some(event) = library
            .take_events()
            .into_iter()
            .find(|sent| return !matches!(sent, MusicFolderEvent::NoCacheFolder(_)))
        {
            return event;
        }
        assert!(
            Instant::now() < deadline,
            "the worker sent no event in time"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn wait_open(library: &MusicFolderLibrary) -> OpenAnswer {
    return match wait_event(library) {
        MusicFolderEvent::Opened(Ok(answer)) => answer,
        MusicFolderEvent::Opened(Err(error)) => panic!("open failed: {error}"),
        _ => panic!("expected an open event"),
    };
}

fn open_library(
    tree: &TempTree,
    opened: &Path,
    app: &Path,
) -> (MusicFolderLibrary, OpenAnswer) {
    let library = MusicFolderLibrary::open(base_request(tree, opened, app), std::thread::current());
    let answer = wait_open(&library);
    return (library, answer);
}

fn apply_look(
    library: &MusicFolderLibrary,
    look: FolderLook,
    day: u32,
) -> LookReport {
    library.apply_look(look, day).expect("look request");
    return match wait_event(library) {
        MusicFolderEvent::LookApplied(Ok(report), _) => report,
        _ => panic!("expected a look answer"),
    };
}

fn take_over(
    library: &MusicFolderLibrary,
    present: Vec<ObservedFile>,
) -> TakeOverReport {
    library.take_over(present).expect("takeover request");
    return match wait_event(library) {
        MusicFolderEvent::TookOver {
            error: None,
            report: Some(report),
            ..
        } => report,
        _ => panic!("expected a takeover answer"),
    };
}

fn flush_facts(library: &MusicFolderLibrary) -> FlushResult {
    library.flush_facts().expect("flush request");
    return match wait_event(library) {
        MusicFolderEvent::Flushed {
            result,
            ..
        } => result,
        _ => panic!("expected a flush answer"),
    };
}

fn write_listening(
    library: &MusicFolderLibrary,
    state: ListeningState,
) -> ListeningFlushResult {
    library
        .write_listening_state(state)
        .expect("listening request");
    return match wait_event(library) {
        MusicFolderEvent::ListeningWritten(result) => result,
        _ => panic!("expected a listening answer"),
    };
}

fn record_measurement_wait(
    library: &MusicFolderLibrary,
    file: ObservedFile,
    decision: Decision,
    content_id: Option<u128>,
) -> Option<TrackFact> {
    library
        .record_measurement(file, decision, content_id)
        .expect("measurement request");
    return match wait_event(library) {
        MusicFolderEvent::Measured(Ok(record)) => record,
        _ => panic!("expected a measurement answer"),
    };
}

fn levels_wait(library: &MusicFolderLibrary) -> Vec<(Vec<u8>, Level)> {
    library.levels().expect("levels request");
    return match wait_event(library) {
        MusicFolderEvent::Levels(levels) => levels,
        _ => panic!("expected a levels answer"),
    };
}

fn cache_names(cache_folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(cache_folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| return entry.ok())
        .filter(|entry| return entry.path().is_file())
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    return names;
}

fn copy_cache_files(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("destination cache folder");
    for raw_cache_entry in fs::read_dir(from).expect("source cache folder") {
        let cache_entry = raw_cache_entry.expect("cache entry");
        if !cache_entry.path().is_file() {
            continue;
        }
        let bytes = fs::read(cache_entry.path()).expect("cache file bytes");
        fs::write(to.join(cache_entry.file_name()), bytes).expect("copied cache file");
    }
}

fn facts_file_name(name: &str) -> bool {
    let parsed = parse_file_name(std::ffi::OsStr::new(name));
    return matches!(parsed, Some(info) if info.kind == FileKind::Facts);
}

fn read_fact_records(path: &Path) -> Vec<TrackFact> {
    let file = fs::File::open(path).expect("open facts file");
    let mut facts: Vec<TrackFact> = Vec::new();
    let outcome = read_records(&file, |record| {
        if let Record::Fact(fact) = record {
            facts.push(fact);
        }
    })
    .expect("read facts records");
    let _ = outcome;
    return facts;
}

fn start_stop_child(
    opened: &Path,
    app: &Path,
    home: &Path,
    marker: &Path,
) -> Child {
    let executable = std::env::current_exe().expect("test executable path");
    return Command::new(executable)
        .arg("--ignored")
        .arg("--nocapture")
        .arg("child_process_stops_between_note_and_write")
        .env("MP_MFL_CHILD_OPENED", opened)
        .env("MP_MFL_CHILD_APP", app)
        .env("MP_MFL_CHILD_HOME", home)
        .env("MP_MFL_CHILD_MARKER", marker)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("child process starts");
}

fn wait_for_marker(
    marker: &Path,
    child: &mut Child,
) {
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        if marker.exists() {
            return;
        }
        if let Ok(Some(status)) = child.try_wait() {
            panic!("child ended before reaching the note: {status}");
        }
        assert!(
            Instant::now() < deadline,
            "child did not reach the note in time"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn kill_child(child: &mut Child) {
    match child.kill() {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::InvalidInput => {}
        Err(error) => panic!("could not kill child: {error}"),
    }
    child.wait().expect("child reaped");
}

/// The ignored helper process that pauses after the pending note and before the append write.
#[test]
#[ignore = "the parent starts it as a child process of its own, which pauses and is killed"]
fn child_process_stops_between_note_and_write() {
    let Ok(opened) = std::env::var("MP_MFL_CHILD_OPENED") else {
        return;
    };
    let app = std::env::var("MP_MFL_CHILD_APP").expect("child app folder");
    let home = std::env::var("MP_MFL_CHILD_HOME").expect("child home folder");
    let marker = std::env::var("MP_MFL_CHILD_MARKER").expect("child marker");
    let marker_path = std::path::PathBuf::from(marker);
    let hooks = Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: Some(Box::new(move |_path| {
            fs::write(&marker_path, b"at-note").expect("write marker");
            std::thread::sleep(Duration::from_secs(30));
            return Ok(());
        })),
        before_new_file: None,
        on_cache_operation: None,
    });
    let request = OpenRequest {
        saved_folder: None,
        opened_folder: std::path::PathBuf::from(opened),
        app_folder: std::path::PathBuf::from(app),
        home_folder: std::path::PathBuf::from(home),
        identity: identity(),
    };
    let library = MusicFolderLibrary::open_with_hooks(request, std::thread::current(), hooks, None);
    let _answer = wait_open(&library);
    let files = vec![
        observed(b"A/1.flac", 10, TIME_A),
        observed(b"A/2.flac", 20, TIME_B),
    ];
    apply_look(&library, look(files), 10);
    let _ = flush_facts(&library);
}

#[test]
fn open_without_cache_answers_empty_and_creates_nothing() {
    let tree = TempTree::new("mfl-no-cache");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let (_library, answer) = open_library(&tree, &opened, &app);
    assert!(answer.library.list.tracks.is_empty());
    assert!(answer.last_listening_state.is_none());
    assert!(
        !answer.cache_folder.exists(),
        "opening creates no cache folder"
    );
}

#[test]
fn launch_opens_only_the_own_facts_and_listening_files() {
    let tree = TempTree::new("mfl-open-count");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    {
        let (library, _) = open_library(&tree, &opened, &app);
        apply_look(&library, look(present), 10);
        assert!(flush_facts(&library).failure.is_none());
        let state = ListeningState {
            path: b"A/1.flac".to_vec(),
            position_secs: 3.0,
            written_at_nanos: TIME_A,
        };
        assert!(write_listening(&library, state).failure.is_none());
        let cache_folder = tree.path("library/.monochromatic-music-player");
        fs::write(
            cache_folder.join("facts-0000000000000009-00000000000003e7"),
            b"another device",
        )
        .expect("other device file");
    }
    let cache_folder = tree.path("library/.monochromatic-music-player");
    let opened_paths: Arc<std::sync::Mutex<Vec<PathBuf>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorder = opened_paths.clone();
    let hooks = Arc::new(DesktopTestHooks {
        on_open_read: Some(Box::new(move |path| {
            recorder
                .lock()
                .expect("record list")
                .push(path.to_path_buf());
        })),
        before_append: None,
        before_new_file: None,
        on_cache_operation: None,
    });
    let request = base_request(&tree, &opened, &app);
    let library = MusicFolderLibrary::open_with_hooks(request, std::thread::current(), hooks, None);
    let answer = wait_open(&library);
    let recorded = opened_paths.lock().expect("record list").clone();
    let mut names: Vec<String> = recorded
        .iter()
        .map(|path| {
            return path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 2);
    assert!(facts_file_name(&names[0]) || facts_file_name(&names[1]));
    assert!(names[0].starts_with("facts-") || names[1].starts_with("facts-"));
    assert!(names[0].starts_with("listening-") || names[1].starts_with("listening-"));
    assert_eq!(answer.library.list.tracks.len(), 1);
    assert!(
        !recorded
            .iter()
            .any(|path| return path.to_string_lossy().contains("another device"))
    );
    let _ = cache_folder;
}

#[test]
fn an_unchanged_library_writes_nothing_over_two_launches() {
    let tree = TempTree::new("mfl-unchanged");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    // A library holds something, so its first open gives it a mark, which the second must not write again.
    fs::write(opened.join("a-file"), "not read").expect("library file");
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    {
        let (library, _) = open_library(&tree, &opened, &app);
        apply_look(&library, look(present.clone()), 10);
        assert!(flush_facts(&library).failure.is_none());
    }
    let cache_folder = tree.path("library/.monochromatic-music-player");
    let names_before = cache_names(&cache_folder);
    let mut before: Vec<(String, Vec<u8>, std::time::SystemTime)> = Vec::new();
    for name in &names_before {
        let path = cache_folder.join(name);
        let metadata = fs::metadata(&path).expect("cache metadata");
        before.push((
            name.clone(),
            fs::read(&path).expect("cache bytes"),
            metadata.modified().expect("modified time"),
        ));
    }
    let (library, _) = open_library(&tree, &opened, &app);
    apply_look(&library, look(present), 10);
    let result = flush_facts(&library);
    assert!(result.written.is_empty());
    assert!(result.kept.is_empty());
    assert!(result.failure.is_none());
    assert_eq!(cache_names(&cache_folder), names_before);
    for (name, bytes, modified) in before {
        let path = cache_folder.join(&name);
        assert_eq!(fs::read(&path).expect("cache bytes"), bytes);
        assert_eq!(
            fs::metadata(&path)
                .expect("cache metadata")
                .modified()
                .expect("modified time"),
            modified,
            "unchanged file {name} was written"
        );
    }
}

#[test]
fn a_full_disk_from_the_injected_writer_keeps_records_and_retries() {
    let tree = TempTree::new("mfl-full-disk");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let fail = Arc::new(AtomicBool::new(true));
    let flag = fail.clone();
    let hooks = Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: None,
        before_new_file: Some(Box::new(move |_path| {
            if flag.swap(false, Ordering::SeqCst) {
                // The system's own "no room left" number: `ENOSPC`, or `ERROR_DISK_FULL` on Windows.
                return Err(io::Error::from_raw_os_error(if cfg!(windows) {
                    112
                } else {
                    28
                }));
            }
            return Ok(());
        })),
        on_cache_operation: None,
    });
    let request = base_request(&tree, &opened, &app);
    let library = MusicFolderLibrary::open_with_hooks(request, std::thread::current(), hooks, None);
    let _answer = wait_open(&library);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    apply_look(&library, look(present), 10);
    let failed = flush_facts(&library);
    let notice = failed.failure.expect("full disk notice");
    assert_eq!(notice.situation, FolderWriteFailureSituation::FullDrive);
    assert_eq!(failed.kept.len(), 1);
    assert!(failed.written.is_empty());
    let retried = flush_facts(&library);
    assert!(retried.failure.is_none());
    assert_eq!(retried.written.len(), 1);
    assert_eq!(retried.kept.len(), 0);
}

#[test]
fn killed_process_between_note_and_write_keeps_the_own_file() {
    let tree = TempTree::new("mfl-killed");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let first = observed(b"A/1.flac", 10, TIME_A);
    let second = observed(b"A/2.flac", 20, TIME_B);
    {
        let (library, _) = open_library(&tree, &opened, &app);
        apply_look(&library, look(vec![first.clone()]), 10);
        assert!(flush_facts(&library).failure.is_none());
    }
    let cache_folder = tree.path("library/.monochromatic-music-player");
    let facts_before: Vec<String> = cache_names(&cache_folder)
        .into_iter()
        .filter(|name| return facts_file_name(name))
        .collect();
    assert_eq!(facts_before.len(), 1);
    let marker = tree.path("child-marker");
    let mut child = start_stop_child(&opened, &app, &tree.path("home"), &marker);
    wait_for_marker(&marker, &mut child);
    kill_child(&mut child);
    let (library, _) = open_library(&tree, &opened, &app);
    apply_look(&library, look(vec![first, second]), 10);
    let done = flush_facts(&library);
    assert!(done.failure.is_none());
    let facts_after: Vec<String> = cache_names(&cache_folder)
        .into_iter()
        .filter(|name| return facts_file_name(name))
        .collect();
    assert_eq!(
        facts_after, facts_before,
        "the killed note did not make the next launch take a new number"
    );
    let records = read_fact_records(&cache_folder.join(&facts_after[0]));
    assert_eq!(records.len(), 2);
}

#[test]
fn two_devices_copy_files_back_and_forth_and_take_over_each_others_levels() {
    let tree = TempTree::new("mfl-two-devices");
    let lib_a = tree.path("lib-a");
    let lib_b = tree.path("lib-b");
    let app_a = tree.path("app-a");
    let app_b = tree.path("app-b");
    fs::create_dir_all(&lib_a).expect("lib a");
    fs::create_dir_all(&lib_b).expect("lib b");
    let cache_a = lib_a.join(".monochromatic-music-player");
    let cache_b = lib_b.join(".monochromatic-music-player");
    let one = observed(b"A/1.flac", 10, TIME_A);
    let two = observed(b"A/2.flac", 20, TIME_B);
    let a_number;
    {
        let (library, answer) = open_library(&tree, &lib_a, &app_a);
        a_number = answer.writer_number;
        apply_look(&library, look(vec![one.clone()]), 10);
        record_measurement_wait(
            &library,
            one.clone(),
            decision(0.4, DecisionKind::ProbeEstimate),
            Some(1),
        );
        assert!(flush_facts(&library).failure.is_none());
    }
    let a_old_name: String = cache_names(&cache_a)
        .into_iter()
        .find(|name| return facts_file_name(name))
        .expect("a facts file");
    let a_old_bytes = fs::read(cache_a.join(&a_old_name)).expect("a old bytes");
    copy_cache_files(&cache_a, &cache_b);
    {
        let (library, _) = open_library(&tree, &lib_b, &app_b);
        let report = take_over(&library, vec![one.clone()]);
        assert_eq!(report.records_to_add.len(), 1);
        record_measurement_wait(
            &library,
            one.clone(),
            decision(0.7, DecisionKind::FullScanExact),
            Some(1),
        );
        let flush = flush_facts(&library);
        assert!(flush.failure.is_none());
    }
    let b_facts: String = cache_names(&cache_b)
        .into_iter()
        .find(|name| {
            let parsed = parse_file_name(std::ffi::OsStr::new(&name));
            return matches!(parsed, Some(info) if info.kind == FileKind::Facts && info.installation_number != a_number);
        })
        .expect("b facts file");
    fs::create_dir_all(&cache_a).expect("cache a");
    fs::copy(cache_b.join(&b_facts), cache_a.join(&b_facts)).expect("copy b to a");
    {
        let (library, _) = open_library(&tree, &lib_a, &app_a);
        let report = take_over(&library, vec![one.clone()]);
        assert_eq!(report.records_to_add.len(), 1);
        assert!(flush_facts(&library).failure.is_none());
    }
    fs::write(cache_a.join(&a_old_name), &a_old_bytes).expect("awkward older copy over a file");
    {
        let (library, _) = open_library(&tree, &lib_a, &app_a);
        apply_look(&library, look(vec![one.clone(), two.clone()]), 10);
        record_measurement_wait(
            &library,
            two.clone(),
            decision(0.3, DecisionKind::FullScanExact),
            Some(2),
        );
        let flush = flush_facts(&library);
        assert!(flush.failure.is_none());
    }
    let facts_a: Vec<String> = cache_names(&cache_a)
        .into_iter()
        .filter(|name| return facts_file_name(name))
        .collect();
    assert!(
        facts_a.len() >= 2,
        "a new number was taken after the older copy"
    );
    copy_cache_files(&cache_a, &cache_b);
    {
        let (library, _) = open_library(&tree, &lib_b, &app_b);
        let report = take_over(&library, vec![one.clone(), two.clone()]);
        assert_eq!(report.records_to_add.len(), 1);
        let levels = levels_wait(&library);
        let two_level = levels
            .iter()
            .find(|(path, _)| return path.as_slice() == b"A/2.flac")
            .map(|(_, level_entry)| return level_entry.gain)
            .expect("track two level");
        assert_eq!(two_level, 0.3);
    }
}

#[test]
fn a_second_running_copy_holds_its_own_number() {
    let tree = TempTree::new("mfl-second-copy");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let first = open_library(&tree, &opened, &app);
    let second = open_library(&tree, &opened, &app);
    assert_ne!(first.1.writer_number, second.1.writer_number);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    apply_look(&first.0, look(present.clone()), 10);
    record_measurement_wait(
        &first.0,
        present[0].clone(),
        decision(0.6, DecisionKind::FullScanExact),
        Some(4),
    );
    assert!(flush_facts(&first.0).failure.is_none());
    let report = take_over(&second.0, present);
    assert_eq!(report.records_to_add.len(), 1);
    assert!(flush_facts(&second.0).failure.is_none());
    let cache_folder = tree.path("library/.monochromatic-music-player");
    let facts_files: Vec<String> = cache_names(&cache_folder)
        .into_iter()
        .filter(|name| return facts_file_name(name))
        .collect();
    assert_eq!(facts_files.len(), 2);
}

#[test]
fn a_cache_folder_that_is_a_file_keeps_records_and_reports_the_failure() {
    let tree = TempTree::new("mfl-cache-is-file");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let cache_path = opened.join(".monochromatic-music-player");
    fs::write(&cache_path, b"not a folder").expect("cache file");
    let (library, answer) = open_library(&tree, &opened, &app);
    assert!(answer.library.list.tracks.is_empty());
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    apply_look(&library, look(present), 10);
    let failed = flush_facts(&library);
    assert!(failed.failure.is_some());
    assert_eq!(failed.kept.len(), 1);
    assert_eq!(
        fs::read(&cache_path).expect("cache file bytes"),
        b"not a folder"
    );
}

#[test]
fn a_vanished_music_folder_fails_the_write_and_retries_when_it_returns() {
    let tree = TempTree::new("mfl-vanished");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let (library, _) = open_library(&tree, &opened, &app);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    apply_look(&library, look(present), 10);
    fs::remove_dir_all(&opened).expect("remove library folder");
    let failed = flush_facts(&library);
    assert!(failed.failure.is_some());
    assert_eq!(failed.kept.len(), 1);
    assert!(
        !opened.exists(),
        "a vanished folder is not silently recreated"
    );
    fs::create_dir_all(&opened).expect("library returns");
    let done = flush_facts(&library);
    assert!(done.failure.is_none());
    assert_eq!(done.written.len(), 1);
}

#[test]
fn five_thousand_invented_tracks_go_to_the_facts_in_one_write_without_opening_a_music_file() {
    const COUNT: usize = 5_000;
    let tree = TempTree::new("mfl-5000");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    crate::decode::reset_audio_opens();
    let (library, _answer) = open_library(&tree, &opened, &app);
    let mut present: Vec<ObservedFile> = Vec::with_capacity(COUNT);
    for index in 0..COUNT {
        let name = format!("album-{}/track-{index}.flac", index % 50);
        present.push(observed(
            name.as_bytes(),
            1000 + index as u64,
            TIME_A + index as i128,
        ));
    }
    let started = Instant::now();
    let report = apply_look(&library, look(present.clone()), 10);
    assert_eq!(report.new_files.len(), COUNT);
    let done = flush_facts(&library);
    let elapsed = started.elapsed();
    eprintln!(
        "5000-track batch: elapsed_ms={} written={}",
        elapsed.as_millis(),
        done.written.len()
    );
    assert!(done.failure.is_none());
    assert_eq!(done.written.len(), COUNT);
    assert_eq!(crate::decode::audio_opens(), 0, "no music file was opened");
    let cache_folder = opened.join(".monochromatic-music-player");
    let written_files = fs::read_dir(&cache_folder)
        .expect("cache folder")
        .filter_map(|entry| return entry.ok())
        .filter(|entry| return facts_file_name(&entry.file_name().to_string_lossy()))
        .count();
    assert_eq!(written_files, 1, "one own facts file was written");
}

/// A library whose hidden folder was deleted gets a new mark at its next open.
#[test]
fn a_library_whose_mark_is_gone_gets_a_new_one_at_the_open() {
    let tree = TempTree::new("mfl-new-mark");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    fs::write(opened.join("a-file"), "not read").expect("library file");
    let hidden = tree.path("library/.monochromatic-music-player");
    drop(open_library(&tree, &opened, &app));
    let first = crate::drive_of_the_folder::read_mark(&hidden).expect("a mark");
    fs::remove_dir_all(&hidden).expect("the hidden folder is deleted");
    drop(open_library(&tree, &opened, &app));
    let second = crate::drive_of_the_folder::read_mark(&hidden).expect("a new mark");
    assert_ne!(first, second);
}

/// A folder whose name only starts with the opened folder's name is not inside it:
/// none of its tracks,
/// levels or places come with the opened folder.
#[test]
fn a_folder_beside_the_opened_one_with_a_longer_name_stays_outside_it() {
    let tree = TempTree::new("mfl-sibling-name");
    let top = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(top.join("Music")).expect("library fixture");
    fs::create_dir_all(top.join("Musicbox")).expect("sibling fixture");
    let present = vec![
        observed(b"Music/a.flac", 10, TIME_A),
        observed(b"Musicbox/b.flac", 20, TIME_B),
    ];
    {
        let (library, _) = open_library(&tree, &top, &app);
        apply_look(&library, look(present.clone()), 10);
        record_measurement_wait(
            &library,
            present[0].clone(),
            decision(0.4, DecisionKind::FullScanExact),
            Some(1),
        );
        record_measurement_wait(
            &library,
            present[1].clone(),
            decision(0.7, DecisionKind::FullScanExact),
            Some(2),
        );
        assert!(flush_facts(&library).failure.is_none());
        write_listening(
            &library,
            ListeningState {
                path: b"Musicbox/b.flac".to_vec(),
                position_secs: 42.0,
                written_at_nanos: TIME_B,
            },
        );
    }
    let (library, answer) = open_library(&tree, &top.join("Music"), &app);
    assert_eq!(
        answer.library.list.tracks.to_vec(),
        vec![top.join("Music").join("a.flac")]
    );
    assert!(
        answer.last_listening_state.is_none(),
        "the place of the folder beside was handed over"
    );
    let levels: Vec<Vec<u8>> = levels_wait(&library)
        .into_iter()
        .map(|(path, _)| return path)
        .collect();
    assert_eq!(levels, vec![b"a.flac".to_vec()]);
}

/// Two running copies keep their own notes of what they last wrote,
/// so each goes on appending to its own file under its own number.
#[test]
fn two_running_copies_that_write_in_turn_keep_their_own_files() {
    let tree = TempTree::new("mfl-two-copies-notes");
    let opened = tree.path("library");
    let app = tree.path("app");
    fs::create_dir_all(&opened).expect("library fixture");
    let first = open_library(&tree, &opened, &app);
    let second = open_library(&tree, &opened, &app);
    let present: Vec<ObservedFile> = ["1.flac", "2.flac", "3.flac", "4.flac", "5.flac", "6.flac"]
        .iter()
        .map(|name| return observed(name.as_bytes(), 10, TIME_A))
        .collect();
    apply_look(&first.0, look(present.clone()), 10);
    apply_look(&second.0, look(present.clone()), 10);
    let write = |library: &MusicFolderLibrary, track: usize| {
        record_measurement_wait(
            library,
            present[track].clone(),
            decision(0.6, DecisionKind::FullScanExact),
            Some(track as u128 + 1),
        );
        assert!(flush_facts(library).failure.is_none());
    };
    let cache_folder = tree.path("library/.monochromatic-music-player");
    let facts_files = || -> Vec<String> {
        return cache_names(&cache_folder)
            .into_iter()
            .filter(|name| return facts_file_name(name))
            .collect();
    };
    write(&first.0, 0);
    write(&second.0, 1);
    let each_its_own: Vec<String> = facts_files();
    assert_eq!(
        each_its_own.len(),
        2,
        "one file for each copy: {each_its_own:?}"
    );
    write(&first.0, 2);
    write(&second.0, 3);
    write(&first.0, 4);
    write(&second.0, 5);
    assert_eq!(
        facts_files(),
        each_its_own,
        "each copy appended to the file it already had"
    );
}

/// The mark is read from the drive before the drive is remembered,
/// so an opening that hangs there is overtaken by the next one.
/// A pipe in the mark's place holds the first opening until it is written,
/// as a drive that sleeps does.
#[cfg(unix)]
#[test]
fn an_opening_that_answers_late_does_not_take_over_the_record_of_the_folder_opened_after_it() {
    let tree = TempTree::new("mfl-late-opening");
    let app = tree.path("app");
    let slow = tree.path("slow");
    let next = tree.path("next");
    let hidden = slow.join(".monochromatic-music-player");
    fs::create_dir_all(&hidden).expect("the hidden folder");
    fs::create_dir_all(&next).expect("the next folder");
    fs::write(next.join("a-file"), "not read").expect("library file");
    let pipe = hidden.join(crate::drive_of_the_folder::MARK_FILE_NAME);
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs")
            .success()
    );
    let listed = Arc::new(AtomicBool::new(false));
    let told = Arc::clone(&listed);
    let hooks = Arc::new(DesktopTestHooks {
        on_open_read: None,
        before_append: None,
        before_new_file: None,
        // The worker says this once its read of the mark ended, so it tells that the first opening got past the pipe.
        on_cache_operation: Some(Box::new(move |operation| {
            if operation == "mark_was_read" {
                told.store(true, Ordering::Release);
            }
        })),
    });
    let first = MusicFolderLibrary::open_with_hooks(
        base_request(&tree, &slow, &app),
        std::thread::current(),
        hooks,
        None,
    );
    let second = MusicFolderLibrary::open_after(
        base_request(&tree, &next, &app),
        std::thread::current(),
        Some(first),
    );
    let _answer = wait_open(&second);
    assert!(
        crate::drive_of_the_folder::remembered_for(&app, &next).is_some(),
        "the newer folder is remembered"
    );
    fs::write(&pipe, format!("{}\n", "a".repeat(32))).expect("the drive answers");
    // The first worker asks its cache folder for something only after it has passed the record.
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while !listed.load(Ordering::Acquire) {
        assert!(Instant::now() < deadline, "the first opening did not go on");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        crate::drive_of_the_folder::remembered_for(&app, &slow),
        None,
        "the late opening wrote nothing"
    );
    assert!(crate::drive_of_the_folder::remembered_for(&app, &next).is_some());
}
