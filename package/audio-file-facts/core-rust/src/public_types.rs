//! The public shapes both apps build their dialogs on.

/// Import the chapter record kept inside AudioFileFacts.
use crate::chapter_facts::ChapterFacts;
/// Import the picture record kept inside AudioFileFacts.
use crate::picture_facts::PictureFacts;
/// Import the tag record kept inside AudioFileFacts.
use crate::tags::TagRecord;

/// One line:
/// a label and what it says.
/// Long texts (comments,
/// lyrics) stand below their label over the whole width.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRow {
    /// The label at the start of the row.
    pub label: String,
    /// What the row says.
    pub value: String,
    /// Whether the value stands on its own below the label over the whole width.
    pub stands_below_its_label: bool,
}

/// Rows that belong together;
/// `heading` is empty for the recording's own rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactGroup {
    /// Heading above the rows;
    /// empty for the recording's own rows.
    pub heading: String,
    /// The rows in order.
    pub rows: Vec<FactRow>,
}

/// What only the app knows.
/// `None` in the first three says "Unknown";
/// the levels are finished words ("Not measured yet").
#[derive(Clone, Debug, PartialEq)]
pub struct KnownByTheApp {
    /// File size in bytes,
    /// when the app could ask the drive.
    pub size_bytes: Option<u64>,
    /// Modification time as the app words it.
    pub modified: Option<String>,
    /// Creation time as the app words it.
    pub created: Option<String>,
    /// Duration in seconds from the app's own measurement,
    /// when it has one.
    pub duration_secs: Option<f64>,
    /// True peak as the app words it.
    pub true_peak: String,
    /// Playback level as the app words it.
    pub playback_level: String,
}

/// Finished rows that depend on the file alone.
#[derive(Clone, Debug, Default)]
pub(crate) struct PreparedFacts {
    /// The recording's own rows.
    pub(crate) recording: Vec<FactRow>,
    /// Picture rows then file tag rows.
    pub(crate) file_rows: Vec<FactRow>,
    /// People rows.
    pub(crate) people: Vec<FactRow>,
    /// Release rows.
    pub(crate) release: Vec<FactRow>,
    /// Levels written in the file.
    pub(crate) levels: Vec<FactRow>,
    /// Comments and lyrics rows.
    pub(crate) comments: Vec<FactRow>,
    /// Chapter rows.
    pub(crate) chapters: Vec<FactRow>,
    /// Links and numbers rows.
    pub(crate) links: Vec<FactRow>,
    /// Other tags rows.
    pub(crate) other: Vec<FactRow>,
}

/// Everything read from the file,
/// once.
/// Cheap to hold while the dialog is open.
#[derive(Clone, Debug, Default)]
pub struct AudioFileFacts {
    /// Container and codec name as people know them,
    /// without bit depth.
    pub(crate) format_name: String,
    /// Bit depth when the codec has one.
    pub(crate) bits_per_sample: Option<u32>,
    /// Whether the bit depth is floating point PCM.
    pub(crate) float_bits: bool,
    /// Whether a video track carries moving pictures.
    pub(crate) has_moving_picture: bool,
    /// Bit rate of the sound track in bits per second when the header tells it without reading the track.
    pub(crate) sound_bit_rate_bps: Option<u64>,
    /// Sample rate in hertz.
    pub(crate) sample_rate: Option<u32>,
    /// Channel count before any app mixing.
    pub(crate) channels: Option<usize>,
    /// Duration in seconds from the container header.
    pub(crate) duration_secs: Option<f64>,
    /// Tags until the finished rows are prepared.
    pub(crate) tag_records: Vec<TagRecord>,
    /// Text facts of each picture,
    /// never its data.
    pub(crate) pictures: Vec<PictureFacts>,
    /// Chapters sorted by start time.
    pub(crate) chapters: Vec<ChapterFacts>,
    /// Finished rows that do not depend on the app.
    pub(crate) prepared: PreparedFacts,
}

impl AudioFileFacts {
    /// A playable track can have a container duration even when its packet
    /// count is unknown.
    /// Exclude picture-only files from the audio queue.
    pub fn audio_duration_secs(&self) -> Option<f64> {
        if self.sample_rate? == 0 {
            return None;
        }
        return self
            .duration_secs
            .filter(|duration| return duration.is_finite() && *duration >= 0.0);
    }
}
