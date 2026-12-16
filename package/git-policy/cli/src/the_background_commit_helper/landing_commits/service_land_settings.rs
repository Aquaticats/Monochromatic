//! What:
//!  What a landing reads once before its first build,
//!  and hands to every attempt of its body.
//! Why:
//!  The body rebuilds a batch whose branch moved under it,
//!  and every rebuild reads these settings,
//!  so they stand in one record here rather than in the entry points.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const settings = { importFsync, plainHistory };
//! ```

/// What the landing reads once before it starts and hands to its body.
pub(crate) struct Settings<'a> {
    /// The `core.fsync` value for the one import,
    /// when the repository's own would flush a pack that is thrown away or leave a kept one unflushed.
    pub(crate) import_fsync: Option<&'a str>,
    /// Whether Git shows the history the commit objects say,
    /// so the object store may answer the checks of a commit Git built.
    pub(crate) plain_history: bool,
    /// What the landing does about a batch's side reference:
    /// writes it itself,
    /// with the mark the repository asks for beside its lock,
    /// or leaves it to Git.
    /// Why:
    ///  The reference is a name the wrapper owns,
    ///  so its write is four file-system calls,
    ///  and a Git start for it is time the person waits on for nothing
    ///  (`side_reference_written_here.rs`).
    pub(crate) side_reference: crate::the_background_commit_helper::landing_commits::side_reference_written_here::SideReferenceWritePlan,
}
