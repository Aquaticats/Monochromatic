//! Taking over another device's records.

/// Import the public take-over shape.
use super::types::TakeOverReport;
/// Import the library facts holder.
use super::library::LibraryFacts;
/// Import the observed file type.
use super::types::ObservedFile;

/// What:
///     `pub(super) fn take_over(...) -> TakeOverReport`
///     takes usable facts from another device's records.
/// Why:
///     The public `LibraryFacts::take_over` delegates here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeOver(facts: LibraryFacts, other: TrackFact[], present: ObservedFile[]): TakeOverReport { throw new Error("unimplemented"); }
/// ```
pub(super) fn take_over(
    _library: &mut LibraryFacts,
    _other_records: &[crate::appended_records::TrackFact],
    _present: &[ObservedFile],
) -> TakeOverReport {
    unimplemented!()
}
