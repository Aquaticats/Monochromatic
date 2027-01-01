//! What:
//! What the `packages` patterns say about one directory of a source tree.
//! Why:
//! A walk that lists candidate package folders opens only directories a pattern can reach.

/// What:
/// What the `packages` patterns say about one directory of a source tree.
/// Why:
/// A walk that lists candidate package folders opens only directories a pattern can reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectoryReach = { couldHoldMember: boolean; belowWildcard: boolean };
/// ```
#[derive(Debug)]
pub struct DirectoryReach {
    /// Whether a positive pattern can match this directory or one below it.
    pub could_hold_member: bool,
    /// Whether a positive pattern with `**` reaches below this directory.
    pub below_wildcard: bool,
}

/// Imports the workspace catalog whose patterns answer the question.
use super::WorkspaceCatalog;

/// What:
/// `impl WorkspaceCatalog { directory_reach }` answers what the patterns say about one directory.
/// Why:
/// A source walk needs to know which folders to open without owning the pattern grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// WorkspaceCatalog.prototype.directoryReach = function (directory: string): DirectoryReach { ... };
/// ```
impl WorkspaceCatalog {
    /// What:
    /// Whether a directory of a source tree could hold or lead to a workspace package,
    /// and whether a `**` pattern reaches below it.
    /// Why:
    /// A walk of the source opens only directories whose parts match the beginning of a positive pattern;
    /// negated patterns open nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// directoryReach(directory: string): DirectoryReach {
    ///   let couldHoldMember = false; let belowWildcard = false;
    ///   const parts = directory.split('/').filter(Boolean);
    ///   for (const p of this.#patterns) {
    ///     if (p.exclude) continue;
    ///     const take = Math.min(parts.length, p.prefixMatchers.length);
    ///     if (take > 0 && !p.prefixMatchers[take - 1].isMatch(parts.slice(0, take).join('/'))) continue;
    ///     if (p.prefixMatchers.length === 0 && !p.opensBelow) continue;
    ///     if (parts.length <= p.prefixMatchers.length || p.opensBelow) couldHoldMember = true;
    ///     if (p.opensBelow && parts.length >= p.prefixMatchers.length) belowWildcard = true;
    ///   }
    ///   return { couldHoldMember, belowWildcard };
    /// }
    /// ```
    pub fn directory_reach(
        &self,
        directory: &str,
    ) -> DirectoryReach {
        // What: the directory's parts, without empty pieces.
        // Why:  a pattern matches one part at a time.
        let parts: Vec<&str> = directory
            .split('/')
            .filter(|part| return !part.is_empty())
            .collect();
        let mut reach: DirectoryReach = DirectoryReach {
            could_hold_member: false,
            below_wildcard: false,
        };
        for pattern in &self.package_patterns {
            if pattern.exclude {
                continue;
            }
            let fixed: usize = pattern.prefix_matchers.len();
            let take: usize = std::cmp::min(parts.len(), fixed);
            if take > 0 {
                let joined: String = parts[..take].join("/");
                if !pattern.prefix_matchers[take - 1].is_match(joined.as_str()) {
                    continue;
                }
            } else if fixed > 0 && !pattern.opens_below {
                continue;
            }
            if parts.len() <= fixed || pattern.opens_below {
                reach.could_hold_member = true;
            }
            if pattern.opens_below && parts.len() >= fixed {
                reach.below_wildcard = true;
            }
        }
        return reach;
    }
}
