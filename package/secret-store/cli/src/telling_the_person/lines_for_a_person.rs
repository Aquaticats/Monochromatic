//! What:
//! Writes lines for the person or for the log of the system.
//! Why:
//! The code lives in the package that writes start files,
//! which tells the person the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { remark, say } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
//! ```

/// What:
/// One line as an answer or beside it.
/// Why:
/// Every part of `secret` tells the person through these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { remark, say } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
pub use monochromatic_putting_a_hook_into_every_shell::lines_for_a_person::{
    remark,
    say,
};
