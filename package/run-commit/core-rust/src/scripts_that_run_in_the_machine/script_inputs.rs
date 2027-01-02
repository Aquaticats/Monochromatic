//! What:
//!     The values a caller hands the setup,
//!     command and one-script builders.
//! Why:
//!     The builders read nothing from outside,
//!     so every path,
//!     line,
//!     word and commit arrives in these records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The options objects of run-commit-phase-scripts.ts and commit-checkout.ts.
//! ```

/// What:
///     Import the fresh temporary folder record used by setup.
/// Why:
///     Setup binds this run's folder over the temporary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FreshTemporaryFolder } from './run-commit-phase-scripts.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::FreshTemporaryFolder;

/// What:
///     One commit a machine can fetch from its anonymous remote.
/// Why:
///     Both phases check out this commit from this URL without credentials.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommitSource = { readonly commit: string; readonly remoteUrl: string };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitSource<'a> {
    /// What:
    ///     Full hash the machine checks before running anything.
    /// Why:
    ///     The checkout must prove it stands on this commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commit: string;
    /// ```
    pub commit: &'a str,
    /// What:
    ///     Remote URL without credentials,
    ///     query or fragment.
    /// Why:
    ///     The machine fetches the commit anonymously from this address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly remoteUrl: string;
    /// ```
    pub remote_url: &'a str,
}

/// What:
///     The inputs of one setup phase script.
/// Why:
///     The setup phase checks out the commit,
///     prepares the toolchain and records what it exported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitSetupScriptOf = {
///   readonly asNormalUser?: boolean;
///   readonly earlyWriteback?: boolean;
///   readonly fetchLowSpeedLimitBytesPerSecond?: number;
///   readonly freshTemporary?: FreshTemporaryFolder;
///   readonly preparation?: readonly string[];
///   readonly source: CommitSource;
///   readonly repositoryDir?: string;
///   readonly gitConfigPath?: string;
///   readonly home?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct SetupScriptOf<'a> {
    /// What:
    ///     Whether the command runs as the normal account.
    /// Why:
    ///     Normal user mode adds account creation and ownership lines and skips the root chown line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly asNormalUser?: boolean;
    /// ```
    pub as_normal_user: bool,
    /// What:
    ///     Whether setup lowers the kernel's background writeback threshold.
    /// Why:
    ///     A kept disk flushes only when the run saves a template.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly earlyWriteback?: boolean;
    /// ```
    pub early_writeback: bool,
    /// What:
    ///     Bytes per second below which the setup fetch ends,
    ///     or none for the rented value.
    /// Why:
    ///     A provider port chooses the bound for its kind of machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly fetchLowSpeedLimitBytesPerSecond?: number;
    /// ```
    pub fetch_low_speed_limit_bytes_per_second: Option<u32>,
    /// What:
    ///     Folder made anew and mounted for this run,
    ///     or none when the template boots afresh.
    /// Why:
    ///     A snapshot template would otherwise keep earlier files under the temporary folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly freshTemporary?: FreshTemporaryFolder;
    /// ```
    pub fresh_temporary: Option<FreshTemporaryFolder<'a>>,
    /// What:
    ///     Setup shell lines after the checkout.
    /// Why:
    ///     The toolchain preparation lines run after the checkout and before the command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly preparation?: readonly string[];
    /// ```
    pub preparation: &'a [String],
    /// What:
    ///     Commit hash and anonymous remote URL.
    /// Why:
    ///     The script fetches and checks out this commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly source: CommitSource;
    /// ```
    pub source: CommitSource<'a>,
    /// What:
    ///     Folder inside the machine holding the checkout.
    /// Why:
    ///     The lock and checkout lines name this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly repositoryDir?: string;
    /// ```
    pub repository_dir: &'a str,
    /// What:
    ///     Path of this run's global Git configuration file.
    /// Why:
    ///     The environment points Git at it and the exported values file sits beside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly gitConfigPath?: string;
    /// ```
    pub git_config_path: &'a str,
    /// What:
    ///     Home folder the script gives the command.
    /// Why:
    ///     HOME,
    ///     Cargo's folder and the toolchain search path sit under it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly home?: string;
    /// ```
    pub home: &'a str,
}

/// What:
///     The inputs of one command phase script.
/// Why:
///     The command phase reads what setup exported,
///     runs the command line and writes its status file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitCommandScriptOf = {
///   readonly asNormalUser?: boolean;
///   readonly flush?: boolean;
///   readonly words: readonly string[];
///   readonly repositoryDir?: string;
///   readonly gitConfigPath?: string;
///   readonly home?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct CommandScriptOf<'a> {
    /// What:
    ///     Whether the command runs through runuser as the normal account.
    /// Why:
    ///     Normal user mode wraps the command line in the runuser call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly asNormalUser?: boolean;
    /// ```
    pub as_normal_user: bool,
    /// What:
    ///     Whether the command phase calls sync after the command.
    /// Why:
    ///     A provider that keeps a disk template flushes before it is saved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly flush?: boolean;
    /// ```
    pub flush: bool,
    /// What:
    ///     Caller's command words.
    /// Why:
    ///     One word is the whole shell line and several are quoted words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly words: readonly string[];
    /// ```
    pub words: &'a [String],
    /// What:
    ///     Folder inside the machine holding the checkout.
    /// Why:
    ///     The command script enters this folder before the command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly repositoryDir?: string;
    /// ```
    pub repository_dir: &'a str,
    /// What:
    ///     Path of this run's global Git configuration file.
    /// Why:
    ///     The environment points Git at it and the status file sits beside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly gitConfigPath?: string;
    /// ```
    pub git_config_path: &'a str,
    /// What:
    ///     Home folder the script gives the command.
    /// Why:
    ///     HOME,
    ///     Cargo's folder and the toolchain search path sit under it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly home?: string;
    /// ```
    pub home: &'a str,
}

/// What:
///     The inputs of one checkout-and-command script for a provider that sends one script.
/// Why:
///     This form checks out the commit,
///     prepares the toolchain and runs the command in one shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitScriptOf = {
///   readonly asNormalUser?: boolean;
///   readonly fetchLowSpeedLimitBytesPerSecond?: number;
///   readonly preparation?: readonly string[];
///   readonly source: CommitSource;
///   readonly words: readonly string[];
///   readonly repositoryDir?: string;
///   readonly home?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct CheckoutScriptOf<'a> {
    /// What:
    ///     Whether the command runs through runuser as the normal account.
    /// Why:
    ///     Normal user mode adds the account,
    ///     ownership and runuser lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly asNormalUser?: boolean;
    /// ```
    pub as_normal_user: bool,
    /// What:
    ///     Bytes per second below which the fetch ends,
    ///     or none for the rented value.
    /// Why:
    ///     A provider port chooses the bound for its kind of machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly fetchLowSpeedLimitBytesPerSecond?: number;
    /// ```
    pub fetch_low_speed_limit_bytes_per_second: Option<u32>,
    /// What:
    ///     Setup shell lines after the checkout.
    /// Why:
    ///     The toolchain preparation lines run after the checkout and before the command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly preparation?: readonly string[];
    /// ```
    pub preparation: &'a [String],
    /// What:
    ///     Commit hash and anonymous remote URL.
    /// Why:
    ///     The script fetches and checks out this commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly source: CommitSource;
    /// ```
    pub source: CommitSource<'a>,
    /// What:
    ///     Caller's command words.
    /// Why:
    ///     One word is the whole shell line and several are quoted words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly words: readonly string[];
    /// ```
    pub words: &'a [String],
    /// What:
    ///     Folder inside the machine holding the checkout.
    /// Why:
    ///     The script checks out the commit here and runs the command here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly repositoryDir?: string;
    /// ```
    pub repository_dir: &'a str,
    /// What:
    ///     Home folder the script gives the command.
    /// Why:
    ///     HOME,
    ///     Cargo's folder and the status marker folder sit under it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly home?: string;
    /// ```
    pub home: &'a str,
}
