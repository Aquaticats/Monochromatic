//! What:
//!  The fixed names,
//!  paths,
//!  bounds and marker lines of the managed-Git-lock guest driver.
//! Why:
//!  Every step and the command line share these values,
//!  and the captured reference corpus pins the scripts they build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const CRATE_DIR = '/opt/git-policy-cli-lock';
//! ```

/// What:
///  Where the crate is unpacked and built inside the guest,
///  which every account may traverse.
///  `&'static str` is baked into the executable (sibling `String` would allocate
///  one copy for a constant word).
/// Why:
///  The build script unpacks the archive there and the arm runs from its package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_DIR = '/opt/git-policy-cli-lock';
/// ```
pub const CRATE_DIR: &str = "/opt/git-policy-cli-lock";

/// What:
///  The checkout the arm's Git repository and its worktree live in,
///  under the guest's own root.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The arm script exports it as the checkout the wrapper walks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT = '/root/lock-checkout';
/// ```
pub const CHECKOUT: &str = "/root/lock-checkout";

/// What:
///  The pool the arm's clone parent and clone live in.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The pool script creates it and the arm script names it in its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL = 'git-policy-cli-store';
/// ```
pub const POOL: &str = "git-policy-cli-store";

/// What:
///  The file the pool's one vdev stands on,
///  inside the guest.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The pool script truncates and attaches this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL_IMAGE = '/var/lib/git-policy-cli-lock-fixture/lock.img';
/// ```
pub const POOL_IMAGE: &str = "/var/lib/git-policy-cli-lock-fixture/lock.img";

/// What:
///  The `PATH` the guest's OpenZFS userspace needs,
///  which the recipe installs under `/opt`.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The pool script exports it before calling `zpool`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PATH = '/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/sbin:/usr/sbin:/bin:/usr/bin';
/// ```
pub const OPENZFS_PATH: &str =
    "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/sbin:/usr/sbin:/bin:/usr/bin";

/// What:
///  The variable the arm reads,
///  so it never runs outside the guest.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The arm script exports the guest's hostname under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_LOCK_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_LOCK_GUEST";

/// What:
///  Milliseconds the guest's build of the test target may take.
///  `i64` matches the guest timeout arithmetic (sibling `u64` would need casts
///  before the shared bound functions take signed milliseconds).
/// Why:
///  The build step is bounded separately from the shorter arm step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 2_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 2_400_000;

/// What:
///  Milliseconds the pool and arm steps may take.
///  `i64` matches the shared timeout arithmetic (sibling `u32` would need casts).
/// Why:
///  Both guest scripts use the same bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 1_800_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 1_800_000;

/// What:
///  The guest name a run takes when the command line names none.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  Both the default name and the command's typed default come from this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'git-policy-lock';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "git-policy-lock";

/// What:
///  The log folder a run takes when the command line names none,
///  below the wrapper package's `target` folder.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The default log path keeps the driver's historical name under the package build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'lock-guest-logs';
/// ```
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "lock-guest-logs";

/// What:
///  The name of the file the arm's whole output is pulled back into.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The arm script writes and copies this file and the host pulls it under the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_LOG = 'lock-arm.log';
/// ```
pub const ARM_LOG: &str = "lock-arm.log";

/// What:
///  The word a test binary prints at the start of a line when it returned without running its arm.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The guest script greps for its line prefix and the host checks the pulled log for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKIP_WORD = 'SKIP';
/// ```
pub const SKIP_WORD: &str = "SKIP";

/// What:
///  How this driver names itself in the lines the whole-run reporter prints.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The kept-guest and no-guest-destroyed lines carry the driver's label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LABEL = 'git-policy lock guest';
/// ```
pub const LABEL: &str = "git-policy lock guest";

/// What:
///  The log line the guest script echoes when the arm returned without running.
///  `&'static str` is baked into the executable (sibling `String` would allocate).
/// Why:
///  The arm script prints it before exiting nonzero when it finds a `SKIP` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETURNED_WITHOUT_RUNNING_WORD = 'the lock arm returned without running';
/// ```
pub const RETURNED_WITHOUT_RUNNING_WORD: &str = "the lock arm returned without running";

/// What:
///  The lines a run must find in the guest's arm log,
///  one per arm it performed.
///  An array of borrowed static words (sibling `Vec<String>` would allocate on
///  every read).
/// Why:
///  The guest script greps each marker and the host refuses a pulled log lacking one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = ['LOCK mounted slot-identity-answers=no', ...] as const;
/// ```
pub const EXPECTED_MARKERS: [&str; 15] = [
    "LOCK mounted slot-identity-answers=no",
    "LOCK mounted classified managed=yes",
    "LOCK mounted clone-guid-answers=yes",
    "LOCK mounted cloned-again refused=yes",
    "LOCK mounted restored-clone managed=yes",
    "LOCK classified managed-nonce=1 pointer=absent",
    "LOCK prune-kept-the-locked-registration=true",
    "LOCK operator class=an-operators-lock",
    "LOCK operator git-removal-refused=yes single-force-refused=yes",
    "LOCK put-back wrote=yes line=yes",
    "LOCK installed-lock-kept-the-registration=true",
    "LOCK release refused-with-another-clones-proof=yes",
    "LOCK released=yes registration-still-stands=true",
    "LOCK unlock-control-lost-the-registration=true",
    "LOCK done",
];
