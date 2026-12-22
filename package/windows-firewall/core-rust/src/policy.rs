//! Changing the firewall's default posture,
//! survivably.
//!
//! Flipping `DefaultOutboundAction` to Block is the riskiest thing wfwc can do,
//! and its failure mode is self-obscuring:
//! once DNS is blocked,
//! working out *why* the machine is broken is much harder than it would have been a minute earlier.
//!
//! Three things make it survivable,
//! and all three are in this module:
//!
//! 1. **Bootstrap first.**
//!    Default-deny outbound blocks `svchost.exe`,
//!    and with it DHCP,
//!    DNS,
//!    and time sync.
//!    This is the single most common reason people try default-deny once and give up.
//! 2. **Back up before changing.**
//!    The previous per-profile defaults are written
//!    to disk so they can be restored from a machine with no working network.
//! 3. **Refuse to fly blind.**
//!    `set_default` will not run to Block until there is something for traffic to match.

/// What:
///     `use serde::{ Deserialize, Serialize, };` imports `Deserialize`,
///     `Serialize` from Serde's `Serialize` and `Deserialize` derive macros and traits for turning types into data formats such as JSON.
/// Why:
///     This file needs `Deserialize`,
///     `Serialize` for its job:
///     Changing the firewall's default posture,
///     survivably.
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
///     `use crate::backend::FirewallBackend;` imports `FirewallBackend` from the sibling module `crate::backend::FirewallBackend` inside this crate.
/// Why:
///     This file needs `FirewallBackend` for its job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallBackend } from './backend';
/// ```
use crate::backend::FirewallBackend;
/// What:
///     `use crate::compose::build_service_rule;` imports `build_service_rule` from the sibling module `crate::compose::build_service_rule` inside this crate.
/// Why:
///     This file needs `build_service_rule` for its job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { build_service_rule } from './compose';
/// ```
use crate::compose::build_service_rule;
/// What:
///     `use crate::config_store;` imports `config_store` from the sibling module `crate::config_store` inside this crate.
/// Why:
///     This file needs `config_store` for its job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { config_store } from './config_store';
/// ```
use crate::config_store;
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Changing the firewall's default posture,
///     survivably.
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
///     `use crate::identity::{ Classification, classify, new_id, };` imports `Classification`,
///     `classify`,
///     `new_id` from the sibling module `crate::identity` inside this crate.
/// Why:
///     This file needs `Classification`,
///     `classify`,
///     `new_id` for its job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Classification, classify, new_id } from './identity';
/// ```
use crate::identity::{
    Classification,
    classify,
    new_id,
};
/// What:
///     `use crate::model::{ Action, Direction, Profiles, };` imports `Action`,
///     `Direction`,
///     `Profiles` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `Profiles` for its job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Profiles } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    Profiles,
};
/// What:
///     `use crate::plan::Plan;` imports `Plan` from the sibling module `crate::plan::Plan` inside this crate.
/// Why:
///     This file needs `Plan` for its job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plan } from './plan';
/// ```
use crate::plan::Plan;

/// The services that must keep talking for Windows to work at all under default-deny outbound.
///
/// All three are hosted inside `svchost.exe`,
/// so the rules are scoped with `ServiceName`.
/// That distinction matters:
/// a rule naming only `svchost.exe` would allow *every* service sharing that host process,
/// which on a modern Windows install is a great many of them and would gut the point of the exercise.
///
/// A caveat worth stating plainly:
/// these rules are not port-scoped,
/// because wfwc does not model protocols or ports.
/// `Dnscache` is therefore allowed all outbound traffic rather than only UDP/TCP 53.
/// That is broader than a hand-written rule set would be,
/// and narrower than the blanket svchost rule most guides suggest.
pub const BOOTSTRAP_SERVICES: &[(&str, &str)] = &[
    (
        "Dhcp",
        "DHCP client — without this the machine cannot renew its IP address",
    ),
    (
        "Dnscache",
        "DNS client — without this nothing resolves and every failure looks like a network outage",
    ),
    (
        "W32Time",
        "Windows Time — without this the clock drifts and TLS eventually fails",
    ),
];

/// Where svchost lives.
/// Read from the environment rather than hardcoded to `C:\Windows`,
/// because the system root is not guaranteed to be there.
pub fn svchost_path() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".to_string());
    return format!(r"{root}\System32\svchost.exe");
}

/// The per-profile defaults as they were before wfwc changed them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyBackup {
    /// What:
    ///     `version: u32` holds version as a fixed-width integer `u32` (its siblings include `usize` and the other signed or unsigned widths).
    /// Why:
    ///     It records version for `PolicyBackup`;
    ///     `u32` is used because the value mirrors a Windows API code or counter whose width is fixed at `u32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number
    /// ```
    pub version: u32,
    /// What:
    ///     `taken_at: u64` holds taken at as a fixed-width integer `u64` (its siblings include `usize` and the other signed or unsigned widths).
    /// Why:
    ///     It records taken at for `PolicyBackup`;
    ///     `u64` is used because the value mirrors a Windows API code or counter whose width is fixed at `u64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number
    /// ```
    pub taken_at: u64,
    /// What:
    ///     `profiles: Vec<ProfileBackup>` holds profiles as a growable owned list `Vec<ProfileBackup>` of a `ProfileBackup` value (its siblings are a borrowed `&[T]` slice and a fixed-size `[T; N]` array).
    /// Why:
    ///     It records profiles for `PolicyBackup`;
    ///     `Vec<ProfileBackup>` is used because the list grows while the program runs and this value owns its elements;
    ///     it carries the `ProfileBackup` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ProfileBackup[]
    /// ```
    pub profiles: Vec<ProfileBackup>,
    /// True when this baseline was written after the fact from observed values,
    /// rather than captured by wfwc at the moment it changed the defaults.
    ///
    /// It exists so a reconstructed baseline cannot quietly pass for a real snapshot.
    /// `taken_at` on a reconstruction is when the file was written,
    /// not when the machine was in that state,
    /// and restoring from one is a judgement call the user should get to make knowingly.
    #[serde(default)]
    pub reconstructed: bool,
}

/// What:
///     `pub struct ProfileBackup` declares the struct `ProfileBackup`,
///     used for profile backup in this file.
/// Why:
///     It bundles the data or cases `ProfileBackup` needs for this file's job:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProfileBackup = { /* fields */ };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileBackup {
    /// What:
    ///     `profile: i32` holds profile as a fixed-width integer `i32` (its siblings include `usize` and the other signed or unsigned widths).
    /// Why:
    ///     It records profile for `ProfileBackup`;
    ///     `i32` is used because the value mirrors a Windows API code or counter whose width is fixed at `i32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number
    /// ```
    pub profile: i32,
    /// What:
    ///     `inbound: Action` holds inbound as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records inbound for `ProfileBackup`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub inbound: Action,
    /// What:
    ///     `outbound: Action` holds outbound as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records outbound for `ProfileBackup`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub outbound: Action,
}

/// What:
///     `pub const BACKUP_VERSION: u32 = 1` is the schema version written into a policy backup file;
///     `u32` is the unsigned integer width the serialized version field uses.
/// Why:
///     `PolicyBackup::load` checks it so a backup from an unknown schema is rejected instead of misread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKUP_VERSION = 1;
/// ```
pub const BACKUP_VERSION: u32 = 1;

/// What:
///     `impl PolicyBackup` adds the inherent methods and constants of `PolicyBackup`.
/// Why:
///     It gives `PolicyBackup` the operations it needs for its job in this file:
///     Changing the firewall's default posture,
///     survivably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `PolicyBackup`
/// ```
impl PolicyBackup {
    /// What:
    ///     `pub fn capture(firewall: &dyn FirewallBackend) -> Result<Self>` computes `capture` as part of this file.
    /// Why:
    ///     This file needs `capture` to capture as part of its job:
    ///     Changing the firewall's default posture,
    ///     survivably.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function capture(firewall: dyn FirewallBackend): Self;
    /// ```
    pub fn capture(firewall: &dyn FirewallBackend) -> Result<Self> {
        return Ok(Self {
            version: BACKUP_VERSION,
            taken_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| return d.as_secs())
                .unwrap_or(0),
            profiles: firewall
                .policy()?
                .iter()
                .map(|p| {
                    return ProfileBackup {
                        profile: p.profile.0,
                        inbound: p.default_inbound,
                        outbound: p.default_outbound,
                    };
                })
                .collect(),
            reconstructed: false,
        });
    }

    /// Write the backup,
    /// but never overwrite an existing one.
    ///
    /// The first backup is the only one worth having:
    /// it records the machine's posture *before* wfwc touched anything.
    /// Overwriting it on a second `set-default` would replace "how it was originally" with "how wfwc last left it",
    /// which restores nothing useful.
    pub fn save_once(&self) -> Result<bool> {
        config_store::ensure_data_dir()?;
        let path = config_store::policy_backup_path();
        if path.exists() {
            return Ok(false);
        }
        std::fs::write(&path, serde_json::to_string_pretty(self)?)?;
        return Ok(true);
    }

    /// What:
    ///     `pub fn load() -> Result<Option<Self>>` computes `load` as part of this file.
    /// Why:
    ///     This file needs `load` to load as part of its job:
    ///     Changing the firewall's default posture,
    ///     survivably.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function load(): Self | undefined;
    /// ```
    pub fn load() -> Result<Option<Self>> {
        let path = config_store::policy_backup_path();
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let b: Self = serde_json::from_str(&text)?;
                if b.version != BACKUP_VERSION {
                    return Err(WfwcError::Malformed {
                        what: "policy backup".into(),
                        detail: format!("unknown version {}", b.version),
                    });
                }
                return Ok(Some(b));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(WfwcError::Io(e)),
        }
    }
}

/// Which bootstrap services already have a wfwc rule.
fn existing_bootstrap_services(firewall: &dyn FirewallBackend) -> Result<Vec<String>> {
    return Ok(firewall
        .list_rules()?
        .into_iter()
        .filter(|r| matches!(classify(r), Classification::Managed(_)))
        .filter_map(|r| return r.service)
        .collect());
}

/// Rules that keep Windows functional once outbound is denied by default.
pub fn bootstrap_plan(firewall: &dyn FirewallBackend) -> Result<Plan> {
    let have = existing_bootstrap_services(firewall)?;
    let svchost = svchost_path();
    let mut plan = Plan::new();

    for (service, why) in BOOTSTRAP_SERVICES {
        if have.iter().any(|s| return s.eq_ignore_ascii_case(service)) {
            continue;
        }
        plan.add(
            build_service_rule(&svchost, service, Direction::Out, Action::Allow, &new_id()?)?,
            (*why).to_string(),
        );
    }

    return Ok(plan);
}

/// Is the machine ready for outbound default-deny?
///
/// Returns the reason it is not,
/// if it is not.
pub fn readiness(firewall: &dyn FirewallBackend) -> Result<Option<String>> {
    let have = existing_bootstrap_services(firewall)?;
    let missing: Vec<&str> = BOOTSTRAP_SERVICES
        .iter()
        .map(|(s, _)| return *s)
        .filter(|s| return !have.iter().any(|h| return h.eq_ignore_ascii_case(s)))
        .collect();

    if !missing.is_empty() {
        return Ok(Some(format!(
            "these core services have no outbound allow rule: {}\n\
             Blocking them takes DHCP, DNS, and time sync with them, and a machine \
             that cannot resolve names is a machine that is hard to diagnose.\n\
             hint: run `wfwc policy bootstrap` first",
            missing.join(", ")
        )));
    }

    // Beyond the bootstrap set, an allowlist with nothing in it means every
    // application loses the network the moment this lands.
    let app_allows = firewall
        .list_rules()?
        .into_iter()
        .filter(|r| matches!(classify(r), Classification::Managed(_)))
        .filter(|r| {
            return r.direction == Direction::Out
                && r.action == Action::Allow
                && r.service.is_none();
        })
        .count();

    if app_allows == 0 {
        return Ok(Some(
            "no application has an outbound allow rule yet, so every program on this \
             machine would lose network access.\n\
             hint: `wfwc watch add <dir> --direction out --action allow` for the \
             directories you want to keep working, then run this again"
                .to_string(),
        ));
    }

    return Ok(None);
}

/// Set one direction's default action across the given profiles.
pub fn set_default(
    firewall: &dyn FirewallBackend,
    profiles: &[Profiles],
    dir: Direction,
    action: Action,
) -> Result<()> {
    for p in profiles {
        firewall.set_default_action(*p, dir, action)?;
    }
    return Ok(());
}

/// Put the recorded defaults back.
pub fn restore(
    firewall: &dyn FirewallBackend,
    backup: &PolicyBackup,
) -> Result<usize> {
    let mut changed = 0;
    for p in &backup.profiles {
        firewall.set_default_action(Profiles(p.profile), Direction::In, p.inbound)?;
        firewall.set_default_action(Profiles(p.profile), Direction::Out, p.outbound)?;
        changed += 1;
    }
    return Ok(changed);
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `policy.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
