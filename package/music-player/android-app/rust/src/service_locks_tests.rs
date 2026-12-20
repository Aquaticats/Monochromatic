//! Host tests of the Android service's time and Opus lock recovery.
//!
//! The tests drive the actor directly with local files standing in for Android content URIs.
//! The production JNI opener opens the same descriptors through Kotlin's `ParcelFileDescriptor`.

/// Import the actor state and its view payload types from the parent module.
use super::*;
/// Import the owned file type used by the test's local opener.
use std::fs::File;
/// Import the filesystem helpers that write synthetic Opus files into the scratch folder.
use std::fs;
/// Import path types for the scratch folder and synthetic files.
use std::path::{
    Path,
    PathBuf,
};
/// Import atomic counting for how many files the Opus unlock read.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import shared ownership for the test opener.
use std::sync::Arc;

/// Import the shared cache's content-ID,
/// file reader,
/// and lock constants.
use truepeak_core::{
    ContentFormat,
    FileReadAt,
    PrivacyCacheListed,
    PrivacyCacheLibrary,
    cache_locks::{
        L_ROOT,
        L_SUB,
    },
    cache_flow::Opened,
    content_id,
};
/// Import the actor construction identity and view opener trait.
use crate::service_run::android_identity;
use crate::service_views::{
    FileOpener,
    SharedFileOpener,
    ViewPayload,
};

/// Number of synthetic tracks in the one-album test view.
const TRACKS: usize = 10;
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
        bytes.extend(ogg_page(0, 960 * (i64::from(page) + 1), serial, 2 + page, &payload));
    }
    bytes.extend(ogg_page(4, 960 * 5, serial, 6, &[track as u8, 7]));
    return bytes;
}

/// Build the test view's metadata and write its synthetic Opus files under `root`.
fn build_view(root: &Path) -> (Vec<PrivacyCacheListed>, Vec<String>) {
    let album = root.join("files").join(ALBUM);
    fs::create_dir_all(&album).expect("album folder created");
    let mut listed = Vec::with_capacity(TRACKS);
    let mut uris = Vec::with_capacity(TRACKS);
    for track in 0..TRACKS {
        let name = format!("{track:02}.opus");
        let bytes = opus_bytes(track as u32);
        let path = album.join(&name);
        fs::write(&path, &bytes).expect("synthetic track written");
        listed.push(PrivacyCacheListed {
            folder: vec![ALBUM.to_owned()],
            name,
            size: bytes.len() as u64,
            mtime_ns: BASE_MTIME_NS + track as i128 * TRACK_MTIME_STEP_NS,
            btime_ns: None,
        });
        uris.push(path.to_string_lossy().into_owned());
    }
    return (listed, uris);
}

/// Open one actor over `root` with the given keystore answer.
fn open_actor(
    root: &Path,
    keystore: KeystoreAnswer,
) -> ActorState {
    let library = PrivacyCacheLibrary::open(root, android_identity(), 16 << 20, 4 << 20)
        .expect("privacy cache library opens");
    return ActorState {
        library: Some(library),
        unlocked: false,
        opened: None,
        views: HashMap::new(),
        keystore,
        pending_reseal: None,
        dirty: HashMap::new(),
        first_dirty: None,
        last_dirty: None,
        pending_read_ahead: None,
        track_lookups: 0,
    };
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
        opener: Some(Arc::clone(opener) as SharedFileOpener),
    };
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
