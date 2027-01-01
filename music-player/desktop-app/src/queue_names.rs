//! The queue's display names and the pages of them,
//! made with the list,
//! else by whoever reads them first.

/// Import the window's pages of a list's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageIndex } from './page_index';
/// ```
use crate::page_index::PageIndex;
/// Import the trait that lets the names be read as a plain list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a getter.
/// ```
use std::ops::Deref;
/// Import the path types of the tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the list the names are made from and the cell that keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a lazily filled field.
/// ```
use std::sync::{
    Arc,
    OnceLock,
};

/// What:
///     The empty list a cell that could not be filled reads as.
/// Why:
///     `deref` must hand out a list that outlives the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NAMES: string[] = [];
/// ```
static NO_NAMES: Vec<String> = Vec::new();

/// What:
///     `QueueNames` holds the names a list was prepared with and the pages of them,
///     or the shared track list and its folder,
///     from which the names are made when first read.
///     `OnceLock` is a cell filled once.
/// Why:
///     A name for each of a million tracks takes long enough to be seen as a pause and heard as a gap.
///     The thread that reads a folder makes them with the list,
///     so the window takes them ready,
///     and the controller's thread,
///     which feeds the sound,
///     only lends them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class QueueNames { get names(): string[] { return this.made ??= makeNames(this.tracks, this.root); } }
/// ```
#[derive(Clone)]
pub struct QueueNames {
    /// The queue's tracks,
    /// shared and not copied.
    tracks: Arc<Vec<PathBuf>>,
    /// The folder the names are below.
    root: Option<PathBuf>,
    /// The names once made,
    /// in a list the window shares instead of copying.
    made: OnceLock<Arc<Vec<String>>>,
    /// The pages of the names,
    /// likewise.
    paged: OnceLock<Arc<PageIndex>>,
}

/// Making the holder.
impl QueueNames {
    /// The names of `tracks` below `root`,
    /// not made yet.
    pub(crate) fn of(
        tracks: Arc<Vec<PathBuf>>,
        root: Option<PathBuf>,
    ) -> QueueNames {
        return QueueNames {
            tracks,
            root,
            made: OnceLock::new(),
            paged: OnceLock::new(),
        };
    }

    /// Whether the names are there already,
    /// so that reading them costs the reader nothing.
    #[cfg(test)]
    pub(crate) fn is_made(&self) -> bool {
        return self.made.get().is_some();
    }

    /// Names and their pages made with the list.
    pub(crate) fn prepared(
        names: Arc<Vec<String>>,
        pages: Arc<PageIndex>,
    ) -> QueueNames {
        return QueueNames {
            tracks: Arc::default(),
            root: None,
            made: OnceLock::from(names),
            paged: OnceLock::from(pages),
        };
    }
}

/// Names that are already made.
impl From<Vec<String>> for QueueNames {
    /// Keep the given names.
    fn from(names: Vec<String>) -> QueueNames {
        return QueueNames::from(Arc::new(names));
    }
}

/// Names that are already made and shared.
impl From<Arc<Vec<String>>> for QueueNames {
    /// Keep the given list itself.
    fn from(names: Arc<Vec<String>>) -> QueueNames {
        return QueueNames {
            tracks: Arc::default(),
            root: None,
            made: OnceLock::from(names),
            paged: OnceLock::new(),
        };
    }
}

/// Handing the made list on.
impl QueueNames {
    /// The names as a shared list,
    /// made now if nobody has read them,
    /// so whoever keeps them copies nothing.
    #[must_use]
    pub fn shared(&self) -> Arc<Vec<String>> {
        // Reading through `Deref` fills the cell.
        let _made: &Vec<String> = self;
        return self.made.get().map(Arc::clone).unwrap_or_default();
    }

    /// The pages of the names,
    /// made now if the list came without them.
    #[must_use]
    pub fn pages(&self) -> Arc<PageIndex> {
        // What: `PageIndex::build(self)` reads this holder's names through `Deref`; `set` fills the cell once.
        // Why:  as in `deref`, another reader may have filled it meanwhile: its pages are these pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.paged ??= PageIndex.build(this.names);
        // ```
        if self.paged.get().is_none() {
            let _already = self.paged.set(Arc::new(PageIndex::build(self)));
        }
        return self.paged.get().map(Arc::clone).unwrap_or_default();
    }
}

/// What:
///     `Deref` lets the holder be used where a list of names is read.
/// Why:
///     Whoever reads needs no other call than the list's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// get names(): string[]
/// ```
impl Deref for QueueNames {
    /// What it reads as.
    type Target = Vec<String>;

    /// Make the names on the first read.
    fn deref(&self) -> &Vec<String> {
        if self.made.get().is_none() {
            let names: Vec<String> =
                crate::relpath::relative_display_paths_in(&self.tracks, self.root.as_deref());
            // Another reader may have filled the cell meanwhile: its names are these names.
            let _already = self.made.set(Arc::new(names));
        }
        return match self.made.get() {
            Some(names) => names,
            None => &NO_NAMES,
        };
    }
}

/// What a log or a failed test prints.
impl std::fmt::Debug for QueueNames {
    /// Print the list itself.
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return std::fmt::Debug::fmt(&**self, f);
    }
}

/// Two holders are equal when they read the same.
impl PartialEq for QueueNames {
    /// Compare the names.
    fn eq(
        &self,
        other: &QueueNames,
    ) -> bool {
        return **self == **other;
    }
}
