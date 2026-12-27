//! The chapters a file tells:
//! where each starts and what it is called.

/// Import the text cleaner.
use crate::words::clean_text;
/// Import the raw value writer.
use crate::words::raw_value_text;
/// Import the chapter group type.
use symphonia::core::meta::ChapterGroup;
/// Import the chapter group item type.
use symphonia::core::meta::ChapterGroupItem;
/// Import the standard tag type to find a chapter title.
use symphonia::core::meta::StandardTag;
/// Import the tag type to find a raw title.
use symphonia::core::meta::Tag;

/// One chapter:
/// its start in seconds and its title when the file has one.
#[derive(Clone, Debug)]
pub(crate) struct ChapterFacts {
    /// Start of the chapter in seconds from the start of the media.
    pub(crate) start_secs: f64,
    /// Title of the chapter when the file gives one.
    pub(crate) title: Option<String>,
}

/// A chapter with less than this much sound left after its start holds nothing.
/// Why:
/// the end (samples divided by the sample rate) and a chapter start (Symphonia time)
/// come from different calculations,
/// so a lead-out can land a hair before the computed end and must still not show.
const MIN_SOUND_LEFT_SECS: f64 = 0.01;

/// Walks nested chapter groups with a work stack and copies each chapter out,
/// leaving out chapters that start within the last hundredths of the sound.
pub(crate) fn collect_chapters(
    group: &ChapterGroup,
    duration_secs: Option<f64>,
    chapters: &mut Vec<ChapterFacts>,
) {
    let mut stack: Vec<&ChapterGroup> = vec![group];
    while let Some(current) = stack.pop() {
        for item in current.items.iter().rev() {
            match item {
                ChapterGroupItem::Chapter(chapter) => {
                    let start_secs = chapter.start_time.as_secs_f64();
                    if let Some(duration) = duration_secs
                        && duration - start_secs < MIN_SOUND_LEFT_SECS
                    {
                        continue;
                    }
                    chapters.push(ChapterFacts {
                        start_secs,
                        title: chapter_title(&chapter.tags),
                    });
                }
                ChapterGroupItem::Group(nested) => stack.push(nested),
            }
        }
    }
}

/// Finds the first title a chapter's tags give,
/// standard or raw.
pub(crate) fn chapter_title(tags: &[Tag]) -> Option<String> {
    for tag in tags {
        if let Some(StandardTag::ChapterTitle(title)) = &tag.std {
            let text = clean_text(title);
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    for tag in tags {
        if tag.raw.key.eq_ignore_ascii_case("title") {
            let text = raw_value_text(&tag.raw.value);
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    return None;
}
