//! Borrowed values every step of one ZFS doctor run reads.

/// Import the host environment record of one run.
/// What:
///     `CheckGuestDoctorEnvironment` holds the account home folder and the optional provider record override,
///     and reads a virtual provider's record through them.
/// Why:
///     The context carries a borrowed environment so a step can build provider-aware backend words without reading the
///     process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestDoctorEnvironment } from './check-guest-doctor-environment.ts';
/// ```
use crate::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The context borrows the backend the driver resolved from the command line or environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the context borrows the package root rather than owning it.
/// Why:
///     The context is `Copy` and borrowed for the length of one run,
///     so it holds a borrowed path to the folder the snapshot copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

/// The selected backend,
/// package root and host environment of one run.
#[derive(Clone, Copy)]
pub struct CheckGuestDoctorRunContext<'context> {
    /// The backend selected from the command line or environment.
    pub backend: &'context GuestBackend,
    /// The repository package root whose wrapper entries a snapshot copies.
    pub package_root: &'context Path,
    /// The host home and provider record override values.
    pub environment: &'context CheckGuestDoctorEnvironment,
}
