//! What:
//!     Looking at what is in place on this PC after setting up.
//! Why:
//!     Setup says at its end what holds,
//!     and it says so from a fresh look and not from the steps it took,
//!     so that it never claims something that did not work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function whatHoldsNow(firewallSwitch: FirewallSwitchOutcome | undefined,
//!   adoptedDecisions: number): SetupHolds
//! ```

/// What:
///     `wfwc_rule_core::screen::SetupHolds` lists what the last screen of setup speaks about.
/// Why:
///     This file fills it in,
///     and the screen turns it into sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::SetupHolds;
/// What:
///     `wfwc_windows_access::{ FirewallSwitchOutcome, firewall_policy_state, refused_connections_recorded }`
///     are what switching the firewall on led to,
///     the state of the firewall for each kind of network,
///     and whether Windows records what it stops.
/// Why:
///     Windows is asked again after the steps,
///     and only the switching itself knows which network a policy kept off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallSwitchOutcome, firewallPolicyState, refusedConnectionsRecorded } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallSwitchOutcome,
    firewall_policy_state,
    refused_connections_recorded,
};

/// What:
///     `crate::win::setup::{ install_folder, path_has_folder, programs_present }` name the folder of wfwc,
///     look for it in a PATH text and say whether its programs are in it.
/// Why:
///     The look at the end uses the same tests as the look before the offer,
///     so both agree on what is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installFolder, pathHasFolder, programsPresent } from './setup.ts';
/// ```
use crate::win::setup::{
    install_folder,
    path_has_folder,
    programs_present,
};

/// What:
///     `what_holds_now` looks at the programs,
///     the service,
///     the recording,
///     PATH and the firewall,
///     and also remembers whether Windows records what it stops,
///     which removing wfwc needs later.
///     `firewall_switch` is there when this run switched the firewall on.
/// Why:
///     A run with nothing to do and a run with every step end with the same look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatHoldsNow(firewallSwitch: FirewallSwitchOutcome | undefined, adoptedDecisions: number): SetupHolds
/// ```
pub(crate) fn what_holds_now(
    firewall_switch: Option<FirewallSwitchOutcome>,
    adopted_decisions: usize,
) -> Result<SetupHolds, String> {
    // `?` leaves with the sentence when Windows does not say how the firewall stands.
    let firewall = firewall_policy_state()
        .map_err(|error| return format!("cannot read Windows Firewall: {error}"))?;
    // `unwrap_or` takes what the switching saw, or without a switching what the policy says now.
    let kept_off: FirewallSwitchOutcome = firewall_switch.unwrap_or(FirewallSwitchOutcome {
        domain_kept_off_by_policy: firewall.local_rules_overruled && !firewall.domain_enabled,
        private_kept_off_by_policy: firewall.local_rules_overruled && !firewall.private_enabled,
        public_kept_off_by_policy: firewall.local_rules_overruled && !firewall.public_enabled,
        // `..` fills the other fields, which nobody reads here.
        ..FirewallSwitchOutcome::default()
    });
    let (
        firewall_on,
        firewall_on_networks,
        firewall_kept_off_by_policy,
        firewall_kept_off_networks,
    ) = crate::firewall_network_text::firewall_holds_fields(
        firewall.domain_enabled,
        firewall.private_enabled,
        firewall.public_enabled,
        kept_off.domain_kept_off_by_policy,
        kept_off.private_kept_off_by_policy,
        kept_off.public_kept_off_by_policy,
    );
    // A look that failed counts as "not in place", so that setup does not claim it.
    let recording: bool = refused_connections_recorded().unwrap_or(false);
    crate::win::uninstall_recording::remember_current_recording_state(recording);
    let service = crate::win::setup_system::service_probe();
    // `Ok(...)` hands the filled list back as the success value.
    return Ok(SetupHolds {
        folder: install_folder(),
        programs_present: programs_present(),
        service_installed: service.installed,
        service_running: service.running,
        recording,
        on_path: crate::win::setup_registry::read_machine_path()
            .map(|(value, _)| return path_has_folder(value.as_str()))
            .unwrap_or(false),
        firewall_on,
        firewall_kept_off_by_policy,
        firewall_on_networks,
        firewall_kept_off_networks,
        adopted_decisions,
    });
}
