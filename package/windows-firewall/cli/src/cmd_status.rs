//! `wfwc` with no command:
//! the state of this computer and what needs attention.

use std::time::Duration;

use wfwc_core::Result;
use wfwc_core::backend::{
    FirewallBackend,
    ModifyState,
};
use wfwc_core::config_store;
use wfwc_core::elevation::is_elevated;
use wfwc_core::identity::{
    Classification,
    classify,
};
use wfwc_core::model::Action;

use crate::output::{
    self,
    BAD,
    DIM,
    GOOD,
    TITLE,
    WARN,
    paint,
};
use crate::reports::ProfileState;

/// The window the refused-connection count covers.
const RECENT: Duration = Duration::from_secs(60 * 60);
/// Most events counted.
const COUNT_LIMIT: usize = 2000;

/// Something to tell the person,
/// with the command that deals with it.
#[derive(serde::Serialize)]
struct Problem {
    /// What is wrong.
    what: String,
    /// What to run.
    fix: Option<String>,
}

/// The `--json` form of the overview.
#[derive(serde::Serialize)]
struct Overview {
    /// Connected networks.
    networks: Vec<wfwc_core::network::Network>,
    /// State per network type.
    profiles: Vec<ProfileState>,
    /// Number of Windows rules.
    rules: usize,
    /// Number of folder rules.
    folders: usize,
    /// Whether the background service is installed.
    service_installed: bool,
    /// Kinds of refused connection in the last hour,
    /// when readable.
    refused_last_hour: Option<usize>,
    /// What needs attention.
    problems: Vec<Problem>,
}

/// Collect and print the overview.
pub fn run(
    firewall: &dyn FirewallBackend,
    json: bool,
) -> Result<()> {
    let policies = firewall.policy()?;
    let networks = wfwc_core::network::connected()?;
    let rules = firewall.list_rules()?;
    let folders = config_store::load()?.watches;
    let service = crate::cmd_service::is_installed();
    let mut problems = Vec::new();
    let mut add = |what: String, fix: Option<&str>| {
        problems.push(Problem {
            what,
            fix: fix.map(str::to_string),
        });
    };

    match firewall.modify_state()? {
        ModifyState::Ok => {}
        ModifyState::GroupPolicyOverride => add(
            "Group Policy controls this firewall, so local rules are ignored".to_string(),
            None,
        ),
        ModifyState::InboundBlocked => add(
            "all incoming connections are blocked by policy, whatever the rules say".to_string(),
            None,
        ),
    }
    for policy in &policies {
        if !policy.enabled {
            add(
                format!("the firewall is off on {} networks", policy.profile.label()),
                Some("wfwc firewall on"),
            );
        }
    }
    let orphans = rules
        .iter()
        .filter(|r| {
            return matches!(classify(r), Classification::Orphan(_))
                && r.grouping == wfwc_core::GROUP;
        })
        .count();
    if orphans > 0 {
        add(
            format!(
                "{orphans} wfwc rules were renamed or edited elsewhere and are no longer tracked"
            ),
            Some("wfwc rules --mine"),
        );
    }
    if !folders.is_empty() && !service {
        add(
            "folder rules are not kept up to date because the background service is not installed"
                .to_string(),
            Some("wfwc setup"),
        );
    }
    let data = config_store::data_dir();
    if data.exists() && matches!(config_store::acl_is_protected(&data), Ok(false)) {
        add(
            format!("{} can be written by ordinary users", data.display()),
            Some("wfwc sync"),
        );
    }

    // The security log and audit setting need an administrator.
    let mut refused = None;
    if is_elevated() {
        // The overview is still worth printing when this one part cannot be read.
        match wfwc_core::audit::records_blocked() {
            Ok(true) => match wfwc_core::blocked::recent(RECENT, COUNT_LIMIT) {
                Ok(list) => refused = Some(list.len()),
                Err(error) => add(error.to_string(), None),
            },
            Ok(false) => add(
                "refused connections are not being recorded".to_string(),
                Some("wfwc blocked on"),
            ),
            Err(error) => add(error.to_string(), None),
        }
    }

    if json {
        return output::json(&Overview {
            profiles: policies.iter().map(ProfileState::from).collect(),
            networks,
            rules: rules.len(),
            folders: folders.len(),
            service_installed: service,
            refused_last_hour: refused,
            problems,
        });
    }

    if networks.is_empty() {
        outln!("{}", paint(TITLE, "no network is connected"));
    }
    for network in &networks {
        let Some(policy) = policies
            .iter()
            .find(|p| return p.profile == network.profile)
        else {
            continue;
        };
        let state = if !policy.enabled {
            paint(BAD, "firewall OFF")
        } else {
            paint(GOOD, "firewall on")
        };
        let way = |action: Action| {
            return if action == Action::Allow {
                "allowed"
            } else {
                "blocked"
            };
        };
        outln!(
            "{} ({}): {state}; without a rule, incoming is {} and outgoing is {}",
            paint(TITLE, &network.name),
            policy.profile.label(),
            way(policy.default_inbound),
            way(policy.default_outbound),
        );
    }
    let mine = rules.iter().filter(|r| return r.is_wfwc_grouped()).count();
    outln!(
        "Windows rules: {}, of them made by wfwc: {mine}. Folder rules: {}",
        rules.len(),
        folders.len()
    );
    outln!(
        "background service: {}",
        if service {
            "installed"
        } else {
            "not installed"
        }
    );
    match refused {
        Some(0) => outln!("nothing was refused in the last hour"),
        Some(count) => {
            outln!("{count} kinds of connection were refused in the last hour: wfwc blocked")
        }
        None if !is_elevated() => outln!(
            "{}",
            paint(
                DIM,
                "refused connections: wfwc blocked (asks for administrator)"
            )
        ),
        None => {}
    }
    if !problems.is_empty() {
        outln!();
    }
    for problem in &problems {
        let fix = problem
            .fix
            .as_deref()
            .map(|f| return format!("  ->  {f}"))
            .unwrap_or_default();
        outln!("{} {}{fix}", paint(WARN, "attention:"), problem.what);
    }
    outln!();
    output::hint("commands: wfwc --help");
    return Ok(());
}
