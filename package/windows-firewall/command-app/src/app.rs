//! What:
//!     Running the parsed command line against an environment.
//! Why:
//!     One dispatcher covers the seven commands and every answer clap produces,
//!     and offers setup first when the background service cannot work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runCli(cli: CliArgs, env: Environment): number
//! ```

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cli::{
    CliArgs,
    CommandArgs,
    ParsedLine,
    parse_command_line,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_allow_block::run_allow_or_block;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_doctor::run_doctor;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_open::run_open;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_rules_list::run_rules_list;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_rules_search::run_rules_search;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_setup::{
    SetupOffer,
    has_other_missing,
    offer_setup,
    service_setup_reason,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_stopped::run_stopped;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_undo::run_undo;
/// What:
///     `crate::cmd_uninstall::run_uninstall` runs the removal command.
/// Why:
///     The dispatcher sends `wfwc uninstall` straight there before any setup offer.
use crate::cmd_uninstall::run_uninstall;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::environment::{
    Environment,
    FirewallReport,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::output::show_screen;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::Action;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::screen::{
    Screen,
    firewall_off_screen,
    firewall_policy_screen,
    refusals_not_recorded_screen,
    setup_nonterminal_screen,
    terminal_word_missing_screen,
    uninstall_pending_screen,
};

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
fn show_missing_notices(
    env: &mut dyn Environment,
    state: &crate::setup_plan::SetupState,
    offering: bool,
) {
    let report: FirewallReport = env.firewall_report().unwrap_or_default();
    if !report.off_networks.is_empty() || state.firewall_off {
        let networks: String = if report.off_networks.is_empty() {
            "a network this PC is on".to_string()
        } else {
            report.off_networks.join(", ")
        };
        let screen: Screen = firewall_off_screen(
            networks.as_str(),
            report.kept_off_by_policy || state.firewall_kept_off_by_policy,
            !offering,
        );
        show_screen(env, &screen);
    } else if report.local_rules_overruled {
        let screen: Screen = firewall_policy_screen();
        show_screen(env, &screen);
    }
    if !state.recording {
        let screen: Screen = refusals_not_recorded_screen(!offering);
        show_screen(env, &screen);
    }
    if !state.on_path {
        let screen: Screen = terminal_word_missing_screen(!offering);
        show_screen(env, &screen);
    }
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
fn dispatch_command(
    cli: CliArgs,
    env: &mut dyn Environment,
) -> i32 {
    // `match` runs the one chosen command or the stopped list when none was typed.
    match cli.command {
        None => return run_stopped(env),
        Some(CommandArgs::Allow {
            what,
        }) => return run_allow_or_block(env, Action::Allow, what.as_str(), cli.yes),
        Some(CommandArgs::Block {
            what,
        }) => return run_allow_or_block(env, Action::Block, what.as_str(), cli.yes),
        Some(CommandArgs::Open {
            port,
        }) => return run_open(env, port.as_str(), cli.yes),
        Some(CommandArgs::Rules {
            words,
        }) => {
            let joined: String = words.join(" ");
            if joined.trim().is_empty() {
                return run_rules_list(env, cli.yes);
            }
            return run_rules_search(env, joined.as_str(), cli.yes);
        }
        Some(CommandArgs::Undo) => return run_undo(env, cli.yes),
        Some(CommandArgs::Doctor) => return run_doctor(env),
        Some(CommandArgs::Uninstall {
            decisions,
        }) => return run_uninstall(env, decisions, cli.yes),
    }
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub fn run_command_line(
    args: &[String],
    color: bool,
    env: &mut dyn Environment,
) -> i32 {
    let parsed: ParsedLine = parse_command_line(args, color);
    match parsed {
        ParsedLine::Text {
            text,
            exit,
        } => {
            env.write_text(text.as_str());
            return exit;
        }
        ParsedLine::Screen {
            screen,
            exit,
        } => {
            show_screen(env, &screen);
            return exit;
        }
        ParsedLine::Command(cli) => {
            if matches!(cli.command, Some(CommandArgs::Doctor)) {
                return run_doctor(env);
            }
            if let Some(CommandArgs::Uninstall {
                decisions,
            }) = cli.command
            {
                return run_uninstall(env, decisions, cli.yes);
            }
            if env.uninstall_in_progress() {
                let screen: Screen = uninstall_pending_screen();
                show_screen(env, &screen);
                return 1;
            }
            let state = env.inspect_setup().ok();
            if let Some(current) = state {
                if let Some(reason) = service_setup_reason(&current) {
                    match offer_setup(env, &current, reason, cli.yes) {
                        SetupOffer::Continue => {}
                        SetupOffer::Exit {
                            code,
                        } => return code,
                    }
                } else {
                    let missing: bool = has_other_missing(&current);
                    if missing {
                        show_missing_notices(env, &current, cli.command.is_none());
                        if !env.is_terminal() {
                            let note: Screen = setup_nonterminal_screen(false);
                            show_screen(env, &note);
                        }
                    }
                    if cli.command.is_none() && missing {
                        let _list_code: i32 = run_stopped(env);
                        let reason: &str = "Some things wfwc needs are missing.";
                        return match offer_setup(env, &current, reason, cli.yes) {
                            SetupOffer::Continue => 0,
                            SetupOffer::Exit {
                                code,
                            } => code,
                        };
                    }
                }
            }
            let code: i32 = dispatch_command(cli, env);
            env.finish_setup();
            return code;
        }
    }
}
