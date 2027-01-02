//! What:
//!     What the program found when it probed the paths a command's needs ask about.
//! Why:
//!     This folder only calculates,
//!     so the existence answer and the text of each file come in from the caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-package-needs.ts: pathExists and readFile, both replaced by arguments.
//! ```

/// What:
///     Bring in the ordered map that answers a lookup by path.
///     Its siblings are `HashMap` (faster but unordered) and a sorted list (slower lookups);
///     the map holds a few entries and prints the same way every time.
/// Why:
///     Each probed path is looked up once by its exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from 'std/collections';
/// ```
use std::collections::BTreeMap;

/// What:
///     Bring in the owned path type used to join a folder and a file name.
///     Its siblings are `std::path::Path` (borrowed) and a plain `String` joined with `/`;
///     `PathBuf` joins the way the machine's own path type does.
/// Why:
///     The paths the program probes must be built the same way the caller joins them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     What stands at one path the program asked about.
///     Its siblings would be a list of existing paths plus a map of texts;
///     one answer per path keeps the existence and the text together.
/// Why:
///     A path is either absent,
///     present without a text (a folder),
///     or present as a file whose whole text the program read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatStandsAtAPath = { kind: 'absent' } | { kind: 'present' } | { kind: 'file'; text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WhatStandsAtAPath {
    /// Nothing stands at the path.
    Absent,
    /// The path exists and is not a file whose text was read,
    /// such as a folder.
    Present,
    /// The path exists and is a file whose whole text the program read.
    File(
        /// The whole text the program read from the file.
        String,
    ),
}

/// What:
///     The answer at each path the program asked about,
///     filled in by the caller from its own probes.
/// Why:
///     The need calculation asks existence and text questions without touching a file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheDiskAnswered = Map<string, WhatStandsAtAPath>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WhatTheDiskAnswered {
    /// The answer at each path the program probed,
    /// keyed by the path text the probe list gave it.
    pub at_each_path: BTreeMap<String, WhatStandsAtAPath>,
}

/// What:
///     Answer whether a probed path exists and what text a file there holds.
/// Why:
///     The need calculation asks these two questions without touching a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answers.has(path); answers.get(path);
/// ```
impl WhatTheDiskAnswered {
    /// What:
    ///     Whether the path exists,
    ///     as today's `pathExists` answers.
    /// Why:
    ///     A package folder,
    ///     a `Cargo.toml`,
    ///     a `package.json`,
    ///     a `gradlew` or the lock file is asked for by existence alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answers.has(path) && answers.get(path) !== 'absent';
    /// ```
    pub fn exists(
        &self,
        path: &str,
    ) -> bool {
        return match self.at_each_path.get(path) {
            None => false,
            Some(WhatStandsAtAPath::Absent) => false,
            Some(WhatStandsAtAPath::Present) => true,
            Some(WhatStandsAtAPath::File(_text)) => true,
        };
    }

    /// What:
    ///     The whole text of the file at the path,
    ///     when the program read one.
    /// Why:
    ///     A `BUILD` file and the Android marker files are read for the text they mention.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const text = await readFile(path, 'utf8');
    /// ```
    pub fn file_text(
        &self,
        path: &str,
    ) -> Option<&str> {
        return match self.at_each_path.get(path) {
            Some(WhatStandsAtAPath::File(text)) => Some(text.as_str()),
            _ => None,
        };
    }
}

/// What:
///     Join path parts the way today's program joins a folder and a file name.
///     The sibling would be a plain string join with `/`,
///     which would not be the machine's separator;
///     `PathBuf::push` joins with the machine's own separator.
/// Why:
///     Every probe and every lookup must name the same path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(...parts);
/// ```
pub(crate) fn joined_path(parts: &[&str]) -> String {
    let mut path = PathBuf::new();
    for part in parts {
        path.push(part);
    }
    return path.to_string_lossy().into_owned();
}
