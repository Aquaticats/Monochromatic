//! What:
//!  The fixed guest paths,
//!  pool names,
//!  log names,
//!  expected arm markers and timeouts of the step 22 measurement driver.
//! Why:
//!  The driver and each measurement arm name the same guest locations and
//!  bounds,
//!  and the captured reference corpus pins every value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/e2e/step-22-arms/measurement-fixture.ts
//! export const crateDirectory = '/opt/step22-measurement';
//! ```

/// What:
///  Where the wrapper's tree is unpacked and built inside the guest,
///  which every account may traverse.
///  `&'static str` is baked into the binary (sibling `String` would allocate
///  on each read).
/// Why:
///  The crate build script,
///  the measurement arm and the holder scan all
///  enter this folder inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateDirectory = '/opt/step22-measurement';
/// ```
pub const CRATE_DIRECTORY: &str = "/opt/step22-measurement";

/// What:
///  The pool the measurement arms build their datasets in.
///  `&'static str` is baked into the binary (sibling `String` would own an
///  allocation).
/// Why:
///  The pool script creates it and the measurement script exports its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = 'zfsstep22';
/// ```
pub const POOL: &str = "zfsstep22";

/// What:
///  The guest folder the file-backed pool images live in.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The pool script creates the images under this folder inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureRoot = '/var/lib/step22-fixture';
/// ```
pub const FIXTURE_ROOT: &str = "/var/lib/step22-fixture";

/// What:
///  The pool the holder-scan arm beside the measurement arm builds its own
///  layout under.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The two arms never read each other's datasets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scanPool = 'git-policy-cli-store';
/// ```
pub const SCAN_POOL: &str = "git-policy-cli-store";

/// What:
///  The checkout the holder-scan arm walks.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The holder scan runs against its own checkout under this guest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scanCheckout = '/root/holder-scan-checkout';
/// ```
pub const SCAN_CHECKOUT: &str = "/root/holder-scan-checkout";

/// What:
///  The checkout the measurement arm's dataset is mounted at.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The measurement script exports this path as the root its test walks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkout = '/root/step22-checkout';
/// ```
pub const CHECKOUT: &str = "/root/step22-checkout";

/// What:
///  Where the guest's OpenZFS 2.4.4 userspace is installed.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The pool and holder-scan scripts prepend the sbin folder to `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openZfsSbin = '/opt/openzfs-2.4.4/sbin';
/// ```
pub const OPEN_ZFS_SBIN: &str = "/opt/openzfs-2.4.4/sbin";

/// What:
///  The `PATH` the guest's OpenZFS 2.4.4 userspace needs.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The pool and holder-scan arm scripts export this search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openZfsPath = `${openZfsSbin}:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
pub const OPEN_ZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// What:
///  The `PATH` the measurement arm needs:
///  OpenZFS userspace,
///  then the Rust toolchain,
///  then the system's own programs.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The measurement arm runs `cargo nextest` beside the ZFS tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openZfsPathWithCargo = `${openZfsSbin}:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
pub const OPEN_ZFS_PATH_WITH_CARGO: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// What:
///  The environment variable that tells the measurement test it runs in the
///  throwaway guest.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The arm reads this variable and refuses to open a device when it is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guestVariable = 'CLI_GIT_ZFS_STEP22_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_STEP22_GUEST";

/// What:
///  The measurement arm's log inside the guest's shared folder.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The arm script copies its log to this name and the driver pulls it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armLog = 'step-22-measurements-arm.log';
/// ```
pub const ARM_LOG: &str = "step-22-measurements-arm.log";

/// What:
///  The holder-scan arm's log inside the guest's shared folder.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The holder-scan script copies its log to this name and the driver pulls it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holderScanLog = 'holder-scan-arm.log';
/// ```
pub const HOLDER_SCAN_LOG: &str = "holder-scan-arm.log";

/// What:
///  The timing line the holder-scan arm prints.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  A run that only returned without timing the scan lacks this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holderScanMeasurement = 'MEASUREMENT holder-scan-ms=';
/// ```
pub const HOLDER_SCAN_MEASUREMENT: &str = "MEASUREMENT holder-scan-ms=";

/// What:
///  The log the guest crate build writes inside the guest's shared folder.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The detached build step's log and status line live under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildLog = 'guest-crate-build.log';
/// ```
pub const BUILD_LOG: &str = "guest-crate-build.log";

/// What:
///  The log the guest pool script writes inside the guest's shared folder.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The detached pool step's log and status line live under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const poolLog = 'guest-pool.log';
/// ```
pub const POOL_LOG: &str = "guest-pool.log";

/// What:
///  The log the measurement arm step writes inside the guest's shared folder.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The detached measurement step's log and status line live under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armStepLog = 'guest-arm.log';
/// ```
pub const ARM_STEP_LOG: &str = "guest-arm.log";

/// What:
///  The log the holder-scan step writes inside the guest's shared folder.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The detached holder-scan step's log and status line live under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holderScanStepLog = 'guest-holder-scan.log';
/// ```
pub const HOLDER_SCAN_STEP_LOG: &str = "guest-holder-scan.log";

/// What:
///  The pool-variable name the holder-scan arm reads its pool from.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The holder-scan script exports the pool name under this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scanPoolVariable = 'CLI_GIT_ZFS_SCAN_POOL';
/// ```
pub const SCAN_POOL_VARIABLE: &str = "CLI_GIT_ZFS_SCAN_POOL";

/// What:
///  The guest name a run uses when the command line names none.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The captured default-name case pins this exact word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGuestName = 'zfs-step-22-measurements';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "zfs-step-22-measurements";

/// What:
///  The label the whole-run reporter prints beside keep and failure lines.
///  `&'static str` is baked into the binary (sibling `String` would allocate).
/// Why:
///  The captured `all` failure lines carry this exact prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runWholeGuestRun({ label: 'git-policy step 22 guest', ... });
/// ```
pub const DRIVER_LABEL: &str = "git-policy step 22 guest";

/// What:
///  The lines a passing arm log must contain,
///  one per measured claim.
///  `[&str; 23]` is a fixed array of static words (sibling `Vec<String>`
///  would allocate and could lose the captured order).
/// Why:
///  A green exit status alone does not prove the guest performed every arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectedMarkers = ['STEP22 pool=', ...];
/// ```
pub const EXPECTED_MARKERS: [&str; 23] = [
    "STEP22 pool=",
    "STEP22 add arm=git round=0",
    "STEP22 add arm=clone round=0",
    "STEP22 add-total control-ms=",
    "STEP22 sweep clones=1",
    "STEP22 sweep clones=64",
    "STEP22 parent-sweep spread run=0 clones=64",
    "STEP22 parent-sweep round=0 clones=512",
    "STEP22 parent-sweep times clones=512",
    "STEP22 parent-sweep done",
    "STEP22 unmount holder=none",
    "STEP22 forced-arm t-wait-ms=",
    "STEP22 forced-arm t-stop-ms=",
    "STEP22 retention after-removal=",
    "STEP22 pinned case=incompressible stage=after-expiry",
    "STEP22 pinned case=incompressible readings snapshot-used-at-snapshot=",
    "STEP22 pinned case=incompressible frees freed-by-removal-clone-used=",
    "freed-by-expiry-dataset=",
    "STEP22 pinned case=repeated-byte stage=after-expiry",
    "STEP22 pinned case=repeated-byte readings snapshot-used-at-snapshot=",
    "STEP22 pinned case=repeated-byte frees freed-by-removal-clone-used=",
    "STEP22 request-budget names=2048",
    "STEP22 done",
];

/// What:
///  How long the guest's build of the test target may take,
///  in milliseconds.
///  `i64` matches the shared timeout arithmetic (sibling `u32` would be too
///  narrow and `i32` too small for a long measurement bound).
/// Why:
///  The bound is two hours,
///  measured from a fifty-three minute build and a longer contended build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateBuildTimeoutMilliseconds = 7_200_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MILLISECONDS: i64 = 7_200_000;

/// What:
///  How long the guest's measurement or holder-scan arm may take,
///  in milliseconds.
///  `i64` matches the other durations (sibling `u32` and `i32` are narrower).
/// Why:
///  One run of every arm fits inside this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armTimeoutMilliseconds = 3_600_000;
/// ```
pub const ARM_TIMEOUT_MILLISECONDS: i64 = 3_600_000;

/// What:
///  How long the guest's pool script may take,
///  in milliseconds.
///  `i64` matches the other durations (sibling `u32` and `i32` are narrower).
/// Why:
///  One `zpool create` and one `truncate` per pool fit inside this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const poolTimeoutMilliseconds = 300_000;
/// ```
pub const POOL_TIMEOUT_MILLISECONDS: i64 = 300_000;

/// What:
///  How many milliseconds the host waits past a script's bound before giving
///  up on its answer.
///  `i64` matches the other durations (sibling `u32` and `i32` are narrower).
/// Why:
///  The guest timeout fires a minute before `mvm` stops the command,
///  and the pull costs the answer's own seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finishMarginMilliseconds = 120_000;
/// ```
pub const FINISH_MARGIN_MILLISECONDS: i64 = 120_000;

/// What:
///  How many extra milliseconds the host waits past the two long steps'
///  bounds.
///  `i64` matches the other durations (sibling `u32` and `i32` are narrower).
/// Why:
///  The crate build and the measurement arm both write a log the host then
///  pulls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longFinishMarginMilliseconds = 180_000;
/// ```
pub const LONG_FINISH_MARGIN_MILLISECONDS: i64 = 180_000;
