//! What:
//! Says what is wrong in a configuration file and which segment it is in.
//! Why:
//! A person finds a segment by its name,
//! and a notice must name the file and the rule without ever holding the account it masks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Notice = { path: string; rule?: string; message: string };
//! ```

/// What:
/// Import the path that can be kept.
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// A notice keeps the path of the file that held the wrong setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// A problem in one configuration file.
/// Why:
/// The program shows it beside the prompt,
/// naming the file and the segment a person has to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Notice = { path: string; rule: string | undefined; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notice {
    /// The file the wrong setting came from.
    pub path: PathBuf,
    /// Which segment it is in,
    /// or `None` when the whole file is wrong.
    pub rule: Option<String>,
    /// What is wrong,
    /// in words for the person who wrote the file.
    pub message: String,
}

/// What:
/// Writes a notice as the one line a person reads.
/// Why:
/// The file and the rule have to come first,
/// so a person can find the place before reading what is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeText(notice: Notice): string
/// ```
impl Notice {
    /// What:
    /// Joins the path,
    /// the rule when there is one,
    /// and the message.
    /// Why:
    /// The program prints this text and never the account value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return notice.rule === undefined
    ///   ? `${notice.path}: ${notice.message}`
    ///   : `${notice.path}: ${notice.rule}: ${notice.message}`;
    /// ```
    pub fn text(&self) -> String {
        // What:
        // `match` takes the rule out of its `Option` and handles both cases.
        // Why:
        // A mistake in the whole file has no segment name to print.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (notice.rule !== undefined) return `${notice.path}: ${notice.rule}: ${notice.message}`;
        // return `${notice.path}: ${notice.message}`;
        // ```
        match &self.rule {
            // What:
            // `Some(rule)` is the present case of `Option`,
            // holding the text borrowed by `&self.rule`.
            // Why:
            // A setting inside a segment names that segment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rule = notice.rule;
            // ```
            Some(rule) => return format!("{}: {rule}: {}", self.path.display(), self.message),
            // What:
            // `None` is the absent case of `Option`.
            // Why:
            // A file that did not parse has no rule to name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // whole-file notice
            // ```
            None => return format!("{}: {}", self.path.display(), self.message),
        }
    }
}

/// What:
/// Names one segment the way every notice names it.
/// Why:
/// The same label in every file lets a person search for the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segmentRule = (name: string): string => `segment "${name}"`;
/// ```
pub fn segment_rule(name: &str) -> String {
    return format!("segment \"{name}\"");
}
