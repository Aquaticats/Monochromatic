//! What:
//!  The two records a coordinated forward passes around:
//!  what a forward that stays alive around Git needs,
//!  and how such a forward ended.
//! Why:
//!  `index_writer_forward.rs` runs the command,
//!  and the file that decides the pull half of it and the file that watches the second pass
//!  both name these records from their own files;
//!  the records stand in a file that imports none of those three,
//!  so the file that runs a command and the files that read what it left never use each other in a loop
//!  (`AGENTS.md` rule `LYF`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CoordinatedForward = { realGit: string; arguments: string[]; overlay: [string, string][]; identity: WorktreeIdentity; command: ResolvedCommand; environment: [string, string][]; copy?: CopyFacts };
//! type CoordinatedRun = 'not-coordinated' | { ran: number } | { killed: number } | { failed: { stderr: string; code: number } };
//! ```
