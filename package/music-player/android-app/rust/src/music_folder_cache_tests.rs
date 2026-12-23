//! Host tests of the Android folder traits over an in-memory stand-in and the shared library scenarios.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io;
use std::sync::{Arc, Mutex};

use truepeak_core::appended_records::{
    FileKind,
    RecordFile,
    cache_identity_for_facts,
    file_name,
};
use truepeak_core::facts_of_a_library::{FolderLook, ObservedFile};
use truepeak_core::music_folder_library::{AppFolder, CacheFileEntry, CacheFolder, MusicFolderLibrary};
use truepeak_core::{Decision, DecisionKind};

use crate::music_folder_cache_folders::{
    AndroidAppFolder,
    AndroidCacheFolder,
    FolderOps,
    error_from_code,
    ERROR_ALREADY_EXISTS,
    ERROR_CREATE_UNSUPPORTED,
    ERROR_FULL_CARD,
    ERROR_INVALID_KEY,
    ERROR_MISSING_FILE,
    ERROR_MISSING_FOLDER,
    ERROR_REFUSED_WRITE,
    ERROR_RENAMED_FILE,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Create,
    WriteNew,
    SyncNew,
    ReadBackNew,
    Rename,
    Delete,
    WriteNote,
    DeleteNote,
    List,
}

struct StandInState {
    files: HashMap<String, Vec<u8>>,
    notes: HashMap<String, Vec<u8>>,
    writer_number: u64,
    next_writer_number: u64,
    take_new_calls: usize,
    faults: Vec<(Fault, bool)>,
    clock: i128,
}

#[derive(Clone)]
struct StandIn {
    state: Arc<Mutex<StandInState>>,
}

struct MemFile {
    state: Arc<Mutex<StandInState>>,
    name: String,
    is_new: bool,
}

impl StandIn {
    fn new(writer_number: u64) -> StandIn {
        return StandIn {
            state: Arc::new(Mutex::new(StandInState {
                files: HashMap::new(),
                notes: HashMap::new(),
                writer_number,
                next_writer_number: writer_number + 1,
                take_new_calls: 0,
                faults: Vec::new(),
                clock: 1,
            })),
        };
    }

    fn fail_once(&self, fault: Fault) {
        self.state.lock().expect("state").faults.push((fault, false));
    }

    fn fail_full_card(&self, fault: Fault) {
        self.state.lock().expect("state").faults.push((fault, true));
    }

    fn clear_faults(&self) {
        self.state.lock().expect("state").faults.clear();
    }

    fn maybe(&self, fault: Fault) -> io::Result<()> {
        let mut guard = self.state.lock().expect("state");
        let Some(index) = guard.faults.iter().position(|(item, _)| return *item == fault) else {
            return Ok(());
        };
        let (_, full) = guard.faults.remove(index);
        if full || fault == Fault::SyncNew {
            return Err(io::Error::new(io::ErrorKind::StorageFull, "the storage card is full"));
        }
        return Err(io::Error::other("injected failure"));
    }

    fn take_new_calls(&self) -> usize {
        return self.state.lock().expect("state").take_new_calls;
    }

    fn names(&self) -> Vec<String> {
        let guard = self.state.lock().expect("state");
        let mut names: Vec<String> = guard.files.keys().cloned().collect();
        names.sort();
        return names;
    }

    fn corrupt_file(&self, name: &str) {
        let mut guard = self.state.lock().expect("state");
        let file = guard.files.get_mut(name).expect("file");
        file.push(0_u8);
    }
}

impl FolderOps for StandIn {
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        self.maybe(Fault::List)?;
        let guard = self.state.lock().expect("state");
        let mut out: Vec<CacheFileEntry> = Vec::new();
        for (name, bytes) in &guard.files {
            out.push(CacheFileEntry {
                name: OsString::from(name.clone()),
                size: bytes.len() as u64,
                modified_nanos: guard.clock,
            });
        }
        return Ok(out);
    }

    fn open_read_handle(&self, name: &str) -> io::Result<Box<dyn RecordFile>> {
        let guard = self.state.lock().expect("state");
        if !guard.files.contains_key(name) {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        }
        drop(guard);
        return Ok(Box::new(MemFile {
            state: Arc::clone(&self.state),
            name: name.to_owned(),
            is_new: false,
        }));
    }

    fn open_append_handle(&self, name: &str) -> io::Result<Box<dyn RecordFile>> {
        return self.open_read_handle(name);
    }

    fn create_file_handle(&self, name: &str) -> io::Result<Box<dyn RecordFile>> {
        self.maybe(Fault::Create)?;
        let mut guard = self.state.lock().expect("state");
        if guard.files.contains_key(name) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "temp exists"));
        }
        guard.files.insert(name.to_owned(), Vec::new());
        guard.clock += 1;
        drop(guard);
        return Ok(Box::new(MemFile {
            state: Arc::clone(&self.state),
            name: name.to_owned(),
            is_new: true,
        }));
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.maybe(Fault::Rename)?;
        let mut guard = self.state.lock().expect("state");
        if guard.files.contains_key(to) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "target exists"));
        }
        let Some(bytes) = guard.files.remove(from) else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "source missing"));
        };
        guard.files.insert(to.to_owned(), bytes);
        guard.clock += 1;
        return Ok(());
    }

    fn delete(&self, name: &str) -> io::Result<()> {
        self.maybe(Fault::Delete)?;
        let mut guard = self.state.lock().expect("state");
        if guard.files.remove(name).is_none() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        }
        return Ok(());
    }

    fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        return Ok(self.state.lock().expect("state").notes.get(key).cloned());
    }

    fn write_note(&self, key: &str, bytes: &[u8]) -> io::Result<()> {
        self.maybe(Fault::WriteNote)?;
        self.state.lock().expect("state").notes.insert(key.to_owned(), bytes.to_vec());
        return Ok(());
    }

    fn delete_note(&self, key: &str) -> io::Result<()> {
        self.maybe(Fault::DeleteNote)?;
        self.state.lock().expect("state").notes.remove(key);
        return Ok(());
    }

    fn writer_number(&self) -> io::Result<u64> {
        return Ok(self.state.lock().expect("state").writer_number);
    }

    fn take_new_writer_number(&self) -> io::Result<u64> {
        let mut guard = self.state.lock().expect("state");
        let number = guard.next_writer_number;
        guard.next_writer_number += 1;
        guard.writer_number = number;
        guard.take_new_calls += 1;
        return Ok(number);
    }
}

impl RecordFile for MemFile {
    fn len(&self) -> io::Result<u64> {
        let guard = self.state.lock().expect("state");
        return guard.files.get(&self.name).map(|bytes| return bytes.len() as u64).ok_or_else(|| {
            return io::Error::new(io::ErrorKind::NotFound, "missing");
        });
    }

    fn read_exact_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<()> {
        if self.is_new {
            self.maybe_new(Fault::ReadBackNew)?;
        }
        let guard = self.state.lock().expect("state");
        let bytes = guard.files.get(&self.name).expect("file exists");
        let start = offset as usize;
        let Some(end) = start.checked_add(buffer.len()) else {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "offset overflow"));
        };
        if end > bytes.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "short read"));
        }
        buffer.copy_from_slice(&bytes[start..end]);
        return Ok(());
    }

    fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()> {
        if self.is_new {
            self.maybe_new(Fault::WriteNew)?;
        }
        let mut guard = self.state.lock().expect("state");
        let file = guard.files.get_mut(&self.name).expect("file exists");
        let start = offset as usize;
        if start > file.len() {
            file.resize(start, 0);
        }
        let end = start + bytes.len();
        if end > file.len() {
            file.resize(end, 0);
        }
        file[start..end].copy_from_slice(bytes);
        guard.clock += 1;
        return Ok(());
    }

    fn set_len(&self, length: u64) -> io::Result<()> {
        let mut guard = self.state.lock().expect("state");
        let file = guard.files.get_mut(&self.name).expect("file exists");
        file.resize(length as usize, 0);
        return Ok(());
    }

    fn sync_all(&self) -> io::Result<()> {
        if self.is_new {
            return self.maybe_new(Fault::SyncNew);
        }
        return Ok(());
    }
}

impl MemFile {
    fn maybe_new(&self, fault: Fault) -> io::Result<()> {
        let mut guard = self.state.lock().expect("state");
        let Some(index) = guard.faults.iter().position(|(item, _)| return *item == fault) else {
            return Ok(());
        };
        let (_, full) = guard.faults.remove(index);
        if full || fault == Fault::SyncNew {
            return Err(io::Error::new(io::ErrorKind::StorageFull, "the storage card is full"));
        }
        return Err(io::Error::other("injected failure"));
    }
}

fn identity() -> truepeak_core::CacheIdentity {
    return cache_identity_for_facts("android:symphonia-0.6+opus-rev-5598766+f32le");
}

fn observed(path: &[u8], size: u64, time: i128) -> ObservedFile {
    return ObservedFile {
        path: path.to_vec(),
        size,
        time_nanos: time,
    };
}

fn look(files: Vec<ObservedFile>) -> FolderLook {
    return FolderLook {
        opened_folder: Vec::new(),
        files,
        ended_without_error: true,
    };
}

fn decision(gain: f32) -> Decision {
    return Decision {
        gain,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 120.0,
    };
}

fn open_library(ops: &StandIn) -> (MusicFolderLibrary, truepeak_core::music_folder_library::OpenAnswer) {
    let writer = ops.writer_number().expect("writer");
    let writer_ops: Arc<dyn FolderOps> = Arc::new(ops.clone());
    let cache_ops: Arc<dyn FolderOps> = Arc::new(ops.clone());
    let cache: Box<dyn CacheFolder> = Box::new(AndroidCacheFolder::new(cache_ops));
    let app: Box<dyn AppFolder> = Box::new(AndroidAppFolder::new(writer_ops, writer));
    return MusicFolderLibrary::open(cache, app, identity()).expect("library opens");
}

#[test]
fn error_codes_map_to_distinct_io_kinds() {
    assert_eq!(error_from_code(ERROR_MISSING_FOLDER).kind(), io::ErrorKind::NotFound);
    assert_eq!(error_from_code(ERROR_MISSING_FILE).kind(), io::ErrorKind::NotFound);
    assert_eq!(error_from_code(ERROR_CREATE_UNSUPPORTED).kind(), io::ErrorKind::Unsupported);
    assert_eq!(error_from_code(ERROR_REFUSED_WRITE).kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(error_from_code(ERROR_FULL_CARD).kind(), io::ErrorKind::StorageFull);
    assert_eq!(error_from_code(ERROR_RENAMED_FILE).kind(), io::ErrorKind::Other);
    assert_eq!(error_from_code(ERROR_ALREADY_EXISTS).kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(error_from_code(ERROR_INVALID_KEY).kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn write_cut_off_at_each_step_is_reported_and_retried_without_new_number() {
    let steps = [
        Fault::Create,
        Fault::WriteNew,
        Fault::SyncNew,
        Fault::ReadBackNew,
        Fault::Rename,
        Fault::WriteNote,
    ];
    let present = vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)];
    for fault in steps {
        let ops = StandIn::new(7);
        {
            let (mut library, _) = open_library(&ops);
            library.apply_look(&look(present.clone()), 10);
            ops.fail_once(fault);
            let result = library.flush_facts();
            assert!(result.failure.is_some(), "fault {fault:?} must be reported");
            assert_eq!(result.kept.len(), 1, "fault {fault:?} keeps records");
            assert!(
                ops.names().iter().all(|name| return !name.ends_with(".tmp")),
                "fault {fault:?} removes its temporary file: {:?}",
                ops.names()
            );
        }
        ops.clear_faults();
        let (mut library, _) = open_library(&ops);
        library.apply_look(&look(present.clone()), 10);
        let done = library.flush_facts();
        assert!(done.failure.is_none(), "fault {fault:?} retries: {:?}", done.failure);
        assert_eq!(done.written.len(), 1);
        assert_eq!(ops.take_new_calls(), 0, "fault {fault:?} keeps the writer number");
    }
}

#[test]
fn full_card_comes_back_as_storage_full_and_keeps_records() {
    let ops = StandIn::new(7);
    let present = vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)];
    let (mut library, _) = open_library(&ops);
    library.apply_look(&look(present.clone()), 10);
    ops.fail_full_card(Fault::SyncNew);
    let failed = library.flush_facts();
    let failure = failed.failure.expect("a failure is reported");
    assert_eq!(failure.error.kind(), io::ErrorKind::StorageFull);
    assert_eq!(failed.kept.len(), 1);
    ops.clear_faults();
    let retried = library.flush_facts();
    assert!(retried.failure.is_none(), "the kept record is written on retry");
}

#[test]
fn a_changed_own_file_takes_a_new_number_and_leaves_the_old_file() {
    let ops = StandIn::new(7);
    let present = vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)];
    {
        let (mut library, _) = open_library(&ops);
        library.apply_look(&look(present.clone()), 10);
        assert!(library.flush_facts().failure.is_none());
    }
    let own_name = file_name(FileKind::Facts, 7, 1);
    ops.corrupt_file(&own_name);
    {
        let (mut library, _) = open_library(&ops);
        assert!(library.record_measurement(&present[0], decision(0.3), Some(11)).is_some());
        assert!(library.flush_facts().failure.is_none());
    }
    assert_eq!(ops.take_new_calls(), 1);
    let new_name = file_name(FileKind::Facts, 8, 1);
    let names = ops.names();
    assert!(names.contains(&own_name), "the old file stays: {names:?}");
    assert!(names.contains(&new_name), "the new writer number writes its own file: {names:?}");
}

#[test]
fn notes_round_trip_and_delete_as_absent() {
    let ops = Arc::new(StandIn::new(7));
    let app_ops: Arc<dyn FolderOps> = ops.clone();
    let mut app = AndroidAppFolder::new(app_ops, 7);
    assert_eq!(app.read_note("library-facts-current").expect("read"), None);
    app.write_note("library-facts-current", b"note").expect("write");
    assert_eq!(app.read_note("library-facts-current").expect("read"), Some(b"note".to_vec()));
    app.delete_note("library-facts-current").expect("delete");
    app.delete_note("library-facts-current").expect("delete absent");
    assert_eq!(app.read_note("library-facts-current").expect("read"), None);
    assert_eq!(app.writer_number(), 7);
    assert_eq!(app.take_new_writer_number().expect("new number"), 8);
    assert_eq!(app.writer_number(), 8);
    let _ = OsStr::new("unused");
}

#[test]
fn non_utf8_names_are_refused_by_every_folder_call() {
    use std::os::unix::ffi::OsStrExt;
    let ops = Arc::new(StandIn::new(7));
    let cache_ops: Arc<dyn FolderOps> = ops.clone();
    let cache = AndroidCacheFolder::new(cache_ops);
    let bad = OsStr::from_bytes(b"\xff");
    let read_error = match cache.open_for_read(bad) {
        Ok(_) => panic!("non-UTF-8 read name was accepted"),
        Err(error) => error,
    };
    assert_eq!(read_error.kind(), io::ErrorKind::InvalidInput);
    let append_error = match cache.open_for_append(bad) {
        Ok(_) => panic!("non-UTF-8 append name was accepted"),
        Err(error) => error,
    };
    assert_eq!(append_error.kind(), io::ErrorKind::InvalidInput);
    let create_error = cache.create_new_file(bad, &mut |_| return Ok(())).expect_err("create refused");
    assert_eq!(create_error.kind(), io::ErrorKind::InvalidInput);
    let delete_error = cache.delete(bad).expect_err("delete refused");
    assert_eq!(delete_error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn worker_opens_and_integrates_a_look_through_messages() {
    let ops = Arc::new(StandIn::new(7));
    let writer = ops.writer_number().expect("writer");
    let cache_ops: Arc<dyn FolderOps> = ops.clone();
    let app_ops: Arc<dyn FolderOps> = ops.clone();
    let cache: Box<dyn CacheFolder> = Box::new(AndroidCacheFolder::new(cache_ops));
    let app: Box<dyn AppFolder> = Box::new(AndroidAppFolder::new(app_ops, writer));
    let worker = crate::music_folder_library_worker::MusicFolderLibraryWorker::start(cache, app, identity(), Vec::new());
    let opened = worker.wait_open().expect("open answer");
    assert!(opened.launch_list.is_empty());
    match worker.wait_event().expect("opened event") {
        crate::music_folder_library_worker::Event::Opened { summary, .. } => {
            assert!(summary.expect("summary").launch_list.is_empty());
        }
        _ => panic!("expected opened event"),
    }
    let present = look(vec![
        observed(b"A/1.flac", 10, 1_700_000_000_000_000_000),
        observed(b"A/2.flac", 20, 1_700_000_001_000_000_000),
    ]);
    worker.send_look(present.clone(), 10).expect("send look");
    match worker.wait_event().expect("event") {
        crate::music_folder_library_worker::Event::Looked { written, failure_kind, .. } => {
            assert_eq!(written, 2);
            assert!(failure_kind.is_none());
        }
        _ => panic!("expected looked event"),
    }
    worker.send_look(present, 11).expect("send second look");
    match worker.wait_event().expect("event") {
        crate::music_folder_library_worker::Event::Looked { written, .. } => assert_eq!(written, 0),
        _ => panic!("expected looked event"),
    }
}

struct HangingOps;

impl FolderOps for HangingOps {
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        std::thread::sleep(std::time::Duration::from_secs(30));
        return Ok(Vec::new());
    }
    fn open_read_handle(&self, _name: &str) -> io::Result<Box<dyn RecordFile>> { return Err(io::Error::other("hang")) }
    fn open_append_handle(&self, _name: &str) -> io::Result<Box<dyn RecordFile>> { return Err(io::Error::other("hang")) }
    fn create_file_handle(&self, _name: &str) -> io::Result<Box<dyn RecordFile>> { return Err(io::Error::other("hang")) }
    fn rename(&self, _from: &str, _to: &str) -> io::Result<()> { return Err(io::Error::other("hang")) }
    fn delete(&self, _name: &str) -> io::Result<()> { return Err(io::Error::other("hang")) }
    fn read_note(&self, _key: &str) -> io::Result<Option<Vec<u8>>> { return Err(io::Error::other("hang")) }
    fn write_note(&self, _key: &str, _bytes: &[u8]) -> io::Result<()> { return Err(io::Error::other("hang")) }
    fn delete_note(&self, _key: &str) -> io::Result<()> { return Err(io::Error::other("hang")) }
    fn writer_number(&self) -> io::Result<u64> { return Ok(1) }
    fn take_new_writer_number(&self) -> io::Result<u64> { return Ok(2) }
}

#[test]
fn dropping_the_worker_handle_does_not_wait_for_a_hanging_provider() {
    let ops: Arc<dyn FolderOps> = Arc::new(HangingOps);
    let cache_ops = Arc::clone(&ops);
    let app_ops = Arc::clone(&ops);
    let cache: Box<dyn CacheFolder> = Box::new(AndroidCacheFolder::new(cache_ops));
    let app: Box<dyn AppFolder> = Box::new(AndroidAppFolder::new(app_ops, 1));
    let worker = crate::music_folder_library_worker::MusicFolderLibraryWorker::start(cache, app, identity(), Vec::new());
    let started = std::time::Instant::now();
    drop(worker);
    assert!(started.elapsed() < std::time::Duration::from_secs(1));
}

/// Build a worker over a shared stand-in with an explicit opened-folder prefix.
fn start_worker(
    ops: &StandIn,
    opened_prefix: Vec<u8>,
) -> crate::music_folder_library_worker::MusicFolderLibraryWorker {
    let writer = ops.writer_number().expect("writer");
    let cache_ops: Arc<dyn FolderOps> = Arc::new(ops.clone());
    let app_ops: Arc<dyn FolderOps> = Arc::new(ops.clone());
    let cache: Box<dyn CacheFolder> = Box::new(AndroidCacheFolder::new(cache_ops));
    let app: Box<dyn AppFolder> = Box::new(AndroidAppFolder::new(app_ops, writer));
    return crate::music_folder_library_worker::MusicFolderLibraryWorker::start(
        cache,
        app,
        identity(),
        opened_prefix,
    );
}

/// Seed facts under the cache root through the shared library.
fn seed_facts(ops: &StandIn, files: Vec<ObservedFile>, gain: f32) {
    let (mut library, _) = open_library(ops);
    library.apply_look(&look(files.clone()), 10);
    if let Some(first) = files.first() {
        assert!(library.record_measurement(first, decision(gain), Some(11)).is_some());
    }
    assert!(library.flush_facts().failure.is_none());
}

/// A prefixed look filters answers to the opened folder and keeps siblings from being marked gone.
#[test]
fn prefixed_worker_translates_both_ways_and_incomplete_look_marks_nothing_gone() {
    let ops = Arc::new(StandIn::new(7));
    let artist_file = observed(b"Artist/Alb\xC3\xBCm 50%: live/01 \xC3\xA9.flac", 10, 1_700_000_000_000_000_000);
    let sibling_file = observed(b"Artist2/other.flac", 20, 1_700_000_001_000_000_000);
    let outside_file = observed(b"Other/third.flac", 30, 1_700_000_002_000_000_000);
    seed_facts(
        &ops,
        vec![artist_file.clone(), sibling_file.clone(), outside_file.clone()],
        0.4,
    );
    let worker = start_worker(&ops, b"Artist".to_vec());
    let opened = worker.wait_open().expect("open answer");
    match worker.wait_event().expect("opened event") {
        crate::music_folder_library_worker::Event::Opened { .. } => {}
        _ => panic!("expected opened event"),
    }
    assert_eq!(opened.launch_list.len(), 1);
    assert!(opened.launch_list[0].path.ends_with(b"01 \xC3\xA9.flac"));
    assert!(!opened.launch_list[0].path.starts_with(b"Artist/"));
    let opened_path = opened.launch_list[0].path.clone();
    assert_eq!(opened.levels.len(), 1);
    assert_eq!(opened.levels[0].0, opened_path);

    worker
        .send_look(FolderLook {
            opened_folder: Vec::new(),
            files: Vec::new(),
            ended_without_error: false,
        }, 11)
        .expect("send incomplete look");
    match worker.wait_event().expect("event") {
        crate::music_folder_library_worker::Event::Looked { levels, changed, .. } => {
            assert!(changed.is_empty());
            assert_eq!(levels.len(), 1, "an incomplete look marks nothing as gone");
            assert_eq!(levels[0].0, opened_path);
        }
        _ => panic!("expected looked event"),
    }

    let artist_opened = observed(&opened_path, 10, 1_700_000_000_000_000_000);
    worker
        .send_look(FolderLook {
            opened_folder: Vec::new(),
            files: vec![artist_opened.clone()],
            ended_without_error: true,
        }, 12)
        .expect("send complete look of the opened folder");
    match worker.wait_event().expect("event") {
        crate::music_folder_library_worker::Event::Looked { changed, .. } => {
            assert!(changed.is_empty());
        }
        _ => panic!("expected looked event"),
    }
    let mut changed_file = artist_opened;
    changed_file.size = 11;
    worker
        .send_look(FolderLook {
            opened_folder: Vec::new(),
            files: vec![changed_file],
            ended_without_error: true,
        }, 13)
        .expect("send look with changed file");
    match worker.wait_event().expect("event") {
        crate::music_folder_library_worker::Event::Looked {
            levels,
            changed,
            ..
        } => {
            assert_eq!(changed, vec![opened_path.clone()], "the changed path reaches Kotlin");
            assert!(levels.is_empty(), "a changed file keeps no old level");
        }
        _ => panic!("expected looked event"),
    }
    drop(worker);
    let (_, answer) = open_library(&ops);
    let root_paths: Vec<Vec<u8>> = answer.launch_list.into_iter().map(|entry| return entry.path).collect();
    assert!(root_paths.contains(&sibling_file.path), "sibling outside the opened folder stays");
    assert!(root_paths.contains(&outside_file.path), "other folder outside the opened folder stays");
}

/// A write that fails at any step comes back with its error kind and the kept paths.
#[test]
fn failed_worker_write_reports_error_kind_and_kept_paths() {
    let steps = [
        Fault::WriteNote,
        Fault::Create,
        Fault::WriteNew,
        Fault::SyncNew,
        Fault::ReadBackNew,
        Fault::Rename,
    ];
    for fault in steps {
        let ops = Arc::new(StandIn::new(7));
        let worker = start_worker(&ops, Vec::new());
        let _opened = worker.wait_open().expect("open answer");
        match worker.wait_event().expect("opened event") {
            crate::music_folder_library_worker::Event::Opened { .. } => {}
            _ => panic!("expected opened event"),
        }
        let present = observed(b"A/1.flac", 10, 1_700_000_000_000_000_000);
        ops.fail_full_card(fault);
        worker
            .send_look(look(vec![present.clone()]), 10)
            .expect("send failing look");
        match worker.wait_event().expect("event") {
            crate::music_folder_library_worker::Event::Looked {
                written,
                failure_kind,
                kept,
                ..
            } => {
                assert_eq!(written, 0, "fault {fault:?} writes nothing");
                assert_eq!(failure_kind, Some(io::ErrorKind::StorageFull), "fault {fault:?} keeps its kind");
                assert_eq!(kept, vec![b"A/1.flac".to_vec()], "fault {fault:?} names kept paths");
            }
            _ => panic!("expected looked event"),
        }
        ops.clear_faults();
        worker.send_flush().expect("send flush");
        match worker.wait_event().expect("event") {
            crate::music_folder_library_worker::Event::Looked {
                written,
                failure_kind,
                kept,
                ..
            } => {
                assert_eq!(written, 1, "fault {fault:?} retry writes kept record");
                assert!(failure_kind.is_none(), "fault {fault:?} retry succeeds");
                assert!(kept.is_empty());
            }
            _ => panic!("expected looked event"),
        }
    }
}

/// A worker takes over a changed other device's facts file during a look.
#[test]
fn worker_takes_over_another_devices_changed_facts_file() {
    let ops = Arc::new(StandIn::new(7));
    let present = observed(b"A/1.flac", 10, 1_700_000_000_000_000_000);
    let other = Arc::new(StandIn::new(8));
    {
        let (mut library, _) = open_library(&other);
        library.apply_look(&look(vec![present.clone()]), 10);
        assert!(library.record_measurement(&present, decision(0.35), Some(11)).is_some());
        assert!(library.flush_facts().failure.is_none());
    }
    let other_name = file_name(FileKind::Facts, 8, 1);
    let other_bytes = other
        .state
        .lock()
        .expect("state")
        .files
        .get(&other_name)
        .cloned()
        .expect("other facts bytes");
    ops.state.lock().expect("state").files.insert(other_name, other_bytes);
    let worker = start_worker(&ops, Vec::new());
    let _opened = worker.wait_open().expect("open answer");
    match worker.wait_event().expect("opened event") {
        crate::music_folder_library_worker::Event::Opened { .. } => {}
        _ => panic!("expected opened event"),
    }
    worker
        .send_look(look(vec![present.clone()]), 10)
        .expect("send look");
    match worker.wait_event().expect("event") {
        crate::music_folder_library_worker::Event::Looked { levels, written, failure_kind, .. } => {
            assert!(failure_kind.is_none());
            assert_eq!(written, 2, "own fact and taken-over fact were written");
            assert_eq!(levels.len(), 1);
            assert_eq!(levels[0].1.gain, 0.35);
        }
        _ => panic!("expected looked event"),
    }
}

/// A hanging loader leaves the caller free,
/// allows a second folder to open,
/// and drops at once.
#[test]
fn hanging_loader_does_not_block_caller_second_folder_or_release() {
    let (entered_tx, entered_rx) = std::sync::mpsc::channel::<()>();
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let first = crate::music_folder_library_worker::MusicFolderLibraryWorker::start_with(
        identity(),
        Vec::new(),
        move || {
            let _ = entered_tx.send(());
            let _ = release_rx.recv();
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "provider hung"));
        },
    );
    entered_rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the loader started on its own thread");
    assert!(first.try_event().is_none(), "a hanging loader yields no event yet");
    let second_ops = Arc::new(StandIn::new(7));
    let second = start_worker(&second_ops, Vec::new());
    let opened = second.wait_open().expect("second folder opens while first hangs");
    assert!(opened.launch_list.is_empty());
    let started = std::time::Instant::now();
    drop(first);
    assert!(started.elapsed() < std::time::Duration::from_secs(1), "release does not wait");
    let _ = release_tx.send(());
    drop(second);
}

/// Opening through a failing folder reports its error kind in the opened event.
#[test]
fn open_failure_reports_its_error_kind_in_the_opened_event() {
    let ops = Arc::new(StandIn::new(7));
    ops.fail_once(Fault::List);
    let worker = start_worker(&ops, Vec::new());
    let _ = worker.wait_open().expect_err("opening reports the list failure");
    match worker.wait_event().expect("opened event") {
        crate::music_folder_library_worker::Event::Opened { summary, error_kind } => {
            assert!(summary.is_none());
            assert!(error_kind.is_some());
        }
        _ => panic!("expected opened event"),
    }
}
