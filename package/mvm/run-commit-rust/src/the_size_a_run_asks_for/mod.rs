//! What a run asks for,
//! from what earlier runs of the same job used:
//! the newest records of the job set the size,
//! the memory a run measured or died for sets the floor,
//! and one plain line says both.
//!
//! It replaces `package/mvm/cli/src/backend/run-commit/run-commit-recorded-size.ts`,
//! `package/mvm/cli/src/backend/run-report/recorded-size-choice.ts`,
//! `package/mvm/cli/src/backend/run-report/size-choice-from-run-records.ts` and
//! `package/mvm/cli/src/backend/run-report/size-choice-from-run-records-parts.ts`.
//! Piece 9c of the plan,
//! the recorded-size part only.
//! Nothing here reads a file,
//! starts a program,
//! asks a clock or reads an environment variable;
//! every outside fact comes in as an argument.
//! The caller reads the job's record file text and keeps the job's
//! records in it (`records_from_text` of the `what_a_run_used_and_cost`
//! folder,
//! whose typed record this folder's record cuts down),
//! fetches the provider's offered sizes itself and passes them in,
//! and prints the choice line itself.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `record_and_choice_shapes.rs`:
//!   the record fields the choice reads,
//!   the offered size and the chosen size with its reason and line.
//! - `numbers_as_javascript_writes_them.rs`:
//!   JavaScript number spelling and fixed decimals for the line.
//! - `records_that_count.rs`:
//!   whether a record is a successful measured priced run,
//!   and whether it lost a process to the memory killer.
//! - `medians_and_observations.rs`:
//!   medians of one size's records and the cheapest observation.
//! - `offered_processor_counts.rs`:
//!   the counts a provider offers,
//!   a wanted count mapped onto them,
//!   and whether a neighbour was already tried at no better cost.
//! - `memory_the_chosen_size_needs.rs`:
//!   the memory floor from peaks,
//!   headroom and memory kills.
//! - `the_chosen_size_and_its_line.rs`:
//!   the choice from records and offered sizes,
//!   and whether that choice applies to one call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // size-choice-from-run-records.ts, recorded-size-choice.ts, run-commit-recorded-size.ts (the calculating parts)
//! ```

/// Medians of one size's records and the cheapest observation.
pub mod medians_and_observations;

/// The memory floor a chosen size must ask for.
pub mod memory_the_chosen_size_needs;

/// Writing numbers as JavaScript writes them.
pub mod numbers_as_javascript_writes_them;

/// The processor counts a provider offers and neighbours already tried.
pub mod offered_processor_counts;

/// The record fields the choice reads and the choice it answers.
pub mod record_and_choice_shapes;

/// Whether a record counts for the choice or died for memory.
pub mod records_that_count;

/// The chosen size,
/// its reason and its line.
pub mod the_chosen_size_and_its_line;

/// One size a rented provider offers,
/// as far as the choice needs it.
pub use record_and_choice_shapes::ProviderSize;
/// What the run cost,
/// as a record keeps it.
pub use record_and_choice_shapes::RecordCost;
/// One record of a job,
/// cut to the fields the choice reads.
pub use record_and_choice_shapes::RecordForSizeChoice;
/// The size facts a record keeps.
pub use record_and_choice_shapes::RecordSize;
/// The measured numbers of a record the choice reads.
pub use record_and_choice_shapes::RecordUsage;
/// The size chosen from records,
/// why,
/// and its plain line.
pub use record_and_choice_shapes::SizeChoice;
/// Why a size was chosen,
/// in a word.
pub use record_and_choice_shapes::SizeChoiceReason;
/// Whether a record is a successful measured priced run.
pub use records_that_count::is_usable_record;
/// Choose one size from a job's run records and offered sizes.
pub use the_chosen_size_and_its_line::choose_size_from_records;
/// The recorded choice for one call,
/// when it applies.
pub use the_chosen_size_and_its_line::recorded_size_for_call;
