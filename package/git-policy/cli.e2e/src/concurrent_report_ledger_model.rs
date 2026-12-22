//! What:
//!  The ledger records for scenario attempts,
//!  worktree writes and auxiliary wrapper commands.
//! Why:
//!  The ledger digest,
//!  snapshot copy and later invariant checking read the same typed fields as the TypeScript ledger-fixture module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { AttemptRecord, AuxiliaryRecord, CapturedPath, ContentState } from './ledger-fixture.ts';
//! import type { ProcessOutcome } from './process-fixture.ts';
//! ```

/// Import serialization traits for the ledger and captured content records.
/// What:
///     `Serialize` and `Deserialize` map the record fields to captured JSON names.
/// Why:
///     Fixture inputs and the Node Buffer wire shape are read through `serde`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(record); JSON.parse(text);
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// A Node Buffer wire object used by JSON fixture captures.
/// What:
///     JSON serialization of a Node `Buffer` is an object with `type: 'Buffer'`
///     and a `data` number array.
/// Why:
///     Fixture rows store captured bytes in that shape and the model reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from([0, 255]).toJSON() // { type: 'Buffer', data: [0, 255] }
/// ```
#[derive(Debug, Deserialize, Serialize)]
struct BufferWire {
    /// Literal Buffer type marker.
    #[serde(rename = "type")]
    kind: String,
    /// Unsigned byte values.
    data: Vec<u8>,
}

/// What:
///  Exact captured bytes held in a newtype so their fixture wire shape stays explicit.
/// Why:
///  The ledger digests bytes and the fixture captures Node Buffer objects,
///  which a bare `Vec<u8>` would serialize as a plain number array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes)
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapturedBytes(
    /// Exact captured bytes.
    pub Vec<u8>,
);

/// Methods for reading captured byte content.
impl CapturedBytes {
    /// What:
    ///  Borrow the exact bytes.
    /// Why:
    ///  Digest calculation and tests read the bytes without copying them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes
    /// ```
    pub fn as_slice(&self) -> &[u8] {
        return self.0.as_slice();
    }
}

/// Serialize captured bytes in the Node Buffer JSON shape.
/// What:
///     Writes `{ type: "Buffer", data: [...] }` for fixture comparisons.
/// Why:
///     The captured ledger fixture stores Buffer objects in attempt records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(bytes)
/// ```
impl Serialize for CapturedBytes {
    /// What:
    ///  Serialize the bytes as a Buffer wire object.
    /// Why:
    ///  Test snapshots compare against `JSON.stringify(Buffer)` output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { type: 'Buffer', data: [...this.bytes] };
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let wire: BufferWire = BufferWire {
            kind: String::from("Buffer"),
            data: self.0.clone(),
        };
        return wire.serialize(serializer);
    }
}

/// Deserialize captured bytes from the Node Buffer JSON shape.
/// What:
///     Reads `{ type: "Buffer", data: [...] }` and rejects another type marker.
/// Why:
///     Fixture rows carry captured buffers in that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wire = JSON.parse(text);
/// if (wire.type !== 'Buffer') throw new Error('captured bytes are a Buffer');
/// return Buffer.from(wire.data);
/// ```
impl<'de> Deserialize<'de> for CapturedBytes {
    /// What:
    ///  Decode a Buffer wire object into owned bytes.
    /// Why:
    ///  Ledger fixture inputs and snapshots need exact captured bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Buffer.from(wire.data)
    /// ```
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire: BufferWire = BufferWire::deserialize(deserializer)?;
        if wire.kind.as_str() != "Buffer" {
            return Err(serde::de::Error::custom("captured bytes are a Buffer"));
        }
        return Ok(Self(wire.data));
    }
}

/// What:
///  Path content at one point:
///  absent,
///  or present with its SHA-256 digest.
/// Why:
///  The ledger reduces captured bytes to this typed content state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContentState = { state: 'absent' } | { state: 'present'; digest: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum ContentState {
    /// The path is absent,
    /// which a deletion capture records.
    Absent,
    /// The path is present with its lowercase SHA-256 digest.
    Present {
        /// Lowercase hexadecimal SHA-256 digest of the exact bytes.
        digest: String,
    },
}

/// What:
///  Bytes one attempt captured for one selected path,
///  absent for a deletion.
/// Why:
///  Workload digests and snapshots compare the captured path names and contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedPath = { path: string; bytes?: Buffer };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CapturedPath {
    /// Repository path.
    pub path: String,
    /// Exact bytes at invocation,
    /// absent when the path did not exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<CapturedBytes>,
}

/// What:
///  How a commit attempt selects its content.
/// Why:
///  Workload digest includes mode text and later attempt checks branch on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptMode = 'amend' | 'explicit' | 'foreign' | 'index';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AttemptMode {
    /// Amending an earlier commit.
    Amend,
    /// Explicit path selection.
    Explicit,
    /// A foreign real-Git commit.
    Foreign,
    /// Index selection.
    Index,
}

/// Methods for reading the attempt mode's canonical name.
impl AttemptMode {
    /// What:
    ///  Return the lowercase mode word used in the workload digest.
    /// Why:
    ///  The canonical attempt JSON spells the mode exactly as TypeScript does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mode // 'amend' | 'explicit' | 'foreign' | 'index'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::Amend => "amend",
            Self::Explicit => "explicit",
            Self::Foreign => "foreign",
            Self::Index => "index",
        };
    }
}

/// What:
///  Settled child process outcome.
/// Why:
///  Attempt and auxiliary records keep exit code,
///  streams and duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessOutcome = { exitCode: number; signal?: string; stdout: string; stderr: string; durationMs: number };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessOutcome {
    /// Exit code,
    /// or `-1` when a signal ended the process.
    pub exit_code: f64,
    /// Terminating signal when one ended the process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
    /// Milliseconds from start to settlement.
    pub duration_ms: f64,
}

/// What:
///  A finished commit attempt recorded in the scenario ledger.
/// Why:
///  The workload digest reads its label,
///  mode,
///  selection and captures,
///  and later checks read the remaining harness facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptRecord = {
///   label: string; token: string; mode: AttemptMode; selectedPaths: readonly string[];
///   captured: readonly CapturedPath[]; startedAt: number; headBefore: string;
///   expectedBranch: string; outcome: ProcessOutcome; killed: boolean; requiresRemote: boolean;
/// };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptRecord {
    /// Unique label within the scenario.
    pub label: String,
    /// Message token identifying the attempt's commit in history.
    pub token: String,
    /// Selection mode.
    pub mode: AttemptMode,
    /// Paths a landed commit may change.
    pub selected_paths: Vec<String>,
    /// Bytes captured at invocation.
    pub captured: Vec<CapturedPath>,
    /// Monotonic harness time when the attempt started.
    pub started_at: f64,
    /// `HEAD` read immediately before the process started.
    pub head_before: String,
    /// Branch `HEAD` named at invocation.
    pub expected_branch: String,
    /// Settled process outcome.
    pub outcome: ProcessOutcome,
    /// Whether the harness killed the process group on purpose.
    pub killed: bool,
    /// Whether auto-push applies to this attempt.
    pub requires_remote: bool,
}

/// What:
///  A finished non-commit wrapper command recorded in the ledger.
/// Why:
///  Observation reads whether it must succeed and whether it is a wrapper invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AuxiliaryRecord = { label: string; outcome: ProcessOutcome; mustSucceed: boolean; wrapper: boolean };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuxiliaryRecord {
    /// Unique label within the scenario.
    pub label: String,
    /// Settled process outcome.
    pub outcome: ProcessOutcome,
    /// Whether the accepted design requires success.
    pub must_succeed: bool,
    /// Whether the command's stderr carries JSONL events.
    pub wrapper: bool,
}

/// What:
///  Current contents of a ledger in insertion order.
/// Why:
///  A snapshot owns copies of every path state,
///  staged path,
///  attempt and auxiliary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LedgerSnapshot = {
///   worktree: ReadonlyMap<string, ContentState>; staged: ReadonlySet<string>;
///   attempts: readonly AttemptRecord[]; auxiliaries: readonly AuxiliaryRecord[];
/// };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct LedgerSnapshot {
    /// Latest harness-written content per path in insertion order.
    pub worktree: Vec<(String, ContentState)>,
    /// Paths deliberately left staged in insertion order.
    pub staged: Vec<String>,
    /// Finished attempts in completion order.
    pub attempts: Vec<AttemptRecord>,
    /// Finished auxiliary commands in completion order.
    pub auxiliaries: Vec<AuxiliaryRecord>,
}
