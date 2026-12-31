//! What:
//!     The public shapes both music player apps build their File details dialogs on.
//!     A finished fact is one `FactRow`.
//!     Grouped rows are one `FactGroup`.
//!     `AudioFileFacts` holds everything one read of the file found.
//! Why:
//!     The desktop app and the Android app show the same ordered list,
//!     so the row and group types cross the UniFFI boundary unchanged.
//!     Keeping one set of types here means neither app can drift from the other's dialog.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FactRow = { label: string; value: string; standsBelowItsLabel: boolean };
//! export type FactGroup = { heading: string; rows: FactRow[] };
//! export class AudioFileFacts { audioDurationSecs(): number | undefined; }
//! ```

/// What:
///     Import the chapter record kept inside `AudioFileFacts`.
///     `ChapterFacts` holds one chapter's start in seconds and its optional title.
/// Why:
///     `AudioFileFacts` owns a list of chapters,
///     so this file needs the record type to declare that list and its `Clone`.
///     The container readers fill it in their own modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChapterFacts } from './chapter_facts.rs';
/// ```
use crate::chapter_facts::ChapterFacts;
/// What:
///     Import the picture record kept inside `AudioFileFacts`.
///     `PictureFacts` holds a picture's kind,
///     format,
///     dimensions and encoded size.
/// Why:
///     `AudioFileFacts` owns a list of picture records without holding pixel bytes,
///     so the format readers can describe artwork before the dialog opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PictureFacts } from './picture_facts.rs';
/// ```
use crate::picture_facts::PictureFacts;
/// What:
///     Import the tag record kept inside `AudioFileFacts`.
///     `TagRecord` holds one raw tag key and text together with its standard meaning.
/// Why:
///     The reader collects raw tags first and prepares the finished rows later,
///     so `AudioFileFacts` carries the records between those two steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TagRecord } from './tags.rs';
/// ```
use crate::tags::TagRecord;

/// What:
///     `FactRow` is one line of File details:
///     a label and the value shown beside it or below it.
///     `String` is the owned growable UTF-8 text type.
///     Its siblings are `&str` (a borrowed view) and `Arc<str>` (shared read-only text).
///     `bool` is a one-byte truth value;
///     TS has no separate boolean storage to choose between.
///     `#[derive(Clone, Debug, PartialEq, Eq)]` generates copying,
///     test printing and exact comparison.
/// Why:
///     Both apps pass rows to their renderers and tests compare whole rows,
///     so the row must own its text and compare by value.
///     Long comments and lyrics stand on their own below the label over the full width,
///     which is what `stands_below_its_label` records for the renderer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FactRow = {
///   label: string;
///   value: string;
///   standsBelowItsLabel: boolean;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRow {
    /// What:
    ///     `label: String` is the label at the start of the row,
    ///     such as Title or Format.
    /// Why:
    ///     A renderer places the label in the first column and needs an owned string that
    ///     outlives the reader's temporary buffers.
    pub label: String,
    /// What:
    ///     `value: String` is what the row says beside its label,
    ///     such as a song title or a formatted size.
    /// Why:
    ///     The display words are built once and handed to both apps,
    ///     so the value is owned and already free of control characters.
    pub value: String,
    /// What:
    ///     `stands_below_its_label: bool` says whether the value stands on its own line below the label
    ///     over the whole dialog width.
    /// Why:
    ///     Long comments and lyrics need the whole width.
    ///     Short facts share one line with their label.
    ///     The reader decides this so every renderer lays the row out the same way.
    pub stands_below_its_label: bool,
}

/// What:
///     `FactGroup` is one heading and the rows under it.
///     The heading is a `String`,
///     a type already explained on `FactRow`.
///     `Vec<FactRow>` is a growable heap list of rows.
///     Its siblings are a borrowed slice `&[FactRow]` and a fixed array `[FactRow; N]`.
///     `#[derive(Clone, Debug, PartialEq, Eq)]` generates copying,
///     test printing and exact comparison.
/// Why:
///     File details shows headings such as Sound and File above their rows,
///     and the recording's own rows have an empty heading.
///     A list is right because the number of rows is known only after reading the file.
///     A borrowed slice could not outlive the reader's local list.
///     A fixed array would need the row count at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FactGroup = {
///   heading: string;
///   rows: FactRow[];
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactGroup {
    /// What:
    ///     `heading: String` is the heading above the rows.
    ///     It is empty for the recording's own rows.
    /// Why:
    ///     The renderer draws a heading only when this text is non-empty.
    ///     An empty heading keeps the recording's rows at the top without a title.
    pub heading: String,
    /// What:
    ///     `rows: Vec<FactRow>` holds the rows of this group in display order.
    /// Why:
    ///     The order comes from the ordering step at run time,
    ///     and the dialog iterates the list top to bottom.
    pub rows: Vec<FactRow>,
}

/// What:
///     `KnownByTheApp` carries what only the music player app knows about a file.
///     `Option<T>` is Rust's `T | undefined`.
///     `Some` holds a value and `None` holds nothing.
///     Its sibling `Result<T, E>` carries an error instead of absence.
///     `#[derive(Clone, Debug, PartialEq)]` generates copying,
///     test printing and comparison,
///     with `PartialEq` because `f64` cannot promise the reflexive equality `Eq` requires.
/// Why:
///     The reader never asks the drive for the file size or dates and never measures playback levels.
///     The app passes those values in,
///     and the ordering step combines them with the header facts.
///     `None` in the first three says Unknown.
///     The levels are already finished words such as "Not measured yet".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KnownByTheApp = {
///   sizeBytes?: bigint;
///   modified?: string;
///   created?: string;
///   durationSecs?: number;
///   truePeak: string;
///   playbackLevel: string;
/// };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct KnownByTheApp {
    /// What:
    ///     `size_bytes: Option<u64>` is the file size in bytes when the app could ask the drive.
    ///     `u64` is an unsigned 64-bit integer;
    ///     its siblings `u32` and `usize` are too narrow or platform-sized for a large file,
    ///     and `i64` is signed while a size is never negative.
    /// Why:
    ///     A movie or lossless album can exceed four gigabytes,
    ///     and the app already has the drive's answer while the reader only has a byte stream.
    pub size_bytes: Option<u64>,
    /// What:
    ///     `modified: Option<String>` is the file's modification time as the app words it.
    /// Why:
    ///     The app formats dates in the user's locale,
    ///     so the reader leaves its place empty when the app has no value.
    pub modified: Option<String>,
    /// What:
    ///     `created: Option<String>` is the file's creation time as the app words it.
    /// Why:
    ///     Some filesystems have no creation time,
    ///     and the app omits the Created row when this is `None`.
    pub created: Option<String>,
    /// What:
    ///     `duration_secs: Option<f64>` is the playback duration in seconds from the app's own measurement,
    ///     when the app has one.
    ///     `f64` is a 64-bit floating point number;
    ///     its siblings `f32` and `u64` are too imprecise or cannot hold the fractional seconds the
    ///     average bit rate divides by.
    /// Why:
    ///     The app's decoder measurement is more exact than a container header estimate,
    ///     so the ordering step lets it lead the header's duration and computes the bit rate from it.
    pub duration_secs: Option<f64>,
    /// What:
    ///     `true_peak: String` is the true peak as the app words it,
    ///     such as a value ending in dBTP or the words "Not measured yet".
    /// Why:
    ///     The reader does not decode sound.
    ///     The app measures the peak and passes the already formatted words so both dialogs agree.
    pub true_peak: String,
    /// What:
    ///     `playback_level: String` is the playback level as the app words it,
    ///     such as a loudness value or the words "Not measured yet".
    /// Why:
    ///     Like the true peak,
    ///     the level comes from measuring the decoded audio,
    ///     and the reader only places it in the Sound group.
    pub playback_level: String,
}

/// What:
///     `PreparedFacts` holds the finished rows that depend on the file alone,
///     one list per D188 display section.
///     Every field is a `Vec<FactRow>`,
///     the growable list type already explained on `FactGroup`.
///     `#[derive(Clone, Debug, Default)]` generates copying,
///     test printing and an empty value.
/// Why:
///     Reading the file is cheap to repeat only once.
///     The ordering step runs on every dialog redraw,
///     so the reader builds these rows once and keeps them ready.
///     Separate lists follow the D188 sections without re-parsing tags on each redraw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedFacts = {
///   recording: FactRow[];
///   fileRows: FactRow[];
///   people: FactRow[];
///   release: FactRow[];
///   levels: FactRow[];
///   comments: FactRow[];
///   chapters: FactRow[];
///   links: FactRow[];
///   other: FactRow[];
/// };
/// ```
#[derive(Clone, Debug, Default)]
pub(crate) struct PreparedFacts {
    /// What:
    ///     `recording: Vec<FactRow>` holds the recording's own rows,
    ///     such as Title and Artist,
    ///     in D188 order.
    /// Why:
    ///     These rows stand at the top of the dialog without a heading.
    pub(crate) recording: Vec<FactRow>,
    /// What:
    ///     `file_rows: Vec<FactRow>` holds the picture rows followed by the tag rows of the File group.
    /// Why:
    ///     Pictures stand before the encoder tags in D188,
    ///     and the app adds the size and dates ahead of them when it draws the group.
    pub(crate) file_rows: Vec<FactRow>,
    /// What:
    ///     `people: Vec<FactRow>` holds the People group's rows.
    /// Why:
    ///     People rows come from many tag kinds and share one heading.
    pub(crate) people: Vec<FactRow>,
    /// What:
    ///     `release: Vec<FactRow>` holds the Release group's rows,
    ///     including the combined Movement row.
    /// Why:
    ///     Release values come from dates and pairs gathered across tags,
    ///     and the ordering step only needs their final order.
    pub(crate) release: Vec<FactRow>,
    /// What:
    ///     `levels: Vec<FactRow>` holds the levels written in the file,
    ///     such as ReplayGain.
    /// Why:
    ///     The player does not use those levels for playback,
    ///     so they sit in their own group below the facts it does use.
    pub(crate) levels: Vec<FactRow>,
    /// What:
    ///     `comments: Vec<FactRow>` holds the comments and lyrics rows.
    /// Why:
    ///     Those texts are long and stand below their labels over the full dialog width.
    pub(crate) comments: Vec<FactRow>,
    /// What:
    ///     `chapters: Vec<FactRow>` holds the chapter rows with their time labels and titles.
    /// Why:
    ///     Chapter starts must be filtered and sorted before they become rows,
    ///     which happens once when the facts are finalized.
    pub(crate) chapters: Vec<FactRow>,
    /// What:
    ///     `links: Vec<FactRow>` holds the links and numbers group's rows.
    /// Why:
    ///     URLs and counters are useful but rarely asked for,
    ///     so D188 places them near the bottom.
    pub(crate) links: Vec<FactRow>,
    /// What:
    ///     `other: Vec<FactRow>` holds every tag that matched no standard kind.
    /// Why:
    ///     File details shows every tag the file holds,
    ///     and unknown tags stay in Other tags under their original spelling.
    pub(crate) other: Vec<FactRow>,
}

/// What:
///     `AudioFileFacts` is everything one read of a sound file found.
///     `String` and `Option<T>` and `Vec<T>` are the owned text,
///     optional value and growable list types already explained above.
///     `u32` is an unsigned 32-bit integer.
///     Its siblings `u64` and `usize` are wider or platform-sized,
///     while the sample rate and bit depth fields in the formats are 32 bits wide.
///     `usize` is the machine's unsigned memory-sized integer.
///     Its siblings `u32` and `u64` are fixed-width,
///     and `usize` matches the channel count and slice sizes the app handles.
///     `f64` is the 64-bit floating point number already explained on `KnownByTheApp`.
///     `bool` is the truth value already explained on `FactRow`.
///     `#[derive(Clone, Debug, Default)]` generates copying,
///     test printing and an empty value.
/// Why:
///     The reader fills this record once and both apps keep it while the dialog is open.
///     A default value lets tests start from an empty record,
///     and its cheap cloning lets the dialog redraw without rereading the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioFileFacts = {
///   formatName: string;
///   bitsPerSample?: number;
///   floatBits: boolean;
///   hasMovingPicture: boolean;
///   soundBitRateBps?: bigint;
///   sampleRate?: number;
///   channels?: number;
///   durationSecs?: number;
///   tagRecords: TagRecord[];
///   pictures: PictureFacts[];
///   chapters: ChapterFacts[];
///   prepared: PreparedFacts;
/// };
/// ```
#[derive(Clone, Debug, Default)]
pub struct AudioFileFacts {
    /// What:
    ///     `format_name: String` is the container and codec name as people know them,
    ///     without bit depth,
    ///     such as "MP3" or "AAC in MP4".
    /// Why:
    ///     The Sound group shows this beside the bit depth,
    ///     and each format reader stores its finished display name here.
    pub(crate) format_name: String,
    /// What:
    ///     `bits_per_sample: Option<u32>` is the bit depth when the codec has one.
    /// Why:
    ///     Lossless codecs such as FLAC and PCM have a bit depth to show,
    ///     while lossy codecs have none,
    ///     so absence is represented instead of zero.
    pub(crate) bits_per_sample: Option<u32>,
    /// What:
    ///     `float_bits: bool` says whether that bit depth is floating point PCM.
    /// Why:
    ///     Two formats can share a width such as 32 bits,
    ///     and only the float flag makes the display say "32-bit float" rather than "32-bit".
    pub(crate) float_bits: bool,
    /// What:
    ///     `has_moving_picture: bool` says whether a video track carries moving pictures.
    /// Why:
    ///     A film file needs its film bit rate and MOVIE duration handled separately from a song's audio.
    pub(crate) has_moving_picture: bool,
    /// What:
    ///     `sound_bit_rate_bps: Option<u64>` is the sound track's bit rate in bits per second
    ///     when the header tells it without reading the track.
    /// Why:
    ///     Some containers store an explicit bit rate.
    ///     Others require dividing the file size by the duration,
    ///     which the ordering step does later when this field is `None`.
    pub(crate) sound_bit_rate_bps: Option<u64>,
    /// What:
    ///     `sample_rate: Option<u32>` is the sample rate in hertz.
    /// Why:
    ///     The Sound group shows the sample rate,
    ///     and a zero or absent rate tells the app the file is not playable sound.
    pub(crate) sample_rate: Option<u32>,
    /// What:
    ///     `channels: Option<usize>` is the channel count before any app mixing.
    /// Why:
    ///     The Sound group turns it into "1 (mono)" or "2 (stereo)" or a plain count.
    pub(crate) channels: Option<usize>,
    /// What:
    ///     `duration_secs: Option<f64>` is the duration in seconds from the container header.
    /// Why:
    ///     The app shows a duration before playing,
    ///     and the header supplies one even when the app has not measured the track.
    pub(crate) duration_secs: Option<f64>,
    /// What:
    ///     `tag_records: Vec<TagRecord>` holds the raw tags until the finished rows are prepared.
    /// Why:
    ///     The reader collects every tag first,
    ///     because ID3v1 records must fill only labels that no other tag filled.
    ///     The ordering step then clears this list once the rows are built.
    pub(crate) tag_records: Vec<TagRecord>,
    /// What:
    ///     `pictures: Vec<PictureFacts>` holds the text facts of each picture,
    ///     never its data.
    /// Why:
    ///     File details shows each picture's kind,
    ///     format and dimensions,
    ///     and retaining pixel bytes would keep memory for nothing the dialog displays.
    pub(crate) pictures: Vec<PictureFacts>,
    /// What:
    ///     `chapters: Vec<ChapterFacts>` holds the chapters in whatever order the reader found them.
    /// Why:
    ///     The ordering step sorts them by start time and drops lead-out markers before display.
    pub(crate) chapters: Vec<ChapterFacts>,
    /// What:
    ///     `prepared: PreparedFacts` holds the finished rows that do not depend on the app.
    /// Why:
    ///     The dialog can redraw its rows without re-reading the file or re-parsing tags.
    pub(crate) prepared: PreparedFacts,
}

/// What:
///     The `impl AudioFileFacts` block holds the queries an app or ordering step asks of the record.
/// Why:
///     The duration check decides whether a file joins the audio queue,
///     so it belongs beside the fields it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on AudioFileFacts.
/// ```
impl AudioFileFacts {
    /// What:
    ///     `audio_duration_secs` returns the container duration in seconds when it describes a playable track.
    ///     It rejects a zero sample rate and a missing sample rate,
    ///     because a picture-only file has no sound to schedule.
    ///     It rejects a negative or infinite duration.
    /// Why:
    ///     A playable track can have a container duration even when its packet count is unknown,
    ///     and the queue needs that duration before playback starts.
    ///     Excluding picture-only files from the audio queue is why the sample rate check comes first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// audioDurationSecs(): number | undefined {
    ///   if (this.sampleRate === undefined || this.sampleRate === 0) return undefined;
    ///   const d = this.durationSecs;
    ///   return d !== undefined && Number.isFinite(d) && d >= 0 ? d : undefined;
    /// }
    /// ```
    pub fn audio_duration_secs(&self) -> Option<f64> {
        // `?` on Option returns None when the sample rate is absent; a zero rate means no playable sound.
        if self.sample_rate? == 0 {
            return None;
        }
        // `match` keeps the duration only when it is present, finite and non-negative.
        return match self.duration_secs {
            // A present, finite and non-negative duration is playable sound.
            Some(duration) if duration.is_finite() && duration >= 0.0 => Some(duration),
            // A missing duration or an invalid value gives no playable length.
            _ => None,
        };
    }
}
