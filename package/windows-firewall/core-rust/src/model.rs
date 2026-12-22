//! The rule model: plain data, no COM, no I/O.
//!
//! Everything here is deliberately free of `windows` types so the reconciler and
//! its tests can run on any platform and without a firewall. `backend_com.rs`
//! is the only place that knows these values map onto `NET_FW_*` constants.

use serde::{Deserialize, Serialize};

/// Which way traffic is flowing, from the machine's point of view.
///
/// What:   A "fieldless" enum — the variants carry no payload, so this is just a
///         named integer, and `Copy` means passing it around never moves it.
/// Why:    Direction is a closed set of two; modelling it as a type instead of a
///         bool or string makes `Direction::In` unmistakable at call sites.
/// TS map: `type Direction = "in" | "out"`, but with a real runtime
///         representation and exhaustive matching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    In,
    Out,
}

impl Direction {
    /// The `NET_FW_RULE_DIRECTION` value. Kept here rather than in the COM
    /// backend so the mapping is visible next to the type it describes; the
    /// backend wraps it in the newtype.
    pub const fn as_com(self) -> i32 {
        match self {
            // NET_FW_RULE_DIR_IN
            Self::In => 1,
            // NET_FW_RULE_DIR_OUT
            Self::Out => 2,
        }
    }

    pub const fn from_com(v: i32) -> Option<Self> {
        match v {
            1 => Some(Self::In),
            2 => Some(Self::Out),
            _ => None,
        }
    }

    /// Short uppercase token used inside generated rule names.
    pub const fn token(self) -> &'static str {
        match self {
            Self::In => "IN",
            Self::Out => "OUT",
        }
    }
}

/// What the firewall does with matching traffic.
///
/// Note there is no `Allow` vs `AllowSecure` distinction here: wfwc does not
/// create IPsec-authenticated rules, so `NET_FW_ACTION_ALLOW` is the only allow
/// form we ever write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Allow,
    Block,
}

impl Action {
    pub const fn as_com(self) -> i32 {
        match self {
            // NET_FW_ACTION_BLOCK
            Self::Block => 0,
            // NET_FW_ACTION_ALLOW
            Self::Allow => 1,
        }
    }

    pub const fn from_com(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Block),
            1 => Some(Self::Allow),
            _ => None,
        }
    }

    pub const fn token(self) -> &'static str {
        match self {
            Self::Allow => "ALLOW",
            Self::Block => "BLOCK",
        }
    }
}

/// The set of network profiles a rule applies to.
///
/// What:   A newtype over a bitmask. `pub struct X(pub i32)` is a tuple struct
///         with one field — a distinct type at compile time, an `i32` at runtime.
/// Why:    `Profiles` and a raw `i32` are both 4 bytes, but only one of them can
///         be passed to a function expecting a protocol number by mistake.
/// TS map: TS has no zero-cost newtype; the usual trick is a branded type
///         (`type Profiles = number & { __brand: "Profiles" }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Profiles(pub i32);

impl Profiles {
    pub const DOMAIN: Self = Self(1);
    pub const PRIVATE: Self = Self(2);
    pub const PUBLIC: Self = Self(4);
    /// `NET_FW_PROFILE2_ALL` is 0x7FFFFFFF, not `1|2|4`. Using the documented
    /// sentinel rather than the union matters: a rule stored with the sentinel
    /// stays "all profiles" if Microsoft ever defines a fourth profile, whereas
    /// `7` would silently become "the first three of four".
    pub const ALL: Self = Self(0x7FFF_FFFF);

    pub const fn contains(self, other: Self) -> bool {
        // `ALL` is a sentinel, not a superset mask, so it needs its own arm:
        // `0x7FFFFFFF & 1 == 1` happens to work, but relying on that would break
        // the moment the sentinel changes.
        self.0 == Self::ALL.0 || (self.0 & other.0) == other.0
    }

    /// Human-readable list, e.g. `"domain,private"`. Used by `rule list` and by
    /// the `explain` output.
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
            format!("0x{:X}", self.0)
        } else {
            parts.join(",")
        }
    }
}

/// Where a rule came from. Stored in the rule's description so the reconciler
/// can tell a hand-made `wfwc rule add` from something a watch generated, and
/// so a watch-derived rule can name its owning watch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Origin {
    /// Created by `wfwc rule add`. The reconciler never touches these.
    Manual,
    /// Created by a watch. `w` is the owning watch's id; the reconciler will
    /// delete this rule if the watch stops claiming the program.
    Watch { w: String },
}

/// A firewall rule as wfwc understands it.
///
/// This is intentionally narrower than `INetFwRule`: wfwc only ever writes
/// program-scoped rules, so ports, protocols, and address lists are absent.
/// Reading a rule that *does* set them is fine — we simply do not model the
/// fields, because we never write them and never diff on them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    /// The 12-hex-character identity wfwc embeds in the rule name. `None` for
    /// rules wfwc did not create (visible via `rule list --all`).
    pub id: Option<String>,
    /// `INetFwRule::Name` — the firewall's *display* name. Not unique, not
    /// stable, locale-dependent for built-in rules. Never use it as a key; see
    /// `identity.rs` for why wfwc embeds its own id here instead.
    pub name: String,
    /// `INetFwRule::Description`. For wfwc rules this holds the JSON metadata
    /// blob that `identity.rs` encodes and decodes.
    pub description: String,
    /// `INetFwRule::Grouping`. wfwc rules carry the literal string `wfwc`.
    pub grouping: String,
    /// `INetFwRule::ApplicationName` — the absolute path to the executable.
    /// Must NOT carry a `\\?\` prefix; see `scan_path.rs`.
    pub program: Option<String>,
    /// `INetFwRule::ServiceName`. Only set by `policy bootstrap`, which scopes
    /// its svchost rules to individual services rather than allowing every
    /// service hosted in svchost.exe.
    pub service: Option<String>,
    pub direction: Direction,
    pub action: Action,
    pub profiles: Profiles,
    pub enabled: bool,
}

impl Rule {
    /// True when this rule carries wfwc's group tag. A cheap first-pass filter
    /// before the more expensive description parse — most of the ~500 rules on
    /// a real machine are rejected by this one string compare.
    pub fn is_wfwc_grouped(&self) -> bool {
        self.grouping == crate::GROUP
    }
}

// Tests live in a sibling file, per the repository convention. `#[path]` points
// at it explicitly because it is not a subdirectory module, and `#[cfg(test)]`
// keeps it out of the shipped binary entirely.
//
// TS map: `model.test.ts` next to `model.ts`, except the test module can reach
// private items in its parent, so there is no need to export anything just to
// test it.
#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
