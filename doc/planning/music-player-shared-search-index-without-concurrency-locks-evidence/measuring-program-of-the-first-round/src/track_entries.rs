//! Stand-in track title helpers copied from the round worktree track_entries.rs.

/// The `/` that divides a track display path from its file name.
const TRACK_PATH_SEPARATOR: char = '/';
/// The `.` before a track file extension in its file name.
const EXTENSION_SEPARATOR: char = '.';

/// Returns the text after the last `/` in a display path,
/// or the whole path when none.
fn file_name_of(display_path: &str) -> &str {
    return match display_path.rsplit_once(TRACK_PATH_SEPARATOR) {
        Some((_, file_name)) => file_name,
        None => display_path,
    };
}

/// Returns a track file name without its extension,
/// or the full file name when there is none.
pub fn track_title_for(display_path: &str) -> String {
    let file_name = file_name_of(display_path);
    return match file_name.rfind(EXTENSION_SEPARATOR) {
        Some(dot_index) if dot_index > 0 => file_name[..dot_index].to_string(),
        _ => file_name.to_string(),
    };
}
