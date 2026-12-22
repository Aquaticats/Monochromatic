//! What:
//!  Caller behavior tests for the runnable managed-Git-lock guest driver
//!  executable.
//! Why:
//!  They verify the real binary's successful steps,
//!  provider record reading and recipe refusals with inert native stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = spawnSync(node, [driver, ...args], { env });
//! ```

#[path = "check_guest_git_lock_test_support/mod.rs"]
mod check_guest_git_lock_test_support;

#[path = "check_guest_git_lock_caller_support/mod.rs"]
mod check_guest_git_lock_caller_support;

/// What:
///  The caller-case builder and expected recipe-call helpers.
///  These own disposable cases and JSON answer builders (sibling shared
///  helpers would carry unused functions into this test crate).
/// Why:
///  Each assertion compares the binary's streams and recorded calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = spawnSync(driver, args, { env });
/// ```
use check_guest_git_lock_caller_support::{
    CallerCase,
    answer,
    recipe_arguments,
    standins,
};

/// What:
///  The JSON value type for expected call arrays and empty call lists.
///  `Value` compares normalized calls (sibling `String` would need a parser).
/// Why:
///  The keep-guest assertion compares against an empty call array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(calls).toEqual([]);
/// ```
use serde_json::Value;

/// What:
///  The filesystem helpers that write the provider record.
///  These borrow paths (sibling owned `String` paths would lose platform
///  handling).
/// Why:
///  The provider-record case writes the record under the disposable home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  The borrowed and owned path types for the provider folder.
///  `Path` reads paths and `PathBuf` owns joined paths (sibling `String`
///  would lose path handling).
/// Why:
///  The default provider folder lives under the case's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  The child process output record.
///  `Output` holds the status and both captured streams (sibling `ExitStatus`
///  alone carries no text).
/// Why:
///  Every assertion reads the binary's exit code and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = spawnSync(driver, args, { env });
/// ```
use std::process::Output;

/// Check recipe,
/// keep-guest,
/// provider-record and whole-run behavior through the real binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['create', ...]).status).toBe(0);
/// ```
#[test]
fn binary_runs_recipe_pool_keep_guest_and_whole_run_create_refusal() {
    let create_case: CallerCase = CallerCase::new(
        Some(standins("node", vec![answer(0, None)])),
        None,
    );
    let create_logs: String = create_case.logs_text();
    let create: Output = create_case.run(
        &[
            "create",
            "--name",
            "g-create",
            "--log-dir",
            create_logs.as_str(),
        ],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(create.status.code(), Some(0), "create exit code");
    assert_eq!(
        String::from_utf8_lossy(&create.stdout),
        format!("git-policy lock guest: step 'create' finished; logs in {create_logs}\n")
    );
    assert_eq!(String::from_utf8_lossy(&create.stderr), "");
    assert_eq!(
        create_case.calls(),
        recipe_arguments(
            "create",
            "ovh",
            "g-create",
            "<case>/logs",
            create_case.case_dir.as_path(),
            create_case.real_root.as_path(),
        ),
        "create recipe call"
    );

    let flag_case: CallerCase = CallerCase::new(
        Some(standins("node", vec![answer(0, None)])),
        None,
    );
    let flag_logs: String = flag_case.logs_text();
    let flag_first: Output = flag_case.run(
        &[
            "--name",
            "g-flag",
            "--backend",
            "beam",
            "prepare",
            "--log-dir",
            flag_logs.as_str(),
        ],
        &[],
    );
    assert_eq!(flag_first.status.code(), Some(0), "flags-first prepare exit code");
    assert_eq!(
        flag_case.calls(),
        recipe_arguments(
            "prepare",
            "beam",
            "g-flag",
            "<case>/logs",
            flag_case.case_dir.as_path(),
            flag_case.real_root.as_path(),
        ),
        "prepare recipe call"
    );

    let keep_case: CallerCase = CallerCase::new(None, None);
    let keep_logs: String = keep_case.logs_text();
    let kept: Output = keep_case.run(
        &[
            "destroy",
            "--name",
            "g-keep",
            "--log-dir",
            keep_logs.as_str(),
            "--keep-guest",
        ],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(kept.status.code(), Some(0), "keep-guest exit code");
    assert_eq!(
        String::from_utf8_lossy(&kept.stdout),
        format!(
            "git-policy lock guest: --keep-guest kept 'g-keep' to inspect and destroy\ngit-policy lock guest: step 'destroy' finished; logs in {keep_logs}\n"
        )
    );
    assert_eq!(String::from_utf8_lossy(&kept.stderr), "");
    assert_eq!(keep_case.calls(), Value::Array(Vec::new()), "no recipe call");

    let refused_case: CallerCase = CallerCase::new(
        Some(standins("node", vec![answer(4, None)])),
        None,
    );
    let refused_logs: String = refused_case.logs_text();
    let refused: Output = refused_case.run(
        &[
            "destroy",
            "--name",
            "g-refused",
            "--log-dir",
            refused_logs.as_str(),
        ],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(refused.status.code(), Some(1), "refused destroy exit code");
    assert_eq!(String::from_utf8_lossy(&refused.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&refused.stderr),
        "GuestDriverError: the guest recipe's destroy step exited 4\n"
    );

    let pool_case: CallerCase = CallerCase::new(
        Some(standins("mvm", vec![answer(0, None)])),
        None,
    );
    let provider_folder: PathBuf = pool_case
        .case_dir
        .join("home/.local/share/mvm/provider-records");
    fs::create_dir_all(provider_folder.as_path()).expect("default provider folder is created");
    fs::write(
        provider_folder.join("g-local.json"),
        "{\"provider\":\"libvirt\"}\n",
    )
    .expect("default provider record is written");
    let pool_logs: String = pool_case.logs_text();
    let pooled: Output = pool_case.run(
        &[
            "pool",
            "--name",
            "g-local",
            "--log-dir",
            pool_logs.as_str(),
        ],
        &[("MVM_BACKEND", "local-beam-gcloud")],
    );
    assert_eq!(pooled.status.code(), Some(0), "pool exit code");
    let pool_calls: Value = pool_case.calls();
    let script: &str = pool_calls[0]["args"][5]
        .as_str()
        .expect("mvm exec carries the quoted command line");
    assert!(
        script.contains("test \"$(hostname)\" = g-local && sudo --non-interactive -- timeout 1740 sh -ec"),
        "provider record selects the libvirt hostname: {script}"
    );

    let all_refused: CallerCase = CallerCase::new(
        Some(standins("node", vec![answer(3, None)])),
        None,
    );
    let all_logs: String = all_refused.logs_text();
    let all: Output = all_refused.run(
        &[
            "all",
            "--name",
            "g-all",
            "--log-dir",
            all_logs.as_str(),
        ],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(all.status.code(), Some(1), "refused all exit code");
    assert_eq!(String::from_utf8_lossy(&all.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&all.stderr),
        "git-policy lock guest: no guest was destroyed, because this run did not create 'g-all'\nGuestDriverError: the guest recipe's create step exited 3\n"
    );
}
