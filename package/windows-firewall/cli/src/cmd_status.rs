//! What:
//! `wfwc` with no command prints the state of this computer and what needs attention.
//! Why:
//! the default view should tell a person what is going on and which command fixes each problem.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function run(firewall: FirewallBackend, json: boolean): void;
//! ```

/// What:
/// imports `Duration`,
/// an owned span of time used for the refused-connection window.
/// Why:
/// the overview counts refusals from the last hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date arithmetic replaces Duration.
/// ```
use std::time::Duration;

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// collecting status can fail on firewall or network calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend` and `ModifyState`;
/// the first is the firewall trait and the second reports Group Policy overrides.
/// Why:
/// the overview reads rules,
/// policy and modification state through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend, ModifyState } from './backend';
/// ```
use wfwc_core::backend::{
    FirewallBackend,
    ModifyState,
};
/// What:
/// imports `config_store`,
/// the module that loads watches and names the data folder.
/// Why:
/// the overview counts folder rules and checks the data folder's permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as configStore from './config_store';
/// ```
use wfwc_core::config_store;
/// What:
/// imports `is_elevated`,
/// the helper that reports whether the process has Administrator rights.
/// Why:
/// reading refused-connection records requires elevation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isElevated } from './elevation';
/// ```
use wfwc_core::elevation::is_elevated;
/// What:
/// imports `Classification` and `classify`,
/// the identity classifier and its result enum.
/// Why:
/// the overview counts wfwc rules that became orphans after being edited elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Classification, classify } from './identity';
/// ```
use wfwc_core::identity::{
    Classification,
    classify,
};
/// What:
/// imports `Action`,
/// the allow-or-block enum.
/// Why:
/// the default-action closure turns each policy action into a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action } from './model';
/// ```
use wfwc_core::model::Action;

/// What:
/// imports the output helpers `self`,
/// `BAD`,
/// `DIM`,
/// `GOOD`,
/// `TITLE`,
/// `WARN` and `paint`.
/// Why:
/// the overview prints styled titles,
/// success,
/// warning and dim lines and JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, BAD, DIM, GOOD, TITLE, WARN, paint } from './output';
/// ```
use crate::output::{
    self,
    BAD,
    DIM,
    GOOD,
    TITLE,
    WARN,
    paint,
};
/// What:
/// imports `ProfileState`,
/// the JSON record for one network type's firewall state.
/// Why:
/// the JSON overview lists profiles through that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProfileState } from './reports';
/// ```
use crate::reports::ProfileState;

/// What:
/// `RECENT: Duration` is the one-hour window the refused-connection count covers.
/// Why:
/// a short window makes the overview a report on current activity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECENT = 60 * 60_000;
/// ```
const RECENT: Duration = Duration::from_secs(60 * 60);
/// What:
/// `COUNT_LIMIT: usize` is the most refused events counted.
/// Why:
/// the overview should stay cheap even on a busy machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNT_LIMIT = 2000;
/// ```
const COUNT_LIMIT: usize = 2000;

/// What:
/// `struct Problem` is one thing to tell the person,
/// with the command that deals with it.
/// Why:
/// each warning carries its fix so the overview is actionable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Problem { what: string; fix: string | null }
/// ```
#[derive(serde::Serialize)]
struct Problem {
    /// What:
    /// `what: String` is the problem description;
    /// its sibling `&str` would borrow.
    /// Why:
    /// formatted messages are built at runtime and owned by the report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// what: string;
    /// ```
    what: String,
    /// What:
    /// `fix: Option<String>` is an optional owned command suggestion;
    /// `Some` carries text and `None` means no fix.
    /// Why:
    /// some policy problems cannot be fixed by a wfwc command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fix: string | null;
    /// ```
    fix: Option<String>,
}

/// What:
/// `struct Overview` is the `--json` form of the whole status overview.
/// Why:
/// scripts need networks,
/// profile states,
/// counts,
/// service state,
/// refusals and problems in one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Overview { networks: Network[]; profiles: ProfileState[]; rules: number; folders: number; serviceInstalled: boolean; refusedLastHour: number | null; problems: Problem[] }
/// ```
#[derive(serde::Serialize)]
struct Overview {
    /// What:
    /// `networks: Vec<Network>` is the connected network list;
    /// its siblings are `&[Network]` and `[Network; N]`.
    /// Why:
    /// the number of connected networks varies.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// networks: Network[];
    /// ```
    networks: Vec<wfwc_core::network::Network>,
    /// What:
    /// `profiles: Vec<ProfileState>` is the per-profile state list.
    /// Why:
    /// JSON consumers read each network type's firewall setting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// profiles: ProfileState[];
    /// ```
    profiles: Vec<ProfileState>,
    /// What:
    /// `rules: usize` is the number of Windows rules;
    /// its siblings are `u32` and `u64`.
    /// Why:
    /// counting a vector in Rust yields `usize`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rules: number;
    /// ```
    rules: usize,
    /// What:
    /// `folders: usize` is the number of folder rules.
    /// Why:
    /// the count reports how many watched folders exist.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folders: number;
    /// ```
    folders: usize,
    /// What:
    /// `service_installed: bool` says whether the background service is installed.
    /// Why:
    /// scripts need to detect a missing reconciler.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// serviceInstalled: boolean;
    /// ```
    service_installed: bool,
    /// What:
    /// `refused_last_hour: Option<usize>` is the optional count of refused-connection kinds in the last hour.
    /// Why:
    /// reading that count needs elevation,
    /// so it may be absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusedLastHour: number | null;
    /// ```
    refused_last_hour: Option<usize>,
    /// What:
    /// `problems: Vec<Problem>` is the list of things that need attention.
    /// Why:
    /// the JSON overview carries the same warnings as the terminal view.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// problems: Problem[];
    /// ```
    problems: Vec<Problem>,
}

/// What:
/// `fn run` collects and prints the overview.
/// Why:
/// it is the default command and also the summary for `status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(firewall: FirewallBackend, json: boolean): void;
/// ```
pub fn run(
    firewall: &dyn FirewallBackend,
    json: bool,
) -> Result<()> {
    // `firewall.policy()?`, `network::connected()?`, `firewall.list_rules()?` and `config_store::load()?` gather the state; `?` returns early on error.
    let policies = firewall.policy()?;
    let networks = wfwc_core::network::connected()?;
    let rules = firewall.list_rules()?;
    let folders = config_store::load()?.watches;
    let service = crate::cmd_service::is_installed();
    // `let mut problems = Vec::new();` collects warnings before the JSON or terminal output.
    let mut problems = Vec::new();
    // What: `let mut add = |what: String, fix: Option<&str>| { ... };` defines a mutable closure that pushes a `Problem`; `fix.map(str::to_string)` copies an optional borrowed fix into an owned string.
    // Why: every check below reports through the same collector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const add = (what: string, fix?: string) => problems.push({ what, fix: fix ?? null });
    // ```
    let mut add = |what: String, fix: Option<&str>| {
        problems.push(Problem {
            what,
            fix: fix.map(str::to_string),
        });
    };

    // `match firewall.modify_state()?` checks whether policy overrides local rules; each variant adds a problem when it restricts changes.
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
    // `for policy in &policies` borrows each profile policy and adds a problem when the firewall is off.
    for policy in &policies {
        if !policy.enabled {
            add(
                format!("the firewall is off on {} networks", policy.profile.label()),
                Some("wfwc firewall on"),
            );
        }
    }
    // What: `.iter().filter(|r| { ... }).count()` counts rules classified as orphans whose grouping is wfwc's group; `matches!` tests the classification pattern.
    // Why: renamed or edited wfwc rules need attention so the person can review or remove them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const orphans = rules.filter(r => classify(r).kind === 'Orphan' && r.grouping === GROUP).length;
    // ```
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
    // `let data = config_store::data_dir();` gets the owned data folder path to inspect its permissions.
    let data = config_store::data_dir();
    // `data.exists() && matches!(config_store::acl_is_protected(&data), Ok(false))` reports a readable-by-users data folder; `&data` borrows the path.
    if data.exists() && matches!(config_store::acl_is_protected(&data), Ok(false)) {
        add(
            format!("{} can be written by ordinary users", data.display()),
            Some("wfwc sync"),
        );
    }

    // The security log and audit setting need an administrator.
    // `let mut refused = None;` starts with no refusal count until an elevated read succeeds.
    let mut refused = None;
    if is_elevated() {
        // The overview is still worth printing when this one part cannot be read.
        // `match wfwc_core::audit::records_blocked()` checks the audit setting; nested `match` reads recent events or adds the error.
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
        // `Overview { ... }` builds the JSON record; `.iter().map(ProfileState::from).collect()` converts each borrowed policy.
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
    // `for network in &networks` borrows each connected network and looks up its matching policy.
    for network in &networks {
        let Some(policy) = policies
            .iter()
            .find(|p| return p.profile == network.profile)
        else {
            continue;
        };
        // `if !policy.enabled { paint(BAD, ...) } else { paint(GOOD, ...) }` picks the firewall state words and colour.
        let state = if !policy.enabled {
            paint(BAD, "firewall OFF")
        } else {
            paint(GOOD, "firewall on")
        };
        // `let way = |action: Action| { ... };` maps an action to its past-tense word for the summary sentence.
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
    // `.iter().filter(|r| return r.is_wfwc_grouped()).count()` counts rules made by wfwc.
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
    // `match refused` prints nothing-refused, a count with the blocked hint, or the elevation hint when the count is absent.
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
    // `for problem in &problems` borrows each problem; `.as_deref().map(|f| return format!(...)).unwrap_or_default()` formats an optional fix or an empty string.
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
