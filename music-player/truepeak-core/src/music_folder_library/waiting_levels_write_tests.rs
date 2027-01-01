//! What one facts write costs on a million-song file in the in-memory folder:
//! how many opens,
//! reads,
//! writes and bytes the folder is asked for at three sizes of waiting levels,
//! and how the processor time of one write grows between two sizes.

use std::collections::HashMap;
use std::time::{
    Duration,
    Instant,
};

#[cfg(unix)]
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

use super::super::MusicFolderLibrary;
use super::super::test_folder::{
    InMemoryApp,
    InMemoryCache,
};
use crate::appended_records::{
    BYTES_IN_ONE_WRITE,
    TrackFact,
};
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

/// Songs already in the facts file when the measured write runs.
const SONGS_ON_FILE: usize = 1_000_000;
/// Waiting levels whose write is counted in the folder.
const COUNTED_SIZES: [usize; 3] = [16_384, 32_768, 131_072];
/// The smaller size timed by the time-growth assertion;
/// the larger is four times it.
#[cfg(unix)]
const TIMED_SMALLEST: usize = 32_768;
/// Levels one record stands for in the measured write.
const GAIN: f32 = 0.5;

fn identity() -> crate::policy::CacheIdentity {
    return crate::policy::default_policy().cache_identity(101);
}

/// Path of song [number],
/// in path order and 55 bytes long like the plan's invented library.
fn path_of(number: usize) -> Vec<u8> {
    return format!(
        "Artist {:04}/Album {:02}/{:02} - A Track Title {:07}.flac",
        number / 120,
        number / 12 % 10,
        number % 12 + 1,
        number
    )
    .into_bytes();
}

fn observed(number: usize) -> ObservedFile {
    return ObservedFile {
        path: path_of(number),
        size: 1_000 + number as u64,
        time_nanos: 1_700_000_000_000_000_000 + number as i128,
    };
}

fn decision() -> Decision {
    return Decision {
        gain: GAIN,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.9,
        duration_secs: 180.0,
    };
}

/// A prepared library over a million-song facts file and one measured write of waiting levels.
struct PreparedWrite {
    library: MusicFolderLibrary,
    cache: InMemoryCache,
    app: InMemoryApp,
    file_name: std::ffi::OsString,
    base_length: u64,
    base_last_record: Vec<u8>,
    base_record_count: u64,
    base_notes: HashMap<String, Vec<u8>>,
    pending: Option<Vec<TrackFact>>,
}

impl PreparedWrite {
    /// Builds a million-song file once and holds [waiting] measured levels ready to write.
    fn new(waiting: usize) -> PreparedWrite {
        let cache = InMemoryCache::new_without_steps();
        let app = InMemoryApp::new(7);
        let mut library =
            MusicFolderLibrary::open(Box::new(cache.clone()), Box::new(app.clone()), identity())
                .expect("library opens")
                .0;
        let files: Vec<ObservedFile> = (0..SONGS_ON_FILE).map(observed).collect();
        library.apply_look(
            &FolderLook {
                opened_folder: Vec::new(),
                files,
                ended_without_error: true,
            },
            10,
        );
        let first = library.flush_facts();
        assert!(first.failure.is_none(), "the million-song file is written");
        drop(first);
        let file_name = library
            .facts_slot
            .current_name
            .clone()
            .expect("own facts file name");
        let base_length = library.facts_slot.length;
        let base_last_record = library.facts_slot.last_record.clone();
        let base_record_count = library.facts_slot.record_count;
        let base_notes = app.state.lock().expect("app state").notes.clone();
        for number in 0..waiting {
            assert!(
                library
                    .record_measurement(&observed(number), decision(), None)
                    .is_some()
            );
        }
        assert_eq!(library.pending_fact_count(), waiting);
        return PreparedWrite {
            library,
            cache,
            app,
            file_name,
            base_length,
            base_last_record,
            base_record_count,
            base_notes,
            pending: None,
        };
    }

    /// Puts the folder,
    /// the slot and the notes back as they stood before,
    /// then makes the one write.
    fn write_once(&mut self) {
        if let Some(pending) = self.pending.take() {
            self.library.pending_facts = pending;
        }
        self.library.facts_slot.length = self.base_length;
        self.library.facts_slot.last_record = self.base_last_record.clone();
        self.library.facts_slot.record_count = self.base_record_count;
        let stored = self
            .cache
            .state
            .lock()
            .expect("cache state")
            .files
            .get(&self.file_name)
            .expect("own facts file")
            .clone();
        stored
            .lock()
            .expect("file")
            .bytes
            .truncate(self.base_length as usize);
        self.app.state.lock().expect("app state").notes = self.base_notes.clone();
        let result = self.library.flush_facts();
        assert!(result.failure.is_none(), "the measured write works");
        self.pending = Some(result.written);
    }
}

/// One facts write of waiting levels appends only them,
/// reads a few tail bytes,
/// and never rewrites.
#[test]
fn a_facts_write_of_waiting_levels_appends_large_pieces_and_never_rewrites_the_million_song_file() {
    for waiting in COUNTED_SIZES {
        let mut prepared = PreparedWrite::new(waiting);
        prepared.cache.reset_counts();
        let started = Instant::now();
        prepared.write_once();
        let elapsed: Duration = started.elapsed();
        let counts = prepared.cache.counted();
        println!(
            "waiting {waiting}: lists={} open_reads={} open_appends={} creates={} reads={} read_bytes={} writes={} write_bytes={} syncs={} millis={}",
            counts.lists,
            counts.open_reads,
            counts.open_appends,
            counts.creates,
            counts.reads,
            counts.read_bytes,
            counts.writes,
            counts.write_bytes,
            counts.syncs,
            elapsed.as_millis(),
        );
        assert_eq!(counts.creates, 0, "an append writes no new file");
        assert_eq!(counts.open_appends, 1);
        assert!(counts.open_reads <= 2, "one owner check and one tail frame");
        assert!(
            counts.writes as u64 <= counts.write_bytes / BYTES_IN_ONE_WRITE as u64 + 1,
            "the levels are written in large pieces, not one by one: {} writes",
            counts.writes,
        );
        assert_eq!(counts.syncs, 1);
        assert!(
            counts.read_bytes < 1_000_000,
            "reads a few tail bytes, not the whole {} MB file, got {}",
            prepared.base_length / 1_000_000,
            counts.read_bytes,
        );
        assert!(counts.write_bytes > (waiting as u64) * 100);
    }
}

/// How the processor time of one write grows with the levels that wait.
/// Only on Unix:
/// the crate that measures the growth is empty on other systems.
#[cfg(unix)]
#[test]
fn the_time_of_a_facts_write_grows_no_faster_than_its_waiting_levels() {
    assert_time_grows_linearly(
        "one facts write of waiting levels onto a million-song in-memory file",
        TIMED_SMALLEST,
        |waiting: usize| return PreparedWrite::new(waiting),
        |prepared: &mut PreparedWrite| prepared.write_once(),
    );
}
