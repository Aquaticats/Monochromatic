//! What:
//!     The one rule a person stores:
//!     allow or block,
//!     for one program file,
//!     a folder or visitors on a port,
//!     with how long it lasts and an optional port or address limit.
//! Why:
//!     The owner merged file and folder rules into one kind of rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Rule = {
//!   action: 'allow' | 'block';
//!   target: Target;
//!   expiry: Expiry;
//! };
//! ```

/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Both program and folder targets name a Windows path as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn a rule into stored JSON
///     and build it back from JSON.
/// Why:
///     Every stored rule lives in the one versioned JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// How many seconds of boot-start difference still counts as the same boot.
///
/// Windows works boot time out from the wall clock minus uptime,
/// and clock sync or rounding can shift that answer by a few seconds between two calls.
/// Five seconds covers those shifts,
/// while a real restart changes the boot start by far more.
///
/// `i64` is the type of the Unix time fields it compares,
/// so no cast is needed;
/// `u32` could not hold the subtraction result.
pub const BOOT_TIME_TOLERANCE_SECONDS: i64 = 5;

/// What:
///     `Action` is what a rule does:
///     allow the traffic or block it.
///     Its sibling is a bool,
///     which would make `true` mean allow without saying so at a call site.
/// Why:
///     Every rule and every exact Windows rule answers with one of these two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Action = 'allow' | 'block';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// The traffic is allowed.
    Allow,
    /// The traffic is blocked.
    Block,
}

/// What:
///     `Direction` says whether traffic leaves this PC or arrives at it.
///     Its sibling is a bool,
///     which would not say which side of the PC it names.
/// Why:
///     A program rule is outgoing traffic,
///     while a visitors rule on a port is incoming traffic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Direction = 'outgoing' | 'incoming';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Traffic from this PC to another computer.
    Outgoing,
    /// Traffic from another computer to this PC.
    Incoming,
}

/// What:
///     `Protocol` is the transport protocol one Windows rule covers:
///     any protocol,
///     TCP or UDP.
///     Its sibling is `PortProtocol`,
///     which leaves `Any` out for rules that name a port.
/// Why:
///     A Windows rule without a port may cover any protocol,
///     while a port needs one real protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Protocol = 'any' | 'tcp' | 'udp';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// Any transport protocol.
    Any,
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
}

/// What:
///     `PortProtocol` is the protocol of a rule that names a port:
///     TCP or UDP.
///     Its sibling `Protocol` also has `Any`,
///     which a port cannot use.
/// Why:
///     This makes a port without a real protocol impossible to write down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PortProtocol = 'tcp' | 'udp';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortProtocol {
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
}

/// What:
///     `PortLimit` is one port and the protocol that port uses.
///     Its sibling is a bare port number,
///     which could be paired with `Protocol::Any` by mistake.
/// Why:
///     Every stored and Windows rule that names a port also names TCP or UDP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PortLimit = { port: number; protocol: PortProtocol };
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct PortLimit {
    /// The port number;
    /// `u16` is the width Windows Firewall uses,
    /// where `u32` and `usize` would need narrowing.
    pub port: u16,
    /// TCP or UDP for this port.
    pub protocol: PortProtocol,
}

/// What:
///     `Limit` narrows a program rule to one other-side port or one address.
///     Its sibling is two optional fields,
///     which would allow an impossible port without a protocol.
/// Why:
///     The pop-up offers this program,
///     this program to a port,
///     or this program to an address,
///     while a folder answer always covers the whole folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Limit =
///   | { kind: 'port'; port: { port: PortLimit } }
///   | { kind: 'address'; address: { address: string } };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Limit {
    /// Limits the rule to one port on the other side,
    /// with the protocol that port uses.
    Port {
        /// The other-side port and its protocol.
        port: PortLimit,
    },
    /// Limits the rule to one other-side address.
    Address {
        /// The other-side address text.
        address: String,
    },
}

/// What:
///     `Target` names what a rule covers:
///     one program file,
///     a folder with everything in it,
///     or visitors on a port.
///     Its siblings are three separate record types,
///     which would let a stored rule forget which fields belong together.
/// Why:
///     The owner asked for one kind of rule over all three targets;
///     direction and port side follow from the target instead of being stored twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Target =
///   | { kind: 'program'; path: WindowsPath; signer?: string; limit?: Limit }
///   | { kind: 'folder'; path: WindowsPath }
///   | { kind: 'port'; port: number; protocol: PortProtocol };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    /// One outgoing program file.
    Program {
        /// The exact file path at the time the rule was made.
        path: WindowsPath,
        /// The valid signing company recorded with it,
        /// or `None` when it had no valid signature.
        ///
        /// `String` is owned text so the rule keeps it after the caller returns;
        /// `&str` would borrow from a file scan that is gone.
        signer: Option<String>,
        /// An optional other-side port or address limit.
        limit: Option<Limit>,
    },
    /// A folder and every file under it,
    /// outgoing,
    /// with no limit,
    /// because no command and no pop-up answer limits a folder.
    Folder {
        /// The folder path.
        path: WindowsPath,
    },
    /// Visitors coming in on one port of this PC.
    Port {
        /// This PC's local port;
        /// `u16` is the width Windows Firewall uses,
        /// where `u32` and `usize` would need narrowing.
        port: u16,
        /// TCP or UDP for this local port.
        protocol: PortProtocol,
    },
}

/// The direction and limit a target implies.
impl Target {
    /// What:
    ///     `direction` says whether the target is outgoing or incoming traffic.
    /// Why:
    ///     Storing direction beside the target would let the two disagree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// direction(): Direction
    /// ```
    pub fn direction(&self) -> Direction {
        // `match` reads the target case without copying its owned path.
        match self {
            Target::Program {
                ..
            }
            | Target::Folder {
                ..
            } => return Direction::Outgoing,
            Target::Port {
                ..
            } => return Direction::Incoming,
        }
    }

    /// What:
    ///     `limit` lends the optional other-side limit of a program target.
    /// Why:
    ///     Conflict checks compare whether one rule's limit covers another's,
    ///     and a folder has no limit to lend.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// limit(): Limit | undefined
    /// ```
    pub fn limit(&self) -> Option<&Limit> {
        // Only a program target carries an optional limit.
        match self {
            Target::Program {
                limit,
                ..
            } => return limit.as_ref(),
            Target::Folder {
                ..
            }
            | Target::Port {
                ..
            } => return None,
        }
    }
}

/// What:
///     `Expiry` says how long an answer lasts:
///     until a time,
///     until the PC restarts,
///     or forever.
///     Its sibling is a bare timestamp,
///     which could not say whether a restart ends it.
/// Why:
///     The pop-up offers exactly these three kinds of duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expiry =
///   | { at: { unix_seconds: number } }
///   | { until_restart: { boot_started_unix_seconds: number } }
///   | 'forever';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expiry {
    /// Lasts while `now` is before this Unix time in seconds.
    At {
        /// The Unix time in seconds when the rule stops applying;
        /// `i64` can name times before 1970 and after 2038,
        /// where `u32` could not.
        unix_seconds: i64,
    },
    /// Lasts until the PC restarts,
    /// measured against the boot start stored when the rule was made.
    UntilRestart {
        /// The Unix time in seconds when the PC had started when this answer was given.
        boot_started_unix_seconds: i64,
    },
    /// Never ends by itself.
    Forever,
}

/// What:
///     `Networks` says which Windows network profiles a rule applies to:
///     domain,
///     private and public.
///     Its sibling is one string per network,
///     which would not keep the three together as one value.
/// Why:
///     A program rule applies on every network,
///     while a visitors rule applies only on the home private network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Networks = { domain: boolean; private: boolean; public: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Networks {
    /// The Windows domain network profile.
    pub domain: bool,
    /// The Windows private (home) network profile.
    pub private: bool,
    /// The Windows public (untrusted) network profile.
    pub public: bool,
}

/// The two network sets this crate writes.
impl Networks {
    /// What:
    ///     `Networks::ALL` covers domain,
    ///     private and public networks.
    /// Why:
    ///     Program and folder rules are about a program going out on every network.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static readonly ALL = { domain: true, private: true, public: true };
    /// ```
    pub const ALL: Self = Self {
        domain: true,
        private: true,
        public: true,
    };

    /// What:
    ///     `Networks::HOME` covers only Windows' private network profile.
    /// Why:
    ///     Visitors on a port are let in from the home network,
    ///     which Windows names with the private profile and the local subnet address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static readonly HOME = { domain: false, private: true, public: false };
    /// ```
    pub const HOME: Self = Self {
        domain: false,
        private: true,
        public: false,
    };
}

/// What:
///     `Rule` is the one stored answer:
///     what it does,
///     what it covers,
///     and how long it lasts.
/// Why:
///     It is the unit every command adds or deletes and the reconciler turns into Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Rule {
///   constructor(
///     readonly action: Action,
///     readonly target: Target,
///     readonly expiry: Expiry,
///   ) {}
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// Whether matching traffic is allowed or blocked.
    pub action: Action,
    /// What the rule covers,
    /// including its direction and limit.
    pub target: Target,
    /// When the rule stops applying.
    pub expiry: Expiry,
}

/// Building and checking a rule.
impl Rule {
    /// What:
    ///     `Rule::new` builds a rule from its action,
    ///     target and expiry.
    /// Why:
    ///     Callers name the one target and duration they chose without extra empty fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(action: Action, target: Target, expiry: Expiry): Rule
    /// ```
    pub fn new(
        action: Action,
        target: Target,
        expiry: Expiry,
    ) -> Self {
        // `Self { ... }` builds the record from the three fields.
        return Self {
            action,
            target,
            expiry,
        };
    }

    /// What:
    ///     `is_active` says whether the rule still applies at `now_unix_seconds`,
    ///     with `current_boot_started_unix_seconds` telling when this PC started.
    /// Why:
    ///     The time is passed in rather than read inside,
    ///     so tests and callers use one clock,
    ///     and an answer given after a restart still lasts until the next one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isActive(nowUnixSeconds: number, currentBootStartedUnixSeconds: number): boolean
    /// ```
    pub fn is_active(
        &self,
        now_unix_seconds: i64,
        current_boot_started_unix_seconds: i64,
    ) -> bool {
        // `match` over `&self.expiry` borrows the enum and picks one arm exhaustively.
        match &self.expiry {
            Expiry::At {
                unix_seconds,
            } => return now_unix_seconds < *unix_seconds,
            Expiry::UntilRestart {
                boot_started_unix_seconds,
            } => {
                // `abs()` turns a difference either way into a distance;
                // the stored and current boot starts are the same boot within the tolerance.
                let distance: i64 = boot_started_unix_seconds - current_boot_started_unix_seconds;
                return distance.abs() <= BOOT_TIME_TOLERANCE_SECONDS;
            }
            Expiry::Forever => return true,
        }
    }
}

/// What:
///     `remove_ended` deletes rules that expired at `now_unix_seconds` or belong to another boot.
/// Why:
///     The service removes answers that ended so they stop appearing in `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeEnded(rules: Rule[], nowUnixSeconds: number, currentBootStartedUnixSeconds: number): void
/// ```
pub fn remove_ended(
    rules: &mut Vec<Rule>,
    now_unix_seconds: i64,
    current_boot_started_unix_seconds: i64,
) {
    // Build a fresh list of the rules that still apply, then move it back into the caller's list;
    // no closure is needed, which the repository's closure check asks for.
    let mut kept: Vec<Rule> = Vec::new();
    for rule in rules.drain(..) {
        if rule.is_active(now_unix_seconds, current_boot_started_unix_seconds) {
            kept.push(rule);
        }
    }
    *rules = kept;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "rule_tests.rs"]
mod tests;
