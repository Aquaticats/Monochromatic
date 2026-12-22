//! Names,
//! bounds and default folders of the ZFS step 21 guest driver.
//! Why:
//!  The TypeScript driver and its arm files name one pool,
//!  one checkout,
//!  one crate folder and one set of log names;
//!  keeping them in one typed module gives the scripts and the tests one source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as fixture from './step-21-arms/step-21-fixture.ts';
//! ```

/// Import `Path` for the repository package root above this crate.
/// What:
///  `Path` is a borrowed filesystem path view (sibling `String` would treat the path as text).
/// Why:
///  The package root is built from this crate's manifest folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import POSIX path joining so the default folder matches `node:path` `resolve`.
/// What:
///  `join_posix` is the shared Node-compatible path joiner (sibling `Path::join` keeps `..`).
/// Why:
///  The captured default log folder is the normalized repository path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target/step-21-guest-logs');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Where the wrapper tree is unpacked and built in the guest.
/// What:
///  `CRATE_DIRECTORY` is the guest folder every account may traverse (sibling `String` could vary per run).
/// Why:
///  The build and arm scripts change into its package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateDirectory = '/opt/step21-arms';
/// ```
pub const CRATE_DIRECTORY: &str = "/opt/step21-arms";

/// The pool the step 21 arms build datasets in.
/// What:
///  `POOL` is the fixed ZFS pool word (sibling `String` would allocate).
/// Why:
///  Both the pool script and the arm script name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = 'zfsstep21';
/// ```
pub const POOL: &str = "zfsstep21";

/// The guest folder holding the file-backed pool image.
/// What:
///  `FIXTURE_ROOT` is the pool image folder (sibling `String` would be dynamic).
/// Why:
///  The pool script creates it and truncates `pool.img` inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureRoot = '/var/lib/step21-fixture';
/// ```
pub const FIXTURE_ROOT: &str = "/var/lib/step21-fixture";

/// The checkout the design's dataset is mounted at.
/// What:
///  `CHECKOUT` is the guest mount point (sibling `String` would be dynamic).
/// Why:
///  The pool script makes it and the arm script names it in its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkout = '/root/step21-checkout';
/// ```
pub const CHECKOUT: &str = "/root/step21-checkout";

/// Where the guest's OpenZFS sbin folder lives.
/// What:
///  `OPEN_ZFS_SBIN` is the OpenZFS 2.4.4 sbin path (sibling `String` would allocate).
/// Why:
///  The scripts put it first on `PATH` and name it in the arm environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openZfsSbin = '/opt/openzfs-2.4.4/sbin';
/// ```
pub const OPEN_ZFS_SBIN: &str = "/opt/openzfs-2.4.4/sbin";

/// The guest `PATH` for the pool script.
/// What:
///  `OPEN_ZFS_PATH` is the fixed search path without the Rust and Node tools (sibling `String` would be built each call).
/// Why:
///  The pool script only needs OpenZFS and the system programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openZfsPath = `${openZfsSbin}:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
pub const OPEN_ZFS_PATH: &str = concat!(
    "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:",
    "/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
);

/// The guest `PATH` for the arm and build scripts.
/// What:
///  `OPEN_ZFS_PATH_WITH_TOOLS` adds the Rust toolchain and `/usr/local/bin` (sibling `String` would allocate).
/// Why:
///  The arms start Cargo,
/// Node and pnpm from the guest's prepared folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openZfsPathWithTools = `${openZfsSbin}:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
pub const OPEN_ZFS_PATH_WITH_TOOLS: &str = concat!(
    "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:",
    "/usr/local/bin:/usr/local/sbin:/usr/sbin:/usr/bin:/sbin:/bin"
);

/// The variable that tells the arms which guest they run in.
/// What:
///  `GUEST_VARIABLE` is the environment name (sibling `String` would allocate).
/// Why:
///  The arm script exports it before starting the test target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guestVariable = 'CLI_GIT_ZFS_STEP21_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_STEP21_GUEST";

/// The variable naming the pool to the arms.
/// What:
///  `POOL_VARIABLE` is the environment name (sibling `String` would allocate).
/// Why:
///  The arm script exports the fixed pool word under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const poolVariable = 'CLI_GIT_ZFS_STEP21_POOL';
/// ```
pub const POOL_VARIABLE: &str = "CLI_GIT_ZFS_STEP21_POOL";

/// The variable naming the OpenZFS sbin folder to the arms.
/// What:
///  `SBIN_VARIABLE` is the environment name (sibling `String` would allocate).
/// Why:
///  The arm script exports the sbin path under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sbinVariable = 'CLI_GIT_ZFS_STEP21_SBIN';
/// ```
pub const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_STEP21_SBIN";

/// The variable naming the checkout root to the arms.
/// What:
///  `ROOT_VARIABLE` is the environment name (sibling `String` would allocate).
/// Why:
///  The arm script exports the mounted checkout root under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootVariable = 'CLI_GIT_ZFS_STEP21_ROOT';
/// ```
pub const ROOT_VARIABLE: &str = "CLI_GIT_ZFS_STEP21_ROOT";

/// The stamp file naming the pushed archive's digest.
/// What:
///  `STAMP_NAME` is the file name in the host logs and guest shared folder (sibling `String` would allocate).
/// Why:
///  The build waits for this stamp and checks the digest against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stampName = 'step-21-archive.sha256';
/// ```
pub const STAMP_NAME: &str = "step-21-archive.sha256";

/// The arm log file name in the guest shared folder.
/// What:
///  `ARM_LOG` is the pulled log's name (sibling `String` would allocate).
/// Why:
///  The driver pulls it and requires every `STEP21` marker in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armLog = 'step-21-arms.log';
/// ```
pub const ARM_LOG: &str = "step-21-arms.log";

/// The build log file name in the guest shared folder.
/// What:
///  `BUILD_LOG` is the build step's detached log name (sibling `String` would allocate).
/// Why:
///  The build step starts and awaits the guest build under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildLog = 'step-21-build.log';
/// ```
pub const BUILD_LOG: &str = "step-21-build.log";

/// The tools log file name in the guest shared folder.
/// What:
///  `TOOLS_LOG` is the tool install's detached log name (sibling `String` would allocate).
/// Why:
///  The tools step starts and awaits the Node tool install under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolsLog = 'step-21-tools.log';
/// ```
pub const TOOLS_LOG: &str = "step-21-tools.log";

/// The pool step's log name.
/// What:
///  `POOL_LOG` is the detached pool script's log name (sibling `String` would allocate).
/// Why:
///  The pool script carries the guest name check and is awaited under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const poolLog = 'step-21-pool.log';
/// ```
pub const POOL_LOG: &str = "step-21-pool.log";

/// The arm step's detached script log name.
/// What:
///  `ARM_STEP_LOG` is the launcher step log (sibling `String` would allocate).
/// Why:
///  The arms step's own status and refusal are read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armStepLog = 'step-21-arms-step.log';
/// ```
pub const ARM_STEP_LOG: &str = "step-21-arms-step.log";

/// The label the whole-run reporter prints for an `all` run.
/// What:
///  `DRIVER_LABEL` is the fixed subject label (sibling `String` would allocate).
/// Why:
///  `runWholeGuestRun` names the run in its kept and destroy-failure lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy step 21 guest'
/// ```
pub const DRIVER_LABEL: &str = "git-policy step 21 guest";

/// The guest name used when the command line names none.
/// What:
///  `DEFAULT_GUEST_NAME` is the fixed default name (sibling `String` would allocate).
/// Why:
///  A run without `--name` drives the same throwaway guest every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGuestName = 'zfs-r13-step-21-arms';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "zfs-r13-step-21-arms";

/// The log folder relative to the CLI package when `--log-dir` is absent.
/// What:
///  `DEFAULT_LOG_FOLDER` is the fixed relative folder (sibling `String` would allocate).
/// Why:
///  The default path resolves beside the TypeScript driver's own package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultLogFolder = 'target/step-21-guest-logs';
/// ```
pub const DEFAULT_LOG_FOLDER: &str = "target/step-21-guest-logs";

/// The step words the driver knows,
/// in the message's order.
/// What:
///  `STEP_WORDS` is the fixed list of seven steps (sibling `Vec` would allocate).
/// Why:
///  Validation and the unknown-step refusal name the same seven words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = new Map([['create', create], ['prepare', prepare], ['tools', tools], ['build', build], ['run', run], ['destroy', destroy], ['all', all]]);
/// ```
pub const STEP_WORDS: [&str; 7] = [
    "create",
    "prepare",
    "tools",
    "build",
    "run",
    "destroy",
    "all",
];

/// The lines a passing arm log must hold.
/// What:
///  `EXPECTED_MARKERS` is the fixed marker list (sibling `Vec` would allocate).
/// Why:
///  Each marker names one arm the guest log must show it performed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectedMarkers = ['STEP21 fixture checkout=', 'STEP21 done', ...];
/// ```
pub const EXPECTED_MARKERS: [&str; 20] = [
    "STEP21 fixture checkout=",
    "STEP21 pnpm control round=0",
    "STEP21 pnpm arm round=0",
    "STEP21 pnpm ratio per-round=",
    "STEP21 cargo lock-probe metadata-locked-bytes=",
    "STEP21 cargo control round=0",
    "STEP21 cargo arm round=0",
    "STEP21 cargo ratio per-round=",
    "STEP21 launcher control round=0",
    "STEP21 launcher arm round=0",
    "STEP21 launcher ratio per-round=",
    "STEP21 watch before-mount=StillTheSameTree before-line=false after-mount=Blind",
    "STEP21 watch covered-watch-saw=false fresh-watch-saw=true",
    "STEP21 watch names=slot,editor,fsmonitor",
    "STEP21 service listening socket-bytes=",
    "STEP21 queued drained-ms=",
    "STEP21 queued round=0",
    "STEP21 inline round=0",
    "STEP21 queued-vs-inline ratio per-round=",
    "STEP21 done",
];

/// Milliseconds the guest test-target build may take.
/// What:
///  `CRATE_BUILD_TIMEOUT_MILLISECONDS` is three hours as milliseconds (sibling `u32` is too narrow).
/// Why:
///  The driver and detached script bounds use the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateBuildTimeoutMilliseconds = 10_800_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MILLISECONDS: i64 = 10_800_000;

/// Milliseconds the guest tool install may take.
/// What:
///  `TOOLS_TIMEOUT_MILLISECONDS` is fifteen minutes as milliseconds (sibling `u32` is too narrow for consistency).
/// Why:
///  The tools detached script is bounded by this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolsTimeoutMilliseconds = 900_000;
/// ```
pub const TOOLS_TIMEOUT_MILLISECONDS: i64 = 900_000;

/// Milliseconds the pool script may take.
/// What:
///  `POOL_TIMEOUT_MILLISECONDS` is five minutes as milliseconds (sibling `u32` would need casts).
/// Why:
///  The pool script is bounded by this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const poolTimeoutMilliseconds = 300_000;
/// ```
pub const POOL_TIMEOUT_MILLISECONDS: i64 = 300_000;

/// Milliseconds the arm script may take.
/// What:
///  `ARM_TIMEOUT_MILLISECONDS` is one hour as milliseconds (sibling `u32` would need casts).
/// Why:
///  The arm script is bounded by this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armTimeoutMilliseconds = 3_600_000;
/// ```
pub const ARM_TIMEOUT_MILLISECONDS: i64 = 3_600_000;

/// Milliseconds the host waits past a detached script's own bound.
/// What:
///  `FINISH_MARGIN_MILLISECONDS` is three minutes as milliseconds (sibling `u32` would need casts).
/// Why:
///  The guest timeout fires before the host gives up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finishMarginMilliseconds = 180_000;
/// ```
pub const FINISH_MARGIN_MILLISECONDS: i64 = 180_000;

/// Whether one word names a step this driver runs.
/// What:
///  `is_known_step` checks the fixed word list (sibling `match` duplicates the list).
/// Why:
///  Dispatch and unknown-step refusal use one membership rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// steps.has(word);
/// ```
pub fn is_known_step(step: &str) -> bool {
    // Check each fixed step word for the candidate.
    // Why: The words are fixed and list order matches the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return STEP_WORDS.includes(step);
    // ```
    for word in STEP_WORDS {
        if word == step {
            return true;
        }
    }
    return false;
}

/// The repository folder holding every package crate.
/// What:
///  `package_root` is the folder above `git-policy` (sibling `String` would lose path handling).
/// Why:
///  Snapshot copying resolves each crate below this folder,
/// as `native-wrapper-snapshot.ts` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
pub fn package_root() -> PathBuf {
    // Borrow this crate's manifest folder recorded by Cargo.
    // Why: The root must not depend on the process working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageFolder = import.meta.dirname;
    // ```
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Climb to the package folder above the crate.
    // Why: This crate sits at package/git-policy/cli.e2e, two levels below package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(manifestDir, '../..');
    // ```
    match manifest_dir.ancestors().nth(2) {
        // A found parent is the package folder.
        // Why: Every crate folder is resolved below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return packageRoot;
        // ```
        Some(found) => return found.to_path_buf(),
        // Absence keeps the manifest path as a safe joined base.
        // Why: A build outside the repository layout still yields an absolute path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return manifestDir;
        // ```
        None => return manifest_dir.to_path_buf(),
    }
}

/// The default host log folder when `--log-dir` is absent.
/// What:
///  `default_log_folder` joins the CLI package's target folder (sibling `PathBuf` returned as String so argv uses text).
/// Why:
///  The TypeScript default resolves beside the e2e folder into `cli/target/step-21-guest-logs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', defaultLogFolder);
/// ```
pub fn default_log_folder() -> String {
    // Borrow this crate's manifest folder recorded by Cargo.
    // Why: The default path must not depend on the process working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const e2eFolder = resolve(import.meta.dirname, 'e2e');
    // ```
    let manifest_dir: String = env!("CARGO_MANIFEST_DIR").to_owned();
    // Join the sibling CLI package's target folder with POSIX rules.
    // Why: `join_posix` removes the `..` component as `node:path.resolve` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(e2eFolder, '..', 'target/step-21-guest-logs');
    // ```
    let relative_part: String = format!("../cli/{DEFAULT_LOG_FOLDER}");
    return join_posix(&[manifest_dir, relative_part]);
}
