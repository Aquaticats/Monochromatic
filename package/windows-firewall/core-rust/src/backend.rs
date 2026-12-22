//! The seam between the engine and the actual Windows Firewall.
//!
//! Everything above this line (reconciler,
//! ownership resolution,
//! guards) talks only to `FirewallBackend`.
//! That buys two things:
//!
//! 1. Unit tests run without admin,
//!    without a firewall,
//!    and on any OS,
//!    against `backend_fake::FakeFirewall`.
//! 2. If the COM route ever becomes untenable,
//!    the CIM/PowerShell route can be dropped in behind the same trait without touching the reconciler.

/// What:
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     The seam between the engine and the actual Windows Firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;
/// What:
///     `use crate::model::{ Action, Direction, Profiles, Rule, RuleDetail, };` imports `Action`,
///     `Direction`,
///     `Profiles`,
///     `Rule`,
///     `RuleDetail` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `Profiles`,
///     `Rule`,
///     `RuleDetail` for its job:
///     The seam between the engine and the actual Windows Firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Profiles, Rule, RuleDetail } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    Profiles,
    Rule,
    RuleDetail,
};

/// A rule about to be created.
/// Separate from [`Rule`] because a rule that does
/// not exist yet has no identity assigned and no `enabled` history — modelling
/// "to be created" and "read back from the firewall" as one type would mean a
/// pile of `Option` fields that are only meaningful in one direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The classic `CreateFooInput` vs `Foo` split:
/// type NewRule = { name: string; description: string; /* ... */ };
/// type Rule = NewRule & { id: string; enabled: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRule {
    /// What:
    ///     `name: String` holds name as an owned,
    ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
    /// Why:
    ///     It records name for `NewRule`;
    ///     `String` is used because the text must outlive the call that produced it,
    ///     so it owns its bytes rather than borrowing them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// string
    /// ```
    pub name: String,
    /// What:
    ///     `description: String` holds description as an owned,
    ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
    /// Why:
    ///     It records description for `NewRule`;
    ///     `String` is used because the text must outlive the call that produced it,
    ///     so it owns its bytes rather than borrowing them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// string
    /// ```
    pub description: String,
    /// What:
    ///     `grouping: String` holds grouping as an owned,
    ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
    /// Why:
    ///     It records grouping for `NewRule`;
    ///     `String` is used because the text must outlive the call that produced it,
    ///     so it owns its bytes rather than borrowing them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// string
    /// ```
    pub grouping: String,
    /// What:
    ///     `program: Option<String>` holds program as an optional value `Option<String>` that is either present or absent (Rust's explicit nullable wrapper around an owned,
    ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes);
    ///     a sibling would be a bare nullable pointer or sentinel value).
    /// Why:
    ///     It records program for `NewRule`;
    ///     `Option<String>` is used because the value may genuinely be absent,
    ///     and the ``Option<String>`` type forces every reader to check before using it;
    ///     the text must outlive the call that produced it,
    ///     so it owns its bytes rather than borrowing them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// string | undefined
    /// ```
    pub program: Option<String>,
    /// What:
    ///     `service: Option<String>` holds service as an optional value `Option<String>` that is either present or absent (Rust's explicit nullable wrapper around an owned,
    ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes);
    ///     a sibling would be a bare nullable pointer or sentinel value).
    /// Why:
    ///     It records service for `NewRule`;
    ///     `Option<String>` is used because the value may genuinely be absent,
    ///     and the ``Option<String>`` type forces every reader to check before using it;
    ///     the text must outlive the call that produced it,
    ///     so it owns its bytes rather than borrowing them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// string | undefined
    /// ```
    pub service: Option<String>,
    /// What:
    ///     `direction: Direction` holds direction as a `Direction` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records direction for `NewRule`;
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
    ///     It records action for `NewRule`;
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
    ///     It records profiles for `NewRule`;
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
    ///     It records enabled for `NewRule`;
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
///     `impl From<&Rule> for NewRule` provides the `From<&Rule>` behavior for `NewRule`.
/// Why:
///     It converts the source value into `NewRule` automatically through `?` or `.into()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NewRule implements From { /* methods */ }
/// ```
impl From<&Rule> for NewRule {
    /// What:
    ///     `fn from(rule: &Rule) -> Self` computes `from` as part of this file.
    /// Why:
    ///     This file needs `from` to from as part of its job:
    ///     The seam between the engine and the actual Windows Firewall.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from(rule: Rule): Self;
    /// ```
    fn from(rule: &Rule) -> Self {
        return Self {
            name: rule.name.clone(),
            description: rule.description.clone(),
            grouping: rule.grouping.clone(),
            program: rule.program.clone(),
            service: rule.service.clone(),
            direction: rule.direction,
            action: rule.action,
            profiles: rule.profiles,
            enabled: rule.enabled,
            detail: rule.detail.clone(),
        };
    }
}

/// The machine's default action for unmatched traffic,
/// per profile.
/// Read by `policy show` and by `doctor`,
/// which uses it to warn that allow-rules are no-ops while the default is already Allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfilePolicy {
    /// What:
    ///     `profile: Profiles` holds profile as a `Profiles` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records profile for `ProfilePolicy`;
    ///     `Profiles` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Profiles
    /// ```
    pub profile: Profiles,
    /// What:
    ///     `enabled: bool` holds enabled as a boolean `bool` with only `true` and `false` (Rust has no other boolean type).
    /// Why:
    ///     It records enabled for `ProfilePolicy`;
    ///     `bool` is used because the flag has exactly two states,
    ///     so a boolean makes the choice explicit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// boolean
    /// ```
    pub enabled: bool,
    /// What:
    ///     `default_inbound: Action` holds default inbound as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records default inbound for `ProfilePolicy`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub default_inbound: Action,
    /// What:
    ///     `default_outbound: Action` holds default outbound as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records default outbound for `ProfilePolicy`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub default_outbound: Action,
}

/// Whether local rule changes will actually take effect.
///
/// This exists because of a failure mode that looks exactly like success:
/// when Group Policy disables local policy merge,
/// `Rules.Add` returns S_OK and the rule appears in `wf.msc`,
/// but it is never applied to traffic.
/// Checking this up front is the difference between "wfwc does not work" and a clear message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifyState {
    /// `NET_FW_MODIFY_STATE_OK` — local changes apply.
    Ok,
    /// `NET_FW_MODIFY_STATE_GP_OVERRIDE` — Group Policy owns the firewall.
    GroupPolicyOverride,
    /// `NET_FW_MODIFY_STATE_INBOUND_BLOCKED` — inbound is force-blocked.
    InboundBlocked,
}

/// Read and write access to the host firewall.
///
/// What:
///           A trait — a set of method signatures a type can implement.
///         `&self` on every method means implementations are shared-borrowed,
///         so a backend can be held behind an `Arc` and used from several places.
/// Why:
///            This is the dependency-inversion boundary.
///         `reconcile.rs` is generic over it,
///         so the same code drives the real firewall and the fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface FirewallBackend {
///   listRules(): Rule[];
///   addRule(rule: NewRule): void;
///   // ...
/// }
/// // The difference is that Rust checks implementations at compile time against
/// // the trait, and a type can implement a trait defined in another crate.
/// ```
pub trait FirewallBackend {
    /// Every rule in the local store,
    /// wfwc's and everyone else's.
    /// The caller filters;
    /// the backend does not,
    /// because `wfwc rules --all` needs the lot
    /// and filtering twice would mean two enumerations of ~500 COM objects.
    fn list_rules(&self) -> Result<Vec<Rule>>;

    /// Create a rule.
    /// Returns an error if the firewall rejects it — note that the firewall validates on *every* property set,
    /// not at the end,
    /// so a backend may fail partway through building the object.
    fn add_rule(
        &self,
        rule: &NewRule,
    ) -> Result<()>;

    /// Remove every rule whose display name is exactly `name`.
    ///
    /// "Every" is deliberate and is why this is not `remove_rule(id)`.
    /// The COM API addresses rules only by display name,
    /// duplicates are permitted,
    /// and `INetFwRules::Remove`'s behaviour when several match is undocumented.
    /// So the contract here is "make no rule with this name exist",
    /// which an implementation satisfies by looping until lookup fails.
    fn remove_by_name(
        &self,
        name: &str,
    ) -> Result<usize>;

    /// Turn one specific rule on or off.
    ///
    /// `rule` is matched on every property,
    /// because display names repeat.
    fn set_enabled(
        &self,
        rule: &Rule,
        enabled: bool,
    ) -> Result<()>;

    /// Delete one specific rule,
    /// leaving others with the same name in place.
    fn delete_rule(
        &self,
        rule: &Rule,
    ) -> Result<()>;

    /// Turn the whole firewall on or off for one profile.
    fn set_profile_enabled(
        &self,
        profile: Profiles,
        enabled: bool,
    ) -> Result<()>;

    /// Per-profile enabled state and default actions.
    fn policy(&self) -> Result<Vec<ProfilePolicy>>;

    /// Whether local modifications will be honoured.
    fn modify_state(&self) -> Result<ModifyState>;

    /// Set a profile's default action for one direction.
    /// Only ever called by `wfwc default`,
    /// which takes a backup first.
    fn set_default_action(
        &self,
        profile: Profiles,
        dir: Direction,
        action: Action,
    ) -> Result<()>;
}
