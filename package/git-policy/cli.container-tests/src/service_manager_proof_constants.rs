//! What:
//!  Paths,
//!  names,
//!  bounds and earlier-release constants shared by both
//!  service-manager proofs.
//! Why:
//!  The TypeScript modules export these constants,
//!  and generated scripts,
//!  commands and printed reports spell them exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import constants from service-manager-machine-the-machine-commands.ts and friends.
//! ```

/// The user every command inside a proof container runs as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerUser = '0';
/// ```
pub const CONTAINER_USER: &str = "0";

/// The account runtime directory inside a proof container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerRuntimeDirectory = `/run/user/${containerUser}`;
/// ```
pub const CONTAINER_RUNTIME_DIRECTORY: &str = "/run/user/0";

/// The log file the fixture's user manager writes reload records to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const managerLogPath = `${containerRuntimeDirectory}/user-manager.log`;
/// ```
pub const MANAGER_LOG_PATH: &str = "/run/user/0/user-manager.log";

/// The real Git executable inside the proof container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerGit = '/usr/bin/git';
/// ```
pub const CONTAINER_GIT: &str = "/usr/bin/git";

/// How many times the container manager is asked whether it came up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const readinessAttempts = 240;
/// ```
pub const READINESS_ATTEMPTS: u64 = 240;

/// How long one manager readiness wait lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const readinessPauseMilliseconds = 500;
/// ```
pub const READINESS_PAUSE_MILLISECONDS: u64 = 500;

/// The memory bound of the reload-proof machine container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const memoryLimit = '8g';
/// ```
pub const MEMORY_LIMIT: &str = "8g";

/// How many times one container script session is started before refusing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const execAttempts = 4;
/// ```
pub const EXEC_ATTEMPTS: u64 = 4;

/// How long each retry of a refused container session waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const execRetryPauseMilliseconds = 1_000;
/// ```
pub const EXEC_RETRY_PAUSE_MILLISECONDS: u64 = 1_000;

/// The milliseconds in one second used to derive a container name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const millisecondsPerSecond = 1_000;
/// ```
pub const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// The largest a single `podman` command may take before it is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandCeilingMilliseconds = 900_000;
/// ```
pub const COMMAND_CEILING_MILLISECONDS: u64 = 900_000;

/// The folder inside the container where the scratch repository lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const worktreeRoot = '/work';
/// ```
pub const WORKTREE_ROOT: &str = "/work";

/// The earlier release whose unit text the reload proof writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const earlierRelease = '0.6.1-alpha.14';
/// ```
pub const EARLIER_RELEASE: &str = "0.6.1-alpha.14";

/// The notes folder name the earlier and current releases use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const notesFolder = 'monochromatic-git-policy-cli-worktree-notes';
/// ```
pub const EARLIER_NOTES_FOLDER: &str = "monochromatic-git-policy-cli-worktree-notes";

/// The record file name the earlier release kept in its notes folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const earlierRecordFile = 'units-the-manager-was-told';
/// ```
pub const EARLIER_RECORD_FILE: &str = "units-the-manager-was-told";

/// The release directory the install proof removes before installing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const olderRelease = '/opt/release-old';
/// ```
pub const OLDER_RELEASE: &str = "/opt/release-old";

/// The notes folder path inside the install proof container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const notesFolder = `${containerRuntimeDirectory}/systemd/user/monochromatic-git-policy-cli-worktree-notes`;
/// ```
pub const INSTALL_NOTES_FOLDER: &str =
    "/run/user/0/systemd/user/monochromatic-git-policy-cli-worktree-notes";

/// How many transient units the install proof's manager loads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const machineUnits = 200;
/// ```
pub const INSTALL_MACHINE_UNITS: u64 = 200;

/// Where the release under test is put at its first path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releasePaths.first; // '/opt/release-a'
/// ```
pub const RELEASE_FIRST_PATH: &str = "/opt/release-a";

/// Where the same release under test is put at its second path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releasePaths.second; // '/opt/release-b'
/// ```
pub const RELEASE_SECOND_PATH: &str = "/opt/release-b";

/// Where the release from `main` is put to seed a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releasePaths.seed; // '/opt/release-seed'
/// ```
pub const RELEASE_SEED_PATH: &str = "/opt/release-seed";

/// The first worktree of the scratch repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreePaths.first; // '/work/one'
/// ```
pub const WORKTREE_FIRST_PATH: &str = "/work/one";

/// The second worktree,
/// which is a second commit service instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreePaths.second; // '/work/two'
/// ```
pub const WORKTREE_SECOND_PATH: &str = "/work/two";

/// The release path record exported by the machine module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReleasePaths = { readonly first: string; readonly second: string; readonly seed: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleasePaths {
    /// The release under test at its first path.
    pub first: &'static str,
    /// The release under test at its second path.
    pub second: &'static str,
    /// The release from `main` used to seed a machine.
    pub seed: &'static str,
}

/// The exported release path record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const releasePaths = { first: '/opt/release-a', second: '/opt/release-b', seed: '/opt/release-seed' };
/// ```
pub const RELEASE_PATHS: ReleasePaths = ReleasePaths {
    first: RELEASE_FIRST_PATH,
    second: RELEASE_SECOND_PATH,
    seed: RELEASE_SEED_PATH,
};

/// The worktree path record exported by the machine module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreePaths = { readonly first: string; readonly second: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorktreePaths {
    /// The first worktree of the scratch repository.
    pub first: &'static str,
    /// The second worktree,
    /// which is a second commit service instance.
    pub second: &'static str,
}

/// The exported worktree path record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const worktreePaths = { first: '/work/one', second: '/work/two' };
/// ```
pub const WORKTREE_PATHS: WorktreePaths = WorktreePaths {
    first: WORKTREE_FIRST_PATH,
    second: WORKTREE_SECOND_PATH,
};
