//! What:
//!  Controls of what a filling leaves out before it clones:
//!  every `incremental` folder of a profile and every package folder of a local package,
//!  in a fixture workspace with registry libraries,
//!  a proc macro,
//!  a build script and a path package,
//!  built with a real Cargo and no network.
//! Why:
//!  The filling stays useful only while a build in the filled worktree compiles no registry library again,
//!  and stays cheap only while nothing it cannot use is cloned:
//!  the first is read from Cargo's own output,
//!  the second is counted in the clones the filling asks for,
//!  never in seconds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const asked = await fill(entry, countingCopy);
//! expect(asked).toEqual(sourceFiles.filter((file) => !leftOut(file)));
//! expect(compiledIn(newWorktree)).toEqual(['beside', 'own']);
//! ```

use super::*;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_placing::CopyFileFailure;
/// The sorted set the compiled package names are compared as.
use std::collections::BTreeSet;
/// The lock the recorded clones are kept behind,
/// because a filling copies on a thread of the blocking pool.
use std::sync::Mutex;

/// The source of every clone any control of this file asked for.
/// Why:
///  The copy a filling is handed is a plain function,
///  so it has nowhere but a static to write,
///  and each control reads only the paths below its own fixture.
static ASKED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The path package of the fixture,
/// which the workspace uses from outside itself.
const BESIDE: &str = "beside";

/// The registry library of the fixture.
const LIBRARY: &str = "registry_library";

/// The registry proc macro of the fixture.
const PROC_MACRO: &str = "registry_macro";

/// The registry library of the fixture that has a build script.
const WITH_A_BUILD_SCRIPT: &str = "registry_with_a_build_script";

/// The profile of another name the fixture declares.
const OTHER_PROFILE: &str = "mine";

/// The program's own copy,
/// after its source is noted.
fn a_counting_copy(
    from: &Path,
    to: &Path,
) -> Result<(), CopyFileFailure> {
    ASKED
        .lock()
        .expect("the list of clones")
        .push(from.to_path_buf());
    return (the_programs_copy())(from, to);
}

/// The sources below `folder` that clones were asked for.
fn asked_below(folder: &Path) -> BTreeSet<PathBuf> {
    return ASKED
        .lock()
        .expect("the list of clones")
        .iter()
        .filter(|path| return path.starts_with(folder))
        .cloned()
        .collect();
}

/// Every regular file below `folder`.
fn files_below(folder: &Path) -> BTreeSet<PathBuf> {
    return entries_named(folder, "")
        .into_iter()
        .filter(|path| {
            return std::fs::symlink_metadata(path).is_ok_and(|found| return found.is_file());
        })
        .collect();
}

/// The bounds one filling of these controls runs under,
/// with the counting copy.
fn counting_fill(cargo: PathBuf) -> Fill {
    let mut fill: Fill = fill_of_nowhere();
    fill.cargo = cargo;
    fill.limits.window = A_CARGO_RUN_IS_GIVEN_UP_AT;
    fill.limits.ceiling = A_CARGO_RUN_IS_GIVEN_UP_AT;
    fill.copy = a_counting_copy;
    return fill;
}

/// One checkout of the fixture below `checkout`:
///  the workspace and the path package beside it,
///  both reading the registry from `vendor`.
fn a_checkout(
    checkout: &Path,
    vendor: &Path,
) -> PathBuf {
    let workspace: PathBuf = checkout.join("ws");
    let beside: PathBuf = checkout.join(BESIDE);
    std::fs::create_dir_all(workspace.join("src")).expect("the workspace");
    std::fs::create_dir_all(beside.join("src")).expect("the path package");
    std::fs::write(
        beside.join("Cargo.toml"),
        format!("[package]\nname = \"{BESIDE}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    )
    .expect("the path package's manifest");
    std::fs::write(beside.join("src/lib.rs"), "pub fn beside() {}\n").expect("its source");
    std::fs::write(
        workspace.join("Cargo.toml"),
        format!(
            "[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"{MEMBER}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\nextra = []\n\n[profile.{OTHER_PROFILE}]\ninherits = \"dev\"\n\n[dependencies]\n{BESIDE} = {{ path = \"../{BESIDE}\" }}\n{LIBRARY} = \"0.1.0\"\n{PROC_MACRO} = \"0.1.0\"\n{WITH_A_BUILD_SCRIPT} = \"0.1.0\"\n"
        ),
    )
    .expect("the workspace manifest");
    std::fs::write(
        workspace.join("src/lib.rs"),
        format!(
            "{PROC_MACRO}::nothing!();\npub fn {MEMBER}() -> u8 {{ {BESIDE}::beside(); {LIBRARY}::one() + {WITH_A_BUILD_SCRIPT}::two() }}\n"
        ),
    )
    .expect("the workspace source");
    read_the_registry_from(workspace.as_path(), vendor);
    return workspace;
}

/// The stand-in registry of the fixture.
fn a_registry(vendor: &Path) {
    a_vendored_library(vendor, LIBRARY, "", "pub fn one() -> u8 { 1 }\n");
    a_vendored_library(
        vendor,
        PROC_MACRO,
        "[lib]\nproc-macro = true\n",
        "extern crate proc_macro;\n#[proc_macro]\npub fn nothing(_: proc_macro::TokenStream) -> proc_macro::TokenStream { proc_macro::TokenStream::new() }\n",
    );
    a_vendored_library(
        vendor,
        WITH_A_BUILD_SCRIPT,
        "build = \"build.rs\"\n",
        "pub fn two() -> u8 { 2 }\n",
    );
    std::fs::write(
        vendor.join(WITH_A_BUILD_SCRIPT).join("build.rs"),
        "fn main() {}\n",
    )
    .expect("the build script");
}

/// One `cargo build` of the fixture,
/// with its output.
/// Why:
///  `-v` makes Cargo say `Fresh` for what it reuses beside `Compiling` for what it builds.
fn a_build(
    cargo: &Path,
    workspace: &Path,
    cargo_home: &Path,
    build: &Path,
    target: &Path,
    extra: &[&str],
) -> String {
    let mut command: std::process::Command = std::process::Command::new(cargo);
    command
        .args(["build", "--offline", "-v"])
        .args(extra)
        .current_dir(workspace)
        .env("CARGO_HOME", cargo_home.as_os_str())
        .env(BUILD_DIRECTORY_VARIABLE, build.as_os_str())
        .env(TARGET_DIRECTORY_VARIABLE, target.as_os_str())
        .env("CARGO_INCREMENTAL", "1");
    let built: std::process::Output =
        output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT)
            .expect("cargo answers within the bound");
    let said: String = String::from_utf8_lossy(built.stderr.as_slice()).into_owned();
    assert!(built.status.success(), "the fixture builds: {said}");
    return said;
}

/// The packages Cargo's output names after `word`.
fn named_after(
    said: &str,
    word: &str,
) -> BTreeSet<String> {
    return said
        .lines()
        .filter_map(|line| return line.trim_start().strip_prefix(word))
        .filter_map(|rest| return rest.split_whitespace().next())
        .map(str::to_owned)
        .collect();
}

/// The triple this machine builds for.
fn the_host_triple() -> String {
    let environment: RepairEnvironment = the_environment_of_this_process();
    let rustc: PathBuf = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_finding_the_program::find_program(
        "rustc",
        environment.path(),
        &environment.start_directory,
    )
    .expect("this control needs rustc on the search path");
    let mut command: std::process::Command = std::process::Command::new(rustc);
    command.arg("-vV");
    let answered: std::process::Output =
        output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT).expect("rustc answers");
    return String::from_utf8_lossy(answered.stdout.as_slice())
        .lines()
        .find_map(|line| return line.strip_prefix("host: "))
        .expect("rustc names its host")
        .to_owned();
}

/// What:
///  A filled worktree at another path compiles only its member and its path package,
///  and the filling asked no clone of an `incremental` folder or of a unit of either,
///  in every profile folder:
///  `debug`,
///  a profile of another name,
///  and that profile below a target triple.
/// Why:
///  Both halves of the filter's promise,
///  end to end.
#[test]
fn a_filled_worktree_compiles_no_registry_library_and_nothing_of_local_packages_was_cloned() {
    let root: PathBuf = fixture("prewarm-leaves-out");
    let vendor: PathBuf = root.join(VENDOR_FOLDER);
    a_registry(vendor.as_path());
    let main: PathBuf = a_checkout(root.join("main").as_path(), vendor.as_path());
    let cargo: PathBuf = cargo_on_the_search_path();
    let cargo_home: PathBuf = a_cargo_home_that_holds_no_registry(root.as_path());
    let source: PathBuf = root.join("source-build");
    let triple: String = the_host_triple();
    let builds: [Vec<&str>; 3] = [
        Vec::new(),
        vec!["--profile", OTHER_PROFILE],
        vec!["--profile", OTHER_PROFILE, "--target", triple.as_str()],
    ];
    // What: each profile is built twice, once with a feature, so the member has a second, older unit beside its last one.
    // Why:  old units of a local package are what fills the real source folders.
    for extra in &builds {
        for feature in [&["--features", "extra"][..], &[]] {
            let mut arguments: Vec<&str> = extra.clone();
            arguments.extend_from_slice(feature);
            a_build(
                cargo.as_path(),
                main.as_path(),
                cargo_home.as_path(),
                source.as_path(),
                root.join("source-target").as_path(),
                arguments.as_slice(),
            );
        }
    }
    let profiles: [String; 3] = [
        String::from("debug"),
        String::from(OTHER_PROFILE),
        format!("{triple}/{OTHER_PROFILE}"),
    ];
    let new: PathBuf = a_checkout(root.join("new").as_path(), vendor.as_path());
    std::fs::copy(main.join("Cargo.lock"), new.join("Cargo.lock")).expect("the checked-out lock");
    let destination: PathBuf = root.join("new-build");
    let entry: PrewarmEntry = PrewarmEntry {
        root: new.clone(),
        from: Some(source.clone()),
        to: destination.clone(),
        members: vec![String::from(MEMBER)],
        staged_in: None,
    };
    let filled: Filled =
        fill_one_in_a_control(&counting_fill(cargo.clone()), &entry).expect("the copy is filled");
    assert_eq!(filled, Filled::Published);

    let mut unusable: Vec<PathBuf> = Vec::new();
    for profile in &profiles {
        for folder in [
            String::from("incremental"),
            format!("build/{MEMBER}"),
            format!("build/{BESIDE}"),
        ] {
            let path: PathBuf = source.join(profile).join(folder);
            // The host's own profile folder of a `--target` build holds no unit of a library built for the triple.
            if path.exists() {
                unusable.push(path);
            }
        }
        assert!(
            source.join(profile).join("incremental").exists()
                && source.join(profile).join("build").join(MEMBER).exists(),
            "the fixture has what the filling must leave out in {profile}"
        );
    }
    let in_the_source: BTreeSet<PathBuf> = files_below(source.as_path());
    let usable: BTreeSet<PathBuf> = in_the_source
        .iter()
        .filter(|file| {
            return !unusable
                .iter()
                .any(|folder| return file.starts_with(folder));
        })
        .cloned()
        .collect();
    let asked: BTreeSet<PathBuf> = asked_below(source.as_path());
    let published: usize = files_below(destination.as_path()).len();
    println!(
        "a filling of the fixture: {} files in the source, {} clones asked, {} entries removed by the clean",
        in_the_source.len(),
        asked.len(),
        asked.len().saturating_sub(published)
    );
    assert!(
        usable.len() < in_the_source.len(),
        "there is something to leave out"
    );
    assert_eq!(
        asked, usable,
        "exactly the files a build there can use are cloned"
    );
    assert_eq!(
        published,
        asked.len(),
        "and the clean finds nothing left to remove"
    );

    for extra in &builds {
        let said: String = a_build(
            cargo.as_path(),
            new.as_path(),
            cargo_home.as_path(),
            destination.as_path(),
            root.join("new-target").as_path(),
            extra.as_slice(),
        );
        assert_eq!(
            named_after(said.as_str(), "Compiling "),
            BTreeSet::from([String::from(BESIDE), String::from(MEMBER)]),
            "only the local packages are compiled ({extra:?}): {said}"
        );
        for reused in [LIBRARY, PROC_MACRO, WITH_A_BUILD_SCRIPT] {
            assert!(
                named_after(said.as_str(), "Fresh ").contains(reused),
                "{reused} is reused ({extra:?}): {said}"
            );
        }
    }
    remove(root.as_path());
}

/// What:
///  When Cargo cannot say which packages are used by path,
///  the members the record names are still left out,
///  and the filling goes on.
/// Why:
///  A stale lock refuses that question,
///  and several locks of this repository are stale at times.
#[test]
fn a_question_cargo_refuses_still_leaves_the_members_out() {
    let root: PathBuf = fixture("prewarm-leaves-members-out");
    let entry: PrewarmEntry = PrewarmEntry {
        members: vec![String::from(MEMBER)],
        ..entry_of(root.as_path())
    };
    std::fs::create_dir_all(entry.root.as_path()).expect("the workspace");
    let source: &Path = entry.from.as_deref().expect("the source's build directory");
    let member_unit: PathBuf = source.join("debug/build").join(MEMBER).join("hash/unit");
    let other_unit: PathBuf = source.join("debug/build").join(BESIDE).join("hash/unit");
    let incremental: PathBuf = source.join("debug/incremental/state");
    let lock: PathBuf = source.join("debug/.cargo-build-lock");
    for file in [&member_unit, &other_unit, &incremental, &lock] {
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
        std::fs::write(file, b"state").expect("the file");
    }
    let program: PathBuf = root.join("cargo-that-refuses-the-question");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        b"#!/bin/sh\nif [ \"$1\" = metadata ]; then exit 101; fi\nexit 0\n",
    );
    let filled: Filled =
        fill_one_in_a_control(&counting_fill(program), &entry).expect("the copy is filled");
    assert_eq!(filled, Filled::Published);
    assert_eq!(asked_below(source), BTreeSet::from([other_unit, lock]));
    remove(root.as_path());
}

/// What:
///  Building the source again after a changed source file adds no entries to a filling,
///  however many times it happens.
/// Why:
///  A filling copies only the newest usable unit of each package,
///  and none of the local package or incremental state that a changed source file rewrites;
///  this bound keeps a future filter from copying that state again.
#[test]
fn a_filling_stays_the_same_size_when_the_source_is_built_ten_times_after_a_changed_source_file() {
    let root: PathBuf = fixture("prewarm-stays-small");
    let vendor: PathBuf = root.join(VENDOR_FOLDER);
    a_registry(vendor.as_path());
    let main: PathBuf = a_checkout(root.join("main").as_path(), vendor.as_path());
    let cargo: PathBuf = cargo_on_the_search_path();
    let cargo_home: PathBuf = a_cargo_home_that_holds_no_registry(root.as_path());
    let source: PathBuf = root.join("source-build");
    a_build(
        cargo.as_path(),
        main.as_path(),
        cargo_home.as_path(),
        source.as_path(),
        root.join("source-target").as_path(),
        &[],
    );
    let first_new: PathBuf = a_checkout(root.join("new-one").as_path(), vendor.as_path());
    std::fs::copy(main.join("Cargo.lock"), first_new.join("Cargo.lock"))
        .expect("the checked-out lock");
    let first_entry: PrewarmEntry = PrewarmEntry {
        root: first_new.clone(),
        from: Some(source.clone()),
        to: root.join("new-one-build"),
        members: vec![String::from(MEMBER)],
        staged_in: None,
    };
    let _first: Filled = fill_one_in_a_control(&counting_fill(cargo.clone()), &first_entry)
        .expect("the first copy is filled");
    let first_entries: usize = files_below(first_entry.to.as_path()).len();
    let source_before: usize = files_below(source.as_path()).len();
    for step in 0..10 {
        std::fs::write(
            main.join("src/lib.rs"),
            format!(
                "{PROC_MACRO}::nothing!();\npub fn {MEMBER}() -> u8 {{ {BESIDE}::beside(); {LIBRARY}::one() + {WITH_A_BUILD_SCRIPT}::two() + {step} }}\n"
            ),
        )
        .expect("a changed source file");
        a_build(
            cargo.as_path(),
            main.as_path(),
            cargo_home.as_path(),
            source.as_path(),
            root.join("source-target").as_path(),
            &[],
        );
    }
    let _source_before: usize = source_before;
    let second_new: PathBuf = a_checkout(root.join("new-ten").as_path(), vendor.as_path());
    std::fs::copy(main.join("Cargo.lock"), second_new.join("Cargo.lock"))
        .expect("the checked-out lock");
    let second_entry: PrewarmEntry = PrewarmEntry {
        root: second_new.clone(),
        from: Some(source.clone()),
        to: root.join("new-ten-build"),
        members: vec![String::from(MEMBER)],
        staged_in: None,
    };
    let _second: Filled = fill_one_in_a_control(&counting_fill(cargo.clone()), &second_entry)
        .expect("the later copy is filled");
    let second_entries: usize = files_below(second_entry.to.as_path()).len();
    assert_eq!(
        second_entries, first_entries,
        "a filling's entries stay the same after ten rebuilt source files"
    );
    remove(root.as_path());
}

/// What:
///  Create the workspace of the mode,
///  feature and build-script control.
/// Why:
///  The same workspace is built in the source and copied into the new worktree.
fn a_modes_control_workspace(
    checkout: &Path,
    vendor: &Path,
) {
    let workspace: PathBuf = checkout.join("ws");
    std::fs::create_dir_all(workspace.join("src")).expect("the workspace source");
    std::fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\".\"]\n\n[package]\nname = \"own\"\nversion = \"0.1.0\"\nedition = \"2024\"\nbuild = \"build.rs\"\n\n[dependencies]\nfeatured = { version = \"0.1.0\", features = [\"one\"] }\nplain = \"0.1.0\"\n\n[build-dependencies]\nfeatured = { version = \"0.1.0\", features = [\"two\"] }\nscript_used = \"0.1.0\"\n",
    )
    .expect("the workspace manifest");
    std::fs::write(
        workspace.join("src/lib.rs"),
        "pub fn own() -> u8 { featured::value() + plain::value() }\n",
    )
    .expect("the workspace source");
    std::fs::write(
        workspace.join("build.rs"),
        "fn main() { let _ = featured::value() + script_used::value(); }\n",
    )
    .expect("the build script");
    read_the_registry_from(workspace.as_path(), vendor);
}

/// Run one Cargo command in a fixture workspace with optional RUSTFLAGS,
/// and return its output.
fn a_cargo_control_run(
    cargo: &Path,
    workspace: &Path,
    cargo_home: &Path,
    build: &Path,
    target: &Path,
    arguments: &[&str],
    rustflags: Option<&str>,
) -> String {
    let mut command: std::process::Command = std::process::Command::new(cargo);
    command
        .args(arguments)
        .current_dir(workspace)
        .env("CARGO_HOME", cargo_home.as_os_str())
        .env(BUILD_DIRECTORY_VARIABLE, build.as_os_str())
        .env(TARGET_DIRECTORY_VARIABLE, target.as_os_str())
        .env("CARGO_INCREMENTAL", "1");
    if let Some(flags) = rustflags {
        command.env("RUSTFLAGS", flags);
    }
    let built: std::process::Output =
        output_of_within_bound(&mut command, A_CARGO_RUN_IS_GIVEN_UP_AT)
            .expect("cargo answers within the bound");
    let said: String = String::from_utf8_lossy(built.stderr.as_slice()).into_owned();
    assert!(built.status.success(), "the control command builds: {said}");
    return said;
}

/// How many lines of Cargo's output compile or check a registry package.
fn registry_compile_or_check_lines(said: &str) -> usize {
    return said
        .lines()
        .filter(|line| {
            let trimmed: &str = line.trim_start();
            let starts: bool =
                trimmed.starts_with("Compiling ") || trimmed.starts_with("Checking ");
            if !starts {
                return false;
            }
            return ["featured", "plain", "script_used"]
                .iter()
                .any(|name| return trimmed.contains(format!(" {name} v").as_str()));
        })
        .count();
}

/// What:
///  A filled worktree compiles or checks no registry package again for check,
///  clippy,
///  build and test,
///  across two feature sets,
///  a build-script dependency and two sets of RUSTFLAGS.
/// Why:
///  Cargo gives the same role names to units of different mode,
///  features and kind,
///  and the owner filled the build directory so no agent has to rebuild them.
#[test]
fn a_filled_copy_compiles_no_registry_package_for_check_clippy_build_and_test() {
    let root: PathBuf = fixture("prewarm-modes-features");
    let vendor: PathBuf = root.join(VENDOR_FOLDER);
    a_vendored_library(
        vendor.as_path(),
        "featured",
        "[features]\none = []\ntwo = []\n",
        "pub fn value() -> u8 { 1 }\n",
    );
    a_vendored_library(
        vendor.as_path(),
        "plain",
        "",
        "pub fn value() -> u8 { 2 }\n",
    );
    a_vendored_library(
        vendor.as_path(),
        "script_used",
        "",
        "pub fn value() -> u8 { 3 }\n",
    );
    let cargo: PathBuf = cargo_on_the_search_path();
    let cargo_home: PathBuf = a_cargo_home_that_holds_no_registry(root.as_path());
    let source: PathBuf = root.join("source-build");
    let main_checkout: PathBuf = root.join("main");
    a_modes_control_workspace(main_checkout.as_path(), vendor.as_path());
    let main: PathBuf = main_checkout.join("ws");
    let commands: [&[&str]; 4] = [
        &["check", "--offline", "-v"],
        &["clippy", "--offline", "-v", "--", "-D", "warnings"],
        &["build", "--offline", "-v"],
        &["test", "--offline", "-v"],
    ];
    for rustflags in [None, Some("--cfg=second_round")] {
        for arguments in commands {
            let _said: String = a_cargo_control_run(
                cargo.as_path(),
                main.as_path(),
                cargo_home.as_path(),
                source.as_path(),
                root.join("source-target").as_path(),
                arguments,
                rustflags,
            );
        }
    }
    let new_checkout: PathBuf = root.join("new");
    a_modes_control_workspace(new_checkout.as_path(), vendor.as_path());
    let new: PathBuf = new_checkout.join("ws");
    std::fs::copy(main.join("Cargo.lock"), new.join("Cargo.lock")).expect("the checked-out lock");
    let destination: PathBuf = root.join("new-build");
    let entry: PrewarmEntry = PrewarmEntry {
        root: new.clone(),
        from: Some(source.clone()),
        to: destination.clone(),
        members: vec![String::from("own")],
        staged_in: None,
    };
    let filled: Filled =
        fill_one_in_a_control(&counting_fill(cargo.clone()), &entry).expect("the copy is filled");
    assert_eq!(filled, Filled::Published);
    let mut registry_lines: usize = 0;
    for arguments in commands {
        let said: String = a_cargo_control_run(
            cargo.as_path(),
            new.as_path(),
            cargo_home.as_path(),
            destination.as_path(),
            root.join("new-target").as_path(),
            arguments,
            Some("--cfg=second_round"),
        );
        registry_lines += registry_compile_or_check_lines(said.as_str());
    }
    println!("REGISTRY_COMPILE_LINES={registry_lines}");
    assert_eq!(
        registry_lines, 0,
        "a filled copy compiles or checks no registry package again"
    );
    remove(root.as_path());
}
