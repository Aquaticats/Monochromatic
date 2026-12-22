//! `wfwc` — manage Windows Firewall rules, and keep whole directories firewalled.
//!
//! Milestone 1 wires up the read-only commands: `rule list`, `policy show`, and
//! `doctor`. Nothing here can modify the firewall yet, which is the point — it
//! exercises the COM layer against a real machine's rule set with zero risk.

// `#[macro_use]` must come before any module that uses the macros, because
// macro_rules! macros are visible only *after* their definition in source order.
#[macro_use]
mod out;

mod cli;
mod cmd_doctor;
mod cmd_explain;
mod cmd_policy;
mod cmd_rule;
mod cmd_service;
mod cmd_watch;
mod confirm;
mod elevate;
mod ipc_client;
mod render;
mod setup;

use clap::Parser;
use wfwc_core::backend::FirewallBackend;
use wfwc_core::backend_com::ComFirewall;

use cli::{Cli, Command, PolicyCmd, RuleCmd, ServiceCmd, WatchCmd};

fn main() {
    let args = parse_or_help();

    // Decided before anything runs, so a command needing Administrator re-runs
    // under sudo having printed nothing. Doing this late meant the plan appeared
    // twice — the second time with different rule ids, since they are generated
    // per run — which read as though wfwc had done something else entirely.
    if let Some(operation) = args.command.elevation_required()
        && !wfwc_core::elevation::is_elevated()
    {
        match elevate::retry_with_sudo(operation) {
            elevate::Outcome::Ran(code) => std::process::exit(code),
            elevate::Outcome::Unavailable(why) => {
                eprintln!("error: {operation} requires Administrator");
                eprintln!("{why}");
                eprintln!("hint: re-run this command from an elevated terminal");
                std::process::exit(1);
            }
        }
    }

    // Errors are handled here, once, rather than by returning Result from main.
    // `main() -> Result<...>` prints the error with `{:?}` (the Debug form),
    // which for WfwcError would dump the enum variant instead of the carefully
    // worded Display message. Doing it by hand keeps the multi-line "hint:"
    // text intact.
    match run(&args) {
        Ok(()) => {}

        // Needing Administrator is not really an error, it is a missing
        // precondition wfwc can satisfy. Handling it *here* rather than at each
        // call site means every command that can raise it gets the retry, with
        // no per-command list to keep in sync.
        //
        // Re-running repeats whatever the first attempt printed before it
        // noticed — a plan, a set of warnings. That is deliberate: everything
        // before the elevation check is read-only, so the repeat is harmless and
        // the user sees the plan again immediately above the confirmation.
        Err(wfwc_core::WfwcError::NotElevated(operation)) => match elevate::retry_with_sudo(operation) {
            elevate::Outcome::Ran(code) => std::process::exit(code),
            elevate::Outcome::Unavailable(why) => {
                eprintln!("error: {operation} requires Administrator");
                eprintln!("{why}");
                eprintln!("hint: re-run this command from an elevated terminal");
                std::process::exit(1);
            }
        },

        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// Parse, and add a hint when someone passes a path where a subcommand belongs.
///
/// `wfwc watch "C:\Program Files\Firefox"` is the obvious guess, and clap answers
/// it with `unrecognized subcommand 'C:\Program Files\Firefox'` — accurate, and
/// no help at all. The verb is missing, not the path, and saying so costs three
/// lines.
fn parse_or_help() -> Cli {
    match Cli::try_parse() {
        Ok(args) => args,
        Err(error) => {
            let _ = error.print();

            if error.kind() == clap::error::ErrorKind::InvalidSubcommand {
                // The offending token, as clap saw it.
                let offender = error
                    .get(clap::error::ContextKind::InvalidSubcommand)
                    .map(|value| value.to_string())
                    .unwrap_or_default();

                if looks_like_a_path(&offender) {
                    eprintln!(
                        "\nThat looks like a directory rather than a subcommand.\n\
                         You probably want `add`:\n\n\
                         \x20 wfwc watch add \"{offender}\" --direction out --action block\n\n\
                         `wfwc watch --help` lists the rest."
                    );
                }
            }

            // clap uses 2 for usage errors and 0 for --help/--version.
            std::process::exit(if error.use_stderr() { 2 } else { 0 });
        }
    }
}

fn looks_like_a_path(value: &str) -> bool {
    value.contains(":\\") || value.contains(":/") || value.starts_with("\\\\") || value.contains('/')
}

fn run(args: &Cli) -> wfwc_core::Result<()> {
    // Service management talks to the SCM, not to the firewall, and is handled
    // before the backend is constructed. Binding to COM first would make
    // `wfwc service status` fail whenever the Windows Firewall service is
    // stopped — precisely when someone is most likely to be running it.
    // Deploying wfwc touches no firewall state, and must work on a machine where
    // the firewall service is unreachable — that is exactly when someone is
    // setting things up.
    if let Command::Setup(setup_args) = &args.command {
        return setup::run(setup_args.prefix.as_deref(), setup_args.no_path);
    }

    if let Command::Service(cmd) = &args.command {
        return match cmd {
            ServiceCmd::Install => cmd_service::install(),
            ServiceCmd::Uninstall => cmd_service::uninstall(),
            ServiceCmd::Start => cmd_service::start(),
            ServiceCmd::Stop => cmd_service::stop(),
            ServiceCmd::Status => cmd_service::status(args.json),
        };
    }

    // Bind to the firewall once, up front. Constructing this initialises COM on
    // this thread and holds the apartment until it drops at the end of `run`,
    // which is exactly the lifetime we want: ComFirewall is deliberately !Send,
    // so it can never escape to another thread and unbalance CoUninitialize.
    let firewall = ComFirewall::new()?;
    let firewall: &dyn FirewallBackend = &firewall;

    match &args.command {
        Command::Rule(RuleCmd::List(a)) => cmd_rule::list(firewall, a, args.json),
        Command::Rule(RuleCmd::Add(a)) => cmd_rule::add(firewall, a, args.json),
        Command::Rule(RuleCmd::Remove(a)) => cmd_rule::remove(firewall, a, args.json),
        Command::Rule(RuleCmd::Update(a)) => cmd_rule::update(firewall, a, args.json),
        Command::Rule(RuleCmd::Prune(a)) => cmd_rule::prune(firewall, a, args.json),
        Command::Watch(WatchCmd::Add(a)) => cmd_watch::add(firewall, a, args.json),
        Command::Watch(WatchCmd::List(a)) => cmd_watch::list(firewall, a, args.json),
        Command::Watch(WatchCmd::Remove(a)) => cmd_watch::remove(firewall, a, args.json),
        Command::Watch(WatchCmd::Sync(a)) => cmd_watch::sync(firewall, a, args.json),
        Command::Explain(a) => cmd_explain::run(firewall, a, args.json),
        Command::Policy(PolicyCmd::Show) => cmd_policy::show(firewall, args.json),
        Command::Policy(PolicyCmd::Bootstrap(a)) => cmd_policy::bootstrap(firewall, a, args.json),
        Command::Policy(PolicyCmd::SetDefault(a)) => cmd_policy::set_default(firewall, a, args.json),
        Command::Policy(PolicyCmd::Restore(a)) => cmd_policy::restore(firewall, a, args.json),
        Command::Doctor => cmd_doctor::run(firewall),
        // Handled above, before the firewall backend was constructed.
        Command::Service(_) | Command::Setup(_) => {
            unreachable!("dispatched before the firewall backend is built")
        }
    }
}
