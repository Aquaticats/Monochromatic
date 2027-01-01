//! What:
//!  Git's reflog expiry rule,
//!  read from the repository's configuration and applied without locking a reference.
//! Why:
//!  `git reflog expire --dry-run` locks every reference it is given,
//!  dry run included
//!  (`files_reflog_expire` in Git 2.98.0's `refs/files-backend.c` calls `lock_ref_oid_basic` before it reads a log),
//!  so a removal that asked Git about every branch took a lock on references of other people's work.
//!  The rule itself is small for an object no surviving reference reaches:
//!  an entry is kept while its own time is at or after both expiry thresholds that apply to its reference,
//!  and a pattern setting counts for the first reference name it matches (`reflog_expire_options_set_refname`
//!  and `should_expire_reflog_ent` in Git 2.98.0's `reflog.c`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const settings = readExpirySettings(context, commonDir);
//! const kept = settings.keeps('refs/stash', timestamp);
//! ```

// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;` imports how a Git is started.
// Why:      Only the configuration read starts Git, and that question locks no reference.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runGit } from '../transaction/transaction_git';
// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
// What:     `use std::ffi::OsString;` imports owned operating-system text.
// Why:      A Git argument is an `OsString`, because a path or pattern may hold bytes no `String` can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string is text; an argument is bytes that need not be text.
// ```
use std::ffi::OsString;
// What:     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
// Why:      The common Git directory is lent to the configuration read, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  One `gc.<pattern>.reflogExpire` setting and its two expiry times in seconds since the epoch.
/// Why:
///  Git applies the first pattern that matches a reference name,
///  and an unset half of that pattern's pair counts as zero,
///  which never expires (`reflog.c`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PatternExpiry = { pattern: string; total: number; unreachable: number };
/// ```
struct PatternExpiry {
    /// The reference pattern Git matches with `wildmatch(..., 0)`.
    pattern: String,
    /// Entries older than this expire whatever they name.
    total: i64,
    /// Entries older than this expire when what they name is unreachable.
    unreachable: i64,
}

/// What:
///  The repository's reflog expiry settings,
///  with Git's defaults filled in.
/// Why:
///  Each reference gets its own threshold pair,
///  and the default pair is Git's 90 and 30 days
///  (`REFLOG_EXPIRE_OPTIONS_INIT` in Git 2.98.0's `reflog.h`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpirySettings = { defaultTotal: number; defaultUnreachable: number; patterns: PatternExpiry[] };
/// ```
pub(super) struct ExpirySettings {
    /// The default threshold for entries older than any expiry.
    default_total: i64,
    /// The default threshold for unreachable entries.
    default_unreachable: i64,
    /// Pattern settings in the order Git first saw them.
    patterns: Vec<PatternExpiry>,
}

impl ExpirySettings {
    /// What:
    ///  Whether Git's own expiry keeps an entry of `reference` written at `timestamp`.
    /// Why:
    ///  An object no surviving reference reaches is kept by an entry only when the entry is past neither threshold,
    ///  and a pattern's first match or the stash's never-expire rule changes the pair for that reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// settings.keeps('refs/heads/topic', 1700000000); // true while the entry is young enough
    /// ```
    pub(super) fn keeps(
        &self,
        reference: &str,
        timestamp: i64,
    ) -> bool {
        let mut total: i64 = self.default_total;
        let mut unreachable: i64 = self.default_unreachable;
        let mut matched: bool = false;
        for pattern in self.patterns.iter() {
            if wildmatch_zero(pattern.pattern.as_bytes(), reference.as_bytes()) {
                total = pattern.total;
                unreachable = pattern.unreachable;
                matched = true;
                break;
            }
        }
        if !matched && reference == "refs/stash" {
            total = 0;
            unreachable = 0;
        }
        // An object no surviving reference reaches is unreachable, so Git keeps its entry while the time is at or
        // after both thresholds (`should_expire_reflog_ent` in `reflog.c`).
        return timestamp >= total.max(unreachable);
    }
}

/// What:
///  The repository's expiry settings,
///  read with one bounded configuration question.
/// Why:
///  `git config --type=expiry-date --get-regexp` converts Git's date words with Git's own reader,
///  so no date parser and no default of the repository is guessed here,
///  and it lists only the two `gc.*reflogExpire` families.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settings = readExpirySettings(context, commonDir); // throws the reason
/// ```
pub(super) fn read_expiry_settings(
    context: &GitContext,
    common_dir: &Path,
) -> Result<ExpirySettings, String> {
    // Git's own defaults: 90 days for all entries and 30 days for unreachable ones (`reflog.h:26` and `:27`).
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| return elapsed.as_secs() as i64)
        .unwrap_or(0);
    let mut settings: ExpirySettings = ExpirySettings {
        default_total: now - 90 * 24 * 60 * 60,
        default_unreachable: now - 30 * 24 * 60 * 60,
        patterns: Vec::new(),
    };
    let arguments: Vec<OsString> = [
        OsString::from("--git-dir"),
        common_dir.as_os_str().to_os_string(),
        OsString::from("config"),
        OsString::from("--type=expiry-date"),
        OsString::from("--get-regexp"),
        OsString::from(r"^gc\..*reflogexpire(unreachable)?$"),
    ]
    .to_vec();
    let request: GitRequest = GitRequest {
        cwd: common_dir.to_path_buf(),
        arguments,
        without_prefix: true,
        ..GitRequest::default()
    };
    let output: GitOutput = match run_git(context, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "nothing proves which reflog entries outlive the worktree ({error})"
            ));
        }
    };
    if output.code != Some(0) && output.code != Some(1) {
        return Err(format!(
            "nothing proves which reflog entries outlive the worktree ({})",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    if output.code == Some(1) && !output.stdout.is_empty() {
        return Err(String::from(
            "nothing proves which reflog entries outlive the worktree",
        ));
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(' ') else {
            continue;
        };
        let Ok(timestamp) = value.trim().parse::<i64>() else {
            return Err(String::from(
                "nothing proves which reflog entries outlive the worktree, because a setting is no time",
            ));
        };
        let Some(rest) = key.strip_prefix("gc.") else {
            continue;
        };
        if rest == "reflogexpire" {
            settings.default_total = timestamp;
            continue;
        }
        if rest == "reflogexpireunreachable" {
            settings.default_unreachable = timestamp;
            continue;
        }
        let (pattern, unreachable): (&str, bool) =
            if let Some(pattern) = rest.strip_suffix(".reflogexpireunreachable") {
                (pattern, true)
            } else if let Some(pattern) = rest.strip_suffix(".reflogexpire") {
                (pattern, false)
            } else {
                continue;
            };
        let mut found: Option<usize> = None;
        for (index, one) in settings.patterns.iter().enumerate() {
            if one.pattern == pattern {
                found = Some(index);
                break;
            }
        }
        let index: usize = match found {
            Some(index) => index,
            None => {
                settings.patterns.push(PatternExpiry {
                    pattern: pattern.to_owned(),
                    total: 0,
                    unreachable: 0,
                });
                settings.patterns.len().saturating_sub(1)
            }
        };
        let entry: &mut PatternExpiry = &mut settings.patterns[index];
        if unreachable {
            entry.unreachable = timestamp;
        } else {
            entry.total = timestamp;
        }
    }
    return Ok(settings);
}

/// What:
///  Whether Git's `wildmatch(pattern, text, 0)` matches,
///  byte for byte,
///  with `*` crossing a slash.
/// Why:
///  `reflog_expire_options_set_refname` passes flags 0,
///  so Git's pathname rule is off and `*` and `?` cross `/`;
///  a pattern this does not model answers no match,
///  which keeps an entry out of the surviving names and keeps the
///  worktree rather than delete a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wildmatchZero(b'refs/heads/*', b'refs/heads/topic'); // true
/// ```
fn wildmatch_zero(
    pattern: &[u8],
    text: &[u8],
) -> bool {
    // `reach[j]` says the pattern read so far matches the first `j` bytes of text.
    let mut reach: Vec<bool> = vec![false; text.len() + 1];
    reach[0] = true;
    let mut at: usize = 0;
    while at < pattern.len() {
        let symbol: u8 = pattern[at];
        if symbol == b'*' {
            while at < pattern.len() && pattern[at] == b'*' {
                at += 1;
            }
            for j in 1..=text.len() {
                reach[j] = reach[j] || reach[j - 1];
            }
            continue;
        }
        let mut next: Vec<bool> = vec![false; text.len() + 1];
        if symbol == b'?' {
            for j in 1..=text.len() {
                next[j] = reach[j - 1];
            }
        } else if symbol == b'[' {
            let start: usize = at + 1;
            let mut end: usize = start;
            while end < pattern.len() && pattern[end] != b']' {
                end += 1;
            }
            if end >= pattern.len() {
                return false;
            }
            let mut body: &[u8] = &pattern[start..end];
            let mut negated: bool = false;
            if body
                .first()
                .is_some_and(|first| return *first == b'!' || *first == b'^')
            {
                negated = true;
                body = &body[1..];
            }
            for j in 1..=text.len() {
                let byte: u8 = text[j - 1];
                let matched: bool = body.iter().any(|one| return *one == byte);
                next[j] = reach[j - 1] && (matched != negated);
            }
            at = end;
        } else {
            let literal: u8 = if symbol == b'\\' && at + 1 < pattern.len() {
                at += 1;
                pattern[at]
            } else {
                symbol
            };
            for j in 1..=text.len() {
                next[j] = reach[j - 1] && text[j - 1] == literal;
            }
        }
        reach = next;
        at += 1;
    }
    return reach[text.len()];
}
