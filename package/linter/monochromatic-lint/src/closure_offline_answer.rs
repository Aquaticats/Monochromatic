//! What:
//!  What a failed offline `cargo` answer says,
//!  and the two messages the dependency probe makes of it.
//! Why:
//!  The dependency probe and the Dylint driver's resolve probe read one answer the same way,
//!  and the verdict that follows is the difference between a skipped package and a failed run.
//!  One classifier here keeps that reading in one place,
//!  and every phrase below was captured from a real offline failure in a throwaway cargo home
//!  (`doc/cargo-offline-failure-answers-2026-11-28/`),
//!  or taken from the source line named beside it at cargo 1.102.0-nightly (`ae8f06eb4`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function offlineStop(stderr: string): OfflineStop;
//! function coldMessage(stop: OfflineStop, directory: string): string;
//! function unreadableMessage(stop: OfflineStop, directory: string, status: string, stderr: string): string;
//! ```

/// What:
///  The first character that can end an ANSI control sequence,
///  `@`.
/// Why:
///  A colour code is `ESC [`,
///  its parameters,
///  and one final character in the range below,
///  which is what `ESC[1m` and `ESC[91m` end with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSI_SEQUENCE_FIRST_FINAL = '@';
/// ```
const ANSI_SEQUENCE_FIRST_FINAL: char = '\u{40}';

/// The last character that can end an ANSI control sequence,
///  `~`.
const ANSI_SEQUENCE_LAST_FINAL: char = '\u{7e}';

/// What:
///  The text with every ANSI escape sequence removed,
///  in one pass.
/// Why:
///  One pass over the characters costs what the text costs and keeps no stack,
///  which is what a linter may spend on a child's answer of any length.
///  Only the sequences a colour or a cursor movement is written with are removed:
///  `ESC [` up to its final character,
///  and any other two-character escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutAnsiEscapes(text: string): string;
/// ```
pub(crate) fn without_ansi_escapes(text: &str) -> String {
    let mut plain: String = String::with_capacity(text.len());
    let mut after_escape: bool = false;
    let mut in_sequence: bool = false;
    for character in text.chars() {
        if in_sequence {
            // What: a final character ends the sequence, and everything inside it is dropped.
            // Why: the parameters of a colour code are digits and semicolons, which no reader wants.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (c >= FIRST_FINAL && c <= LAST_FINAL) inSequence = false;
            // ```
            if (ANSI_SEQUENCE_FIRST_FINAL..=ANSI_SEQUENCE_LAST_FINAL).contains(&character) {
                in_sequence = false;
            }
            continue;
        }
        if after_escape {
            after_escape = false;
            // What: `[` opens a control sequence, and any other character ends a two-character escape.
            // Why: dropping that character is what keeps an escape's second character out of the text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // inSequence = character === '[';
            // ```
            in_sequence = character == '[';
            continue;
        }
        if character == '\u{1b}' {
            after_escape = true;
            continue;
        }
        plain.push(character);
    }
    return plain;
}

/// What:
///  The first line of a tool's standard error that names the cause.
/// Why:
///  Cargo prints progress notes such as `Locking 81 packages` before its error,
///  so the first line is not the cause;
///  the first `error` line is,
///  and the fallback is the first line that is not empty,
///  which is what a `cargo` that failed quietly leaves.
///  The line is read without its colour escapes first,
///  because a coloured `error` label stands behind two of them,
///  and a line that starts with an escape is not the first line that starts with `error`.
///  The `error: ` prefix is dropped so a message can put the words in its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoErrorLine(stderr: string): string;
/// ```
pub(crate) fn cargo_error_line(stderr: &str) -> String {
    let plain: String = without_ansi_escapes(stderr);
    let mut first: Option<&str> = None;
    for line in plain.lines() {
        if line.is_empty() {
            continue;
        }
        if line.starts_with("error") {
            return without_error_prefix(line);
        }
        if first.is_none() {
            first = Some(line);
        }
    }
    return match first {
        Some(line) => without_error_prefix(line),
        None => String::from("none"),
    };
}

/// What:
///  One line of a tool's standard error without the `error: ` label it begins with.
/// Why:
///  The caller's sentence names the tool as the speaker,
///  so the label would say it twice;
///  a line that carries no label is returned as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutErrorPrefix(line: string): string;
/// ```
fn without_error_prefix(line: &str) -> String {
    return String::from(line.strip_prefix("error: ").unwrap_or(line));
}

/// What:
///  Every line of a tool's standard error,
///  without colour escapes and without trailing spaces.
/// Why:
///  A message that quotes the whole answer drops neither the cause
///  nor the remedy the tool printed below it,
///  and cargo prints the remedy of a lockfile or a workspace state on lines after the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeAnswer(stderr: string): string;
/// ```
pub(crate) fn whole_answer(stderr: &str) -> String {
    let plain: String = without_ansi_escapes(stderr);
    let trimmed: &str = plain.trim_end();
    return if trimmed.is_empty() {
        String::from("none")
    } else {
        trimmed.to_string()
    };
}

/// The phrase of a crate the offline index holds no entry for,
///  built at cargo's `src/resolver/errors.rs:384`,
///  `:432` and `:460`.
const NO_MATCHING_PACKAGE: &str = "no matching package named";
/// The phrase of a crate whose archive the cache does not hold,
///  built at cargo's `src/workspace/package.rs:420` and `:493`.
const FAILED_TO_DOWNLOAD: &str = "failed to download `";
/// The phrase of a requirement no version the offline copy can see satisfies,
///  built at cargo's `src/resolver/errors.rs:256` and `:340`.
const NO_MATCHING_VERSION: &str = "failed to select a version for the requirement";
/// The phrase of a git checkout the offline mode refused,
///  built at cargo's `src/sources/git/source.rs:220`.
const GIT_CHECKOUT_OFFLINE: &str = "you are in the offline mode (";
/// The phrase of a git reference the offline mode cannot look up,
///  built at cargo's `src/sources/git/source.rs:211`.
const GIT_LOOKUP_OFFLINE: &str = "can't check for updates in offline mode (";
/// The phrase of a lockfile the command may not create,
///  built at cargo's `src/ops/lockfile.rs:58` to `:68`.
const LOCK_FILE_CREATE_REFUSED: &str = "cannot create the lock file";
/// The phrase of a lockfile the command may not update,
///  built at the same place as the one above.
const LOCK_FILE_UPDATE_REFUSED: &str = "cannot update the lock file";

/// What:
///  The cause a failed offline resolution names.
/// Why:
///  Five answers want three messages,
///  and one of them is no failing of the dependency at all:
///  an offline copy that lacks a crate,
///  an archive,
///  an index entry or a git checkout is a prerequisite a fetch fills,
///  while a lockfile cargo may not write and a manifest it cannot read are no such prerequisite.
///  A requirement the offline copy has no version for is its own case:
///  a fetch fills it only when the copy's index is stale,
///  and `cargo update` or a re-vendored source is what fills the other arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OfflineCause = 'missing' | 'no-version' | 'lock-absent' | 'lock-stale' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OfflineCause {
    /// Nothing offline holds the crate,
    ///  the archive,
    ///  the index entry or the git checkout.
    Missing,
    /// The offline copy holds the crate and no version that satisfies the requirement.
    NoVersionMatches,
    /// The package has no lockfile and cargo was told not to create one.
    LockFileAbsent,
    /// The lockfile no longer matches the manifest and cargo was told not to update it.
    LockFileStale,
    /// Cargo named none of those causes.
    Other,
}

/// What:
///  What a failed offline resolution named,
///  and the line that names it.
/// Why:
///  The cause decides between a skip and a check that could not be made,
///  and the line is what a message quotes:
///  the first `error` line of most answers,
///  and the checkout line of a git answer,
///  whose first line names the dependency and not the cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OfflineStop = { cause: OfflineCause; line: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct OfflineStop {
    /// Which cause cargo named.
    pub(crate) cause: OfflineCause,
    /// The line of cargo's standard error that names it.
    pub(crate) line: String,
}

/// What:
///  Which cause a failed offline resolution named,
///  read from the whole of cargo's answer.
/// Why:
///  The answer's first line is not always the cause:
///  a git dependency the offline copy has not checked out puts
///  `failed to get `gdep` as a dependency of package ...` first
///  (cargo's `src/resolver/dep_cache.rs:328`)
///  and `can't checkout from '...': you are in the offline mode (--offline)` last.
///  Every other cause is the first `error` line's own,
///  because `cargo_error_line` already skips progress notes and a `cargo` wrapper's warnings.
///  A coloured answer is read without its escapes,
///  so a `CARGO_TERM_COLOR=always` machine classifies the same as a plain one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offlineStop(stderr: string): OfflineStop;
/// ```
pub(crate) fn offline_stop(stderr: &str) -> OfflineStop {
    let plain: String = without_ansi_escapes(stderr);
    for line in plain.lines() {
        let trimmed: &str = line.trim();
        if trimmed.contains(GIT_CHECKOUT_OFFLINE) || trimmed.contains(GIT_LOOKUP_OFFLINE) {
            return OfflineStop {
                cause: OfflineCause::Missing,
                line: trimmed.to_string(),
            };
        }
    }
    let said: String = cargo_error_line(plain.as_str());
    let cause: OfflineCause = if said.contains(LOCK_FILE_CREATE_REFUSED) {
        OfflineCause::LockFileAbsent
    } else if said.contains(LOCK_FILE_UPDATE_REFUSED) {
        OfflineCause::LockFileStale
    } else if said.contains(NO_MATCHING_PACKAGE) || said.contains(FAILED_TO_DOWNLOAD) {
        OfflineCause::Missing
    } else if said.contains(NO_MATCHING_VERSION) {
        OfflineCause::NoVersionMatches
    } else {
        OfflineCause::Other
    };
    return OfflineStop {
        cause,
        line: said,
    };
}

/// What:
///  The skip message of a package whose dependencies the offline copy does not hold.
/// Why:
///  A gap a fetch fills is a prerequisite the package's own directory can complete,
///  so the message names the command,
///  and a requirement no version matches names both of its arms
///  because cargo's answer does not say which one it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coldMessage(stop: OfflineStop, directory: string): string;
/// ```
pub(crate) fn cold_message(
    stop: &OfflineStop,
    directory: &str,
) -> String {
    if stop.cause == OfflineCause::NoVersionMatches {
        return format!(
            "no version of a dependency that satisfies the requirement is in the offline copy (`cargo metadata --offline --locked` failed), and cargo's answer does not tell which of its two causes this is: either the cache lacks the version the lockfile pins (run `cargo fetch --locked` in {directory} with network access), or the requirement is newer than the lockfile or than the source it is vendored from (run `cargo update` in {directory}, or re-vendor that source), neither of which this linter does. Cargo's line: {}",
            stop.line
        );
    }
    return format!(
        "its dependencies are not all in the cargo cache (`cargo metadata --offline --locked` failed) and cargo names a crate, an archive or a git checkout the offline copy does not hold; run `cargo fetch --locked` in {directory} with network access, which this linter does not do. Cargo's line: {}",
        stop.line
    );
}

/// What:
///  The failure message of a package whose answer names a cause no fetch fills.
/// Why:
///  Each lockfile state says what the state is and which command writes the lockfile,
///  and the whole of cargo's message follows,
///  whose `help:` line is cargo's own remedy
///  (`--locked` removed,
///  `--offline` kept).
///  Every other cause quotes the whole message too,
///  so a position or a workspace remedy cargo printed below its error is not dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unreadableMessage(stop: OfflineStop, directory: string, status: string, stderr: string): string;
/// ```
pub(crate) fn unreadable_message(
    stop: &OfflineStop,
    directory: &str,
    status: &str,
    stderr: &str,
) -> String {
    let state: String = match stop.cause {
        OfflineCause::LockFileAbsent => format!(
            "because this package has no Cargo.lock and `--locked` forbids creating one. Create it with `cargo generate-lockfile --offline` in {directory}, which this linter does not do"
        ),
        OfflineCause::LockFileStale => format!(
            "because Cargo.lock no longer matches Cargo.toml and `--locked` forbids updating it. Update it with `cargo update --offline` in {directory}, or rewrite it with `cargo generate-lockfile --offline`, which this linter does not do"
        ),
        OfflineCause::Missing | OfflineCause::NoVersionMatches | OfflineCause::Other => {
            String::from(
                "and its first error line names no crate, archive or git checkout that a fetch would fill, so this is not a dependency this machine can fetch",
            )
        }
    };
    return format!(
        "`cargo metadata --offline --locked` failed ({status}) {state}. Cargo's message was:\n{}",
        whole_answer(stderr)
    );
}
