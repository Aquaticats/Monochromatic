//! The rule model:
//! plain data,
//! no COM,
//! no I/O.
//!
//! Everything here is deliberately free of `windows` types so the reconciler and
//! its tests can run on any platform and without a firewall.
//! `backend_com.rs` is the only place that knows these values map onto `NET_FW_*` constants.

/// What:
///     `use serde::{ Deserialize, Serialize, };` imports `Deserialize`,
///     `Serialize` from Serde's `Serialize` and `Deserialize` derive macros and traits for turning types into data formats such as JSON.
/// Why:
///     This file needs `Deserialize`,
///     `Serialize` for its job:
///     The rule model:
///     plain data,
///     no COM,
///     no I/O.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Which way traffic is flowing,
/// from the machine's point of view.
///
/// What:
///           A "fieldless" enum — the variants carry no payload,
///         so this is just a named integer,
///         and `Copy` means passing it around never moves it.
/// Why:
///            Direction is a closed set of two;
///         modelling it as a type instead of a bool or string makes `Direction::In` unmistakable at call sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Direction = "in" | "out";
/// // With a real runtime representation and exhaustive matching.
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// What:
    ///     `In` is the `Direction` variant for in.
    /// Why:
    ///     It names one allowed case of `Direction`,
    ///     so code that matches on `Direction` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "In" }
    /// ```
    In,
    /// What:
    ///     `Out` is the `Direction` variant for out.
    /// Why:
    ///     It names one allowed case of `Direction`,
    ///     so code that matches on `Direction` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Out" }
    /// ```
    Out,
}

/// What:
///     `impl Direction` adds the inherent methods and constants of `Direction`.
/// Why:
///     It gives `Direction` the operations it needs for its job in this file:
///     The rule model:
///     plain data,
///     no COM,
///     no I/O.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Direction`
/// ```
impl Direction {
    /// The `NET_FW_RULE_DIRECTION` value.
    /// Kept here rather than in the COM backend so the mapping is visible next to the type it describes;
    /// the backend wraps it in the newtype.
    pub const fn as_com(self) -> i32 {
        match self {
            // NET_FW_RULE_DIR_IN
            Self::In => return 1,
            // NET_FW_RULE_DIR_OUT
            Self::Out => return 2,
        }
    }

    /// What:
    ///     `pub const fn from_com(v: i32) -> Option<Self>` computes `from com` as part of this file.
    /// Why:
    ///     This file needs `from_com` to from com as part of its job:
    ///     The rule model:
    ///     plain data,
    ///     no COM,
    ///     no I/O.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from_com(v: i32): Self | undefined;
    /// ```
    pub const fn from_com(v: i32) -> Option<Self> {
        match v {
            1 => return Some(Self::In),
            2 => return Some(Self::Out),
            _ => return None,
        }
    }

    /// Short uppercase token used inside generated rule names.
    pub const fn token(self) -> &'static str {
        match self {
            Self::In => return "IN",
            Self::Out => return "OUT",
        }
    }
}

/// What the firewall does with matching traffic.
///
/// Note there is no `Allow` vs `AllowSecure` distinction here:
/// wfwc does not create IPsec-authenticated rules,
/// so `NET_FW_ACTION_ALLOW` is the only allow form we ever write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// What:
    ///     `Allow` is the `Action` variant for allow.
    /// Why:
    ///     It names one allowed case of `Action`,
    ///     so code that matches on `Action` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Allow" }
    /// ```
    Allow,
    /// What:
    ///     `Block` is the `Action` variant for block.
    /// Why:
    ///     It names one allowed case of `Action`,
    ///     so code that matches on `Action` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Block" }
    /// ```
    Block,
}

/// What:
///     `impl Action` adds the inherent methods and constants of `Action`.
/// Why:
///     It gives `Action` the operations it needs for its job in this file:
///     The rule model:
///     plain data,
///     no COM,
///     no I/O.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Action`
/// ```
impl Action {
    /// What:
    ///     `pub const fn as_com(self) -> i32` computes `as com` as part of this file.
    /// Why:
    ///     This file needs `as_com` to as com as part of its job:
    ///     The rule model:
    ///     plain data,
    ///     no COM,
    ///     no I/O.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function as_com(self): number;
    /// ```
    pub const fn as_com(self) -> i32 {
        match self {
            // NET_FW_ACTION_BLOCK
            Self::Block => return 0,
            // NET_FW_ACTION_ALLOW
            Self::Allow => return 1,
        }
    }

    /// What:
    ///     `pub const fn from_com(v: i32) -> Option<Self>` computes `from com` as part of this file.
    /// Why:
    ///     This file needs `from_com` to from com as part of its job:
    ///     The rule model:
    ///     plain data,
    ///     no COM,
    ///     no I/O.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from_com(v: i32): Self | undefined;
    /// ```
    pub const fn from_com(v: i32) -> Option<Self> {
        match v {
            0 => return Some(Self::Block),
            1 => return Some(Self::Allow),
            _ => return None,
        }
    }

    /// What:
    ///     `pub const fn token(self) -> &'static str` computes `token` as part of this file.
    /// Why:
    ///     This file needs `token` to token as part of its job:
    ///     The rule model:
    ///     plain data,
    ///     no COM,
    ///     no I/O.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function token(self): 'static str;
    /// ```
    pub const fn token(self) -> &'static str {
        match self {
            Self::Allow => return "ALLOW",
            Self::Block => return "BLOCK",
        }
    }
}

/// The set of network profiles a rule applies to.
///
/// What:
///           A newtype over a bitmask.
///         `pub struct X(pub i32)` is a tuple struct with one field — a distinct type at compile time,
///         an `i32` at runtime.
/// Why:
///            `Profiles` and a raw `i32` are both 4 bytes,
///         but only one of them can be passed to a function expecting a protocol number by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has no zero-cost newtype; the usual trick is a branded type:
/// type Profiles = number & { __brand: "Profiles" };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Profiles(/** profile bitmask */ pub i32);

/// What:
///     `impl Profiles` adds the inherent methods and constants of `Profiles`.
/// Why:
///     It gives `Profiles` the operations it needs for its job in this file:
///     The rule model:
///     plain data,
///     no COM,
///     no I/O.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Profiles`
/// ```
impl Profiles {
    /// What:
    ///     `pub const DOMAIN: Self = Self(1)` is the bit for Windows' domain profile;
    ///     its siblings are `PRIVATE` and `PUBLIC`,
    ///     and `Self` is the `Profiles` newtype over an `i32` bitmask.
    /// Why:
    ///     It matches `NET_FW_PROFILE2_DOMAIN` so rules and policy checks use the same bit Windows does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const DOMAIN = 1;
    /// ```
    pub const DOMAIN: Self = Self(1);
    /// What:
    ///     `pub const PRIVATE: Self = Self(2)` is the bit for Windows' private (home or work) profile;
    ///     its siblings are `DOMAIN` and `PUBLIC`,
    ///     and `Self` is the `Profiles` newtype over an `i32` bitmask.
    /// Why:
    ///     It matches `NET_FW_PROFILE2_PRIVATE` so rules and policy checks use the same bit Windows does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const PRIVATE = 2;
    /// ```
    pub const PRIVATE: Self = Self(2);
    /// What:
    ///     `pub const PUBLIC: Self = Self(4)` is the bit for Windows' public (untrusted) profile;
    ///     its siblings are `DOMAIN` and `PRIVATE`,
    ///     and `Self` is the `Profiles` newtype over an `i32` bitmask.
    /// Why:
    ///     It matches `NET_FW_PROFILE2_PUBLIC` so rules and policy checks use the same bit Windows does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const PUBLIC = 4;
    /// ```
    pub const PUBLIC: Self = Self(4);
    /// `NET_FW_PROFILE2_ALL` is 0x7FFFFFFF,
    /// not `1|2|4`.
    /// Using the documented sentinel rather than the union matters:
    /// a rule stored with the sentinel stays "all profiles" if Microsoft ever defines a fourth profile,
    /// whereas `7` would silently become "the first three of four".
    pub const ALL: Self = Self(0x7FFF_FFFF);

    /// What:
    ///     `pub const fn contains( self, other: Self, ) -> bool` computes `contains` as part of this file.
    /// Why:
    ///     This file needs `contains` to contains as part of its job:
    ///     The rule model:
    ///     plain data,
    ///     no COM,
    ///     no I/O.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function contains(self, other: Self,): boolean;
    /// ```
    pub const fn contains(
        self,
        other: Self,
    ) -> bool {
        // `ALL` is a sentinel, not a superset mask, so it needs its own arm:
        // `0x7FFFFFFF & 1 == 1` happens to work, but relying on that would break
        // the moment the sentinel changes.
        return self.0 == Self::ALL.0 || (self.0 & other.0) == other.0;
    }

    /// Human-readable list,
    /// e.g. `"domain,private"`.
    /// Used by `wfwc rules` and by the `explain` output.
    pub fn label(self) -> String {
        if self.0 == Self::ALL.0 {
            return "all".to_string();
        }
        let mut parts = Vec::new();
        if self.contains(Self::DOMAIN) {
            parts.push("domain");
        }
        if self.contains(Self::PRIVATE) {
            parts.push("private");
        }
        if self.contains(Self::PUBLIC) {
            parts.push("public");
        }
        if parts.is_empty() {
            return format!("0x{:X}", self.0);
        } else {
            return parts.join(",");
        }
    }
}

/// Where a rule came from.
/// Stored in the rule's description so the reconciler
/// can tell a hand-made `wfwc allow` or `wfwc block` rule from something a watch generated,
/// and so a watch-derived rule can name its owning watch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Origin {
    /// Created by `wfwc allow` or `wfwc block`.
    /// The reconciler never touches these.
    Manual,
    /// Created by a watch.
    /// `w` is the owning watch's id;
    /// the reconciler will delete this rule if the watch stops claiming the program.
    Watch {
        /** owning watch id */
        w: String,
    },
}

/// IP protocol number the firewall uses for "any protocol".
pub const PROTOCOL_ANY: i32 = 256;
/// IP protocol number of TCP.
pub const PROTOCOL_TCP: i32 = 6;
/// IP protocol number of UDP.
pub const PROTOCOL_UDP: i32 = 17;

/// Everything a rule can restrict beyond program,
/// direction and action.
///
/// Every field is kept so that `wfwc undo` can rebuild a removed rule as it was.
/// An empty string means the rule does not restrict that property.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RuleDetail {
    /// IP protocol number,
    /// or `PROTOCOL_ANY`.
    pub protocol: i32,
    /// Ports on this computer,
    /// such as `22,6739` or `5000-5010`.
    pub local_ports: String,
    /// Ports on the other computer.
    pub remote_ports: String,
    /// Addresses of this computer.
    pub local_addresses: String,
    /// Addresses of the other computer,
    /// such as `LocalSubnet`.
    pub remote_addresses: String,
    /// ICMP type and code list.
    pub icmp: String,
    /// Interface kinds,
    /// such as `Wireless` or `All`.
    pub interface_types: String,
    /// Named network adapters.
    pub interfaces: Vec<String>,
    /// Whether unsolicited traffic may cross a router to reach the program.
    pub edge_traversal: bool,
    /// The finer edge traversal setting.
    pub edge_traversal_options: i32,
    /// Store app the rule is limited to.
    pub package_id: String,
    /// Account that owns the rule.
    pub user_owner: String,
    /// Accounts the rule applies to,
    /// as a security descriptor.
    pub user_authorized: String,
    /// Remote computers the rule applies to.
    pub remote_users_authorized: String,
    /// Remote machines the rule applies to.
    pub remote_machines_authorized: String,
    /// Required connection security level.
    pub secure_flags: i32,
}

/// What:
///     `impl Default for RuleDetail` provides the `Default` behavior for `RuleDetail`.
/// Why:
///     It supplies the default value `RuleDetail::default()` returns when callers omit one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RuleDetail implements Default { /* methods */ }
/// ```
impl Default for RuleDetail {
    /// What:
    ///     `fn default() -> Self` computes `default` as part of this file.
    /// Why:
    ///     This file needs `default` to default as part of its job:
    ///     The rule model:
    ///     plain data,
    ///     no COM,
    ///     no I/O.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function default(): Self;
    /// ```
    fn default() -> Self {
        return Self {
            protocol: PROTOCOL_ANY,
            local_ports: String::new(),
            remote_ports: String::new(),
            local_addresses: String::new(),
            remote_addresses: String::new(),
            icmp: String::new(),
            interface_types: String::new(),
            interfaces: Vec::new(),
            edge_traversal: false,
            edge_traversal_options: 0,
            package_id: String::new(),
            user_owner: String::new(),
            user_authorized: String::new(),
            remote_users_authorized: String::new(),
            remote_machines_authorized: String::new(),
            secure_flags: 0,
        };
    }
}

/// A firewall rule as wfwc understands it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The 12-hex-character identity wfwc embeds in the rule name.
    /// `None` for rules wfwc did not create (visible via `wfwc rules --all`).
    pub id: Option<String>,
    /// `INetFwRule::Name` — the firewall's *display* name.
    /// Not unique,
    /// not stable,
    /// locale-dependent for built-in rules.
    /// Never use it as a key;
    /// see `identity.rs` for why wfwc embeds its own id here instead.
    pub name: String,
    /// `INetFwRule::Description`.
    /// For wfwc rules this holds the JSON metadata blob that `identity.rs` encodes and decodes.
    pub description: String,
    /// `INetFwRule::Grouping`.
    /// wfwc rules carry the literal string `wfwc`.
    pub grouping: String,
    /// `INetFwRule::ApplicationName` — the absolute path to the executable.
    /// Must NOT carry a `\\?\` prefix;
    /// see `scan_path.rs`.
    pub program: Option<String>,
    /// `INetFwRule::ServiceName`.
    /// Only set by `wfwc lockdown`,
    /// which scopes its svchost rules to individual services rather than allowing every service hosted in svchost.exe.
    pub service: Option<String>,
    /// What:
    ///     `direction: Direction` holds direction as a `Direction` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records direction for `Rule`;
    ///     `Direction` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Direction
    /// ```
    pub direction: Direction,
    /// What:
    ///     `action: Action` holds action as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records action for `Rule`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub action: Action,
    /// What:
    ///     `profiles: Profiles` holds profiles as a `Profiles` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records profiles for `Rule`;
    ///     `Profiles` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Profiles
    /// ```
    pub profiles: Profiles,
    /// What:
    ///     `enabled: bool` holds enabled as a boolean `bool` with only `true` and `false` (Rust has no other boolean type).
    /// Why:
    ///     It records enabled for `Rule`;
    ///     `bool` is used because the flag has exactly two states,
    ///     so a boolean makes the choice explicit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// boolean
    /// ```
    pub enabled: bool,
    /// Protocol,
    /// ports,
    /// addresses and the other restrictions.
    pub detail: RuleDetail,
}

/// What:
///     `impl Rule` adds the inherent methods and constants of `Rule`.
/// Why:
///     It gives `Rule` the operations it needs for its job in this file:
///     The rule model:
///     plain data,
///     no COM,
///     no I/O.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Rule`
/// ```
impl Rule {
    /// True for rules Windows ships:
    /// their group is a reference into a system file,
    /// such as `@FirewallAPI.dll,-1`.
    pub fn is_windows_builtin(&self) -> bool {
        return self.grouping.starts_with('@') && !self.grouping.starts_with("@{");
    }

    /// True when this rule carries wfwc's group tag.
    /// A cheap first-pass filter
    /// before the more expensive description parse — most of the ~500 rules on
    /// a real machine are rejected by this one string compare.
    pub fn is_wfwc_grouped(&self) -> bool {
        return self.grouping == crate::GROUP;
    }
}

// Tests live in a sibling file, per the repository convention. `#[path]` points
// at it explicitly because it is not a subdirectory module, and `#[cfg(test)]`
// keeps it out of the shipped binary entirely.
//
// In TS you'd write (pseudocode):
// ```ts
// // `model.test.ts` next to `model.ts`, except the test module can reach
// // private items in its parent, so there is no need to export anything just
// // to test it.
// ```
/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `model.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
