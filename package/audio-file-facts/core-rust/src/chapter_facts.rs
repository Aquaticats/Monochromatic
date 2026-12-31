//! Timed chapters used by the File details renderer.

#[derive(Clone, Debug)]
pub(crate) struct ChapterFacts {
    /// Start of the chapter in seconds from the start of the media.
    pub(crate) start_secs: f64,
    /// Title of the chapter when the file gives one.
    pub(crate) title: Option<String>,
}

/// A chapter with less than this much sound left after its start holds nothing.
/// Why:
/// the end (samples divided by the sample rate) and a chapter start (Symphonia time) come from different calculations,
/// so a lead-out can land a hair before the computed end and must still not show.
pub(crate) const MIN_SOUND_LEFT_SECS: f64 = 0.01;
