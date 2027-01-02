//! What:
//!     Tells a note of a machine run by mvm's Mac starter from a Linux machine's note by its attempt folder name.
//! Why:
//!     Listing and exec reach a starter machine differently from a Linux machine UTM boots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/mac-guest-note-kind.ts: isMacStarterNote
//! ```

/// Whether a note names a machine run by mvm's own starter.
/// What:
///     `pub(crate) fn is_mac_starter_note(folder: &str) -> bool` checks whether the attempt folder's last part begins `macos-` or `windows-`.
///     Its sibling is today's `isMacStarterNote`.
/// Why:
///     Starter notes reach their guest through a lease or loopback port rather than UTM's recorded address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMacStarterNote = (note) => note.folder.slice(note.folder.lastIndexOf('/') + 1).match(/^(macos|windows)-/) !== null;
/// ```
pub(crate) fn is_mac_starter_note(folder: &str) -> bool {
    let base: &str = match folder.rfind('/') {
        Some(index) => &folder[index + 1..],
        None => folder,
    };
    return base.starts_with("macos-") || base.starts_with("windows-");
}
