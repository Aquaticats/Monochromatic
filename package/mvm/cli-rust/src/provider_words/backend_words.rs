//! What:
//!     Lists the backend words whose provider folders the Rust program dispatches to.
//! Why:
//!     The server answers a listing only for these providers,
//!     and a test walks every word so a new provider cannot lose its server answer.

/// The provider words in the order the dispatcher names them.
/// What:
///     `BACKEND_WORDS` lists the backend words the dispatcher in `src/answering_commands/which_backend_answers_a_command.rs` names,
///     leaving out `auto`,
///     whose folder answers only `exec`.
///     Its sibling is the dispatcher's own match,
///     which must name the same provider folders.
/// Why:
///     The dispatcher decides which listings the server answers from this one list,
///     and a test walks every word here so a new provider cannot lose its server answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKEND_WORDS = ['beam', 'gcloud', 'podman', 'aws', 'libvirt', 'hyper-v', 'utm', 'windows-sandbox'];
/// ```
pub const BACKEND_WORDS: &[&str] = &[
    "beam",
    "gcloud",
    "podman",
    "aws",
    "libvirt",
    "hyper-v",
    "utm",
    "windows-sandbox",
];
