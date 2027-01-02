//! Editord-compatible smart-case filename filtering,
//!  independent of content-regex semantics.

/// Matching uses project-relative names;
///  absolute root text must not create a filename hit.
use std::path::Path;

/// What:
///  The four positions a filename match can hold in the result order,
///  from the strongest (an exact file name) down to a match only in its folders.
///  `PathMatchRank` is a four-case enum;
///  its siblings in other code are lists of strings or integers,
///  which cannot stop a fifth accidental category from compiling.
/// Why:
///  The result order puts the best filename match first,
///  and this ordered enum makes that order total and explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathMatchRank = 'exact-name' | 'name-prefix' | 'name-contains' | 'path-contains';
/// const rankOrder = ['exact-name', 'name-prefix', 'name-contains', 'path-contains'] as const;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PathMatchRank {
    /// What:
    ///  The file name equals the query exactly.
    /// Why:
    ///  A file typed by its own name must appear before longer names that merely share its prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const exactName = 0;
    /// ```
    ExactName,
    /// What:
    ///  The file name starts with the query.
    /// Why:
    ///  A typed beginning of a file name is a stronger intent than a match in its middle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const namePrefix = 1;
    /// ```
    NamePrefix,
    /// What:
    ///  The file name contains the query but does not start with it.
    /// Why:
    ///  A name match still beats a query that only appears in its folder path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const nameContains = 2;
    /// ```
    NameContains,
    /// What:
    ///  Only the folders in the project-relative path contain the query.
    /// Why:
    ///  Path-only matches remain useful but rank below every file name match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pathContains = 3;
    /// ```
    PathContains,
}

/// Immutable normalized query avoids repeating its lowercase conversion for every candidate.
#[derive(Clone, Debug)]
pub struct PathQuery {
    /// Preserve case whenever lowercasing changes the user's query.
    case_sensitive: bool,
    /// Original or lowercased substring according to the smart-case rule.
    needle: String,
}

/// Path queries are literal substrings,
///  not regular expressions or fuzzy patterns.
impl PathQuery {
    /// Keep the same uppercase-detection rule used by editord's filename search.
    pub fn new(query: &str) -> Self {
        let lowered = query.to_lowercase();
        let case_sensitive = lowered != query;
        // to_string owns the original query only when the lowercase copy cannot be used.
        let needle = if case_sensitive {
            query.to_string()
        } else {
            lowered
        };
        return Self {
            case_sensitive,
            needle,
        };
    }

    /// Rank a project-relative native path when it matches,
    ///  or return None when no part of the path contains the query.
    pub fn rank(
        &self,
        relative: &Path,
    ) -> Option<PathMatchRank> {
        // Conversion is only a matching/display view; result activation retains the original native bytes.
        let candidate = relative.to_string_lossy().to_string();
        let name = relative
            .file_name()
            .map(|part| part.to_string_lossy().to_string())
            .unwrap_or_default();
        // What: `match` lowers both strings for smart-case matching and keeps them as they are otherwise.
        // Why: Every category uses the same case rule as the old substring test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [candidate, name] = query.caseSensitive ? [candidate, name] : [candidate.toLowerCase(), name.toLowerCase()];
        // ```
        let (candidate, name) = if self.case_sensitive {
            (candidate, name)
        } else {
            (candidate.to_lowercase(), name.to_lowercase())
        };
        if !candidate.contains(&self.needle) {
            return None;
        }
        if name == self.needle {
            return Some(PathMatchRank::ExactName);
        }
        if name.starts_with(&self.needle) {
            return Some(PathMatchRank::NamePrefix);
        }
        if name.contains(&self.needle) {
            return Some(PathMatchRank::NameContains);
        }
        return Some(PathMatchRank::PathContains);
    }

    /// Test a project-relative native path without changing the path identity stored in the result.
    pub fn matches(
        &self,
        relative: &Path,
    ) -> bool {
        return self.rank(relative).is_some();
    }
}
