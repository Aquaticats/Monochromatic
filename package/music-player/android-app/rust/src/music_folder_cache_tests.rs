//! Host tests of the Android folder traits over an in-memory stand-in and the shared library scenarios.

use std::collections::HashMap;
use std::ffi::{
    OsStr,
    OsString,
};
use std::io;
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc;
use std::sync::{
    Arc,
    Mutex,
};
use std::thread;
use std::time::Duration;

use truepeak_core::appended_records::{
    FileKind,
    ListeningState,
    Record,
    RecordFile,
    TrackFact,
    file_name,
    write_new_file,
};
use truepeak_core::facts_of_a_library::{
    FolderLook,
    Level,
    ObservedFile,
};
use truepeak_core::music_folder_library::{
    AppFolder,
    CacheFileEntry,
    CacheFolder,
    MusicFolderLibrary,
};
use truepeak_core::{
    Decision,
    DecisionKind,
};

use crate::music_folder_cache_folders::{
    AndroidAppFolder,
    AndroidCacheFolder,
    ERROR_ALREADY_EXISTS,
    ERROR_CREATE_UNSUPPORTED,
    ERROR_FULL_CARD,
    ERROR_INVALID_KEY,
    ERROR_MISSING_FILE,
    ERROR_MISSING_FOLDER,
    ERROR_REFUSED_WRITE,
    ERROR_RENAMED_FILE,
    FolderOps,
    error_from_code,
    error_with_exception,
};
use crate::music_folder_library_events::{
    Event,
    OPENED_ROWS_AT_ONCE,
    OpenSummary,
    REPORTED_ROWS_AT_ONCE,
    Report,
};
use crate::music_folder_library_requests::{
    Measured,
    Place,
};
use crate::music_folder_library_worker::{
    Folders,
    Located,
    MusicFolderLibraryWorker,
};
use crate::music_folder_owners_by_handle::{
    owner,
    register,
    release,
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
    OpenRead,
}

struct StandInState {
    files: HashMap<String, Vec<u8>>,
    notes: HashMap<String, Vec<u8>>,
    writer_number: u64,
    next_writer_number: u64,
    take_new_calls: usize,
    faults: Vec<(Fault, bool)>,
    error_once: Option<(Fault, fn() -> io::Error)>,
    clock: i128,
    opens_read: usize,
    opens_append: usize,
    opens_create: usize,
    closes_read: usize,
    closes_append: usize,
    closes_create: usize,
}

/// What one folder was asked to open and closed,
/// at a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenCounts {
    /// Opens for reading.
    reads: usize,
    /// Opens for appending.
    appends: usize,
    /// New files created and opened.
    creates: usize,
    /// Read handles dropped and closed.
    read_closes: usize,
    /// Append handles dropped and closed.
    append_closes: usize,
    /// Created handles dropped and closed.
    create_closes: usize,
}

/// Which opening a memory file handle came from,
/// so its close counts there.
#[derive(Clone, Copy)]
enum HandleKind {
    /// Opened for reading.
    Read,
    /// Opened for appending.
    Append,
    /// Created new.
    Create,
}

#[derive(Clone)]
pub(crate) struct StandIn {
    state: Arc<Mutex<StandInState>>,
}

struct MemFile {
    state: Arc<Mutex<StandInState>>,
    name: String,
    is_new: bool,
    kind: HandleKind,
}

impl StandIn {
    pub(crate) fn new(writer_number: u64) -> StandIn {
        return StandIn {
            state: Arc::new(Mutex::new(StandInState {
                files: HashMap::new(),
                notes: HashMap::new(),
                writer_number,
                next_writer_number: writer_number + 1,
                take_new_calls: 0,
                faults: Vec::new(),
                error_once: None,
                clock: 1,
                opens_read: 0,
                opens_append: 0,
                opens_create: 0,
                closes_read: 0,
                closes_append: 0,
                closes_create: 0,
            })),
        };
    }

    fn open_counts(&self) -> OpenCounts {
        let guard = self.state.lock().expect("state");
        return OpenCounts {
            reads: guard.opens_read,
            appends: guard.opens_append,
            creates: guard.opens_create,
            read_closes: guard.closes_read,
            append_closes: guard.closes_append,
            create_closes: guard.closes_create,
        };
    }

    fn reset_open_counts(&self) {
        let mut guard = self.state.lock().expect("state");
        guard.opens_read = 0;
        guard.opens_append = 0;
        guard.opens_create = 0;
        guard.closes_read = 0;
        guard.closes_append = 0;
        guard.closes_create = 0;
    }

    fn fail_once(
        &self,
        fault: Fault,
    ) {
        self.state
            .lock()
            .expect("state")
            .faults
            .push((fault, false));
    }

    fn fail_full_card(
        &self,
        fault: Fault,
    ) {
        self.state.lock().expect("state").faults.push((fault, true));
    }

    fn clear_faults(&self) {
        self.state.lock().expect("state").faults.clear();
    }

    fn fail_with(
        &self,
        fault: Fault,
        error: fn() -> io::Error,
    ) {
        self.state.lock().expect("state").error_once = Some((fault, error));
    }

    fn maybe(
        &self,
        fault: Fault,
    ) -> io::Result<()> {
        let mut guard = self.state.lock().expect("state");
        if let Some((item, make)) = guard.error_once
            && item == fault
        {
            guard.error_once = None;
            return Err(make());
        }
        let Some(index) = guard
            .faults
            .iter()
            .position(|(item, _)| return *item == fault)
        else {
            return Ok(());
        };
        let (_, full) = guard.faults.remove(index);
        if full || fault == Fault::SyncNew {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "the storage card is full",
            ));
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

    fn corrupt_file(
        &self,
        name: &str,
    ) {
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

    fn open_read_handle(
        &self,
        name: &str,
    ) -> io::Result<Box<dyn RecordFile>> {
        self.maybe(Fault::OpenRead)?;
        let mut guard = self.state.lock().expect("state");
        if !guard.files.contains_key(name) {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        }
        guard.opens_read += 1;
        drop(guard);
        return Ok(Box::new(MemFile {
            state: Arc::clone(&self.state),
            name: name.to_owned(),
            is_new: false,
            kind: HandleKind::Read,
        }));
    }

    fn open_append_handle(
        &self,
        name: &str,
    ) -> io::Result<Box<dyn RecordFile>> {
        self.maybe(Fault::OpenRead)?;
        let mut guard = self.state.lock().expect("state");
        if !guard.files.contains_key(name) {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        }
        guard.opens_append += 1;
        drop(guard);
        return Ok(Box::new(MemFile {
            state: Arc::clone(&self.state),
            name: name.to_owned(),
            is_new: false,
            kind: HandleKind::Append,
        }));
    }

    fn create_file_handle(
        &self,
        name: &str,
    ) -> io::Result<Box<dyn RecordFile>> {
        self.maybe(Fault::Create)?;
        let mut guard = self.state.lock().expect("state");
        if guard.files.contains_key(name) {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "temp exists"));
        }
        guard.files.insert(name.to_owned(), Vec::new());
        guard.clock += 1;
        guard.opens_create += 1;
        drop(guard);
        return Ok(Box::new(MemFile {
            state: Arc::clone(&self.state),
            name: name.to_owned(),
            is_new: true,
            kind: HandleKind::Create,
        }));
    }

    fn rename(
        &self,
        from: &str,
        to: &str,
    ) -> io::Result<()> {
        self.maybe(Fault::Rename)?;
        let mut guard = self.state.lock().expect("state");
        if guard.files.contains_key(to) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "target exists",
            ));
        }
        let Some(bytes) = guard.files.remove(from) else {
            return Err(io::Error::new(io::ErrorKind::NotFound, "source missing"));
        };
        guard.files.insert(to.to_owned(), bytes);
        guard.clock += 1;
        return Ok(());
    }

    fn delete(
        &self,
        name: &str,
    ) -> io::Result<()> {
        self.maybe(Fault::Delete)?;
        let mut guard = self.state.lock().expect("state");
        if guard.files.remove(name).is_none() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no such file"));
        }
        return Ok(());
    }

    fn read_note(
        &self,
        key: &str,
    ) -> io::Result<Option<Vec<u8>>> {
        return Ok(self.state.lock().expect("state").notes.get(key).cloned());
    }

    fn write_note(
        &self,
        key: &str,
        bytes: &[u8],
    ) -> io::Result<()> {
        self.maybe(Fault::WriteNote)?;
        self.state
            .lock()
            .expect("state")
            .notes
            .insert(key.to_owned(), bytes.to_vec());
        return Ok(());
    }

    fn delete_note(
        &self,
        key: &str,
    ) -> io::Result<()> {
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

/// Counts the close of one opened handle when it drops.
impl Drop for MemFile {
    fn drop(&mut self) {
        let mut guard = self.state.lock().expect("state");
        match self.kind {
            HandleKind::Read => guard.closes_read += 1,
            HandleKind::Append => guard.closes_append += 1,
            HandleKind::Create => guard.closes_create += 1,
        }
    }
}

impl RecordFile for MemFile {
    fn len(&self) -> io::Result<u64> {
        let guard = self.state.lock().expect("state");
        return guard
            .files
            .get(&self.name)
            .map(|bytes| return bytes.len() as u64)
            .ok_or_else(|| {
                return io::Error::new(io::ErrorKind::NotFound, "missing");
            });
    }

    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> io::Result<()> {
        if self.is_new {
            self.maybe_new(Fault::ReadBackNew)?;
        }
        let guard = self.state.lock().expect("state");
        let bytes = guard.files.get(&self.name).expect("file exists");
        let start = offset as usize;
        let Some(end) = start.checked_add(buffer.len()) else {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "offset overflow",
            ));
        };
        if end > bytes.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "short read"));
        }
        buffer.copy_from_slice(&bytes[start..end]);
        return Ok(());
    }

    fn write_all_at(
        &self,
        bytes: &[u8],
        offset: u64,
    ) -> io::Result<()> {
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

    fn set_len(
        &self,
        length: u64,
    ) -> io::Result<()> {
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
    fn maybe_new(
        &self,
        fault: Fault,
    ) -> io::Result<()> {
        let mut guard = self.state.lock().expect("state");
        if let Some((item, make)) = guard.error_once
            && item == fault
        {
            guard.error_once = None;
            return Err(make());
        }
        let Some(index) = guard
            .faults
            .iter()
            .position(|(item, _)| return *item == fault)
        else {
            return Ok(());
        };
        let (_, full) = guard.faults.remove(index);
        if full || fault == Fault::SyncNew {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "the storage card is full",
            ));
        }
        return Err(io::Error::other("injected failure"));
    }
}

fn identity() -> truepeak_core::CacheIdentity {
    return crate::service_run::android_identity();
}

pub(crate) fn observed(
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

pub(crate) fn look(files: Vec<ObservedFile>) -> FolderLook {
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

fn open_library(
    ops: &StandIn
) -> (
    MusicFolderLibrary,
    truepeak_core::music_folder_library::OpenAnswer,
) {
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
    assert_eq!(
        error_from_code(ERROR_MISSING_FOLDER).kind(),
        io::ErrorKind::NotFound
    );
    assert_eq!(
        error_from_code(ERROR_MISSING_FILE).kind(),
        io::ErrorKind::NotFound
    );
    assert_eq!(
        error_from_code(ERROR_CREATE_UNSUPPORTED).kind(),
        io::ErrorKind::Unsupported
    );
    assert_eq!(
        error_from_code(ERROR_REFUSED_WRITE).kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(
        error_from_code(ERROR_FULL_CARD).kind(),
        io::ErrorKind::StorageFull
    );
    assert_eq!(
        error_from_code(ERROR_RENAMED_FILE).kind(),
        io::ErrorKind::Other
    );
    assert_eq!(
        error_from_code(ERROR_ALREADY_EXISTS).kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(
        error_from_code(ERROR_INVALID_KEY).kind(),
        io::ErrorKind::InvalidInput
    );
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
                ops.names()
                    .iter()
                    .all(|name| return !name.ends_with(".tmp")),
                "fault {fault:?} removes its temporary file: {:?}",
                ops.names()
            );
        }
        ops.clear_faults();
        let (mut library, _) = open_library(&ops);
        library.apply_look(&look(present.clone()), 10);
        let done = library.flush_facts();
        assert!(
            done.failure.is_none(),
            "fault {fault:?} retries: {:?}",
            done.failure
        );
        assert_eq!(done.written.len(), 1);
        assert_eq!(
            ops.take_new_calls(),
            0,
            "fault {fault:?} keeps the writer number"
        );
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
    assert!(
        retried.failure.is_none(),
        "the kept record is written on retry"
    );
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
        assert!(
            library
                .record_measurement(&present[0], decision(0.3), Some(11))
                .is_some()
        );
        assert!(library.flush_facts().failure.is_none());
    }
    assert_eq!(ops.take_new_calls(), 1);
    let new_name = file_name(FileKind::Facts, 8, 1);
    let names = ops.names();
    assert!(names.contains(&own_name), "the old file stays: {names:?}");
    assert!(
        names.contains(&new_name),
        "the new writer number writes its own file: {names:?}"
    );
}

#[test]
fn notes_round_trip_and_delete_as_absent() {
    let ops = Arc::new(StandIn::new(7));
    let app_ops: Arc<dyn FolderOps> = ops.clone();
    let mut app = AndroidAppFolder::new(app_ops, 7);
    assert_eq!(app.read_note("library-facts-current").expect("read"), None);
    app.write_note("library-facts-current", b"note")
        .expect("write");
    assert_eq!(
        app.read_note("library-facts-current").expect("read"),
        Some(b"note".to_vec())
    );
    app.delete_note("library-facts-current").expect("delete");
    app.delete_note("library-facts-current")
        .expect("delete absent");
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
    let create_error = cache
        .create_new_file(bad, &mut |_| return Ok(()))
        .expect_err("create refused");
    assert_eq!(create_error.kind(), io::ErrorKind::InvalidInput);
    let delete_error = cache.delete(bad).expect_err("delete refused");
    assert_eq!(delete_error.kind(), io::ErrorKind::InvalidInput);
}

/// What:
///     `A_HANG` is how long a test waits for something that has to come
///     before it says that it never came.
/// Why:
///     it only ends a test that would wait for ever,
///     and says nothing about how fast the player is.
///     A test that checks that nothing comes keeps its own short wait.
pub(crate) const A_HANG: Duration = Duration::from_secs(300);

/// Names each test owner's folder apart,
/// unless a test wants one folder twice.
static NEXT_FOLDER: AtomicUsize = AtomicUsize::new(0);

fn folder_key() -> String {
    return format!(
        "test-folder-{}",
        NEXT_FOLDER.fetch_add(1, Ordering::Relaxed)
    );
}

/// A clock that stands still,
/// so a write comes due only where nothing was written since the folder opened.
fn still_clock() -> Box<dyn Fn() -> std::time::Instant + Send> {
    let start = std::time::Instant::now();
    return Box::new(move || return start);
}

/// The finding of a folder over the stand-in.
/// Track addresses are `track:` followed by the path below the opened folder.
fn located(
    ops: Arc<dyn FolderOps>,
    key: String,
    opened_prefix: Vec<u8>,
) -> Located {
    return Located {
        folder_key: key,
        opened_prefix,
        folders: Box::new(move || {
            let writer: u64 = ops.writer_number()?;
            let folders: Folders = (
                Box::new(AndroidCacheFolder::new(Arc::clone(&ops))) as Box<dyn CacheFolder>,
                Box::new(AndroidAppFolder::new(ops, writer)) as Box<dyn AppFolder>,
            );
            return Ok(folders);
        }),
        opened_path_of: Box::new(|uri| {
            return uri
                .strip_prefix("track:")
                .map(|path| return path.as_bytes().to_vec());
        }),
        clock: still_clock(),
    };
}

/// Start an owner over the stand-in under one folder key.
fn start_keyed(
    ops: &StandIn,
    key: String,
    opened_prefix: Vec<u8>,
) -> Arc<MusicFolderLibraryWorker> {
    let shared: Arc<dyn FolderOps> = Arc::new(ops.clone());
    return Arc::new(MusicFolderLibraryWorker::start_with(
        identity(),
        move || {
            return Ok(located(shared, key, opened_prefix));
        },
    ));
}

pub(crate) fn start_worker(
    ops: &StandIn,
    opened_prefix: Vec<u8>,
) -> Arc<MusicFolderLibraryWorker> {
    return start_keyed(ops, folder_key(), opened_prefix);
}

/// Read the next answer on a thread of its own,
/// so a wait that never ends fails the test.
fn next(worker: &Arc<MusicFolderLibraryWorker>) -> Option<Event> {
    let (sender, receiver) = mpsc::channel::<Option<Event>>();
    let waiting = Arc::clone(worker);
    thread::spawn(move || {
        let _ = sender.send(waiting.wait_event());
    });
    return receiver
        .recv_timeout(A_HANG)
        .expect("an answer or the end");
}

pub(crate) fn opened(worker: &Arc<MusicFolderLibraryWorker>) -> OpenSummary {
    // What:     `let mut` makes a value that later runs are appended to.
    // Why:      A long list is answered in runs; these tests ask about the whole of it.
    let mut whole: OpenSummary = opened_run(worker);
    while whole.more_follows {
        let mut run: OpenSummary = opened_run(worker);
        whole.launch_list.append(&mut run.launch_list);
        whole.more_follows = run.more_follows;
    }
    return whole;
}

/// The next answer,
/// which has to be a run of the opened library.
fn opened_run(worker: &Arc<MusicFolderLibraryWorker>) -> OpenSummary {
    return match next(worker) {
        Some(Event::Opened(Ok(summary))) => summary,
        _ => panic!("expected the opened library"),
    };
}

#[test]
fn a_long_report_is_handed_out_in_runs_and_the_look_answer_is_on_the_last() {
    let ops = StandIn::new(7);
    let count: usize = 2 * REPORTED_ROWS_AT_ONCE + 1;
    let files: Vec<ObservedFile> = (0..count)
        .map(|number| return observed(format!("A/{number:05}.flac").as_bytes(), 10, 20))
        .collect();
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(files), 10);
    let runs: Vec<(usize, bool, bool)> = (0..3)
        .map(|_| {
            return match next(&worker) {
                Some(Event::Reported(report)) => {
                    (report.rows.len(), report.more_follows, report.looked)
                }
                _ => panic!("expected the answer to a look"),
            };
        })
        .collect();
    assert_eq!(
        runs,
        vec![
            (REPORTED_ROWS_AT_ONCE, true, false),
            (REPORTED_ROWS_AT_ONCE, true, false),
            (1, false, true),
        ]
    );
    close_and_finish(worker);
}

#[test]
fn a_long_list_is_opened_in_runs_and_the_next_answer_waits_behind_them() {
    let ops = StandIn::new(7);
    let count: usize = 2 * OPENED_ROWS_AT_ONCE + 1;
    let files: Vec<ObservedFile> = (0..count)
        .map(|number| return observed(format!("A/{number:05}.flac").as_bytes(), 10, 20))
        .collect();
    seed_measured_facts(&ops, &files, 0.5);
    let worker = start_worker(&ops, Vec::new());
    // A look asked for while the list is still being handed out is answered after its last run.
    worker.send_look(look(files), 11);
    let runs: Vec<(usize, bool)> = (0..3)
        .map(|_| {
            let run = opened_run(&worker);
            return (run.launch_list.len(), run.more_follows);
        })
        .collect();
    assert_eq!(
        runs,
        vec![
            (OPENED_ROWS_AT_ONCE, true),
            (OPENED_ROWS_AT_ONCE, true),
            (1, false)
        ]
    );
    let _ = report(&worker);
    close_and_finish(worker);
}

pub(crate) fn report(worker: &Arc<MusicFolderLibraryWorker>) -> Report {
    let mut whole = match next(worker) {
        Some(Event::Reported(report)) => report,
        _ => panic!("expected the answer to a look or a write"),
    };
    while whole.more_follows {
        let next_run = match next(worker) {
            Some(Event::Reported(report)) => report,
            _ => panic!("expected the next run of the answer"),
        };
        whole.rows.extend(next_run.rows);
        whole.changed.extend(next_run.changed);
        whole.kept.extend(next_run.kept);
        whole.looked = whole.looked || next_run.looked;
        if whole.problem.is_none() {
            whole.problem = next_run.problem;
        }
        whole.more_follows = next_run.more_follows;
    }
    return whole;
}

/// The levels an answer's rows carry,
/// by path.
fn levels_of(answer: &Report) -> Vec<(Vec<u8>, Level)> {
    let mut out: Vec<(Vec<u8>, Level)> = Vec::new();
    for row in &answer.rows {
        // `if let Some(level)` runs only for a row that carries one.
        if let Some(level) = row.level {
            out.push((row.path.clone(), level));
        }
    }
    return out;
}

/// Close and wait until the owner's thread has ended,
/// so its writes are in the stand-in.
pub(crate) fn close_and_finish(worker: Arc<MusicFolderLibraryWorker>) {
    worker.close();
    worker.wait_until_ended();
}

pub(crate) fn measured(
    path: &str,
    size: u64,
    time: i128,
    gain: f32,
) -> Measured {
    return Measured {
        track_uri: format!("track:{path}"),
        size,
        time_nanos: time,
        decision: decision(gain),
        content_id: None,
    };
}

fn seed_facts(
    ops: &StandIn,
    files: Vec<ObservedFile>,
    gain: f32,
) {
    let (mut library, _) = open_library(ops);
    library.apply_look(&look(files.clone()), 10);
    if let Some(first) = files.first() {
        assert!(
            library
                .record_measurement(first, decision(gain), Some(11))
                .is_some()
        );
    }
    assert!(library.flush_facts().failure.is_none());
}

/// Write the facts of `files`,
/// each with a level of `gain`,
/// as an earlier run would have.
pub(crate) fn seed_measured_facts(
    ops: &StandIn,
    files: &[ObservedFile],
    gain: f32,
) {
    let (mut library, _) = open_library(ops);
    // `&` lends the look to the library, which copies what it keeps.
    library.apply_look(&look(files.to_vec()), 10);
    for file in files {
        assert!(
            library
                .record_measurement(file, decision(gain), Some(11))
                .is_some()
        );
    }
    assert!(library.flush_facts().failure.is_none());
}

#[test]
fn worker_opens_and_integrates_a_look_through_messages() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    assert!(opened(&worker).launch_list.is_empty());
    let present = look(vec![
        observed(b"A/1.flac", 10, 1_700_000_000_000_000_000),
        observed(b"A/2.flac", 20, 1_700_000_001_000_000_000),
    ]);
    worker.send_look(present.clone(), 10);
    let first = report(&worker);
    assert_eq!(first.written, 2);
    assert!(first.problem.is_none());
    worker.send_look(present, 11);
    assert_eq!(report(&worker).written, 0);
}

/// A reader waiting while another thread releases the owner gets the end,
/// and no later call finds the owner or does anything.
#[test]
fn releasing_an_owner_wakes_its_reader_and_leaves_nothing_behind() {
    let ops = StandIn::new(7);
    let shared: Arc<dyn FolderOps> = Arc::new(ops.clone());
    let key = folder_key();
    let number = register(MusicFolderLibraryWorker::start_with(
        identity(),
        move || {
            return Ok(located(shared, key, Vec::new()));
        },
    ));
    let held = owner(number).expect("registered");
    opened(&held);
    let (sender, receiver) = mpsc::channel::<bool>();
    let waiting = Arc::clone(&held);
    thread::spawn(move || {
        let _ = sender.send(waiting.wait_event().is_none());
    });
    release(number);
    assert!(
        receiver
            .recv_timeout(A_HANG)
            .expect("the reader wakes")
    );
    assert!(owner(number).is_none());
    release(number);
    // A call that looked the owner up before the release does nothing.
    held.send_look(look(vec![observed(b"A/1.flac", 10, 1)]), 10);
    held.send_flush();
    assert!(held.wait_event().is_none());
    assert!(
        ops.names().is_empty(),
        "a closed owner writes nothing for a later call"
    );
}

/// A failed opening is answered once,
/// then the end.
#[test]
fn a_failed_opening_is_answered_once_and_then_ends() {
    let ops = StandIn::new(7);
    ops.fail_once(Fault::List);
    let worker = start_worker(&ops, Vec::new());
    match next(&worker) {
        Some(Event::Opened(Err(problem))) => assert_eq!(problem.code, 9),
        _ => panic!("expected the failed opening"),
    }
    assert!(next(&worker).is_none());
}

/// A thread that panics ends the wait instead of leaving the reader asleep.
#[test]
fn a_panic_on_the_owners_thread_ends_the_wait() {
    let worker = Arc::new(MusicFolderLibraryWorker::start_with(identity(), || {
        panic!("a provider answer the app did not expect");
    }));
    assert!(next(&worker).is_none());
}

/// Closed before the folder was found:
/// nothing is opened.
#[test]
fn an_owner_closed_while_finding_its_folder_opens_nothing() {
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (ran_tx, ran_rx) = mpsc::channel::<()>();
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let worker = Arc::new(MusicFolderLibraryWorker::start_with(
        identity(),
        move || {
            let _ = entered_tx.send(());
            let _ = release_rx.recv();
            return Ok(Located {
                folder_key: folder_key(),
                opened_prefix: Vec::new(),
                folders: Box::new(move || {
                    let _ = ran_tx.send(());
                    return Err(io::Error::other("must not be asked"));
                }),
                opened_path_of: Box::new(|_| return None),
                clock: still_clock(),
            });
        },
    ));
    entered_rx
        .recv_timeout(A_HANG)
        .expect("the folder is being found");
    worker.close();
    assert!(next(&worker).is_none());
    release_tx.send(()).expect("the thread waits");
    // The sender inside `folders` is dropped unused.
    assert_eq!(
        ran_rx.recv_timeout(A_HANG),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
}

/// The second owner of one folder opens only after the first one ended.
#[test]
fn a_second_owner_of_one_folder_waits_for_the_first() {
    let ops = StandIn::new(7);
    let key = folder_key();
    let first = start_keyed(&ops, key.clone(), Vec::new());
    opened(&first);
    let second = start_keyed(&ops, key.clone(), Vec::new());
    let (sender, receiver) = mpsc::channel::<bool>();
    let waiting = Arc::clone(&second);
    thread::spawn(move || {
        let _ = sender.send(matches!(waiting.wait_event(), Some(Event::Opened(Ok(_)))));
    });
    assert!(
        receiver.recv_timeout(Duration::from_millis(300)).is_err(),
        "the second owner must not open beside the first",
    );
    first.send_look(
        look(vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)]),
        10,
    );
    first.close();
    assert!(
        receiver
            .recv_timeout(A_HANG)
            .expect("opens once the first ended")
    );
    second.send_look(
        look(vec![observed(b"A/2.flac", 20, 1_700_000_000_000_000_000)]),
        10,
    );
    report(&second);
    assert_eq!(ops.take_new_calls(), 0, "no records were mixed");
}

/// A second owner closed while it waits gives up its wait.
#[test]
fn a_second_owner_closed_while_waiting_stops_waiting() {
    let key = folder_key();
    let held =
        crate::music_folder_one_owner_per_folder::claim(&key, || return false).expect("free");
    let closed = Arc::new(AtomicBool::new(false));
    let theirs = Arc::clone(&closed);
    let (sender, receiver) = mpsc::channel::<bool>();
    let (entered_tx, entered_rx) = mpsc::channel();
    let wanted = key.clone();
    thread::spawn(move || {
        let asked = std::cell::Cell::new(false);
        let got = crate::music_folder_one_owner_per_folder::claim(&wanted, || {
            if !asked.get() {
                asked.set(true);
                let _ = entered_tx.send(());
            }
            return theirs.load(Ordering::SeqCst);
        });
        let _ = sender.send(got.is_none());
    });
    entered_rx
        .recv_timeout(A_HANG)
        .expect("the second owner asks before it waits");
    closed.store(true, Ordering::SeqCst);
    crate::music_folder_one_owner_per_folder::wake_waiting_claims();
    assert!(
        receiver
            .recv_timeout(A_HANG)
            .expect("the wait ends")
    );
    drop(held);
}

/// Dropping or closing an owner returns at once while its provider hangs,
/// and another folder opens meanwhile.
#[test]
fn a_hanging_provider_holds_up_only_its_own_thread() {
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let first = Arc::new(MusicFolderLibraryWorker::start_with(
        identity(),
        move || {
            let _ = entered_tx.send(());
            let _ = release_rx.recv();
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "provider hung",
            ));
        },
    ));
    entered_rx
        .recv_timeout(A_HANG)
        .expect("the loader runs on its own thread");
    let second = start_worker(&StandIn::new(7), Vec::new());
    assert!(opened(&second).launch_list.is_empty());
    first.close();
    assert!(next(&first).is_none());
    let _ = release_tx.send(());
}

/// The phone's own file is recognized at the next look,
/// with the walk's milliseconds,
/// also for a level measured from a time cut to seconds.
#[test]
fn a_level_measured_to_the_second_stays_at_the_next_look() {
    // What `WalkedFile.modifiedMs` 1_766_500_123_456 becomes, and the same cut to seconds.
    let walked: i128 = 1_766_500_123_456_000_000;
    let cut: i128 = 1_766_500_123_000_000_000;
    for measured_before_the_look in [false, true] {
        let ops = StandIn::new(7);
        let worker = start_worker(&ops, Vec::new());
        opened(&worker);
        let present = look(vec![observed(b"A/1.flac", 10, walked)]);
        if measured_before_the_look {
            worker.record_measured(measured("A/1.flac", 10, cut, 0.4));
            worker.send_flush();
            assert_eq!(
                report(&worker).written,
                0,
                "it waits for the file's exact time"
            );
            worker.send_look(present.clone(), 10);
            assert_eq!(levels_of(&report(&worker)).len(), 1);
        } else {
            worker.send_look(present.clone(), 10);
            report(&worker);
            worker.record_measured(measured("A/1.flac", 10, cut, 0.4));
            worker.send_flush();
            assert_eq!(report(&worker).written, 1);
        }
        worker.send_look(present, 11);
        let again = report(&worker);
        assert!(again.changed.is_empty(), "the file is recognized");
        assert!(
            again.rows.is_empty(),
            "a recognized file is not named again"
        );
        close_and_finish(worker);
        assert_eq!(open_library(&ops).1.levels.len(), 1, "its level stays");
    }
}

/// Desktop's levels for the same music:
/// an exact time on exFAT,
/// and a whole-second time shifted by a time zone on FAT.
#[test]
fn desktops_times_of_the_same_file_are_recognized() {
    // exFAT stores hundredths, so desktop's nanoseconds equal the phone's milliseconds.
    let exfat: i128 = 1_766_500_123_450_000_000;
    // FAT stores even whole seconds of local time; the two systems may read them an hour apart.
    let fat_desktop: i128 = 1_766_500_124_000_000_000;
    let fat_phone: i128 = fat_desktop + 3_600_000_000_000;
    for (desktop_time, phone_time) in [(exfat, exfat), (fat_desktop, fat_phone)] {
        let ops = StandIn::new(7);
        seed_facts(&ops, vec![observed(b"A/1.flac", 10, desktop_time)], 0.4);
        let worker = start_worker(&ops, Vec::new());
        opened(&worker);
        worker.send_look(look(vec![observed(b"A/1.flac", 10, phone_time)]), 11);
        let answer = report(&worker);
        assert!(answer.changed.is_empty());
        // A time that differs is written down anew and names the track; the same time names nothing.
        assert_eq!(
            levels_of(&answer).len(),
            usize::from(phone_time != desktop_time)
        );
        close_and_finish(worker);
        let (_, kept) = open_library(&ops);
        assert_eq!(kept.levels.len(), 1);
        assert_eq!(kept.levels[0].1.gain, 0.4);
    }
}

/// Levels sent before closing are written,
/// though no flush was asked for.
#[test]
fn closing_writes_what_waits() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    worker.record_measured(measured("A/1.flac", 10, 1_766_500_123_000_000_000, 0.4));
    close_and_finish(worker);
    let (_, answer) = open_library(&ops);
    assert_eq!(answer.levels.len(), 1);
}

/// A flush asked inside the half-minute wait writes the waiting levels at once.
#[test]
fn a_flush_writes_levels_that_wait_inside_the_half_minute_wait() {
    let ops = StandIn::new(7);
    let time: i128 = 1_766_500_123_000_000_000;
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(vec![observed(b"A/1.flac", 10, time)]), 10);
    assert!(report(&worker).problem.is_none());
    worker.record_measured(measured("A/1.flac", 10, time, 0.4));
    worker.send_flush();
    let flushed = report(&worker);
    assert_eq!(flushed.written, 1, "the flush writes at once");
    close_and_finish(worker);
    assert_eq!(open_library(&ops).1.levels.len(), 1);
}

/// Closing the folder inside the half-minute wait writes its waiting levels at once.
#[test]
fn closing_writes_levels_that_wait_inside_the_half_minute_wait() {
    let ops = StandIn::new(7);
    let time: i128 = 1_766_500_123_000_000_000;
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(vec![observed(b"A/1.flac", 10, time)]), 10);
    assert!(report(&worker).problem.is_none());
    worker.record_measured(measured("A/1.flac", 10, time, 0.4));
    close_and_finish(worker);
    assert_eq!(
        open_library(&ops).1.levels.len(),
        1,
        "the close writes what waited inside the half minute"
    );
}

/// The app applies an answer as changes.
/// An answer about the last track and position carries no row,
/// so it costs nothing and takes no level away.
#[test]
fn the_answer_about_a_written_place_carries_no_level_and_takes_none_away() {
    let ops = StandIn::new(7);
    seed_facts(
        &ops,
        vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)],
        0.4,
    );
    let worker = start_worker(&ops, Vec::new());
    assert_eq!(
        opened(&worker).levels.len(),
        1,
        "the opening carries the level"
    );
    worker.write_listening_state(Place {
        track_uri: "track:A/1.flac".to_owned(),
        position_secs: 42.0,
        written_at_nanos: 1_766_500_000_000_000_000,
    });
    let answer = report(&worker);
    assert_eq!(answer.written, 1);
    assert!(answer.rows.is_empty());
    assert!(answer.changed.is_empty());
    close_and_finish(worker);
    assert_eq!(open_library(&ops).1.levels.len(), 1);
}

/// A level sent before a written place stays for the next flush's answer,
/// which the place's answer does not take from it.
#[test]
fn a_level_sent_before_a_written_place_is_answered_by_the_flush() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    // The first level goes at once; the second waits for its turn.
    worker.record_measured(measured("A/2.flac", 10, 1_766_500_123_456_000_000, 0.4));
    assert_eq!(report(&worker).written, 1);
    worker.record_measured(measured("A/1.flac", 10, 1_766_500_123_456_000_000, 0.4));
    worker.write_listening_state(Place {
        track_uri: "track:A/1.flac".to_owned(),
        position_secs: 42.0,
        written_at_nanos: 1_766_500_000_000_000_000,
    });
    assert!(report(&worker).rows.is_empty());
    worker.send_flush();
    let flushed = report(&worker);
    assert_eq!(levels_of(&flushed).len(), 1);
    assert_eq!(
        flushed.rows[0].duration_secs,
        Some(decision(0.4).duration_secs)
    );
    close_and_finish(worker);
}

/// A file a whole look misses gets a row with nothing in it,
/// once:
/// the app forgets its length and level,
/// and a later look without changes says nothing of it.
#[test]
fn a_missing_file_is_named_once_with_nothing_in_its_row() {
    let ops = StandIn::new(7);
    let time: i128 = 1_700_000_000_000_000_000;
    let both = vec![
        observed(b"A/1.flac", 10, time),
        observed(b"A/2.flac", 20, time),
    ];
    seed_facts(&ops, both.clone(), 0.4);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    let one = look(vec![both[1].clone()]);
    worker.send_look(one.clone(), 11);
    let missed = report(&worker);
    assert_eq!(missed.rows.len(), 1);
    assert_eq!(missed.rows[0].path, b"A/1.flac".to_vec());
    assert!(missed.rows[0].level.is_none() && missed.rows[0].duration_secs.is_none());
    assert!(
        missed.changed.is_empty(),
        "a file that is only missing keeps its level in the table of gains"
    );
    worker.send_look(one.clone(), 11);
    assert!(
        report(&worker).rows.is_empty(),
        "the same day says nothing again"
    );
    worker.send_look(one, 12);
    let dropped = report(&worker);
    assert_eq!(
        dropped.changed,
        vec![b"A/1.flac".to_vec()],
        "a later day drops the record"
    );
    assert_eq!(dropped.rows.len(), 1);
    close_and_finish(worker);
}

/// A level another device's file brings for a track already listed here names that track.
#[test]
fn a_level_taken_over_for_a_listed_track_is_answered() {
    let ops = StandIn::new(7);
    let present = observed(b"A/1.flac", 10, 1_700_000_000_000_000_000);
    // This device lists the file without a level.
    let (mut library, _) = open_library(&ops);
    library.apply_look(&look(vec![present.clone()]), 10);
    assert!(library.flush_facts().failure.is_none());
    drop(library);
    let other = StandIn::new(8);
    seed_facts(&other, vec![present.clone()], 0.35);
    let other_name = file_name(FileKind::Facts, 8, 1);
    let other_bytes = other
        .state
        .lock()
        .expect("state")
        .files
        .get(&other_name)
        .cloned()
        .expect("other facts bytes");
    ops.state
        .lock()
        .expect("state")
        .files
        .insert(other_name, other_bytes);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(vec![present]), 10);
    assert_eq!(levels_of(&report(&worker)).len(), 1);
    close_and_finish(worker);
}

/// A folder that cannot be written holds every record,
/// and each failed write names only the ones that are new,
/// so the answer stays the size of the batch.
#[test]
fn a_record_that_cannot_be_written_is_named_once() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    let time: i128 = 1_766_500_123_456_000_000;
    // The first level goes at once, and is refused.
    ops.fail_full_card(Fault::Create);
    worker.record_measured(measured("A/1.flac", 10, time, 0.4));
    let first = report(&worker);
    assert!(first.problem.is_some());
    assert_eq!(first.kept, vec![b"A/1.flac".to_vec()]);
    // The stand-in's full card refuses one call, so each write is given its own.
    ops.fail_full_card(Fault::Create);
    worker.record_measured(measured("A/2.flac", 10, time, 0.4));
    worker.send_flush();
    let second = report(&worker);
    assert!(second.problem.is_some());
    assert_eq!(second.kept, vec![b"A/2.flac".to_vec()]);
    ops.fail_full_card(Fault::Create);
    worker.send_flush();
    let nothing_new = report(&worker);
    assert!(nothing_new.problem.is_some());
    assert!(nothing_new.kept.is_empty());
    ops.clear_faults();
    worker.send_flush();
    assert_eq!(report(&worker).written, 2, "both records waited");
    close_and_finish(worker);
}

/// The listening place lands in its own file with the caller's time,
/// is kept when the write fails,
/// and a flush writes it.
#[test]
fn the_listening_place_is_written_kept_on_failure_and_read_at_the_next_opening() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, b"Artist".to_vec());
    opened(&worker);
    ops.fail_full_card(Fault::Create);
    worker.write_listening_state(Place {
        track_uri: "track:A/1.flac".to_owned(),
        position_secs: 42.0,
        written_at_nanos: 1_766_500_000_000_000_000,
    });
    let failed = report(&worker);
    assert_eq!(failed.written, 0);
    assert_eq!(failed.kept, vec![b"A/1.flac".to_vec()]);
    assert_eq!(failed.problem.expect("the write failed").code, 5);
    worker.send_flush();
    let retried = report(&worker);
    assert_eq!(retried.written, 1);
    assert!(retried.problem.is_none());
    close_and_finish(worker);
    assert_eq!(ops.names(), vec![file_name(FileKind::ListeningState, 7, 1)]);
    let again = start_worker(&ops, b"Artist".to_vec());
    let place = opened(&again).last_place.expect("a place");
    assert_eq!(place.path, b"A/1.flac".to_vec());
    assert_eq!(place.position_secs, 42.0);
    assert_eq!(place.written_at_nanos, 1_766_500_000_000_000_000);
}

/// Facts a folder refused are written with the next write into it that works,
/// here the listening place,
/// and only then.
#[test]
fn facts_a_folder_refused_are_written_when_the_listening_place_gets_through() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    let place = |position_secs: f64| {
        return Place {
            track_uri: "track:A/1.flac".to_owned(),
            position_secs,
            written_at_nanos: 1_766_500_000_000_000_000,
        };
    };
    // The first level goes at once, and is refused.
    ops.fail_full_card(Fault::Create);
    worker.record_measured(measured("A/1.flac", 10, 1_766_500_123_456_000_000, 0.4));
    assert!(report(&worker).problem.is_some());
    // A place that does not get through says nothing about the folder, so the facts wait.
    ops.fail_full_card(Fault::Create);
    worker.write_listening_state(place(0.5));
    assert_eq!(report(&worker).written, 0);
    ops.clear_faults();
    worker.write_listening_state(place(1.0));
    let working = report(&worker);
    assert!(working.problem.is_none());
    assert_eq!(working.written, 2, "the place and the record that waited");
    worker.write_listening_state(place(2.0));
    assert_eq!(report(&worker).written, 1, "the record is written once");
    // A level that waits for its turn is not written by a place.
    worker.record_measured(measured("A/2.flac", 10, 1_766_500_123_456_000_000, 0.4));
    worker.write_listening_state(place(3.0));
    assert_eq!(report(&worker).written, 1);
    close_and_finish(worker);
}

/// A drive's own error number,
/// the earlier write and the size needed reach the answer.
#[test]
fn a_drive_error_reaches_the_answer_with_its_number_and_the_size_needed() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(vec![observed(b"A/1.flac", 10, 1)]), 10);
    assert!(report(&worker).problem.is_none());
    ops.fail_with(Fault::WriteNote, || return io::Error::from_raw_os_error(5));
    worker.send_look(
        look(vec![
            observed(b"A/1.flac", 10, 1),
            observed(b"A/2.flac", 20, 1),
        ]),
        10,
    );
    let problem = report(&worker).problem.expect("the write failed");
    assert_eq!(problem.errno, 5);
    assert_eq!(problem.code, 9);
    assert!(problem.earlier_write_worked);
    assert!(problem.bytes_needed > 0);
    assert!(problem.exception.is_none());
}

/// The exception Kotlin caught travels with the error to the answer.
#[test]
fn the_exception_of_a_provider_call_reaches_the_answer() {
    let ops = StandIn::new(7);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    ops.fail_with(Fault::Create, || {
        return error_with_exception(ERROR_REFUSED_WRITE, Some(Arc::new("the exception")));
    });
    worker.send_look(look(vec![observed(b"A/1.flac", 10, 1)]), 10);
    let problem = report(&worker).problem.expect("the write failed");
    assert_eq!(problem.code, ERROR_REFUSED_WRITE);
    assert!(!problem.earlier_write_worked);
    let held = problem.exception.expect("the exception is kept");
    assert_eq!(held.downcast_ref::<&str>(), Some(&"the exception"));
}

/// A prefixed look filters answers to the opened folder and keeps siblings from being marked gone.
#[test]
fn prefixed_worker_translates_both_ways_and_incomplete_look_marks_nothing_gone() {
    let ops = StandIn::new(7);
    let artist_file = observed(
        b"Artist/Alb\xC3\xBCm 50%: live/01 \xC3\xA9.flac",
        10,
        1_700_000_000_000_000_000,
    );
    let sibling_file = observed(b"Artist2/other.flac", 20, 1_700_000_001_000_000_000);
    let outside_file = observed(b"Other/third.flac", 30, 1_700_000_002_000_000_000);
    seed_facts(
        &ops,
        vec![
            artist_file.clone(),
            sibling_file.clone(),
            outside_file.clone(),
        ],
        0.4,
    );
    let worker = start_worker(&ops, b"Artist".to_vec());
    let summary = opened(&worker);
    assert_eq!(summary.launch_list.len(), 1);
    assert!(summary.launch_list[0].path.ends_with(b"01 \xC3\xA9.flac"));
    assert!(!summary.launch_list[0].path.starts_with(b"Artist/"));
    let opened_path = summary.launch_list[0].path.clone();
    assert_eq!(summary.levels.len(), 1);
    assert_eq!(summary.levels[0].0, opened_path);
    worker.send_look(
        FolderLook {
            opened_folder: Vec::new(),
            files: Vec::new(),
            ended_without_error: false,
        },
        11,
    );
    let incomplete = report(&worker);
    assert!(incomplete.changed.is_empty());
    assert!(
        incomplete.rows.is_empty(),
        "an incomplete look marks nothing as gone"
    );
    let artist_opened = observed(&opened_path, 10, 1_700_000_000_000_000_000);
    worker.send_look(look(vec![artist_opened.clone()]), 12);
    assert!(report(&worker).changed.is_empty());
    let mut changed_file = artist_opened;
    changed_file.size = 11;
    worker.send_look(look(vec![changed_file]), 13);
    let changed = report(&worker);
    assert_eq!(
        changed.changed,
        vec![opened_path],
        "the changed path reaches Kotlin"
    );
    assert_eq!(changed.rows.len(), 1);
    assert!(
        changed.rows[0].level.is_none(),
        "a changed file keeps no old level"
    );
    close_and_finish(worker);
    let (_, answer) = open_library(&ops);
    let root_paths: Vec<Vec<u8>> = answer
        .launch_list
        .into_iter()
        .map(|entry| return entry.path)
        .collect();
    assert!(
        root_paths.contains(&sibling_file.path),
        "sibling outside the opened folder stays"
    );
    assert!(
        root_paths.contains(&outside_file.path),
        "other folder outside the opened folder stays"
    );
}

/// A write that fails at any step comes back with its code and the kept paths,
/// and a flush retries it.
#[test]
fn failed_worker_write_reports_its_code_and_kept_paths() {
    let steps = [
        Fault::WriteNote,
        Fault::Create,
        Fault::WriteNew,
        Fault::SyncNew,
        Fault::ReadBackNew,
        Fault::Rename,
    ];
    for fault in steps {
        let ops = StandIn::new(7);
        let worker = start_worker(&ops, Vec::new());
        opened(&worker);
        ops.fail_full_card(fault);
        worker.send_look(
            look(vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)]),
            10,
        );
        let failed = report(&worker);
        assert_eq!(failed.written, 0, "fault {fault:?} writes nothing");
        assert_eq!(
            failed.problem.expect("failed").code,
            5,
            "fault {fault:?} keeps its code"
        );
        assert_eq!(
            failed.kept,
            vec![b"A/1.flac".to_vec()],
            "fault {fault:?} names kept paths"
        );
        ops.clear_faults();
        worker.send_flush();
        let retried = report(&worker);
        assert_eq!(
            retried.written, 1,
            "fault {fault:?} retry writes kept record"
        );
        assert!(retried.problem.is_none(), "fault {fault:?} retry succeeds");
        assert!(retried.kept.is_empty());
    }
}

/// A worker takes over a changed other device's facts file during a look.
#[test]
fn worker_takes_over_another_devices_changed_facts_file() {
    let ops = StandIn::new(7);
    let present = observed(b"A/1.flac", 10, 1_700_000_000_000_000_000);
    let other = StandIn::new(8);
    seed_facts(&other, vec![present.clone()], 0.35);
    let other_name = file_name(FileKind::Facts, 8, 1);
    let other_bytes = other
        .state
        .lock()
        .expect("state")
        .files
        .get(&other_name)
        .cloned()
        .expect("other facts bytes");
    ops.state
        .lock()
        .expect("state")
        .files
        .insert(other_name, other_bytes);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(vec![present]), 10);
    let answer = report(&worker);
    assert!(answer.problem.is_none());
    assert_eq!(
        answer.written, 2,
        "own fact and taken-over fact were written"
    );
    let levels = levels_of(&answer);
    assert_eq!(levels.len(), 1);
    assert_eq!(levels[0].1.gain, 0.35);
}

/// One file of another device that cannot be read keeps this device neither from writing its own nor from
/// answering the look that measuring waits for.
#[test]
fn an_unreadable_file_of_another_device_stops_no_writing() {
    let ops = StandIn::new(7);
    let present = observed(b"A/1.flac", 10, 1_766_500_123_000_000_000);
    seed_facts(&ops, vec![present.clone()], 0.4);
    ops.state.lock().expect("state").writer_number = 8;
    ops.fail_full_card(Fault::OpenRead);
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(vec![present]), 11);
    let answer = report(&worker);
    assert!(answer.looked);
    assert!(answer.problem.is_none());
    assert_eq!(answer.written, 1, "its own file is written");
    assert!(levels_of(&answer).is_empty(), "nothing could be taken over");
    close_and_finish(worker);
}

/// How many measured levels one write carries in the opening-count test:
/// one record and enough records to cross an ordinary buffer.
const WRITE_RECORD_COUNTS: [usize; 2] = [1, 64];

/// A write of levels opens the facts file for appending once and closes that handle once.
#[test]
fn a_write_of_levels_opens_the_file_for_appending_once_however_many_records() {
    let time: i128 = 1_700_000_000_000_000_000;
    for count in WRITE_RECORD_COUNTS {
        let ops = StandIn::new(7);
        let files: Vec<ObservedFile> = (0..count)
            .map(|number| {
                return observed(format!("A/{number:04}.flac").as_bytes(), 10, time);
            })
            .collect();
        let (mut library, _) = open_library(&ops);
        library.apply_look(&look(files.clone()), 10);
        assert!(library.flush_facts().failure.is_none());
        ops.reset_open_counts();
        for file in &files {
            assert!(
                library
                    .record_measurement(file, decision(0.5), Some(11))
                    .is_some()
            );
        }
        let flushed = library.flush_facts();
        assert!(flushed.failure.is_none());
        assert_eq!(flushed.written.len(), count);
        let counts = ops.open_counts();
        assert_eq!(
            counts.appends, 1,
            "one opening for appending for {count} records"
        );
        assert_eq!(
            counts.append_closes, 1,
            "one close for the append opening for {count} records"
        );
        assert_eq!(counts.creates, 0, "an append creates no file");
    }
}

/// Reading the tail record of the own facts file opens that file once and closes it once.
#[test]
fn a_read_of_the_last_record_opens_the_file_once() {
    let ops = StandIn::new(7);
    seed_facts(
        &ops,
        vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)],
        0.4,
    );
    ops.reset_open_counts();
    let (_library, answer) = open_library(&ops);
    assert_eq!(answer.levels.len(), 1);
    let counts = ops.open_counts();
    assert_eq!(counts.reads, 1, "one opening for reading");
    assert_eq!(counts.read_closes, 1, "one close for the read opening");
}

/// Appending a second listening state opens its file for appending once and closes it once.
#[test]
fn writing_the_listening_state_appends_through_one_open_and_close() {
    let ops = StandIn::new(7);
    let (mut library, _) = open_library(&ops);
    let first = ListeningState {
        path: b"A/1.flac".to_vec(),
        position_secs: 1.0,
        written_at_nanos: 1_700_000_000_000_000_000,
    };
    assert!(library.write_listening_state(first).failure.is_none());
    ops.reset_open_counts();
    let second = ListeningState {
        path: b"A/1.flac".to_vec(),
        position_secs: 2.0,
        written_at_nanos: 1_700_000_001_000_000_000,
    };
    let written = library.write_listening_state(second);
    assert!(written.failure.is_none());
    assert_eq!(written.written.len(), 1);
    let counts = ops.open_counts();
    assert_eq!(counts.appends, 1, "one opening for appending");
    assert_eq!(counts.append_closes, 1, "one close for the append opening");
    assert_eq!(counts.creates, 0, "an append creates no file");
}

/// A new listening-state file is created and opened once,
/// then closed once before the rename.
#[test]
fn writing_a_new_listening_state_file_opens_the_created_handle_once() {
    let ops = StandIn::new(7);
    let (mut library, _) = open_library(&ops);
    ops.reset_open_counts();
    let state = ListeningState {
        path: b"A/1.flac".to_vec(),
        position_secs: 1.0,
        written_at_nanos: 1_700_000_000_000_000_000,
    };
    let written = library.write_listening_state(state);
    assert!(written.failure.is_none());
    let counts = ops.open_counts();
    assert_eq!(counts.creates, 1, "one created file handle");
    assert_eq!(counts.create_closes, 1, "one close for the created handle");
    assert_eq!(counts.appends, 0, "a new file is not appended to");
}

/// A new facts file is created and opened once,
/// then closed once before the rename.
#[test]
fn writing_a_new_facts_file_opens_the_created_handle_once() {
    let ops = StandIn::new(7);
    let (mut library, _) = open_library(&ops);
    library.apply_look(
        &look(vec![observed(b"A/1.flac", 10, 1_700_000_000_000_000_000)]),
        10,
    );
    ops.reset_open_counts();
    let flushed = library.flush_facts();
    assert!(flushed.failure.is_none());
    let counts = ops.open_counts();
    assert_eq!(counts.creates, 1, "one created file handle");
    assert_eq!(counts.create_closes, 1, "one close for the created handle");
    assert_eq!(counts.appends, 0, "a new file is not appended to");
}

/// Measures 5,000 invented tracks in batches,
/// then opens and looks again with nothing changed.
/// Times are printed,
/// not asserted:
/// the folder is held in memory,
/// so they leave the provider out.
#[test]
fn a_large_library_is_written_in_batches_and_an_unchanged_launch_writes_nothing() {
    let ops = StandIn::new(7);
    let time: i128 = 1_766_500_123_456_000_000;
    let paths: Vec<String> = (0..5_000)
        .map(|number| return format!("A/{number}.flac"))
        .collect();
    let files: Vec<ObservedFile> = paths
        .iter()
        .map(|path| return observed(path.as_bytes(), 10, time))
        .collect();
    let worker = start_worker(&ops, Vec::new());
    opened(&worker);
    worker.send_look(look(files.clone()), 10);
    let mut writes: usize = usize::from(report(&worker).written > 0);
    for batch in paths.chunks(32) {
        for path in batch {
            worker.record_measured(measured(path, 10, time, 0.4));
        }
        worker.send_flush();
        writes += usize::from(report(&worker).written > 0);
    }
    close_and_finish(worker);
    let started = std::time::Instant::now();
    let again = start_worker(&ops, Vec::new());
    assert_eq!(opened(&again).launch_list.len(), 5_000);
    let opening = started.elapsed();
    again.send_look(look(files), 10);
    let answer = report(&again);
    println!(
        "writes {writes}, unchanged launch: opened in {opening:?}, look answered after {:?}",
        started.elapsed()
    );
    assert_eq!(writes, 158, "one for the list and one for each batch of 32");
    assert_eq!(answer.written, 0);
    assert!(answer.rows.is_empty(), "nothing changed");
    close_and_finish(again);
}
