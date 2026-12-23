//! What:
//!     The command line as clap reads it and the nearest-command suggestion for a mistyped command.
//! Why:
//!     The commands are exactly the seven of design G,
//!     and a mistyped command gets the nearest real one in the screens' own words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ParsedLine =
//!   | { kind: 'command'; args: CliArgs }
//!   | { kind: 'text'; text: string; exit: number }
//!   | { kind: 'screen'; screen: Screen; exit: number };
//! export function parseCommandLine(args: string[], color: boolean): ParsedLine
//! ```

/// What:
///     `crate::uninstall_types::DecisionsChoice` is where removal leaves decisions.
/// Why:
///     `wfwc uninstall --decisions keep|delete` names the choice for scripts.
use crate::uninstall_types::DecisionsChoice;
/// What:
///     `clap::{ Args, Parser, Subcommand, CommandFactory, FromArgMatches, error::ErrorKind }`
///     read the command line and render help and ordinary errors.
/// Why:
///     clap builds the command tree,
///     the `--help` pages and the error text from the one description below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::{
    CommandFactory,
    FromArgMatches,
    Parser,
    Subcommand,
    error::ErrorKind,
};
/// What:
///     `wfwc_rule_core::screen::{ Screen, unknown_command_screen }` are the screen value
///     and the mistyped-command screen.
/// Why:
///     A mistyped command is answered in the same voice as every other command message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen, unknownCommandScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    Screen,
    unknown_command_screen,
};

/// What:
///     `EXAMPLES` is the example block under the main help page.
/// Why:
///     A person who has never seen a terminal sees working commands with plain words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXAMPLES = "Examples:\n  wfwc\n  wfwc allow 1\n  ...";
/// ```
const EXAMPLES: &str = "  wfwc                    see what Windows stopped
  wfwc allow <what>       let a program or folder use the internet
  wfwc block <what>       keep a program or folder off the internet
  wfwc open <port>        let friends at home reach a server on this PC
  wfwc rules [words]      see what you decided, or find a rule
  wfwc undo               take back your last change, for one minute
  wfwc doctor             check that everything works, and say what to do if not
  wfwc uninstall          remove wfwc and ask where your decisions go

<what> is a number from the last list, a file name, a full path, or a folder.
Enter alone changes nothing; a change needs y.
Add --yes to do a change without asking when output is not a terminal.

Examples:
  wfwc allow 1
  wfwc block cargo
  wfwc rules file sharing
  wfwc undo";

/// What:
///     `CliArgs` is the parsed command line:
///     the global `--yes` flag and the chosen command.
/// Why:
///     One struct holds every option the commands read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CliArgs = { yes: boolean; command?: Command };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "wfwc",
    long_about = None,
    about = "See what Windows stopped and decide what may use the internet.\n\n",
    after_help = EXAMPLES,
    disable_version_flag = true,
    disable_help_subcommand = true,
    help_template = "{about}{after-help}"
)]
pub struct CliArgs {
    /// What:
    ///     `yes` is the `--yes` flag that confirms a change without a terminal.
    /// Why:
    ///     A script without a terminal must say yes explicitly and never answer a question.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// yes: boolean;
    /// ```
    #[arg(
        long,
        global = true,
        help = "Do the change without asking. Needed when output is not a terminal.",
        long_help = "Do the change without asking. Needed when output is not a terminal."
    )]
    pub yes: bool,
    /// The command chosen,
    /// or nothing for the stopped list.
    #[command(subcommand)]
    pub command: Option<CommandArgs>,
}

/// What:
///     `CommandArgs` lists the seven commands of design G.
/// Why:
///     There are no other commands and no hidden ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandArgs =
///   | { kind: 'allow'; what: string } | { kind: 'block'; what: string }
///   | { kind: 'open'; port: string } | { kind: 'rules'; words: string[] }
///   | { kind: 'undo' } | { kind: 'doctor' };
/// ```
#[derive(Debug, Subcommand)]
pub enum CommandArgs {
    /// Let a program or folder use the internet.
    #[command(
        long_about = None,
    about = "Let a program or folder use the internet.",
        help_template = "{about}\n\nUsage: wfwc allow <what>\n\n<what> is a number from the last list, a file name, a full path, or a folder.\nThe full path is shown before the change, and a change needs y.\n\nExamples:\n  wfwc allow 1\n  wfwc allow cargo\n  wfwc allow \"C:\\Program Files\\Adobe\"\n\nAdd --yes to do the change without asking when output is not a terminal."
    )]
    Allow {
        /// A number from the last list,
        /// a file name,
        /// a full path,
        /// or a folder.
        what: String,
    },
    /// Keep a program or folder off the internet.
    #[command(
        long_about = None,
    about = "Keep a program or folder off the internet.",
        help_template = "{about}\n\nUsage: wfwc block <what>\n\n<what> is a number from the last list, a file name, a full path, or a folder.\nThe full path is shown before the change, and a change needs y.\n\nExamples:\n  wfwc block 2\n  wfwc block blender\n  wfwc block \"C:\\Games\\Some Game\"\n\nAdd --yes to do the change without asking when output is not a terminal."
    )]
    Block {
        /// A number from the last list,
        /// a file name,
        /// a full path,
        /// or a folder.
        what: String,
    },
    /// Let friends at home reach a server on this PC.
    #[command(
        long_about = None,
    about = "Let friends at home reach a server on this PC.",
        help_template = "{about}\n\nUsage: wfwc open <port>\n\nThe port number is from 1 to 65535.\nThe waiting program and any rule that blocks visitors are shown before the change, and a change needs y.\n\nExamples:\n  wfwc open 25565\n  wfwc open 80\n\nAdd --yes to do the change without asking when output is not a terminal."
    )]
    Open {
        /// The port number to open,
        /// from 1 to 65535.
        port: String,
    },
    /// See what you decided,
    /// or find a rule on this PC to change or delete.
    #[command(
        long_about = None,
    about = "See what you decided, or find a rule on this PC to change or delete.",
        help_template = "{about}\n\nUsage: wfwc rules [words]\n\nWith no words, lists what you decided and asks for a number.\nWith words, finds rules of Windows or another program whose name has every word.\n\nExamples:\n  wfwc rules\n  wfwc rules file sharing\n  wfwc rules Test block refused.exe"
    )]
    Rules {
        /// Words in the name of a rule of Windows or another program.
        #[arg(num_args = 0..)]
        words: Vec<String>,
    },
    /// Take back your last change.
    /// It works for one minute.
    #[command(
        long_about = None,
    about = "Take back your last change. It works for one minute.",
        help_template = "{about}\n\nUsage: wfwc undo\n\nThe last change is shown before it is taken back, and a change needs y.\n\nAdd --yes to do it without asking when output is not a terminal."
    )]
    Undo,
    /// Check that everything works,
    /// and say what to do if not.
    #[command(
        long_about = None,
    about = "Check that everything works, and say what to do if not.",
        help_template = "{about}\n\nUsage: wfwc doctor\n\nDoctor looks and changes nothing, needs no raised rights, and opens no permission window.\nIt prints every check, what trouble means, and the exact command that mends it."
    )]
    Doctor,
    /// Remove wfwc,
    /// its service and its programs.
    #[command(
        long_about = None,
    about = "Remove wfwc, its service, its programs and its settings.",
        help_template = "{about}\n\nUsage: wfwc uninstall [--decisions keep|delete]\n\nRemoving shows how many decisions you have and asks once whether they stay in Windows Firewall or go too.\nEnter alone leaves wfwc installed.\n\nWithout a terminal, nothing is removed unless --yes and --decisions keep or --decisions delete are both given.\n\nExamples:\n  wfwc uninstall\n  wfwc uninstall --yes --decisions keep\n  wfwc uninstall --yes --decisions delete"
    )]
    Uninstall {
        /// Where decisions go when wfwc is removed.
        #[arg(
            long,
            value_enum,
            help = "Keep or delete your decisions. Needed with --yes when output is not a terminal."
        )]
        decisions: Option<DecisionsChoice>,
    },
}

/// What:
///     `ParsedLine` is what reading the command line produced:
///     a parsed command,
///     text such as help,
///     or a screen for a mistyped command.
/// Why:
///     Callers either run a command or print one answer and stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedLine =
///   | { kind: 'command'; args: CliArgs }
///   | { kind: 'text'; text: string; exit: number }
///   | { kind: 'screen'; screen: Screen; exit: number };
/// ```
pub enum ParsedLine {
    /// A parsed command line ready to run.
    Command(
        /// The parsed flags and command.
        CliArgs,
    ),
    /// Help text to print exactly as clap rendered it.
    Text {
        /// The rendered help or error text.
        text: String,
        /// The exit code:
        /// 0 for help,
        /// 2 for an unreadable command line.
        exit: i32,
    },
    /// A screen to render and print.
    Screen {
        /// The screen to show.
        screen: Screen,
        /// The exit code:
        /// 2 for a mistyped command.
        exit: i32,
    },
}

/// What:
///     `COMMAND_NAMES` lists the seven real command words in help order.
/// Why:
///     Nearest-command spelling chooses among exactly these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_NAMES = ['allow', 'block', 'open', 'rules', 'undo', 'setup'];
/// ```
const COMMAND_NAMES: [&str; 7] = [
    "allow",
    "block",
    "open",
    "rules",
    "undo",
    "doctor",
    "uninstall",
];

/// What:
///     `edit_distance` counts the single-character changes between two words.
/// Why:
///     The nearest real command is the one with the smallest edit distance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function editDistance(a: string, b: string): number
/// ```
fn edit_distance(
    left: &str,
    right: &str,
) -> usize {
    let left_chars: Vec<char> = left.chars().collect();
    let right_chars: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = Vec::new();
    for index in 0..=right_chars.len() {
        previous.push(index);
    }
    for (left_index, left_char) in left_chars.iter().enumerate() {
        let mut current: Vec<usize> = Vec::from([left_index + 1]);
        for (right_index, right_char) in right_chars.iter().enumerate() {
            let substitution_cost: usize = if left_char == right_char { 0 } else { 1 };
            let deletion: usize = previous[right_index + 1] + 1;
            let insertion: usize = current[right_index] + 1;
            let substitution: usize = previous[right_index] + substitution_cost;
            let mut best: usize = deletion;
            if insertion < best {
                best = insertion;
            }
            if substitution < best {
                best = substitution;
            }
            current.push(best);
        }
        previous = current;
    }
    // `previous[right_chars.len()]` is the final cell of the distance table.
    return previous[right_chars.len()];
}

/// What:
///     `nearest_command` picks the real command closest to a mistyped one.
/// Why:
///     `alow` becomes `allow`,
///     and a word far from every command gets no guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nearestCommand(typed: string): string | undefined
/// ```
fn nearest_command(typed: &str) -> Option<&'static str> {
    let lowered: String = typed.to_lowercase();
    let mut best_name: Option<&'static str> = None;
    let mut best_distance: usize = usize::MAX;
    for name in COMMAND_NAMES {
        let distance: usize = edit_distance(lowered.as_str(), name);
        if distance < best_distance {
            best_distance = distance;
            // `Some(name)` wraps the closer command word.
            best_name = Some(name);
        }
    }
    return best_name;
}

/// What:
///     `first_command_word` finds the typed command word in raw arguments and what follows it.
/// Why:
///     The suggestion keeps the rest of what the person typed,
///     as `wfwc allow 2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstCommandWord(args: string[]): { typed: string; trailing: string[] } | undefined
/// ```
fn first_command_word(args: &[String]) -> Option<(String, Vec<String>)> {
    let mut index: usize = 1;
    while index < args.len() {
        let word: &str = args[index].as_str();
        if word == "--yes" || word == "--help" || word == "-h" {
            index += 1;
            continue;
        }
        if word.starts_with('-') {
            index += 1;
            continue;
        }
        let mut trailing: Vec<String> = Vec::new();
        for later in &args[index + 1..] {
            trailing.push(later.clone());
        }
        // `Some((word, trailing))` returns the typed word and everything after it.
        return Some((word.to_string(), trailing));
    }
    return None;
}

/// What:
///     `typed_suggestion` builds the full suggested command line for a mistyped command.
/// Why:
///     The screen says `wfwc allow 2` with the trailing word the person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typedSuggestion(args: string[]): { typed: string; suggestion: string } | undefined
/// ```
fn typed_suggestion(args: &[String]) -> Option<(String, String)> {
    let found: Option<(String, Vec<String>)> = first_command_word(args);
    let (typed, trailing) = found?;
    let nearest: &'static str = nearest_command(typed.as_str())?;
    let mut suggestion: String = format!("wfwc {nearest}");
    for part in trailing {
        suggestion.push(' ');
        suggestion.push_str(part.as_str());
    }
    // `Some((typed, suggestion))` returns both spellings the screen uses.
    return Some((typed, suggestion));
}

/// What:
///     `render_clap_text` renders clap's help or error with colour only when colour is on.
/// Why:
///     Output that does not go to a terminal must have no colour escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderClapText(error: Error, color: boolean): string { return color ? error.render().ansi() : error.render().toString(); }
/// ```
fn render_clap_text(
    error: &clap::Error,
    color: bool,
) -> String {
    if color {
        return error.render().ansi().to_string();
    }
    return error.render().to_string();
}

/// What:
///     `parse_command_line` reads raw arguments with clap and turns errors into help or a screen.
/// Why:
///     Help prints as clap wrote it,
///     and a mistyped command gets the nearest real command in the screens' voice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCommandLine(args: string[], color: boolean): ParsedLine
/// ```
pub fn parse_command_line(
    args: &[String],
    color: bool,
) -> ParsedLine {
    if args.iter().any(|word| return word == "doctor")
        && (args.len() > 2 || args.iter().any(|word| return word == "--yes"))
    {
        return ParsedLine::Text {
            text: "wfwc doctor takes no options and no words.
"
            .to_string(),
            exit: 2,
        };
    }
    let mut command = CliArgs::command();
    if !color {
        command = command.color(clap::ColorChoice::Never);
    }
    let parsed = command.try_get_matches_from(args);
    // `match` separates a successful parse from clap's help or error.
    match parsed {
        Ok(matches) => {
            // `CliArgs::from_arg_matches` builds the typed struct from the matches.
            let built = CliArgs::from_arg_matches(&matches);
            // `match` handles the constructed arguments or a clap error.
            match built {
                Ok(value) => {
                    let doctor: bool = matches!(value.command, Some(CommandArgs::Doctor));
                    if doctor
                        && (value.yes
                            || args.len() > 1
                                && args.iter().skip(1).any(|word| return word != "doctor"))
                    {
                        return ParsedLine::Text {
                            text: "wfwc doctor takes no options and no words.\n".to_string(),
                            exit: 2,
                        };
                    }
                    // `ParsedLine::Command(value)` returns the ready command line.
                    return ParsedLine::Command(value);
                }
                Err(error) => {
                    return ParsedLine::Text {
                        text: render_clap_text(&error, color),
                        exit: 2,
                    };
                }
            }
        }
        Err(error) => {
            let kind: ErrorKind = error.kind();
            if kind == ErrorKind::DisplayHelp || kind == ErrorKind::DisplayVersion {
                let rendered: String = render_clap_text(&error, color);
                // `ParsedLine::Text { ... }` prints help and exits 0.
                return ParsedLine::Text {
                    text: rendered,
                    exit: 0,
                };
            }
            if kind == ErrorKind::InvalidSubcommand {
                if let Some(typed) = args.get(1)
                    && typed.eq_ignore_ascii_case("setup")
                {
                    let screen: Screen = wfwc_rule_core::screen::no_setup_command_screen();
                    return ParsedLine::Screen {
                        screen,
                        exit: 2,
                    };
                }
                let suggestion: Option<(String, String)> = typed_suggestion(args);
                if let Some((typed, full)) = suggestion {
                    let screen: Screen = unknown_command_screen(typed.as_str(), full.as_str());
                    // `ParsedLine::Screen { ... }` shows the nearest real command and exits 2.
                    return ParsedLine::Screen {
                        screen,
                        exit: 2,
                    };
                }
            }
            let rendered: String = render_clap_text(&error, color);
            return ParsedLine::Text {
                text: rendered,
                exit: 2,
            };
        }
    }
}

/// What:
///     `args_from_strings` makes clap's arguments from plain words with a program name first.
/// Why:
///     Tests call the parser with the words a person types after `wfwc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function argsFromStrings(words: string[]): string[] { return ['wfwc', ...words]; }
/// ```
pub fn args_from_strings(words: &[String]) -> Vec<String> {
    // `Vec::new()` starts the argument list empty before the program name.
    let mut args: Vec<String> = Vec::new();
    args.push("wfwc".to_string());
    for word in words {
        args.push(word.clone());
    }
    return args;
}

/// What:
///     `parse_words` parses a short list of words as if typed after `wfwc`.
/// Why:
///     Tests call one helper for commands and help text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWords(words: string[], color: boolean): ParsedLine
/// ```
pub fn parse_words(
    words: &[String],
    color: bool,
) -> ParsedLine {
    let args: Vec<String> = args_from_strings(words);
    return parse_command_line(args.as_slice(), color);
}
