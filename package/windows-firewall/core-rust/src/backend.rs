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
//!    the CIM/PowerShell route can be
//!    dropped in behind the same trait without touching the reconciler.

use crate::error::Result;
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
/// TS map:
/// the classic `CreateFooInput` vs `Foo` split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRule {
    pub name: String,
    pub description: String,
    pub grouping: String,
    pub program: Option<String>,
    pub service: Option<String>,
    pub direction: Direction,
    pub action: Action,
    pub profiles: Profiles,
    pub enabled: bool,
    /// Protocol,
    /// ports,
    /// addresses and the other restrictions.
    pub detail: RuleDetail,
}

impl From<&Rule> for NewRule {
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
/// which uses it to warn that allow-rules are
/// no-ops while the default is already Allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfilePolicy {
    pub profile: Profiles,
    pub enabled: bool,
    pub default_inbound: Action,
    pub default_outbound: Action,
}

/// Whether local rule changes will actually take effect.
///
/// This exists because of a failure mode that looks exactly like success:
/// when Group Policy disables local policy merge,
/// `Rules.Add` returns S_OK and the
/// rule appears in `wf.msc`,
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
///         `reconcile.rs` is generic
///         over it,
///         so the same code drives the real firewall and the fake.
/// TS map:
///         an `interface`.
///         The difference is that Rust checks implementations
///         at compile time against the trait,
///         and a type can implement a trait
///         defined in another crate.
pub trait FirewallBackend {
    /// Every rule in the local store,
    /// wfwc's and everyone else's.
    /// The caller filters;
    /// the backend does not,
    /// because `rule list --all` needs the lot
    /// and filtering twice would mean two enumerations of ~500 COM objects.
    fn list_rules(&self) -> Result<Vec<Rule>>;

    /// Create a rule.
    /// Returns an error if the firewall rejects it — note that
    /// the firewall validates on *every* property set,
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
    /// Only ever called by
    /// `wfwc policy set-default`,
    /// which takes a backup first.
    fn set_default_action(
        &self,
        profile: Profiles,
        dir: Direction,
        action: Action,
    ) -> Result<()>;
}
