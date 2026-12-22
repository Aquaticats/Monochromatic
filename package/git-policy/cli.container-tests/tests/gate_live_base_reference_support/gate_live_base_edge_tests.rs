//! What:
//!  Branch controls for `LiveBase` construction and refusal paths outside the captured cases.
//! Why:
//!  The captured corpus covers the TypeScript outcomes,
//!  and these tests cover the default construction,
//!  both context-creation refusals
//!  and the gate layer's program-only signal problem sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // new LiveBase(), context creation failures, and a zero-argument signal
//! ```

/// Import filesystem permission and mode helpers for the uncreatable base case.
///
/// What:
///     `PermissionsExt` sets a folder's mode explicitly;
///     its sibling default permissions would depend on the process umask.
/// Why:
///     the refusal test states `0555` so the base cannot accept a new context folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import owned path types for the live base and file base.
///
/// What:
///     `PathBuf` owns the paths passed to `LiveBase` and created by tests;
///     its sibling `Path` would borrow a temporary.
/// Why:
///     the constructor takes an owned path and the test keeps a cleanup path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const path: string
/// ```
use std::path::PathBuf;
/// Import temporary directory ownership for the refusal tests.
///
/// What:
///     `TempDir` owns each disposable test root and removes it on drop;
///     its sibling a bare path would leave scratch folders behind.
/// Why:
///     these branches need a real file or read-only folder as the context base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await using root = await mkdtemp(...)
/// ```
use tempfile::TempDir;

/// Import the live layer,
/// its traits and the repository locations.
///
/// What:
///     `LiveBase`,
///     `TestBaseLayers`,
///     `GateCommandLayer`,
///     `GateCommandRequest` and `TestBaseLocations` are the public construction and layer seam under test;
///     their sibling the fixture replay would not reach these branches.
/// Why:
///     these controls exercise methods and error paths the captured cases omit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveBase } from 'git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::gate_checks_command::{
    GateCommandLayer,
    GateCommandRequest,
};
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    TestBaseLayers,
    TestBaseLocations,
};
use git_policy_cli_container_tests::gate_live_base::LiveBase;

/// Import the stand-in root builder for the read-only base case.
///
/// What:
///     `make_standin` owns a disposable root under the package target;
///     its sibling `tempfile::tempdir()` would write under the system temporary directory.
/// Why:
///     the uncreatable base folder is created under the test's own stand-in root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = makeStandin('edge').root;
/// ```
use crate::gate_live_base_standin::{
    StandinFixture,
    make_standin,
};

/// Store the package scratch base in a temporary location.
///
/// What:
///     `scratch_root` makes a disposable directory under the package target;
///     its sibling the stand-in root itself would add unused bin folders.
/// Why:
///     the construction checks only need a TempDir.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = mkdtempSync(join(packageTarget, 'gate-live-base-edge-'));
/// ```
fn scratch_root() -> TempDir {
    // What: `base` is the package target scratch folder path.
    // Why:  Scratch stays out of /tmp and out of the checkout source tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(packageRoot, 'target/gate-live-base-reference-tests');
    // ```
    let base: PathBuf =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gate-live-base-reference-tests");
    // What: ensures the scratch base folder exists before making a child.
    // Why:  `tempdir_in` needs its parent directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(base, { recursive: true });
    // ```
    std::fs::create_dir_all(base.as_path()).expect("edge scratch base exists");
    // What: returns a fresh temporary root under the package target.
    // Why:  The test owns its disposable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtempSync(join(base, 'edge-'));
    // ```
    return tempfile::Builder::new()
        .prefix("gate-live-base-edge-")
        .tempdir_in(base.as_path())
        .expect("edge root is made");
}

/// Check the two live construction paths and the context base reader.
///
/// What:
///     `new_and_default_use_the_repository_package_scratch_base` compares `LiveBase::new()`
///     and `LiveBase::default()` with the package's derived scratch base,
///     and `with_context_base` with an explicit path;
///     its sibling only testing `with_context_base` would leave the default path unverified.
/// Why:
///     the wrapper binary will use the no-argument construction in production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(new LiveBase().contextBase).toBe(locations.buildContextBase());
/// expect(new LiveBase().contextBase).toBe(LiveBase.default().contextBase);
/// expect(new LiveBase('/x').contextBase).toBe('/x');
/// ```
#[test]
fn new_and_default_use_the_repository_package_scratch_base() {
    // What: derives the repository locations the default layer reads.
    // Why:  The expected default context base comes from the same location rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locations = TestBaseLocations.inThisRepository();
    // ```
    let locations: TestBaseLocations = TestBaseLocations::in_this_repository();
    // What: `fresh` is a no-argument live layer.
    // Why:  It must use the package scratch base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fresh = new LiveBase();
    // ```
    let fresh: LiveBase = LiveBase::new();
    // What: compares the default path with the derived package scratch base.
    // Why:  Production contexts must be made in the TypeScript's location.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fresh.contextBase).toBe(locations.buildContextBase());
    // ```
    assert_eq!(
        fresh.context_base(),
        locations.build_context_base().as_path()
    );
    // What: compares `Default::default()` with `new`.
    // Why:  Both construction entry points must name the same base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(LiveBase.default()).toEqual(fresh);
    // ```
    assert_eq!(LiveBase::default(), fresh, "default matches new");
    // What: `explicit` is a live layer built with a chosen base.
    // Why:  The explicit constructor must keep exactly that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const explicit = new LiveBase('/explicit/base');
    // ```
    let explicit: LiveBase = LiveBase::with_context_base(PathBuf::from("/explicit/base"));
    // What: compares the reader with the chosen path.
    // Why:  Controls depend on this base placement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(explicit.contextBase).toBe('/explicit/base');
    // ```
    assert_eq!(
        explicit.context_base(),
        PathBuf::from("/explicit/base").as_path()
    );
}

/// Check that a context base that is a plain file is refused.
///
/// What:
///     `create_build_context_refuses_a_base_that_is_a_file` points `LiveBase` at an existing file,
///     calls `create_build_context` and checks the refusal sentence;
///     its sibling only testing a successful context would miss this refusal branch.
/// Why:
///     `create_dir_all` fails when the configured base path is occupied by a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = new LiveBase(filePath);
/// await expect(live.createBuildContext('p-')).rejects.toThrow('could not create the build context base');
/// ```
#[test]
fn create_build_context_refuses_a_base_that_is_a_file() {
    // What: makes a disposable root to hold the file base.
    // Why:  The file base is written under the test's own scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratchRoot();
    // ```
    let root: TempDir = scratch_root();
    // What: `file_base` is the path of a plain file.
    // Why:  A directory cannot be created at that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileBase = join(root, 'not-a-directory');
    // ```
    let file_base: PathBuf = root.path().join("not-a-directory");
    // What: writes the plain file at the would-be base path.
    // Why:  `create_dir_all` refuses a path already holding a non-directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(fileBase, 'fixture');
    // ```
    std::fs::write(file_base.as_path(), "fixture").expect("plain file base is written");
    // What: builds the live layer over that file path.
    // Why:  Context creation must refuse rather than report success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new LiveBase(fileBase);
    // ```
    let live: LiveBase = LiveBase::with_context_base(file_base);
    // What: asks for one context and expects a refusal.
    // Why:  The failure branch must return a verification error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(live.createBuildContext('prefix-')).rejects.toThrow(...);
    // ```
    let refused = live
        .create_build_context("gate-live-base-")
        .expect_err("a file base refuses context creation");
    // What: checks the refusal sentence names the base creation failure.
    // Why:  The sentence points at the configured base path problem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refused.message).toContain('could not create the build context base');
    // ```
    assert!(
        refused
            .message()
            .contains("could not create the build context base"),
        "refusal sentence {:?} names the base creation failure",
        refused.message()
    );
    // What: checks the refusal keeps the verification class name.
    // Why:  Callers classify base refusals as `NativeVerificationError`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refused.name).toBe('NativeVerificationError');
    // ```
    assert_eq!(refused.name(), "NativeVerificationError");
}

/// Check that a read-only base folder refuses temporary directory creation.
///
/// What:
///     `create_build_context_refuses_a_base_it_cannot_make_a_folder_in` makes a `0555` folder,
///     asks `LiveBase` for a context and checks the inner refusal sentence;
///     its sibling only testing a file base would miss the `tempdir_in` failure branch.
/// Why:
///     the base exists but the process may not create a child directory inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(base, 0o555);
/// const live = new LiveBase(base);
/// await expect(live.createBuildContext('p-')).rejects.toThrow('could not create a build context under');
/// ```
#[test]
fn create_build_context_refuses_a_base_it_cannot_make_a_folder_in() {
    // What: makes the disposable stand-in root for a folder base.
    // Why:  The read-only folder lives under the test's own root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standin = makeStandin('edge-readonly');
    // ```
    let standin: StandinFixture = make_standin("edge-readonly");
    // What: `read_only_base` is the existing base folder path.
    // Why:  The test sets its mode to refuse new entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readOnlyBase = join(standin.root, 'read-only-base');
    // ```
    let read_only_base: PathBuf = standin.root.path().join("read-only-base");
    // What: creates the base folder before marking it read-only.
    // Why:  `tempdir_in` needs an existing parent it cannot write to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(readOnlyBase);
    // ```
    std::fs::create_dir_all(read_only_base.as_path()).expect("read-only base folder is made");
    // What: states the folder's mode explicitly as `0555`.
    // Why:  The refusal must not depend on the process umask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(readOnlyBase, 0o555);
    // ```
    std::fs::set_permissions(
        read_only_base.as_path(),
        std::fs::Permissions::from_mode(0o555),
    )
    .expect("read-only base mode is set");
    // What: builds the live layer over the read-only folder.
    // Why:  Context creation must refuse the folder creation failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new LiveBase(readOnlyBase);
    // ```
    let live: LiveBase = LiveBase::with_context_base(read_only_base.clone());
    // What: asks for one context and expects a refusal.
    // Why:  The inner tempdir failure branch must return a verification error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(live.createBuildContext('prefix-')).rejects.toThrow(...);
    // ```
    let refused = live
        .create_build_context("gate-live-base-")
        .expect_err("a read-only base refuses context creation");
    // What: restores write permission before the temporary root is removed.
    // Why:  Cleanup needs to enter and remove the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(readOnlyBase, 0o755);
    // ```
    std::fs::set_permissions(
        read_only_base.as_path(),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("read-only base mode is restored");
    // What: checks the refusal sentence names the context creation failure.
    // Why:  The sentence distinguishes creating the base from creating inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(refused.message).toContain('could not create a build context under');
    // ```
    assert!(
        refused
            .message()
            .contains("could not create a build context under"),
        "refusal sentence {:?} names the context creation failure",
        refused.message()
    );
}

/// Check the signal problem sentence when the command has no arguments.
///
/// What:
///     `gate_command_signal_with_no_arguments_names_only_the_program` runs the stand-in binary
///     with an empty argument array through `LiveBase::run`,
///     and checks the problem sentence names only the program;
///     its sibling captured signal cases always carry arguments.
/// Why:
///     the empty-argument loop boundary must still produce the `execFile`-shaped problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runGateCommand({ program: helper, args: [], deadlineMilliseconds: 10000 });
/// expect(outcome.problem).toBe(`Command failed: ${helper}\n`);
/// ```
#[test]
fn gate_command_signal_with_no_arguments_names_only_the_program() {
    // What: builds the live layer under a disposable context base.
    // Why:  `LiveBase::run` does not touch the context base for gate commands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new LiveBase('/unused');
    // ```
    let live: LiveBase = LiveBase::with_context_base(PathBuf::from("/unused"));
    // What: `program` is the absolute path of the native stand-in helper.
    // Why:  A zero-argument helper invocation answers the signal-ended shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = env.CARGO_BIN_EXE_gate_live_base_recording_stand_in;
    // ```
    let program: String = String::from(env!("CARGO_BIN_EXE_gate_live_base_recording_stand_in"));
    // What: `no_args` is an empty argument array.
    // Why:  The signal branch must format the program name without a trailing space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noArgs = [];
    // ```
    let no_args: Vec<String> = Vec::new();
    // What: builds the gate command request with no arguments.
    // Why:  This is the one case that covers the empty loop boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { program, args: noArgs, deadlineMilliseconds: 10000 };
    // ```
    let request = GateCommandRequest {
        // What: borrows the helper path.
        // Why:  The command runs that absolute binary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // program
        // ```
        program: program.as_str(),
        // What: borrows the empty argument slice.
        // Why:  The loop over arguments must handle zero words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args: noArgs
        // ```
        args: no_args.as_slice(),
        // What: gives the command a generous deadline.
        // Why:  The signal arrives immediately and is not a timeout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // deadlineMilliseconds: 10000
        // ```
        deadline_milliseconds: 10_000,
        // What: lets the child inherit the test process environment.
        // Why:  The helper needs no explicit variables for this mode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment: undefined
        // ```
        environment: None,
        // What: lets the child inherit the test process directory.
        // Why:  The signal branch does not read its directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // workingDirectory: undefined
        // ```
        working_directory: None,
    };
    // What: runs the request through the live gate command layer.
    // Why:  It fills the signal problem sentence from the program alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = live.run(request);
    // ```
    let outcome = live.run(&request);
    // What: checks the status is minus one for the signaled child.
    // Why:  No exit code was reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.status).toBe(-1);
    // ```
    assert_eq!(outcome.status, -1);
    // What: checks the outcome is not a timeout.
    // Why:  The signal arrived before the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.timedOut).toBe(false);
    // ```
    assert!(!outcome.timed_out);
    // What: checks the problem sentence names only the program and no trailing space.
    // Why:  The empty argument array must not append a separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.problem).toBe(`Command failed: ${program}\n`);
    // ```
    assert_eq!(
        outcome.problem,
        Some(format!("Command failed: {program}\n")),
        "program-only signal problem"
    );
}
