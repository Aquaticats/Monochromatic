//! Runs the doctor command:
//! lists the traditional hooks a repository holds and the external hooks its Git configuration defines,
//! explains a git-lfs shim apart from the other hooks,
//! notes the retired settings keys,
//! prints the file-system monitor line and the two sections that follow it,
//! and answers the exit status the hooks give it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `doctor.rs`:
//!   the report itself:
//!   the traditional hooks a repository holds,
//!   and the exit status its findings give.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_the_doctor_command_and_deciding_its_exit_status/index.ts: one `export * from './file'` per module below.
//! ```
/// `git monochromatic-git-policy-cli doctor`:
/// the traditional hooks a repository holds,
/// which are unsupported.
pub mod doctor;
