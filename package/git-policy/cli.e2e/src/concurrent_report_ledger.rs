//! What:
//!  Content digests,
//!  mutable scenario ledger snapshots and workload digests.
//! Why:
//!  Captured ledger cases pin the SHA-256 content states,
//!  snapshot copy semantics and canonical workload digest text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { contentOf, createLedger, workloadDigest } from './ledger-fixture.ts';
//! ```

/// Import the typed ledger records and content states.
/// What:
///     `AttemptRecord`,
/// `AuxiliaryRecord`,
/// `CapturedPath`,
/// `ContentState` and `LedgerSnapshot` are the records this module reads and produces.
/// Why:
///     Digests and snapshots operate on the explicit ledger model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord, CapturedPath, ContentState } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    CapturedBytes,
    CapturedPath,
    ContentState,
    LedgerSnapshot,
};

/// Import the wrapper's SHA-256 and lowercase hexadecimal encoder.
/// What:
///     `sha256` returns the 32 digest bytes and `hexadecimal_of_bytes` spells them as lowercase hexadecimal digits.
/// Why:
///     The owner requires standard digests through the linked wrapper library rather than a new digest implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex')
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::{
    sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256,
    text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes,
};

/// Import JavaScript-compatible JSON quoting and array writing.
/// What:
///     `quote` escapes one string and `string_array` writes an array of strings with `JSON.stringify` bytes.
/// Why:
///     The workload digest hashes the exact canonical JSON text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(text); JSON.stringify(items)
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::{
    quote,
    string_array,
};

/// Import UTF-16 string ordering for the canonical attempt sort.
/// What:
///     `js_order` orders strings by UTF-16 code units.
/// Why:
///     The captured digest cases use ASCII labels where this equals the TypeScript locale sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (left: string, right: string) => left.localeCompare(right)
/// ```
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order;

/// What:
///  A mutable per-scenario workload ledger.
/// Why:
///  Workload steps record worktree writes,
///  staging,
///  attempts and auxiliaries,
///  and snapshots return independent copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkloadLedger = { recordWorktree; recordStaged; addAttempt; addAuxiliary; snapshot };
/// ```
#[derive(Debug, Default)]
pub struct WorkloadLedger {
    /// Latest harness-written content per path in insertion order.
    worktree: Vec<(String, ContentState)>,
    /// Paths deliberately left staged in insertion order.
    staged: Vec<String>,
    /// Finished attempts in completion order.
    attempts: Vec<AttemptRecord>,
    /// Finished auxiliary commands in completion order.
    auxiliaries: Vec<AuxiliaryRecord>,
}

/// Methods that update and copy a workload ledger.
impl WorkloadLedger {
    /// What:
    ///  Record the harness's latest worktree write or deletion for a path.
    /// Why:
    ///  Later observation compares the repository against the last intent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worktree.set(entry.path, contentOf(entry.bytes));
    /// ```
    pub fn record_worktree(
        &mut self,
        entry: &CapturedPath,
    ) {
        let content: ContentState = content_of(entry.bytes.as_ref().map(CapturedBytes::as_slice));
        for item in &mut self.worktree {
            if item.0.as_str() == entry.path.as_str() {
                item.1 = content;
                return;
            }
        }
        let path: String = entry.path.clone();
        self.worktree.push((path, content));
    }

    /// What:
    ///  Mark or clear a path the harness deliberately left staged.
    /// Why:
    ///  Observation must tell harness staging from unexpected staged content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (entry.staged) staged.add(entry.path); else staged.delete(entry.path);
    /// ```
    pub fn record_staged(
        &mut self,
        path: &str,
        staged: bool,
    ) {
        let mut position: Option<usize> = None;
        for (index, name) in self.staged.iter().enumerate() {
            if name.as_str() == path {
                position = Some(index);
                break;
            }
        }
        if staged {
            if position.is_none() {
                self.staged.push(String::from(path));
            }
            return;
        }
        if let Some(index) = position {
            let _removed: String = self.staged.remove(index);
        }
    }

    /// What:
    ///  Add a finished commit attempt in completion order.
    /// Why:
    ///  Observation and reports keep attempts in the order they finished.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempts.push(record);
    /// ```
    pub fn add_attempt(
        &mut self,
        record: AttemptRecord,
    ) {
        self.attempts.push(record);
    }

    /// What:
    ///  Add a finished auxiliary command in completion order.
    /// Why:
    ///  Observation reads auxiliary outcomes after attempts finish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// auxiliaries.push(record);
    /// ```
    pub fn add_auxiliary(
        &mut self,
        record: AuxiliaryRecord,
    ) {
        self.auxiliaries.push(record);
    }

    /// What:
    ///  Return an independent copy of the ledger's current contents.
    /// Why:
    ///  Later ledger updates must not change a snapshot already handed out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { worktree: new Map(worktree), staged: new Set(staged), attempts: [...attempts], auxiliaries: [...auxiliaries] };
    /// ```
    pub fn snapshot(&self) -> LedgerSnapshot {
        return LedgerSnapshot {
            worktree: self.worktree.clone(),
            staged: self.staged.clone(),
            attempts: self.attempts.clone(),
            auxiliaries: self.auxiliaries.clone(),
        };
    }
}

/// What:
///  Create an empty workload ledger.
/// Why:
///  Scenario runners start one ledger from an empty state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createLedger(): WorkloadLedger
/// ```
pub fn create_ledger() -> WorkloadLedger {
    return WorkloadLedger::default();
}

/// What:
///  Convert optional bytes to a content state with a SHA-256 digest.
/// Why:
///  Absent bytes stand for a deletion and present bytes reduce to their digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// contentOf(bytes?): ContentState
/// ```
pub fn content_of(bytes: Option<&[u8]>) -> ContentState {
    let Some(exact) = bytes else {
        return ContentState::Absent;
    };
    let digest_bytes: [u8; 32] = sha256(exact);
    let digest: String = hexadecimal_of_bytes(&digest_bytes);
    return ContentState::Present {
        digest,
    };
}

/// What:
///  Write one content state as the exact canonical JSON TypeScript stringifies.
/// Why:
///  The workload digest includes each captured path pair in this field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(contentOf(bytes))
/// ```
fn content_state_json(state: &ContentState) -> String {
    return match state {
        ContentState::Absent => String::from("{\"state\":\"absent\"}"),
        ContentState::Present {
            digest,
        } => {
            format!("{{\"state\":\"present\",\"digest\":{}}}", quote(digest))
        }
    };
}

/// What:
///  Build one attempt's canonical workload description.
/// Why:
///  The digest includes label,
///  mode,
///  selected paths and captured path contents
///  and excludes completion order and timing facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify([attempt.label, attempt.mode, attempt.selectedPaths, attempt.captured.map(c => [c.path, contentOf(c.bytes)])])
/// ```
fn canonical_attempt_text(attempt: &AttemptRecord) -> String {
    let mut captured_parts: Vec<String> = Vec::new();
    for captured in &attempt.captured {
        let state: ContentState = content_of(captured.bytes.as_ref().map(CapturedBytes::as_slice));
        captured_parts.push(format!(
            "[{},{}]",
            quote(captured.path.as_str()),
            content_state_json(&state)
        ));
    }
    let mut captured_array: String = String::from("[");
    captured_array.push_str(captured_parts.join(",").as_str());
    captured_array.push(']');
    return format!(
        "[{},{},{},{}]",
        quote(attempt.label.as_str()),
        quote(attempt.mode.as_str()),
        string_array(&attempt.selected_paths),
        captured_array
    );
}

/// What:
///  Order two canonical attempt descriptions by UTF-16 code units.
/// Why:
///  The captured digest cases use ASCII labels where this equals the TypeScript sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (left: string, right: string) => left.localeCompare(right)
/// ```
fn canonical_order<Name: AsRef<str>>(
    left: &Name,
    right: &Name,
) -> std::cmp::Ordering {
    return js_order(left.as_ref(), right.as_ref());
}

/// What:
///  SHA-256 digest of a scenario's canonical workload description.
/// Why:
///  Equal digests across runs of one seed show the workload replayed exactly,
///  independent of completion order and timing facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workloadDigest(attempts): string
/// ```
pub fn workload_digest(attempts: &[AttemptRecord]) -> String {
    let mut canonical: Vec<String> = Vec::new();
    for attempt in attempts {
        canonical.push(canonical_attempt_text(attempt));
    }
    canonical.sort_by(canonical_order);
    let joined: String = canonical.join("\n");
    let digest_bytes: [u8; 32] = sha256(joined.as_bytes());
    return hexadecimal_of_bytes(&digest_bytes);
}

/// What:
///  Unit controls for the ledger digests and captured ledger cases.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_report_ledger_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_report_ledger_tests.rs"]
mod tests;
