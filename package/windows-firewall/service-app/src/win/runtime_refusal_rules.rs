//! What:
//!     Keeping the service's cached Windows rules and network state ready for refusal decisions.
//! Why:
//!     Refusals arrive many times a minute,
//!     so the rules are read once per reconciliation or new rule origin instead of per refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function refreshKnownRules(core: ServiceCore, existing: FirewallRule[]): void
//! export function currentRefusalContext(): RefusalContext
//! export function unknownRuleOrigins(core: ServiceCore, connections: RefusedConnection[]): string[]
//! ```

/// What:
///     `crate::core::ServiceCore` owns the transient cached rule lists and refusal context.
/// Why:
///     The refresh writes those cache fields on the one runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::refusal_cause::RefusalContext` is Windows' outbound default and active network kinds.
/// Why:
///     Every refusal batch reads this cheap state before recording its rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalContext } from '../refusal_cause';
/// ```
use crate::refusal_cause::RefusalContext;
/// What:
///     `std::sync::Arc` shares the rebuilt cached rule lists with worker clones of the core.
///     Its sibling `Rc` is single-threaded and cannot cross to worker threads.
/// Why:
///     Assigning a new cache must be cheap to clone for folder workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared immutable reference across threads.
/// ```
use std::sync::Arc;
/// What:
///     `wfwc_rule_core::Networks` is the set of network kinds Windows has.
/// Why:
///     The active network flags of the firewall policy become this set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Networks } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::Networks;
/// What:
///     `wfwc_windows_access::{ BlockingRule, FirewallRule, RefusedConnection, firewall_policy_state, is_default_block_filter_origin, read_firewall_registry }`
///     read the policy state and registry rules and test default filter names.
/// Why:
///     This file turns those Windows reads into the core's cached matcher values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule, FirewallRule, RefusedConnection, firewallPolicyState, isDefaultBlockFilterOrigin, readFirewallRegistry } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    BlockingRule,
    FirewallRule,
    RefusedConnection,
    firewall_policy_state,
    is_default_block_filter_origin,
    read_firewall_registry,
};

/// What:
///     `refresh_known_rules` converts the local COM rules and adds only policy rules Windows did not list.
/// Why:
///     Refusal matching reads the cache and never enumerates rules during a refusal,
///     and a policy rule already listed by Windows uses the COM reading with its full properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshKnownRules(core: ServiceCore, existing: FirewallRule[]): void // throws Error
/// ```
pub(crate) fn refresh_known_rules(
    core: &mut ServiceCore,
    existing: &[FirewallRule],
) -> Result<(), String> {
    let registry = read_firewall_registry().map_err(|error| return error.to_string())?;
    // `Vec::new()` starts the cache list empty before the wrapped COM rules and missing policy rules fill it.
    let mut rules: Vec<BlockingRule> = Vec::new();
    for rule in existing {
        // `managed_policy` finds a policy registry rule Windows also listed in COM,
        // so its managed flag and registry id still apply.
        let managed_policy = registry.policy_rules.iter().find(|policy| {
            return same_policy_rule(&policy.firewall_rule, rule);
        });
        rules.push(BlockingRule {
            firewall_rule: rule.clone(),
            unique_name: managed_policy.and_then(|policy| return policy.unique_name.clone()),
            managed: managed_policy.is_some(),
            unknown_restriction: false,
        });
    }
    for policy in &registry.policy_rules {
        let listed_by_windows: bool = existing
            .iter()
            .any(|rule| return same_policy_rule(&policy.firewall_rule, rule));
        if !listed_by_windows {
            rules.push(policy.clone());
        }
    }
    core.refusal.rules = Arc::new(rules);
    core.refusal.names = Arc::new(registry.names);
    return Ok(());
}

/// What:
///     `Runtime::refresh_before_refusals` refreshes the runtime's cache for a refusal batch.
/// Why:
///     The activity code calls one short method and gets the trouble text to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refreshBeforeRefusals(connections: RefusedConnection[]): string | undefined
/// ```
impl crate::win::runtime_types::Runtime {
    /// What:
    ///     `refresh_before_refusals` refreshes caches for this batch and returns trouble text.
    /// Why:
    ///     The runtime activity keeps one call instead of inlined refresh steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshBeforeRefusals(connections: RefusedConnection[]): string | undefined
    /// ```
    pub(crate) fn refresh_before_refusals(
        &mut self,
        connections: &[RefusedConnection],
    ) -> Option<String> {
        return refresh_before_refusals(
            &mut self.core,
            connections,
            &mut self.checked_unknown_origins,
        );
    }

    /// What:
    ///     `refresh_refusal_context` updates the current outbound and network state.
    /// Why:
    ///     Recent-log seeding records rows using the same Windows state as live refusals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshRefusalContext(): void
    /// ```
    pub(crate) fn refresh_refusal_context(&mut self) {
        if let Ok(context) = current_refusal_context() {
            self.core.refusal.context = context;
        }
    }
}

/// What:
///     `refresh_before_refusals` refreshes cached rules for unseen origins and reads the firewall state.
/// Why:
///     A refusal batch sees fresh rules for a newly added origin and the current outbound default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshBeforeRefusals(core: ServiceCore, connections: RefusedConnection[], checked: string[]): string | undefined
/// ```
pub(crate) fn refresh_before_refusals(
    core: &mut ServiceCore,
    connections: &[RefusedConnection],
    checked_unknown_origins: &mut Vec<String>,
) -> Option<String> {
    let unknown_origins: Vec<String> = unknown_rule_origins(core, connections);
    let unseen: Vec<String> = unknown_origins
        .into_iter()
        .filter(|origin| {
            return !checked_unknown_origins
                .iter()
                .any(|seen| return seen.eq_ignore_ascii_case(origin));
        })
        .collect();
    for origin in unseen {
        checked_unknown_origins.push(origin);
        if let Ok(existing) = wfwc_windows_access::firewall_rules() {
            // What: `refresh_known_rules` reloads the cache once for this newly seen rule origin.
            // Why: The event named a rule that was absent from the cache built earlier.
            let _ = refresh_known_rules(core, existing.as_slice());
        }
    }
    return match current_refusal_context() {
        Ok(context) => {
            core.refusal.context = context;
            None
        }
        Err(error) => Some(format!("cannot read the Windows firewall state: {error}")),
    };
}

/// What:
///     `same_policy_rule` says whether a COM rule is the same policy rule a registry value describes.
/// Why:
///     Windows did not list policy rules in COM on the probed build,
///     and if a later build lists them too,
///     the duplicate must not be added twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function samePolicyRule(registry: FirewallRule, com: FirewallRule): boolean
/// ```
fn same_policy_rule(
    registry: &FirewallRule,
    com: &FirewallRule,
) -> bool {
    return registry.name == com.name
        && registry
            .application_name
            .eq_ignore_ascii_case(com.application_name.as_str())
        && registry.direction == com.direction
        && registry.action == com.action
        && registry.protocol == com.protocol
        && registry.local_ports == com.local_ports
        && registry.remote_ports == com.remote_ports
        && registry.networks == com.networks
        && registry.enabled == com.enabled;
}

/// What:
///     `current_refusal_context` reads Windows' outbound default and active network kinds.
/// Why:
///     The service asks about refusals differently when Windows lets unknown programs out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentRefusalContext(): RefusalContext // throws Error
/// ```
pub(crate) fn current_refusal_context() -> Result<RefusalContext, String> {
    let state = firewall_policy_state().map_err(|error| return error.to_string())?;
    // `Networks { ... }` copies the three active network flags from the policy state.
    let active_networks: Networks = Networks {
        domain: state.active_domain,
        private: state.active_private,
        public: state.active_public,
    };
    return Ok(RefusalContext {
        outbound_allows_without_rule: state.outbound_allows_without_rule,
        active_networks,
    });
}

/// What:
///     `unknown_rule_origins` lists event rule origins that name no cached local or policy rule.
///     `Vec<String>` owns the distinct unknown origins;
///     its sibling `&[String]` could not outlive the event batch.
/// Why:
///     A freshly added rule triggers one cache refresh,
///     while default block filters and third-party origins do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknownRuleOrigins(core: ServiceCore, connections: RefusedConnection[]): string[]
/// ```
pub(crate) fn unknown_rule_origins(
    core: &ServiceCore,
    connections: &[RefusedConnection],
) -> Vec<String> {
    // `Vec::new()` starts the empty owned list of distinct origins.
    let mut unknown: Vec<String> = Vec::new();
    for connection in connections {
        let Some(origin) = connection.filter_origin.as_deref() else {
            continue;
        };
        let trimmed: &str = origin.trim();
        if trimmed.is_empty() || is_default_block_filter_origin(trimmed) {
            continue;
        }
        let named: bool = core.refusal.names.iter().any(|entry| {
            return entry.unique_name.eq_ignore_ascii_case(trimmed)
                || entry.display_name.eq_ignore_ascii_case(trimmed);
        });
        if named {
            continue;
        }
        let in_rules: bool = core.refusal.rules.iter().any(|rule| {
            return rule.firewall_rule.name.eq_ignore_ascii_case(trimmed)
                || rule
                    .unique_name
                    .as_deref()
                    .is_some_and(|unique| return unique.eq_ignore_ascii_case(trimmed));
        });
        if in_rules {
            continue;
        }
        let already: bool = unknown
            .iter()
            .any(|seen| return seen.eq_ignore_ascii_case(trimmed));
        if !already {
            unknown.push(trimmed.to_string());
        }
    }
    return unknown;
}
