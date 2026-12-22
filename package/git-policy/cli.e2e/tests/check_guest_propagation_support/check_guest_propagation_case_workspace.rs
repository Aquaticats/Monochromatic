//! What:
//!  One disposable workspace per captured propagation case.
//! Why:
//!  Every case owns its folders,
//!  controls,
//!  stand-in PATH and call trace,
//!  and supports both the real binary and the library entry.

use crate::check_guest_propagation_recorded_trace::Normalizer;
use crate::check_guest_propagation_reference_records::{
    ReferenceCase,
    SAMPLE_MANIFEST_FIXTURE,
    SAMPLE_RUST_FIXTURE,
};
use git_policy_cli_e2e::check_guest_propagation_fixture::expected_markers;
use std::collections::BTreeMap;
use std::fs::{
    Permissions,
    create_dir_all,
    set_permissions,
    write,
};
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// The package crates the wrapper snapshot copies.
const SNAPSHOT_CRATES: [&str; 12] = [
    "disposable-test-folders/core-rust",
    "git-policy/cli",
    "jsonc-edit/core-rust",
    "dependent-version-bump-check/core-rust",
    "parallel-work-within-a-budget/core-rust",
    "starting-and-watching-programs/core-rust",
    "fix-packages-after-copying-a-folder/core-rust",
    "catalog-specifier/core-rust",
    "forbidden-strings/cli",
    "forbidden-strings/core",
    "linter/monochromatic-lint",
    "zfs/request-to-openzfs-kernel-device",
];

/// The placeholder folders every snapshot crate holds.
const SNAPSHOT_DIRECTORIES: [&str; 7] = [
    "src",
    "e2e",
    "fixtures",
    "data",
    "layout-allow-list",
    "layout-placement",
    ".config",
];

/// The placeholder files every snapshot crate holds.
const SNAPSHOT_FILES: [&str; 6] = [
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "SPEC.md",
    "clippy.toml",
    "build.rs",
];

/// The four program names the fixed PATH links to the inert stand-in.
const STAND_IN_PROGRAMS: [&str; 4] = ["mvm", "node", "tar", "python3"];

/// What:
///  One materialized disposable case workspace.
/// Why:
///  The test runner starts from this record for both the binary and the
///  library replay.
pub struct CaseWorkspace {
    /// The owned temporary folder removed when the test ends.
    pub _temporary: TempDir,
    /// The log folder the case writes.
    pub log_dir: PathBuf,
    /// The disposable package tree the snapshot copy reads.
    pub package_root: PathBuf,
    /// The trace file the stand-in appends to.
    pub trace_path: PathBuf,
    /// The complete child environment handed to the binary or library.
    pub environment: Vec<(String, String)>,
    /// The case's argument words with placeholders materialized.
    pub argv: Vec<String>,
    /// The default log folder passed to the library entry.
    pub default_log_dir: String,
    /// The normalizer for captured placeholders.
    pub normalizer: Normalizer,
}

/// Write one small placeholder tree for every wrapper snapshot entry.
fn materialize_package_root(root: &Path) {
    // Create every crate's folders and placeholder files.
    // Why: The snapshot copy needs a repository-shaped package tree without
    // copying the checkout's sources.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const crate of crates) for (const dir of dirs) mkdirSync(join(root, crate, dir), { recursive: true });
    // ```
    for crate_name in SNAPSHOT_CRATES {
        let crate_folder: PathBuf = root.join(crate_name);
        for directory in SNAPSHOT_DIRECTORIES {
            create_dir_all(crate_folder.join(directory).as_path())
                .expect("sample package directory is made");
        }
        for file in SNAPSHOT_FILES {
            let content: &str = if file == "Cargo.toml" {
                SAMPLE_MANIFEST_FIXTURE
            } else {
                "sample\n"
            };
            write(crate_folder.join(file).as_path(), content.as_bytes())
                .expect("sample package file is written");
        }
        // Write the fixed sample Rust source beside its manifest.
        // Why: The test checks these exact bytes survive the snapshot copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(crateFolder, 'src/sample_library.rs'), sampleRust);
        // ```
        write(
            crate_folder.join("src").join("sample_library.rs").as_path(),
            SAMPLE_RUST_FIXTURE.as_bytes(),
        )
        .expect("sample Rust source is written");
    }
}

/// Write one control file.
fn write_control(
    controls: &Path,
    name: &str,
    text: &str,
) {
    // Write the control text as bytes.
    // Why: Every control has a fixed answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(controls, name), text);
    // ```
    write(controls.join(name).as_path(), text.as_bytes()).expect("control file is written");
}

/// Build one workspace from a reference case.
pub fn create(test_case: &ReferenceCase) -> CaseWorkspace {
    // Create the disposable root under the Cargo target tmp folder.
    // Why: Repository scratch never uses /tmp or the real checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temp = await mkdtemp(join(targetTmp, prefix));
    // ```
    let target_tmp: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    create_dir_all(target_tmp.as_path()).expect("test target folder is made");
    let temporary: TempDir = tempfile::Builder::new()
        .prefix(format!("check-guest-propagation-{}-", test_case.name).as_str())
        .tempdir_in(target_tmp.as_path())
        .expect("disposable case folder is made");
    let root: PathBuf = temporary.path().to_path_buf();
    // Split the case and work roots as siblings.
    // Why: The capture normalized them separately as `<case>` and `<work>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = root + '/case'; const workDir = root + '/work';
    // ```
    let case_dir: PathBuf = root.join("case");
    let work_dir: PathBuf = root.join("work");
    let bin_dir: PathBuf = case_dir.join("bin");
    let controls: PathBuf = case_dir.join("controls");
    let trace_path: PathBuf = case_dir.join("trace.jsonl");
    let home: PathBuf = case_dir.join("home");
    let runtime: PathBuf = case_dir.join("runtime");
    let temporary_folder: PathBuf = case_dir.join("tmp");
    for folder in [
        &case_dir,
        &work_dir,
        &bin_dir,
        &controls,
        &home,
        &runtime,
        &temporary_folder,
    ] {
        create_dir_all(folder.as_path()).expect("case folder is made");
    }
    // State the runtime folder's mode and write an empty trace.
    // Why: The capture gives runtime 0700 and reads an explicit call trace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(runtime, 0o700); writeFileSync(tracePath, '');
    // ```
    set_permissions(runtime.as_path(), Permissions::from_mode(0o700))
        .expect("runtime folder is owner only");
    write(trace_path.as_path(), b"").expect("empty trace is made");
    // Link every fixed PATH program to the inert native stand-in.
    // Why: No real mvm, node, tar or python3 may be reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['mvm', 'node', 'tar', 'python3']) symlink(helper, join(bin, name));
    // ```
    let helper: PathBuf =
        PathBuf::from(env!("CARGO_BIN_EXE_check_guest_propagation_inert_program"));
    for program_name in STAND_IN_PROGRAMS {
        symlink(helper.as_path(), bin_dir.join(program_name).as_path())
            .expect("stand-in link is made");
    }
    // Build the default control files for a passing run.
    // Why: Each case starts from valid answers and changes only what it tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls = { 'propagation-arm.log': markers.join('\n') + '\n', 'guest-crate-build.log': 'DONE=0\n', 'guest-propagation-arm.log': 'DONE=0\n' };
    // ```
    let mut control_files: BTreeMap<String, String> = BTreeMap::new();
    control_files.insert(
        String::from("propagation-arm.log"),
        format!("{}\n", expected_markers().join("\n")),
    );
    control_files.insert(
        String::from("guest-crate-build.log"),
        String::from("DONE=0\n"),
    );
    control_files.insert(
        String::from("guest-propagation-arm.log"),
        String::from("DONE=0\n"),
    );
    // Apply the case's control replacements and removals.
    // Why: Each rejection path is selected by a control change only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(controlChanges)) { if (value === null) delete controls[name]; else controls[name] = value; }
    // ```
    for (name, value) in &test_case.control_changes {
        match value {
            Some(text) => {
                control_files.insert(name.clone(), text.clone());
            }
            None => {
                control_files.remove(name);
            }
        }
    }
    for (name, text) in &control_files {
        write_control(controls.as_path(), name.as_str(), text.as_str());
    }
    // Materialize the disposable package root for snapshot pushes.
    // Why: The snapshot copy reads the sample fixture bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = join(root, 'package');
    // ```
    let package_root: PathBuf = root.join("package");
    materialize_package_root(package_root.as_path());
    // Build the fixed minimal child environment.
    // Why: The binary and library read backend, home and CHECK_HOME from it,
    // and the stand-in records the selected subset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { PATH: bin, HOME: home, XDG_RUNTIME_DIR: runtime, TMPDIR: tmp, ... };
    // ```
    let mut environment: Vec<(String, String)> = vec![
        (String::from("PATH"), bin_dir.to_string_lossy().into_owned()),
        (String::from("HOME"), home.to_string_lossy().into_owned()),
        (
            String::from("XDG_RUNTIME_DIR"),
            runtime.to_string_lossy().into_owned(),
        ),
        (
            String::from("TMPDIR"),
            temporary_folder.to_string_lossy().into_owned(),
        ),
        (
            String::from("CHECK_GUEST_PROPAGATION_TRACE"),
            trace_path.to_string_lossy().into_owned(),
        ),
        (
            String::from("CHECK_GUEST_PROPAGATION_CONTROLS"),
            controls.to_string_lossy().into_owned(),
        ),
    ];
    if let Some(word) = test_case.backend.as_deref() {
        environment.push((String::from("MVM_BACKEND"), word.to_owned()));
    }
    if test_case.check_home {
        environment.push((
            String::from("CHECK_HOME"),
            case_dir.join("check-home").to_string_lossy().into_owned(),
        ));
    }
    // Materialize the argv placeholders.
    // Why: The case's words name the disposable roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = testCase.argv.map((word) => word.replaceAll('<case>', caseDir).replaceAll('<work>', workDir));
    // ```
    let case_text: String = case_dir.to_string_lossy().into_owned();
    let work_text: String = work_dir.to_string_lossy().into_owned();
    let argv: Vec<String> = test_case
        .argv
        .iter()
        .map(|word| {
            return word
                .replace("<case>", case_text.as_str())
                .replace("<work>", work_text.as_str());
        })
        .collect();
    // Choose the default log folder inside the disposable work root.
    // Why: The captured default path is under `<work>/package/...`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = join(workDir, 'package/git-policy/cli/target/propagation-guest-logs');
    // ```
    let default_log_dir: PathBuf = work_dir
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("target")
        .join("propagation-guest-logs");
    // Determine the log folder the case uses for artifact recording.
    // Why: Each artifact map is relative to this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = argv.indexOf('--log-dir');
    // const logDir = at === -1 ? defaultLogDir : argv[at + 1];
    // ```
    let log_flag: Option<usize> = argv.iter().position(|word| return word == "--log-dir");
    let log_dir: PathBuf = match log_flag {
        Some(at) => match argv.get(at + 1) {
            Some(path) => PathBuf::from(path),
            None => default_log_dir.clone(),
        },
        None => default_log_dir.clone(),
    };
    // Build the path normalizer for these roots.
    // Why: Every comparison uses the captured placeholders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normalizer = new Normalizer(workDir, caseDir);
    // ```
    let normalizer: Normalizer = Normalizer::new(work_dir.as_path(), case_dir.as_path());
    return CaseWorkspace {
        _temporary: temporary,
        log_dir,
        package_root,
        trace_path,
        environment,
        argv,
        default_log_dir: default_log_dir.to_string_lossy().into_owned(),
        normalizer,
    };
}
