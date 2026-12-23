//! What:
//!     Which links inside a folder the folder search goes through.
//!     It goes through all of them but those that lead out of the folder
//!     into the folder of Windows or to a whole drive.
//! Why:
//!     Programs like `mise` and `scoop` put every program behind a link,
//!     so a folder rule that ignored links would cover nothing there.
//!     But a link to `C:\Windows` in a blocked folder would block Windows' own programs,
//!     and every program that may write to the folder can make such a link.
//!     What was measured stands in `doc/decision/links-in-folders-are-followed.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FollowedLinks = { searchedFolder: string; windowsFolder?: string };
//! export function goesThrough(links: FollowedLinks, target: string): boolean
//! ```

/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed filesystem path and an owned one.
/// Why:
///     Both folders are kept for a whole search,
///     while the target of each link is only looked at.
///     `starts_with` of `Path` compares whole folder names,
///     so `C:\Windows.old` is not inside `C:\Windows`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `FollowedLinks` holds the two folders the decision about a link depends on.
///     Both are real paths,
///     with every link in them resolved.
/// Why:
///     A search meets many links,
///     and asking Windows for its own folder once is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FollowedLinks = { searchedFolder: string; windowsFolder?: string };
/// ```
pub(crate) struct FollowedLinks {
    /// The real path of the folder that is searched.
    pub(crate) searched_folder: PathBuf,
    /// The real path of the folder of Windows,
    /// or `None` on a system that has none.
    pub(crate) windows_folder: Option<PathBuf>,
}

/// The one decision about a link.
impl FollowedLinks {
    /// What:
    ///     `goes_through` says whether the search goes on behind a link that leads to `target`.
    ///     `&self` and `&Path` only look at the values,
    ///     nothing changes hands.
    /// Why:
    ///     Somebody who decided on the folder of Windows or on a whole drive named it.
    ///     Somebody who decided on another folder did not mean them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function goesThrough(links: FollowedLinks, target: string): boolean
    /// ```
    pub(crate) fn goes_through(
        &self,
        target: &Path,
    ) -> bool {
        if target.starts_with(self.searched_folder.as_path()) {
            return true;
        }
        // `parent()` is `None` for a whole drive or a whole network share, which no folder contains.
        if target.parent().is_none() {
            return false;
        }
        // `match` takes the folder out of the `Option`; without one there is nothing to stay out of.
        return match self.windows_folder.as_deref() {
            Some(windows_folder) => !target.starts_with(windows_folder),
            None => true,
        };
    }
}

/// What:
///     `windows_folder` asks Windows for its own folder,
///     which is `C:\Windows` on nearly every PC.
///     `None` means that Windows did not say.
/// Why:
///     The folder has another name or drive on some PCs,
///     and an environment variable could be changed by whoever starts the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsFolder(): string | undefined
/// ```
#[cfg(windows)]
pub(crate) fn windows_folder() -> Option<PathBuf> {
    // `.ok()?` leaves with `None` when Windows did not say.
    let system_folder: PathBuf = crate::firewall_netsh_windows::system_directory().ok()?;
    // `.map(...)` turns the borrowed parent into an owned path.
    return system_folder
        .parent()
        .map(|folder| return folder.to_path_buf());
}

/// What:
///     `windows_folder` on another system finds none.
/// Why:
///     The search is tested on Linux too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsFolder(): undefined
/// ```
#[cfg(not(windows))]
pub(crate) fn windows_folder() -> Option<PathBuf> {
    return None;
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     The decision about a link is tested without making links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `links_a_folder_search_follows.test.ts` beside this file.
/// ```
#[cfg(test)]
#[path = "links_a_folder_search_follows_tests.rs"]
mod tests;
