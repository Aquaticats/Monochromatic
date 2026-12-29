//! What:
//!  Reads the records of a copy of ignored files that did not finish,
//!  and answers whether one source worktree is still being filled by it.
//! Why:
//!  A removal's Git-work question asks whether a source is still being filled,
//!  and the answers live here so both the removal and the copying folders may name them
//!  without the two folders using each other.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_copy_unfilled_record_words.rs`:
//!   the words and bytes of one unfinished-copy record.
//! - `worktree_copy_unfilled_record_reading.rs`:
//!   reads one unfinished-copy record.
//! - `worktree_copy_unfilled_record_where_it_stands.rs`:
//!   reads the unfinished-copy records that name one worktree.
//! - `worktree_copy_source_still_being_filled.rs`:
//!   whether one source worktree is the destination of an unfinished copy,
//!   and the notice a copy prints.

pub mod worktree_copy_unfilled_record_words;

pub mod worktree_copy_unfilled_record_reading;

pub mod worktree_copy_unfilled_record_where_it_stands;

pub mod worktree_copy_source_still_being_filled;
