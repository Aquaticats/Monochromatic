//! What:
//!  The five hooks a control sets on a publication:
//!  the two moments a control runs its own step in,
//!  and the refusals it forces in place of the two links and the three renames a publication makes.
//! Why:
//!  A test host's folders make hard links and the rename that never replaces,
//!  so both refusals a publication falls back from must be injectable;
//!  the call is skipped rather than overridden afterwards,
//!  because a link that ran would already have published the record.
//!  The hooks stand in a file of their own,
//!  which only a test build compiles,
//!  because both files that fire them are release files:
//!  a hook declared in one of those files is a use of that file,
//!  and the two files would then use each other
//!  (`AGENTS.md` rules `LYF` and `LYL`;
//!  `doc/planning/cli-git-zfs-slot-identity-store-per-slot-files-design.md`,
//!  "Two writers with two intents").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const BETWEEN_THE_BYTES_AND_THE_LINK = hookSlot<() => void>();
//! const THE_LINK_IS_ANSWERED_WITH = answerSlot<number>();
//! ```
//!
//! The hooks,
//! and the moment each one catches:
//!
//! - `BETWEEN_THE_BYTES_AND_THE_LINK`:
//!   a control may run a second publication while this one holds every byte of its staging file,
//!   and no record name yet,
//!   which is where two recorders of one slot meet.
//! - `BETWEEN_THE_PARENT_BYTES_AND_THE_RENAME`:
//!   a control may read the old parent record while the replacing writer holds its new bytes,
//!   and has not renamed yet,
//!   which is where a reader racing an adoption stands.
//! - `THE_LINK_IS_ANSWERED_WITH`:
//!   a control may answer the link with a refusal no folder on a test host gives,
//!   which forces the fallback publication and the double refusal of its arms.
//! - `THE_RENAME_IS_ANSWERED_WITH`:
//!   a control may answer the rename that never replaces with such a refusal too.
//! - `THE_REPLACING_RENAME_IS_ANSWERED_WITH`:
//!   a control may answer the adoption's replacing rename with a refusal,
//!   which is the arm that leaves the old record and removes the staging name.

thread_local! {
    /// A control may run a second publication while this one holds every byte of its staging file and no record name yet,
    /// which is where two recorders of one slot meet.
    pub(crate) static BETWEEN_THE_BYTES_AND_THE_LINK: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
    /// A control may read the old parent record while the replacing writer holds its new bytes and has not renamed yet,
    /// which is where a reader racing an adoption stands.
    pub(crate) static BETWEEN_THE_PARENT_BYTES_AND_THE_RENAME: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
    /// A control may answer the link with a refusal no folder on a test host gives,
    /// which forces the fallback publication and the double refusal of its arms.
    pub(crate) static THE_LINK_IS_ANSWERED_WITH: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
    /// A control may answer the rename that never replaces with such a refusal too.
    pub(crate) static THE_RENAME_IS_ANSWERED_WITH: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
    /// A control may answer the adoption's replacing rename with a refusal,
    /// which is the arm that leaves the old record and removes the staging name.
    pub(crate) static THE_REPLACING_RENAME_IS_ANSWERED_WITH: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}
