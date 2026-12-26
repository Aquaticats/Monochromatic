//! Host tests of the Android service's time and Opus lock recovery.
//!
//! The tests drive the actor directly with local files standing in for Android content URIs.
//! The production JNI opener opens the same descriptors through Kotlin's `ParcelFileDescriptor`.

/// Import the actor state and its view payload types from the parent module.
use super::*;
/// Import the filesystem helpers that write synthetic Opus files into the scratch folder.
use std::fs;
/// Import the owned file type used by the test's local opener.
use std::fs::File;
/// Import path types for the scratch folder and synthetic files.
use std::path::{
    Path,
    PathBuf,
};
/// Import shared ownership for the test opener.
use std::sync::Arc;
/// Import atomic counting for how many files the Opus unlock read.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Import the actor construction identity and view opener trait.
use crate::service_run::android_identity;
use crate::service_views::{
    FileOpener,
    SharedFileOpener,
    ViewPayload,
};
/// Import the shared cache's content-ID,
/// file reader,
/// and lock constants.
use truepeak_core::{
    ContentFormat,
    FileReadAt,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    cache_flow::Opened,
    cache_locks::{
        EXTRA,
        K,
        L_ROOT,
        L_SUB,
        OPUS_TRY_LOCKS,
    },
    content_id,
};

/// Number of synthetic tracks in the one-album test view.
const TRACKS: usize = 10;
/// Number of album folders in the large-library fixture.
const LARGE_FOLDERS: usize = 24;
/// Number of synthetic tracks in each folder of the large-library fixture.
const LARGE_TRACKS_PER_FOLDER: usize = 100;
/// Number of new files added to the large library by the rescan test.
const NEW_TRACKS: usize = 3;
/// Number of synthetic tracks in the album whose Opus lock reads are counted.
const CANDIDATE_ALBUM_TRACKS: usize = 30;
/// Number of files one Opus lock may read:
/// its members plus the tolerated changes.
const LOCK_CANDIDATES: usize = K + EXTRA;
/// Number of files in the album whose Opus lock fallback must give up.
/// What:
///     `GIVE_UP_ALBUM_TRACKS` is twice the most files a capped fallback may read.
/// Why:
///     An album larger than the cap shows whether giving up stays inside the sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIVE_UP_ALBUM_TRACKS = OPUS_TRY_LOCKS * LOCK_CANDIDATES * 2;
/// ```
const GIVE_UP_ALBUM_TRACKS: usize = OPUS_TRY_LOCKS * LOCK_CANDIDATES * 2;
/// Byte width of one album folder in the test view.
const ALBUM: &str = "Album 0";
/// Unit identity standing in for the media library's external volume.
const UNIT: &str = "external_primary";
/// Base whole-second modification time shared by the test view.
const BASE_MTIME_NS: i128 = 1_650_000_000_000_000_000;
/// Spacing between consecutive whole-second modification times.
const TRACK_MTIME_STEP_NS: i128 = 2_000_000_000;
/// A non-multiple of the fifteen-minute FAT shift step,
/// so every time lock misses.
const CHANGED_MTIME_SHIFT_NS: i128 = 60_000_000_000;
/// Uncompressed test decision stored with each track.
const TEST_DECISION: Decision = Decision {
    gain: 0.75,
    kind: DecisionKind::FullScanExact,
    measured_peak: 0.9,
    duration_secs: 210.5,
};

/// Local-file opener that counts every descriptor read requested for Opus lock recovery.
struct CountingOpener {
    /// Number of files opened so far.
    opens: AtomicUsize,
}

/// Open a local test file through the same path the Android opener takes through Kotlin.
impl FileOpener for CountingOpener {
    /// Count the open and return the file,
    /// or `None` when it cannot be opened.
    fn open(
        &self,
        uri: &str,
    ) -> Option<File> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        return File::open(uri).ok();
    }
}

/// Disposable scratch folder under the crate's target directory.
struct Scratch(PathBuf);

/// Create a unique scratch folder and remove it when dropped.
impl Scratch {
    /// Create a fresh folder named after `label` and this process.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("service-locks-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch folder created");
        return Scratch(dir);
    }

    /// Borrow the scratch folder's path.
    fn path(&self) -> &Path {
        return &self.0;
    }
}

/// Remove the scratch folder when the test ends.
impl Drop for Scratch {
    /// Delete the scratch folder and its synthetic files.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Compute the Ogg page CRC-32 used by the synthetic Opus files.
fn ogg_crc(data: &[u8]) -> u32 {
    let mut crc: u32 = 0;
    for byte in data {
        crc ^= u32::from(*byte) << 24;
        for _ in 0..8 {
            if (crc & 0x8000_0000) != 0 {
                crc = (crc << 1) ^ 0x04c1_1db7;
            } else {
                crc <<= 1;
            }
        }
    }
    return crc;
}

/// Build one Ogg page with a valid CRC for a synthetic Opus stream.
fn ogg_page(
    header_type: u8,
    granule: i64,
    serial: u32,
    seq: u32,
    payload: &[u8],
) -> Vec<u8> {
    let mut segments: Vec<u8> = Vec::new();
    let mut left = payload.len();
    loop {
        let piece = left.min(255);
        segments.push(piece as u8);
        left -= piece;
        if piece < 255 {
            break;
        }
    }
    let mut page: Vec<u8> = b"OggS".to_vec();
    page.push(0);
    page.push(header_type);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&serial.to_le_bytes());
    page.extend_from_slice(&seq.to_le_bytes());
    page.extend_from_slice(&[0; 4]);
    page.push(segments.len() as u8);
    page.extend_from_slice(&segments);
    page.extend_from_slice(payload);
    let crc = ogg_crc(&page);
    page[22..26].copy_from_slice(&crc.to_le_bytes());
    return page;
}

/// Build the OpusHead identification packet for a synthetic Opus stream.
fn opus_head() -> Vec<u8> {
    let mut head: Vec<u8> = b"OpusHead".to_vec();
    head.push(1);
    head.push(2);
    head.extend_from_slice(&312_u16.to_le_bytes());
    head.extend_from_slice(&48_000_u32.to_le_bytes());
    head.extend_from_slice(&0_i16.to_le_bytes());
    head.push(0);
    return head;
}

/// Build one synthetic Opus track whose content differs by `track`.
fn opus_bytes(track: u32) -> Vec<u8> {
    let serial = 2000 + track;
    let mut bytes = ogg_page(2, 0, serial, 0, &opus_head());
    bytes.extend(ogg_page(0, 0, serial, 1, b"OpusTags"));
    for page in 0..4_u32 {
        let payload: Vec<u8> = vec![(track * 11 + page) as u8; 1500 + track as usize];
        bytes.extend(ogg_page(
            0,
            960 * (i64::from(page) + 1),
            serial,
            2 + page,
            &payload,
        ));
    }
    bytes.extend(ogg_page(4, 960 * 5, serial, 6, &[track as u8, 7]));
    return bytes;
}

/// Build one album's metadata and write its synthetic Opus files under `root`.
/// What:
///     `build_album(root, folder, count, serial_base)` writes `count` Ogg Opus files into
///     `root/files/<folder>` and returns their metadata rows and local file paths.
/// Why:
///     Both the one-album lock tests and the large-library rescan fixtures need the same rows
///     without sharing one fixed folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildAlbum(root: string, folder: string, count: number, serialBase: number)
///   : { listed: PrivacyCacheListed[]; uris: string[] } { /* write files */ }
/// ```
fn build_album(
    root: &Path,
    folder: &str,
    count: usize,
    serial_base: u32,
) -> (Vec<PrivacyCacheListed>, Vec<String>) {
    // What:     Create the album folder that holds every synthetic file of this album.
    // Why:      The local opener receives each file's path and the cache gets the folder name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(join(root, 'files', folder), { recursive: true });
    // ```
    let album = root.join("files").join(folder);
    fs::create_dir_all(&album).expect("album folder created");
    // What:     Hold the metadata rows and file paths of the album in listing order.
    // Why:      The view payload and the test's own content reads need them aligned by index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed: PrivacyCacheListed[] = []; const uris: string[] = [];
    // ```
    let mut listed = Vec::with_capacity(count);
    let mut uris = Vec::with_capacity(count);
    // What:     Visit each track position of the album and write one distinct Opus file.
    // Why:      Distinct serials give distinct content IDs while every file stays a valid Opus stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let track = 0; track < count; track++) { /* write one file and push its row */ }
    // ```
    for track in 0..count {
        // What:     Name the file by its zero-padded album position.
        // Why:      The cache's name store keys on the file name inside the folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = `${String(track).padStart(2, '0')}.opus`;
        // ```
        let name = format!("{track:02}.opus");
        // What:     Build the synthetic Ogg Opus bytes for this file's serial.
        // Why:      Every file needs a valid Opus header so its content ID can be computed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = opusBytes(serialBase + track);
        // ```
        let bytes = opus_bytes(serial_base + track as u32);
        // What:     Join the file path inside the album folder.
        // Why:      The local test opener reads the file by this path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(album, name);
        // ```
        let path = album.join(&name);
        // What:     Write the synthetic file to disk.
        // Why:      The content-ID reader and the counting opener need a real local file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.writeFileSync(path, bytes);
        // ```
        fs::write(&path, &bytes).expect("synthetic track written");
        // What:     Push the metadata row that stands for this file in the cache view.
        // Why:      Size and time come from the written bytes and the track's fixed time step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // listed.push({ folder: [folder], name, size: bytes.length, mtimeNs: BASE_MTIME_NS + track * TRACK_MTIME_STEP_NS, btimeNs: null });
        // ```
        listed.push(PrivacyCacheListed {
            folder: vec![folder.to_owned()],
            name,
            size: bytes.len() as u64,
            mtime_ns: BASE_MTIME_NS + track as i128 * TRACK_MTIME_STEP_NS,
            btime_ns: None,
        });
        // What:     Push the local file path that stands in for its Android content URI.
        // Why:      The counting opener opens local paths just as production opens descriptors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // uris.push(path.toString());
        // ```
        uris.push(path.to_string_lossy().into_owned());
    }
    // What:     Return the album's rows and paths together.
    // Why:      Callers concatenate several albums into one unit view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { listed, uris };
    // ```
    return (listed, uris);
}

/// Build the test view's metadata and write its synthetic Opus files under `root`.
fn build_view(root: &Path) -> (Vec<PrivacyCacheListed>, Vec<String>) {
    // What:     Delegate to the album builder with the one-album test constants.
    // Why:      The time and Opus lock tests share one album layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return buildAlbum(root, ALBUM, TRACKS, 0);
    // ```
    return build_album(root, ALBUM, TRACKS, 0);
}

/// Open one actor over `root` with the given keystore answer.
fn open_actor(
    root: &Path,
    keystore: KeystoreAnswer,
) -> ActorState {
    let library = PrivacyCacheLibrary::open(root, android_identity(), 16 << 20, 4 << 20)
        .expect("privacy cache library opens");
    return ActorState::new(
        Some(library),
        keystore,
        true,
        KeystoreSource::constant(keystore),
        KeystoreRetryClock::manual(),
        crate::service_keystore::noop_answer_sink(),
    );
}

/// Build the view payload with a fresh counting opener.
fn payload_of(
    listed: &[PrivacyCacheListed],
    uris: &[String],
    opener: &Arc<CountingOpener>,
) -> ViewPayload {
    return ViewPayload {
        unit: UNIT.to_owned(),
        listed: listed.to_vec(),
        uris: uris.to_vec(),
        pages: vec!["folder:Album".to_owned(); listed.len()],
        opener: Some(Arc::clone(opener) as SharedFileOpener),
        walk_follows: false,
    };
}

/// Put one measurement for every row of `view` with content IDs read outside the actor opener.
/// What:
///     `measure_view(actor, view, uris)` computes each synthetic file's content ID with the test's own
///     reader and queues a measured decision through `ActorState::put`.
/// Why:
///     The fixture needs cached records with content IDs without counting descriptor opens through the view opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureView(actor: ActorState, view: Listed[], uris: string[]): void { /* put each decision */ }
/// ```
fn measure_view(
    actor: &mut ActorState,
    view: &[PrivacyCacheListed],
    uris: &[String],
) {
    // What:     Visit every row and its paired local file path.
    // Why:      Each cached decision is stored against that row's content ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, listed] of view.entries()) { /* compute cid and put */ }
    // ```
    for (index, listed) in view.iter().enumerate() {
        // What:     Open the synthetic file with the shared positional reader.
        // Why:      Content IDs are computed from the file bytes, never through the actor's opener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = FileReadAt.open(uris[index]);
        // ```
        let reader = FileReadAt::open(Path::new(&uris[index])).expect("synthetic opener file");
        // What:     Compute the file's Opus content ID.
        // Why:      `ActorState::put` and the lock builder both key on that content ID.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = contentId(reader, ContentFormat.Opus).cid;
        // ```
        let (content, _) =
            content_id(&reader, ContentFormat::Opus).expect("synthetic opus content id");
        // What:     Queue the measured decision for this row.
        // Why:      Later rescan lookups find this record by size, time and name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // actor.put({ unit: UNIT, listed, contentId: content, decision: TEST_DECISION });
        // ```
        actor.put(Write {
            unit: UNIT.to_owned(),
            listed: listed.clone(),
            content_id: content,
            decision: TEST_DECISION,
            applied: None,
        });
    }
}

/// Build and close a cache store holding several thousand measured Opus files.
/// What:
///     `prepare_large_store(scratch, folders, per_folder)` writes `folders * per_folder` synthetic tracks,
///     stores a measurement for every one,
/// and returns the closed store path,
/// rows and paths.
/// Why:
///     The rescan tests need a library large enough that opening every Opus file is the fault under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareLargeStore(scratch, folders, perFolder): [string, Listed[], string[]] { /* build, measure, relock */ }
/// ```
fn prepare_large_store(
    scratch: &Scratch,
    folders: usize,
    per_folder: usize,
) -> (PathBuf, Vec<PrivacyCacheListed>, Vec<String>) {
    // What:     Choose the cache root inside this test's scratch folder.
    // Why:      Each test gets its own disposable store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cacheRoot = join(scratch.path(), 'peak-cache');
    // ```
    let cache_root = scratch.path().join("peak-cache");
    // What:     Hold every album's rows and paths as one unit view.
    // Why:      Android registers one view per storage unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view: Listed[] = []; const uris: string[] = [];
    // ```
    let mut view: Vec<PrivacyCacheListed> = Vec::with_capacity(folders * per_folder);
    let mut uris: Vec<String> = Vec::with_capacity(folders * per_folder);
    // What:     Visit every album folder index.
    // Why:      Each album gets distinct folder names, file names and serials.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let folder = 0; folder < folders; folder++) { /* append one album */ }
    // ```
    for folder in 0..folders {
        // What:     Name this album folder.
        // Why:      Folder grouping and lock placement separate albums by this name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = `Album ${folder}`;
        // ```
        let name = format!("Album {folder}");
        // What:     Build this album's rows and files with a unique serial base.
        // Why:      Distinct serials keep every track's content ID unique across albums.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const album = buildAlbum(scratch.path(), name, perFolder, folder * perFolder);
        // ```
        let (mut album_listed, mut album_uris) = build_album(
            scratch.path(),
            &name,
            per_folder,
            (folder * per_folder) as u32,
        );
        view.append(&mut album_listed);
        uris.append(&mut album_uris);
    }
    // What:     Create an opener that counts no opens during fixture preparation.
    // Why:      The view still needs an opener instance to register its locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opener = new CountingOpener();
    // ```
    let opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open the actor over the fresh cache root with no keystore secret.
    // Why:      The first unlock starts a new generation whose records the test measures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the whole view on that fresh actor.
    // Why:      Lock building and record writes need a registered unit view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.registerView(payloadOf(view, uris, opener)));
    // ```
    assert!(actor.register_view(payload_of(&view, &uris, &opener)));
    // What:     Store one measured decision per file.
    // Why:      The closed store then holds a full cached library of several thousand Opus tracks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // measureView(actor, view, uris);
    // ```
    measure_view(&mut actor, &view, &uris);
    // What:     Save the queued records to the store.
    // Why:      The reopen tests read the records from disk in a fresh actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.flush();
    // ```
    actor.flush();
    // What:     Build the unit's time and Opus locks from the measured contents.
    // Why:      A reopen with unchanged times opens from the time lock and reads no music file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.finishView(UNIT);
    // ```
    let written = actor.finish_view(UNIT);
    // What:     Check that the locks were written and preparation opened no music file through the opener.
    // Why:      A broken fixture would hide the rescan's own open count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(written > 0); assert(opener.opens === 0);
    // ```
    assert!(written > 0, "the measured library wrote its locks");
    assert_eq!(opener.opens.load(Ordering::SeqCst), 0);
    // What:     Drop the actor so the reopened actor loads the store from disk.
    // Why:      The rescan test must exercise the normal launch path, not in-memory state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(actor);
    // ```
    drop(actor);
    // What:     Return the closed store path, its rows and its local paths.
    // Why:      Each rescan test registers its own view against this store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [cacheRoot, view, uris];
    // ```
    return (cache_root, view, uris);
}

/// Close a store after a full view's lookups,
/// leaving its measurements and locks on disk.
fn prepare_closed_store(scratch: &Scratch) -> (PathBuf, Vec<PrivacyCacheListed>, Vec<String>) {
    let cache_root = scratch.path().join("peak-cache");
    let (view, uris) = build_view(scratch.path());
    let first_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    assert!(actor.register_view(payload_of(&view, &uris, &first_opener)));
    assert_eq!(actor.opened, Some(Opened::New));
    for (index, listed) in view.iter().enumerate() {
        let reader = FileReadAt::open(Path::new(&uris[index])).expect("synthetic opener file");
        let (content, _) =
            content_id(&reader, ContentFormat::Opus).expect("synthetic opus content id");
        actor.put(Write {
            unit: UNIT.to_owned(),
            listed: listed.clone(),
            content_id: content,
            decision: TEST_DECISION,
            applied: None,
        });
    }
    actor.flush();
    let written = actor.finish_view(UNIT);
    assert_eq!(
        written,
        2 * (L_ROOT + L_SUB) as u64,
        "the root and album time and Opus locks were written"
    );
    assert_eq!(first_opener.opens.load(Ordering::SeqCst), 0);
    drop(actor);
    return (cache_root, view, uris);
}

/// A store closed with no keystore answer reopens from a time lock without reading track files.
#[test]
fn a_closed_android_store_reopens_from_a_time_lock() {
    let scratch = Scratch::new("time-lock");
    let (cache_root, view, uris) = prepare_closed_store(&scratch);
    let time_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    let mut time_actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    assert!(time_actor.register_view(payload_of(&view, &uris, &time_opener)));
    assert_eq!(time_actor.opened, Some(Opened::TimeLock));
    assert_eq!(
        time_opener.opens.load(Ordering::SeqCst),
        0,
        "a time lock opens without reading track files"
    );
}

/// When the files' times changed,
/// an Opus lock reopens the closed store after reading their content IDs.
#[test]
fn a_closed_android_store_reopens_from_an_opus_lock() {
    let scratch = Scratch::new("opus-lock");
    let (cache_root, view, uris) = prepare_closed_store(&scratch);
    let changed_view: Vec<PrivacyCacheListed> = view
        .iter()
        .map(|listed| {
            return PrivacyCacheListed {
                mtime_ns: listed.mtime_ns + CHANGED_MTIME_SHIFT_NS,
                ..listed.clone()
            };
        })
        .collect();
    let opus_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    let mut opus_actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    assert!(opus_actor.register_view(payload_of(&changed_view, &uris, &opus_opener)));
    assert_eq!(opus_actor.opened, Some(Opened::OpusLock));
    assert_eq!(
        opus_opener.opens.load(Ordering::SeqCst),
        TRACKS,
        "the Opus lock read the album's tracks through the descriptor opener"
    );
    let cached = opus_actor.get(UNIT, &changed_view[0]);
    assert!(
        cached.is_some(),
        "a file found by size and names still returns its measured decision"
    );
}

/// A normal rescan of several thousand cached Opus files opens no music file at all.
#[test]
fn a_rescan_of_a_large_library_opens_no_music_files() {
    // What:     Build a disposable folder for this test's large store.
    // Why:      The fixture writes thousands of synthetic files outside the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new Scratch('large-rescan');
    // ```
    let scratch = Scratch::new("large-rescan");
    // What:     Write, measure and close the large Opus library.
    // Why:      The rescan measures the normal launch path over a cached library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [cacheRoot, view, uris] = prepareLargeStore(scratch, LARGE_FOLDERS, LARGE_TRACKS_PER_FOLDER);
    // ```
    let (cache_root, view, uris) =
        prepare_large_store(&scratch, LARGE_FOLDERS, LARGE_TRACKS_PER_FOLDER);
    // What:     Create an opener that counts every music-file open through the view.
    // Why:      The test's claim is the count of opened files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opener = new CountingOpener();
    // ```
    let opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open a fresh actor over the closed store with no keystore secret.
    // Why:      This is the launch path that previously walked every Opus file in `finish_view`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the unchanged view and check the time lock opened the store.
    // Why:      An unchanged library opens from its time lock without reading audio files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.registerView(payloadOf(view, uris, opener))); assert(actor.opened === Opened.TimeLock);
    // ```
    assert!(actor.register_view(payload_of(&view, &uris, &opener)));
    assert_eq!(actor.opened, Some(Opened::TimeLock));
    // What:     Finish the view's lookups as Android does after a scan.
    // Why:      The relock must take content IDs from cache records and rewrite nothing unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = actor.finishView(UNIT); assert(written === 0);
    // ```
    let written = actor.finish_view(UNIT);
    assert_eq!(written, 0, "an unchanged rescan rewrites no locks");
    // What:     Look up one track's saved decision as a start does.
    // Why:      A start's gain lookup must read the cache and no music file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.get(UNIT, view[0]) !== null);
    // ```
    let cached = actor.get(UNIT, &view[0]);
    assert!(cached.is_some(), "a start reads the cached decision");
    // What:     Check that no music file was opened through the view opener.
    // Why:      Opening any file during a normal rescan or start is the fault under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opener.opens === 0);
    // ```
    assert_eq!(
        opener.opens.load(Ordering::SeqCst),
        0,
        "a rescan and a start of a cached library open no music file"
    );
}

/// A rescan with three new files opens at most those three files.
#[test]
fn a_rescan_with_three_new_files_opens_at_most_those_three() {
    // What:     Build a disposable folder for this test's large store.
    // Why:      The fixture writes thousands of synthetic files outside the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new Scratch('three-new-files');
    // ```
    let scratch = Scratch::new("three-new-files");
    // What:     Write, measure and close the large Opus library.
    // Why:      The rescan adds three new files to this cached library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [cacheRoot, view, uris] = prepareLargeStore(scratch, LARGE_FOLDERS, LARGE_TRACKS_PER_FOLDER);
    // ```
    let (cache_root, view, uris) =
        prepare_large_store(&scratch, LARGE_FOLDERS, LARGE_TRACKS_PER_FOLDER);
    // What:     Write the three new Opus files in a new album folder.
    // Why:      The rescan's listing holds these three files with no cache record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [newListed, newUris] = buildAlbum(scratch.path(), 'New Album', NEW_TRACKS, LARGE_FOLDERS * LARGE_TRACKS_PER_FOLDER);
    // ```
    let (new_listed, new_uris) = build_album(
        scratch.path(),
        "New Album",
        NEW_TRACKS,
        (LARGE_FOLDERS * LARGE_TRACKS_PER_FOLDER) as u32,
    );
    // What:     Join the cached rows and the three new rows into the rescanned view.
    // Why:      Android registers the whole rescan as one unit view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // view.push(...newListed); uris.push(...newUris);
    // ```
    let mut rescan_view = view.clone();
    rescan_view.extend(new_listed);
    let mut rescan_uris = uris.clone();
    rescan_uris.extend(new_uris);
    // What:     Create an opener that counts every music-file open through the view.
    // Why:      Only the new and changed files may ever be opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opener = new CountingOpener();
    // ```
    let opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open a fresh actor over the closed store with no keystore secret.
    // Why:      The rescan must not read the cached files one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the rescanned view.
    // Why:      Registration tries the locks and stores the new rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.registerView(payloadOf(rescanView, rescanUris, opener)));
    // ```
    assert!(actor.register_view(payload_of(&rescan_view, &rescan_uris, &opener)));
    // What:     Finish the rescanned view's lookups and check new locks were appended.
    // Why:      The three new files make the unit changed, so its locks must be renewed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = actor.finishView(UNIT); assert(written > 0);
    // ```
    let written = actor.finish_view(UNIT);
    assert!(written > 0, "the changed unit appends fresh locks");
    // What:     Check that at most the three new files were opened through the view opener.
    // Why:      The thousands of cached files must not be opened to renew their locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opener.opens <= NEW_TRACKS);
    // ```
    assert!(
        opener.opens.load(Ordering::SeqCst) <= NEW_TRACKS,
        "a rescan with three new files opens at most those three"
    );
    // What:     Store the measurements the sweep made for the three new files.
    // Why:      Their content IDs arrive with their measurement instead of a lock walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // measureView(actor, newListed, newUris); actor.flush(); actor.finishView(UNIT);
    // ```
    measure_view(
        &mut actor,
        &rescan_view[view.len()..],
        &rescan_uris[uris.len()..],
    );
    actor.flush();
    let _ = actor.finish_view(UNIT);
    // What:     Check that measuring the new files opened no music file through the view opener either.
    // Why:      The measured content IDs come from the sweep, not from the locks' actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opener.opens <= NEW_TRACKS);
    // ```
    assert!(
        opener.opens.load(Ordering::SeqCst) <= NEW_TRACKS,
        "measured new files open at most those three through the view opener"
    );
}

/// An Opus lock fallback that cannot open gives up after a small sample of files.
#[test]
fn an_opus_lock_fallback_gives_up_after_a_small_sample() {
    // What:     Build a disposable folder for this test's cache and album.
    // Why:      The fixture writes synthetic Opus files outside the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new Scratch('opus-give-up');
    // ```
    let scratch = Scratch::new("opus-give-up");
    // What:     Choose the cache root inside this test's scratch folder.
    // Why:      The reopened actor loads the closed store from this root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cacheRoot = join(scratch.path(), 'peak-cache');
    // ```
    let cache_root = scratch.path().join("peak-cache");
    // What:     Write the album of several dozen Opus files.
    // Why:      The album is larger than the capped fallback sample so the cap is visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [view, uris] = buildAlbum(scratch.path(), ALBUM, GIVE_UP_ALBUM_TRACKS, 0);
    // ```
    let (view, uris) = build_album(scratch.path(), ALBUM, GIVE_UP_ALBUM_TRACKS, 0);
    // What:     Create an opener that counts opens while the store is prepared.
    // Why:      Preparation stores measurements without the view opener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstOpener = new CountingOpener();
    // ```
    let first_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open an actor over the fresh cache root with no keystore secret.
    // Why:      The first unlock creates the generation whose locks the test uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let actor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the album view and check a new generation opened.
    // Why:      A fresh store has no locks to recover its secret from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.registerView(payloadOf(view, uris, firstOpener))); assert(actor.opened === Opened.New);
    // ```
    assert!(actor.register_view(payload_of(&view, &uris, &first_opener)));
    assert_eq!(actor.opened, Some(Opened::New));
    // What:     Store one measured decision per track, save, and build its locks.
    // Why:      The reopened actor must fail to match these stored Opus lock records later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // measureView(actor, view, uris); actor.flush(); actor.finishView(UNIT);
    // ```
    measure_view(&mut actor, &view, &uris);
    actor.flush();
    let written = actor.finish_view(UNIT);
    assert!(written > 0, "the measured album wrote its locks");
    drop(actor);
    // What:     Overwrite the album's files with new Opus content of the same sizes.
    // Why:      Every lock member digest changes while the time lock still misses after the shift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // buildAlbum(scratch.path(), ALBUM, GIVE_UP_ALBUM_TRACKS, GIVE_UP_ALBUM_TRACKS);
    // ```
    let replaced = build_album(
        scratch.path(),
        ALBUM,
        GIVE_UP_ALBUM_TRACKS,
        GIVE_UP_ALBUM_TRACKS as u32,
    );
    assert_eq!(replaced.0.len(), GIVE_UP_ALBUM_TRACKS);
    // What:     Shift every track's time in the listing so the time lock misses.
    // Why:      Only the Opus fallback runs, and it must give up inside the capped sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changedView = view.map(listed => ({ ...listed, mtimeNs: listed.mtimeNs + CHANGED_MTIME_SHIFT_NS }));
    // ```
    let changed_view: Vec<PrivacyCacheListed> = view
        .iter()
        .map(|listed| {
            return PrivacyCacheListed {
                mtime_ns: listed.mtime_ns + CHANGED_MTIME_SHIFT_NS,
                ..listed.clone()
            };
        })
        .collect();
    // What:     Create an opener that counts the Opus fallback's file opens.
    // Why:      The count must stay within the cap's candidates instead of the whole album.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opener = new CountingOpener();
    // ```
    let opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open a fresh actor over the closed store with no keystore secret.
    // Why:      Its unlock fallback tries the Opus locks and must give up bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let giveUpActor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut give_up_actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the time-shifted view, which cannot open from any stored lock.
    // Why:      The count of files opened before giving up is the claim under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // giveUpActor.registerView(payloadOf(changedView, uris, opener));
    // ```
    let _ = give_up_actor.register_view(payload_of(&changed_view, &uris, &opener));
    // What:     Check the opens stayed within the capped candidates of the tried locks.
    // Why:      A fallback that walked every lock index would open the whole album.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opener.opens > 0 && opener.opens <= OPUS_TRY_LOCKS * LOCK_CANDIDATES);
    // ```
    let bound = OPUS_TRY_LOCKS * LOCK_CANDIDATES;
    let opened = opener.opens.load(Ordering::SeqCst);
    assert!(
        opened > 0,
        "the fallback read candidate files before giving up"
    );
    assert!(
        opened <= bound,
        "a giving-up Opus lock fallback opens at most the capped sample of files"
    );
}

/// A rescan renews the locks with content IDs taken from cache records,
/// opening no music file.
#[test]
fn a_rescan_takes_cached_contents_from_records_for_the_locks() {
    // What:     Build a disposable folder for this test's cache and album.
    // Why:      The fixture writes synthetic Opus files outside the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new Scratch('records-for-locks');
    // ```
    let scratch = Scratch::new("records-for-locks");
    // What:     Choose the cache root inside this test's scratch folder.
    // Why:      The reopened actor must load the closed store from this root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cacheRoot = join(scratch.path(), 'peak-cache');
    // ```
    let cache_root = scratch.path().join("peak-cache");
    // What:     Write thirty Opus files into one album.
    // Why:      Thirty members keep Opus lock membership when the rescan adds one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [view, uris] = buildAlbum(scratch.path(), ALBUM, CANDIDATE_ALBUM_TRACKS, 0);
    // ```
    let (view, uris) = build_album(scratch.path(), ALBUM, CANDIDATE_ALBUM_TRACKS, 0);
    // What:     Create an opener that counts opens while the store is prepared.
    // Why:      Preparation must store measurements without the view opener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstOpener = new CountingOpener();
    // ```
    let first_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open an actor over the fresh cache root with no keystore secret.
    // Why:      The first unlock creates the generation whose records and locks the test uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let actor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the album view and check a new generation opened.
    // Why:      A fresh store has no locks to recover its secret from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.registerView(payloadOf(view, uris, firstOpener))); assert(actor.opened === Opened.New);
    // ```
    assert!(actor.register_view(payload_of(&view, &uris, &first_opener)));
    assert_eq!(actor.opened, Some(Opened::New));
    // What:     Store one measured decision per album track and save the records.
    // Why:      The reopened actor must find each content ID in the stored Stat records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // measureView(actor, view, uris); actor.flush(); actor.finishView(UNIT);
    // ```
    measure_view(&mut actor, &view, &uris);
    actor.flush();
    let written = actor.finish_view(UNIT);
    assert!(written > 0, "the measured album wrote its locks");
    drop(actor);
    // What:     Write one new Opus file in a new album folder.
    // Why:      Its presence changes the unit's file count so the rescan renews locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [newListed, newUris] = buildAlbum(scratch.path(), 'New Album', 1, CANDIDATE_ALBUM_TRACKS);
    // ```
    let (new_listed, new_uris) = build_album(
        scratch.path(),
        "New Album",
        1,
        CANDIDATE_ALBUM_TRACKS as u32,
    );
    // What:     Join the cached rows and the one new row into the rescanned view.
    // Why:      The rescan renews root locks with the cached members' contents known.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rescanView = [...view, ...newListed]; const rescanUris = [...uris, ...newUris];
    // ```
    let mut rescan_view = view.clone();
    rescan_view.extend(new_listed);
    let mut rescan_uris = uris.clone();
    rescan_uris.extend(new_uris);
    // What:     Create an opener that counts every music-file open through the view.
    // Why:      The renewed locks must take contents from records and open no file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opener = new CountingOpener();
    // ```
    let opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open a fresh actor over the closed store with no keystore secret.
    // Why:      The cached content IDs must come from the records on disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rescanActor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut rescan_actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the rescanned view.
    // Why:      The unchanged album's time lock opens the store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(rescanActor.registerView(payloadOf(rescanView, rescanUris, opener)));
    // ```
    assert!(rescan_actor.register_view(payload_of(&rescan_view, &rescan_uris, &opener)));
    assert_eq!(rescan_actor.opened, Some(Opened::TimeLock));
    // What:     Finish the rescanned view's lookups.
    // Why:      The relock fills unknown contents from cache records and appends root locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const renewed = rescanActor.finishView(UNIT);
    // ```
    let renewed = rescan_actor.finish_view(UNIT);
    // What:     Check that the renewed root locks include both time and Opus locks.
    // Why:      Losing the Opus locks would drop recovery for copied files with new times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(renewed === 2 * L_ROOT);
    // ```
    assert_eq!(
        renewed,
        2 * L_ROOT as u64,
        "the renewed root written locks keep their Opus members from cache records"
    );
    // What:     Read the registered view's content IDs and check the cached rows have theirs.
    // Why:      A missing content ID would drop that file from the Opus locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const storedView = rescanActor.views.get(UNIT); assert(view.contents.every(c => c !== null));
    // ```
    let stored_view = rescan_actor
        .views
        .get(UNIT)
        .expect("the rescanned view is registered");
    for content in stored_view.contents.iter().take(view.len()) {
        assert!(
            content.is_some(),
            "a cached row takes its content ID from the cache records"
        );
    }
    assert!(
        stored_view.contents[view.len()].is_none(),
        "a new row stays without a content ID until its measurement arrives"
    );
    // What:     Check that renewing the locks opened no cached music file.
    // Why:      Only a new or changed file may ever be opened for a listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opener.opens <= 1);
    // ```
    assert!(
        opener.opens.load(Ordering::SeqCst) <= 1,
        "renewing the locks opens at most the one new file"
    );
}

/// An Opus lock reads only its own candidates,
/// never the whole album folder.
#[test]
fn an_opus_lock_reads_only_the_lock_candidates_not_the_whole_folder() {
    // What:     Build a disposable folder for this test's cache and album.
    // Why:      The fixture writes synthetic Opus files outside the worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = new Scratch('bounded-opus');
    // ```
    let scratch = Scratch::new("bounded-opus");
    // What:     Choose the cache root inside this test's scratch folder.
    // Why:      The reopened actor must load the closed store from this root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cacheRoot = join(scratch.path(), 'peak-cache');
    // ```
    let cache_root = scratch.path().join("peak-cache");
    // What:     Write thirty Opus files into one album.
    // Why:      Thirty members make the difference between candidates and the whole folder visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [view, uris] = buildAlbum(scratch.path(), ALBUM, CANDIDATE_ALBUM_TRACKS, 0);
    // ```
    let (view, uris) = build_album(scratch.path(), ALBUM, CANDIDATE_ALBUM_TRACKS, 0);
    // What:     Create an opener that counts opens while the store is prepared.
    // Why:      The fixture itself must not open files through the view opener.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstOpener = new CountingOpener();
    // ```
    let first_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open an actor over the fresh cache root with no keystore secret.
    // Why:      The first unlock creates the generation whose locks the test counts against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let actor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the album view and check a new generation opened.
    // Why:      A fresh store has no locks to recover its secret from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(actor.registerView(payloadOf(view, uris, firstOpener))); assert(actor.opened === Opened.New);
    // ```
    assert!(actor.register_view(payload_of(&view, &uris, &first_opener)));
    assert_eq!(actor.opened, Some(Opened::New));
    // What:     Store a measured decision for every album track.
    // Why:      The lock builder needs a known content ID for every member.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // measureView(actor, view, uris); actor.flush();
    // ```
    measure_view(&mut actor, &view, &uris);
    actor.flush();
    // What:     Build the album's time and Opus locks.
    // Why:      Changing the times then forces the Opus lock to open the store.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // actor.finishView(UNIT);
    // ```
    let written = actor.finish_view(UNIT);
    // What:     Check the locks were written without opening any file through the view opener.
    // Why:      A fixture that opened files would distort the measured count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(written > 0); assert(firstOpener.opens === 0);
    // ```
    assert!(written > 0, "the album wrote its locks");
    assert_eq!(first_opener.opens.load(Ordering::SeqCst), 0);
    // What:     Drop the actor so the next actor reopens the store from disk.
    // Why:      Lock recovery must run from the stored records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(actor);
    // ```
    drop(actor);
    // What:     Shift every track's modification time so the time lock misses.
    // Why:      Only the Opus lock can then open the store, and its reads are what the test counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changedView = view.map(listed => ({ ...listed, mtimeNs: listed.mtimeNs + CHANGED_MTIME_SHIFT_NS }));
    // ```
    let changed_view: Vec<PrivacyCacheListed> = view
        .iter()
        .map(|listed| {
            return PrivacyCacheListed {
                mtime_ns: listed.mtime_ns + CHANGED_MTIME_SHIFT_NS,
                ..listed.clone()
            };
        })
        .collect();
    // What:     Create an opener that counts the Opus lock's file opens.
    // Why:      The count must stay at one lock's candidates, not the album's thirty files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opusOpener = new CountingOpener();
    // ```
    let opus_opener = Arc::new(CountingOpener {
        opens: AtomicUsize::new(0),
    });
    // What:     Open a fresh actor over the closed store with no keystore secret.
    // Why:      The shifted times make it try the Opus locks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let opusActor = openActor(cacheRoot, KeystoreAnswer.Lost);
    // ```
    let mut opus_actor = open_actor(&cache_root, KeystoreAnswer::Lost);
    // What:     Register the time-shifted view and check the Opus lock opened the store.
    // Why:      The test needs the Opus fallback path to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opusActor.registerView(payloadOf(changedView, uris, opusOpener)));
    // assert(opusActor.opened === Opened.OpusLock);
    // ```
    assert!(opus_actor.register_view(payload_of(&changed_view, &uris, &opus_opener)));
    assert_eq!(opus_actor.opened, Some(Opened::OpusLock));
    // What:     Check that one Opus lock opened after reading only its candidate files.
    // Why:      Reading all thirty album files would violate the owner's rule for a lock fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(opusOpener.opens === LOCK_CANDIDATES);
    // ```
    assert_eq!(
        opus_opener.opens.load(Ordering::SeqCst),
        LOCK_CANDIDATES,
        "one Opus lock reads only its candidate files, not the whole album"
    );
}
