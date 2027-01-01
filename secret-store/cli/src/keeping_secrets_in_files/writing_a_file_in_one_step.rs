//! What:
//! Replaces a file in one step.
//! Why:
//! The code lives in the package that writes start files,
//! which needs the same one-step write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { Access, rememberTheFolder, writeInOneStep } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
//! ```

/// What:
/// Who may use a file and the one-step writer.
/// Why:
/// Secrets,
/// certificates,
/// rules and start files all replace a file this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Access, rememberTheFolder, writeInOneStep } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
pub use monochromatic_putting_a_hook_into_every_shell::writing_a_file_in_one_step::{
    Access,
    remember_the_folder,
    write_in_one_step,
};
