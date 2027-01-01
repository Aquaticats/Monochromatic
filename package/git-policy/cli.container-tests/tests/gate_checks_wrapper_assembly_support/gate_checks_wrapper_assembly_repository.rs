//! What:
//!  The disposable minimal repository and inert stand-in installer for the gate assembly controls.
//! Why:
//!  The live wrapper reads the repository containerfiles,
//!  lock files,
//!  crate tree and programs;
//!  materializing them under a temporary folder keeps every run isolated.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // write the minimal repository tree and symlink the stand-in programs into fake-bin
//! ```

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use serde_json::Value;

use crate::fixture::{
    read_fixture_bytes,
    write_file,
};

/// The crates the wrapper snapshot copies,
/// in the recorded list order.
const WRAPPER_CRATES: [&str; 14] = [
    "git-policy/cli",
    "disposable-test-folders/core-rust",
    "jsonc-edit/core-rust",
    "catalog-specifier/core-rust",
    "dependent-version-bump-check/core-rust",
    "parallel-work-within-a-budget/core-rust",
    "starting-and-watching-programs/core-rust",
    "fix-packages-after-copying-a-folder/core-rust",
    "cargo-build-folder-copy/core-rust",
    "quoting-a-word-for-every-shell/core-rust",
    "forbidden-strings/cli",
    "forbidden-strings/core",
    "linter/monochromatic-lint",
    "zfs/request-to-openzfs-kernel-device",
];

/// The entries the wrapper snapshot copies for each crate.
fn crate_entries(crate_folder: &str) -> &'static [&'static str] {
    return match crate_folder {
        "git-policy/cli" => &[
            ".config",
            "Cargo.toml",
            "Cargo.lock",
            "README.md",
            "SPEC.md",
            "clippy.toml",
            "e2e",
            "layout-allow-list",
            "layout-placement",
            "src",
        ],
        "disposable-test-folders/core-rust" => &["Cargo.toml", "Cargo.lock", "README.md", "src"],
        "jsonc-edit/core-rust" | "catalog-specifier/core-rust" => {
            &["Cargo.toml", "Cargo.lock", "src", "fixtures"]
        }
        "forbidden-strings/cli" => &["Cargo.toml", "Cargo.lock", "build.rs", "src", "data"],
        _ => &["Cargo.toml", "Cargo.lock", "src"],
    };
}

/// Copy one committed input fixture into the disposable repository.
fn copy_input(
    name: &str,
    target: &Path,
) {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).expect("input parent folder is made");
    }
    let bytes: Vec<u8> = read_fixture_bytes(format!("inputs/{name}").as_str());
    fs::write(target, bytes.as_slice()).expect("input fixture is copied");
}

/// Materialize the minimal repository shape the gate reads and snapshots.
pub fn materialize_repository(
    root: &Path,
    sidecar_stale: bool,
) {
    for crate_folder in WRAPPER_CRATES {
        for entry in crate_entries(crate_folder) {
            let path: PathBuf = root.join("package").join(crate_folder).join(entry);
            let is_file: bool = entry.ends_with(".toml")
                || entry.ends_with(".lock")
                || entry.ends_with(".md")
                || *entry == "build.rs";
            if is_file {
                write_file(
                    path.as_path(),
                    format!("{entry} for fixture crate {crate_folder}\n").as_str(),
                );
            } else {
                fs::create_dir_all(path.as_path()).expect("crate entry folder exists");
            }
        }
        let crate_root: PathBuf = root.join("package").join(crate_folder);
        write_file(
            crate_root.join("src/lib.rs").as_path(),
            "pub fn fixture() {}\n",
        );
        if crate_folder == "git-policy/cli" {
            write_file(crate_root.join("src/main.rs").as_path(), "fn main() {}\n");
        }
    }
    crate::recorded_wrapper_crates::declare_recorded_crates(&root.join("package"));
    let package_dir: PathBuf = root.join("package/git-policy/cli");
    let sample: PathBuf = root.join("package/chromapm/cli/tests/what_other_programs_read");
    fs::create_dir_all(sample.as_path()).expect("sample exchange folder exists");
    write_file(
        sample.join("case.txt").as_path(),
        "sample exchange\n",
    );
    write_file(
        root.join("doc/planning/cli-git-source-layout-groups.json")
            .as_path(),
        "{}\n",
    );
    write_file(root.join("clippy.toml").as_path(), "doc = false\n");
    write_file(
        root.join("monochromatic-git-policy-cli.config.jsonc")
            .as_path(),
        "{}\n",
    );
    copy_input(
        "browserslist-data.lock.json",
        root.join("browserslist-data.lock.json").as_path(),
    );
    copy_input(
        "native-test-base.Containerfile",
        package_dir.join("native-test-base.Containerfile").as_path(),
    );
    copy_input(
        "concurrent-commits.Containerfile",
        package_dir
            .join("e2e/concurrent-commits.Containerfile")
            .as_path(),
    );
    copy_input(
        "browserslist-data-download.py",
        package_dir
            .join("native-test-base/browserslist-data-download.py")
            .as_path(),
    );
    write_file(
        root.join("package/test-harness/core-matrix/src/bin/cachyos-image.ts")
            .as_path(),
        "// fixture\n",
    );
    write_file(
        root.join("chromapm.lock.json").as_path(),
        "{\n  \"tools\": {\n    \"rust\": {\n      \"version\": \"nightly-fixture\"\n    }\n  }\n}\n",
    );
    for program in ["cargo", "cargo-clippy", "clippy-driver", "rustc", "rustdoc"] {
        let path: PathBuf = root.join("toolchains/nightly-fixture/bin").join(program);
        write_file(path.as_path(), "fixture executable\n");
        let mut permissions = fs::metadata(path.as_path())
            .expect("fixture program metadata reads")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path.as_path(), permissions).expect("fixture program is executable");
    }
    copy_input(
        "host-seccomp.json",
        root.join("host-seccomp.json").as_path(),
    );
    if sidecar_stale {
        let sidecar: PathBuf = root.join("package/git-policy/cli.checkside");
        write_file(
            sidecar.join("Cargo.toml").as_path(),
            "[package]\nname = \"checkside\"\n",
        );
        write_file(sidecar.join("Cargo.lock").as_path(), "version = 3\n");
    }
    fs::create_dir_all(root.join("home").as_path()).expect("home exists");
    fs::create_dir_all(root.join("runtime").as_path()).expect("runtime exists");
}

/// Install the native inert stand-in under every program name the gate starts.
pub fn install_stand_ins(root: &Path) {
    let fake_bin: PathBuf = root.join("fake-bin");
    fs::create_dir_all(fake_bin.as_path()).expect("fake-bin exists");
    let helper: &str = env!("CARGO_BIN_EXE_gate_live_wrapper_stand_in");
    for program in ["podman", "cargo", "rustup", "node", "systemd-run"] {
        let link: PathBuf = fake_bin.join(program);
        if link.exists() {
            fs::remove_file(link.as_path()).expect("old stand-in link removed");
        }
        std::os::unix::fs::symlink(helper, link.as_path()).expect("stand-in link is made");
    }
}

/// Write the scenario file,
/// adding the host profile path for this case root.
pub fn write_scenario(
    root: &Path,
    scenario: &Value,
) {
    let mut object = scenario
        .as_object()
        .expect("scenario is a JSON object")
        .clone();
    let profile_path: PathBuf = root.join("host-seccomp.json");
    object.insert(
        String::from("hostProfilePath"),
        Value::String(profile_path.to_string_lossy().into_owned()),
    );
    let text: String =
        serde_json::to_string(&Value::Object(object)).expect("scenario serializes as JSON");
    write_file(
        root.join("scenario.json").as_path(),
        format!("{text}\n").as_str(),
    );
}

/// Reset the state and call log files of one case.
pub fn reset_capture_files(root: &Path) {
    write_file(root.join("state.json").as_path(), "{}\n");
    write_file(root.join("calls.jsonl").as_path(), "");
}

/// Run the real check_wrapper executable in one disposable repository.
pub fn run_wrapper(
    root: &Path,
    arguments: &[String],
) -> std::process::Output {
    let package_dir: PathBuf = root.join("package/git-policy/cli");
    let fake_bin: PathBuf = root.join("fake-bin");
    let path_value: String = fake_bin.to_string_lossy().into_owned();
    return Command::new(env!("CARGO_BIN_EXE_check_wrapper"))
        .current_dir(package_dir.as_path())
        .env_clear()
        .env("PATH", path_value)
        .env("HOME", root.join("home"))
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .env("GATE_CAPTURE_ROOT", root)
        .env("GATE_CAPTURE_SCENARIO", root.join("scenario.json"))
        .env("GATE_CAPTURE_STATE", root.join("state.json"))
        .env("GATE_CAPTURE_CALL_LOG", root.join("calls.jsonl"))
        .env("CONTAINER_LIMIT_DISK_WEIGHT", "off")
        .args(arguments)
        .output()
        .expect("check_wrapper starts");
}
