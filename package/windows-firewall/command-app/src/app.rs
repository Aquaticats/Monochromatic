//! What:
//!     Running the parsed command line against an environment.
//! Why:
//!     One dispatcher covers the seven commands and every answer clap produces.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runCli(cli: CliArgs, env: Environment): number
//! ```

/// What:
///     `crate::cli::{ CliArgs, CommandArgs, ParsedLine, parse_command_line }` are the parsed command line.
/// Why:
///     The dispatcher reads one parsed value and runs its command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliArgs, CommandArgs, ParsedLine, parseCommandLine } from './cli.ts';
/// ```
use crate::cli::{
    CliArgs,
    CommandArgs,
    ParsedLine,
    parse_command_line,
};
/// What:
///     `crate::cmd_allow_block::run_allow_or_block` runs allow and block.
/// Why:
///     Both commands share one word lookup and one confirmation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAllowOrBlock } from './cmd_allow_block.ts';
/// ```
use crate::cmd_allow_block::run_allow_or_block;
/// What:
///     `crate::cmd_open::run_open` runs `wfwc open`.
/// Why:
///     Opening a port reads its waiting program and blocking rule through this one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOpen } from './cmd_open.ts';
/// ```
use crate::cmd_open::run_open;
/// What:
///     `crate::cmd_rules_list::run_rules_list` lists the person's own answers.
/// Why:
///     `wfwc rules` with no words only reads the service's answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRulesList } from './cmd_rules_list.ts';
/// ```
use crate::cmd_rules_list::run_rules_list;
/// What:
///     `crate::cmd_rules_search::run_rules_search` finds rules of Windows and other programs.
/// Why:
///     Words after `wfwc rules` search every rule on the PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRulesSearch } from './cmd_rules_search.ts';
/// ```
use crate::cmd_rules_search::run_rules_search;
/// What:
///     `crate::cmd_setup::run_setup` runs `wfwc setup`.
/// Why:
///     Setup plans repairs and reports what holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runSetup } from './cmd_setup.ts';
/// ```
use crate::cmd_setup::run_setup;
/// What:
///     `crate::cmd_stopped::run_stopped` runs plain `wfwc`.
/// Why:
///     Plain `wfwc` shows today's stopped list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStopped } from './cmd_stopped.ts';
/// ```
use crate::cmd_stopped::run_stopped;
/// What:
///     `crate::cmd_undo::run_undo` runs `wfwc undo`.
/// Why:
///     Undo reads the saved last change and takes it back within a minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runUndo } from './cmd_undo.ts';
/// ```
use crate::cmd_undo::run_undo;
/// What:
///     `crate::environment::Environment` is the machine and terminal every command works through.
/// Why:
///     The dispatcher takes one trait so Linux tests run every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    FirewallReport,
};
/// What:
///     `crate::output::show_screen` writes one screen through the environment.
/// Why:
///     A mistyped command's screen is rendered through the same output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showScreen } from './output.ts';
/// ```
use crate::output::show_screen;
/// What:
///     `wfwc_rule_core::Action` says whether a program command allows or blocks.
/// Why:
///     Allow and block share one command path that differs only by this action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Action;

/// What:
///     `dispatch_command` runs one parsed command against the environment.
/// Why:
///     Every command has one arm and no command is silently ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatchCommand(cli: CliArgs, env: Environment): number
/// ```
fn show_firewall_notice(env: &mut dyn Environment) {
    let report: FirewallReport = match env.firewall_report() {
        Ok(value) => value,
        Err(_) => return,
    };
    if !report.off_networks.is_empty() {
        let networks: String = report.off_networks.join(", ");
        let screen = wfwc_rule_core::screen::firewall_off_screen(
            networks.as_str(),
            report.kept_off_by_policy,
        );
        show_screen(env, &screen);
        return;
    }
    if report.local_rules_overruled {
        let screen = wfwc_rule_core::screen::firewall_policy_screen();
        show_screen(env, &screen);
    }
}

pub fn dispatch_command(
    cli: CliArgs,
    env: &mut dyn Environment,
) -> i32 {
    show_firewall_notice(env);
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
        Some(CommandArgs::Setup) => return run_setup(env, cli.yes),
        Some(CommandArgs::Doctor) => return 0,
    }
}

/// What:
///     `run_command_line` reads raw command words and runs the command they name.
/// Why:
///     The program entry point and Linux tests both call this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommandLine(args: string[], color: boolean, env: Environment): number {
///   const parsed = parseCommandLine(args, color);
///   if (parsed.Text) { env.writeText(parsed.text); return parsed.exit; }
///   if (parsed.Screen) { showScreen(env, parsed.screen); return parsed.exit; }
///   return dispatchCommand(parsed.args, env);
/// }
/// ```
pub fn run_command_line(
    args: &[String],
    color: bool,
    env: &mut dyn Environment,
) -> i32 {
    let parsed: ParsedLine = parse_command_line(args, color);
    // `match` prints help or a mistyped-command screen or runs a parsed command.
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
        ParsedLine::Command(cli) => return dispatch_command(cli, env),
    }
}
