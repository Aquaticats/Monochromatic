//! What:
//!     Holds one machine's state answer matched to its note's attempt.
//! Why:
//!     Hyper-V and UTM list and clear ended notes from these answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/host-machine.ts
//! ```

/// One machine's state answer matched to its note's attempt.
/// What:
///     `StateAnswer` holds the attempt identifier and one of `ended`,
/// `running` or `stopped`.
///     Its sibling is today's `HostMachineStateAnswer`.
/// Why:
///     The listing prints the answer for a note by its attempt and clears ended ready notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostMachineStateAnswer = { attempt: string; state: 'running' | 'stopped' | 'ended' };
/// ```
pub(crate) struct StateAnswer {
    /// Attempt identifier the answer belongs to.
    pub(crate) attempt: String,
    /// State word today's backend reports.
    pub(crate) state: String,
}
