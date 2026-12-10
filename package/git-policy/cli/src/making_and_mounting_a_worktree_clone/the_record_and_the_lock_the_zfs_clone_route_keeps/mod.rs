//! What:
//!  The refusal of `git worktree move` for a slot a managed clone is bound to,
//!  mounted or not.
//! Why:
//!  Plan step 12 builds the refusal as a function the wrapper's `worktree move`
//!  handling will call
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 12;
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees").
//!  The kernel's own `Device or resource busy` covers only a mounted clone,
//!  so an unmounted slot needs the wrapper's refusal,
//!  and the guest arm shows both arms on a real pool.
//!  The decision lives in `managed_move_refusal.rs`;
//!  this folder is separate from `worktree_clone_slot_state` because the wiring
//!  step calls it from the command path,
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
//! - `binding_bound.rs`:
//!   the byte bounds computed from the kernel limits they rest on.
//! - `binding_encoding.rs`:
//!   the four encodings a record writes.
//! - `binding_field_set.rs`:
//!   the fields one binding parse has read so far,
//!   each still optional until the whole record answers.
//! - `binding_inventory.rs`:
//!   the two inventories' grammar and reading.
//! - `binding_record.rs`:
//!   the binding's fields,
//!   which phase proves each,
//!   and its bytes.
//! - `lock_words.rs`:
//!   the lock's sentence and the comparison that proves it the wrapper's.
//! - `record_refusal.rs`:
//!   why bytes are not a record,
//!   and the sentence a person reads.
//! - `binding_field_set_line.rs`:
//!   one line's key and value recorded into those fields,
//!   or the value the field cannot hold.
//! - `binding_field_set_record.rs`:
//!   the record the fields describe,
//!   and the check that every field its phase needs is present.
//! - `binding_inventory_parse.rs`:
//!   reading one inventory's bytes as the file its name says it is.
//! - `binding_parse.rs`:
//!   reading one binding's bytes,
//!   field by field and in order.
//! - `registration_finder.rs`:
//!   Git's sanitiser,
//!   the candidate names and the rows a kill leaves.
//! - `registration_gitdir.rs`:
//!   the path one registration's `gitdir` file names.
//! - `registration_home.rs`:
//!   the folder,
//!   the four name forms and the plan folder.
//! - `add_state_commands.rs`:
//!   the command each state names.
//! - `plan_folder_read.rs`:
//!   the plan that names the add's clone,
//!   and the fields its stop reads.
//! - `record_publication.rs`:
//!   the flushed replacing write,
//!   the write-once inventories and the reading that refuses a foreign file.
//! - `registration_removals.rs`:
//!   the removals below held descriptors,
//!   the names one run works from,
//!   why a run stopped,
//!   and the `modules` folder a submodule's own repository stands in,
//!   which a run with no force keeps.
//! - `registration_recipe.rs`:
//!   the eight steps in their order,
//!   the one lock completion,
//!   and the question the folder above asks before the first step.
//! - `registration_resume.rs`:
//!   what the resume does with each row and with a listing that holds none.
//! - `slot_state_mounts.rs`:
//!   the mount table's rows,
//!   the slot's own mount,
//!   and where the clone dataset is mounted.
//! - `slot_state_readings.rs`:
//!   the binding record's reading,
//!   the removal plan's reading,
//!   the clone's intent facts,
//!   and the one value the classification and the report share.
//! - `managed_move_refusal.rs`:
//!   the refusal of one `git worktree move` that would rename a managed clone's slot,
//!   mounted or not,
//!   and the sentence that says why the slot is fixed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { refuseMoveOfABoundSlot } from '@monochromatic-dev/git-policy-cli/worktree-clone-move-refusal';
//! ```

pub mod managed_move_refusal;

pub use managed_move_refusal::{
    ManagedMoveRefusal,
    ManagedMoveRefusalCause,
    refuse_move_of_a_bound_slot,
};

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

pub mod plan_folder_read;

pub mod record_publication;

pub mod record_refusal;

pub mod registration_finder;

pub(crate) mod registration_gitdir;

pub mod registration_home;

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
