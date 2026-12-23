//! What:
//!     The value for allowing a whole folder,
//!     including the programs other rules keep blocked.
//! Why:
//!     Keeping this value beside the main values file lets that file stay under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { FolderAllowRequest } from './folder_allow_values.ts';
//! ```

/// What:
///     `crate::screen::open_port_values::BlockingRule` names one blocking rule and whether Windows shipped it.
/// Why:
///     The folder question names the rules keeping its programs blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule } from './open_port_values.ts';
/// ```
use crate::screen::open_port_values::BlockingRule;
/// What:
///     `crate::windows_path::WindowsPath` is Windows path text compared without letter case.
/// Why:
///     The folder and example program paths are Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `FolderAllowRequest` is the value for allowing a whole folder.
/// Why:
///     Allowing a folder shows its path and how many programs were found
///     before the folder rule is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderAllowRequest = {
///   path: WindowsPath; program_count: number; programs_with_own_decision: number;
///   programs_blocked_by_other_rules: number; blocking_rules: BlockingRule[];
///   more_blocking_rules: number; all_blocking_rules_came_with_windows: boolean;
///   blocked_program_path?: WindowsPath;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderAllowRequest {
    /// The full folder path the change covers.
    pub path: WindowsPath,
    /// How many programs the folder walk found.
    pub program_count: usize,
    /// How many of those programs already have a decision of their own.
    pub programs_with_own_decision: usize,
    /// What:
    ///     How many distinct programs in this folder a whole-program blocking rule of Windows or
    ///     another program keeps off the internet.
    /// Why:
    ///     Allowing the folder deletes none of those rules,
    ///     so the person hears how many programs stay blocked without looking at each.
    pub programs_blocked_by_other_rules: usize,
    /// What:
    ///     Up to three blocking rules that keep programs in this folder off the internet.
    /// Why:
    ///     The folder question names the rules the person must change or allow one program for,
    ///     and says whether each came with Windows.
    pub blocking_rules: Vec<BlockingRule>,
    /// What:
    ///     How many more blocking rules keep programs in this folder blocked beyond the named three.
    /// Why:
    ///     The screen says how many more exist instead of stopping silently at three names.
    pub more_blocking_rules: usize,
    /// What:
    ///     Whether every whole-program blocking rule that matched a program in this folder came with Windows.
    /// Why:
    ///     The folder sentence says a rule of Windows only when Windows made every one of them.
    pub all_blocking_rules_came_with_windows: bool,
    /// What:
    ///     One program path that a blocking rule keeps off the internet,
    ///     shown in the follow-up `wfwc allow` command.
    /// Why:
    ///     Somebody who allows a folder has not looked at each program,
    ///     so the screen names how to allow just one of them.
    pub blocked_program_path: Option<WindowsPath>,
}
