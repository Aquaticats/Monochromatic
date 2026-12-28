//! What:
//!  The refusal of `git worktree move` for a slot a managed clone is bound to,
//!  mounted or not.
//! Why:
//!  Plan step 12 builds the refusal as a function the wrapper's `worktree move` handling will call
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 12;
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees").
//!  The kernel's own `Device or resource busy` covers only a mounted clone,
//!  so an unmounted slot needs the wrapper's refusal,
//!  and the guest arm shows both arms on a real pool.
//!  The decision lives in `managed_move_refusal.rs`;
//!  this folder is separate from `worktree_clone_slot_state` because the wiring step calls it from the command path,
//!  which reads no report,
//!  and because the refusal reads only the binding record.
//!  Every forwarded `git worktree move` reaches it
//!  (`what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_zfs_slot_commands.rs`,
//!  `move_refusal_of`).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `binding_words.rs`:
//!   the header,
//!   the eight phases,
//!   the seven settle reasons,
//!   the three request forms and the keys' order.
//!
//! - `registration_gitdir.rs`:
//!   the path one registration's `gitdir` file names.
//!
//! - `binding_bound.rs`:
//!   the byte bounds computed from the kernel limits they rest on.
//!
//! - `binding_encoding.rs`:
//!   the four encodings a record writes.
//!
//! - `binding_field_set.rs`:
//!   the fields one binding parse has read so far,
//!   each still optional until the whole record answers.
//!
//! - `binding_inventory.rs`:
//!   the two inventories' grammar and reading.
//!
//! - `binding_record.rs`:
//!   the binding's fields,
//!   which phase proves each,
//!   and its bytes.
//!
//! - `dataset_guid_reads.rs`:
//!   the pool read the mounted arm compares a record's `cloneGuid=` with.
//!
//! - `lexical_path_resolution.rs`:
//!   one path with `.` and `..` resolved,
//!   and nothing read from the filesystem.
//!
//! - `lock_words.rs`:
//!   the lock's sentence and the comparison that proves it the wrapper's.
//!
//! - `lock_installation.rs`:
//!   the exclusive write that puts a lost lock back,
//!   and the one line it prints.
//!
//! - `reading_a_bounded_file.rs`:
//!   the bounded,
//!   no-follow read of a small file,
//!   and the causes its refusal names.
//!
//! - `lock_and_pointer_readings.rs`:
//!   one registration's `locked` and one slot's `.git`,
//!   each with its own bound.
//!
//! - `registration_finder.rs`:
//!   Git's sanitiser,
//!   the candidate names and the rows a kill leaves.
//!
//! - `lock_state.rs`:
//!   the states S1 to S9,
//!   and the classes a caller acts on.
//!
//! - `lock_state_words.rs`:
//!   the sentence each state prints.
//!
//! - `record_refusal.rs`:
//!   why bytes are not a record,
//!   and the sentence a person reads.
//!
//! - `binding_field_set_line.rs`:
//!   one line's key and value recorded into those fields,
//!   or the value the field cannot hold.
//!
//! - `binding_field_set_record.rs`:
//!   the record the fields describe,
//!   and the check that every field its phase needs is present.
//!
//! - `binding_inventory_parse.rs`:
//!   reading one inventory's bytes as the file its name says it is.
//!
//! - `binding_parse.rs`:
//!   reading one binding's bytes,
//!   field by field and in order.
//!
//! - `the_worktrees_folder_under_the_checkout.rs`:
//!   the names of the wrapper's worktrees folder below the checkout.
//!
//! - `registration_home.rs`:
//!   the folder,
//!   the four name forms and the plan folder.
//!
//! - `leave_out_list_names.rs`:
//!   the name scheme and removal of the leave-out lists kept beside a slot's binding.
//!
//! - `add_state_commands.rs`:
//!   the command each state names.
//!
//! - `binding_record_fields.rs`:
//!   a record's field lines,
//!   whatever phase the record stands at,
//!   and the refusals they owe.
//!
//! - `plan_record_fields_read.rs`:
//!   the fields one plan's text records for the add's stop,
//!   and whether its bytes name the clone.
//!
//! - `plan_file_read.rs`:
//!   one plan file's bytes read from the open file whose kind,
//!   owner and size were checked,
//!   and the control's step beside that read.
//!
//! - `plan_folder_read.rs`:
//!   the plan that names the add's clone,
//!   and the fields its stop reads.
//!
//! - `record_publication.rs`:
//!   the flushed replacing write,
//!   the write-once inventories and the reading that refuses a foreign file.
//!
//! - `given_up_clone_records.rs`:
//!   where the records of a clone an add gave up are kept,
//!   and whether a dataset is one of those clones.
//!
//! - `settling_clone_notices.rs`:
//!   the notice the commit service leaves for a clone it could not settle,
//!   and the marker that keeps it said once.
//!
//! - `whether_the_recorded_worktree_is_gone.rs`:
//!   whether the slot folder and registration a record names are both gone.
//!
//! - `recorded_lock_facts.rs`:
//!   the facts a lock's proof needs,
//!   read from a record whatever its phase or refusal.
//!
//! - `clone_destruction_proof.rs`:
//!   the proof that the recorded clone is gone,
//!   as a value no caller can write.
//!
//! - `lock_release.rs`:
//!   the release,
//!   open only to a caller holding that proof.
//!
//! - `registration_proof_two_facts_refusals.rs`:
//!   which fact of the two-fact proof differed,
//!   and the sentence each answers.
//!
//! - `registration_removals.rs`:
//!   the removals below held descriptors,
//!   the names one run works from,
//!   why a run stopped,
//!   and the `modules` folder a submodule's own repository stands in,
//!   which a run with no force keeps.
//!
//! - `registration_recipe.rs`:
//!   the eight steps in their order,
//!   the one lock completion,
//!   and the question the folder above asks before the first step.
//!
//! - `registration_resume.rs`:
//!   what the resume does with each row and with a listing that holds none.
//!
//! - `slot_state_mounts.rs`:
//!   the mount table's rows,
//!   the slot's own mount,
//!   and where the clone dataset is mounted.
//!
//! - `registration_proof_two_facts.rs`:
//!   the proof of a registration that needs no pointer.
//!
//! - `registration_entry_reading.rs`:
//!   one `worktrees/<name>` entry as the finder's facts.
//!
//! - `registration_finding.rs`:
//!   the walk of a slot's candidate names,
//!   and the entry that attributes itself.
//!
//! - `lock_classification.rs`:
//!   the one order `doctor` and the removal share.
//!
//! - `slot_state_readings.rs`:
//!   the binding record's reading,
//!   the removal plan's reading,
//!   the clone's intent facts,
//!   and the one value the classification and the report share.
//!
//! - `clone_creation_proof.rs`:
//!   the marker and registration that prove a particular completed clone add.
//!
//! - `mount_check_before_a_service_writes.rs`:
//!   whether a service write into a worktree may run or waits for its clone's mount.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { refuseMoveOfABoundSlot } from '@monochromatic-dev/git-policy-cli/worktree-clone-move-refusal';
//! ```

pub mod registration_gitdir;

pub mod add_state_commands;

pub mod binding_bound;

pub mod binding_encoding;

pub mod binding_field_set;

pub mod binding_field_set_line;

pub mod binding_field_set_record;

pub mod binding_inventory;

pub mod binding_inventory_parse;

pub mod binding_parse;

pub mod binding_record;

pub mod binding_words;

pub mod lock_words;

pub(crate) mod plan_record_fields_read;

pub(crate) mod plan_file_read;

pub mod plan_folder_read;

pub mod record_publication;

/// Where the records of a clone an add gave up are kept.
pub(crate) mod given_up_clone_records;

/// The notice the commit service leaves for a clone it could not settle.
pub mod settling_clone_notices;

/// Whether the slot folder and registration a record names are both gone.
pub mod whether_the_recorded_worktree_is_gone;

pub mod record_refusal;

pub mod registration_finder;

pub mod the_worktrees_folder_under_the_checkout;

pub mod registration_home;

pub mod leave_out_list_names;

pub mod registration_recipe;

pub mod registration_removals;

pub mod registration_resume;

pub use add_state_commands::{
    ClonePresence,
    NextCommand,
    PlanHeadWord,
    StateFacts,
    THE_REMOVALS_WORDS,
    command_for,
};

pub use binding_bound::{
    BINDING_MAXIMUM_BYTES,
    BINDING_MAXIMUM_LINE_BYTES,
    INVENTORY_ENTRY_LINE_MAXIMUM_BYTES,
    INVENTORY_FIXED_BYTES,
};

pub use binding_encoding::{
    FolderIdentity,
    Request,
    bytes_as_hexadecimal,
    path_as_hexadecimal,
};

pub use binding_inventory::{
    EntryKind,
    InventoryEntry,
    InventoryKind,
    InventoryRecord,
};

pub use binding_inventory_parse::parse_inventory;

pub use binding_parse::{
    parse_binding,
    slot_hexadecimal,
};

pub use binding_record::{
    BindingRecord,
    required_keys_for,
};

pub use binding_words::{
    BINDING_HEADER,
    BINDING_KEYS_IN_ORDER,
    INVENTORY_HEADER,
    Phase,
    RequestForm,
    SettleReason,
};

pub use lock_words::{
    LOCK_WORDS_MAXIMUM_BYTES,
    LOCK_WORDS_PREFIX,
    LOCK_WORDS_SUFFIX,
    LockStanding,
    lock_file_bytes,
    lock_standing_of,
    lock_words,
};

pub use plan_folder_read::{
    APlanThatNamesTheClone,
    PlanUnreadable,
    is_canonical_guid_name,
    the_plan_naming_the_clone,
};

pub use record_publication::{
    RecordRefusalAtTheFile,
    publish_inventory,
    read_binding,
    read_inventory,
    write_binding,
};

pub use record_refusal::RecordRefusal;

pub use registration_finder::{
    EntryFacts,
    EntryRow,
    candidate_names,
    git_sanitized_name,
};

pub use registration_home::{
    BINDING_SUFFIX,
    CLONE_INVENTORY_SUFFIX,
    GRAMMAR_VERSION_FOLDER,
    ORIGIN_INVENTORY_SUFFIX,
    RecordKind,
    RecordName,
    WORKTREE_CLONES_FOLDER,
    binding_name,
    claim_prefix,
    clone_inventory_name,
    home_folder,
    open_or_create_home,
    origin_inventory_name,
    plans_folder,
    record_name_of,
    slot_of,
};

pub use registration_recipe::{
    REMOVAL_STEPS,
    RecipeSeams,
    RemovalStep,
    clear_registration,
    complete_a_cut_short_lock,
};

pub use registration_removals::{
    RecipeRefusal,
    ToClear,
};

pub use registration_resume::{
    EntryDecision,
    Finding,
    ListingDecision,
    decide,
    find_registrations,
};

pub mod slot_state_mounts;

pub mod slot_state_readings;

/// The exact creation evidence used by the add,
/// removal and mount retirement paths.
pub(crate) mod clone_creation_proof;

pub use slot_state_mounts::{
    CloneMount,
    MountRows,
    SlotMount,
    clone_mount_of,
    read_mount_rows,
    slot_mount_of,
};

pub use slot_state_readings::{
    BindingReading,
    IntentFacts,
    PlanReading,
    SlotReadings,
    intent_facts_of,
    read_binding_reading,
    read_plan,
};

/// One binding record whose slot,
/// registration and pointer are a fixture's own paths,
/// and the publication that puts it under a fixture's Git common directory;
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod fixture_zfs_binding_record;

pub mod binding_record_fields;

pub mod clone_destruction_proof;

pub mod dataset_guid_reads;

pub mod lexical_path_resolution;

/// Whether a service write into a worktree may run there or waits for its clone's mount.
pub(crate) mod mount_check_before_a_service_writes;

pub mod lock_and_pointer_readings;

pub mod lock_classification;

pub mod lock_installation;

pub mod lock_release;

pub mod lock_state;

pub mod lock_state_words;

pub mod reading_a_bounded_file;

pub mod recorded_lock_facts;

pub mod registration_entry_reading;

pub mod registration_finding;

pub mod registration_proof_two_facts;

pub mod registration_proof_two_facts_refusals;

/// The throwaway repository and slot the controls are built in.
#[cfg(test)]
pub mod test_fixtures;

pub use binding_record_fields::RecordedFactsRefusal;

pub use clone_destruction_proof::{
    CloneDestructionProof,
    DestructionRefusal,
    TheLiveCloneAnswer,
    prove_the_recorded_clone_is_gone,
};

pub use dataset_guid_reads::DatasetGuidReads;

pub use lexical_path_resolution::the_lexical_path;

pub use lock_and_pointer_readings::{
    LOCK_FILE_NAME,
    SLOT_POINTER_NAME,
    lock_file_path,
    read_the_lock,
    read_the_slot_pointer,
    slot_pointer_path,
};

pub use lock_classification::{
    classify_the_managed_lock,
    classify_with_a_known_slot_identity,
};

pub use lock_installation::{
    InstallAnswer,
    line_of_an_installed_lock,
    write_the_lost_lock,
};

pub use lock_release::{
    ReleaseOutcome,
    ReleaseRefusal,
    release_the_managed_lock,
};

pub use lock_state::{
    Classification,
    LockOwnership,
    ManagedLockState,
    TheWordsCause,
};

pub use lock_state_words::{
    line_of,
    line_of_an_absent_pointer,
    the_lines,
};

pub use reading_a_bounded_file::{
    ARefusedReading,
    Reading,
    read_a_bounded_file,
};

pub use recorded_lock_facts::{
    RecordedClone,
    RecordedLockFacts,
    read_the_recorded_facts,
};

pub use registration_entry_reading::read_one_entry;

pub use registration_finding::{
    TheRegistration,
    WhatTheWalkFound,
    find_the_slot_registration,
    the_slots_the_home_names,
};

pub use registration_proof_two_facts::{
    GITDIR_FILE_NAME,
    prove_the_registration,
};

pub use registration_proof_two_facts_refusals::TwoFactRefusal;
