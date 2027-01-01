//! What:
//!  The suffix the kernel appends to a descriptor's target after the file is unlinked,
//!  and the target without it.
//! Why:
//!  A program reading a file the worktree no longer holds still names that file under the deleted suffix,
//!  while the directory a removal takes is the one before it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const withoutDeletedSuffix = (target) => target.replace(/ \(deleted\)$/, '');
//! ```

use std::path::Path;

/// The text the kernel appends to the target of a descriptor whose file is already unlinked.
const DELETED_SUFFIX: &str = " (deleted)";

/// What:
///  The target without the kernel's deleted suffix.
/// Why:
///  A program reading a file the worktree no longer holds still holds its descriptor,
///  and the file's directory is what a removal takes.
///  A target that is not text is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutDeletedSuffix = (target) => target.replace(/ \(deleted\)$/, '');
/// ```
pub(super) fn without_deleted_suffix(target: &Path) -> &Path {
    let Some(text) = target.to_str() else {
        return target;
    };
    return match text.strip_suffix(DELETED_SUFFIX) {
        Some(stripped) => Path::new(stripped),
        None => target,
    };
}
