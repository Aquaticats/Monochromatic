//! Looks at Git's index lock while another program holds it and waits,
//! with the events that wake the wait,
//! the ceiling it gives up at,
//! the notices it prints,
//! and the two looks a command makes without waiting,
//! and says what each look proves.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_lock_looks.rs`:
//!   the looks at `index.lock` that do not wait and what each proves,
//!   with the sentences their lines are written in.
//! - `index_holder_wait.rs`:
//!   the wait for any program's hold on `index.lock` before a command changes the checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go/index.ts: one `export * from './file'` per module below.
//! ```
/// The looks at `index.lock` that do not wait and what each proves,
///  with the sentences their lines are written in.
pub mod index_lock_looks;

/// The wait for any program's hold on `index.lock` before a command changes the checkout.
pub mod index_holder_wait;
