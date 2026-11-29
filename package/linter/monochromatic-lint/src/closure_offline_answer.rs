//! What:
//!  What a failed offline `cargo` answer says,
//!  and the two messages the dependency probe makes of it.
//! Why:
//!  The dependency probe and the Dylint driver's resolve probe read one answer the same way,
//!  and the verdict that follows is the difference between a skipped package and a failed run.
//!  One classifier here keeps that reading in one place,
//!  and every phrase below was captured from a real offline failure in a throwaway cargo home
//!  (`doc/cargo-offline-failure-answers-2026-11-28/`),
//!  or taken from the source line named beside it.
//!  Two cargos made those captures and each file says which:
//!  1.102.0-nightly (`ae8f06eb4 2026-11-21`) for the 2026-11-28 round
//!  and 1.102.0-nightly (`39eba940b 2026-11-27`) for the git shapes of 2026-11-29.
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
///  `:432` and `:460`,
///  whose sentence continues with the crate's name between backticks,
///  so the backtick is part of what cargo prints and of what this reads.
///  A directory named after the words alone is no sentence of cargo's.
const NO_MATCHING_PACKAGE: &str = "no matching package named `";
/// The phrase of a crate whose archive the cache does not hold,
///  built at cargo's `src/workspace/package.rs:420` and `:493`.
const FAILED_TO_DOWNLOAD: &str = "failed to download `";
/// The phrase of a requirement no version the offline copy can see satisfies,
///  built at cargo's `src/resolver/errors.rs:256` and `:340`,
///  which also puts the requirement's name in backticks after it.
const NO_MATCHING_VERSION: &str = "failed to select a version for the requirement `";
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
/// The words cargo puts before the git source it could not obtain,
///  whose rest is the url the lockfile is measured against.
///  Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/git-checkout-offline.stderr`,
///  whose eighth line reads
///  `  unable to update file:///...gitdep?rev=2a7cf9e04dfea971316a2ec9512b015eaad074b9`.
const UNUPDATED_GIT_SOURCE: &str = "unable to update ";
/// The words cargo puts in front of the version a lockfile pins
///  when the offline copy holds no such version.
///  Copied from the round's capture
///  (`doc/cargo-offline-failure-answers-2026-11-28/locked-to-a-missing-version.stderr`),
///  whose first line reads
///  ``error: failed to select a version for the requirement `libc = "^0.2"` (locked to 0.2.191)``.
const LOCKED_TO: &str = "(locked to ";
/// The number of spaces cargo indents a `Caused by:` chain by,
///  which is what tells a line cargo printed from a path or a quoted manifest line.
///  Measured on 2026-11-29 against every capture in
///  `doc/cargo-offline-failure-answers-2026-11-28/`.
const CHAIN_INDENT: &str = "  ";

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
    /// The lockfile pins no revision for the git source cargo named,
    ///  so the command cannot fetch that source without writing the lockfile it refused.
    GitSourceUnpinned,
    /// The package has no lockfile at all,
    ///  and the source is a git checkout the offline copy does not hold either.
    GitLockFileAbsent,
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
    /// The git source cargo could not obtain,
    ///  when the cause is a git checkout the offline copy lacks.
    pub(crate) git_source: Option<String>,
}

/// What:
///  Whether a line of cargo's standard error is one cargo itself printed as a cause.
/// Why:
///  A phrase is only cargo's when cargo wrote it:
///  the `error` line is cargo's own sentence,
///  and the lines of a `Caused by:` chain are indented by two spaces.
///  A `warning:` line a wrapper printed,
///  a manifest line cargo quotes,
///  and a path inside a `required by package` line are none of those,
///  so a phrase planted in one of them is no cause at all.
///  Measured 2026-11-29 against every capture in
///  `doc/cargo-offline-failure-answers-2026-11-28/`:
///  the checkout line and the lookup line both begin with two spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoCauseLine(line: string): boolean {
///   return line.startsWith('error') || line.startsWith('  ');
/// }
/// ```
fn cargo_cause_line(line: &str) -> bool {
    if line.starts_with("error") {
        return true;
    }
    return line.starts_with(CHAIN_INDENT);
}

/// What:
///  The git source cargo could not obtain,
///  read from the `unable to update` line of its answer.
/// Why:
///  The url is what the package's lockfile is measured against,
///  and no other line of the answer names it.
///  The first line that starts with cargo's words after its indentation is the one,
///  and an answer without such a line leaves nothing to measure,
///  which the caller reads as the skip it was before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unupdatedGitSource(stderr: string): string | undefined {
///   for (const line of stderr.split('\n')) {
///     const trimmed = line.trim();
///     if (trimmed.startsWith('unable to update ')) return trimmed.slice('unable to update '.length);
///   }
///   return undefined;
/// }
/// ```
fn unupdated_git_source(stderr: &str) -> Option<String> {
    for line in stderr.lines() {
        // What: the line without cargo's two-space chain indent.
        // Why: the words are what is read, and the indent is the same on every chain line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = line.trim();
        // What: the rest of the line after cargo's words, when the line holds them.
        // Why: that rest is the url, which is the whole answer this function has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = trimmed.startsWith('unable to update ') ? trimmed.slice('unable to update '.length) : undefined;
        // ```
        let rest: Option<&str> = trimmed.strip_prefix(UNUPDATED_GIT_SOURCE);
        if let Some(url) = rest {
            // What: that url as an owned `String`.
            // Why: it outlives this answer's text and travels in the cause.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return url;
            // ```
            return Some(String::from(url));
        }
    }
    // What: nothing, the `Option` variant that holds no url.
    // Why: an answer that names no source is read as it was before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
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
///  The lockfile phrases are read before the git phrases,
///  so a lockfile this command may not write is named as that
///  even when a phrase sits on the same or a later line,
///  and the git phrases are read only from a line cargo printed,
///  so a phrase in a path, a warning or a quoted manifest line is no cause.
///  A git cause carries the url its answer names,
///  which the caller measures the package's lockfile against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offlineStop(stderr: string): OfflineStop;
/// ```
pub(crate) fn offline_stop(stderr: &str) -> OfflineStop {
    let plain: String = without_ansi_escapes(stderr);
    // What: cargo's own first `error` line, without its label.
    // Why: every cause but a git checkout's is named there,
    // and the lockfile phrases are read from it first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = cargoErrorLine(plain);
    // ```
    let said: String = cargo_error_line(plain.as_str());
    // What: whether a phrase on cargo's own error line names a lockfile this command may not write.
    // Why: such a lockfile is no gap a fetch fills, whatever else the answer holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockState = said.includes('cannot create the lock file') ? 'absent'
    //   : said.includes('cannot update the lock file') ? 'stale' : undefined;
    // ```
    let cause: OfflineCause = if said.contains(LOCK_FILE_CREATE_REFUSED) {
        OfflineCause::LockFileAbsent
    } else if said.contains(LOCK_FILE_UPDATE_REFUSED) {
        OfflineCause::LockFileStale
    } else {
        OfflineCause::Other
    };
    if cause != OfflineCause::Other {
        // What: the lockfile cause, with the line that names it and no git source.
        // Why: a lockfile state is decided before any cold or git phrase is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { cause, line: said, gitSource: undefined };
        // ```
        return OfflineStop {
            cause,
            line: said,
            git_source: None,
        };
    }
    // What: the git source the answer could not obtain, when it names one.
    // Why: a git phrase without a url leaves nothing to measure a lockfile against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = unupdatedGitSource(plain);
    // ```
    let source: Option<String> = unupdated_git_source(plain.as_str());
    for line in plain.lines() {
        if !cargo_cause_line(line) {
            continue;
        }
        // What: the line without its indentation and without cargo's `error: ` label.
        // Why: the message says cargo is the speaker, so a label would say it twice,
        // which is what every other quoted line already does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stripped = withoutErrorPrefix(line.trim());
        // ```
        let stripped: String = without_error_prefix(line.trim());
        if stripped.contains(GIT_CHECKOUT_OFFLINE) || stripped.contains(GIT_LOOKUP_OFFLINE) {
            // What: the cold-cache cause, carrying the source its answer named.
            // Why: the caller turns it into a lockfile state when the lockfile pins no revision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { cause: 'missing', line: stripped, gitSource: source };
            // ```
            return OfflineStop {
                cause: OfflineCause::Missing,
                line: stripped,
                git_source: source,
            };
        }
    }
    let cold_cause: OfflineCause =
        if said.contains(NO_MATCHING_PACKAGE) || said.contains(FAILED_TO_DOWNLOAD) {
            OfflineCause::Missing
        } else if said.contains(NO_MATCHING_VERSION) {
            OfflineCause::NoVersionMatches
        } else {
            OfflineCause::Other
        };
    return OfflineStop {
        cause: cold_cause,
        line: said,
        git_source: None,
    };
}

/// What:
///  The skip message of a package whose dependencies the offline copy does not hold.
/// Why:
///  A gap a fetch fills is a prerequisite the package's own directory can complete,
///  so the message names the command,
///  and a requirement no version matches names both of its arms
///  unless cargo printed the `(locked to <version>)` words,
///  which name the cache arm alone
///  (`doc/cargo-offline-failure-answers-2026-11-28/locked-to-a-missing-version.stderr`, read 2026-11-29).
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
        // What: which of the phrase's two arms this answer is.
        // Why: the marker is cargo's own sentence about the lockfile,
        // so an answer that holds it is the cache arm alone, and its command is the fetch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cacheArm = stop.line.includes('(locked to ');
        // ```
        let cache_arm: bool = stop.line.contains(LOCKED_TO);
        if cache_arm {
            return format!(
                "no version of a dependency that satisfies the requirement is in the offline copy (`cargo metadata --offline --locked` failed), and cargo says the lockfile pins one the cache does not hold: run `cargo fetch --locked` in {directory} with network access, which this linter does not do. Cargo's line: {}",
                stop.line
            );
        }
        return format!(
            "no version of a dependency that satisfies the requirement is in the offline copy (`cargo metadata --offline --locked` failed), and cargo's answer names no locked version the cache lacks: either the requirement is newer than the lockfile or than the source it is vendored from (run `cargo update --offline` in {directory}, or re-vendor that source), or the lockfile pins a version whose archive the cache does not hold, which `cargo fetch --locked` in {directory} fills; neither of which this linter does. Cargo's line: {}",
            stop.line
        );
    }
    // What: the crate cargo could not find, when its line names one.
    // Why: `no matching package named` is the same sentence for a name no index holds and for a crate a
    // cold index has no entry for, so the message says which arm a fetch cannot fill and names the crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unfindable = stop.line.split('`')[1];
    // ```
    let mut named: String = String::new();
    if stop.line.contains(NO_MATCHING_PACKAGE) {
        // What: the text between the first backticks, which is the crate's name.
        // Why: cargo prints ``no matching package named `NAME` found``, so the odd piece is the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = stop.line.split('`');
        // const name = parts.length > 1 ? parts[1] : undefined;
        // ```
        let mut pieces = stop.line.split('`');
        let _before: Option<&str> = pieces.next();
        if let Some(name) = pieces.next() {
            // What: the sentence that names the arm a fetch cannot fill.
            // Why: a name no index holds answers before any fetch, and `cargo fetch --locked` changes nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // named = ` Cargo's line names \`${name}\`: if that name is not one any index holds, which is what a mistyped dependency reads as, no fetch ends this.`;
            // ```
            named = format!(
                " If that name is not one any index holds, which is how a mistyped dependency reads, no fetch ends this, so check the name in the manifest against the crate's published name; the line names `{name}`.",
            );
        }
    }
    return format!(
        "its dependencies are not all in the cargo cache (`cargo metadata --offline --locked` failed) and cargo names a crate, an archive or a git checkout the offline copy does not hold; run `cargo fetch --locked` in {directory} with network access, which this linter does not do.{named} Cargo's line: {}",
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
///  The commands named are the least change that makes the lockfile match the manifest:
///  `cargo metadata --offline` and `cargo fetch` write the lockfile without `--locked`
///  and keep every version it pins,
///  which `cargo update --offline` and `cargo generate-lockfile --offline` do not do
///  (`doc/cargo-offline-failure-answers-2026-11-28/README.md`,
///  "The commands the two lockfile messages name",
///  measured 2026-11-29: both moved an unrelated `libc` pin where the first two kept it).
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
            "because this package has no Cargo.lock and `--locked` forbids creating one. Create it with `cargo generate-lockfile --offline` in {directory}, which writes the lockfile and downloads nothing, and which this linter does not do"
        ),
        OfflineCause::LockFileStale => format!(
            "because Cargo.lock no longer matches Cargo.toml and `--locked` forbids updating it. Update it with `cargo metadata --offline` in {directory}, this check's own command without `--locked`, which writes the lockfile and keeps every version it already pins, and which this linter does not do"
        ),
        OfflineCause::GitSourceUnpinned => format!(
            "because Cargo.lock pins no revision for the git source this answer names and `--locked` forbids writing one. Cargo resolves before it fetches, so `cargo fetch --locked` fails with the same refusal; run `cargo fetch` in {directory} without `--locked` with network access, which writes the lockfile and then the source, and which this linter does not do"
        ),
        OfflineCause::GitLockFileAbsent => {
            format!(
                "because this package has no Cargo.lock and `--locked` forbids creating one, so the git source this answer names cannot be written into it. Create the lockfile with `cargo metadata --offline` or `cargo fetch` in {directory}, which write it without `--locked`, and which this linter does not do"
            )
        }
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
