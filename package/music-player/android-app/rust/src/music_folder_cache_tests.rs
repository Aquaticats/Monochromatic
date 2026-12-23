//! Host tests of the Android folder traits over an in-memory stand-in and the shared library scenarios.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io;
use std::sync::{Arc, Mutex};

use truepeak_core::appended_records::{
    FileKind,
    Record,
    RecordFile,
    TrackFact,
    file_name,
    write_new_file,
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
    return crate::service_run::android_identity();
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
fn a_facts_file_written_by_desktop_real_identity_is_accepted_by_android() {
    // Build the desktop app's real identity from its own lock file and the shared measuring code.
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let desktop_lock = std::fs::read_to_string(root.join("../../desktop-app/Cargo.lock"))
        .expect("read desktop Cargo.lock");
    let desktop_decoder =
        truepeak_core::decoder_lock_hash::decoder_stack_id_from_lock(&desktop_lock);
    let desktop_identity = truepeak_core::default_policy().cache_identity(desktop_decoder);
    let android = identity();
    assert_eq!(
        desktop_identity, android,
        "desktop and Android app identities match today"
    );
    // Write a real facts file through the public writer using the desktop identity.
    let path = root.join("target").join("test-scratch").join(format!(
        "desktop-facts-accepted-by-android-{}",
        std::process::id()
    ));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("make test scratch");
    }
    let relative = b"Album/01 Track.flac".to_vec();
    let fact = TrackFact {
        path: relative.clone(),
        size: 10,
        time_nanos: 1_700_000_000_000_000_000,
        duration_secs: Some(120.0),
        gain: Some(0.3),
        measured_peak: Some(0.8),
        decision_kind: Some(DecisionKind::FullScanExact),
        measured_by: Some(desktop_identity),
        content_id: Some(42),
        gone_since_day: None,
    };
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .expect("open scratch facts file");
    write_new_file(&file, &[Record::Fact(fact)]).expect("write facts file");
    let bytes = std::fs::read(&path).expect("read written facts bytes");
    let _ = std::fs::remove_file(&path);
    // Put those exact bytes into Android's folder stand-in and open with Android's real identity.
    let ops = StandIn::new(7);
    let own_name = file_name(FileKind::Facts, 7, 1);
    ops.state
        .lock()
        .expect("state")
        .files
        .insert(own_name, bytes);
    let (_library, answer) = open_library(&ops);
    assert_eq!(answer.levels.len(), 1, "Android accepted the desktop level");
    assert_eq!(answer.levels[0].0, relative);
    assert_eq!(answer.levels[0].1.gain, 0.3);
    assert_eq!(answer.levels[0].1.kind, DecisionKind::FullScanExact);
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
