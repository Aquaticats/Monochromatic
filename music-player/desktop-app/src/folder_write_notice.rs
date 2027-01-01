//! Turns a decided folder write failure into the notice view the window draws.
//!
//! What:
//! `split_notice_text` separates the design's bold first line from its paragraph,
//! `is_prominent_situation` marks the three change texts,
//! `help_page_url` builds the release-pinned help address,
//! and `notice_view` gathers them into one value.
//! Why:
//! the window and Settings show the same wording and link,
//! and the help address names the release the app was built as.

/// Imports the decided notice and its situation type.
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};

/// What:
/// `HELP_PAGE_PATH` is the repository path of the help page for a folder that cannot be written.
/// Why:
/// the address is built from one path so the notice and any caller cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELP_PAGE_PATH = "package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md";
/// ```
const HELP_PAGE_PATH: &str =
    "package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md";

/// What:
/// `FolderWriteNoticeView` holds the pieces the notice and its Settings line draw.
/// Why:
/// one value lets a caller set every property of the component without picking the text apart again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWriteNoticeView = { title: string; body: string; prominent: boolean; helpUrl: string; settingsLine: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWriteNoticeView {
    /// The bold first line,
    /// which names the situation as a fact.
    pub title: String,
    /// The paragraph below the title.
    pub body: String,
    /// Whether the text describes a change and stands out a little more.
    pub prominent: bool,
    /// The help page address the Learn more action hands to its callback.
    pub help_url: String,
    /// The one line Settings shows for as long as the folder cannot be written.
    pub settings_line: String,
}

/// What:
/// `split_notice_text` returns the first line and the rest of a notice text.
/// Why:
/// the design puts the situation in one bold line and the effect in one paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitNoticeText(text: string): [string, string] {
///   const index = text.indexOf("\n");
///   return index === -1 ? [text, ""] : [text.slice(0, index), text.slice(index + 1)];
/// }
/// ```
pub fn split_notice_text(text: &str) -> (String, String) {
    // What:     `text.split_once('\n')` cuts at the first newline and answers both halves, or `None`.
    // Why:      the design's first line is the bold title and everything after the newline is the paragraph.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = text.indexOf("\n");
    // ```
    let cut: Option<(&str, &str)> = text.split_once('\n');
    // What:     `match cut` picks the two-line or the one-line shape.
    // Why:      a text without a newline must keep all its words in the title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cut === undefined) return [text, ""];
    // ```
    match cut {
        // What:     `Some((title, body))` destructures the pair `split_once` answered.
        // Why:      each half is copied into its own owned string for the view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [title, body] = cut;
        // return [title, body];
        // ```
        Some((title, body)) => return (String::from(title), String::from(body)),
        // What:     `None` is the absent case of `Option`, here a text with no newline.
        // Why:      the whole text stays the title and the paragraph is empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [text, ""];
        // ```
        None => return (String::from(text), String::new()),
    }
}

/// What:
/// `is_prominent_situation` says whether the situation is one of the three change texts.
/// Why:
/// only a change that somebody may not know of stands out a little more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProminentSituation(situation: FolderWriteFailureSituation): boolean {
///   return ["driveBecameReadOnly", "folderCouldBeWrittenBefore", "fullDrive"].includes(situation);
/// }
/// ```
pub fn is_prominent_situation(situation: &FolderWriteFailureSituation) -> bool {
    // What:     `matches!` turns the pattern test into a boolean without a false arm.
    // Why:      the three change situations stand out a little more; every other situation stays plain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return situation === "driveBecameReadOnly" || situation === "folderCouldBeWrittenBefore" || situation === "fullDrive";
    // ```
    return matches!(
        situation,
        FolderWriteFailureSituation::DriveBecameReadOnly
            | FolderWriteFailureSituation::FolderCouldBeWrittenBefore
            | FolderWriteFailureSituation::FullDrive
    );
}

/// What:
/// `help_page_url` builds the address of the help page for the given release version.
/// Why:
/// the link names the release the app was built as,
/// so the page fits the app somebody has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helpPageUrl(version: string): string {
///   return `https://github.com/Aquaticats/Monochromatic/blob/music-player-v${version}/${HELP_PAGE_PATH}`;
/// }
/// ```
pub fn help_page_url(version: &str) -> String {
    // What:     `format!` fills the release tag and the help page path into the GitHub address. Tail expression.
    // Why:      one address serves both the notice and Settings, pinned to the built release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `https://github.com/Aquaticats/Monochromatic/blob/music-player-v${version}/${HELP_PAGE_PATH}`;
    // ```
    return format!(
        "https://github.com/Aquaticats/Monochromatic/blob/music-player-v{version}/{HELP_PAGE_PATH}"
    );
}

/// What:
/// `notice_view` turns a decided failure notice into the view the window draws.
/// Why:
/// the notice and the Settings line come from one decided text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeView(notice: FolderWriteFailureNotice): FolderWriteNoticeView {
///   const [title, body] = splitNoticeText(notice.text);
///   return { title, body, prominent: isProminentSituation(notice.situation), helpUrl: helpPageUrl(APP_VERSION), settingsLine: title };
/// }
/// ```
pub fn notice_view(notice: &FolderWriteFailureNotice) -> FolderWriteNoticeView {
    // What:     `split_notice_text` cuts the decided text into its bold line and paragraph. `&notice.text` lends it read-only.
    // Why:      the component draws the title and body as separate text boxes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [title, body] = splitNoticeText(notice.text);
    // ```
    let (title, body): (String, String) = split_notice_text(&notice.text);
    // What:     `is_prominent_situation` checks the decided situation for the change group.
    // Why:      only those three texts draw the leading marker and the stronger fill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prominent = isProminentSituation(notice.situation);
    // ```
    let prominent: bool = is_prominent_situation(&notice.situation);
    // What:     `env!("CARGO_PKG_VERSION")` reads the version Cargo built the crate as at compile time.
    // Why:      the help address names the release the app was built as.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const url = helpPageUrl(APP_VERSION);
    // ```
    let help_url: String = help_page_url(env!("CARGO_PKG_VERSION"));
    // What:     `settings_line` repeats the title, cloned because both fields of the view own their own string. Tail expression.
    // Why:      Settings states the same fact in one line while the folder cannot be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { title, body, prominent, helpUrl: help_url, settingsLine: title };
    // ```
    return FolderWriteNoticeView {
        title: title.clone(),
        body,
        prominent,
        help_url,
        settings_line: title,
    };
}

/// Tests for the notice view in `folder_write_notice_tests.rs`.
#[cfg(test)]
#[path = "folder_write_notice_tests.rs"]
mod tests;
