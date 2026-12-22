//! Borrowed values every step of one ZFS doctor run reads.

use crate::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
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
