//! What:
//!  Boundary records for trace replay:
//!  the shape of committed changes that this path reads.
//! Why:
//!  The commit-shape miner owns log parsing,
//!  trace validation and the document format,
//!  while trace replay owns window selection,
//!  operation planning and content synthesis.
//!  This module is the one seam between them:
//!  miner records convert into these values and no replay module reads miner types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ShapeChange = { kind: 'add'|'delete'|'modify'|'rename'; path: number; from?: number; mode: 'executable'|'file'|'gitlink'|'symlink'; size: number; binary: boolean; added: number; deleted: number };
//! type CommitShape = { changes: readonly ShapeChange[] };
//! type CommitShapeTrace = { commits: readonly CommitShape[] };
//! ```

/// What:
///  The replayed kind of one trace change.
/// Why:
///  Planning checks additions and renames for staging,
///  and content synthesis branches on deletions,
///  additions and renames,
///  so the four kinds form one closed enum instead of free strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeChangeKind = 'add' | 'delete' | 'modify' | 'rename';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceReplayChangeKind {
    /// What:
    ///  The change adds a path.
    /// Why:
    ///  A first reference to an added path is seeded as an addition in window order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'add'
    /// ```
    Add,
    /// What:
    ///  The change removes a path.
    /// Why:
    ///  Content synthesis returns no bytes for a deletion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'delete'
    /// ```
    Delete,
    /// What:
    ///  The change edits an existing path.
    /// Why:
    ///  Content synthesis reads current bytes and edits them for a modification.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'modify'
    /// ```
    Modify,
    /// What:
    ///  The change renames a source path onto a destination path.
    /// Why:
    ///  Renames stage their destination and remove their source after writing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'rename'
    /// ```
    Rename,
}

/// What:
///  The Git tree entry kind recorded by one trace change.
/// Why:
///  The miner preserves modes such as gitlinks and symlinks,
///  and replay eligibility rejects everything except regular and executable files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeMode = 'executable' | 'file' | 'gitlink' | 'symlink';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceReplayShapeMode {
    /// What:
    ///  A regular executable file.
    /// Why:
    ///  Replay treats executable files as plain replayable files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'executable'
    /// ```
    Executable,
    /// What:
    ///  A regular non-executable file.
    /// Why:
    ///  Replay treats regular files as plain replayable files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'file'
    /// ```
    File,
    /// What:
    ///  A nested repository entry (Git tree mode `160000`).
    /// Why:
    ///  Replay eligibility rejects gitlinks because replay writes no nested repository.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'gitlink'
    /// ```
    Gitlink,
    /// What:
    ///  A symbolic link entry (Git tree mode `120000`).
    /// Why:
    ///  Replay eligibility rejects symlinks because replay writes plain files only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'symlink'
    /// ```
    Symlink,
}

/// What:
///  One anonymized path change from a committed trace.
/// Why:
///  Planning and content synthesis read these fields directly,
///  and the miner's own record converts into this boundary value once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeChange = Readonly<{
///   kind: ShapeChangeKind;
///   path: number;
///   from?: number;
///   mode: ShapeMode;
///   size: number;
///   binary: boolean;
///   added: number;
///   deleted: number;
/// }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceReplayShapeChange {
    /// What:
    ///  The replayed change kind.
    /// Why:
    ///  Staging,
    ///  removal and content branches all dispatch on this field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind: ShapeChangeKind;
    /// ```
    pub kind: TraceReplayChangeKind,
    /// What:
    ///  The anonymous numeric path identifier the change writes.
    /// Why:
    ///  Trace paths are derived from this ID and planning keys first references by it.
    ///  It stays a JavaScript number so number spelling matches the reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: number;
    /// ```
    pub path: f64,
    /// What:
    ///  The anonymous numeric source path identifier of a rename.
    /// Why:
    ///  A present source path adds a pre-existing seed and joins the selected commit paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from?: number;
    /// ```
    pub from: Option<f64>,
    /// What:
    ///  The Git tree entry kind.
    /// Why:
    ///  Eligibility allows only regular files and executable files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mode: ShapeMode;
    /// ```
    pub mode: TraceReplayShapeMode,
    /// What:
    ///  The blob byte size after the change,
    ///  or before it for deletions.
    /// Why:
    ///  Seeds and synthesized contents take their target size from this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// size: number;
    /// ```
    pub size: f64,
    /// What:
    ///  Whether Git treated the change as binary.
    /// Why:
    ///  A binary change synthesizes NUL-leading bytes and its seed records the binary flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// binary: boolean;
    /// ```
    pub binary: bool,
    /// What:
    ///  The number of added lines recorded by the miner.
    /// Why:
    ///  Text editing inserts at least one line and takes its bound from this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// added: number;
    /// ```
    pub added: f64,
    /// What:
    ///  The number of deleted lines recorded by the miner.
    /// Why:
    ///  Text editing removes at most this many current lines and draws the edit position after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deleted: number;
    /// ```
    pub deleted: f64,
}

/// What:
///  One anonymized commit shape from a committed trace.
/// Why:
///  A replay window is a list of these commits,
///  and each operation is planned from its ordered changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitShape = Readonly<{ changes: readonly ShapeChange[] }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceReplayCommitShape {
    /// What:
    ///  Path changes in diff order.
    /// Why:
    ///  Operation changes,
    ///  first references and selected paths all preserve this order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changes: readonly ShapeChange[];
    /// ```
    pub changes: Vec<TraceReplayShapeChange>,
}

/// What:
///  The committed trace boundary this path reads.
/// Why:
///  Window selection only needs the ordered commits;
///  document validation,
///  schema fields and provenance stay with the commit-shape miner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitShapeTrace = Readonly<{ commits: readonly CommitShape[] }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TraceReplayTrace {
    /// What:
    ///  Commits oldest first.
    /// Why:
    ///  Window selection filters this list in order and takes consecutive slices.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commits: readonly CommitShape[];
    /// ```
    pub commits: Vec<TraceReplayCommitShape>,
}
