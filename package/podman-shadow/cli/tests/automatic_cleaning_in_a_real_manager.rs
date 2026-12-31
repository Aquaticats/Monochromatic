//! What:
//! The automatic cleaning against a real service manager of its own in a bounded container:
//! the call side starts the transient unit,
//! the first pass runs,
//! missed hours make one pass,
//! the service ends three hours after the last use,
//! a call in the moment of the end leaves one service,
//! the old installed units are taken away,
//! two passes at once do no harm,
//! and stopping the service leaves the pause process of its first podman alive.
//! Why:
//! Rule MHX forbids starting a service manager on this computer,
//! and the account's own units,
//! folders and storage must stay untouched.
//! The outer test starts one rootless container whose own systemd user manager runs the scenarios,
//! then the same test binary runs again inside with its scenarios.

use monochromatic_empty_home as _;

#[path = "support/service_manager_container.rs"]
mod container;
#[path = "support/service_manager_fixture.rs"]
mod fixture;
#[path = "support/service_manager_more_scenarios.rs"]
mod more_scenarios;
#[path = "support/service_manager_scenarios.rs"]
mod scenarios;

/// What:
/// `automatic_cleaning_in_a_real_manager` starts the container on this computer and runs the scenarios inside it.
/// Why:
/// The test binary is the same on both sides;
/// the environment variable `PODMAN_SHADOW_CONTAINED` says which side runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.PODMAN_SHADOW_CONTAINED) runAllScenarios(); else runTheScenariosInAContainer();
/// ```
#[test]
fn automatic_cleaning_in_a_real_manager() {
    if std::env::var_os("PODMAN_SHADOW_CONTAINED").is_some() {
        scenarios::run_all_scenarios();
        more_scenarios::run_all_more_scenarios();
        return;
    }
    container::run_the_scenarios_in_a_container();
}
