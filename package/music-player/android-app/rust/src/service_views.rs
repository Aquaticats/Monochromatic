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
/// Import the hash map that indexes one view's files by their metadata.
use std::collections::HashMap;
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
    /// What:
    ///     `pages` holds each row's page identity,
    ///     so the actor can name a whole page without copying its rows.
    /// Why:
    ///     A startable message names the playing folder and the open page by identity and sends only visible rows.
    pub(crate) pages: Vec<String>,
    /// Opener for reading Opus content IDs through descriptors supplied by Kotlin.
    pub(crate) opener: Option<SharedFileOpener>,
    /// Whether an unseen folder walk that reports exact times follows this registration,
    /// so no new generation may start until the walk ends.
    pub(crate) walk_follows: bool,
}

/// Actor-side state of one registered unit view.
pub(crate) struct UnitView {
    /// Metadata rows of every file in the unit,
    /// kept behind a shared pointer so the unlock closure can own a copy.
    pub(crate) listed: Arc<[PrivacyCacheListed]>,
    /// Content URIs paired with `listed`.
    pub(crate) uris: Arc<[String]>,
    /// Position in `listed` of each file's metadata identity.
    indices: HashMap<String, usize>,
    /// What:
    ///     Position in `listed` of each file's registered track address.
    /// Why:
    ///     Startable addresses arrive without metadata,
    ///     so the fill finds their metadata rows by address here.
    uri_indices: HashMap<String, usize>,
    /// What:
    ///     `page_indices` maps each page identity to the row positions this view holds for that page.
    /// Why:
    ///     A startable message names a page instead of sending its entire row list.
    page_indices: HashMap<String, Vec<usize>>,
    /// What:
    ///     `row_pages` keeps each row's page identity for listing-change comparisons and snapshots.
    /// Why:
    ///     A changed page assignment must count as a listing change that rewrites the gain table.
    row_pages: Vec<String>,
    /// Page cluster last computed for each file.
    clusters: Vec<Option<u64>>,
    /// Whether a lookup did not find a file's size-and-time record yet.
    pub(crate) fresh: Vec<bool>,
    /// Content IDs learned from lookups,
    /// writes,
    /// or descriptor reads.
    pub(crate) contents: Vec<Option<u128>>,
    /// Opener for reading Opus content IDs through Kotlin.
    pub(crate) opener: Option<SharedFileOpener>,
    /// First row identity of the page last read for this unit,
    /// so a page change resets the scroll direction.
    last_page_key: Option<String>,
    /// First visible page position last reported for this unit,
    /// absent before the first page read.
    last_screen_start: Option<usize>,
    /// Whether the last scroll step on this unit moved to a larger page position.
    last_scroll_down: bool,
}

/// Build the metadata identity string used to find one listed file in a view.
fn listed_identity(listed: &PrivacyCacheListed) -> String {
    let folder = listed.folder.last().map_or("", String::as_str);
    return format!(
        "{folder}\0{}\0{}\0{}\0{:?}",
        listed.name, listed.size, listed.mtime_ns, listed.btime_ns
    );
}

/// State of every file in one registered Android unit view.
impl UnitView {
    /// Build a view whose files have not been looked up yet.
    pub(crate) fn new(payload: ViewPayload) -> UnitView {
        let count = payload.listed.len();
        let mut indices: HashMap<String, usize> = HashMap::with_capacity(count);
        for (index, listed) in payload.listed.iter().enumerate() {
            indices.insert(listed_identity(listed), index);
        }
        // What:     Index each file's registered address to its row position.
        // Why:      A startable address names a track with no metadata row attached.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uriIndices = new Map(payload.uris.map((uri, index) => [uri, index]));
        // ```
        let mut uri_indices: HashMap<String, usize> = HashMap::with_capacity(payload.uris.len());
        for (index, uri) in payload.uris.iter().enumerate() {
            uri_indices.insert(uri.clone(), index);
        }
        // What:     `let mut page_indices: HashMap<String, Vec<usize>> = HashMap::new();` collects each page's rows.
        // Why:      The fill resolves a named page to its row positions without scanning a page's address list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pageIndices = new Map<string, number[]>();
        // ```
        let mut page_indices: HashMap<String, Vec<usize>> = HashMap::new();
        for (index, page) in payload.pages.iter().enumerate() {
            page_indices.entry(page.clone()).or_default().push(index);
        }
        return UnitView {
            listed: Arc::from(payload.listed),
            uris: Arc::from(payload.uris),
            page_indices,
            row_pages: payload.pages,
            indices,
            uri_indices,
            clusters: vec![None; count],
            fresh: vec![false; count],
            contents: vec![None; count],
            opener: payload.opener,
            last_page_key: None,
            last_screen_start: None,
            last_scroll_down: true,
        };
    }

    /// Record one screen window and report whether the scroll moved down the page.
    pub(crate) fn note_screen_window(
        &mut self,
        page_key: &str,
        screen_start: usize,
    ) -> bool {
        let page_changed = self.last_page_key.as_deref() != Some(page_key);
        if page_changed {
            self.last_page_key = Some(page_key.to_owned());
            self.last_screen_start = None;
        }
        self.last_scroll_down = match self.last_screen_start {
            Some(previous) if previous == screen_start => self.last_scroll_down,
            Some(previous) => screen_start > previous,
            None => true,
        };
        self.last_screen_start = Some(screen_start);
        return self.last_scroll_down;
    }

    /// Report whether the last scroll step on this unit moved down the page.
    pub(crate) fn scroll_down(&self) -> bool {
        return self.last_scroll_down;
    }

    /// Find the position of `listed` by the metadata that names a track in this view.
    pub(crate) fn index_of(
        &self,
        listed: &PrivacyCacheListed,
    ) -> Option<usize> {
        return self.indices.get(&listed_identity(listed)).copied();
    }

    /// What:
    ///     `index_of_uri(&self, uri: &str) -> Option<usize>` finds the row position of a registered track address.
    /// Why:
    ///     The player's startable list carries addresses,
    ///     and the fill needs each address's metadata row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// indexOfUri(uri: string): number | undefined { return this.uriIndices.get(uri); }
    /// ```
    pub(crate) fn index_of_uri(
        &self,
        uri: &str,
    ) -> Option<usize> {
        // What:     `self.uri_indices.get(uri).copied()` reads the row position by address and converts the
        //           shared reference to an owned `usize`.
        // Why:      The row's metadata is looked up by the returned position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.uriIndices.get(uri);
        // ```
        return self.uri_indices.get(uri).copied();
    }

    /// What:
    ///     `page_rows(&self, page: &str) -> Option<&[usize]>` returns the row positions of one named page.
    /// Why:
    ///     The library fill walks a page in bounded slices without copying its whole address list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pageRows(page: string): number[] | undefined { return this.pageIndices.get(page); }
    /// ```
    pub(crate) fn page_rows(
        &self,
        page: &str,
    ) -> Option<&[usize]> {
        // What:     Look up the named page's row list in the view's page index.
        // Why:      Absence means this unit has no rows of that page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pageIndices.get(page);
        // ```
        return self.page_indices.get(page).map(Vec::as_slice);
    }

    /// What:
    ///     `page_of_index(&self, index: usize) -> Option<&str>` returns one row's page identity.
    /// Why:
    ///     A listing snapshot records each row's page so a changed page assignment counts as a change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pageOfIndex(index: number): string | undefined { return this.rowPages[index]; }
    /// ```
    pub(crate) fn page_of_index(
        &self,
        index: usize,
    ) -> Option<&str> {
        // What:     Read the page identity stored for the row at `index`.
        // Why:      Missing positions contribute no page identity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.rowPages[index];
        // ```
        return self.row_pages.get(index).map(String::as_str);
    }

    /// Remember the page cluster computed for every row of a page that belongs to this view.
    pub(crate) fn note_page_clusters(
        &mut self,
        page: &[PrivacyCacheListed],
        clusters: &[u64],
    ) {
        for (listed, cluster) in page.iter().zip(clusters.iter()) {
            if let Some(index) = self.index_of(listed) {
                self.clusters[index] = Some(*cluster);
            }
        }
    }

    /// Return the page cluster last computed for one file.
    pub(crate) fn cluster_of(
        &self,
        listed: &PrivacyCacheListed,
    ) -> Option<u64> {
        let index = self.index_of(listed)?;
        return self.clusters[index];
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

    /// What:
    ///     `record_cached_contents(&mut self, positions, found)` stores the content ID each looked-up cache
    ///     record carries and marks a missing row fresh when it has no content ID yet.
    /// Why:
    ///     The relock builds Opus locks from content IDs the cache already holds,
    ///     so no music file is opened to renew them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordCachedContents(positions: number[], found: (Track | null)[]): void {
    ///   positions.forEach((position, offset) => {
    ///     const track = found[offset];
    ///     if (track) { this.contents[position] ??= track.content; }
    ///     else if (this.contents[position] === null) { this.fresh[position] = true; }
    ///   });
    /// }
    /// ```
    pub(crate) fn record_cached_contents(
        &mut self,
        positions: &[usize],
        found: &[Option<PrivacyCacheTrack>],
    ) {
        // What:     Visit each looked-up row position with its cache answer.
        // Why:      The rows were looked up as a subset, so their answers align by offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [offset, position] of positions.entries()) { ... }
        // ```
        for (offset, position) in positions.iter().enumerate() {
            // What:     Read the cache answer for this row, which may be absent.
            // Why:      A missing answer marks a new or changed file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const track = found[offset];
            // ```
            match found.get(offset) {
                // What:     Store the record's content ID when the row has none yet.
                // Why:      Relock builds Opus lock members from known content IDs only.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case present: if (this.contents[position] === null) this.contents[position] = track.content;
                // ```
                Some(Some(track)) => {
                    if self.contents[*position].is_none() {
                        self.contents[*position] = Some(track.content);
                    }
                }
                // What:     Mark the row fresh when no record came back and it has no content ID.
                // Why:      `relock` appends locks for folders holding a file not found by size and time.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // case absent: if (this.contents[position] === null) this.fresh[position] = true;
                // ```
                Some(None) | None => {
                    if self.contents[*position].is_none() {
                        self.fresh[*position] = true;
                    }
                }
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
