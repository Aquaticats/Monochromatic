//! What:
//!     One timed chapter of a sound file,
//!     as File details shows it.
//!     A chapter is a named span inside the recording.
//!     Format readers usually take it from a chapter tag,
//!     and only its start time and title reach the dialog.
//! Why:
//!     The container readers each parse their own chapter format into this small record.
//!     The ordering step can then drop a lead-out marker and sort chapters by one rule.
//!     The renderer never needs the container's byte offsets or nested chapter tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ChapterFacts = { startSecs: number; title?: string };
//! ```

/// What:
///     `ChapterFacts` is one chapter record owned by `AudioFileFacts`.
///     Its siblings are a plain start time without a title,
///     and the container's raw chapter box.
///     The raw box also carries end times,
///     byte offsets and nested sub-chapters.
///     `#[derive(Clone, Debug)]` generates code to duplicate the record,
///     and to print it when a test fails.
/// Why:
///     The dialog needs only a start time and an optional title.
///     Every format reader can fill this same shape without exposing its own chapter type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChapterFacts = {
///   startSecs: number;
///   title: string | undefined;
/// };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct ChapterFacts {
    /// What:
    ///     `start_secs: f64` is the chapter's start in seconds from the beginning of the media.
    ///     `f64` is a 64-bit floating point number.
    ///     Its siblings `f32` and `i64` and `u64` are less precise,
    ///     or cannot hold a fraction of a second.
    /// Why:
    ///     Chapter timestamps arrive in milliseconds,
    ///     samples or container time units.
    ///     Converting them to seconds needs a fractional number that can also hold the sample-count
    ///     conversion of a long recording without `u32` or `i64` overflow.
    ///     `f32` would round millisecond starts visibly at an hour.
    ///     An integer type would drop the fraction the ordering step compares.
    pub(crate) start_secs: f64,
    /// What:
    ///     `title: Option<String>` is the chapter's display title when the file gives one.
    ///     `Option<T>` is Rust's `T | undefined`.
    ///     `Some` holds a value and `None` holds nothing.
    ///     Its sibling `Result<T, E>` carries an error instead of absence.
    ///     `String` is an owned growable UTF-8 buffer.
    ///     Its sibling `&str` is a borrowed view tied to the bytes it points into.
    /// Why:
    ///     Many chapters exist with no title.
    ///     The renderer names those by their number.
    ///     So absence needs its own value instead of an empty string that could hide a real blank title.
    ///     The tag parser's byte buffer is dropped after reading.
    ///     The title must therefore be an owned `String` rather than a `&str` borrowed from that buffer.
    pub(crate) title: Option<String>,
}

/// What:
///     `MIN_SOUND_LEFT_SECS: f64` is the least sound a chapter must have after its start
///     before File details keeps it.
///     `f64` matches the frame and second arithmetic that computes a chapter start and a file end.
///     Its siblings `f32` and integer types cannot express the small fractional tolerance.
/// Why:
///     A cue-sheet lead-out marker points at the computed end of the file.
///     The end (samples divided by the sample rate) and a chapter start (decoder time)
///     come from different calculations.
///     So a lead-out can land a hair before the computed end and must still not show as a chapter.
///     The value is a tolerance for that rounding difference rather than a playable duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_SOUND_LEFT_SECS = 0.01;
/// ```
pub(crate) const MIN_SOUND_LEFT_SECS: f64 = 0.01;
