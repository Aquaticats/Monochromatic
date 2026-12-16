//! The records one install of a fix's corrected files hands between its steps:
//! the correction it is given,
//! the site it prepared,
//! and what it leaves for the person.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `direct_fix_install_records.rs`:
//!   the correction an install is given,
//!   the site it prepared,
//!   and what it leaves for the person.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // the_records_a_correction_install_hands_between_its_steps/index.ts: one `export * from './file'` per module below.
//! ```
/// The correction an install is given,
///  the site it prepared,
///  and what it leaves for the person.
pub mod direct_fix_install_records;
