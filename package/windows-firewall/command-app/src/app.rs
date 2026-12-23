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
///     `crate::cli::{ CliArgs, CommandArgs, ParsedLine, parse_command_line }` turn the typed words into one parsed line,
///     one command or one help screen.
/// Why:
///     The dispatcher reads the chosen command and the `--yes` flag from one parser,
///     so help,
///     errors and real commands come from the same description of the options.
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
///     `crate::cmd_allow_block::run_allow_or_block` runs `wfwc allow` or `wfwc block` for one word.
/// Why:
///     The dispatcher sends both commands to one function,
///     because they differ only in the action they store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAllowOrBlock } from './cmd_allow_block.ts';
/// ```
use crate::cmd_allow_block::run_allow_or_block;
/// What:
///     `crate::cmd_doctor::run_doctor` runs `wfwc doctor` and returns its exit code.
/// Why:
///     Doctor is dispatched both from here and before any setup offer,
///     because it reports what setup would change and changes nothing itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDoctor } from './cmd_doctor.ts';
/// ```
use crate::cmd_doctor::run_doctor;
/// What:
///     `crate::cmd_open::run_open` runs `wfwc open <port>` for one typed port.
/// Why:
///     Opening a port has its own waiting-program and blocking-rule lookup,
///     so the dispatcher only passes the port text and `--yes` on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOpen } from './cmd_open.ts';
/// ```
use crate::cmd_open::run_open;
/// What:
///     `crate::cmd_rules_list::run_rules_list` runs `wfwc rules` with no words.
/// Why:
///     A bare `wfwc rules` lists the saved rules list;
///     the dispatcher calls this only when the joined words are empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRulesList } from './cmd_rules_list.ts';
/// ```
use crate::cmd_rules_list::run_rules_list;
/// What:
///     `crate::cmd_rules_search::run_rules_search` runs `wfwc rules <words>` for the joined search words.
/// Why:
///     Search is a separate flow from the list,
///     so the dispatcher hands it every non-empty word set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRulesSearch } from './cmd_rules_search.ts';
/// ```
use crate::cmd_rules_search::run_rules_search;
/// What:
///     `crate::cmd_setup::{ SetupOffer, has_other_missing, offer_setup, service_setup_reason }` decide,
///     ask and report the first-run setup.
/// Why:
///     Every command offers setup first when the background service cannot work,
///     and a bare `wfwc` offers it again when other pieces are missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupOffer, hasOtherMissing, offerSetup, serviceSetupReason } from './cmd_setup.ts';
/// ```
use crate::cmd_setup::{
    SetupOffer,
    has_other_missing,
    offer_setup,
    service_setup_reason,
};
/// What:
///     `crate::cmd_stopped::run_stopped` runs bare `wfwc` and prints today's stopped list.
/// Why:
///     Bare `wfwc` is both the default command and the list shown before a missing-pieces setup offer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStopped } from './cmd_stopped.ts';
/// ```
use crate::cmd_stopped::run_stopped;
/// What:
///     `crate::cmd_undo::run_undo` runs `wfwc undo` and reverts the last saved change.
/// Why:
///     The dispatcher hands the undo command to its own flow,
///     which reads the last change before asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runUndo } from './cmd_undo.ts';
/// ```
use crate::cmd_undo::run_undo;
/// What:
///     `crate::cmd_uninstall::run_uninstall` runs `wfwc uninstall` and removes wfwc.
/// Why:
///     The dispatcher sends `wfwc uninstall` straight there before any setup offer,
///     so a broken install can still be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runUninstall } from './cmd_uninstall.ts';
/// ```
use crate::cmd_uninstall::run_uninstall;
/// What:
///     `crate::environment::{ Environment, FirewallReport }` are the machine boundary and the report of Windows Firewall state.
/// Why:
///     The dispatcher writes and asks only through the trait,
///     and reads the firewall report before showing the firewall-off notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, FirewallReport } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    FirewallReport,
};
/// What:
///     `crate::output::show_screen` renders a screen and writes it to the person's output.
/// Why:
///     Help screens and missing-piece notices go through one printing path,
///     so colour and width are honoured the same way everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showScreen } from './output.ts';
/// ```
use crate::output::show_screen;
/// What:
///     `wfwc_rule_core::Action` is the allow-or-block choice a rule stores.
/// Why:
///     The dispatcher passes `Allow` or `Block` to the one allow/block runner,
///     which stores it in the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Action;
/// What:
///     `wfwc_rule_core::screen::{ Screen, firewall_off_screen, firewall_policy_screen, refusals_not_recorded_screen, setup_nonterminal_screen, terminal_word_missing_screen, uninstall_pending_screen }`
///     are the screens printed before a command runs and the type that holds their lines and question.
/// Why:
///     Every notice comes from the one screen place,
///     so the wording stays shared between the command app and the service app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, firewallOffScreen, firewallPolicyScreen, refusalsNotRecordedScreen, setupNonterminalScreen, terminalWordMissingScreen, uninstallPendingScreen } from 'wfwc_rule_core';
/// ```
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
///     `show_missing_notices` prints one notice for each piece of setup that is missing or off.
/// Why:
///     A working service can still need recording,
///     the `wfwc` word or the firewall,
///     and every command says so before acting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showMissingNotices(env: Environment, state: SetupState, offering: boolean): void
/// ```
fn show_missing_notices(
    env: &mut dyn Environment,
    state: &crate::setup_plan::SetupState,
    offering: bool,
) {
    // What:     `env.firewall_report()` returns `Result<FirewallReport, String>`.
    //           `.unwrap_or_default()` takes the report on success and otherwise
    //           builds `FirewallReport::default()` with no networks off,
    //           dropping the error text.
    // Why:      A failed report only means no off-network can be named here;
    //           the missing notices are still worth showing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report: FirewallReport = env.firewallReport() ?? defaultFirewallReport();
    // ```
    let report: FirewallReport = env.firewall_report().unwrap_or_default();
    if !report.off_networks.is_empty() || state.firewall_off {
        // What:     `String` here is an owned heap string (the sibling of the borrowed `&str`).
        //           `.to_string()` copies the literal into one and `.join(", ")`
        //           joins the off-network names with commas.
        // Why:      `firewall_off_screen` needs one complete sentence piece of the
        //           shape `"name, name"` that outlives the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const networks: string = report.offNetworks.length === 0 ? 'a network this PC is on' : report.offNetworks.join(', ');
        // ```
        let networks: String = if report.all_networks_off {
            String::new()
        } else if report.off_networks.is_empty() {
            "a network this PC is on".to_string()
        } else {
            report.off_networks.join(", ")
        };
        // What:     `&screen` lends the screen to `show_screen` without giving it away,
        //           the same as a read-only object reference in TS.
        // Why:      `screen` is not used again, but the borrow keeps the call
        //           consistent with every other screen call in this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const screen: Screen = firewallOffScreen(networks, report.keptOffByPolicy || state.firewallKeptOffByPolicy, !offering);
        // showScreen(env, screen);
        // ```
        let active_off: bool =
            report.active_network_off || (report.off_networks.is_empty() && state.firewall_off);
        let screen: Screen = firewall_off_screen(
            networks.as_str(),
            active_off,
            report.kept_off_by_policy || state.firewall_kept_off_by_policy,
            !offering,
        );
        show_screen(env, &screen);
    } else if report.local_rules_overruled {
        // The firewall is on but a stricter local rule decides instead.
        let screen: Screen = firewall_policy_screen();
        show_screen(env, &screen);
    }
    if !state.recording {
        // Recording refused connections is off, so the stopped list would stay empty.
        let screen: Screen = refusals_not_recorded_screen(!offering);
        show_screen(env, &screen);
    }
    if !state.on_path {
        // The `wfwc` word is not on PATH, so a terminal cannot find the program.
        let screen: Screen = terminal_word_missing_screen(!offering);
        show_screen(env, &screen);
    }
}

/// What:
///     `dispatch_command` runs the one command the person chose and returns its exit code.
/// Why:
///     All seven commands meet in one `match`,
///     so a missing command still prints the stopped list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatchCommand(cli: CliArgs, env: Environment): number
/// ```
fn dispatch_command(
    cli: CliArgs,
    env: &mut dyn Environment,
) -> i32 {
    // What:     `cli.command` is `Option<CommandArgs>`; `match` reads the present variant
    //           or the `None` absence in one exhaustive choice.
    // Why:      Rust will not compile the match unless every command variant is handled,
    //           so a new command cannot be forgotten here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (cli.command?.kind) {
    //   case undefined: return runStopped(env);
    //   case 'allow': return runAllowOrBlock(env, Action.Allow, cli.command.what, cli.yes);
    //   ...
    // }
    // ```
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
            // `words` is a `Vec<String>` (the owned sibling of `&[String]`); `.join(" ")`
            // glues the typed words into one search phrase.
            let joined: String = words.join(" ");
            // Empty or whitespace-only words mean the list, not a search.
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
///     `run_command_line` parses the typed words,
///     prints any help or screen,
///     offers setup when needed and runs the chosen command.
/// Why:
///     This is the one entry point both the binary and the tests call,
///     so every command sees the same setup and uninstall checks first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommandLine(args: string[], color: boolean, env: Environment): number
/// ```
pub fn run_command_line(
    args: &[String],
    color: bool,
    env: &mut dyn Environment,
) -> i32 {
    let parsed: ParsedLine = parse_command_line(args, color);
    // What:     `ParsedLine` is an enum of text output, a screen and a real command;
    //           this `match` reads the variant and binds its fields.
    // Why:      Help and mistakes return before any setup check,
    //           while a real command goes through the checks below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseCommandLine(args, color);
    // if (parsed.kind === 'text') { env.writeText(parsed.text); return parsed.exit; }
    // if (parsed.kind === 'screen') { showScreen(env, parsed.screen); return parsed.exit; }
    // // otherwise it is a command
    // ```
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
            // What:     `matches!(x, pattern)` is a boolean test for an enum pattern;
            //           the shorthand for `match x { pattern => true, _ => false }`.
            // Why:      Doctor runs even when setup is broken,
            //           because it is the command that reports the breakage.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cli.command?.kind === 'doctor') return runDoctor(env);
            // ```
            if matches!(cli.command, Some(CommandArgs::Doctor)) {
                return run_doctor(env);
            }
            // What:     `if let Some(pattern) = value` matches one enum variant and runs
            //           the body only when it matches, binding `decisions`.
            // Why:      Uninstall also runs before setup is offered,
            //           so a broken install can still be removed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cli.command?.kind === 'uninstall') return runUninstall(env, cli.command.decisions, cli.yes);
            // ```
            if let Some(CommandArgs::Uninstall {
                decisions,
            }) = cli.command
            {
                return run_uninstall(env, decisions, cli.yes);
            }
            if env.uninstall_in_progress() {
                // A half-finished removal blocks every other command until it finishes.
                let screen: Screen = uninstall_pending_screen();
                show_screen(env, &screen);
                return 1;
            }
            // What:     `inspect_setup()` returns `Result<SetupState, String>`;
            //           `.ok()` turns it into `Option<SetupState>`, dropping the error text.
            // Why:      If setup state cannot be read, the command still runs;
            //           the doctor command is where that failure is reported.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state: SetupState | undefined = env.inspectSetup()?.value; // or undefined on failure
            // ```
            let state = env.inspect_setup().ok();
            if let Some(current) = state {
                if let Some(reason) = service_setup_reason(&current) {
                    // What:     `match` over `SetupOffer` runs on after a finished setup
                    //           and returns its code when the offer exited.
                    // Why:      A declined or failed setup must stop the command
                    //           before it touches the firewall.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const offer = offerSetup(env, current, reason, cli.yes);
                    // if (offer.kind === 'exit') return offer.code;
                    // ```
                    match offer_setup(env, &current, reason, cli.yes) {
                        SetupOffer::Continue | SetupOffer::ContinueAfterPutBack => {}
                        SetupOffer::Exit {
                            code,
                        } => return code,
                    }
                } else {
                    let missing: bool = has_other_missing(&current);
                    if missing {
                        show_missing_notices(env, &current, cli.command.is_none());
                        if !env.is_terminal() {
                            // A script cannot answer a setup question. It gets one note
                            // saying setup is available and the command still runs.
                            let note: Screen = setup_nonterminal_screen(false);
                            show_screen(env, &note);
                        }
                    }
                    if cli.command.is_none() && missing {
                        // Bare `wfwc` prints the stopped list first and then offers setup.
                        let _list_code: i32 = run_stopped(env);
                        let reason: &str = "Some things wfwc needs are missing.";
                        // What:     This `return match ...` returns the value of the match arm:
                        //           `0` after a finished setup, the exit code after an exit.
                        // Why:      Bare `wfwc` has no command left to run after the offer.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const offer = offerSetup(env, current, reason, cli.yes);
                        // return offer.kind === 'exit' ? offer.code : 0;
                        // ```
                        return match offer_setup(env, &current, reason, cli.yes) {
                            SetupOffer::Continue | SetupOffer::ContinueAfterPutBack => 0,
                            SetupOffer::Exit {
                                code,
                            } => code,
                        };
                    }
                }
            }
            let code: i32 = dispatch_command(cli, env);
            // Any raised part that setup left waiting is closed now, whatever the command did.
            env.finish_setup();
            return code;
        }
    }
}
