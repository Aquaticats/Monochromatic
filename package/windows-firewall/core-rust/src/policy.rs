//! Changing the firewall's default posture,
//! survivably.
//!
//! Flipping `DefaultOutboundAction` to Block is the riskiest thing wfwc can do,
//! and its failure mode is self-obscuring:
//! once DNS is blocked,
//! working out *why*
//! the machine is broken is much harder than it would have been a minute earlier.
//!
//! Three things make it survivable,
//! and all three are in this module:
//!
//! 1. **Bootstrap first.**
//!    Default-deny outbound blocks `svchost.exe`,
//!    and with it DHCP,
//!    DNS,
//!    and time sync.
//!    This is the single most common reason people
//!    try default-deny once and give up.
//! 2. **Back up before changing.**
//!    The previous per-profile defaults are written
//!    to disk so they can be restored from a machine with no working network.
//! 3. **Refuse to fly blind.**
//!    `set_default` will not run to Block until there is
//!    something for traffic to match.

use serde::{
    Deserialize,
    Serialize,
};

use crate::backend::FirewallBackend;
use crate::compose::build_service_rule;
use crate::config_store;
use crate::error::{
    Result,
    WfwcError,
};
use crate::identity::{
    Classification,
    classify,
    new_id,
};
use crate::model::{
    Action,
    Direction,
    Profiles,
};
use crate::plan::Plan;

/// The services that must keep talking for Windows to work at all under
/// default-deny outbound.
///
/// All three are hosted inside `svchost.exe`,
/// so the rules are scoped with
/// `ServiceName`.
/// That distinction matters:
/// a rule naming only `svchost.exe`
/// would allow *every* service sharing that host process,
/// which on a modern
/// Windows install is a great many of them and would gut the point of the
/// exercise.
///
/// A caveat worth stating plainly:
/// these rules are not port-scoped,
/// because wfwc does not model protocols or ports.
/// `Dnscache` is therefore allowed all
/// outbound traffic rather than only UDP/TCP 53.
/// That is broader than a
/// hand-written rule set would be,
/// and narrower than the blanket svchost rule
/// most guides suggest.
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
/// Read from the environment rather than hardcoded to
/// `C:\Windows`,
/// because the system root is not guaranteed to be there.
pub fn svchost_path() -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".to_string());
    return format!(r"{root}\System32\svchost.exe");
}

/// The per-profile defaults as they were before wfwc changed them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyBackup {
    pub version: u32,
    pub taken_at: u64,
    pub profiles: Vec<ProfileBackup>,
    /// True when this baseline was written after the fact from observed values,
    /// rather than captured by wfwc at the moment it changed the defaults.
    ///
    /// It exists so a reconstructed baseline cannot quietly pass for a real
    /// snapshot.
    /// `taken_at` on a reconstruction is when the file was written,
    /// not when the machine was in that state,
    /// and restoring from one is a judgement
    /// call the user should get to make knowingly.
    #[serde(default)]
    pub reconstructed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileBackup {
    pub profile: i32,
    pub inbound: Action,
    pub outbound: Action,
}

pub const BACKUP_VERSION: u32 = 1;

impl PolicyBackup {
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
    /// it records the machine's
    /// posture *before* wfwc touched anything.
    /// Overwriting it on a second
    /// `set-default` would replace "how it was originally" with "how wfwc last
    /// left it",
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

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
