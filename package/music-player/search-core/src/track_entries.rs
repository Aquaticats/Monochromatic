//! Track title helpers shared by the desktop track list and Search.
//!
//! What:
//! `file_name_of` takes the part after the last `/`,
//! and `track_title_for` drops the last extension from that file name.
//! Why:
//! the desktop track list and Search show the same title for a track,
//! so both call these functions instead of keeping separate copies.

/// What:
///      `const TRACK_PATH_SEPARATOR: char = '/';`.
///  Splits a display path into folder and file.
/// Why:
///       Display paths join segments with `/`,
///  so the split uses the same character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACK_PATH_SEPARATOR = "/";
/// ```
pub const TRACK_PATH_SEPARATOR: char = '/';

/// What:
///      `const EXTENSION_SEPARATOR: char = '.';`.
///  Splits a file name from its extension.
/// Why:
///       Only the last dot counts,
///  and a leading dot keeps the name whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXTENSION_SEPARATOR = ".";
/// ```
pub const EXTENSION_SEPARATOR: char = '.';

/// What:
///      `pub fn file_name_of(display_path: &str) -> &str`.
///  The part after the last `/`,
///  or the whole path.
/// Why:
///       A path with no folder is just a file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileNameOf = (p: string) => p.substring(p.lastIndexOf("/") + 1);
/// ```
pub fn file_name_of(display_path: &str) -> &str {
    return match display_path.rsplit_once(TRACK_PATH_SEPARATOR) {
        Some((_, file_name)) => file_name,
        None => display_path,
    };
}

/// What:
///      `pub fn track_title_for(display_path: &str) -> String`.
///  The file name without its last extension.
/// Why:
///       Only the last extension is dropped,
///  so `01 Song.v2.flac` keeps `.v2`,
///  and a hidden name stays whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trackTitleFor = (p: string) => { const f = p.split("/").pop()!; const i = f.lastIndexOf("."); return i <= 0 ? f : f.slice(0, i); };
/// ```
pub fn track_title_for(display_path: &str) -> String {
    let file_name = file_name_of(display_path);
    return match file_name.rfind(EXTENSION_SEPARATOR) {
        Some(dot_index) if dot_index > 0 => file_name[..dot_index].to_string(),
        _ => file_name.to_string(),
    };
}
