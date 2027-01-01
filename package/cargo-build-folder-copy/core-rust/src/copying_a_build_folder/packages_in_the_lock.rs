//! What:
//!  The package names and name-version pairs a worktree's `Cargo.lock` lists.
//! Why:
//!  A filling copies no build folder of a package the lock no longer names,
//!  and none of a package version the lock no longer names;
//!  the reading of those two sets is a step of its own beside the choice of newest unit folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lock = packagesInLock(readFileSync(join(root, 'Cargo.lock'), 'utf8'));
//! ```

/// Import the sorted set the package names and pairs are kept in.
use std::collections::BTreeSet;

/// What:
///  The package names and name-version pairs the worktree's `Cargo.lock` lists.
/// Why:
///  A build folder whose package the lock no longer names cannot be reused,
///  and one whose package version the lock no longer names cannot either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockPackages = { hasLock: boolean; names: Set<string>; versions: Set<string> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LockPackages {
    /// Whether a lock was read at all;
    /// without one no package is left out by name.
    pub has_lock: bool,
    /// Every package name a `[[package]]` entry names.
    pub names: BTreeSet<String>,
    /// Every `name\0version` pair a `[[package]]` entry names.
    pub versions: BTreeSet<String>,
}

/// What:
///  The one quoted value of a `key = "value"` line.
/// Why:
///  `Cargo.lock` writes its package entries in that one line shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quotedValue = (line, key) => line.startsWith(key + ' = "') ? line.slice(key.length + 4, -1) : undefined;
/// ```
fn quoted_value(
    line: &str,
    key: &str,
) -> Option<String> {
    let rest: &str = line.strip_prefix(key)?.strip_prefix(" = \"")?;
    let end: usize = rest.find('"')?;
    return Some(String::from(&rest[..end]));
}

/// What:
///  Read the package names and name-version pairs out of a `Cargo.lock` text.
/// Why:
///  The lock is the worktree's own statement of what its build may use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packagesInLock(text: string): LockPackages;
/// ```
pub fn packages_in_lock(text: &str) -> LockPackages {
    let mut found: LockPackages = LockPackages {
        has_lock: true,
        ..LockPackages::default()
    };
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed == "[[package]]" {
            if let (Some(entry_name), Some(entry_version)) = (name.as_ref(), version.as_ref()) {
                found
                    .versions
                    .insert(format!("{entry_name}\0{entry_version}"));
            }
            name = None;
            version = None;
            continue;
        }
        if let Some(value) = quoted_value(trimmed, "name") {
            found.names.insert(value.clone());
            name = Some(value);
        } else if let Some(value) = quoted_value(trimmed, "version") {
            version = Some(value);
        }
    }
    if let (Some(entry_name), Some(entry_version)) = (name.as_ref(), version.as_ref()) {
        found
            .versions
            .insert(format!("{entry_name}\0{entry_version}"));
    }
    return found;
}
