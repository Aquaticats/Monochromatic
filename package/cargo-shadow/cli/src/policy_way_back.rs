//! What:
//! The two-line way back to an older release and the local set-aside note beside a refusal.
//! Why:
//! They belong to the release-age refusal,
//! and live apart from `policy.rs` so that file stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // policy-way-back.ts
//! export function wayBackLines(lock: string, gitPath: string): string
//! export function wayBackAfterReleaseAgeFinding(releaseAgeRefused: boolean, lockPaths: string[]): string | undefined
//! export function addLocalSetAsideFailureNote(problems: string[], releaseAgeRefused: boolean): void
//! ```

/// What:
/// `pub(crate) fn way_back_lines(lock: &str, git_path: &str) -> String` is the two-line way back to an older release:
/// the lock to look into,
/// and the path to hand to `git log`,
/// which are the same text for one crate root.
/// Why:
/// A refusal prints the way back once after all findings and in the indirect `--precise` refusal,
/// in the same words and with the path the reader can copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wayBackLines = (lock: string, gitPath: string): string => `To go back ...: ${lock} ... git log -- ${gitPath} ...`;
/// ```
pub(crate) fn way_back_lines(
    lock: &str,
    git_path: &str,
) -> String {
    return format!(
        "To go back to an older release instead: CARGO_SHADOW_TRUST_BASE=<commit> cargo check\n<commit>: any commit whose {lock} does not hold it yet; \"git log -- {git_path}\" lists them."
    );
}

/// What:
/// `pub(crate) fn way_back_after_release_age_finding(release_age_refused, lock_paths) -> Option<String>` returns the two-line way back once when the release-age check refused a version,
/// and nothing otherwise.
/// Why:
/// Five young crates must print the advice once,
/// not five times,
/// and only where a local command can act on it.
/// The caller passes the policy check's own flag,
/// so no code tells a release-age finding from its text.
/// A check of every crate root of the repository prints two lines too:
/// a finding does not say whose lock holds the crate,
/// so the lines then name the locks by a pattern Git expands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wayBackAfterReleaseAgeFinding = (releaseAgeRefused: boolean, lockPaths: string[]): string | undefined => releaseAgeRefused && lockPaths.length > 0 ? (lockPaths.length === 1 ? wayBackLines(lockPaths[0], lockPaths[0]) : wayBackLines('Cargo.lock', "'*Cargo.lock'")) : undefined;
/// ```
pub(crate) fn way_back_after_release_age_finding(
    release_age_refused: bool,
    lock_paths: &[String],
) -> Option<String> {
    if !release_age_refused || lock_paths.is_empty() {
        // `None`: the present or the absent value of an `Option`.
        return None;
    }
    // What:     `match` on the slice: `[only]` is the pattern of exactly one element, `_` is every other length.
    // Why:      One root has a path to copy, and several have the pattern.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lockPaths.length === 1 ? wayBackLines(lockPaths[0], lockPaths[0]) : wayBackLines('Cargo.lock', "'*Cargo.lock'");
    // ```
    let lines: String = match lock_paths {
        [only] => way_back_lines(only.as_str(), only.as_str()),
        _ => way_back_lines(
            crate::constants::LOCKFILE_NAME,
            format!("'*{}'", crate::constants::LOCKFILE_NAME).as_str(),
        ),
    };
    // `Some(...)`: the present variant of `Option`.
    return Some(lines);
}

/// What:
/// `pub(crate) fn add_local_set_aside_failure_note(problems: &mut Vec<String>, release_age_refused: bool)` names why a local refusal could not go back when the release-age check refused a version.
/// Why:
/// The short way-back lines are for findings a local command can fix;
/// the run that already tried and failed carries the limit instead.
/// The check's own flag says a release-age finding stands,
/// never a search through the findings' text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addLocalSetAsideFailureNote = (problems: string[], releaseAgeRefused: boolean): void => { if (releaseAgeRefused) problems.push('This local install could not set the young release aside: another requirement may need it, or no older release fits the manifests.'); };
/// ```
pub(crate) fn add_local_set_aside_failure_note(
    problems: &mut Vec<String>,
    release_age_refused: bool,
) {
    if release_age_refused {
        // `.to_string()`: copies the literal into an owned `String`.
        problems.push("This local install could not set the young release aside: another requirement may need it, or no older release fits the manifests.".to_string());
    }
}
