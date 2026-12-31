//! What:
//! End-to-end controls of `chromapm use`,
//! against disposable homes and stores.
//! Why:
//! The command switches the program a launcher starts,
//! and these controls hold that switch,
//! its undoing and its refusals at the built program's boundary.

use monochromatic_empty_home as _;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// Imports the writer of the program files the fixture starts.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

use through_a_child_process::write_program;

const DEMO_TOOL_ID: &str = "cargo:monochromatic-demo-tool";
const PAIR_TOOL_ID: &str = "cargo:monochromatic-pair";
const DEMO_TOOL_DIR: &str = "cargo-monochromatic-demo-tool";
const DEMO_PROGRAM: &str = "demo-tool";
const VERSION: &str = "1.0.0";
const INNER_DIR: &str = "monochromatic-demo-tool-1.0.0-x86_64-unknown-linux-gnu";
const RELEASED_RECORD: &str = ".chromapm-released-demo-tool";
const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const RELEASED_SAYS: &str = "demo-tool 1.0.0 released";
const BUILD_SAYS: &str = "demo-tool 9.9.9 build";
const TASK_TABLE: &str = "empty-process-table";
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The plan with the published demo tool and a tool declaring two programs.
fn a_plan() -> String {
    return format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"{DEMO_TOOL_ID}\": {{ \"request\": \"github:Aquaticats/Monochromatic@latest\", \"route\": \"archive\", \"bins\": [\"{DEMO_PROGRAM}\"], \"options\": {{ \"tagPrefix\": \"monochromatic-demo-tool-v\" }} }},\n    \"{PAIR_TOOL_ID}\": {{ \"request\": \"github:Aquaticats/Monochromatic@latest\", \"route\": \"archive\", \"bins\": [\"pair-a\", \"pair-b\"], \"options\": {{ \"tagPrefix\": \"monochromatic-pair-v\" }} }}\n  }}\n}}\n"
    );
}

/// The lock with the same two rows and a digest this tool wrote.
fn a_lock() -> String {
    let rows: Vec<String> = [
        (
            DEMO_TOOL_ID,
            format!("[\"{DEMO_PROGRAM}\"]"),
            "monochromatic-demo-tool-v",
        ),
        (
            PAIR_TOOL_ID,
            "[\"pair-a\", \"pair-b\"]".to_string(),
            "monochromatic-pair-v",
        ),
    ]
    .iter()
    .map(|(id, bins, tag)| {
        return format!(
            "    \"{id}\": {{ \"request\": \"github:Aquaticats/Monochromatic@latest\", \"version\": \"{VERSION}\", \"route\": \"archive\", \"bins\": {bins}, \"env\": {{}}, \"options\": {{ \"tagPrefix\": \"{tag}\" }}, \"artifacts\": {{ \"linux-x64\": {{ \"url\": \"https://example.invalid/demo.tar.gz\", \"sha256\": \"{SHA}\" }} }} }}"
        );
    })
    .collect();
    let unsigned: String = format!(
        "{{\n  \"schemaVersion\": 1,\n  \"generatedFrom\": \"chromapm.plan.jsonc\",\n  \"tools\": {{\n{}\n  }}\n}}\n",
        rows.join(",\n")
    );
    let parsed = chromapm::toolchain::lock::parse_lock(
        chromapm::toolchain::scope::ScopeKind::Repo,
        &unsigned,
        "the fixture lock",
    )
    .expect("the fixture lock parses");
    return chromapm::toolchain::lock::render_lock(&parsed.lock);
}

/// A script that names its own version and prints which program ran.
fn a_program(
    says: &str,
    label: &str,
) -> String {
    return format!(
        "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo \"{says}\"; exit 0; fi\necho \"{label}:$*\"\n"
    );
}

struct Fixture {
    directory: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        for under in ["home", "data", "config", "work", TASK_TABLE] {
            fs::create_dir_all(directory.path().join(under)).expect("make fixture folders");
        }
        let fixture = Fixture {
            directory,
        };
        fs::write(fixture.work().join("chromapm.plan.jsonc"), a_plan()).expect("write the plan");
        fs::write(fixture.work().join("chromapm.lock.json"), a_lock()).expect("write the lock");
        Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(fixture.work())
            .status()
            .expect("make the work folder a repository");
        fixture.plant_installed_tool();
        fixture.plant_installed_pair();
        return fixture;
    }

    fn plant_installed_tool(&self) {
        let inner = self.version_dir().join(INNER_DIR);
        write_program(
            &inner.join(DEMO_PROGRAM),
            a_program(RELEASED_SAYS, "released").as_bytes(),
        );
        symlink(
            Path::new(INNER_DIR).join(DEMO_PROGRAM),
            self.version_dir().join(DEMO_PROGRAM),
        )
        .expect("link the stable program");
        fs::write(
            self.version_dir().join(RELEASED_RECORD),
            format!("{INNER_DIR}/{DEMO_PROGRAM}\n"),
        )
        .expect("record the released program");
        fs::write(
            self.version_dir().join(".chromapm-installed"),
            format!("{DEMO_TOOL_ID} {VERSION} sha256:{SHA}\n"),
        )
        .expect("mark installed");
        fs::write(
            self.version_dir().join(".chromapm-programs"),
            format!("{DEMO_PROGRAM}\n"),
        )
        .expect("record programs");
        fs::create_dir_all(self.tool_dir()).expect("make the tool folder");
        symlink(VERSION, self.tool_dir().join("current")).expect("link current");
    }

    fn plant_installed_pair(&self) {
        let version_dir = self
            .data()
            .join("monochromatic-dev")
            .join("toolchain")
            .join("cargo-monochromatic-pair")
            .join(VERSION);
        let inner_dir = "monochromatic-pair-1.0.0-x86_64-unknown-linux-gnu";
        for program in ["pair-a", "pair-b"] {
            write_program(
                &version_dir.join(inner_dir).join(program),
                a_program("pair 1.0.0", program).as_bytes(),
            );
            symlink(
                Path::new(inner_dir).join(program),
                version_dir.join(program),
            )
            .expect("link the pair program");
        }
        fs::write(
            version_dir.join(".chromapm-installed"),
            format!("{PAIR_TOOL_ID} {VERSION} sha256:{SHA}\n"),
        )
        .expect("mark the pair installed");
        fs::write(version_dir.join(".chromapm-programs"), "pair-a\npair-b\n")
            .expect("record the pair programs");
        symlink(
            VERSION,
            version_dir
                .parent()
                .expect("the pair folder")
                .join("current"),
        )
        .expect("link the pair current");
    }

    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    fn data(&self) -> PathBuf {
        return self.directory.path().join("data");
    }

    fn tool_dir(&self) -> PathBuf {
        return self
            .data()
            .join("monochromatic-dev")
            .join("toolchain")
            .join(DEMO_TOOL_DIR);
    }

    fn version_dir(&self) -> PathBuf {
        return self.tool_dir().join(VERSION);
    }

    fn stable_link(&self) -> PathBuf {
        return self.version_dir().join(DEMO_PROGRAM);
    }

    fn released_record(&self) -> PathBuf {
        return self.version_dir().join(RELEASED_RECORD);
    }

    fn build_folders(&self) -> Vec<String> {
        return fs::read_dir(self.version_dir())
            .expect("read the version folder")
            .flatten()
            .filter_map(|entry| return entry.file_name().into_string().ok())
            .filter(|name| return name.starts_with("demo-tool-1.0.0-built-"))
            .collect();
    }

    fn released_file(&self) -> PathBuf {
        return self.version_dir().join(INNER_DIR).join(DEMO_PROGRAM);
    }

    fn current_program(&self) -> PathBuf {
        return self.tool_dir().join("current").join(DEMO_PROGRAM);
    }

    fn build_script(
        &self,
        name: &str,
    ) -> PathBuf {
        let path: PathBuf = self.directory.path().join("builds").join(name);
        write_program(&path, a_program(BUILD_SAYS, "build").as_bytes());
        return path;
    }

    fn run(
        &self,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(self.work())
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("XDG_DATA_HOME", self.data())
            .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
            .env("PATH", "/usr/bin:/bin")
            .env(
                A_TABLE_A_CONTROL_NAMES,
                self.directory.path().join(TASK_TABLE),
            )
            .output()
            .expect("run chromapm");
    }

    fn run_current(
        &self,
        arguments: &[&str],
    ) -> Output {
        return Command::new(self.current_program())
            .args(arguments)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("run the current program");
    }
}

fn text(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_program_switches_what_the_current_program_is_and_the_released_file_stays() {
    let fixture = Fixture::new();
    let build = fixture.build_script("demo-build");
    let before_lock = fs::read(fixture.work().join("chromapm.lock.json")).expect("read lock");
    let before_released = fs::read(fixture.released_file()).expect("read released");

    let switched = fixture.run(&[
        "use",
        DEMO_TOOL_ID,
        "--program",
        build.to_str().expect("a path as text"),
    ]);
    assert_eq!(switched.status.code(), Some(0), "{}", text(&switched));
    assert_eq!(
        fs::read(fixture.work().join("chromapm.lock.json")).expect("lock"),
        before_lock
    );
    assert_eq!(
        fs::read(fixture.released_file()).expect("released"),
        before_released
    );
    let link_target = fs::read_link(fixture.stable_link()).expect("the link");
    assert!(
        link_target.is_relative(),
        "the link names the build by a relative path: {}",
        link_target.display()
    );
    let build_folder = link_target
        .parent()
        .expect("the build folder")
        .to_string_lossy()
        .to_string();
    assert!(
        build_folder.starts_with("demo-tool-1.0.0-built-"),
        "{build_folder}"
    );
    let built_part = build_folder.trim_start_matches("demo-tool-1.0.0-built-");
    let built_seconds = built_part.split('-').next().unwrap_or("");
    assert!(
        !built_seconds.is_empty()
            && built_seconds
                .bytes()
                .all(|byte| return byte.is_ascii_digit()),
        "the folder names the moment in seconds: {build_folder}"
    );
    let copied = fixture.version_dir().join(&link_target);
    assert!(copied.is_file(), "{}", copied.display());
    let started = fixture.run_current(&["one"]);
    assert_eq!(started.status.code(), Some(0), "{}", text(&started));
    assert!(text(&started).contains("build:one"), "{}", text(&started));
    let listed = fixture.run(&["list"]);
    let report = text(&listed);
    assert!(report.contains("runs a build"), "{report}");
    assert!(report.contains(BUILD_SAYS), "{report}");

    let undone = fixture.run(&["use", DEMO_TOOL_ID, "--released"]);
    assert_eq!(undone.status.code(), Some(0), "{}", text(&undone));
    let back = fixture.run_current(&["two"]);
    assert!(text(&back).contains("released:two"), "{}", text(&back));
    let listed_again = fixture.run(&["list"]);
    assert!(
        !text(&listed_again).contains("runs a build"),
        "{}",
        text(&listed_again)
    );
    assert_eq!(
        fs::read(fixture.released_file()).expect("released"),
        before_released
    );
}

#[test]
fn a_tool_with_several_programs_is_one_line_and_changes_nothing() {
    let fixture = Fixture::new();
    let build = fixture.build_script("demo-build");
    let before = fs::read_link(fixture.stable_link()).expect("the link");
    let out = fixture.run(&[
        "use",
        PAIR_TOOL_ID,
        "--program",
        build.to_str().expect("a path as text"),
    ]);
    assert_ne!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("pair-b"), "{stderr}");
    assert_eq!(
        fs::read_link(fixture.stable_link()).expect("the link"),
        before
    );
}

#[test]
fn a_tool_the_lock_does_not_name_is_one_line_and_changes_nothing() {
    let fixture = Fixture::new();
    let build = fixture.build_script("demo-build");
    let before = fs::read_link(fixture.stable_link()).expect("the link");
    let out = fixture.run(&[
        "use",
        "cargo:not-in-the-lock",
        "--program",
        build.to_str().expect("a path as text"),
    ]);
    assert_ne!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("not-in-the-lock"), "{stderr}");
    assert_eq!(
        fs::read_link(fixture.stable_link()).expect("the link"),
        before
    );
}

#[test]
fn a_file_that_is_no_program_for_this_machine_is_one_line_and_changes_nothing() {
    let fixture = Fixture::new();
    let not_a_program = fixture.directory.path().join("notes.txt");
    fs::write(&not_a_program, "just words\n").expect("write text");
    let before = fs::read_link(fixture.stable_link()).expect("the link");
    let out = fixture.run(&[
        "use",
        DEMO_TOOL_ID,
        "--program",
        not_a_program.to_str().expect("a path as text"),
    ]);
    assert_ne!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("notes.txt"), "{stderr}");
    assert!(
        stderr.contains("Exec format error"),
        "the refusal carries the system's own words: {stderr}"
    );
    assert_eq!(
        fs::read_link(fixture.stable_link()).expect("the link"),
        before
    );
    assert!(
        fixture.build_folders().is_empty(),
        "the copy folder is removed when the system cannot start it: {:?}",
        fixture.build_folders()
    );
}

#[test]
fn a_hand_placed_build_with_no_released_record_is_one_line_and_changes_nothing() {
    let fixture = Fixture::new();
    let hand_placed = fixture
        .version_dir()
        .join("demo-tool-1.0.0-from-main-3bf552cc49b");
    write_program(
        &hand_placed.join(DEMO_PROGRAM),
        a_program("hand placed build", "hand").as_bytes(),
    );
    fs::remove_file(fixture.stable_link()).expect("replace the stable link");
    symlink(
        Path::new("demo-tool-1.0.0-from-main-3bf552cc49b").join(DEMO_PROGRAM),
        fixture.stable_link(),
    )
    .expect("point the link at the hand-placed build");
    fs::remove_file(fixture.released_record()).expect("delete the install's released record");
    let build = fixture.build_script("demo-build");
    let before = fs::read_link(fixture.stable_link()).expect("the link");
    let out = fixture.run(&[
        "use",
        DEMO_TOOL_ID,
        "--program",
        build.to_str().expect("a path as text"),
    ]);
    assert_ne!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("released"), "{stderr}");
    assert_eq!(
        fs::read_link(fixture.stable_link()).expect("the link"),
        before,
        "the link the hand-placed build pointed at is left alone"
    );
    assert!(fixture.build_folders().is_empty(), "no new copy was kept");
    let undone = fixture.run(&["use", DEMO_TOOL_ID, "--released"]);
    assert_ne!(undone.status.code(), Some(0));
    let undone_stderr = String::from_utf8_lossy(&undone.stderr);
    assert_eq!(undone_stderr.lines().count(), 1, "{undone_stderr}");
    assert_eq!(
        fs::read_link(fixture.stable_link()).expect("the link"),
        before,
        "--released does not lead back to the hand-placed build"
    );
}

#[test]
fn a_build_that_starts_and_ends_nonzero_for_version_still_switches() {
    let fixture = Fixture::new();
    let build = fixture.directory.path().join("builds").join("nonzero");
    write_program(
        &build,
        format!("#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo \"{BUILD_SAYS}\" >&2; exit 7; fi\necho build:$*\n").as_bytes(),
    );
    let switched = fixture.run(&[
        "use",
        DEMO_TOOL_ID,
        "--program",
        build.to_str().expect("a path as text"),
    ]);
    assert_eq!(switched.status.code(), Some(0), "{}", text(&switched));
    let listed = fixture.run(&["list"]);
    let report = text(&listed);
    assert!(report.contains("runs a build"), "{report}");
    assert!(report.contains(BUILD_SAYS), "{report}");
}

#[test]
fn a_frozen_install_leaves_the_switched_program_and_the_copied_build_is_chromapms_own() {
    let fixture = Fixture::new();
    let build = fixture.build_script("demo-build");
    let switched = fixture.run(&[
        "use",
        DEMO_TOOL_ID,
        "--program",
        build.to_str().expect("a path as text"),
    ]);
    assert_eq!(switched.status.code(), Some(0), "{}", text(&switched));
    let copy = fs::canonicalize(fixture.stable_link()).expect("the link resolves");
    assert!(
        copy.starts_with(fixture.version_dir()),
        "the build lies inside the tool's own version folder: {}",
        copy.display()
    );
    let folder = copy.parent().expect("the build folder");
    let folder_name = folder
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("")
        .to_string();
    assert!(
        folder_name.starts_with("demo-tool-1.0.0-built-"),
        "{folder_name}"
    );
    fs::remove_file(&build).expect("clean the build folder");
    let installed = fixture.run(&["install", "--frozen-lockfile"]);
    assert_eq!(installed.status.code(), Some(0), "{}", text(&installed));
    let started = fixture.run_current(&["after"]);
    assert!(text(&started).contains("build:after"), "{}", text(&started));
    assert!(
        copy.exists(),
        "the copied build stays inside the version folder"
    );
}
