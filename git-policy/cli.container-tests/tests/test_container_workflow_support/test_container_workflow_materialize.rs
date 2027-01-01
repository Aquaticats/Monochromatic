//! What:
//!  Materializing the committed repository template and installing the native
//!  stand-in links for one disposable replay.
//! Why:
//!  Tests must never read or write the real checkout's image store,
//!  Cargo cache or scratch directories,
//!  and only `.fixture` files carry sample source bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cp fixture tree -> case root, stripping .fixture; symlink fake programs into fake-bin
//! ```

/// Import filesystem operations for fixture tree setup.
use std::fs;
/// Import executable permission bits for toolchain programs.
use std::os::unix::fs::PermissionsExt;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the fixture directory lookup.
use crate::test_container_workflow_fixtures::fixture_directory;

/// Programs the local `PATH` must hold for one replay run.
pub const STANDIN_PROGRAMS: [&str; 4] = ["podman", "cargo", "rustup", "node"];
/// Programs a whole Clippy toolchain sysroot must hold.
pub const TOOLCHAIN_PROGRAMS: [&str; 5] =
    ["cargo", "cargo-clippy", "clippy-driver", "rustc", "rustdoc"];

/// Recursively materialize the template,
/// stripping one `.fixture` suffix.
pub fn copy_template_directory(
    source: &Path,
    target: &Path,
) {
    fs::create_dir_all(target).expect("materialized directory exists");
    let entries = fs::read_dir(source).expect("template directory reads");
    for entry_result in entries {
        let entry = entry_result.expect("template entry reads");
        let from = entry.path();
        let file_type = entry.file_type().expect("template entry type reads");
        let name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            copy_template_directory(from.as_path(), target.join(name.as_str()).as_path());
            continue;
        }
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        fs::copy(from.as_path(), target.join(target_name.as_str()).as_path())
            .expect("template file copies");
    }
}

/// Materialize the minimal repository fixture tree under one case root.
pub fn materialize_repository(root: &Path) {
    let template: PathBuf = fixture_directory().join("inputs/repository");
    copy_template_directory(template.as_path(), root);
    crate::recorded_wrapper_crates::declare_recorded_crates(&root.join("package"));
    let sample: PathBuf = root.join("package/chromapm/cli/tests/what_other_programs_read");
    fs::create_dir_all(sample.as_path()).expect("sample exchange folder exists");
    fs::write(sample.join("case.txt"), "sample exchange\n")
        .expect("sample exchange file is written");
    for relative in [
        "package/git-policy/cli/node_modules/.monochromatic",
        "home",
        "runtime",
        "state",
    ] {
        fs::create_dir_all(root.join(relative)).expect("fixture directory exists");
    }
    let toolchain_bin: PathBuf = root.join("fixture-toolchain/bin");
    fs::create_dir_all(toolchain_bin.as_path()).expect("toolchain bin exists");
    for program in TOOLCHAIN_PROGRAMS {
        let path: PathBuf = toolchain_bin.join(program);
        fs::write(path.as_path(), b"").expect("toolchain program file exists");
        let mut permissions = fs::metadata(path.as_path())
            .expect("toolchain program metadata reads")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path.as_path(), permissions).expect("toolchain program is executable");
    }
}

/// Validate and install the four stand-in links under one fake bin directory.
pub fn install_stand_ins(root: &Path) -> PathBuf {
    let bin_directory: PathBuf = root.join("fake-bin");
    fs::create_dir_all(bin_directory.as_path()).expect("fake bin exists");
    let helper = PathBuf::from(env!("CARGO_BIN_EXE_test_container_workflow_stand_in"));
    let helper_metadata = fs::metadata(helper.as_path()).expect("stand-in binary exists");
    assert!(
        helper_metadata.permissions().mode() & 0o111 != 0,
        "stand-in binary is executable"
    );
    for program in STANDIN_PROGRAMS {
        let link: PathBuf = bin_directory.join(program);
        std::os::unix::fs::symlink(helper.as_path(), link.as_path())
            .expect("stand-in link is created");
        let metadata = fs::metadata(link.as_path()).expect("stand-in link target exists");
        assert!(
            metadata.is_file() && metadata.permissions().mode() & 0o111 != 0,
            "stand-in program {program} is executable"
        );
    }
    return bin_directory;
}

/// Validate every stand-in path before any workflow child is started.
pub fn validate_local_environment(
    bin_directory: &Path,
    root: &Path,
) {
    let entries = fs::read_dir(bin_directory).expect("fake bin reads");
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.expect("fake bin entry reads");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let mut expected: Vec<String> = STANDIN_PROGRAMS
        .iter()
        .map(|name| return (*name).to_string())
        .collect();
    expected.sort();
    assert_eq!(names, expected, "fake bin holds only local stand-ins");
    for program in STANDIN_PROGRAMS {
        let path: PathBuf = bin_directory.join(program);
        let metadata = fs::metadata(path.as_path()).expect("stand-in path exists");
        assert!(metadata.is_file(), "stand-in {program} is a file");
        assert!(
            metadata.permissions().mode() & 0o111 != 0,
            "stand-in {program} is executable"
        );
    }
    let rustc: PathBuf = root.join("fixture-toolchain/bin/rustc");
    assert!(
        rustc.is_file(),
        "fixture rustc path exists before invocation"
    );
}
