//! What:
//!  Readers for the service's kept-reference recovery lines.
//! Why:
//!  The recovered identity comes from the service's own standard error,
//!  independently of the final kept reference or pruning record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseKeptRecoveryLog and recoveredKeptReferenceIdentities
//! // from './scenario-kept-reference-fixture.ts'
//! ```

/// Import the shared JavaScript whitespace trim helper.
/// What:
///     `trim_javascript` removes the exact set of code points ECMAScript `String.trim`
///     removes,
/// unlike Rust's `str::trim`.
/// Why:
///     The service lines are trimmed with JavaScript rules in the TypeScript reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim()
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// Import the recovered input record and result types.
/// What:
///     `RecoveredKeptIdentityInput` carries the branch-move flag and service log,
///     `KeptRecoveryEntry` is one parsed line and `SideReference` is its tuple form.
/// Why:
///     The reader and tuple conversion use these shared records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptRecoveryEntry, RecoveredKeptIdentityInput, SideReference } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_types::{
    KeptRecoveryEntry,
    RecoveredKeptIdentityInput,
    SideReference,
};

/// What:
///  The three successful keep-line shapes the service writes,
///  each as the marker before the commit and the marker after it.
/// Why:
///  The TypeScript reader tries these exact marker pairs in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shapes = [
///   { before: ': the commit ', after: ' of a batch that did not land is kept at ' },
///   { before: ' is not on its branch, so its commit ', after: ' is kept at ' },
///   { before: ' is not on its branch, and its commit ', after: ' is already kept at ' },
/// ] as const;
/// ```
const KEEP_LINE_SHAPES: [(&str, &str); 3] = [
    (
        ": the commit ",
        " of a batch that did not land is kept at ",
    ),
    (" is not on its branch, so its commit ", " is kept at "),
    (
        " is not on its branch, and its commit ",
        " is already kept at ",
    ),
];

/// What:
///  The kept reference and commit one service line says the recovery kept.
/// Why:
///  Each line yields at most one entry and only the first matching shape counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recoveryEntriesOf(line: string): readonly KeptRecoveryEntry[] { ... }
/// ```
fn recovery_entry_of(line: &str) -> Option<KeptRecoveryEntry> {
    // What: Try each keep-line shape in TypeScript order.
    // Why: Shape order decides which markers split the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const { before, after } of shapes) { ... }
    // ```
    for (before, after) in KEEP_LINE_SHAPES {
        // What: Locate the marker before the commit.
        // Why: A line without it does not match this shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const beforeAt = line.indexOf(before);
        // ```
        let Some(before_at) = line.find(before) else {
            continue;
        };
        // What: Compute the byte position after the opening marker.
        // Why: The commit text starts there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const beforeEnd = beforeAt + before.length;
        // ```
        let before_end: usize = before_at + before.len();
        // What: Locate the marker after the commit starting at that position.
        // Why: Markers before the commit end cannot close this line's commit text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const afterAt = line.indexOf(after, beforeEnd);
        // ```
        let Some(after_offset) = line[before_end..].find(after) else {
            continue;
        };
        // What: Convert the relative marker offset into a line position.
        // Why: The commit token ends at that position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const afterAt = beforeEnd + afterOffset;
        // ```
        let after_at: usize = before_end + after_offset;
        // What: Take the trimmed commit token between the markers.
        // Why: The service prints the commit with optional whitespace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const commit = line.slice(beforeEnd, afterAt).trim();
        // ```
        let commit: &str = trim_javascript(&line[before_end..after_at]);
        // What: Compute where the reference text starts after the second marker.
        // Why: The reference token is the first space-separated word there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const referenceStart = afterAt + after.length;
        // ```
        let reference_start: usize = after_at + after.len();
        // What: Trim the rest of the line after the second marker.
        // Why: The service may append timing fields after the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const referenceText = line.slice(referenceStart).trim();
        // ```
        let reference_text: &str = trim_javascript(&line[reference_start..]);
        // What: Take the first space-separated word as the reference name.
        // Why: Trailing fields such as `at_ms=1` are not part of the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [reference = ''] = referenceText.split(' ');
        // ```
        let reference: &str = reference_text.split(' ').next().unwrap_or_default();
        // What: Reject an empty commit or reference match without trying later shapes.
        // Why: The TypeScript reader returns an empty list at this point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (commit === '' || reference === '') return [];
        // ```
        if commit.is_empty() || reference.is_empty() {
            return None;
        }
        // What: Return the parsed entry for the first matching shape.
        // Why: One service line names at most one kept reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [{ reference, commit }];
        // ```
        return Some(KeptRecoveryEntry {
            reference: reference.to_owned(),
            commit: commit.to_owned(),
        });
    }
    // What: Return no entry when no shape matched.
    // Why: Failure lines and unrelated service lines are not recovery evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [];
    // ```
    return None;
}

/// What:
///  Read the kept reference and commit from the service's own recovery lines.
/// Why:
///  The scenario reads every keep line in log order without consulting end state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseKeptRecoveryLog(serviceLog: string): readonly KeptRecoveryEntry[] {
///   const entries = [];
///   for (const line of serviceLog.split('\n')) {
///     if (line === '') continue;
///     entries.push(...recoveryEntriesOf(line));
///   }
///   return entries;
/// }
/// ```
pub fn parse_kept_recovery_log(service_log: &str) -> Vec<KeptRecoveryEntry> {
    // What: Start an empty list of recovered entries.
    // Why: Entries are returned in the order the service wrote them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: KeptRecoveryEntry[] = [];
    // ```
    let mut entries: Vec<KeptRecoveryEntry> = Vec::new();
    // What: Visit each line of the service's standard error.
    // Why: Empty lines carry no recovery evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of serviceLog.split('\n')) { ... }
    // ```
    for line in service_log.split('\n') {
        // What: Skip an empty line.
        // Why: A trailing newline and blank lines produce no entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line === '') continue;
        // ```
        if line.is_empty() {
            continue;
        }
        // What: Parse this line for one keep entry.
        // Why: A non-keep line contributes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push(...recoveryEntriesOf(line));
        // ```
        if let Some(entry) = recovery_entry_of(line) {
            entries.push(entry);
        }
    }
    // What: Return the collected entries.
    // Why: Callers read the recovered identity from this ordered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries;
    // ```
    return entries;
}

/// What:
///  The reference and commit the recovery kept,
///  as `name object` pairs,
///  read from the service's own log.
/// Why:
///  A kill after the branch move keeps nothing,
///  while a kill before it yields the identity the service reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recoveredKeptReferenceIdentities({ beforeTheBranchMoved, serviceLog }) {
///   if (!beforeTheBranchMoved) return [];
///   return parseKeptRecoveryLog(serviceLog).map(entry => [entry.reference, entry.commit]);
/// }
/// ```
pub fn recovered_kept_reference_identities(
    input: &RecoveredKeptIdentityInput,
) -> Vec<SideReference> {
    // What: Return no identities when the kill came after the branch moved.
    // Why: A batch whose branch already moved has its commit on the branch and keeps nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!beforeTheBranchMoved) return [];
    // ```
    if !input.before_the_branch_moved {
        return Vec::new();
    }
    // What: Parse every keep line into entries.
    // Why: Each entry supplies one recovered reference and commit pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = parseKeptRecoveryLog(serviceLog);
    // ```
    let entries: Vec<KeptRecoveryEntry> =
        parse_kept_recovery_log(input.service_log.as_str());
    // What: Start an empty list of reference pairs.
    // Why: Pairs are returned in log order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs: SideReference[] = [];
    // ```
    let mut pairs: Vec<SideReference> = Vec::new();
    // What: Convert each entry to its name and commit pair.
    // Why: Git reads and fixtures use the two-part reference shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) pairs.push([entry.reference, entry.commit]);
    // ```
    for entry in entries {
        pairs.push((entry.reference, entry.commit));
    }
    // What: Return the recovered pairs.
    // Why: The caller reads each named commit from the repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pairs;
    // ```
    return pairs;
}
