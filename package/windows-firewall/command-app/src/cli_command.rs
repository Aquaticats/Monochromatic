//! What:
//!     The seven command variants clap parses.
//! Why:
//!     Keeping the command enum in a sibling file leaves `cli.rs` under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export enum CommandArgs { Allow, Block, Open, Rules, Undo, Doctor, Uninstall }
//! ```

/// What:
///     `crate::uninstall_types::DecisionsChoice` is whether removal keeps or deletes the stored
///     decisions.
/// Why:
///     The uninstall command takes it as the value of its `--decisions keep|delete` option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionsChoice } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::DecisionsChoice;
/// What:
///     `clap::Subcommand` turns the enum into clap's list of subcommands.
/// Why:
///     Clap builds help and argument parsing from the one enum description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Subcommand;

/// What:
///     `CommandArgs` lists the seven commands wfwc offers.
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
