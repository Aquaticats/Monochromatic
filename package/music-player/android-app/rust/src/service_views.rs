//! Android view metadata and descriptor-backed Opus content reads for locks.
//!
//! A view is one unit of the Android library:
//! one storage volume for the media library,
//! or the picked folder for the folder picker.
//! The service keeps each view's file metadata in memory so a time lock or an Opus lock can open the library secret,
//! and so changed files append fresh locks after a view's lookups.

/// Import the owned file type used to wrap an Android descriptor handed over by Kotlin.
use std::fs::File;
/// Import the standard I/O result type for the positional-read adapter.
use std::io;
/// Import positional reads for the owned descriptor without moving its cursor.
use std::os::unix::fs::FileExt;
/// Import shared ownership for the opener and view metadata called from the actor thread.
use std::sync::Arc;

/// Import the shared cache's content-ID,
/// format,
/// positional-read,
/// and listed types.
use truepeak_core::{
    ContentFormat,
    PrivacyCacheListed,
    PrivacyCacheTrack,
    ReadAt,
    content_id,
};

/// A source that opens one file through a descriptor supplied by the Android side.
///
/// On Android the implementation calls Kotlin,
/// which opens a `ParcelFileDescriptor` and detaches its raw descriptor.
/// Tests use a local file opener.
pub(crate) trait FileOpener: Send + Sync {
    /// Open `uri` read-only and return an owned file,
    /// or `None` when it cannot be opened.
    fn open(
        &self,
        uri: &str,
    ) -> Option<File>;
}

/// Shared ownership of a file opener stored with a registered view.
pub(crate) type SharedFileOpener = Arc<dyn FileOpener>;

/// One registered view's metadata and content-ID state handed to the service actor.
pub(crate) struct ViewPayload {
    /// Stable unit identity used by Kotlin:
    /// a volume name or a picked folder's tree URI.
    pub(crate) unit: String,
    /// Metadata rows of every file in the unit.
    pub(crate) listed: Vec<PrivacyCacheListed>,
    /// Content URIs paired with `listed`,
    /// used to ask Kotlin for a descriptor.
    pub(crate) uris: Vec<String>,
    /// Opener for reading Opus content IDs through descriptors supplied by Kotlin.
    pub(crate) opener: Option<SharedFileOpener>,
}

/// Actor-side state of one registered unit view.
pub(crate) struct UnitView {
    /// Metadata rows of every file in the unit,
    /// kept behind a shared pointer so the unlock closure can own a copy.
    pub(crate) listed: Arc<[PrivacyCacheListed]>,
    /// Content URIs paired with `listed`.
    pub(crate) uris: Arc<[String]>,
    /// Whether a lookup did not find a file's size-and-time record yet.
    pub(crate) fresh: Vec<bool>,
    /// Content IDs learned from lookups,
    /// writes,
    /// or descriptor reads.
    pub(crate) contents: Vec<Option<u128>>,
    /// Opener for reading Opus content IDs through Kotlin.
    pub(crate) opener: Option<SharedFileOpener>,
}

/// State of every file in one registered Android unit view.
impl UnitView {
    /// Build a view whose files have not been looked up yet.
    pub(crate) fn new(payload: ViewPayload) -> UnitView {
        let count = payload.listed.len();
        return UnitView {
            listed: Arc::from(payload.listed),
            uris: Arc::from(payload.uris),
            fresh: vec![false; count],
            contents: vec![None; count],
            opener: payload.opener,
        };
    }

    /// Find the position of `listed` by the metadata that names a track in this view.
    pub(crate) fn index_of(
        &self,
        listed: &PrivacyCacheListed,
    ) -> Option<usize> {
        for (index, item) in self.listed.iter().enumerate() {
            if item.folder == listed.folder
                && item.name == listed.name
                && item.size == listed.size
                && item.mtime_ns == listed.mtime_ns
                && item.btime_ns == listed.btime_ns
            {
                return Some(index);
            }
        }
        return None;
    }

    /// Record what a lookup found for one file,
    /// marking a miss fresh when no content ID is known.
    pub(crate) fn note_lookup(
        &mut self,
        listed: &PrivacyCacheListed,
        found: Option<PrivacyCacheTrack>,
    ) {
        let Some(index) = self.index_of(listed) else {
            return;
        };
        match found {
            Some(track) => {
                if self.contents[index].is_none() {
                    self.contents[index] = Some(track.content);
                }
            }
            None => {
                if self.contents[index].is_none() {
                    self.fresh[index] = true;
                }
            }
        }
    }

    /// Record a content ID learned while writing or resolving one file.
    pub(crate) fn note_content(
        &mut self,
        listed: &PrivacyCacheListed,
        content: u128,
    ) {
        let Some(index) = self.index_of(listed) else {
            return;
        };
        self.contents[index] = Some(content);
    }

    /// Fill missing Opus content IDs from descriptors supplied by Kotlin before locks are built.
    pub(crate) fn fill_opus_contents(&mut self) {
        for index in 0..self.listed.len() {
            if self.contents[index].is_some()
                || ContentFormat::from_name(&self.listed[index].name) != ContentFormat::Opus
            {
                continue;
            }
            let Some(opener) = self.opener.as_ref() else {
                continue;
            };
            let Some(uri) = self.uris.get(index) else {
                continue;
            };
            if let Some(content) = read_opus_content(opener.as_ref(), uri, self.listed[index].size) {
                self.contents[index] = Some(content);
            }
        }
    }
}

/// Positional-read adapter around an owned descriptor's `File`.
struct OwnedKeyReadAt {
    /// Owned file read at offsets without sharing a seek cursor.
    file: File,
    /// Byte size reported to the content-ID parser.
    size: u64,
}

/// A file opened by an opener,
/// read at offsets by the content-ID parser.
impl OwnedKeyReadAt {
    /// Wrap `file` and use `hint_size` when the descriptor reports zero bytes.
    fn from_file(
        file: File,
        hint_size: u64,
    ) -> OwnedKeyReadAt {
        let size = match file.metadata() {
            Ok(metadata) => metadata.len(),
            Err(_) => hint_size,
        };
        let effective = if size == 0 && hint_size > 0 {
            hint_size
        } else {
            size
        };
        return OwnedKeyReadAt {
            file,
            size: effective,
        };
    }
}

/// Expose the owned descriptor through the shared cache's positional-read interface.
impl ReadAt for OwnedKeyReadAt {
    /// Report the effective byte length of the file.
    fn size(&self) -> u64 {
        return self.size;
    }

    /// Read exactly `buf` at `offset` without moving a shared cursor.
    fn read_at(
        &self,
        offset: u64,
        buf: &mut [u8],
    ) -> io::Result<()> {
        return self.file.read_exact_at(buf, offset);
    }
}

/// Read one Opus file's content ID through a descriptor obtained from `opener`.
pub(crate) fn read_opus_content(
    opener: &dyn FileOpener,
    uri: &str,
    size: u64,
) -> Option<u128> {
    let file = opener.open(uri)?;
    let reader = OwnedKeyReadAt::from_file(file, size);
    let (content, _) = content_id(&reader, ContentFormat::Opus).ok()?;
    return Some(content);
}
