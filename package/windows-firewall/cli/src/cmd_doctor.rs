//! `wfwc doctor` — check every assumption wfwc makes, then say what to do next.
//!
//! Two jobs, and the second is the one that matters on a fresh machine.
//!
//! The checks catch failures that look like success: Group Policy silently
//! discarding local rules, a ProgramData ACL that lets an unprivileged user drive
//! a LocalSystem service, allow-rules that do nothing because the default is
//! already Allow.
//!
//! The **next steps** exist because knowing the state of a machine is useless if
//! you do not know the order of operations. Reaching a working default-deny means
//! bootstrap → allowlist → install service → flip, and doing those out of order
//! breaks the network in ways that are hard to diagnose *from the machine whose
//! network you just broke*. Nobody should have to remember that; the tool already
//! knows what it has and what it is missing.

use wfwc_core::Result;
use wfwc_core::backend::{FirewallBackend, ModifyState};
use wfwc_core::config_store;
use wfwc_core::elevation::is_elevated;
use wfwc_core::identity::{Classification, classify};
use wfwc_core::model::{Action, Direction};
use wfwc_core::policy::{BOOTSTRAP_SERVICES, PolicyBackup};

use crate::render;

/// One diagnostic result. Severity drives the prefix and the summary counts.
enum Level {
    Ok,
    Warn,
    Fail,
}

impl Level {
    fn prefix(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Fail => "FAIL",
        }
    }
}

pub fn run(firewall: &dyn FirewallBackend) -> Result<()> {
    let mut findings: Vec<(Level, String)> = Vec::new();
    let mut next_steps: Vec<String> = Vec::new();

    // Reaching this point at all means CoCreateInstance(NetFwPolicy2) succeeded,
    // which is the real liveness check for the firewall service.
    findings.push((
        Level::Ok,
        "Windows Firewall service is reachable (INetFwPolicy2 bound)".to_string(),
    ));

    if is_elevated() {
        findings.push((Level::Ok, "running elevated".to_string()));
    } else {
        findings.push((
            Level::Ok,
            "not elevated — reads work, and mutating commands re-run themselves under sudo"
                .to_string(),
        ));
    }

    // The silent-failure check: Group Policy accepting rules and never applying them.
    let state = firewall.modify_state()?;
    findings.push((
        match state {
            ModifyState::Ok => Level::Ok,
            ModifyState::GroupPolicyOverride => Level::Fail,
            ModifyState::InboundBlocked => Level::Warn,
        },
        render::modify_state_label(state).to_string(),
    ));

    let policies = firewall.policy()?;
    for profile in &policies {
        if profile.enabled {
            findings.push((
                Level::Ok,
                format!(
                    "profile {:<8} firewall on, default in={} out={}",
                    profile.profile.label(),
                    profile.default_inbound.token().to_lowercase(),
                    profile.default_outbound.token().to_lowercase()
                ),
            ));
        } else {
            findings.push((
                Level::Fail,
                format!(
                    "profile {:<8} FIREWALL IS OFF — no rule applies on this profile",
                    profile.profile.label()
                ),
            ));
        }
    }

    let rules = firewall.list_rules()?;
    let managed: Vec<_> = rules
        .iter()
        .filter(|r| matches!(classify(r), Classification::Managed(_)))
        .collect();
    findings.push((
        Level::Ok,
        format!(
            "{} wfwc-managed rule(s) of {} total on this machine",
            managed.len(),
            rules.len()
        ),
    ));

    // --- the data directory's ACL -------------------------------------------
    //
    // The README claimed doctor verified this long before doctor actually did.
    let data_dir = config_store::data_dir();
    if data_dir.exists() {
        match config_store::acl_is_protected(&data_dir) {
            Ok(true) => findings.push((
                Level::Ok,
                format!("{} has a protected ACL", data_dir.display()),
            )),
            Ok(false) => {
                findings.push((
                    Level::Fail,
                    format!(
                        "{} does NOT have a protected ACL — unprivileged users may be able to \
                         write the watch list, and the service would then create firewall \
                         rules on their behalf",
                        data_dir.display()
                    ),
                ));
                next_steps.push(
                    "repair the data directory ACL by running any `wfwc watch` command \
                     elevated, which rewrites it"
                        .to_string(),
                );
            }
            Err(e) => findings.push((
                Level::Warn,
                format!("could not read the ACL on {}: {e}", data_dir.display()),
            )),
        }
    }

    // --- where this binary lives --------------------------------------------
    if let Ok(exe) = std::env::current_exe()
        && exe.to_string_lossy().to_lowercase().contains(r"\users\")
    {
        findings.push((
            Level::Warn,
            format!(
                "wfwc.exe is running from {} — under C:\\Users, so `service install` will \
                 refuse (a LocalSystem service must not run from a user-writable path)",
                exe.parent().unwrap_or(&exe).display()
            ),
        ));
        next_steps.push(
            "copy wfwc.exe and wfwc-svc.exe somewhere only administrators can write, \
             e.g. C:\\Program Files\\wfwc, and run from there"
                .to_string(),
        );
    }

    // --- the service --------------------------------------------------------
    let watches = config_store::load()?.watches;
    let service_installed = crate::cmd_service::is_installed();

    if service_installed {
        findings.push((Level::Ok, "the wfwc service is installed".to_string()));
    } else if watches.is_empty() {
        findings.push((
            Level::Ok,
            "the wfwc service is not installed (not needed until you add a watch)".to_string(),
        ));
    } else {
        findings.push((
            Level::Warn,
            format!(
                "{} watch(es) configured but the service is not installed — nothing \
                 reconciles them automatically",
                watches.len()
            ),
        ));
        next_steps.push("`wfwc service install` then `wfwc service start`".to_string());
    }

    // --- default-deny readiness ---------------------------------------------
    let deny_outbound: Vec<String> = policies
        .iter()
        .filter(|p| p.default_outbound == Action::Block)
        .map(|p| p.profile.label())
        .collect();
    let allow_outbound: Vec<String> = policies
        .iter()
        .filter(|p| p.default_outbound == Action::Allow)
        .map(|p| p.profile.label())
        .collect();

    let missing_bootstrap: Vec<&str> = BOOTSTRAP_SERVICES
        .iter()
        .map(|(service, _)| *service)
        .filter(|service| {
            !managed.iter().any(|r| {
                r.service
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case(service))
            })
        })
        .collect();

    if missing_bootstrap.is_empty() {
        findings.push((
            Level::Ok,
            "core services (DHCP, DNS, time) have outbound allow rules".to_string(),
        ));
    } else if deny_outbound.is_empty() {
        findings.push((
            Level::Ok,
            format!(
                "core services not yet allowlisted ({}) — not needed while outbound \
                 defaults to Allow",
                missing_bootstrap.join(", ")
            ),
        ));
    } else {
        // Outbound already denied AND DNS has no rule. This is the state that
        // presents as "the internet is broken" with no obvious cause.
        findings.push((
            Level::Fail,
            format!(
                "outbound is denied by default on {} but these core services have no allow \
                 rule: {}. DNS and DHCP are broken or about to be.\n\
                 \x20      Windows may also be using DNS-over-HTTPS (TCP 443), which its own \
                 `Core Networking - DNS (UDP-Out)` rule does NOT cover.",
                deny_outbound.join(", "),
                missing_bootstrap.join(", ")
            ),
        ));
        next_steps.insert(
            0,
            "`wfwc policy bootstrap` — urgently, name resolution is affected".to_string(),
        );
    }

    // Allow-rules that cannot do anything yet.
    let outbound_allow_rules = managed
        .iter()
        .filter(|r| r.direction == Direction::Out && r.action == Action::Allow)
        .count();
    if outbound_allow_rules > 0 && !allow_outbound.is_empty() {
        findings.push((
            Level::Warn,
            format!(
                "{outbound_allow_rules} outbound ALLOW rule(s) have no effect: outbound is \
                 allowed by default on {}",
                allow_outbound.join(", ")
            ),
        ));
        next_steps.push(
            "`wfwc policy set-default --direction out --action block` to make the allowlist \
             mean something"
                .to_string(),
        );
    }

    // --- pre-existing exemptions --------------------------------------------
    //
    // Store/MSIX apps carry package-scoped allow rules that predate any flip. On
    // a stock Windows 11 there are dozens, and they are invisible unless you go
    // looking — which makes an allowlist mean rather less than it appears to.
    if !deny_outbound.is_empty() {
        let package_allows = rules
            .iter()
            .filter(|r| {
                r.direction == Direction::Out
                    && r.action == Action::Allow
                    && r.enabled
                    && r.program.is_none()
                    && r.service.is_none()
                    && !r.is_wfwc_grouped()
            })
            .count();
        if package_allows > 0 {
            findings.push((
                Level::Warn,
                format!(
                    "{package_allows} pre-existing outbound ALLOW rule(s) name no program — \
                     mostly Store/MSIX apps, scoped by package rather than path. They bypass \
                     default-deny.\n\
                     \x20      `wfwc rule list --all` shows them; wfwc will not touch them."
                ),
            ));
        }
    }

    if PolicyBackup::load()?.is_none() && !deny_outbound.is_empty() {
        findings.push((
            Level::Warn,
            "outbound is denied by default but no baseline of the previous defaults was \
             recorded — `wfwc policy restore` has nothing to put back"
                .to_string(),
        ));
    }

    // --- first-run guidance -------------------------------------------------
    if watches.is_empty() {
        next_steps.push(
            "`wfwc watch add <dir> --direction out --action allow|block` to cover a directory"
                .to_string(),
        );
    }

    let mut failures = 0usize;
    let mut warnings = 0usize;
    for (level, message) in &findings {
        match level {
            Level::Fail => failures += 1,
            Level::Warn => warnings += 1,
            Level::Ok => {}
        }
        outln!("[{:>4}] {}", level.prefix(), message);
    }

    outln!(
        "\n{} check(s): {failures} failure(s), {warnings} warning(s)",
        findings.len()
    );

    if next_steps.is_empty() {
        outln!("\nnothing to do — this machine is set up.");
    } else {
        outln!("\nnext steps, in this order:");
        for (index, step) in next_steps.iter().enumerate() {
            outln!("  {}. {step}", index + 1);
        }
        outln!("\n(`wfwc help <command>` explains any of these)");
    }

    Ok(())
}
