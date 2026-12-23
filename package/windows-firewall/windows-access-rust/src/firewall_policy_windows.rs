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
///     `windows::Win32::Foundation::VARIANT_BOOL` is the COM boolean the policy object takes and returns.
/// Why:
///     Enabled states and the switching call use COM booleans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI 16-bit boolean type.
/// ```
use windows::Win32::Foundation::VARIANT_BOOL;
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
///     `switch_firewall_on` switches Windows Firewall on for all three network profiles.
/// Why:
///     Setup offers this step only after the person agreed,
///     and it never switches the firewall off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function switchFirewallOn(): Result<void, AccessError>
/// ```
pub fn switch_firewall_on() -> Result<(), AccessError> {
    let _apartment: ComApartment = ComApartment::new()?;
    let policy: INetFwPolicy2 = create_in_process(&NetFwPolicy2, "CoCreateInstance(NetFwPolicy2)")?;
    for profile in [
        NET_FW_PROFILE2_DOMAIN,
        NET_FW_PROFILE2_PRIVATE,
        NET_FW_PROFILE2_PUBLIC,
    ] {
        // SAFETY: property setter on the live firewall policy object.
        unsafe { policy.put_FirewallEnabled(profile, VARIANT_BOOL(-1)) }
            .map_err(|error| return windows_error("INetFwPolicy2::FirewallEnabled", &error))?;
    }
    return Ok(());
}
