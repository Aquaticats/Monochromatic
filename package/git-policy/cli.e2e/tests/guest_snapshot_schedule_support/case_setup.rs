//! What:
//!  Disposable case directory layout,
//!  inert stand-in installation,
//!  scripted answer config and the tiny snapshot package root.
//! Why:
//!  Corpus cases and CLI caller tests share the same inert test layout,
//!  and a snapshot copy needs every wrapper entry without touching the real checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! installStandIns(caseDir); writeStandInConfig(caseDir, answers); tinyPackageRoot(caseDir);
//! ```

/// Import the shared wrapper snapshot entry table.
/// What:
///     `CRATE_ENTRIES` lists every crate folder and entry a snapshot copies;
///     the sibling `WRAPPER_CRATES` lists only crate folder names.
/// Why:
///     The tiny package root materializes one entry for each snapshot input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_ENTRIES } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
/// Import filesystem,
/// permission and symlink helpers.
/// What:
///     `fs` creates folders and writes config files,
///     `PermissionsExt` sets owner-only modes,
///     and `symlink` installs the stand-in names;
///     the sibling `hard_link` would share one inode with distinct names.
/// Why:
///     Every case owns a disposable layout with three stand-in links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, symlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
/// Import path types.
/// What:
///     `Path` borrows a case folder and `PathBuf` owns joined paths;
///     the sibling `String` would lose path joining.
/// Why:
///     Stand-ins and config files live below the case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

use super::{
    SAMPLE_LIBRARY,
    SAMPLE_MANIFEST,
    object_of,
};
use serde_json::Value;

/// What:
///  Create one disposable directory with an explicit permission mode.
/// Why:
///  Owner-only folder modes must match the captured `0700` record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: 0o700 });
/// ```
pub fn make_owner_only_directory(path: &Path) {
    // What: Create the folder tree and set its final mode to `0700`.
    // Why: Umask would otherwise leave group and other bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(path, { recursive: true }); await chmod(path, 0o700);
    // ```
    fs::create_dir_all(path).expect("the owner-only folder is created");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("the owner-only folder mode is set");
}

/// What:
///  Install one symlink to the native stand-in under a program name.
/// Why:
///  The fixture's fixed PATH finds `mvm`,
///  `node` and `tar` stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(standInBinary, join(binDirectory, programName));
/// ```
pub fn install_stand_in_link(
    bin_directory: &Path,
    program: &str,
) {
    // What: `link_path` is the program word inside the case's bin folder.
    // Why: PATH lookup reaches the stand-in by that name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkPath = join(binDirectory, program);
    // ```
    let link_path: PathBuf = bin_directory.join(program);
    // What: `stand_in` is the test-only native stand-in executable.
    // Why: The parent starts it through PATH as the scripted program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standIn = process.execPath;
    // ```
    let stand_in: &str = env!("CARGO_BIN_EXE_check_guest_snapshot_schedule_stand_in");
    // What: Create the symlink named for the program.
    // Why: The child finds it under the exact program word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlink(standIn, linkPath);
    // ```
    symlink(stand_in, link_path.as_path()).expect("the native stand-in link is created");
}

/// What:
///  Install the three stand-in names in one case folder.
/// Why:
///  `mvm`,
///  `node` and `tar` are the only programs a driver step starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const program of ['mvm', 'node', 'tar']) symlink(standIn, join(bin, program));
/// ```
pub fn install_stand_ins(case_directory: &Path) {
    // What: `bin_directory` is the case's fixed PATH folder.
    // Why: Stand-ins are found by program word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binDirectory = join(caseDirectory, 'bin');
    // ```
    let bin_directory: PathBuf = case_directory.join("bin");
    fs::create_dir_all(bin_directory.as_path()).expect("the stand-in bin folder exists");
    for program in ["mvm", "node", "tar"] {
        install_stand_in_link(bin_directory.as_path(), program);
    }
}

/// What:
///  Write one case's scripted stand-in answers.
/// Why:
///  The native stand-in reads `standin-config.json` from the case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(caseDir, 'standin-config.json'), JSON.stringify({ answers }) + '\n');
/// ```
pub fn write_stand_in_config(
    case_directory: &Path,
    answers: &Value,
) {
    // What: `config` wraps the answers in the top-level object field.
    // Why: The stand-in expects `{ answers: { program: [...] } }`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = { answers };
    // ```
    let config: Value = object_of(vec![("answers", answers.clone())]);
    // What: `text` serializes the config with one trailing newline.
    // Why: The stand-in parses one JSON document from the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(config) + '\n';
    // ```
    let text: String = format!(
        "{}\n",
        serde_json::to_string(&config).expect("the stand-in config serializes")
    );
    // What: Write the config file inside the case folder.
    // Why: The stand-in reads it on every invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(caseDir, 'standin-config.json'), text);
    // ```
    fs::write(case_directory.join("standin-config.json"), text)
        .expect("the stand-in config is written");
}

/// What:
///  Create the case's fixed-PATH child environment.
///  `case_directory` is borrowed and the result owns every variable value.
/// Why:
///  Children read only the case's stand-ins,
///  home,
///  runtime and temporary folders and no session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: bin, HOME, XDG_RUNTIME_DIR, TMPDIR, LANG: 'C', LC_ALL: 'C', CHECK_GUEST_SNAPSHOT_SCHEDULE_STAND_IN_DIR: caseDir };
/// ```
pub fn case_environment(case_directory: &Path) -> Vec<(String, String)> {
    // What: `bin_text` is the case's stand-in folder text.
    // Why: PATH contains only that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(caseDirectory, 'bin');
    // ```
    let bin_text: String = case_directory.join("bin").to_string_lossy().into_owned();
    // What: `case_text` names the stand-in config folder.
    // Why: The stand-in reads its folder from one variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standInDirectory = caseDirectory;
    // ```
    let case_text: String = case_directory.to_string_lossy().into_owned();
    // What: Build the complete ordered environment map.
    // Why: The supervisor child gets exactly these variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ ['PATH', bin], ['HOME', ...], ... ];
    // ```
    return vec![
        (String::from("PATH"), bin_text),
        (
            String::from("HOME"),
            case_directory.join("home").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_RUNTIME_DIR"),
            case_directory
                .join("runtime")
                .to_string_lossy()
                .into_owned(),
        ),
        (
            String::from("TMPDIR"),
            case_directory.join("tmp").to_string_lossy().into_owned(),
        ),
        (String::from("LANG"), String::from("C")),
        (String::from("LC_ALL"), String::from("C")),
        (
            String::from("CHECK_GUEST_SNAPSHOT_SCHEDULE_STAND_IN_DIR"),
            case_text,
        ),
    ];
}

/// What:
///  Prepare the common folders and stand-ins one case needs.
/// Why:
///  Both corpus cases and CLI caller tests start from one disposable layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(home); mkdir(runtime); mkdir(tmp); installStandIns(caseDir);
/// ```
pub fn prepare_case_directories(case_directory: &Path) {
    // What: Create the home, runtime, temporary and bin folders.
    // Why: Every child runs with these disposable paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of ['home', 'runtime', 'tmp']) mkdir(join(caseDir, folder));
    // ```
    fs::create_dir_all(case_directory.join("home")).expect("the case home exists");
    make_owner_only_directory(case_directory.join("runtime").as_path());
    fs::create_dir_all(case_directory.join("tmp")).expect("the case temporary folder exists");
    install_stand_ins(case_directory);
}

/// What:
///  Materialize a tiny repository package root holding every snapshot entry.
///  `case_directory` is borrowed and the result owns the package root path.
/// Why:
///  `push_worktree_snapshot` copies every listed wrapper entry,
///  and the sample Rust and manifest fixture bytes must survive the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const crate of CRATE_ENTRIES) for (const name of crate.names) writeFile(join(root, crate.crateFolder, name), 'source\n');
/// ```
pub fn tiny_package_root(case_directory: &Path) -> PathBuf {
    // What: `root` is the disposable package folder below the case.
    // Why: Snapshot entry paths resolve from this root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(caseDirectory, 'package-root');
    // ```
    let root: PathBuf = case_directory.join("package-root");
    for crate_entry in CRATE_ENTRIES {
        for name in crate_entry.names {
            // What: `entry_path` is one listed snapshot input path.
            // Why: Every listed entry must exist for the copy to succeed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entryPath = join(root, crate.crateFolder, name);
            // ```
            let entry_path: PathBuf = root.join(crate_entry.crate_folder).join(name);
            if crate_entry.crate_folder == "git-policy/cli" && *name == "Cargo.toml" {
                // What: Write the material manifest bytes for the wrapper crate.
                // Why: The snapshot copy must preserve them unchanged.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeFile(entryPath, SAMPLE_MANIFEST);
                // ```
                fs::create_dir_all(root.join("git-policy/cli"))
                    .expect("the wrapper crate folder exists");
                fs::write(entry_path.as_path(), SAMPLE_MANIFEST.as_bytes())
                    .expect("the sample manifest is written");
            } else if crate_entry.crate_folder == "git-policy/cli" && *name == "src" {
                // What: Create the wrapper source folder with the material library.
                // Why: The snapshot copy must preserve a nested source file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // mkdir(entryPath); writeFile(join(entryPath, 'lib.rs'), SAMPLE_LIBRARY);
                // ```
                fs::create_dir_all(entry_path.as_path()).expect("the wrapper source folder exists");
                fs::write(entry_path.join("lib.rs"), SAMPLE_LIBRARY.as_bytes())
                    .expect("the sample library is written");
            } else {
                // What: Create one placeholder file for every other entry.
                // Why: Snapshot copying reads every listed entry.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // mkdir(dirname(entryPath)); writeFile(entryPath, 'source\n');
                // ```
                if let Some(parent) = entry_path.parent() {
                    fs::create_dir_all(parent).expect("the snapshot entry parent exists");
                }
                fs::write(entry_path.as_path(), b"source\n")
                    .expect("the placeholder snapshot entry is written");
            }
        }
    }
    return root;
}
