//! What:
//! The controls of `chromapm leaves-out`:
//! the package and build state it names,
//! the paths it keeps at the wrapper's hand,
//! and the one line a missing manifest answers with.
//! Why:
//! The Git wrapper calls this command on the waiting path of every `git worktree add`,
//! so its answer must be the leave-out list and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = runChromapm(['leaves-out', '--folder', folder, '--tracked-paths', file]);
//! expect(answer.stdout.split('\0')).toEqual([...]);
//! ```

use monochromatic_empty_home as _;

/// What:
/// File operations for the fixture's files and folders.
/// Why:
/// Each control builds its own small checkout.
use std::fs;
/// What:
/// Borrowed and owned filesystem paths.
/// Why:
/// The fixture and the assertions join paths under one disposable folder.
use std::path::PathBuf;
/// What:
/// Runs the built binary as a caller does.
/// Why:
/// The command's contract is its output,
/// standard error and status.
use std::process::{
    Command,
    Output,
};

/// What:
/// One disposable folder holding a checkout and its tracked-paths file.
/// Why:
/// Every control needs the same two arguments and the same empty home.
struct Fixture {
    /// The root of this control's disposable tree.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// What:
    /// Makes a fixture with an empty checkout and an empty tracked-paths file.
    /// Why:
    /// The controls add only the files their claim is about.
    fn new() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
        fs::create_dir_all(directory.path().join("checkout")).expect("make checkout");
        fs::write(directory.path().join("tracked-paths"), b"").expect("write tracked paths");
        return Fixture {
            directory,
        };
    }

    /// What:
    /// The checkout folder the command reads.
    /// Why:
    /// Every path the answer names is relative to it.
    fn checkout(&self) -> PathBuf {
        return self.directory.path().join("checkout");
    }

    /// What:
    /// Writes a tracked-paths file holding the given NUL-separated paths.
    /// Why:
    /// The caller's list is how the command learns what Git tracks.
    fn track(
        &self,
        paths: &[&str],
    ) {
        let mut bytes: Vec<u8> = Vec::new();
        for path in paths {
            bytes.extend_from_slice(path.as_bytes());
            bytes.push(0);
        }
        fs::write(self.directory.path().join("tracked-paths"), bytes).expect("write tracked paths");
    }

    /// What:
    /// Writes a file and every folder above it inside the checkout.
    /// Why:
    /// A leave-out is judged by what stands where.
    fn write(
        &self,
        relative: &str,
        bytes: &[u8],
    ) {
        let path: PathBuf = self.checkout().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make parent folder");
        }
        fs::write(path, bytes).expect("write fixture file");
    }

    /// What:
    /// Makes a folder and every folder above it inside the checkout.
    /// Why:
    /// Some rules judge a folder that must hold no file.
    fn mkdir(
        &self,
        relative: &str,
    ) {
        fs::create_dir_all(self.checkout().join(relative)).expect("make fixture folder");
    }

    /// What:
    /// Runs `chromapm leaves-out` on the fixture.
    /// Why:
    /// All controls judge the command's own streams and status.
    fn leave_out(&self) -> Output {
        return self.leave_out_with(false);
    }

    /// Runs `chromapm leaves-out`,
    /// adding `--whole-build-folders` when `whole` is true.
    /// Why:
    /// The ordinary copy asks for whole Cargo build folders while a clone asks for their filtered parts.
    fn leave_out_with(
        &self,
        whole: bool,
    ) -> Output {
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .args([
                "leaves-out",
                "--folder",
                self.checkout().to_str().expect("utf-8 checkout path"),
                "--tracked-paths",
                self.directory
                    .path()
                    .join("tracked-paths")
                    .to_str()
                    .expect("utf-8 tracked paths path"),
            ]);
        if whole {
            command.arg("--whole-build-folders");
        }
        return command
            .current_dir(self.directory.path())
            .output()
            .expect("run chromapm leaves-out");
    }
}

/// What:
/// The NUL-separated paths one answer named.
/// Why:
/// The command's contract is that list,
/// and order does not carry meaning.
fn named_paths(output: &Output) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for part in output.stdout.split(|byte| return *byte == 0) {
        if part.is_empty() {
            continue;
        }
        found.push(String::from_utf8_lossy(part).into_owned());
    }
    found.sort();
    return found;
}

/// What:
/// The store,
/// cache and Cargo state a copy may leave out is named,
/// and another checkout's paths and tracked paths are not.
/// Why:
/// This is the command's whole answer for a checkout holding every rule's fixture.
#[test]
fn the_answer_lists_store_cache_and_cargo_leave_outs_and_skips_other_checkouts_and_tracked_paths() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "Cargo.lock",
        b"version = 4\n\n[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"registrylib\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"oldlib\"\nversion = \"0.5.0\"\n",
    );
    fixture.mkdir(".pnpm-store/v11");
    fixture.mkdir("package/x/.cache/typescript");
    fixture.mkdir("package/x/.gradle");
    fixture.mkdir("package/x/.kotlin");
    fixture.mkdir("package/x/.zig-cache");
    fixture.write(".cache/chromapm-bin/tool", b"kept");
    fixture.write("target/debug/.cargo-build-lock", b"");
    fixture.mkdir("target/debug/incremental/unit");
    fixture.mkdir("target/debug/zig-global-cache");
    fixture.mkdir("target/zig-global-cache");
    fixture.mkdir("target/debug/build/own/hash");
    fixture.mkdir("target/debug/build/gone/hash");
    fixture.write(
        "target/debug/build/oldlib/hash/out/oldlib.d",
        b"/x/oldlib-0.4.0/src/lib.rs: /x/oldlib-0.4.0/src/lib.rs\n",
    );
    fixture.mkdir("target/debug/build/registrylib/hash");
    fixture.write(
        "target/debug/build/registrylib/hash/out/registrylib.d",
        b"/x/registrylib-1.0.0/src/lib.rs: /x/registrylib-1.0.0/src/lib.rs\n",
    );
    fixture.write("test-results/.cache/ignored", b"run record");
    fixture.write("node_modules/.monochromatic/log.jsonl", b"run record");
    fixture.write("vendor/other/.git", b"gitdir: elsewhere\n");
    fixture.mkdir("vendor/other/.pnpm-store");
    fixture.write(
        ".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/.gradle/x",
        b"trash",
    );
    fixture.mkdir(".claude/worktrees/.cli-git-worktree-copy-abc/.pnpm-store");
    fixture.mkdir("package/tracked/.pnpm-store");
    fixture.track(&[
        "Cargo.toml",
        "Cargo.lock",
        "package/tracked/.pnpm-store/keep.txt",
    ]);
    fixture.write("package/tracked/.pnpm-store/keep.txt", b"tracked");

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        named_paths(&output),
        [
            ".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/.gradle",
            ".claude/worktrees/.cli-git-worktree-copy-abc/.pnpm-store",
            ".pnpm-store",
            "package/x/.cache",
            "package/x/.gradle",
            "package/x/.kotlin",
            "package/x/.zig-cache",
            "target/debug/build/gone",
            "target/debug/build/oldlib/hash",
            "target/debug/build/own",
            "target/debug/incremental",
            "target/debug/zig-global-cache",
            "target/zig-global-cache",
            "test-results/.cache",
        ]
    );
}

/// What:
/// A tracked path inside a target keeps that target and its tracked ancestor out.
/// Why:
/// No tracked path may be named,
/// and the rest of the Cargo state beside it still is.
#[test]
fn a_tracked_path_inside_a_target_keeps_only_what_holds_it() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "Cargo.lock",
        b"[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write("target/debug/.cargo-lock", b"");
    fixture.write("target/keep/tracked.txt", b"kept");
    fixture.mkdir("target/debug/incremental");
    fixture.track(&["Cargo.toml", "Cargo.lock", "target/keep/tracked.txt"]);

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(!named.contains(&String::from("target")), "{named:?}");
    assert!(
        named.contains(&String::from("target/debug/incremental")),
        "{named:?}"
    );
}

/// What:
/// A Cargo build folder keeps its folder and filters only the parts inside it.
/// Why:
/// A new worktree keeps its build folder filled and filtered,
/// so naming the whole folder would make it lack its build state.
#[test]
fn a_cargo_build_folder_stays_and_only_its_filtered_parts_are_left_out() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "Cargo.lock",
        b"[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write("target/debug/.cargo-build-lock", b"");
    fixture.mkdir("target/debug/incremental");
    fixture.mkdir("target/debug/build/own/hash");
    fixture.mkdir("target/kept-sibling");
    fixture.track(&["Cargo.toml", "Cargo.lock"]);

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(!named.contains(&String::from("target")), "{named:?}");
    assert!(
        named.contains(&String::from("target/debug/incremental")),
        "{named:?}"
    );
    assert!(
        named.contains(&String::from("target/debug/build/own")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("target/kept-sibling")),
        "{named:?}"
    );
}

/// What:
/// A missing or half-written Cargo manifest leaves its package alone and the rest of the answer stands.
/// Why:
/// One broken manifest must not end the command or make a copy leave out state the package still needs.
#[test]
fn an_unreadable_manifest_leaves_its_package_alone_and_the_answer_goes_on() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "good/Cargo.toml",
        b"[package]\nname = \"good\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "good/Cargo.lock",
        b"[[package]]\nname = \"good\"\nversion = \"0.1.0\"\n",
    );
    fixture.write("good/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("good/target/debug/build/good/hash");
    fixture.write("malformed/Cargo.toml", b"[package\nname = \"malformed\"\n");
    fixture.write("malformed/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("malformed/target/debug/build/malformed/hash");
    fixture.write("missing/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("missing/target/debug/build/missing/hash");
    fixture.mkdir(".pnpm-store/v11");
    fixture.track(&[
        "good/Cargo.toml",
        "good/Cargo.lock",
        "malformed/Cargo.toml",
        "missing/Cargo.toml",
    ]);

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(named.contains(&String::from(".pnpm-store")), "{named:?}");
    assert!(
        named.contains(&String::from("good/target/debug/build/good")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("malformed/target/debug/build/malformed")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("missing/target/debug/build/missing")),
        "{named:?}"
    );
}

/// What:
/// A Cargo lock with conflict markers counts as no lock and drops nothing.
/// Why:
/// A lock in an open merge cannot be parsed,
/// and the package folders it would name must stay in the copy.
#[test]
fn a_lock_with_conflict_markers_drops_nothing() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "Cargo.lock",
        b"[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n<<<<<<< HEAD\n=======\n>>>>>>> other\n",
    );
    fixture.write("target/debug/.cargo-build-lock", b"");
    fixture.mkdir("target/debug/build/own/hash");
    fixture.mkdir("target/debug/build/registrylib/hash");
    fixture.track(&["Cargo.toml", "Cargo.lock"]);

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(
        named.contains(&String::from("target/debug/build/own")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("target/debug/build/registrylib")),
        "{named:?}"
    );
}

/// What:
/// A Cargo lock that cannot be opened counts as no lock and the command goes on.
/// Why:
/// One unreadable lock must not end the answer or drop the packages it names.
#[test]
fn an_unopenable_lock_drops_nothing_and_the_answer_goes_on() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.mkdir("Cargo.lock");
    fixture.write("target/debug/.cargo-build-lock", b"");
    fixture.mkdir("target/debug/build/own/hash");
    fixture.mkdir("target/debug/build/registrylib/hash");
    fixture.track(&["Cargo.toml", "Cargo.lock"]);

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(
        named.contains(&String::from("target/debug/build/own")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("target/debug/build/registrylib")),
        "{named:?}"
    );
}

/// What:
/// A path dependency of a package found inside a workspace is local to the workspace too.
/// Why:
/// The clone leave-outs name every local package's build folder,
/// including one another local package uses by path.
#[test]
fn a_path_dependency_of_a_package_found_inside_is_local_too() {
    let fixture: Fixture = Fixture::new();
    fixture.write("app/Cargo.toml", b"[workspace]\nmembers = [\"member\"]\n");
    fixture.write(
        "app/member/Cargo.toml",
        b"[package]\nname = \"member\"\nversion = \"0.1.0\"\n[dependencies]\ndep = { path = \"../../dep\" }\n",
    );
    fixture.write(
        "dep/Cargo.toml",
        b"[package]\nname = \"dep\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "app/Cargo.lock",
        b"[[package]]\nname = \"member\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"dep\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"registrylib\"\nversion = \"1.0.0\"\n",
    );
    fixture.write("app/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("app/target/debug/build/member/hash");
    fixture.mkdir("app/target/debug/build/dep/hash");
    fixture.mkdir("app/target/debug/build/registrylib/hash");
    fixture.track(&[
        "app/Cargo.toml",
        "app/member/Cargo.toml",
        "dep/Cargo.toml",
        "app/Cargo.lock",
    ]);

    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(
        named.contains(&String::from("app/target/debug/build/member")),
        "{named:?}"
    );
    assert!(
        named.contains(&String::from("app/target/debug/build/dep")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("app/target/debug/build/registrylib")),
        "{named:?}"
    );
}

/// What:
/// An empty checkout names nothing and succeeds.
/// Why:
/// An empty answer is a valid answer and not an error.
#[test]
fn an_empty_checkout_names_nothing() {
    let fixture: Fixture = Fixture::new();
    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
}

/// What:
/// A path in the tracked-paths file that is a file keeps its folder out only when needed.
/// Why:
/// The command reads the caller's file rather than asking Git.
#[test]
fn the_tracked_paths_file_is_read_and_may_name_no_path() {
    let fixture: Fixture = Fixture::new();
    fixture.mkdir("a/.gradle");
    fixture.track(&["a/other.txt"]);
    let output: Output = fixture.leave_out();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(named_paths(&output), [String::from("a/.gradle")]);
    let missing = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .env("HOME", fixture.directory.path().join("home"))
        .args([
            "leaves-out",
            "--folder",
            fixture.checkout().to_str().expect("utf-8 checkout path"),
            "--tracked-paths",
            fixture
                .directory
                .path()
                .join("no-such-tracked-file")
                .to_str()
                .expect("utf-8"),
        ])
        .output()
        .expect("run chromapm leaves-out");
    assert_eq!(missing.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(&missing.stderr).into_owned();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("no-such-tracked-file"), "{stderr}");
}

/// What:
/// With `--whole-build-folders` a Cargo target is named whole unless a tracked file stands inside it.
/// Why:
/// An ordinary copy leaves out the whole build folder to fill it at the package's first build,
/// while a clone keeps it and leaves out only its filtered parts.
#[test]
fn whole_build_folders_names_a_whole_target_but_never_one_holding_a_tracked_file() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "own/Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "own/Cargo.lock",
        b"[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write("own/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("own/target/debug/incremental");
    fixture.mkdir("own/target/debug/build/own/hash");
    fixture.write(
        "kept/Cargo.toml",
        b"[package]\nname = \"kept\"\nversion = \"0.1.0\"\n",
    );
    fixture.write("kept/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("kept/target/debug/incremental");
    fixture.write("kept/target/keep/tracked.txt", b"kept");
    fixture.mkdir("plain/target/debug/incremental");
    fixture.track(&[
        "own/Cargo.toml",
        "own/Cargo.lock",
        "kept/Cargo.toml",
        "kept/target/keep/tracked.txt",
    ]);

    let output: Output = fixture.leave_out_with(true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(named.contains(&String::from("own/target")), "{named:?}");
    assert!(
        !named
            .iter()
            .any(|path| return path.starts_with("own/target/")),
        "{named:?}"
    );
    assert!(!named.contains(&String::from("kept/target")), "{named:?}");
    assert!(
        named.contains(&String::from("kept/target/debug/incremental")),
        "{named:?}"
    );
    assert!(!named.contains(&String::from("plain/target")), "{named:?}");
}
