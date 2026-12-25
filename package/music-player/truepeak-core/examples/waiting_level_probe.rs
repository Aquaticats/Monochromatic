//! Temporary measurement probe:
//! one waiting level's memory on the desktop and one append write at a million songs.
//! Not committed;
//! copied into truepeak-core/examples on the rented machine.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use truepeak_core::appended_records::{RecordFile, TrackFact};
use truepeak_core::{Decision, DecisionKind};
use truepeak_core::facts_of_a_library::{FolderLook, ObservedFile};
use truepeak_core::music_folder_library::{
    AppFolder, CacheFileEntry, CacheFolder, MusicFolderLibrary,
};
use truepeak_core::music_folder_library::when_a_write_is_due::WRITE_AFTER_WAITING_LEVELS;

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let now = LIVE.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
            PEAK.fetch_max(now, Ordering::SeqCst);
        }
        return ptr;
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        unsafe { System.dealloc(ptr, layout) };
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let out = unsafe { System.realloc(ptr, layout, new_size) };
        if !out.is_null() {
            if new_size >= layout.size() {
                LIVE.fetch_add(new_size - layout.size(), Ordering::SeqCst);
            } else {
                LIVE.fetch_sub(layout.size() - new_size, Ordering::SeqCst);
            }
        }
        return out;
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[derive(Default)]
struct Counts {
    read_bytes: AtomicU64,
    written_bytes: AtomicU64,
    opened_for_read: AtomicU64,
    opened_for_append: AtomicU64,
    created: AtomicU64,
    syncs: AtomicU64,
}

struct CountedFile {
    inner: File,
    counts: Arc<Counts>,
}

impl RecordFile for CountedFile {
    fn len(&self) -> io::Result<u64> {
        return self.inner.metadata().map(|meta| meta.len());
    }
    fn read_exact_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<()> {
        self.counts.read_bytes.fetch_add(buffer.len() as u64, Ordering::SeqCst);
        return self.inner.read_exact_at(buffer, offset);
    }
    fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()> {
        self.counts.written_bytes.fetch_add(bytes.len() as u64, Ordering::SeqCst);
        return self.inner.write_all_at(bytes, offset);
    }
    fn set_len(&self, length: u64) -> io::Result<()> {
        return self.inner.set_len(length);
    }
    fn sync_all(&self) -> io::Result<()> {
        self.counts.syncs.fetch_add(1, Ordering::SeqCst);
        return self.inner.sync_all();
    }
}

struct DirCache {
    dir: PathBuf,
    counts: Arc<Counts>,
}

impl DirCache {
    fn new(dir: PathBuf) -> Self {
        fs::create_dir_all(&dir).expect("cache dir");
        return Self { dir, counts: Arc::new(Counts::default()) };
    }
    fn path(&self, name: &OsStr) -> PathBuf {
        return self.dir.join(name);
    }
}

impl CacheFolder for Arc<DirCache> {
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        return (**self).list();
    }
    fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        return (**self).open_for_read(name);
    }
    fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        return (**self).open_for_append(name);
    }
    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        return (**self).create_new_file(final_name, write);
    }
    fn delete(&self, name: &OsStr) -> io::Result<()> {
        return (**self).delete(name);
    }
}

impl CacheFolder for DirCache {
    fn list(&self) -> io::Result<Vec<CacheFileEntry>> {
        let mut out = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            let modified = meta.modified()?.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
            out.push(CacheFileEntry {
                name: entry.file_name(),
                size: meta.len(),
                modified_nanos: modified.as_nanos() as i128,
            });
        }
        return Ok(out);
    }
    fn open_for_read(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        self.counts.opened_for_read.fetch_add(1, Ordering::SeqCst);
        return Ok(Box::new(CountedFile { inner: File::open(self.path(name))?, counts: Arc::clone(&self.counts) }));
    }
    fn open_for_append(&self, name: &OsStr) -> io::Result<Box<dyn RecordFile>> {
        self.counts.opened_for_append.fetch_add(1, Ordering::SeqCst);
        let inner = OpenOptions::new().read(true).write(true).open(self.path(name))?;
        return Ok(Box::new(CountedFile { inner, counts: Arc::clone(&self.counts) }));
    }
    fn create_new_file(
        &self,
        final_name: &OsStr,
        write: &mut dyn FnMut(&mut dyn RecordFile) -> io::Result<()>,
    ) -> io::Result<()> {
        self.counts.created.fetch_add(1, Ordering::SeqCst);
        let mut temp_name = final_name.to_os_string();
        temp_name.push(".tmp");
        let temp_path = self.path(&temp_name);
        let inner = OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&temp_path)?;
        let mut file = CountedFile { inner, counts: Arc::clone(&self.counts) };
        write(&mut file)?;
        drop(file);
        fs::rename(&temp_path, self.path(final_name))?;
        return Ok(());
    }
    fn delete(&self, name: &OsStr) -> io::Result<()> {
        return fs::remove_file(self.path(name));
    }
}

struct MemoryApp {
    notes: Mutex<HashMap<String, Vec<u8>>>,
    writer: u64,
}

impl MemoryApp {
    fn new(writer: u64) -> Self {
        return Self { notes: Mutex::new(HashMap::new()), writer };
    }
}

impl AppFolder for MemoryApp {
    fn read_note(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        return Ok(self.notes.lock().expect("notes").get(key).cloned());
    }
    fn write_note(&self, key: &str, bytes: &[u8]) -> io::Result<()> {
        self.notes.lock().expect("notes").insert(key.to_owned(), bytes.to_vec());
        return Ok(());
    }
    fn delete_note(&self, key: &str) -> io::Result<()> {
        self.notes.lock().expect("notes").remove(key);
        return Ok(());
    }
    fn writer_number(&self) -> u64 {
        return self.writer;
    }
    fn take_new_writer_number(&mut self) -> io::Result<u64> {
        self.writer += 1;
        return Ok(self.writer);
    }
}

fn path_of(index: u64) -> Vec<u8> {
    return format!("Artist {:04}/Album {:02}/{:02} - A Track Title {:07}.flac", index / 120, index / 12 % 10, index % 12 + 1, index).into_bytes();
}

fn observed_of(index: u64, path: &[u8]) -> ObservedFile {
    return ObservedFile { path: path.to_vec(), size: 1_000 + index, time_nanos: 1_700_000_000_000_000_000 + index as i128 };
}

fn main() {
    let base = std::env::temp_dir().join(format!("waiting-level-probe-{}", std::process::id()));
    let cache = Arc::new(DirCache::new(base.join("cache")));
    let identity = truepeak_core::default_policy().cache_identity(101);
    let mut library = MusicFolderLibrary::open(Box::new(Arc::clone(&cache)), Box::new(MemoryApp::new(7)), identity)
        .expect("opens")
        .0;
    let songs: u64 = 1_000_000;
    let mut files = Vec::with_capacity(songs as usize);
    for index in 0..songs {
        let path = path_of(index);
        files.push(observed_of(index, &path));
    }
    let begin = Instant::now();
    let look = library.apply_look(&FolderLook { opened_folder: Vec::new(), files, ended_without_error: true }, 10);
    let first = library.flush_facts();
    assert!(first.failure.is_none(), "first flush");
    let initial = cache.list().expect("list");
    let initial_facts_size = initial.iter().find(|entry| entry.name.to_string_lossy().contains("facts-current") || entry.name.to_string_lossy().contains("library-facts")).map(|entry| entry.size).unwrap_or(0);
    println!("initial_look_records={} initial_flush_written={} initial_secs={:.3} initial_file_bytes={} cache_files={}", look.records_to_add.len(), first.written.len(), begin.elapsed().as_secs_f64(), initial_facts_size, initial.len());
    drop(first);
    drop(look);

    // Measure just below the count limit: the time rule does not fire and no write happens.
    let waiting = WRITE_AFTER_WAITING_LEVELS;
    let before = LIVE.load(Ordering::SeqCst);
    cache.counts.read_bytes.store(0, Ordering::SeqCst);
    cache.counts.written_bytes.store(0, Ordering::SeqCst);
    cache.counts.opened_for_read.store(0, Ordering::SeqCst);
    cache.counts.opened_for_append.store(0, Ordering::SeqCst);
    cache.counts.created.store(0, Ordering::SeqCst);
    cache.counts.syncs.store(0, Ordering::SeqCst);
    for index in 0..waiting as u64 {
        let path = path_of(index);
        let observed = observed_of(index, &path);
        library.record_measurement(&observed, Decision { gain: 0.5, kind: DecisionKind::FullScanExact, measured_peak: 0.9, duration_secs: 180.0 }, Some(0x1234567890abcdef1234567890abcdef));
    }
    let with_waiting = LIVE.load(Ordering::SeqCst);
    println!(
        "desktop_waiting: levels={} pending={} live_delta_bytes={} bytes_per_level={:.1} track_fact_size={}",
        waiting,
        library.pending_fact_count(),
        with_waiting as i64 - before as i64,
        (with_waiting as f64 - before as f64) / waiting as f64,
        std::mem::size_of::<TrackFact>(),
    );

    // One more level crosses the count limit and makes the write due before the time rule.
    let index = waiting as u64;
    let path = path_of(index);
    let observed = observed_of(index, &path);
    library.record_measurement(&observed, Decision { gain: 0.5, kind: DecisionKind::FullScanExact, measured_peak: 0.9, duration_secs: 180.0 }, Some(0x1234567890abcdef1234567890abcdef));
    let write_begin = Instant::now();
    let written = library.flush_facts_if_due().expect("count made the write due");
    let write_secs = write_begin.elapsed().as_secs_f64();
    assert!(written.failure.is_none(), "append flush");
    let written_count = written.written.len();
    let after = LIVE.load(Ordering::SeqCst);
    let sizes = cache.list().expect("list");
    let facts_size = sizes.iter().map(|entry| entry.size).sum::<u64>();
    println!(
        "desktop_append: written={} secs={:.3} bytes_per_written={:.1} read_bytes={} written_bytes={} opened_read={} opened_append={} created={} syncs={} cache_bytes={}",
        written_count,
        write_secs,
        cache.counts.written_bytes.load(Ordering::SeqCst) as f64 / written_count as f64,
        cache.counts.read_bytes.load(Ordering::SeqCst),
        cache.counts.written_bytes.load(Ordering::SeqCst),
        cache.counts.opened_for_read.load(Ordering::SeqCst),
        cache.counts.opened_for_append.load(Ordering::SeqCst),
        cache.counts.created.load(Ordering::SeqCst),
        cache.counts.syncs.load(Ordering::SeqCst),
        facts_size,
    );
    drop(written);
    let after_drop = LIVE.load(Ordering::SeqCst);
    println!("desktop_after_flush: live_delta_bytes={} pending={}", after_drop as i64 - before as i64, library.pending_fact_count());
    let _ = after;
    let _ = base;
}
