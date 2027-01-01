//! Pure relative-path display:
//!  strip the longest common directory prefix from
//! the queue's track paths so the UI can show each track's path relative to the
//! loaded root (e.g. `Artist/Album/01.flac` rather than the full absolute path,
//! or just `01.flac` when the whole queue lives in one folder).
//!  No Slint,
//!  audio,
//! or I/O,
//!  so it is fully unit-tested;
//!  `queue::Queue::display_paths` calls this to build the list handed to the UI,
//!  and `pagination` then groups the result
//! (by folder for subfolder tracks,
//!  by first letter for root-level ones).

/// What:
///      `use std::path::{Component, Path, PathBuf};`.
///  `PathBuf` is the OWNED,
///           growable path (sibling:
///  the borrowed `&Path`);
///  `Path` is the borrowed view;
///  `Component` is one piece of a split path (a root `/`,
///  a `..`,
///  a normal name segment,
///  etc.).
/// Why:
///       We borrow each track path (`&Path`),
///  split it into `Component`s,
///  and keep only the named segments;
///  the input list is owned `PathBuf`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // all three are just strings in TS; Component ~ one element of path.split("/")
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///      `const SEPARATOR: &str = "/";`.
///  `&str` is a BORROWED string slice
///           (sibling:
///  the owned `String`);
///  the separator we re-join segments with.
/// Why:
///       The queue is Linux-only and the UI/pagination expect a single `/` separator;
///  naming it avoids a bare `"/"` literal scattered around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEPARATOR = "/";
/// ```
const SEPARATOR: &str = "/";

/// What:
///      `pub fn relative_display_paths(tracks: &[PathBuf]) -> Vec<String>`.
///  Turn each track's full path into its path relative to the queue's common root.
///  `&[PathBuf]` is a borrowed slice of owned paths (read-only);
///  the result is one owned relative string per track,
///  in order.
/// Why:
///       The UI shows folders,
///  not just filenames,
///  but the absolute prefix (e.g.
///           `~/Music`) is noise;
///  this strips it once per queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativeDisplayPaths(tracks: string[]): string[] {
///   if (tracks.length === 0) return [];
///   const lists = tracks.map(normalComponents);
///   const prefix = commonPrefixLen(lists);
///   return lists.map((list, i) => {
///     const rel = list.slice(prefix).join("/");
///     return rel === "" ? tracks[i] : rel;
///   });
/// }
/// ```
pub fn relative_display_paths(tracks: &[PathBuf]) -> Vec<String> {
    return relative_display_paths_in(tracks, None);
}

/// What:
///      `pub fn relative_display_paths_in(tracks: &[PathBuf], root: Option<&Path>) -> Vec<String>`.
///  Like `relative_display_paths`,
/// but relative to the opened folder `root` when every track lies under it,
/// so a library with one top-level folder keeps that folder in its names.
/// Why:
///       Stripping the longest shared directory made `Music/Artist/*.flac` look like loose files and hid the folder
///  (the polish review finding LS1).
/// The folder walk's own batch names are already relative to the root,
/// so Search and the queue now agree for every library,
/// not only for those with several top-level entries.
/// Without a root,
/// or when a track lies outside it,
/// the shared directory is stripped as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relativeDisplayPathsIn = (tracks: string[], root?: string) => tracks.map((t) => relativeTo(root ?? commonDir(tracks), t));
/// ```
pub fn relative_display_paths_in(
    tracks: &[PathBuf],
    root: Option<&Path>,
) -> Vec<String> {
    if tracks.is_empty() {
        return Vec::new();
    }
    let prefix_len: usize = display_prefix_len(tracks, root);
    return display_names_below(tracks, prefix_len);
}

/// The display names of `tracks` with their first `prefix_len` parts dropped,
/// for a caller that has counted the prefix already.
pub(crate) fn display_names_below(
    tracks: &[PathBuf],
    prefix_len: usize,
) -> Vec<String> {
    crate::walked::note(tracks.len());
    // Join the components after the stripped prefix.
    let mut shown: Vec<String> = Vec::with_capacity(tracks.len());
    for path in tracks {
        // What:     `display_name_below(path, prefix_len)` builds one name; `push` appends it to the list.
        // Why:      one rule names one track and all of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shown.push(displayNameBelow(path, prefixLen));
        // ```
        shown.push(display_name_below(path, prefix_len));
    }
    return shown;
}

/// What:
///     `song_file_name` is the shown path of one opened song:
///     its last path component,
///     or the whole path when it has none.
/// Why:
///     a virtual folder shows each opened song by its file name,
///     because the songs share no folder to be relative to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const songFileName = (path: string): string => path.split('/').at(-1) || path;
/// ```
pub(crate) fn song_file_name(path: &Path) -> String {
    // `match` takes the file name when the path has one, `None` otherwise.
    return match path.file_name() {
        // `to_string_lossy().into_owned()` turns the name into owned text, replacing bytes that are not UTF-8.
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.to_string_lossy().into_owned(),
    };
}

/// What:
///     `display_name_below` builds the name of one track:
///     the parts of `path` after the first `prefix_len` ones,
///     joined with "/".
///     `&Path` is a borrowed path (the owned kind is `PathBuf`),
///     `usize` is the unsigned integer used for counts (not `u32`,
///     which the standard library's counts would need converting to),
///     and `String` is an owned text (`&str` is a borrowed one,
///     which could not outlive this call).
/// Why:
///     the name of the playing track must not cost the names of the whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displayNameBelow(path: string, prefixLen: number): string
/// ```
pub(crate) fn display_name_below(
    path: &Path,
    prefix_len: usize,
) -> String {
    // What:     `String::new()` makes an empty owned text, and `mut` lets it grow.
    // Why:      the parts are appended one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let relative = '';
    // ```
    let mut relative: String = String::new();
    // What:     `.skip(prefix_len)` passes over the first parts and `.enumerate()` pairs each remaining one with its number.
    // Why:      join what is left below the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, part] of parts.slice(prefixLen).entries()) {}
    // ```
    for (position, part) in normal_parts(path).skip(prefix_len).enumerate() {
        if position > 0 {
            relative.push_str(SEPARATOR);
        }
        // `&part` lends the part to the text that grows.
        relative.push_str(&part);
    }
    if relative.is_empty() {
        // What:     `to_string_lossy().into_owned()` turns the path into an owned text, replacing bytes that are not UTF-8.
        // Why:      a path with nothing below the folder is shown whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return path;
        // ```
        return path.to_string_lossy().into_owned();
    }
    return relative;
}

/// What:
///      `fn display_prefix_len(tracks: &[PathBuf], root: Option<&Path>) -> usize`.
///  How many leading components every display name drops:
/// the components of `root` when every track lies strictly under it,
/// otherwise the shared directory of the tracks.
/// Why:
///       One rule picks the prefix for the names and for the page keys,
/// so a track's page never disagrees with its name.
pub(crate) fn display_prefix_len(
    tracks: &[PathBuf],
    root: Option<&Path>,
) -> usize {
    let Some(root_path) = root else {
        return shared_prefix_len(tracks);
    };
    let root_parts: Vec<std::borrow::Cow<'_, str>> = normal_parts(root_path).collect();
    if root_parts.is_empty() {
        tracing::debug!(root = %root_path.display(), "the opened folder has no named component; the shared directory is stripped");
        return shared_prefix_len(tracks);
    }
    let mut all_under_root: bool = true;
    for path in tracks {
        let mut parts = normal_parts(path);
        let mut under_root: bool = true;
        for root_part in &root_parts {
            let outside: bool = match parts.next() {
                Some(part) => part != *root_part,
                None => true,
            };
            if outside {
                under_root = false;
                break;
            }
        }
        if under_root && parts.next().is_none() {
            under_root = false;
        }
        if !under_root {
            all_under_root = false;
            break;
        }
    }
    if all_under_root {
        return root_parts.len();
    }
    tracing::debug!(root = %root_path.display(), "a track lies outside the opened folder; the shared directory is stripped");
    return shared_prefix_len(tracks);
}

/// What:
///      `pub fn shared_prefix_len(tracks: &[PathBuf]) -> usize`.
///  How many leading components every path shares,
///  never counting a path's last component.
/// Why:
///       The display name of a track is its path without this prefix;
///  counting it takes one pass that allocates nothing,
///  where building a component list per path took hundreds of megabytes at one million tracks.
fn shared_prefix_len(tracks: &[PathBuf]) -> usize {
    let Some(first_path) = tracks.first() else {
        return 0;
    };
    let first_parts: Vec<std::borrow::Cow<'_, str>> = normal_parts(first_path).collect();
    let mut shortest: usize = first_parts.len();
    let mut shared: usize = first_parts.len();
    for path in tracks {
        let mut length: usize = 0;
        let mut matching: usize = 0;
        let mut still_matching: bool = true;
        for part in normal_parts(path) {
            if still_matching
                && matching < shared
                && matches!(first_parts.get(length), Some(first) if *first == part)
            {
                matching += 1;
            } else {
                still_matching = false;
            }
            length += 1;
        }
        shortest = shortest.min(length);
        shared = shared.min(matching);
    }
    return if shortest == 0 {
        0
    } else {
        shared.min(shortest - 1)
    };
}

/// What:
///      `enum PageKey<'a> { Folder(Cow<'a, str>), Letter(char), CatchAll }`.
///  Which page of the queue a display name belongs to.
/// Why:
///       `pagination` puts a name with a folder in that folder's page,
///  a root-level name starting with an ASCII letter in that letter's page (a virtual folder named by the letter),
///  and any other root-level name in the `#` page.
#[derive(PartialEq, Eq, Hash)]
pub(crate) enum PageKey<'a> {
    /// The page of the folder with this name.
    Folder(
        /// The folder's name.
        std::borrow::Cow<'a, str>,
    ),
    /// The page of this upper-case ASCII letter.
    Letter(
        /// The upper-case letter.
        char,
    ),
    /// The `#` page.
    CatchAll,
}

/// What:
///      `fn page_key_of(path: &Path, prefix_len: usize) -> PageKey<'_>`.
///  The page of one track,
///  from its first two components after the dropped prefix.
/// Why:
///       It gives the same page as `paginate` gives the display name,
///  without building the name.
pub(crate) fn page_key_of(
    path: &Path,
    prefix_len: usize,
) -> PageKey<'_> {
    let mut parts = normal_parts(path).skip(prefix_len);
    let Some(first) = parts.next() else {
        return PageKey::CatchAll;
    };
    if parts.next().is_some() {
        return PageKey::Folder(first);
    }
    return match first.chars().next() {
        Some(letter) if letter.is_ascii_alphabetic() => {
            PageKey::Letter(letter.to_ascii_uppercase())
        }
        _ => PageKey::CatchAll,
    };
}

/// What:
///      `fn normal_parts(path: &Path) -> impl Iterator<Item = Cow<'_, str>>`.
///  The normal components of a path as text,
///  borrowed when the name is valid UTF-8.
/// Why:
///       `relative_display_paths` walks every track twice;
///  borrowing keeps that to the cost of reading the components,
///  with no allocation per component.
fn normal_parts(path: &Path) -> NormalParts<'_> {
    return NormalParts {
        components: path.components(),
    };
}

/// What:
/// `NormalParts` is the iterator over the named components of a path,
/// as text.
/// Why:
/// the display prefix and the page keys read the named parts of every track path,
/// so the walk allocates nothing per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NormalParts = Iterator<string>;
/// ```
struct NormalParts<'path> {
    /// The components not yet visited.
    components: std::path::Components<'path>,
}

/// Iteration of the named components of a path.
impl<'path> Iterator for NormalParts<'path> {
    /// Each step yields the text of one named component.
    type Item = std::borrow::Cow<'path, str>;

    /// What:
    /// `next` gives the text of the next named component,
    /// skipping the root,
    /// the current-folder and the parent-folder components.
    /// Why:
    /// only named parts take part in a display path.
    fn next(&mut self) -> Option<std::borrow::Cow<'path, str>> {
        loop {
            match self.components.next() {
                Some(Component::Normal(part)) => return Some(part.to_string_lossy()),
                Some(_other) => {}
                None => return None,
            }
        }
    }
}

/// Unit tests of `relpath`,
/// in the sidecar file `relpath_tests.rs`.
/// Role of the module:
/// pure relative-path display:
/// strip the longest common directory prefix from the queue's track paths so the UI can show each track's path relative to the loaded root (e.g.
#[cfg(test)]
#[path = "relpath_tests.rs"]
mod tests;
