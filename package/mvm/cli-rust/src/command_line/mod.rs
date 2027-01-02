//! What:
//!     Declares the root mvm command with its brief,
//!     footer and every subcommand.
//! Why:
//!     It is the library's one public module for the command declaration.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `command_options.rs`:
//!   The shared option builders and the options several commands take,
//!   each declared once.
//! - `commands_listing_and_destroying.rs`:
//!   The list,
//!   ls,
//!   spot-providers,
//!   leftovers,
//!   update,
//!   scan-a-branch,
//! - `commands_making_and_running.rs`:
//!   The create,
//!   sizes,
//!   shell,
//!   exec,
//!   run,
//!   run-commit commands.
//!   Each command's options,
//! - `commands_transfer_and_maintenance.rs`:
//!   The push,
//!   pull,
//!   screenshot,
//!   remove-template,
//!   remove-network,
//!   remove-image,
//! - `commands_shutdown.rs`:
//!   The shutdown command.
//! - `the_command.rs`:
//!   The root mvm command with its brief,
//!   footer and every subcommand.
//!   main.rs asks this declaration f...
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // command_line/index.ts: one export per file in this folder.
//! ```

/// Import the shared option builders.
pub(crate) mod command_options;
/// Import the listing and destroy command declarations.
pub(crate) mod commands_listing_and_destroying;
/// Import the make and run command declarations.
pub(crate) mod commands_making_and_running;
/// Import the transfer and maintenance command declarations.
pub(crate) mod commands_transfer_and_maintenance;
/// Import the shutdown command declaration.
pub(crate) mod commands_shutdown;
/// Import the root command declaration.
pub(crate) mod the_command;
/// Re-export the root command builder under the folder's name.
pub use the_command::command;
