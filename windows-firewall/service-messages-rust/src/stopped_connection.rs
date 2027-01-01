//! What:
//!     The parts of a stopped connection that messages carry:
//!     the rule that stopped it and the end of it on this PC.
//! Why:
//!     A list shows the rule to a person,
//!     and the service compares both ends of the connection with the rules of Windows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type StoppingRule = { name: string; managed: boolean };
//! export type ConnectionEnd = { address: string; port: number };
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` is the library nearly every Rust program uses
///     to turn values into text formats and back.
///     Written above a type,
///     the two names make the code for both ways while the program is built.
/// Why:
///     The service and the commands are separate programs and send each other JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `JSON.stringify(rule)` and `JSON.parse(text)`.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `StoppingRule` is the rule of Windows,
///     of another program or of whoever manages the PC that stopped a connection.
/// Why:
///     A person can look a rule up by its name and change it,
///     but not one that a policy set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppingRule = { name: string; managed: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoppingRule {
    /// The name Windows shows for the rule,
    /// or empty when Windows does not say which rule it was.
    pub name: String,
    /// Whether whoever manages this PC set the rule,
    /// so nobody can change it here.
    pub managed: bool,
}

/// What:
///     `ConnectionEnd` is one end of a connection.
///     `Default` gives an empty one,
///     which stands for "not known".
/// Why:
///     A rule can be limited to one address or port of this PC,
///     and only a known end can be compared with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectionEnd = { address: string; port: number };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ConnectionEnd {
    /// The address as Windows writes it.
    pub address: String,
    /// The port,
    /// or 0 when it is not known.
    pub port: u16,
}
