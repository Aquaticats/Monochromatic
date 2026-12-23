//! What:
//!     Plain phrases naming Windows network profiles by whether their firewall is on or off,
//!     and whether any network this PC is on now is among the off ones.
//! Why:
//!     A firewall off for another profile leaves that network unprotected later,
//!     and every message names every such network instead of only the active one.

/// What:
///     `profile_phrase` names one set of the three Windows network profiles in plain words.
/// Why:
///     Warnings,
///     mend lines and first-setup lines all name profiles the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profilePhrase(domain: boolean, privateNetwork: boolean, publicNetwork: boolean): string | undefined
/// ```
pub fn profile_phrase(
    domain: bool,
    private_network: bool,
    public_network: bool,
) -> Option<String> {
    // `match` picks the phrase for the exact set of profiles.
    return match (domain, private_network, public_network) {
        (false, false, false) => None,
        (true, false, false) => Some("your work network".to_string()),
        (false, true, false) => Some("your home network".to_string()),
        (false, false, true) => Some("a public network".to_string()),
        (true, true, false) => Some("your work and home networks".to_string()),
        (true, false, true) => Some("your work and public networks".to_string()),
        (false, true, true) => Some("your home and public networks".to_string()),
        (true, true, true) => None,
    };
}

/// What:
///     `all_networks_off` says whether every network profile has its firewall off.
/// Why:
///     When all three are off,
///     the command names no profile at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allNetworksOff(domainOff: boolean, privateOff: boolean, publicOff: boolean): boolean
/// ```
pub fn all_networks_off(
    domain_off: bool,
    private_off: bool,
    public_off: bool,
) -> bool {
    return domain_off && private_off && public_off;
}

/// What:
///     `this_network` says what kind of network this PC is on.
///     With several at once a home network counts first,
///     because an opened port already lets people in there.
/// Why:
///     Opening a port promises something about the home network,
///     and Windows may take the one at home for a public one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisNetwork(activeDomain: boolean, activePrivate: boolean, activePublic: boolean): ThisNetwork
/// ```
pub fn this_network(
    active_domain: bool,
    active_private: bool,
    active_public: bool,
) -> wfwc_rule_core::screen::ThisNetwork {
    if active_private {
        return wfwc_rule_core::screen::ThisNetwork::Home;
    }
    if active_public {
        return wfwc_rule_core::screen::ThisNetwork::Public;
    }
    if active_domain {
        return wfwc_rule_core::screen::ThisNetwork::Work;
    }
    return wfwc_rule_core::screen::ThisNetwork::Home;
}

/// What:
///     `any_active_off` says whether a network this PC is on now has its firewall off.
/// Why:
///     A network the PC is not on yet still needs a warning,
///     but only an active off network means decisions have no effect now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anyActiveOff(activeDomain: boolean, activePrivate: boolean, activePublic: boolean, domainOff: boolean, privateOff: boolean, publicOff: boolean): boolean
/// ```
pub fn any_active_off(
    active_domain: bool,
    active_private: bool,
    active_public: bool,
    domain_off: bool,
    private_off: bool,
    public_off: bool,
) -> bool {
    return (active_domain && domain_off)
        || (active_private && private_off)
        || (active_public && public_off);
}

/// What:
///     `firewall_holds_fields` builds the four firewall fields of `SetupHolds` from the per-profile outcome.
/// Why:
///     First setup,
///     mend and the empty-step path report the same network phrases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallHoldsFields(domainOn: boolean, privateOn: boolean, publicOn: boolean, domainKept: boolean, privateKept: boolean, publicKept: boolean): { firewallOn: boolean; firewallOnNetworks: string; firewallKeptOffByPolicy: boolean; firewallKeptOffNetworks: string }
/// ```
pub fn firewall_holds_fields(
    domain_on: bool,
    private_on: bool,
    public_on: bool,
    domain_kept: bool,
    private_kept: bool,
    public_kept: bool,
) -> (bool, String, bool, String) {
    let firewall_on: bool = domain_on && private_on && public_on;
    let on_text: String = if firewall_on {
        String::new()
    } else {
        profile_phrase(domain_on, private_on, public_on).unwrap_or_default()
    };
    // What: `all_kept` is true when a policy keeps every profile off.
    // Why: Every profile being off gets the plain sentence without network names.
    let all_kept: bool = domain_kept && private_kept && public_kept;
    let kept_text: Option<String> = if all_kept {
        None
    } else {
        profile_phrase(domain_kept, private_kept, public_kept)
    };
    let kept_by_policy: bool = all_kept || kept_text.is_some();
    return (
        firewall_on,
        on_text,
        kept_by_policy,
        kept_text.unwrap_or_default(),
    );
}

/// What:
///     `mod tests` declares the sidecar controls for the network phrases and active check.
/// Why:
///     The phrases and combinations are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `firewall_network_text_tests.rs` beside `firewall_network_text.rs`.
/// ```
#[cfg(test)]
#[path = "firewall_network_text_tests.rs"]
mod tests;
