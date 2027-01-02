//! The path in the header above the source.
//!
//! The window draws the folder and the file's name as two texts.
//!  A text can only be cut at its end,
//!  so a path in one text lost the name,
//!  the part a reader looks for,
//!  as soon as it was longer than the header:
//!  every file below pnpm's store that a definition opens was shown without its name.

/// The generated window.
use super::AppWindow;
/// The toolkit's text type.
use slint::SharedString;

/// What:
///  Cut a displayed path behind its last separator:
///  the folder with the separator,
///  and the name.
///  A text without a separator is all name.
/// Why:
///  The two parts joined are the path again,
///  so nothing is lost between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parts = (path: string) => { const at = path.lastIndexOf('/') + 1; return [path.slice(0, at), path.slice(at)]; };
/// ```
fn parts(path: &str) -> (&str, &str) {
    let at = match path.rfind(std::path::MAIN_SEPARATOR) {
        Some(separator) => separator + std::path::MAIN_SEPARATOR.len_utf8(),
        None => 0,
    };
    return path.split_at(at);
}

/// Show `path` in the header,
///  whole for assistive tools and in two parts for the eye.
pub(super) fn show(
    window: &AppWindow,
    path: &str,
) {
    let (folder, name) = parts(path);
    window.set_file_label(SharedString::from(path));
    window.set_file_folder(SharedString::from(folder));
    window.set_file_name(SharedString::from(name));
}

/// The parts and what the header shows of them in a narrow window.
#[cfg(test)]
#[path = "file_label_tests.rs"]
mod tests;
