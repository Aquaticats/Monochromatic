//! How wfwc recognises its own rules among the ~500 already on a machine.
//!
//! # The problem
//!
//! `INetFwRule` has **no unique identifier**.
//! Its `Name` is what PowerShell calls `DisplayName`:
//! mutable,
//! locale-dependent,
//! and explicitly permitted to be duplicated.
//! `INetFwRules::Item` and `Remove` address rules by that name,
//! and `Remove`'s behaviour when several rules match is undocumented.
//! The only real per-rule key,
//! `MSFT_NetFirewallRule.InstanceID`,
//! exists solely on the CIM surface and is not reachable through COM.
//!
//! # The scheme
//!
//! wfwc therefore synthesises identity,
//! in two layers:
//!
//! * **`Grouping = "wfwc"`** — a cheap first-pass filter.
//!   One string compare rejects every unmanaged rule before anything has to parse JSON.
//!   It also gives free grouping in `wf.msc` and makes `Get-NetFirewallRule -Group wfwc` work.
//! * **A 12-hex-character id embedded in the display name**,
//!   plus a JSON blob in the description carrying the origin,
//!   the program path,
//!   and a timestamp.
//!
//! This is only sound because wfwc restricts itself to rules it created.
//! It reads everything;
//! it modifies nothing it did not write.
//!
//! # Name format
//!
//! ```text
//! wfwc a3f19c04e7b2 Discord OUT-BLOCK
//! ^^^^ ^^^^^^^^^^^^ ^^^^^^^ ^^^^^^^^^
//! tag  id           stem    direction-action
//! ```
//!
//! The tag comes first so that `wf.msc`,
//! which sorts by name,
//! groups every wfwc rule together.
//! The id comes second so it is visible without scrolling and can be copied straight into `wfwc remove`.

/// What:
///     `use serde::{ Deserialize, Serialize, };` imports `Deserialize`,
///     `Serialize` from Serde's `Serialize` and `Deserialize` derive macros and traits for turning types into data formats such as JSON.
/// Why:
///     This file needs `Deserialize`,
///     `Serialize` for its job:
///     How wfwc recognises its own rules among the ~500 already on a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     How wfwc recognises its own rules among the ~500 already on a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::model::{ Action, Direction, Origin, Rule, };` imports `Action`,
///     `Direction`,
///     `Origin`,
///     `Rule` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `Origin`,
///     `Rule` for its job:
///     How wfwc recognises its own rules among the ~500 already on a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Origin, Rule } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    Origin,
    Rule,
};

/// The literal that starts every wfwc rule name.
const TAG: &str = "wfwc";

/// Length of the hex id.
/// 48 bits:
/// at the 5000-rule cap the birthday-collision probability is about 4e-7,
/// which is comfortably below "will never happen on one machine",
/// while staying short enough to read aloud and retype.
const ID_HEX_LEN: usize = 12;

/// The JSON document wfwc stores in a rule's `Description`.
///
/// Serialised compactly onto a single line:
/// the description is shown in `wf.msc`'s properties dialog,
/// and a pretty-printed blob there would be actively unpleasant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    /// Schema version.
    /// Present from day one so a future format change can be migrated rather than guessed at;
    /// `decode` refuses anything it does not know rather than misreading it.
    pub v: u32,
    /// Manual or watch-derived,
    /// and for watch-derived,
    /// which watch owns it.
    ///
    /// `flatten` splices this enum's fields into the parent object rather than nesting them,
    /// so the JSON reads `{"v":1,"k":"watch","w":"..."}` instead of `{"v":1,"origin":{"k":"watch","w":"..."}}`.
    #[serde(flatten)]
    pub origin: Origin,
    /// The program path this rule was created for.
    /// Duplicated from `ApplicationName` deliberately:
    /// it lets the reconciler detect a rule
    /// whose `ApplicationName` was hand-edited in `wf.msc`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p: Option<String>,
    /// Creation time,
    /// seconds since the Unix epoch.
    /// An integer rather than an RFC 3339 string so no date library is needed for a field nothing parses
    /// arithmetic out of.
    pub t: u64,
}

/// What:
///     `pub const META_VERSION: u32 = 1` is the schema version stamped into a rule's embedded metadata;
///     `u32` matches the serialized version field.
/// Why:
///     `Meta::decode` can refuse metadata written by a future version instead of guessing its shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const META_VERSION = 1;
/// ```
pub const META_VERSION: u32 = 1;

/// What:
///     `impl Meta` adds the inherent methods and constants of `Meta`.
/// Why:
///     It gives `Meta` the operations it needs for its job in this file:
///     How wfwc recognises its own rules among the ~500 already on a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Meta`
/// ```
impl Meta {
    /// What:
    ///     `pub fn new( origin: Origin, program: Option<String>, ) -> Self` computes `new` as part of this file.
    /// Why:
    ///     This file needs `new` to new as part of its job:
    ///     How wfwc recognises its own rules among the ~500 already on a machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(origin: Origin, program: Option<String>,): Self;
    /// ```
    pub fn new(
        origin: Origin,
        program: Option<String>,
    ) -> Self {
        return Self {
            v: META_VERSION,
            origin,
            p: program,
            t: now_unix(),
        };
    }

    /// What:
    ///     `pub fn encode(&self) -> Result<String>` computes `encode` as part of this file.
    /// Why:
    ///     This file needs `encode` to encode as part of its job:
    ///     How wfwc recognises its own rules among the ~500 already on a machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function encode(this): string;
    /// ```
    pub fn encode(&self) -> Result<String> {
        return Ok(serde_json::to_string(self)?);
    }

    /// Parse a description back into metadata.
    ///
    /// Returns `Ok(None)` for anything that is not a wfwc blob — an empty description,
    /// a human-written one,
    /// a future schema version.
    /// That is not an error:
    /// `wfwc rules --all` walks descriptions belonging to every rule on the machine,
    /// and most of them are prose.
    pub fn decode(description: &str) -> Option<Self> {
        // Cheap rejection before invoking the JSON parser on ~500 descriptions,
        // most of which are sentences.
        let d = description.trim();
        if !d.starts_with('{') {
            return None;
        }
        let meta: Self = serde_json::from_str(d).ok()?;
        // A newer schema version is not something to guess at. Treating it as
        // unmanaged means an older wfwc leaves a newer wfwc's rules alone rather
        // than rewriting them into a format it understands.
        if meta.v != META_VERSION {
            return None;
        }
        return Some(meta);
    }
}

/// Seconds since the Unix epoch.
///
/// A clock set before 1970 yields 0 rather than panicking.
/// The timestamp is informational — nothing branches on it — so a wrong value is cosmetic and
/// certainly not worth crashing a firewall tool over.
fn now_unix() -> u64 {
    return std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| return d.as_secs())
        .unwrap_or(0);
}

/// A freshly generated rule id:
/// `ID_HEX_LEN` lowercase hex characters.
pub fn new_id() -> Result<String> {
    let mut bytes = [0u8; ID_HEX_LEN / 2];
    getrandom::fill(&mut bytes).map_err(|e| {
        return WfwcError::Invalid(format!(
            "could not generate a rule id: no system randomness ({e})"
        ));
    })?;
    return Ok(bytes.iter().map(|b| format!("{b:02x}")).collect());
}

/// Build the display name for a rule.
///
/// `stem` is the executable's file stem,
/// used only to make the name readable in `wf.msc` — nothing parses it back out,
/// so sanitising it aggressively costs nothing.
pub fn make_name(
    id: &str,
    stem: &str,
    dir: Direction,
    action: Action,
) -> String {
    return format!(
        "{TAG} {id} {} {}-{}",
        sanitise_stem(stem),
        dir.token(),
        action.token()
    );
}

/// Strip everything from a program name that would make a bad rule name.
///
/// The API forbids `|` outright,
/// and a rule named exactly `all` is rejected.
/// A name containing a newline is technically accepted and renders as a mess in `wf.msc`,
/// so control characters go too.
fn sanitise_stem(stem: &str) -> String {
    let cleaned: String = stem
        .chars()
        .filter(|c| return *c != '|' && !c.is_control())
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        // A program named entirely out of forbidden characters is absurd but
        // must not produce a nameless rule, which the API would reject.
        return "program".to_string();
    }
    // Keep names bounded. `wf.msc`'s column is not wide and an absurdly long
    // stem would push the direction/action token off the visible area.
    /// What:
    ///     `const MAX_STEM: usize = 40` bounds how many characters of the program stem a display name keeps;
    ///     `usize` is the type `chars().count()` returns.
    /// Why:
    ///     `wf.msc`'s name column is narrow,
    ///     so a long stem would hide the direction and action token.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MAX_STEM = 40;
    /// ```
    const MAX_STEM: usize = 40;
    if trimmed.chars().count() > MAX_STEM {
        return trimmed.chars().take(MAX_STEM).collect();
    } else {
        return trimmed.to_string();
    }
}

/// Pull the id back out of a display name,
/// if it looks like one of ours.
///
/// Deliberately strict:
/// the tag must be exactly `wfwc`,
/// and the id must be exactly `ID_HEX_LEN` lowercase hex characters.
/// A rule a user renamed in `wf.msc` will fail this and be reported as an orphan rather than silently adopted.
pub fn parse_id(name: &str) -> Option<&str> {
    let mut parts = name.split(' ');
    if parts.next()? != TAG {
        return None;
    }
    let id = parts.next()?;
    if id.len() != ID_HEX_LEN
        || !id
            .bytes()
            .all(|b| return b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return None;
    }
    return Some(id);
}

/// The full identity of a rule wfwc manages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// What:
    ///     `id: String` holds id as an owned,
    ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
    /// Why:
    ///     It records id for `Identity`;
    ///     `String` is used because the text must outlive the call that produced it,
    ///     so it owns its bytes rather than borrowing them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// string
    /// ```
    pub id: String,
    /// What:
    ///     `meta: Meta` holds meta as a `Meta` value.
    /// Why:
    ///     It records meta for `Identity`;
    ///     `Meta` is used because it carries the `Meta` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Meta
    /// ```
    pub meta: Meta,
}

/// Decide whether a rule is one wfwc manages,
/// and if so,
/// extract its identity.
///
/// The three-way return matters.
/// A rule can be:
///
/// * not ours at all (wrong group) — leave it entirely alone;
/// * ours by group but unreadable (renamed,
///   description mangled) — an **orphan**,
///   which `wfwc remove` can clean up but normal operation will not touch;
/// * fully ours.
///
/// Collapsing the middle case into either of the others is how a tool ends up
/// either deleting rules it does not understand or leaking them forever.
pub fn classify(rule: &Rule) -> Classification {
    if !rule.is_wfwc_grouped() {
        return Classification::Foreign;
    }
    let Some(id) = parse_id(&rule.name) else {
        return Classification::Orphan("display name does not carry a wfwc id".into());
    };
    let Some(meta) = Meta::decode(&rule.description) else {
        return Classification::Orphan("description is not readable wfwc metadata".into());
    };
    return Classification::Managed(Identity {
        id: id.to_string(),
        meta,
    });
}

/// What:
///     `pub enum Classification` declares the enum `Classification`,
///     used for classification in this file.
/// Why:
///     It bundles the data or cases `Classification` needs for this file's job:
///     How wfwc recognises its own rules among the ~500 already on a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Classification = { kind: string; /* variants */ };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Classification {
    /// Not wfwc's.
    /// Never modified.
    Foreign,
    /// Tagged as wfwc's but no longer parseable.
    /// Reported,
    /// never auto-deleted.
    Orphan(/** raw description */ String),
    /// What:
    ///     `Managed` is the `Classification` variant with a payload for managed.
    /// Why:
    ///     It names one allowed case of `Classification`,
    ///     so code that matches on `Classification` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Managed" }
    /// ```
    Managed(/** parsed identity */ Identity),
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `identity.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;
