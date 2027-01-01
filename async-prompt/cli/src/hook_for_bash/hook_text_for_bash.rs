//! What:
//! The text of the hook that bash sources at startup.
//! Why:
//! The program ships as one file and has nothing beside it to read,
//! so the hook file is copied into the program while it is built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const HOOK_TEXT_FOR_BASH = readFileSync(new URL('./hook_for_bash.bash', import.meta.url), 'utf8');
//! ```

/// What:
/// `HOOK_TEXT_FOR_BASH` is the hook file's whole text.
/// `include_str!` copies the file into the program while it is built,
/// so the running program reads no file beside the binary.
/// Why:
/// `async-prompt init bash` prints this text,
/// and keeping the hook in a `.bash` file lets an editor and `bash -n` check it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_TEXT_FOR_BASH: string = fs.readFileSync(new URL('./hook_for_bash.bash', import.meta.url), 'utf8');
/// ```
pub const HOOK_TEXT_FOR_BASH: &str = include_str!("hook_for_bash.bash");
