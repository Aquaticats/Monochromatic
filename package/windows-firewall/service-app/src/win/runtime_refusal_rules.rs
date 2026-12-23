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
///     `refresh_known_rules` converts the local COM rules and parses the policy rules into the core's cache.
/// Why:
///     Refusal matching reads the cache and never enumerates rules during a refusal.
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
    // `Vec::new()` starts the matcher rule list empty before the conversions append rows.
    let mut rules: Vec<BlockingRule> = Vec::new();
    for rule in existing {
        rules.push(BlockingRule::from(rule));
    }
    for rule in registry.policy_rules {
        rules.push(rule);
    }
    core.known_blocking_rules = Arc::new(rules);
    core.known_rule_names = Arc::new(registry.names);
    return Ok(());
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
        let named: bool = core.known_rule_names.iter().any(|entry| {
            return entry.unique_name.eq_ignore_ascii_case(trimmed)
                || entry.display_name.eq_ignore_ascii_case(trimmed);
        });
        if named {
            continue;
        }
        let in_rules: bool = core.known_blocking_rules.iter().any(|rule| {
            return rule.name.eq_ignore_ascii_case(trimmed)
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
