//! What:
//!     Reading whether Windows Firewall is on for each network,
//!     what it does with outgoing traffic that no rule speaks about,
//!     whether local rules count,
//!     and switching the firewall on.
//! Why:
//!     Every command must say plainly when nothing decided in wfwc has any effect,
//!     and setup may switch the firewall on only after the person agreed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function firewallPolicyState(): FirewallPolicyState
//! export function switchFirewallOn(): void
//! ```

/// What:
///     `crate::com::{ ComApartment, create_in_process, windows_error }` set up COM and map errors.
/// Why:
///     Reading and changing firewall profiles needs one COM apartment and Windows' own error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComApartment, createInProcess, windowsError } from './com.ts';
/// ```
use crate::com::{
    ComApartment,
    create_in_process,
    windows_error,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value,
///     returned by every failure in this file.
/// Why:
///     Every failure here keeps the operation and Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `windows::Win32::Foundation::{ E_ACCESSDENIED, VARIANT_BOOL }` are the COM boolean the policy object takes and returns
///     and the error code Windows gives when policy refuses a change.
/// Why:
///     Enabled states and the switching call use COM booleans,
///     and a profile kept off by policy returns access denied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI 16-bit boolean type and HRESULT constant.
/// ```
use windows::Win32::Foundation::{
    E_ACCESSDENIED,
    VARIANT_BOOL,
};
/// What:
///     `windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwPolicy2, NET_FW_ACTION_BLOCK, NET_FW_MODIFY_STATE_OK, NET_FW_PROFILE2_DOMAIN, NET_FW_PROFILE2_PRIVATE, NET_FW_PROFILE2_PUBLIC, NET_FW_PROFILE_TYPE2, NetFwPolicy2 }`
///     are the firewall policy object,
///     profiles and enum values.
/// Why:
///     The policy object reports the active profile,
///     whether the firewall is enabled and the default outbound action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Firewall COM policy object.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2,
    NET_FW_ACTION_BLOCK,
    NET_FW_MODIFY_STATE_OK,
    NET_FW_PROFILE_TYPE2,
    NET_FW_PROFILE2_DOMAIN,
    NET_FW_PROFILE2_PRIVATE,
    NET_FW_PROFILE2_PUBLIC,
    NetFwPolicy2,
};

/// What:
///     `FirewallPolicyState` is the plain firewall policy state a command reads.
/// Why:
///     A command must tell the person when the firewall is off,
///     when outgoing traffic is allowed without a rule,
///     and when policy overrules local rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirewallPolicyState = {
///   active_domain: boolean; active_private: boolean; active_public: boolean;
///   domain_enabled: boolean; private_enabled: boolean; public_enabled: boolean;
///   outbound_allows_without_rule: boolean;
///   local_rules_overruled: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FirewallPolicyState {
    /// Whether this PC is on a domain network now.
    pub active_domain: bool,
    /// Whether this PC is on a private network now.
    pub active_private: bool,
    /// Whether this PC is on a public network now.
    pub active_public: bool,
    /// Whether Windows Firewall is on for domain networks.
    pub domain_enabled: bool,
    /// Whether Windows Firewall is on for private networks.
    pub private_enabled: bool,
    /// Whether Windows Firewall is on for public networks.
    pub public_enabled: bool,
    /// Whether outgoing traffic no rule speaks about is allowed by default.
    pub outbound_allows_without_rule: bool,
    /// Whether a policy of whoever manages this PC overrules local rules.
    pub local_rules_overruled: bool,
}

/// What:
///     `enabled_for_profile` reads whether the firewall is on for one profile.
/// Why:
///     Each network profile has its own enabled state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enabledForProfile(policy: INetFwPolicy2, profile: NET_FW_PROFILE_TYPE2): Result<boolean, AccessError>
/// ```
fn enabled_for_profile(
    policy: &INetFwPolicy2,
    profile: NET_FW_PROFILE_TYPE2,
) -> Result<bool, AccessError> {
    // SAFETY: property getter on the live firewall policy object.
    let value: VARIANT_BOOL = unsafe { policy.get_FirewallEnabled(profile) }
        .map_err(|error| return windows_error("INetFwPolicy2::FirewallEnabled", &error))?;
    return Ok(value.as_bool());
}

/// What:
///     `firewall_policy_state` reads the firewall state for the active networks and each profile.
/// Why:
///     Commands show the state before any list or change and setup plans the switch-on step from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallPolicyState(): Result<FirewallPolicyState, AccessError>
/// ```
pub fn firewall_policy_state() -> Result<FirewallPolicyState, AccessError> {
    let _apartment: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    // SAFETY: property getter on the live firewall policy object.
    let current: i32 = unsafe { policy.CurrentProfileTypes() }
        .map_err(|error| return windows_error("INetFwPolicy2::CurrentProfileTypes", &error))?;
    let active_domain: bool = (current & NET_FW_PROFILE2_DOMAIN.0) != 0;
    let active_private: bool = (current & NET_FW_PROFILE2_PRIVATE.0) != 0;
    let active_public: bool = (current & NET_FW_PROFILE2_PUBLIC.0) != 0;
    let domain_enabled: bool = enabled_for_profile(&policy, NET_FW_PROFILE2_DOMAIN)?;
    let private_enabled: bool = enabled_for_profile(&policy, NET_FW_PROFILE2_PRIVATE)?;
    let public_enabled: bool = enabled_for_profile(&policy, NET_FW_PROFILE2_PUBLIC)?;
    let mut outbound_allows_without_rule: bool = false;
    for (active, profile) in [
        (active_domain, NET_FW_PROFILE2_DOMAIN),
        (active_private, NET_FW_PROFILE2_PRIVATE),
        (active_public, NET_FW_PROFILE2_PUBLIC),
    ] {
        if !active {
            continue;
        }
        // SAFETY: property getter on the live firewall policy object.
        let action = unsafe { policy.get_DefaultOutboundAction(profile) }.map_err(|error| {
            return windows_error("INetFwPolicy2::DefaultOutboundAction", &error);
        })?;
        if action != NET_FW_ACTION_BLOCK {
            outbound_allows_without_rule = true;
        }
    }
    // SAFETY: property getter on the live firewall policy object.
    let modify = unsafe { policy.LocalPolicyModifyState() }
        .map_err(|error| return windows_error("INetFwPolicy2::LocalPolicyModifyState", &error))?;
    let local_rules_overruled: bool = modify != NET_FW_MODIFY_STATE_OK;
    return Ok(FirewallPolicyState {
        active_domain,
        active_private,
        active_public,
        domain_enabled,
        private_enabled,
        public_enabled,
        outbound_allows_without_rule,
        local_rules_overruled,
    });
}

/// What:
///     `FirewallSwitchOutcome` says which profiles are on after switching and which policy kept off.
/// Why:
///     The person must learn which networks still have no firewall after the switch attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirewallSwitchOutcome = {
///   domain_on: boolean; private_on: boolean; public_on: boolean;
///   domain_kept_off_by_policy: boolean; private_kept_off_by_policy: boolean; public_kept_off_by_policy: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FirewallSwitchOutcome {
    /// Whether Windows Firewall is on for domain networks.
    pub domain_on: bool,
    /// Whether Windows Firewall is on for private networks.
    pub private_on: bool,
    /// Whether Windows Firewall is on for public networks.
    pub public_on: bool,
    /// Whether owner policy kept the domain profile off.
    pub domain_kept_off_by_policy: bool,
    /// Whether owner policy kept the private profile off.
    pub private_kept_off_by_policy: bool,
    /// Whether owner policy kept the public profile off.
    pub public_kept_off_by_policy: bool,
}

/// What:
///     `switch_one_profile` switches one profile on when it is off and reports whether policy kept it off.
/// Why:
///     One profile kept off by owner policy must not stop the other profiles from switching on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchOneProfile(policy: INetFwPolicy2, profile: NET_FW_PROFILE_TYPE2): Result<[boolean, boolean], AccessError>
/// ```
fn switch_one_profile(
    policy: &INetFwPolicy2,
    profile: NET_FW_PROFILE_TYPE2,
) -> Result<(bool, bool), AccessError> {
    if enabled_for_profile(policy, profile)? {
        return Ok((true, false));
    }
    // SAFETY: property setter on the live firewall policy object.
    let switched = unsafe { policy.put_FirewallEnabled(profile, VARIANT_BOOL(-1)) };
    // `match` treats access denied as owner policy keeping this profile as it is,
    // and reports every other failure.
    match switched {
        Ok(()) => {}
        Err(error) if error.code() == E_ACCESSDENIED => return Ok((false, true)),
        Err(error) => {
            return Err(windows_error("INetFwPolicy2::FirewallEnabled", &error));
        }
    }
    let on: bool = enabled_for_profile(policy, profile)?;
    return Ok((on, !on));
}

/// What:
///     `switch_firewall_on` switches every off profile on and verifies all three after,
///     leaving a profile kept off by owner policy as it is.
/// Why:
///     Setup offers this step only after the person agreed,
///     and another network the PC joins later must not stay without a firewall unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchFirewallOn(): Result<FirewallSwitchOutcome, AccessError>
/// ```
pub fn switch_firewall_on() -> Result<FirewallSwitchOutcome, AccessError> {
    let _apartment: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    let (domain_on, domain_kept_off_by_policy) =
        switch_one_profile(&policy, NET_FW_PROFILE2_DOMAIN)?;
    let (private_on, private_kept_off_by_policy) =
        switch_one_profile(&policy, NET_FW_PROFILE2_PRIVATE)?;
    let (public_on, public_kept_off_by_policy) =
        switch_one_profile(&policy, NET_FW_PROFILE2_PUBLIC)?;
    return Ok(FirewallSwitchOutcome {
        domain_on,
        private_on,
        public_on,
        domain_kept_off_by_policy,
        private_kept_off_by_policy,
        public_kept_off_by_policy,
    });
}
