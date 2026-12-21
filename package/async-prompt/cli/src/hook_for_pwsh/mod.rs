//! What:
//! Holds the hook that PowerShell sources at startup.
//! Why:
//! Each shell keeps its hook in a folder of its own,
//! so a later piece can fill PowerShell's hook without touching another shell's.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hook_text_for_pwsh.rs`:
//!   the hook file's text built into the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hook_for_pwsh/index.ts
//! export * from './hook_text_for_pwsh';
//! ```

/// The hook text for PowerShell and the file it is read from.
pub mod hook_text_for_pwsh;
