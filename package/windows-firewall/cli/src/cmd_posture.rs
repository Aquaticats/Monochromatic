//! What:
//! commands for what applies when no rule does:
//! `firewall`,
//! `default`,
//! `lockdown`,
//! `unlock` and `network`.
//! Why:
//! whole-firewall posture changes need checks,
//! backups and typed confirmation before they can cut off networking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function lockdown(backend: FirewallBackend, args: ApplyArgs, json: boolean): void;
//! ```

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// network,
/// policy and backup calls can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `FirewallBackend`,
/// the firewall trait implemented by the real and fake backends.
/// Why:
/// posture commands read and change profile settings through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend } from './backend';
/// ```
use wfwc_core::backend::FirewallBackend;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// blocked default changes,
/// missing backups and unready lockdowns are reported with that variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;
/// What:
/// imports `Action`,
/// `Direction` and `Profiles` from the core model.
/// Why:
/// posture commands set defaults and compare profile masks with those types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Direction, Profiles } from './model';
/// ```
use wfwc_core::model::{
    Action,
    Direction,
    Profiles,
};
/// What:
/// imports `apply`,
/// the function that applies a computed plan to the firewall.
/// Why:
/// lockdown applies the bootstrap allow plan before blocking the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply } from './plan';
/// ```
use wfwc_core::plan::apply;
/// What:
/// imports `self`,
/// `PolicyBackup`,
/// `bootstrap_plan` and `readiness` from the policy module.
/// Why:
/// posture changes save the original policy,
/// compute essential allows,
/// check readiness and set or restore defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PolicyBackup, bootstrapPlan, readiness, setDefault, restore } from './policy';
/// ```
use wfwc_core::policy::{
    self,
    PolicyBackup,
    bootstrap_plan,
    readiness,
};

/// What:
/// imports the parsed argument types `ApplyArgs`,
/// `CategoryArg`,
/// `DefaultArgs`,
/// `FirewallArgs`,
/// `NetworkArgs`,
/// `SwitchArg` and `profiles_or`.
/// Why:
/// posture commands read their options and resolve profile lists through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ApplyArgs, CategoryArg, DefaultArgs, FirewallArgs, NetworkArgs, SwitchArg } from './args';
/// import { profilesOr } from './args';
/// ```
use crate::args::{
    ApplyArgs,
    CategoryArg,
    DefaultArgs,
    FirewallArgs,
    NetworkArgs,
    SwitchArg,
    profiles_or,
};
/// What:
/// imports the output helpers `self`,
/// `BAD`,
/// `GOOD`,
/// `WARN` and `paint`.
/// Why:
/// posture output uses shared colours,
/// warning lines,
/// hints and JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { json, BAD, GOOD, WARN, paint } from './output';
/// ```
use crate::output::{
    self,
    BAD,
    GOOD,
    WARN,
    paint,
};
/// What:
/// imports `ProfileState`,
/// the JSON record for one profile's firewall state.
/// Why:
/// `print_defaults --json` converts each policy through that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProfileState } from './reports';
/// ```
use crate::reports::ProfileState;

/// What:
/// `PROFILES: [Profiles; 3]` lists the three network types;
/// the fixed array holds all three.
/// Why:
/// chosen-profile filtering and lockdown iterate this complete list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROFILES = [DOMAIN, PRIVATE, PUBLIC];
/// ```
pub const PROFILES: [Profiles; 3] = [Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC];
/// What:
/// `PHRASE: &str` is what a person types to confirm blocking everything outgoing.
/// Why:
/// typing the phrase makes lockdown a deliberate action rather than a habit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PHRASE = 'block outbound';
/// ```
const PHRASE: &str = "block outbound";

/// What:
/// `fn chosen` returns the network types named by the options,
/// all three when none are.
/// Why:
/// two commands filter the complete profile list by a bit mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chosen(mask: Profiles): Profiles[];
/// ```
fn chosen(mask: Profiles) -> Vec<Profiles> {
    // `.into_iter().filter(|p| return mask.contains(*p)).collect()` moves the fixed array's items and keeps profiles present in the mask.
    return PROFILES
        .into_iter()
        .filter(|p| return mask.contains(*p))
        .collect();
}

/// What:
/// `fn network` shows whether networks are public or private,
/// or sets one.
/// Why:
/// a person can mark the current network private without opening Windows settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function network(args: NetworkArgs, json: boolean): void;
/// ```
pub fn network(
    args: &NetworkArgs,
    json: bool,
) -> Result<()> {
    // `if let Some(category) = args.category` copies the optional new category and calls `network::set_private` with the optional borrowed name.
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
    // `wfwc_core::network::connected()?` lists connected networks when only showing state.
    let networks = wfwc_core::network::connected()?;
    if json {
        return output::json(&networks);
    }
    if networks.is_empty() {
        outln!("no network is connected");
    }
    // `for network in networks` consumes each network and prints its name and profile label.
    for network in networks {
        outln!("{}: {}", network.name, network.profile.label());
    }
    return Ok(());
}

/// What:
/// `fn firewall` shows or switches the whole firewall.
/// Why:
/// turning it off is dangerous,
/// so it asks unless `--yes` was given,
/// and turning it on or off reports the resulting defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewall(backend: FirewallBackend, args: FirewallArgs, json: boolean): void;
/// ```
pub fn firewall(
    backend: &dyn FirewallBackend,
    args: &FirewallArgs,
    json: bool,
) -> Result<()> {
    // `let Some(state) = args.state else { return print_defaults(backend, json); };` shows state when no new state was given.
    let Some(state) = args.state else {
        return print_defaults(backend, json);
    };
    // `matches!(state, SwitchArg::On)` turns the enum into a bool; `chosen(profiles_or(...))` resolves selected profiles.
    let on = matches!(state, SwitchArg::On);
    let profiles = chosen(profiles_or(&args.profile, Profiles::ALL));
    // `.iter().map(|p| return p.label()).collect()` borrows each profile and collects its label for messages.
    let names: Vec<String> = profiles.iter().map(|p| return p.label()).collect();
    if args.apply.dry_run {
        outln!(
            "would turn the firewall {} for {}",
            if on { "on" } else { "off" },
            names.join(", ")
        );
        return Ok(());
    }
    // `if !on && !args.apply.yes && !crate::confirm::ask(&format!(...))?` asks before turning the firewall off.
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
    // `for profile in profiles` consumes each profile and calls `backend.set_profile_enabled(profile, on)?`.
    for profile in profiles {
        backend.set_profile_enabled(profile, on)?;
    }
    return print_defaults(backend, json);
}

/// What:
/// `fn print_defaults` prints per network type whether the firewall is on and what happens without a rule.
/// Why:
/// firewall and default commands share the same state table and JSON report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printDefaults(backend: FirewallBackend, json: boolean): void;
/// ```
pub fn print_defaults(
    backend: &dyn FirewallBackend,
    json: bool,
) -> Result<()> {
    // `backend.policy()?` reads the current per-profile policies.
    let policies = backend.policy()?;
    if json {
        // `.iter().map(ProfileState::from).collect()` borrows each policy and converts it into the JSON record.
        let view: Vec<ProfileState> = policies.iter().map(ProfileState::from).collect();
        return output::json(&view);
    }
    // `output::table(&[...])` creates the shared table with four headings.
    let mut table = output::table(&[
        "NETWORKS",
        "FIREWALL",
        "INCOMING WITHOUT A RULE",
        "OUTGOING WITHOUT A RULE",
    ]);
    // `for p in policies` consumes each policy; the enabled branch picks a green `on` or red `OFF` cell and the next cells use `action_cell`.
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

/// What:
/// `fn default_action` shows or sets what happens to connections no rule covers.
/// Why:
/// blocking all outgoing traffic directly is refused because `wfwc lockdown` checks readiness first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultAction(backend: FirewallBackend, args: DefaultArgs, json: boolean): void;
/// ```
pub fn default_action(
    backend: &dyn FirewallBackend,
    args: &DefaultArgs,
    json: bool,
) -> Result<()> {
    // `let (Some(way), Some(verdict)) = (args.direction, args.action) else { return print_defaults(...); };` requires both options or shows the defaults.
    let (Some(way), Some(verdict)) = (args.direction, args.action) else {
        return print_defaults(backend, json);
    };
    // `(way.into(), verdict.into())` converts the CLI enums into the core model enums and annotates the tuple type.
    let (direction, action): (Direction, Action) = (way.into(), verdict.into());
    if direction == Direction::Out && action == Action::Block {
        return Err(WfwcError::Invalid(
            "blocking everything outgoing is done with `wfwc lockdown`, which checks first"
                .to_string(),
        ));
    }
    // `chosen(profiles_or(&args.profile, Profiles::ALL))` resolves the affected profiles.
    let profiles = chosen(profiles_or(&args.profile, Profiles::ALL));
    if args.apply.dry_run {
        outln!("nothing was changed (preview)");
        return Ok(());
    }
    // `if action == Allow && direction == In && !args.apply.yes && !ask(...)?` asks before opening every incoming connection.
    if action == Action::Allow
        && direction == Direction::In
        && !args.apply.yes
        && !crate::confirm::ask("Let every incoming connection through unless a rule blocks it?")?
    {
        outln!("nothing was changed");
        return Ok(());
    }
    // `PolicyBackup::capture(backend)?.save_once()?` saves the original defaults once before changing them.
    PolicyBackup::capture(backend)?.save_once()?;
    // `policy::set_default(backend, &profiles, direction, action)?` writes the new default for the chosen profiles.
    policy::set_default(backend, &profiles, direction, action)?;
    return print_defaults(backend, json);
}

/// What:
/// `fn lockdown` blocks outgoing connections that no rule allows after checking the computer will still work.
/// Why:
/// locking down without essentials would cut off networking,
/// so it allows them first and checks readiness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockdown(backend: FirewallBackend, args: ApplyArgs, json: boolean): void;
/// ```
pub fn lockdown(
    backend: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    // `let essentials = bootstrap_plan(backend)?;` computes the Windows services the network needs.
    let essentials = bootstrap_plan(backend)?;
    if !essentials.is_empty() {
        outln!("Windows needs these to keep the network working, so they are allowed first:");
        outln!("{}", essentials.describe());
    }
    if args.dry_run {
        outln!("then outgoing connections without a rule would be blocked; nothing was changed");
        return Ok(());
    }
    // `apply(backend, &essentials)?` applies the bootstrap allows and returns early on failure.
    apply(backend, &essentials)?;
    // What: `let mut problems: Vec<String> = readiness(backend)?.into_iter().collect();` collects readiness failures into an owned list; `if let Some` is not used because the iterator owns its strings.
    // Why: the person must see every reason lockdown is not ready before confirming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const problems = [...checkReadiness(backend)];
    // ```
    let mut problems: Vec<String> = readiness(backend)?.into_iter().collect();
    if !wfwc_core::config_store::load()?.watches.is_empty() && !crate::cmd_service::is_installed() {
        problems.push(
            "folder rules go stale without the background service; run `wfwc setup`".to_string(),
        );
    }
    // `for problem in &problems` borrows each readiness problem and prints it with the red `not ready:` lead.
    for problem in &problems {
        outln!("{} {problem}", paint(BAD, "not ready:"));
    }
    // --yes answers the confirmation; it does not wave problems through.
    if !problems.is_empty() && args.yes {
        return Err(WfwcError::Invalid(
            "fix the problems above, or run without --yes and confirm by hand".to_string(),
        ));
    }
    // `if !args.yes && !confirm_phrase()?` requires the typed phrase unless `--yes` was given.
    if !args.yes && !confirm_phrase()? {
        outln!("nothing was locked down");
        return Ok(());
    }
    // `PolicyBackup::capture(backend)?.save_once()?` records the defaults before replacing them.
    PolicyBackup::capture(backend)?.save_once()?;
    // `policy::set_default(backend, &PROFILES, Direction::Out, Action::Block)?` blocks unmatched outgoing traffic on all profiles.
    policy::set_default(backend, &PROFILES, Direction::Out, Action::Block)?;
    print_defaults(backend, json)?;
    output::hint("see what gets refused: wfwc blocked      go back: wfwc unlock");
    return Ok(());
}

/// What:
/// `fn confirm_phrase` asks for the typed phrase so habit cannot cut the computer off.
/// Why:
/// a typed confirmation makes an outage-level change deliberate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmPhrase(): boolean;
/// ```
fn confirm_phrase() -> Result<bool> {
    /// What:
    /// `use std::io::{ IsTerminal, Write }` imports the terminal test and write trait.
    /// Why:
    /// prompting needs a terminal check,
    /// a flush and a read line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { isatty } from 'node:tty';
    /// ```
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
    // `let mut out = anstream::stdout();` creates a colour-aware stdout handle; `write!(out, ...)?` writes the prompt and `out.flush()?` displays it before reading.
    let mut out = anstream::stdout();
    write!(
        out,
        "Type `{PHRASE}` to block all other outgoing connections: "
    )?;
    out.flush()?;
    // `String::new()` creates an empty owned line buffer; `read_line(&mut line)?` fills it.
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    // `.trim() == PHRASE` compares the trimmed answer with the required phrase and wraps the bool in `Ok`.
    return Ok(line.trim() == PHRASE);
}

/// What:
/// `fn unlock` puts back the defaults recorded before wfwc first changed them.
/// Why:
/// lockdown and other posture changes should be reversible to the original Windows setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unlock(backend: FirewallBackend, args: ApplyArgs, json: boolean): void;
/// ```
pub fn unlock(
    backend: &dyn FirewallBackend,
    args: &ApplyArgs,
    json: bool,
) -> Result<()> {
    // `let Some(saved) = PolicyBackup::load()? else { ... }` loads the saved backup or reports that none exists.
    let Some(saved) = PolicyBackup::load()? else {
        return Err(WfwcError::Invalid(
            "wfwc has not changed the defaults on this computer\nhint: `wfwc default out allow` sets it directly".to_string(),
        ));
    };
    if args.dry_run {
        // `for p in &saved.profiles` borrows each saved profile and prints the values it would restore.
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
    // `policy::restore(backend, &saved)?` restores the backed-up profile defaults and returns early on failure.
    policy::restore(backend, &saved)?;
    return print_defaults(backend, json);
}
