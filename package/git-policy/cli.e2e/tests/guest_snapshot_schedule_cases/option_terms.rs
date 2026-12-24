//! What:
//!  Controls for the default log folder,
//!  legacy option scan and backend resolution terms of the guest snapshot schedule driver.
//! Why:
//!  Those TypeScript unit-test terms are direct calls outside one full CLI case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(defaultLogDirectory()).toBe('.../target/sanoid-coverage-guest-logs');
//! ```

/// Import the shared option record and backend kind.
/// What:
///     `GuestDriverOptions` is the parsed options record,
///     and `GuestBackendKind` compares the resolved backend;
///     the sibling backend record owns the full words.
/// Why:
///     The term tests compare typed results rather than raw strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the fixed default guest name.
/// What:
///     `DEFAULT_GUEST_NAME` is the guest name used when `--name` is absent;
///     the sibling log folder constant names the target child.
/// Why:
///     The option scan term checks the same default word as the driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME } from './constants';
/// ```
use git_policy_cli_e2e::check_guest_snapshot_schedule_constants::DEFAULT_GUEST_NAME;
/// Import the option,
/// backend and default folder helpers under test.
/// What:
///     `default_check_guest_snapshot_schedule_log_directory` resolves the default folder,
///     `read_check_guest_snapshot_schedule_options` scans argv,
///     `check_guest_snapshot_schedule_backend` resolves the backend,
///     and `unknown_check_guest_snapshot_schedule_step_message` formats the step refusal;
///     the sibling step enum is tested through the corpus.
/// Why:
///     These are the direct TypeScript unit-test surfaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mvm-guest-options and mvm-guest-backend exports
/// ```
use git_policy_cli_e2e::check_guest_snapshot_schedule_options::{
    check_guest_snapshot_schedule_backend,
    default_check_guest_snapshot_schedule_log_directory,
    read_check_guest_snapshot_schedule_options,
    unknown_check_guest_snapshot_schedule_step_message,
};
/// Import the borrowed path type for the default folder test.
/// What:
///     `Path` borrows the wrapper package folder path;
///     the sibling `PathBuf` would own a copy the read does not keep.
/// Why:
///     The default folder resolves below that borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  Check the default log folder,
///  legacy option scan terms and backend resolution terms from the TypeScript unit tests.
/// Why:
///  Those terms are direct calls outside one full CLI case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(defaultLogDirectory()).toBe('.../target/sanoid-coverage-guest-logs');
/// ```
#[test]
fn option_scan_default_folder_and_backend_terms_match_typescript() {
    // What: `cli_package` is a borrowed wrapper package path for the default
    // folder test.
    // Why: The default folder resolves below this path's `target` folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cliPackage = '/repo/package/git-policy/cli';
    // ```
    let cli_package: &Path = Path::new("/repo/package/git-policy/cli");
    // What: `default_log_dir` is the resolved default folder text.
    // Why: The TypeScript default names this exact path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = defaultLogDirectory();
    // ```
    let default_log_dir: String = default_check_guest_snapshot_schedule_log_directory(cli_package);
    assert_eq!(
        default_log_dir,
        "/repo/package/git-policy/cli/target/sanoid-coverage-guest-logs"
    );
    // What: `read` is a small helper reading one argument list with the
    // driver's defaults.
    // Why: The legacy option terms are checked together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (words) => guestDriverOptions({ argv: words, defaultName, defaultLogDir });
    // ```
    let read = |words: &[&str]| -> GuestDriverOptions {
        // What: `argv` owns one copy of each borrowed test word.
        // Why: The shared scanner takes an owned string slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const argv = [...words];
        // ```
        let argv: Vec<String> = words.iter().map(|word| return (*word).to_owned()).collect();
        return read_check_guest_snapshot_schedule_options(
            argv.as_slice(),
            DEFAULT_GUEST_NAME,
            default_log_dir.as_str(),
        );
    };
    // What: `defaults` checks the step word and three defaults.
    // Why: The TypeScript test reads a line naming only the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(read(['run'])).toEqual({ step: 'run', name: defaultName, logDir: defaultLogDir, keepGuest: false });
    // ```
    let defaults = read(&["run"]);
    assert_eq!(defaults.step, "run");
    assert_eq!(defaults.name, DEFAULT_GUEST_NAME);
    assert_eq!(defaults.log_dir, default_log_dir);
    assert!(!defaults.keep_guest);
    let named = read(&[
        "prepare",
        "--name",
        "issue-6612-guest",
        "--log-dir",
        "/tmp/guest-logs",
    ]);
    assert_eq!(named.step, "prepare");
    assert_eq!(named.name, "issue-6612-guest");
    assert_eq!(named.log_dir, "/tmp/guest-logs");
    let last_flag = read(&["run", "--name"]);
    assert_eq!(last_flag.name, DEFAULT_GUEST_NAME);
    let empty_values = read(&["run", "--name", "", "--log-dir", ""]);
    assert_eq!(empty_values.name, "");
    assert_eq!(empty_values.log_dir, "");
    let any_order = read(&["all", "--log-dir", "/logs", "--name", "named-guest"]);
    assert_eq!(any_order.name, "named-guest");
    assert_eq!(any_order.log_dir, "/logs");
    assert!(read(&["all", "--keep-guest"]).keep_guest);
    assert!(read(&["all", "--name", "named-guest", "--keep-guest"]).keep_guest);
    let ignored_flag = read(&["run", "--unknown", "its-word"]);
    assert_eq!(ignored_flag.step, "run");
    assert_eq!(ignored_flag.name, DEFAULT_GUEST_NAME);
    let flag_first = read(&["--name", "named-guest", "run"]);
    assert_eq!(flag_first.step, "--name");
    assert_eq!(flag_first.name, DEFAULT_GUEST_NAME);
    let first_wins = read(&["run", "--name", "first-guest", "--name", "second-guest"]);
    assert_eq!(first_wins.name, "first-guest");
    assert_eq!(read(&[]).step, "");
    // What: `no_args` is an empty argument vector for the backend resolution
    // terms.
    // Why: The resolver reads the environment word when no flag is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolveGuestBackend({ raw: undefined, env: { MVM_BACKEND: 'ovh' } });
    // ```
    let no_args: Vec<String> = Vec::new();
    let from_environment = check_guest_snapshot_schedule_backend(no_args.as_slice(), Some("ovh"))
        .expect("the environment names a backend");
    assert_eq!(from_environment.kind, GuestBackendKind::Ovh);
    let with_flag: Vec<String> = ["create", "--backend", "libvirt"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let explicit = check_guest_snapshot_schedule_backend(with_flag.as_slice(), Some("ovh"))
        .expect("the flag names a backend");
    assert_eq!(explicit.kind, GuestBackendKind::Libvirt);
    let missing = check_guest_snapshot_schedule_backend(no_args.as_slice(), None)
        .expect_err("no backend refuses");
    assert_eq!(missing.name(), "Error");
    assert_eq!(
        missing.message(),
        "no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those"
    );
    let unknown = check_guest_snapshot_schedule_backend(no_args.as_slice(), Some("hetzner"))
        .expect_err("an unknown backend refuses");
    assert_eq!(unknown.name(), "Error");
    assert_eq!(
        unknown.message(),
        "unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those"
    );
    assert_eq!(
        unknown_check_guest_snapshot_schedule_step_message("frobnicate"),
        "unknown step 'frobnicate'; use create, prepare, build, arm, destroy, all"
    );
}
