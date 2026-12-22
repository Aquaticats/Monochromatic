//! What applies when no rule does:
//! `firewall`,
//! `default`,
//! `lockdown`,
//! `unlock` and `network`.

use wfwc_core::Result;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::error::WfwcError;
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
};
use wfwc_core::plan::apply;
use wfwc_core::policy::{
    self,
    PolicyBackup,
    bootstrap_plan,
    readiness,
};

use crate::args::{
    ApplyArgs,
    CategoryArg,
    DefaultArgs,
    FirewallArgs,
    NetworkArgs,
    SwitchArg,
    profiles_or,
};
use crate::output::{
    self,
    BAD,
    GOOD,
    WARN,
    paint,
};
use crate::reports::ProfileState;

/// The three network types.
pub const PROFILES: [Profiles; 3] = [Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC];
/// What a person types to confirm blocking everything outgoing.
const PHRASE: &str = "block outbound";

/// The network types named by the options,
/// all three when none are.
fn chosen(mask: Profiles) -> Vec<Profiles> {
    return PROFILES
        .into_iter()
        .filter(|p| return mask.contains(*p))
        .collect();
}

/// Show or set whether networks are public or private.
pub fn network(
    args: &NetworkArgs,
    json: bool,
) -> Result<()> {
    if let Some(category) = args.category {
        let changed = wfwc_core::network::set_private(
            args.name.as_deref(),
            matches!(category, CategoryArg::Private),
        )?;
        outln!(
            "{} {} is now {}",
            paint(GOOD, "done:"),
            changed.name,
            changed.profile.label()
        );
        return Ok(());
    }
    let networks = wfwc_core::network::connected()?;
    if json {
        return output::json(&networks);
    }
    if networks.is_empty() {
        outln!("no network is connected");
    }
    for network in networks {
        outln!("{}: {}", network.name, network.profile.label());
    }
    return Ok(());
}

/// Show or switch the whole firewall.
pub fn firewall(
    backend: &dyn FirewallBackend,
    args: &FirewallArgs,
    json: bool,
) -> Result<()> {
    let Some(state) = args.state else {
        return print_defaults(backend, json);
    };
    let on = matches!(state, SwitchArg::On);
    let profiles = chosen(profiles_or(&args.profile, Profiles::ALL));
    let names: Vec<String> = profiles.iter().map(|p| return p.label()).collect();
    if args.apply.dry_run {
        outln!(
            "would turn the firewall {} for {}",
            if on { "on" } else { "off" },
            names.join(", ")
        );
        return Ok(());
    }
    if !on
        && !args.apply.yes
        && !crate::confirm::ask(&format!(
            "Turn the firewall off for {} networks?",
            names.join(", ")
        ))?
    {
        outln!("nothing was changed");
        return Ok(());
    }
    for profile in profiles {
        backend.set_profile_enabled(profile, on)?;
    }
    return print_defaults(backend, json);
}

/// Per network type:
/// whether the firewall is on and what happens without a rule.
pub fn print_defaults(
    backend: &dyn FirewallBackend,
    json: bool,
) -> Result<()> {
    let policies = backend.policy()?;
    if json {
        let view: Vec<ProfileState> = policies.iter().map(ProfileState::from).collect();
        return output::json(&view);
    }
    let mut table = output::table(&[
        "NETWORKS",
        "FIREWALL",
        "INCOMING WITHOUT A RULE",
        "OUTGOING WITHOUT A RULE",
    ]);
    for p in policies {
        table.add_row(vec![
            comfy_table::Cell::new(p.profile.label()),
            if p.enabled {
                comfy_table::Cell::new("on").fg(comfy_table::Color::Green)
            } else {
                comfy_table::Cell::new("OFF").fg(comfy_table::Color::Red)
            },
            output::action_cell(p.default_inbound),
            output::action_cell(p.default_outbound),
        ]);
    }
    outln!("{table}");
    return Ok(());
}

/// Show or set the defaults.
pub fn default_action(
    backend: &dyn FirewallBackend,
    args: &DefaultArgs,
    json: bool,
) -> Result<()> {
    let (Some(way), Some(verdict)) = (args.direction, args.action) else {
        return print_defaults(backend, json);
    };
    let (direction, action): (Direction, Action) = (way.into(), verdict.into());
    if direction == Direction::Out && action == Action::Block {
        return Err(WfwcError::Invalid(
            "blocking everything outgoing is done with `wfwc lockdown`, which checks first"
                .to_string(),
        ));
    }
    let profiles = chosen(profiles_or(&args.profile, Profiles::ALL));
    if args.apply.dry_run {
        outln!("nothing was changed (preview)");
        return Ok(());
    }
    if action == Action::Allow
        && direction == Direction::In
        && !args.apply.yes
        && !crate::confirm::ask("Let every incoming connection through unless a rule blocks it?")?
    {
        outln!("nothing was changed");
        return Ok(());
    }
    PolicyBackup::capture(backend)?.save_once()?;
    policy::set_default(backend, &profiles, direction, action)?;
    return print_defaults(backend, json);
}

/// Block outgoing connections that no rule allows,
/// after checking the computer will still work.
pub fn lockdown(
    backend: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    let essentials = bootstrap_plan(backend)?;
    if !essentials.is_empty() {
        outln!("Windows needs these to keep the network working, so they are allowed first:");
        outln!("{}", essentials.describe());
    }
    if args.dry_run {
        outln!("then outgoing connections without a rule would be blocked; nothing was changed");
        return Ok(());
    }
    apply(backend, &essentials)?;
    let mut problems: Vec<String> = readiness(backend)?.into_iter().collect();
    if !wfwc_core::config_store::load()?.watches.is_empty() && !crate::cmd_service::is_installed() {
        problems.push(
            "folder rules go stale without the background service; run `wfwc setup`".to_string(),
        );
    }
    for problem in &problems {
        outln!("{} {problem}", paint(BAD, "not ready:"));
    }
    // --yes answers the confirmation; it does not wave problems through.
    if !problems.is_empty() && args.yes {
        return Err(WfwcError::Invalid(
            "fix the problems above, or run without --yes and confirm by hand".to_string(),
        ));
    }
    if !args.yes && !confirm_phrase()? {
        outln!("nothing was locked down");
        return Ok(());
    }
    PolicyBackup::capture(backend)?.save_once()?;
    policy::set_default(backend, &PROFILES, Direction::Out, Action::Block)?;
    print_defaults(backend, json)?;
    output::hint("see what gets refused: wfwc blocked      go back: wfwc unlock");
    return Ok(());
}

/// A typed phrase,
/// so that habit cannot cut the computer off.
fn confirm_phrase() -> Result<bool> {
    use std::io::{
        IsTerminal,
        Write,
    };
    if !std::io::stdin().is_terminal() {
        outln!(
            "{} no terminal to confirm in; pass --yes",
            paint(WARN, "note:")
        );
        return Ok(false);
    }
    let mut out = anstream::stdout();
    write!(
        out,
        "Type `{PHRASE}` to block all other outgoing connections: "
    )?;
    out.flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    return Ok(line.trim() == PHRASE);
}

/// Put back the defaults recorded before wfwc first changed them.
pub fn unlock(
    backend: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    let Some(saved) = PolicyBackup::load()? else {
        return Err(WfwcError::Invalid(
            "wfwc has not changed the defaults on this computer\nhint: `wfwc default out allow` sets it directly".to_string(),
        ));
    };
    if args.dry_run {
        for p in &saved.profiles {
            outln!(
                "would restore {}: incoming {}, outgoing {}",
                Profiles(p.profile).label(),
                p.inbound.token(),
                p.outbound.token()
            );
        }
        return Ok(());
    }
    policy::restore(backend, &saved)?;
    return print_defaults(backend, json);
}
