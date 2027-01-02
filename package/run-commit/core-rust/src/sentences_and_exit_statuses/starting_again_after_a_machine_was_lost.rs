//! What:
//!     Deciding whether a run starts again on another machine after its
//!     provider took one away,
//!     and when the next one must not be spot.
//! Why:
//!     One loss is ordinary for spot capacity,
//!     while a second says spot is
//!     short,
//!     and a machine the owner deleted never makes a second machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting-again-after-a-machine-was-lost.ts: LostMachine, LOSSES_BEFORE_NO_SPOT, providerTookTheMachine, startsAgainAfterALoss
//! ```

/// Import the provider's reason for a machine that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunCommitMachineGoneReason } from './machine-gone.ts';
/// ```
use monochromatic_mvm_command_and_machine::sentences_and_exit_statuses::RunCommitMachineGoneReason;

/// What:
///     One machine its provider took away during a run.
/// Why:
///     The run records each loss and reads the provider of earlier losses to
///     decide whether to start again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LostMachine = { durationSeconds: string; fullName: string; place?: string; provider: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LostMachine {
    /// How long the machine stood,
    /// in seconds,
    /// as the line about it prints
    /// them.
    pub duration_seconds: String,
    /// Name the provider knew the machine by.
    pub full_name: String,
    /// Zone or region the machine stood in,
    /// when the provider named it.
    pub place: Option<String>,
    /// Provider word of the machine.
    pub provider: String,
}

/// What:
///     How many losses a run takes before it asks for a machine that is not
///     spot.
/// Why:
///     One loss is ordinary for spot capacity,
///     and a second says spot capacity
///     is short at the moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOSSES_BEFORE_NO_SPOT = 2;
/// ```
pub const LOSSES_BEFORE_NO_SPOT: usize = 2;

/// What:
///     Whether the provider may have ended the machine without the command
///     having a part in it.
/// Why:
///     An unknown reason counts,
///     because the caller asked not to lose the work
///     and the call to the provider can fail;
///     a machine that shut itself down,
///     or that somebody ended,
///     does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerTookTheMachine(reason?: RunCommitMachineGoneReason): boolean
/// ```
pub fn provider_took_the_machine(reason: Option<&RunCommitMachineGoneReason>) -> bool {
    // What: a missing reason means the machine was not reported gone.
    // Why: the caller did not lose a machine the provider took away.
    let Some(held) = reason else {
        return false;
    };
    return !matches!(
        held,
        RunCommitMachineGoneReason::Because {
            by_provider: false,
            ..
        }
    );
}

/// What:
///     Whether one more machine is asked for after a loss.
/// Why:
///     A run that may leave spot ends with the loss of the machine that was not
///     spot,
///     and a run that asked for spot alone ends when a provider takes a
///     second machine,
///     which comes only after every other provider was asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startsAgainAfterALoss({ earlierLosses, onlySpot, provider }): boolean
/// ```
pub fn starts_again_after_a_loss(
    earlier_losses: &[LostMachine],
    only_spot: bool,
    provider: &str,
) -> bool {
    if !only_spot {
        return earlier_losses.len() < LOSSES_BEFORE_NO_SPOT;
    }
    return !earlier_losses
        .iter()
        .any(|loss| return loss.provider == provider);
}
