//! Recover the directory's spelling when Linux resolves multiple Unicode spellings.
//! A ZFS volume using Unicode normalization can find either spelling of an umlaut
//! while its directory listing preserves the bytes supplied at creation.

/// Preserve arbitrary Linux name bytes,
/// including names that cannot be decoded as UTF-8.
use super::{
    OsStr,
    OsString,
};
/// One listing is reused when a file manager sends several paths from the same directory.
use std::collections::HashMap;
/// What:
///     A directory entry reports an inode number.
///     Metadata identifies a file by
///     its device and inode together,
///     even if the name is a symbolic link.
/// Why:
///     A name that merely looks equivalent must never select a different file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = ({dev, ino}: Stats) => [dev, ino];
/// ```
use std::os::unix::fs::{
    DirEntryExt,
    MetadataExt,
};
/// Resolve individual entries relative to the parent already spelled as stored.
use std::path::{
    Path,
    PathBuf,
};

/// The same parent cache and component walk used by the other desktop platforms.
use super::StoredNames;

/// A missing entry means this inode was not listed.
/// A present entry with no name means several hard links share that inode.
#[derive(Default)]
pub(super) struct Listing {
    /// Folder to which these inode numbers belong.
    folder: Option<PathBuf>,
    /// Stored spelling when there is exactly one entry for the inode.
    names: HashMap<u64, Option<OsString>>,
}

/// Cache one complete folder,
/// abandoning partial listings to avoid guessing between hard links.
impl Listing {
    /// What:
    ///     Keep one candidate per inode and clear that candidate on a second sighting.
    /// Why:
    ///     Two distinct names for one file must stay distinct.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// names.set(entry.ino, names.has(entry.ino) ? undefined : entry.name);
    /// ```
    fn unique_name(
        &mut self,
        parent: &Path,
        inode: u64,
    ) -> Option<&OsString> {
        if self.folder.as_deref() != Some(parent) {
            self.folder = None;
            self.names.clear();
            for result in std::fs::read_dir(parent).ok()? {
                let entry = result.ok()?;
                self.names
                    .entry(entry.ino())
                    .and_modify(|name| *name = None)
                    .or_insert_with(|| return Some(entry.file_name()));
            }
            self.folder = Some(parent.to_path_buf());
        }
        return self.names.get(&inode)?.as_ref();
    }

    /// Check the final candidate against the name the caller opened.
    /// symlink_metadata compares links themselves and avoids replacing a link with its target.
    fn matching_entry(
        &mut self,
        parent: &Path,
        name: &OsStr,
    ) -> Option<OsString> {
        let requested = std::fs::symlink_metadata(parent.join(name)).ok()?;
        // A second hard link may have appeared since the directory was listed.
        // A directory's own link count also includes its children, so exclude directories.
        if !requested.is_dir() && requested.nlink() > 1 {
            return None;
        }
        let listed = self.unique_name(parent, requested.ino())?;
        if listed == name {
            return None;
        }
        // The listing can be stale or a mount can report the same inode on another device.
        let actual = std::fs::symlink_metadata(parent.join(listed)).ok()?;
        if actual.dev() != requested.dev() || actual.ino() != requested.ino() {
            return None;
        }
        return Some(listed.clone());
    }
}

/// Resolve non-ASCII Unicode parts only.
/// Raw byte names and ASCII keep their spelling.
impl StoredNames {
    /// Linux normalizing file systems answer the lookup but preserve a different listed spelling.
    pub(super) fn stored_part_name(
        &mut self,
        parent: &Path,
        name: &OsStr,
    ) -> OsString {
        if name.is_ascii() || name.to_str().is_none() {
            return name.to_os_string();
        }
        let folder = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        return self
            .listing
            .matching_entry(folder, name)
            .unwrap_or_else(|| {
                return name.to_os_string();
            });
    }
}
