//! What:
//!  Dotted Git version comparison and replay-plumbing applicability.
//! Why:
//!  A scenario declares the oldest Git it needs and whether it requires `git merge-tree --merge-base`,
//!  so the skip matrix is a pure decision over the Git release under test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { compareVersions, replayPlumbingSkip, REPLAY_PLUMBING_GIT } from './git-version-fixture.ts';
//! ```

/// Import JavaScript whitespace trimming and number spelling.
/// What:
///     `trim_javascript_whitespace` mirrors `String.prototype.trim`,
///     and `javascript_number_to_string` mirrors `String(Number(text))`.
/// Why:
///     Version parts are parsed with JavaScript `Number`,
///     whose empty text is zero and whose invalid text becomes `NaN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim(); String(Number(part));
/// ```
use crate::seeded_random_number_text::{
    javascript_number_to_string,
};

/// What:
///  Oldest Git whose `git merge-tree` accepts `--merge-base`.
/// Why:
///  The replay plumbing scenarios are skipped above this bound and exercised below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REPLAY_PLUMBING_GIT = '2.40.0';
/// ```
pub const REPLAY_PLUMBING_GIT: &str = "2.40.0";

/// What:
///  How a scenario depends on Git's replay plumbing.
/// Why:
///  A required dependency skips older Git,
///  an absent one runs only on older Git to prove degradation,
///  and an unused one runs everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReplayPlumbingDependency = 'absent' | 'required' | 'unused';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplayPlumbingDependency {
    /// The scenario proves degradation only before replay plumbing exists.
    Absent,
    /// The scenario requires replay plumbing and skips older Git.
    Required,
    /// The scenario never loses a landing race and runs on every Git.
    Unused,
}

/// What:
///  Why a replay-plumbing dependency does or does not fit a Git release.
/// Why:
///  TypeScript returns either a skip reason or a symbol meaning the scenario runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string | typeof REPLAY_PLUMBING_FITS
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReplayPlumbingSkip {
    /// The scenario fits the Git release and runs.
    Fits,
    /// The scenario is skipped with this exact detail sentence.
    Skip(
        /// The sentence the skip prints,
        /// owned so the skip outlives the check that decided it.
        String,
    ),
}

/// What:
///  Parse one version part as JavaScript `Number` does.
/// Why:
///  `compareVersions` maps each dotted part through `Number`,
///  and empties,
///  whitespace,
///  leading zeros and non-numeric text decide skip order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = Number(part);
/// ```
pub(crate) fn javascript_number(text: &str) -> f64 {
    return monochromatic_javascript_text::parse_javascript_number(text);
}
/// What:
///  Compare dotted Git versions the way the TypeScript helper does.
/// Why:
///  The first differing component decides the result,
///  and missing right-hand components count as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compareVersions({ left, right }): number
/// ```
pub fn compare_versions(
    left: &str,
    right: &str,
) -> f64 {
    let left_parts: Vec<f64> = left.split('.').map(javascript_number).collect();
    let right_parts: Vec<f64> = right.split('.').map(javascript_number).collect();
    let mut difference: f64 = 0.0;
    for (index, part) in left_parts.iter().enumerate() {
        if difference == 0.0 {
            let other: f64 = right_parts.get(index).copied().unwrap_or(0.0);
            difference = *part - other;
        }
    }
    return difference;
}

/// What:
///  Decide whether a replay-plumbing dependency skips a Git release.
/// Why:
///  The runner checks the skip reason before creating any repository or service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replayPlumbingSkip({ replayPlumbing, gitVersion }): string | typeof REPLAY_PLUMBING_FITS
/// ```
pub fn replay_plumbing_skip(
    replay_plumbing: ReplayPlumbingDependency,
    git_version: &str,
) -> ReplayPlumbingSkip {
    let available: bool = compare_versions(git_version, REPLAY_PLUMBING_GIT) >= 0.0;
    if replay_plumbing == ReplayPlumbingDependency::Required && !available {
        return ReplayPlumbingSkip::Skip(format!(
            "requires replay plumbing (Git {REPLAY_PLUMBING_GIT})"
        ));
    }
    if replay_plumbing == ReplayPlumbingDependency::Absent && available {
        return ReplayPlumbingSkip::Skip(format!(
            "proves degradation only before Git {REPLAY_PLUMBING_GIT}"
        ));
    }
    return ReplayPlumbingSkip::Fits;
}

/// What:
///  Format a comparison result for captured-fixture comparison.
/// Why:
///  The fixture stores JavaScript `String(number)`,
///  including `NaN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(compareVersions({ left, right }))
/// ```
pub fn comparison_text(
    left: &str,
    right: &str,
) -> String {
    return javascript_number_to_string(compare_versions(left, right));
}

/// What:
///  Unit controls for version comparison and replay-plumbing skip rules.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_git_version_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_git_version_tests.rs"]
mod tests;
