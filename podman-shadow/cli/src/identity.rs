//! What:
//! The rule "a shadow never starts another shadow" as this crate needs it:
//! the identity text this program carries in its own ELF file,
//! the reader for that section,
//! and the launcher records that lead to another program.
//! Why:
//! This shadow stands on `PATH` under the name `podman`,
//! so the search for the real podman must pass over this program and every other copy of a shadow.
//! The three files below are copies of the parts `pnpm-shadow` uses for the same rule,
//! kept here rather than shared because the repository's shadow crates share no dependency.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { shadowBehind, identityOfOpenFile } from './identity/launcher_chain.ts';
//! ```

/// The reader for the ELF section that holds the identity text.
mod elf_section;
/// The identity text and what this program says it is.
mod identity_text;
/// The launcher records that lead from a candidate to the program it starts.
mod launcher_chain;

/// Re-exports the reader for an open file's identity section.
pub use self::elf_section::identity_of_open_file;
/// Re-exports what this program says it is,
/// for messages that name the shadow.
pub use self::identity_text::own_identity;
/// Re-exports the check that says whether a candidate is a shadow,
/// or leads to one through launcher records.
pub use self::launcher_chain::shadow_behind;
