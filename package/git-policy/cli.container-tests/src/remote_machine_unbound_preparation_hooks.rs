//! What:
//!  A refusal hooks implementation for a process without preparation bindings.
//! Why:
//!  A process that binds no preparation script must stop after making a machine instead of
//!  reporting a prepared machine,
//!  and its refusals live beside the hooks trait they implement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class UnboundPreparationHooks implements RemoteMachineHooks { ... }
//! ```

/// Import the guest backend record the hooks trait passes along.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the guest facts record naming the guest and log folder the call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the failure type this call answers with and the rented machine refusal it wraps.
use crate::remote_machine_error::{
    RemoteMachineFailure,
    RentedMachineError,
};
/// Import the hooks trait whose preparation and snapshot methods this implementation refuses.
use crate::remote_machine_main::RemoteMachineHooks;
/// Import the injectable program runner trait the hooks trait names.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;

/// A refusal hooks implementation for a process without preparation bindings.
pub struct UnboundPreparationHooks;

/// Replaces the preparation and snapshot push with refusals,
/// for a host process that binds no preparation script.
impl RemoteMachineHooks for UnboundPreparationHooks {
    /// What:
    ///  `fn prepare` refuses with a sentence saying the preparation script binding is missing and naming the guest.
    /// Why:
    ///  a process without the binding must stop after making the machine rather than report a prepared one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new RentedMachineError(`preparing '${chosen.name}' needs the preparation script binding, ...`);
    /// ```
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        chosen: &GuestFacts,
        _backend: &GuestBackend,
        _call_token: &str,
        _lock_path: Option<&str>,
        _write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure> {
        return Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            format!(
                "preparing '{}' needs the preparation script binding, which this crate does not hold; this call made the machine and stopped before preparing it",
                chosen.name
            ),
        )));
    }

    /// What:
    ///  `fn push_worktree_snapshot` refuses with a sentence saying the snapshot binding is missing and naming the guest.
    /// Why:
    ///  a process without the binding must not report that the worktree reached the guest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new RentedMachineError(`pushing the worktree snapshot for '${chosen.name}' needs the snapshot binding, ...`);
    /// ```
    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        chosen: &GuestFacts,
        _backend: &GuestBackend,
        _root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        return Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            format!(
                "pushing the worktree snapshot for '{}' needs the snapshot binding, which this crate does not hold",
                chosen.name
            ),
        )));
    }
}
