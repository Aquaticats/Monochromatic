//! What:
//!     Why a provider's machine is gone and the sentence a run prints for it.
//! Why:
//!     A run that lost its machine says what happened and that the command's
//!     output and exit status cannot be read any more.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // machine-gone.ts: the reason union and runCommitMachineGoneSentence
//! ```

/// What:
///     Why a provider's machine is gone,
///     in the words the gone sentence uses.
/// Why:
///     The sentence can name a provider's reason,
///     a spot machine taken back,
///     or say that no reason is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitMachineGoneReason =
///   | { kind: 'because'; words: string; byProvider?: true }
///   | { kind: 'spot-taken-back' }
///   | { kind: 'unknown' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RunCommitMachineGoneReason {
    /// What:
    ///     The provider gave its own words for the end,
    ///     and this flag says
    ///     whether the provider ended the machine by itself.
    /// Why:
    ///     A reason the provider gave may still be one the command had no part
    ///     in,
    ///     which decides about starting again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'because', words, byProvider?: true }
    /// ```
    Because {
        /// The provider's own words for why the machine is gone.
        words: String,
        /// Whether the provider ended the machine by itself,
        /// so the command had
        /// no part in it.
        by_provider: bool,
    },
    /// What:
    ///     The provider took a spot machine back.
    /// Why:
    ///     The sentence names the provider that took it back,
    ///     and a run may
    ///     start again on a machine that is not spot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'spot-taken-back' }
    /// ```
    SpotTakenBack,
    /// What:
    ///     The machine is gone and no reason is known.
    /// Why:
    ///     An unknown reason counts as possibly the provider's own end when
    ///     deciding about starting again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'unknown' }
    /// ```
    Unknown,
}

/// What:
///     The line printed on standard error when a run gives up because its
///     machine is gone.
/// Why:
///     One sentence names the machine,
///     the provider and why the run stopped.
///     The word a provider uses for itself when it takes a spot machine back
///     comes in from that provider's side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitMachineGoneSentence({ fullName, provider, reason }): string
/// ```
pub fn run_commit_machine_gone_sentence(
    full_name: &str,
    provider: &str,
    spot_provider_name: &str,
    reason: Option<&RunCommitMachineGoneReason>,
) -> String {
    // What: the tail every gone sentence ends with.
    // Why: every case names the same loss of the command's output and status.
    let tail = "so the run cannot read the command's output or exit status any more; the command is lost with the machine";
    if let Some(RunCommitMachineGoneReason::SpotTakenBack) = reason {
        return format!(
            "mvm: the spot machine {full_name} on {provider} was taken back by {spot_provider_name}, {tail}"
        );
    }
    if let Some(RunCommitMachineGoneReason::Because {
        words,
        by_provider: _,
    }) = reason
    {
        return format!(
            "mvm: the machine {full_name} on {provider} is gone because {words}, {tail}"
        );
    }
    if let Some(RunCommitMachineGoneReason::Unknown) = reason {
        return format!(
            "mvm: the machine {full_name} on {provider} is gone and no reason is known, {tail}"
        );
    }
    return format!("mvm: the machine {full_name} on {provider} is gone, {tail}");
}
