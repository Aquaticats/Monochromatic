//! What:
//!  The fixture root the gate's test container makes for itself and the arguments
//!  that mount it.
//! Why:
//!  The suite's fixtures need a tmpfs whose paths answer kernel overlay properties
//!  and whose size ceiling sits below the container's memory bound.
//!  The root stays below the image's `/work` tree so fixture crates still read
//!  `/work/.cargo/config.toml`.
//!  The measured bounds and the 768m ceiling are recorded in
//!  `package/git-policy/cli/bin/native-gate-fixture-root.ts` and
//!  `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-fixture-root.ts
//! ```

/// What:
///  `IMAGE_PACKAGE_ROOT` and `SUBJECT_CRATE` are the image tree root and wrapper
///  crate path shared with the Containerfile model.
/// Why:
///  The fixture root is derived below the image's `/work` package tree rather than
///  duplicating those path constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { imagePackageRoot } from './native-layered-build.ts';
/// import { subjectCrate } from './native-wrapper-snapshot.ts';
/// ```
use crate::container_image_containerfile::{
    IMAGE_PACKAGE_ROOT,
    SUBJECT_CRATE,
};

/// What:
///  Size of the tmpfs mounted at the fixture root.
/// Why:
///  The measured integration pass put this ceiling below the container's memory
///  bound so a fixture tree fails with ENOSPC before an out-of-memory kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateFixtureRootSize = '768m';
/// ```
pub const GATE_FIXTURE_ROOT_SIZE: &str = "768m";
/// What:
///  Permission bits of the fixture root.
/// Why:
///  Every test process of the container writes below one root,
///  whatever user the image gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateFixtureRootMode = '1777';
/// ```
pub const GATE_FIXTURE_ROOT_MODE: &str = "1777";
/// What:
///  Environment variable that moves the fixture root of the Rust tests.
/// Why:
///  Both faces of the suite read this one variable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateFixtureRootVariable = 'CLI_GIT_TEST_ROOT';
/// ```
pub const GATE_FIXTURE_ROOT_VARIABLE: &str = "CLI_GIT_TEST_ROOT";

/// What:
///  `gate_fixture_root()` returns the absolute fixture root inside the container.
/// Why:
///  The root is derived from the image package root and subject crate rather than
///  repeating their text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateFixtureRoot = `${imagePackageRoot}/${subjectCrate}/target/gate-fixtures`;
/// ```
pub fn gate_fixture_root() -> String {
    // What: `format!` interpolates the two shared path constants and the suffix.
    // Why:
    //  The derived path stays level with the image model constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `/work/package/git-policy/cli/target/gate-fixtures`;
    // ```
    return format!("{IMAGE_PACKAGE_ROOT}/{SUBJECT_CRATE}/target/gate-fixtures");
}

/// What:
///  `gate_fixture_root_mount_options()` returns the tmpfs mount options in podman's
///  order.
/// Why:
///  The mount options are derived from the size and mode constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateFixtureRootMountOptions = `rw,size=${gateFixtureRootSize},mode=${gateFixtureRootMode}`;
/// ```
pub fn gate_fixture_root_mount_options() -> String {
    return format!("rw,size={GATE_FIXTURE_ROOT_SIZE},mode={GATE_FIXTURE_ROOT_MODE}");
}

/// What:
///  `fixture_root_arguments()` returns the `podman run` arguments that mount the
///  fixture tmpfs and point the tests at it.
/// Why:
///  The suite's container start spreads these options before its image name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureRootArguments(): readonly string[] {
///   return [
///     '--tmpfs',
///     `${gateFixtureRoot}:${gateFixtureRootMountOptions}`,
///     '--env',
///     `${gateFixtureRootVariable}=${gateFixtureRoot}`,
///   ];
/// }
/// ```
pub fn fixture_root_arguments() -> Vec<String> {
    // What: `root` is the derived fixture root path text.
    // Why:
    //  Both the tmpfs mount and the environment variable carry it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = gateFixtureRoot;
    // ```
    let root: String = gate_fixture_root();
    // What: `options` is the derived tmpfs mount options text.
    // Why:
    //  The mount argument joins the root and its options with a colon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = gateFixtureRootMountOptions;
    // ```
    let options: String = gate_fixture_root_mount_options();
    // What: `mount_argument` is the root and options pair podman receives.
    // Why:
    //  Podman takes one `--tmpfs` value holding path and options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mountArgument = `${root}:${options}`;
    // ```
    let mount_argument: String = format!("{root}:{options}");
    // What: `variable_argument` is the environment assignment naming the root.
    // Why:
    //  Both faces of the suite read `CLI_GIT_TEST_ROOT` from the container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variableArgument = `${gateFixtureRootVariable}=${root}`;
    // ```
    let variable_argument: String = format!("{GATE_FIXTURE_ROOT_VARIABLE}={root}");
    // What: `vec![...]` builds the ordered option list.
    // Why:
    //  Podman reads options in argument order before the image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--tmpfs', mountArgument, '--env', variableArgument];
    // ```
    return vec![
        "--tmpfs".to_string(),
        mount_argument,
        "--env".to_string(),
        variable_argument,
    ];
}
