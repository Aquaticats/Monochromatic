//! What:
//!     Mapping between the rule core's `Protocol` enum and Windows' protocol numbers.
//! Why:
//!     `INetFwRule.Protocol` stores a number while wfwc's rules use the enum,
//!     and this mapping has no Windows call so it is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function protocolNumber(protocol: Protocol): number
//! export function protocolFromNumber(number: number): Protocol
//! ```

/// What:
///     `crate::firewall_rule::{ PROTOCOL_ANY, PROTOCOL_TCP, PROTOCOL_UDP, RuleNotExpressible }`
///     name the Windows protocol numbers and the refusal value.
/// Why:
///     The numeric values are the protocol numbers Windows stores in one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_ANY, PROTOCOL_TCP, PROTOCOL_UDP, RuleNotExpressible } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    PROTOCOL_ANY,
    PROTOCOL_TCP,
    PROTOCOL_UDP,
    RuleNotExpressible,
};
/// What:
///     `wfwc_rule_core::Protocol` is the rule core's protocol enum.
/// Why:
///     This module translates that enum to and from Windows' protocol number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Protocol } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Protocol;

/// What:
///     `protocol_number` maps a `Protocol` to Windows' numeric protocol value.
/// Why:
///     `INetFwRule.Protocol` stores a number while wfwc's rules use the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolNumber(protocol: Protocol): number
/// ```
pub(crate) fn protocol_number(protocol: Protocol) -> i32 {
    // `match` reads the protocol enum; each arm returns its Windows number.
    return match protocol {
        Protocol::Any => PROTOCOL_ANY,
        Protocol::Tcp => PROTOCOL_TCP,
        Protocol::Udp => PROTOCOL_UDP,
    };
}

/// What:
///     `protocol_from_number` maps Windows' numeric protocol to `Protocol`,
///     refusing ICMP and any other protocol `WindowsRule` cannot name.
/// Why:
///     An ICMP rule has no `Protocol` variant and must not be called equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolFromNumber(number: number): Protocol
/// ```
pub(crate) fn protocol_from_number(number: i32) -> Result<Protocol, RuleNotExpressible> {
    // `match` reads the numeric protocol; other numbers are refused with the property name.
    return match number {
        PROTOCOL_ANY => Ok(Protocol::Any),
        PROTOCOL_TCP => Ok(Protocol::Tcp),
        PROTOCOL_UDP => Ok(Protocol::Udp),
        _ => Err(RuleNotExpressible::new("protocol")),
    };
}
