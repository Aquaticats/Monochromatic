//! What:
//!     The fixed guest paths,
//!     environment names,
//!     exit statuses and limits the scripts write.
//! Why:
//!     Today's program keeps them in several TypeScript files;
//!     one list keeps every script spelling them the same,
//!     and the provider side reads the fetch and metrics limits it must hand in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-phase-scripts.ts constants and the constants of the files beside it
//! ```

/// What:
///     Folder of the per-run Git configuration file and setup markers.
/// Why:
///     The status file and exported values sit beside the Git configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_PHASE_MARKER_DIRECTORY = '/root/.mvm';
/// ```
pub const RUN_COMMIT_PHASE_MARKER_DIRECTORY: &str = "/root/.mvm";

/// What:
///     Path of the empty global Git configuration one run's command writes.
/// Why:
///     Both phases point GIT_CONFIG_GLOBAL at this run-local file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_GIT_CONFIG_PATH = `${RUN_COMMIT_PHASE_MARKER_DIRECTORY}/gitconfig`;
/// ```
pub const RUN_COMMIT_GIT_CONFIG_PATH: &str = "/root/.mvm/gitconfig";

/// What:
///     Folder inside a machine the checkout lives in.
/// Why:
///     Every script checks out the pushed commit there and runs the command in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_REPOSITORY_DIR = '/root/mvm-run-commit/repository';
/// ```
pub const RUN_COMMIT_REPOSITORY_DIR: &str = "/root/mvm-run-commit/repository";

/// What:
///     Text in the setup phase script,
///     which a stand-in command uses to tell setup from the caller's command.
/// Why:
///     A provider's stand-in command reads the marker to tell the two phases apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_SETUP_MARKER = 'mvm-run-commit-setup-phase';
/// ```
pub const RUN_COMMIT_SETUP_MARKER: &str = "mvm-run-commit-setup-phase";

/// What:
///     Bytes at which the kernel starts writing dirty pages out in the background when setup lowers `vm.dirty_background_bytes`.
/// Why:
///     A kept template on a disk that flushes uses this measured value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_EARLY_WRITEBACK_BYTES = 16_777_216;
/// ```
pub const GUEST_EARLY_WRITEBACK_BYTES: u32 = 16_777_216;

/// What:
///     One empty folder a run gives its command as the temporary folder.
/// Why:
///     A provider whose template is a snapshot of a running machine bind-mounts a fresh folder on its temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FreshTemporaryFolder = { readonly directory: string; readonly mountPoint: string };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FreshTemporaryFolder<'a> {
    /// What:
    ///     Folder made anew each run and bind-mounted on the mount point.
    /// Why:
    ///     The command sees this run's empty folder at the mount point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly directory: string;
    /// ```
    pub directory: &'a str,
    /// What:
    ///     Path the folder is mounted on.
    /// Why:
    ///     An earlier run's files at this path must be hidden from this run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly mountPoint: string;
    /// ```
    pub mount_point: &'a str,
}

/// What:
///     Folder made anew each run and bind-mounted on `/tmp`.
/// Why:
///     A snapshot template keeps files from earlier runs under `/tmp` without this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_FRESH_TEMPORARY_FOLDER = { directory: '/root/mvm-run-commit/tmp', mountPoint: '/tmp' };
/// ```
pub const RUN_COMMIT_FRESH_TEMPORARY_FOLDER: FreshTemporaryFolder<'static> = FreshTemporaryFolder {
    directory: "/root/mvm-run-commit/tmp",
    mount_point: "/tmp",
};

/// What:
///     Name of the ordinary account a `--as-normal-user` command runs as.
/// Why:
///     Both ownership lines and the runuser line name this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_NORMAL_ACCOUNT = 'ubuntu';
/// ```
pub const RUN_COMMIT_NORMAL_ACCOUNT: &str = "ubuntu";

/// What:
///     Home folder of the ordinary account.
/// Why:
///     The account's home is given ownership and passed to runuser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_NORMAL_HOME = '/home/ubuntu';
/// ```
pub const RUN_COMMIT_NORMAL_HOME: &str = "/home/ubuntu";

/// What:
///     Root of the development tools installed in the guest.
/// Why:
///     The environment search path and the normal account's ownership line name it.
///     Its value is copied from `dev-tools-recipe-paths.ts` until that folder's piece lands.
///     `lines_that_install_the_dev_tools/` will hold this same value,
///     and that piece joins the two copies into one definition;
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_ROOT = '/opt/mvm-dev-tools';
/// ```
pub(crate) const DEV_TOOLS_ROOT: &str = "/opt/mvm-dev-tools";

/// What:
///     Rustup home of the development tools installed in the guest.
/// Why:
///     Both phases export RUSTUP_HOME with this value.
///     Its value is copied from `dev-tools-recipe-paths.ts` until that folder's piece lands.
///     `lines_that_install_the_dev_tools/` will hold this same value,
///     and that piece joins the two copies into one definition;
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_RUSTUP_HOME = `${DEV_TOOLS_ROOT}/rustup`;
/// ```
pub(crate) const DEV_TOOLS_RUSTUP_HOME: &str = "/opt/mvm-dev-tools/rustup";

/// What:
///     Exit status of a guest script that failed before the caller's command started.
/// Why:
///     The host keeps no template from a run whose command never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS = 125;
/// ```
pub(crate) const RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS: u8 = 125;

/// What:
///     Exit status a duplicate sending uses when another sending already holds the phase claim.
/// Why:
///     The host reads it as "the command never started" so a duplicate saves no template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS = RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS;
/// ```
pub const RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS: u8 = 125;

/// What:
///     Attempts one machine gives the checkout fetch before the run ends as not started.
/// Why:
///     A slow connection is retried a few times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = 3;
/// ```
pub const RUN_COMMIT_FETCH_ATTEMPTS: u32 = 3;

/// What:
///     Bytes per second below which Git's HTTP transfer on a rented data-centre machine counts as stalled.
/// Why:
///     Setup's default fetch bound ends a trickling download without ending a healthy one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rentedLowSpeedLimitBytesPerSecond = 1_000_000;
/// ```
pub const RUN_COMMIT_FETCH_RENTED_LOW_SPEED_LIMIT_BYTES_PER_SECOND: u32 = 1_000_000;

/// What:
///     Bytes per second below which Git's HTTP transfer on a machine behind the owner's own line counts as stalled.
/// Why:
///     A provider port hands this lower bound in for local machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const localLowSpeedLimitBytesPerSecond = 100_000;
/// ```
pub const RUN_COMMIT_FETCH_LOCAL_LOW_SPEED_LIMIT_BYTES_PER_SECOND: u32 = 100_000;

/// What:
///     Seconds the transfer must stay below the low-speed limit to be ended.
/// Why:
///     Git passes this value to libcurl as the low-speed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lowSpeedTimeSeconds = 60;
/// ```
pub const RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS: u32 = 60;

/// What:
///     Environment variable a test sets to shorten the low-speed time the guest script gives Git.
/// Why:
///     The shell line reads it with a default of the fixed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV = 'MVM_RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS';
/// ```
pub const RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV: &str = "MVM_RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS";

/// What:
///     File name of the per-run command status file inside the marker folder.
/// Why:
///     A short second connection reads the command's status from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_COMMAND_STATUS_FILE_NAME = 'command-status';
/// ```
pub(crate) const RUN_COMMIT_COMMAND_STATUS_FILE_NAME: &str = "command-status";

/// What:
///     Guest path of the command status file under root's home.
/// Why:
///     A provider's short question reads this path while the machine still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_COMMAND_STATUS_PATH = join('/root/.mvm', 'command-status');
/// ```
pub const RUN_COMMIT_COMMAND_STATUS_PATH: &str = "/root/.mvm/command-status";

/// What:
///     Guest path the `run-commit` wrapper writes its metrics to.
/// Why:
///     The host pulls this file after the command ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_METRICS_PATH = '/root/.mvm-run-metrics';
/// ```
pub const RUN_COMMIT_METRICS_PATH: &str = "/root/.mvm-run-metrics";

/// What:
///     Base guest path the wrapper derives its per-run command-start mark from.
/// Why:
///     A token keeps two scripts on one machine apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_MARK_PATH = '/root/.mvm-run-command-start';
/// ```
pub const RUN_COMMIT_MARK_PATH: &str = "/root/.mvm-run-command-start";

/// What:
///     Environment variable the inner script reads to know where to write the command-start mark.
/// Why:
///     The command phase writes the mark and then unsets the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_METRICS_MARK_ENV = 'MVM_RUN_METRICS_MARK';
/// ```
pub const RUN_METRICS_MARK_ENV: &str = "MVM_RUN_METRICS_MARK";

/// What:
///     Base guest path the wrapper derives its per-run checkout-complete mark from.
/// Why:
///     The setup phase writes the checkout mark the metrics file reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_CHECKOUT_MARK_PATH = '/root/.mvm-run-checkout';
/// ```
pub const RUN_COMMIT_CHECKOUT_MARK_PATH: &str = "/root/.mvm-run-checkout";

/// What:
///     Environment variable the inner script reads to know where to write the checkout-complete mark.
/// Why:
///     The setup phase writes the checkout mark and then unsets the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_METRICS_CHECKOUT_ENV = 'MVM_RUN_METRICS_CHECKOUT';
/// ```
pub const RUN_METRICS_CHECKOUT_ENV: &str = "MVM_RUN_METRICS_CHECKOUT";

/// What:
///     Seconds between two light peak samples in the guest.
/// Why:
///     The sampler sleeps this many seconds between readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_METRICS_SAMPLE_SECONDS = 5;
/// ```
pub const GUEST_METRICS_SAMPLE_SECONDS: u32 = 5;

/// What:
///     Environment variable carrying which sending writes the phase claim.
/// Why:
///     The host sets it so the exclusive claim records which connection won.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_CLAIM_TOKEN_ENV = 'MVM_RUN_COMMIT_CLAIM_TOKEN';
/// ```
pub const RUN_COMMIT_CLAIM_TOKEN_ENV: &str = "MVM_RUN_COMMIT_CLAIM_TOKEN";
