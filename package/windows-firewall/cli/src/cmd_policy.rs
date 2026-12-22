//! `wfwc policy ...`
//!
//! Milestone 1 provides `show` only. `bootstrap`, `set-default`, and `restore`
//! arrive in milestone 4, deliberately before the service exists: flipping the
//! default outbound action to Block is the riskiest thing wfwc can do, and it
//! should happen with a tool being driven by hand.

use std::io::{IsTerminal, Write};

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::elevation::is_elevated;
use wfwc_core::error::WfwcError;
use wfwc_core::model::{Action, Direction, Profiles};
use wfwc_core::policy::{
    self, BOOTSTRAP_SERVICES, PolicyBackup, bootstrap_plan, readiness, svchost_path,
};

use crate::cli::{ApplyOptions, PolicySetDefaultArgs, ProfileArg, profiles_from};
use crate::confirm::execute;
use crate::render;

pub fn show(firewall: &dyn FirewallBackend, json: bool) -> Result<()> {
    let policies = firewall.policy()?;

    if json {
        let view: Vec<_> = policies.iter().map(render::policy_json).collect();
        outln!("{}", serde_json::to_string_pretty(&view)?);
        return Ok(());
    }

    outln!("{}", render::policy_table(&policies));

    // The whole reason this command exists. An outbound allowlist is a no-op
    // while the default is already Allow, and that is Windows' out-of-the-box
    // posture — so anyone building an allowlist needs to be told this once,
    // clearly, rather than discovering it after adding 200 rules that do
    // nothing.
    let permissive: Vec<String> = policies
        .iter()
        .filter(|p| p.default_outbound == Action::Allow)
        .map(|p| p.profile.label())
        .collect();

    if !permissive.is_empty() {
        outln!(
            "\nnote: outbound traffic is allowed by default on: {}",
            permissive.join(", ")
        );
        outln!(
            "      outbound ALLOW rules have no effect until the default is Block\n\
             \x20     (`wfwc policy bootstrap` then `wfwc policy set-default` — milestone 4)"
        );
    }

    let disabled: Vec<String> = policies
        .iter()
        .filter(|p| !p.enabled)
        .map(|p| p.profile.label())
        .collect();
    if !disabled.is_empty() {
        outln!(
            "\nwarning: the firewall is OFF for: {} — no rule of any kind applies there",
            disabled.join(", ")
        );
    }

    if let Some(backup) = PolicyBackup::load()? {
        outln!(
            "\na baseline of the original defaults exists{}; \
             `wfwc policy restore` puts them back",
            if backup.reconstructed {
                " (reconstructed after the fact, not a captured snapshot)"
            } else {
                ""
            }
        );
    }

    Ok(())
}

pub fn bootstrap(firewall: &dyn FirewallBackend, apply_options: &ApplyOptions, _json: bool) -> Result<()> {
    outln!(
        "These rules let Windows keep working once outbound traffic is denied by\n\
         default. All three services run inside {}, so each rule is scoped with a\n\
         ServiceName rather than naming the host process — a rule naming only\n\
         svchost.exe would allow every service sharing it.\n",
        svchost_path()
    );
    for (service, why) in BOOTSTRAP_SERVICES {
        outln!("  {service:<10} {why}");
    }
    outln!(
        "\nNote: wfwc does not model ports, so these allow the services' outbound\n\
         traffic generally rather than only DNS/DHCP/NTP ports. That is broader than\n\
         a hand-written rule set and much narrower than allowing svchost.exe wholesale.\n"
    );

    let plan = bootstrap_plan(firewall)?;
    if plan.is_empty() {
        outln!("all bootstrap rules are already in place");
    } else {
        execute(firewall, &plan, apply_options, "creating bootstrap rules")?;
    }

    // Mentioned, not done. `bootstrap` adds three firewall rules; installing a
    // LocalSystem service is a different order of change and should be a decision
    // the user makes explicitly. `policy set-default` refuses without it, which
    // is where the consequence actually lands.
    if let Ok(cfg) = wfwc_core::config_store::load()
        && !cfg.watches.is_empty()
        && !crate::cmd_service::is_installed()
    {
        outln!(
            "\nnote: {} watch(es) are configured but the wfwc service is not installed.\n\
             \x20     Install it before going default-deny — otherwise a program whose\n\
             \x20     executable moves (any version-managed tool) drops off its own\n\
             \x20     allowlist and loses network access until someone runs\n\
             \x20     `wfwc watch sync` by hand.\n\
             \x20     `wfwc service install`",
            cfg.watches.len()
        );
    }

    Ok(())
}

pub fn set_default(
    firewall: &dyn FirewallBackend,
    args: &PolicySetDefaultArgs,
    _json: bool,
) -> Result<()> {
    let dir: Direction = args.direction.into();
    let action: Action = args.action.into();

    let profiles: Vec<Profiles> = if args.profile.is_empty() {
        vec![Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC]
    } else {
        [ProfileArg::Domain, ProfileArg::Private, ProfileArg::Public]
            .into_iter()
            .filter(|p| {
                args.profile.iter().any(|a| {
                    matches!(
                        (a, p),
                        (ProfileArg::All, _)
                            | (ProfileArg::Domain, ProfileArg::Domain)
                            | (ProfileArg::Private, ProfileArg::Private)
                            | (ProfileArg::Public, ProfileArg::Public)
                    )
                })
            })
            .map(|p| profiles_from(&[p]))
            .collect()
    };

    let names: Vec<String> = profiles.iter().map(|p| p.label()).collect();

    outln!(
        "about to set the default {} action to {} on: {}\n",
        dir.token(),
        action.token(),
        names.join(", ")
    );

    // The readiness gate only applies to the dangerous direction. Setting the
    // default back to Allow, or changing inbound, needs no such ceremony.
    let dangerous = dir == Direction::Out && action == Action::Block;

    if dangerous {
        // Two readiness checks. The first is about rules existing at all; the
        // second is about them staying correct.
        let mut blockers: Vec<String> = Vec::new();
        if let Some(why) = readiness(firewall)? {
            blockers.push(why);
        }
        if let Some(why) = service_readiness()? {
            blockers.push(why);
        }

        if !blockers.is_empty() {
            let joined = blockers.join("\n\n");
            if !args.force {
                return Err(WfwcError::Invalid(format!(
                    "not ready for default-deny outbound.\n\n{joined}\n\n\
                     hint: pass --force to proceed anyway, but read the above first"
                )));
            }
            outln!("warning: proceeding despite --force\n{joined}\n");
        }
    }

    if args.apply.dry_run {
        outln!("(dry run — nothing was changed)");
        return Ok(());
    }

    if !is_elevated() {
        return Err(WfwcError::NotElevated("changing the firewall default action"));
    }

    // Back up before touching anything, and only the first time — the first
    // backup is the one that records the machine as it was before wfwc existed.
    let backup = PolicyBackup::capture(firewall)?;
    if backup.save_once()? {
        outln!("saved the original defaults to {}",
            wfwc_core::config_store::policy_backup_path().display());
    }

    if dangerous && !args.apply.yes && !confirm_typed()? {
        outln!("aborted — nothing was changed");
        return Ok(());
    }

    policy::set_default(firewall, &profiles, dir, action)?;

    outln!("\ndone. current posture:\n");
    outln!("{}", render::policy_table(&firewall.policy()?));

    if dangerous {
        outln!(
            "\nIf the machine loses network access, `wfwc policy restore` puts the\n\
             defaults back. If wfwc itself will not run, the out-of-band escape is:\n\
             \x20 netsh advfirewall set allprofiles firewallpolicy allowinbound,allowoutbound"
        );
    }

    Ok(())
}

/// Refuse default-deny when watches exist but nothing keeps them reconciled.
///
/// This is the check that answers "should `policy bootstrap` install the service
/// automatically?" — no, because installing a LocalSystem service is a
/// categorically heavier action than adding three firewall rules, and burying it
/// inside a command named `bootstrap` would be a surprising side effect in a
/// security tool. It also bakes a binary path into the SCM, which is the wrong
/// thing to do silently.
///
/// The risk it is reaching for is real, though, and it belongs *here* — at the
/// irreversible moment — rather than one command earlier:
///
/// Under default-deny, a watch's rules going stale does not merely lose
/// protection, it **loses connectivity**. A version-managed tool that updates
/// (mise repoints a junction, the resolved path changes) drops off its own
/// allowlist until something reconciles. Without the service, "something" is a
/// human running `wfwc watch sync` — quite possibly the human who just lost the
/// network.
fn service_readiness() -> Result<Option<String>> {
    let watches = wfwc_core::config_store::load()?.watches;
    if watches.is_empty() {
        // No watches, nothing to go stale.
        return Ok(None);
    }

    if crate::cmd_service::is_installed() {
        return Ok(None);
    }

    Ok(Some(format!(
        "{} watch(es) are configured but the wfwc service is not installed.\n\
         Under default-deny, a watch whose rules go stale does not just lose \
         protection — the program\n\
         loses network access. Version-managed tools (mise, scoop, nvm) move their \
         executables on every\n\
         update, so this is a matter of when, not if.\n\
         hint: `wfwc service install` then `wfwc service start`",
        watches.len()
    )))
}

/// A typed confirmation, not a y/n.
///
/// Deliberately more friction than the usual prompt: this is the one action that
/// can leave the machine unable to reach the network to fix itself, and muscle
/// memory should not be enough to trigger it.
fn confirm_typed() -> Result<bool> {
    const PHRASE: &str = "block outbound";

    if !std::io::stdin().is_terminal() {
        outln!("refusing to change the default action non-interactively; pass --yes to proceed");
        return Ok(false);
    }

    out!("type `{PHRASE}` to confirm: ");
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim() == PHRASE)
}

pub fn restore(firewall: &dyn FirewallBackend, apply_options: &ApplyOptions, _json: bool) -> Result<()> {
    let Some(backup) = PolicyBackup::load()? else {
        return Err(WfwcError::Invalid(
            "no policy backup exists — wfwc has never changed this machine's defaults"
                .to_string(),
        ));
    };

    if backup.reconstructed {
        outln!(
            "warning: this baseline was RECONSTRUCTED after the fact, not captured by\n\
             \x20        wfwc at the moment the defaults changed. It records what the\n\
             \x20        machine was observed to be, which is not the same as a snapshot.\n"
        );
    }
    outln!("restoring the defaults recorded at {}:\n", backup.taken_at);
    for p in &backup.profiles {
        outln!(
            "  {:<8} in={} out={}",
            Profiles(p.profile).label(),
            p.inbound.token().to_lowercase(),
            p.outbound.token().to_lowercase()
        );
    }

    if apply_options.dry_run {
        outln!("\n(dry run — nothing was changed)");
        return Ok(());
    }
    if !is_elevated() {
        return Err(WfwcError::NotElevated("restoring the firewall defaults"));
    }

    let n = policy::restore(firewall, &backup)?;
    outln!("\nrestored {n} profile(s)\n");
    outln!("{}", render::policy_table(&firewall.policy()?));
    Ok(())
}
