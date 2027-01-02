//! What:
//!     The size a run asks for,
//!     from what earlier runs of the same job used,
//!     and the one plain line that says it.
//! Why:
//!     A caller that named neither processor count nor memory asks here
//!     instead of keeping a rule of its own in every provider's folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! chooseSizeFromRunRecords({ currency, providerSizes, records });
//! ```

/// Import the offered sizes a choice may be held to.
/// What:
///     `ProviderSize` is one size a provider offers.
///     Its sibling is the chosen size,
///     which this file answers.
/// Why:
///     The provider's catalogue bounds how far a choice may move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProviderSize } from './run-size-choice-types.ts';
/// ```
use crate::the_size_a_run_asks_for::record_and_choice_shapes::{
    ProviderSize,
    RecordForSizeChoice,
    SizeChoice,
    SizeChoiceReason,
};

/// What:
///     Choose one size from a job's run records and the provider's
///     offered sizes,
///     with its reason and its plain line.
/// Why:
///     The same records and catalogue must always answer the same size,
///     whoever rents the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chooseSizeFromRunRecords({ currency, providerSizes, records });
/// ```
pub fn choose_size_from_records(
    _records: &[RecordForSizeChoice],
    _provider_sizes: &[ProviderSize],
    _currency: Option<&str>,
) -> SizeChoice {
    // Stub for the first comparison run: the default floors, no line.
    return SizeChoice {
        vcpus: 4.0,
        memory_gib: 8.0,
        reason: SizeChoiceReason::NoHistory,
        line: String::new(),
    };
}

/// What:
///     The recorded choice for one run-commit call,
///     when it applies.
/// Why:
///     A caller's own number always wins,
///     and a provider that rents
///     no virtual machine never takes a size from records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCommitArgsWithRecordedSize({ args, job, recordedSize });
/// ```
pub fn recorded_size_for_call(
    _named_vcpus: Option<f64>,
    _named_memory_gib: Option<f64>,
    _provider_rents_a_virtual_machine: bool,
    _records: &[RecordForSizeChoice],
    _provider_sizes: &[ProviderSize],
    _currency: Option<&str>,
) -> Option<SizeChoice> {
    // Stub for the first comparison run: the choice never applies yet.
    return None;
}
