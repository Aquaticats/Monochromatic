//! The bytes a library's facts take,
//! counted by an allocator that adds up what is live.
//! Its own test binary,
//! so no other test allocates while it counts,
//! and one test,
//! so the counts are taken one after another.
//!
//! The limits are bytes for each track,
//! about a tenth above what this layout takes for the paths made here
//! and well below what the layouts before it took.
#![cfg(feature = "service")]

use monochromatic_empty_home as _;

use std::alloc::{
    GlobalAlloc,
    Layout,
    System,
};
use std::ffi::OsStr;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use truepeak_core::appended_records::{
    FileKind,
    Record,
    RecordFile,
    TrackFact,
    file_name,
    write_new_file_unforced,
};
use truepeak_core::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};
use truepeak_core::music_folder_library::{
    AppFolder,
    CacheFileEntry,
    CacheFolder,
    MusicFolderLibrary,
};
use truepeak_core::{
    CacheIdentity,
    DecisionKind,
};

/// Tracks of the made library.
const TRACKS: usize = 100_000;
/// Tracks of one made folder.
const TRACKS_OF_A_FOLDER: usize = 10;
/// Most bytes for each track that the opened library may keep.
/// It took 125;
/// with a map of whole records it took 377.
const HELD_LIMIT: usize = 140;
/// Most bytes for each track at any moment of reading the file,
/// the launch list and levels handed to the app among them.
/// It took 363;
/// with a map of whole records it took 723.
const READ_PEAK_LIMIT: usize = 400;
/// Most bytes for each track at any moment of reading a file whose tracks are all marked gone,
/// so the app is handed an empty launch list and the reading alone is counted.
/// It took 130;
/// collecting all records before storing them took 380.
const READ_ALONE_LIMIT: usize = 180;
/// Most bytes for each track that a look with nothing changed may add,
/// its report among them.
/// It took 166;
/// indexing every fact for recognition took 279,
/// and with a map of whole records too 452.
const LOOK_PEAK_LIMIT: usize = 200;

/// Bytes allocated and not yet freed.
static LIVE: AtomicUsize = AtomicUsize::new(0);
/// Most bytes live at once since the last reset.
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// The system allocator with a running count.
struct Counting;

// SAFETY: every call goes to the system allocator unchanged; only counters are added.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        // SAFETY: the caller's layout is passed on as it came.
        let made = unsafe { System.alloc(layout) };
        if !made.is_null() {
            let now = LIVE.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        return made;
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        // SAFETY: the pointer came from `alloc` above with this layout.
        unsafe { System.dealloc(pointer, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Starts a new peak at what is live now and returns it.
fn start_counting() -> usize {
    let now = LIVE.load(Ordering::Relaxed);
    PEAK.store(now, Ordering::Relaxed);
    return now;
}

/// A cache folder that is one folder of the disk,
/// read only.
struct Folder(PathBuf);

impl CacheFolder for Folder {
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(&self.0)? {
            let found = entry?;
            out.push(CacheFileEntry {
                name: found.file_name(),
                size: found.metadata()?.len(),
                modified_nanos: 1,
            });
        }
        return Ok(out);
    }
    fn open_for_read(
        &self,
        name: &OsStr,
    ) -> io::Result<Box<dyn RecordFile>> {
        return Ok(Box::new(std::fs::File::open(self.0.join(name))?));
    }
    fn open_for_append(
        &self,
        _name: &OsStr,
    ) -> io::Result<Box<dyn RecordFile>> {
        return Err(io::Error::other("this test writes nothing"));
    }
    fn create_new_file(
        &self,
        _final_name: &OsStr,
        _write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        return Err(io::Error::other("this test writes nothing"));
    }
    fn delete(
        &self,
        _name: &OsStr,
    ) -> io::Result<()> {
        return Ok(());
    }
}

/// A device of writer number one with no notes.
struct App;

impl AppFolder for App {
    fn read_note(
        &self,
        _key: &str,
    ) -> io::Result<Option<Vec<u8>>> {
        return Ok(None);
    }
    fn write_note(
        &self,
        _key: &str,
        _bytes: &[u8],
    ) -> io::Result<()> {
        return Ok(());
    }
    fn delete_note(
        &self,
        _key: &str,
    ) -> io::Result<()> {
        return Ok(());
    }
    fn writer_number(&self) -> u64 {
        return 1;
    }
    fn take_new_writer_number(&mut self) -> io::Result<u64> {
        return Ok(2);
    }
}

/// The path of one made track,
/// about 45 bytes.
fn path(index: usize) -> Vec<u8> {
    let folder = index / TRACKS_OF_A_FOLDER;
    let track = index % TRACKS_OF_A_FOLDER;
    return format!(
        "Artist {:05}/Album {folder:05} of it/{track:02} Title {index:07}.flac",
        folder / 10
    )
    .into_bytes();
}

/// The file of one made track as a look sees it.
fn observed(index: usize) -> ObservedFile {
    return ObservedFile {
        path: path(index),
        size: 1000 + index as u64,
        time_nanos: 1_700_000_000_123_456_789,
    };
}

/// Writes the facts file of the made library:
/// measured records with every value present,
/// as a measured library holds them,
/// each marked gone on `gone_since_day` when one is given.
fn write_facts(
    dir: &std::path::Path,
    identity: CacheIdentity,
    gone_since_day: Option<u32>,
) {
    let records: Vec<Record> = (0..TRACKS)
        .map(|index| {
            let file = observed(index);
            return Record::Fact(TrackFact {
                path: file.path,
                size: file.size,
                time_nanos: file.time_nanos,
                duration_secs: Some(200.0),
                gain: Some(0.5),
                measured_peak: Some(0.9),
                decision_kind: Some(DecisionKind::FullScanExact),
                measured_by: Some(identity),
                content_id: Some(index as u128),
                gone_since_day,
            });
        })
        .collect();
    let written = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(dir.join(file_name(FileKind::Facts, 1, 1)))
        .expect("make the facts file");
    write_new_file_unforced(&written, &records).expect("write the facts file");
}

#[test]
fn a_library_of_many_tracks_takes_few_bytes_for_each() {
    let identity = CacheIdentity {
        policy_id: 1,
        meter_id: 2,
        decoder_stack_id: 3,
        schema_version: 4,
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("facts-stay-small-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("make the fixture folder");
    // The same records marked gone: the app is handed an empty list, so only the reading is counted.
    write_facts(&dir, identity, Some(1));
    let before_gone = start_counting();
    let (gone_library, gone_answer) =
        MusicFolderLibrary::open(Box::new(Folder(dir.clone())), Box::new(App), identity)
            .expect("open");
    let read_alone = (PEAK.load(Ordering::Relaxed) - before_gone) / TRACKS;
    assert!(gone_answer.launch_list.is_empty());
    drop(gone_answer);
    drop(gone_library);

    write_facts(&dir, identity, None);
    let before_read = start_counting();
    let (mut library, answer) =
        MusicFolderLibrary::open(Box::new(Folder(dir.clone())), Box::new(App), identity)
            .expect("open");
    let read_peak = (PEAK.load(Ordering::Relaxed) - before_read) / TRACKS;
    assert_eq!(answer.launch_list.len(), TRACKS);
    drop(answer);
    let held = (LIVE.load(Ordering::Relaxed) - before_read) / TRACKS;

    let look = FolderLook {
        opened_folder: Vec::new(),
        files: (0..TRACKS).map(observed).collect(),
        ended_without_error: true,
    };
    let before_look = start_counting();
    let report = library.apply_look(&look, 100);
    let look_peak = (PEAK.load(Ordering::Relaxed) - before_look) / TRACKS;
    assert_eq!(report.known.len(), TRACKS);
    assert!(report.records_to_add.is_empty());

    std::fs::remove_file(dir.join(file_name(FileKind::Facts, 1, 1)))
        .expect("remove the facts file");
    std::fs::remove_dir(&dir).expect("remove the fixture folder");
    println!(
        "bytes for each track: held {held}, peak of the reading alone {read_alone}, with the launch list {read_peak}, peak of the look {look_peak}"
    );
    assert!(
        read_alone <= READ_ALONE_LIMIT,
        "reading the facts file alone took {read_alone} bytes for each track at once, more than {READ_ALONE_LIMIT}"
    );
    assert!(
        held <= HELD_LIMIT,
        "the opened library keeps {held} bytes for each track, more than {HELD_LIMIT}"
    );
    assert!(
        read_peak <= READ_PEAK_LIMIT,
        "reading the facts file took {read_peak} bytes for each track at once, more than {READ_PEAK_LIMIT}"
    );
    assert!(
        look_peak <= LOOK_PEAK_LIMIT,
        "a look with nothing changed took {look_peak} bytes for each track at once, more than {LOOK_PEAK_LIMIT}"
    );
}
