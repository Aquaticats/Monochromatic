//! What:
//!     Turning one refused connection or one undecided question event into the
//!     matcher's traffic value and deciding why Windows refused it.
//! Why:
//!     The refusal recorder and the pop-up answer check need the same conversion
//!     and decision,
//!     kept pure so both are tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function classifyConnection(connection: RefusedConnection, context: RefusalContext, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause
//! export function classifyEvent(event: UndecidedEvent, context: RefusalContext, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause
//! ```

/// What:
///     `std::sync::Arc` shares the cached rule lists between the core and its worker clones.
/// Why:
///     Cloning the core for a folder worker must not copy thousands of rule strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared immutable reference across threads.
/// ```
use std::sync::Arc;

/// What:
///     `wfwc_rule_core::Networks` is the set of network kinds Windows has.
/// Why:
///     The refusal context and every rule carry which network kinds are active or covered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Networks } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Networks;
/// What:
///     `wfwc_service_messages::{ RefusalProtocol, UndecidedEvent }` are the refused protocol and question values.
/// Why:
///     A question event's protocol and ports become the matcher's traffic value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalProtocol, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    RefusalProtocol,
    UndecidedEvent,
};
/// What:
///     `wfwc_windows_access::{ BlockCause, BlockingRule, BlockingRuleName, ConnectionProtocol, RefusedConnection, RefusedTraffic, block_cause_for_refusal_with_names }`
///     are the refusal row,
///     matcher rule and cause decision.
/// Why:
///     This module converts service values into the matcher's input and calls that one decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockCause, BlockingRule, BlockingRuleName, ConnectionProtocol, RefusedConnection, RefusedTraffic, blockCauseForRefusalWithNames } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    BlockCause,
    BlockingRule,
    BlockingRuleName,
    ConnectionProtocol,
    RefusedConnection,
    RefusedTraffic,
    block_cause_for_refusal_with_names,
};

/// What:
///     `RefusalContext` is the PC state the refusal decision needs:
///     whether Windows lets unknown programs out and which network kinds are active.
///     Its sibling is `FirewallPolicyState`,
///     which also carries firewall-enabled flags and policy override.
/// Why:
///     The runtime reads this state for each refusal batch and tests set it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusalContext = { outboundAllowsWithoutRule: boolean; activeNetworks: Networks };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RefusalContext {
    /// Whether Windows allows outgoing traffic that no rule speaks about.
    pub outbound_allows_without_rule: bool,
    /// The network kinds this PC is on now.
    pub active_networks: Networks,
}

/// What:
///     The `Default` implementation gives the state existing Linux tests assume:
///     Windows blocks unknown outgoing traffic and all network kinds are active.
/// Why:
///     A test that does not set the context still checks rule matching and questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultRefusalContext = { outboundAllowsWithoutRule: false, activeNetworks: { domain: true, private: true, public: true } };
/// ```
impl Default for RefusalContext {
    /// What:
    ///     `default` returns the block-default,
    ///     all-networks context.
    /// Why:
    ///     Every `ServiceCore::new` starts with this context until the runtime sets Windows' state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// default(): RefusalContext
    /// ```
    fn default() -> Self {
        return Self {
            outbound_allows_without_rule: false,
            active_networks: Networks {
                domain: true,
                private: true,
                public: true,
            },
        };
    }
}

/// What:
///     `RefusalCache` holds the cached Windows rules,
///     the registry name map and the current outbound and network state.
/// Why:
///     The core carries these values together for every refusal decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusalCache = { rules: Arc<BlockingRule[]>; names: Arc<BlockingRuleName[]>; context: RefusalContext };
/// ```
#[derive(Clone, Debug)]
pub struct RefusalCache {
    /// The cached rules converted for refusal matching.
    pub rules: Arc<Vec<BlockingRule>>,
    /// The registry rule-id to display-name map for the event's filter origin.
    pub names: Arc<Vec<BlockingRuleName>>,
    /// Windows' outbound default and active network kinds for refusal decisions.
    pub context: RefusalContext,
}

/// What:
///     `Default` starts with empty caches and the block-default all-networks context.
/// Why:
///     Every new core has no rules cached until the runtime refreshes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// default(): RefusalCache
/// ```
impl Default for RefusalCache {
    /// What:
    ///     `default` builds the empty caches and default context.
    /// Why:
    ///     Existing Linux tests start from this same state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// default(): RefusalCache
    /// ```
    fn default() -> Self {
        return Self {
            rules: Arc::new(Vec::new()),
            names: Arc::new(Vec::new()),
            context: RefusalContext::default(),
        };
    }
}

/// What:
///     `connection_protocol` maps a message protocol to the event parser's protocol value.
///     `ConnectionProtocol` is the matcher's protocol type;
///     its sibling `RefusalProtocol` belongs to the wire messages.
/// Why:
///     A queued question carries the message protocol and the matcher compares event protocol values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionProtocol(protocol: RefusalProtocol): ConnectionProtocol
/// ```
fn connection_protocol(protocol: RefusalProtocol) -> ConnectionProtocol {
    // `match` maps the three protocol cases one for one.
    return match protocol {
        RefusalProtocol::Tcp => ConnectionProtocol::Tcp,
        RefusalProtocol::Udp => ConnectionProtocol::Udp,
        RefusalProtocol::Other(number) => ConnectionProtocol::Other(number),
    };
}

/// What:
///     `connection_traffic` builds the matcher's traffic value from one refused connection row.
/// Why:
///     Recording a refusal needs the event's addresses,
///     ports,
///     protocol and filter origin matched against the cached rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionTraffic(connection: RefusedConnection, context: RefusalContext): RefusedTraffic
/// ```
pub fn connection_traffic(
    connection: &RefusedConnection,
    context: &RefusalContext,
) -> RefusedTraffic {
    return RefusedTraffic {
        program: connection.program.clone(),
        direction: connection.direction,
        local_address: connection.local_address.clone(),
        local_port: connection.local_port,
        remote_address: connection.remote_address.clone(),
        remote_port: connection.remote_port,
        protocol: connection.protocol,
        filter_origin: connection.filter_origin.clone(),
        active_networks: context.active_networks,
        outbound_allows_without_rule: context.outbound_allows_without_rule,
    };
}

/// What:
///     `event_traffic` builds the matcher's traffic value from one queued question event.
/// Why:
///     A rule added while the pop-up was open must be checked against the same connection the question asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventTraffic(event: UndecidedEvent, context: RefusalContext): RefusedTraffic
/// ```
pub fn event_traffic(
    event: &UndecidedEvent,
    context: &RefusalContext,
) -> RefusedTraffic {
    return RefusedTraffic {
        program: event.program.as_str().to_string(),
        direction: event.direction,
        local_address: event.local.address.clone(),
        local_port: event.local.port,
        remote_address: event.remote_address.clone(),
        remote_port: event.port,
        protocol: connection_protocol(event.protocol),
        // A queued question exists only because no rule origin named a blocker when it was asked.
        filter_origin: None,
        active_networks: context.active_networks,
        outbound_allows_without_rule: context.outbound_allows_without_rule,
    };
}

/// What:
///     `classify_connection` decides why Windows refused one connection row.
///     `BlockCause` is the rule or nothing-allows answer;
///     its sibling `Option<BlockCause>` would leave the caller without an answer.
/// Why:
///     The refusal recorder asks the cached rules through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyConnection(connection: RefusedConnection, context: RefusalContext, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause
/// ```
pub fn classify_connection(
    connection: &RefusedConnection,
    context: &RefusalContext,
    rules: &[BlockingRule],
    names: &[BlockingRuleName],
) -> BlockCause {
    // `connection_traffic` converts the event row into the fields the matcher reads.
    let traffic: RefusedTraffic = connection_traffic(connection, context);
    return block_cause_for_refusal_with_names(&traffic, rules, names);
}

/// What:
///     `classify_event` decides whether a rule now blocks the connection one question asks about.
///     `BlockCause` is that answer;
///     its sibling `Option<BlockCause>` would make "no rule" implicit.
/// Why:
///     The countdown must store no decision when a rule was added while the window stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyEvent(event: UndecidedEvent, context: RefusalContext, rules: BlockingRule[], names: BlockingRuleName[]): BlockCause
/// ```
pub fn classify_event(
    event: &UndecidedEvent,
    context: &RefusalContext,
    rules: &[BlockingRule],
    names: &[BlockingRuleName],
) -> BlockCause {
    let traffic: RefusedTraffic = event_traffic(event, context);
    return block_cause_for_refusal_with_names(&traffic, rules, names);
}
