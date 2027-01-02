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
/// The link count of a folder on Unix.
/// Why:
/// The control says whether this filesystem counts a folder's subfolders,
/// as a filesystem with link counts does.
use std::os::unix::fs::MetadataExt as _;
/// What:
/// Borrowed and owned filesystem paths.
/// Why:
/// The fixture and the assertions join paths under one disposable folder.
use std::path::{
    Path,
    PathBuf,
};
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

    /// What:
    /// Runs `chromapm leaves-out` under `strace` and counts the folders it opened.
    /// Why:
    /// A folder that cannot hold a different answer must not be opened,
    /// so the control measures the opens the command really makes.
    fn leave_out_counting_opened_folders(
        &self,
        whole: bool,
    ) -> (Output, usize) {
        let log: PathBuf = self.directory.path().join("strace.log");
        let mut command: Command = Command::new("strace");
        command
            .args(["-f", "-e", "trace=openat", "-o"])
            .arg(log.as_path())
            .arg(env!("CARGO_BIN_EXE_chromapm"))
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
        let output: Output = command
            .current_dir(self.directory.path())
            .output()
            .expect("run strace with chromapm leaves-out");
        let text: String = fs::read_to_string(log.as_path()).expect("read strace log");
        let checkout: String = fs::canonicalize(self.checkout())
            .expect("canonical checkout")
            .to_string_lossy()
            .into_owned();
        let opened: usize = text
            .lines()
            .filter(|line| {
                return line.contains("O_DIRECTORY") && line.contains(checkout.as_str());
            })
            .count();
        return (output, opened);
    }
}

/// What:
/// Whether a folder on this filesystem reports how many subfolders it holds in its link count.
/// Why:
/// A filesystem with a fixed link count cannot prove a tracked folder has no untracked subfolder,
/// so the control expects fewer opens only where the filesystem counts them.
fn filesystem_counts_subdirectories(directory: &Path) -> bool {
    let probe: PathBuf = directory.join("nlink-probe");
    fs::create_dir_all(probe.join("one")).expect("make nlink probe");
    return fs::symlink_metadata(probe.as_path())
        .expect("stat nlink probe")
        .nlink()
        == 3;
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
/// The sorted owned list of chosen paths.
/// Why:
/// An answer is compared against the paths the program of `origin/main` named.
fn expected_paths(paths: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = paths
        .iter()
        .map(|path| return String::from(*path))
        .collect();
    owned.sort();
    return owned;
}

/// What:
/// Builds a checkout holding every kind of folder the walk meets:
/// tracked-only folders,
/// an untracked folder in a tracked one,
/// answer folders with deeper folders below them,
/// Cargo build folders and their parts,
/// caches,
/// stores and a nested checkout.
/// Why:
/// The answer and the folders opened are judged on one tree with every kind in it.
fn every_kind_fixture() -> Fixture {
    let fixture: Fixture = Fixture::new();
    let mut tracked: Vec<String> = Vec::new();
    fixture.write(
        "workspace/Cargo.toml",
        b"[workspace]\nmembers = [\"member\"]\n",
    );
    tracked.push(String::from("workspace/Cargo.toml"));
    fixture.write(
        "workspace/member/Cargo.toml",
        b"[package]\nname = \"member\"\nversion = \"0.1.0\"\n[dependencies]\ndep = { path = \"../../dep\" }\n",
    );
    tracked.push(String::from("workspace/member/Cargo.toml"));
    fixture.write(
        "dep/Cargo.toml",
        b"[package]\nname = \"dep\"\nversion = \"0.1.0\"\n",
    );
    tracked.push(String::from("dep/Cargo.toml"));
    fixture.write(
        "workspace/Cargo.lock",
        b"version = 4\n\n[[package]]\nname = \"member\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"dep\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"registrylib\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"oldlib\"\nversion = \"0.5.0\"\n",
    );
    tracked.push(String::from("workspace/Cargo.lock"));
    fixture.write("workspace/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("workspace/target/debug/incremental/unit");
    fixture.mkdir("workspace/target/debug/build/member/hash");
    fixture.mkdir("workspace/target/debug/build/dep/hash");
    fixture.mkdir("workspace/target/debug/build/gone/hash");
    fixture.mkdir("workspace/target/debug/build/registrylib/hash");
    fixture.write(
        "workspace/target/debug/build/registrylib/hash/out/registrylib.d",
        b"/x/registrylib-1.0.0/src/lib.rs: /x/registrylib-1.0.0/src/lib.rs\n",
    );
    fixture.mkdir("workspace/target/debug/build/oldlib/hash");
    fixture.write(
        "workspace/target/debug/build/oldlib/hash/out/oldlib.d",
        b"/x/oldlib-0.4.0/src/lib.rs: /x/oldlib-0.4.0/src/lib.rs\n",
    );
    fixture.write("workspace/profile/debug/.cargo-build-lock", b"");
    fixture.mkdir("workspace/profile/debug/incremental/unit");
    fixture.mkdir("workspace/profile/debug/build/member/hash");
    fixture.write("workspace/profile-only/.cargo-build-lock", b"");
    fixture.write(
        "kept/Cargo.toml",
        b"[package]\nname = \"kept\"\nversion = \"0.1.0\"\n",
    );
    tracked.push(String::from("kept/Cargo.toml"));
    fixture.write(
        "kept/Cargo.lock",
        b"[[package]]\nname = \"kept\"\nversion = \"0.1.0\"\n",
    );
    tracked.push(String::from("kept/Cargo.lock"));
    fixture.write("kept/target/debug/.cargo-build-lock", b"");
    fixture.write("kept/target/keep/tracked.txt", b"kept\n");
    tracked.push(String::from("kept/target/keep/tracked.txt"));
    fixture.mkdir("kept/target/debug/incremental/unit");
    fixture.mkdir("kept/target/debug/build/kept/hash");
    fixture.write("plain/readme.txt", b"plain\n");
    tracked.push(String::from("plain/readme.txt"));
    fixture.write("plain/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("plain/target/debug/incremental/unit");
    fixture.mkdir("plain/target/zig-global-cache");
    fixture.mkdir("plain/target/.cache");
    fixture.mkdir("plain/target/debug/build/whatever/hash");
    fixture.mkdir(".pnpm-store/v11");
    fixture.mkdir("protected/.pnpm-store");
    fixture.write("protected/.pnpm-store/keep.txt", b"tracked\n");
    tracked.push(String::from("protected/.pnpm-store/keep.txt"));
    fixture.mkdir("pkg/.gradle/x");
    fixture.mkdir("pkg/.kotlin");
    fixture.mkdir("pkg/.zig-cache");
    fixture.mkdir("pkg/.cache/typescript");
    fixture.write(".cache/chromapm-bin/tool", b"kept\n");
    fixture.write(".cache/sub/.cache/drop", b"drop\n");
    fixture.write("test-results/.cache/ignored", b"run record\n");
    fixture.mkdir(".claude/cli-git-trash/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/.gradle/x");
    fixture.write("node_modules/.monochromatic/log.jsonl", b"run record\n");
    fixture.mkdir("node_modules/.cache");
    fixture.mkdir("node_modules/package/.cache");
    fixture.write("node_modules/package/index.js", b"x\n");
    fixture.write("tracked/member.txt", b"tracked\n");
    tracked.push(String::from("tracked/member.txt"));
    fixture.mkdir("tracked/node_modules/inner/.cache");
    // A tracked child folder is gone while an untracked one stands beside it,
    // so the parent's link count fits the tracked count by chance.
    tracked.push(String::from("chance/one/file.txt"));
    fixture.write("chance/two/note.txt", b"note\n");
    fixture.write("vendor/other/.git", b"gitdir: elsewhere\n");
    fixture.mkdir("vendor/other/.pnpm-store");
    fixture.mkdir("loose/leaf_a");
    let tracked_refs: Vec<&str> = tracked.iter().map(String::as_str).collect();
    fixture.track(tracked_refs.as_slice());
    return fixture;
}

/// What:
/// The answer names only folders that can hold leave-outs and opens no folder whose contents cannot change it.
/// Why:
/// The candidate walk looks only where a tracked package or configuration file stands,
/// so a cache under an untracked folder is copied along and opened no more.
#[test]
fn only_folders_whose_contents_can_change_the_answer_are_opened() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "Cargo.lock",
        b"[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    let mut tracked: Vec<String> = vec![String::from("Cargo.toml"), String::from("Cargo.lock")];
    for index in 0..40 {
        let module: String = format!("src/module_{index}/file.rs");
        fixture.write(module.as_str(), b"fn x() {}\n");
        tracked.push(module);
        let plain: String = format!("tracked_{index}/file.txt");
        fixture.write(plain.as_str(), b"x\n");
        tracked.push(plain);
    }
    fixture.write("with_untracked/package.json", b"{}\n");
    tracked.push(String::from("with_untracked/package.json"));
    fixture.mkdir("with_untracked/node_modules/pkg/.cache/deep");
    for index in 0..40 {
        fixture.mkdir(format!("answers/a{index}/.cache/deep").as_str());
        fixture.mkdir(format!("answers/a{index}/.gradle").as_str());
    }
    for index in 0..20 {
        let manifest: String = format!("crates/c{index}/Cargo.toml");
        fixture.write(
            manifest.as_str(),
            format!("[package]\nname = \"c{index}\"\nversion = \"0.1.0\"\n").as_bytes(),
        );
        tracked.push(manifest);
        fixture.mkdir(format!("crates/c{index}/target/debug/incremental/u").as_str());
        fixture.mkdir(format!("crates/c{index}/target/debug/build/gone/hash").as_str());
    }
    for index in 0..40 {
        fixture.mkdir(format!("untracked/leaf_{index}").as_str());
    }
    fixture.mkdir("untracked/inner/a/b/.cache");
    let tracked_refs: Vec<&str> = tracked.iter().map(String::as_str).collect();
    fixture.track(tracked_refs.as_slice());
    let (output, opened): (Output, usize) = fixture.leave_out_counting_opened_folders(true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    // A cache in a folder whose tracked files hold no package or configuration marker
    // is copied along rather than named.
    assert!(
        !named.contains(&String::from("answers/a0/.cache")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("answers/a0/.gradle")),
        "{named:?}"
    );
    assert!(
        named.contains(&String::from("crates/c0/target")),
        "{named:?}"
    );
    assert!(
        named.contains(&String::from("with_untracked/node_modules/pkg/.cache")),
        "{named:?}"
    );
    assert!(
        !named.contains(&String::from("untracked/inner/a/b/.cache")),
        "{named:?}"
    );
    let limit: usize = if filesystem_counts_subdirectories(fixture.directory.path()) {
        90
    } else {
        240
    };
    assert!(
        opened <= limit,
        "opened {opened} folders, more than the {limit} that can hold a different answer: {named:?}"
    );
}

/// What:
/// Over a tree holding every kind of folder,
/// the answer names the folders beside tracked markers and the Cargo folders,
/// and copies along caches in untracked folders and a lone Cargo profile lock file.
/// Why:
/// The candidate walk must not drop build state beside a tracked package,
/// while a cache in a folder with no tracked package or configuration file,
/// and a profile lock file without `deps`,
/// `build` or `.fingerprint`,
/// are not build state worth leaving out.
#[test]
fn every_kind_of_folder_keeps_tracked_package_state_and_copies_untracked_caches_along() {
    let fixture: Fixture = every_kind_fixture();
    // The old walk's answer minus the caches its walk reached only through untracked folders:
    // `.claude/...`, `pkg/...`, `plain/...`, `test-results/.cache`,
    // `tracked/node_modules/inner/.cache` and `workspace/profile/...`.
    let parts: Vec<String> = expected_paths(&[
        ".cache/sub/.cache",
        ".pnpm-store",
        "kept/target/debug/build/kept",
        "kept/target/debug/incremental",
        "node_modules/.cache",
        "node_modules/package/.cache",
        "workspace/target/debug/build/dep",
        "workspace/target/debug/build/gone",
        "workspace/target/debug/build/member",
        "workspace/target/debug/build/oldlib/hash",
        "workspace/target/debug/incremental",
    ]);
    let without_whole: Output = fixture.leave_out_with(false);
    assert_eq!(
        without_whole.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&without_whole.stderr)
    );
    assert_eq!(named_paths(&without_whole), parts);
    // The same answer with --whole-build-folders,
    // without the untracked folders the old walk reached and without `workspace/profile-only`,
    // which the old program named because of its lone lock file.
    // A copy carries those folders and their lock files along, and loses no build state.
    let whole: Vec<String> = expected_paths(&[
        ".cache/sub/.cache",
        ".pnpm-store",
        "kept/target/debug/build/kept",
        "kept/target/debug/incremental",
        "node_modules/.cache",
        "node_modules/package/.cache",
        "workspace/target",
    ]);
    let with_whole: Output = fixture.leave_out_with(true);
    assert_eq!(
        with_whole.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&with_whole.stderr)
    );
    let whole_named: Vec<String> = named_paths(&with_whole);
    assert!(!whole_named.contains(&String::from("workspace/profile-only")));
    assert_eq!(whole_named, whole);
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
            ".pnpm-store",
            "target/debug/build/gone",
            "target/debug/build/oldlib/hash",
            "target/debug/build/own",
            "target/debug/incremental",
            "target/debug/zig-global-cache",
            "target/zig-global-cache",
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
/// A cache in a folder whose only tracked path is a plain file is copied along,
/// and a tracked-paths file may name no path.
/// Why:
/// The command reads the caller's file rather than asking Git,
/// and names output only beside a tracked package or configuration file.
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
    assert!(
        named_paths(&output).is_empty(),
        "{:?}",
        named_paths(&output)
    );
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

/// What:
/// The folders opened below an output folder stop at that folder and its direct children.
/// Why:
/// A deep build tree costs one open per folder on every worktree add,
/// while the caches a copy may leave out stand at most two levels below the output folder;
/// a cache deeper than that is copied along,
/// which costs only time.
#[test]
fn the_walk_opens_an_output_folder_and_its_direct_children_and_nothing_deeper() {
    let fixture: Fixture = Fixture::new();
    fixture.write("build.gradle.kts", b"\n");
    fixture.mkdir("build/consumer/.gradle");
    let mut deep: String = String::from("build");
    for index in 0..1000 {
        deep = format!("{deep}/level_{index}");
        fixture.mkdir(deep.as_str());
    }
    fixture.track(&["build.gradle.kts"]);

    let (output, opened): (Output, usize) = fixture.leave_out_counting_opened_folders(true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(
        named.contains(&String::from("build/consumer/.gradle")),
        "{named:?}"
    );
    // `build` and its direct children are opened; the thousand folders below them are not.
    assert!(
        opened <= 4,
        "opened {opened} folders for a tree of a thousand folders: {named:?}"
    );
}

/// What:
/// The folders opened follow the tracked packages and not the folders of the checkout.
/// Why:
/// Many untracked folders cost no open,
/// because no tracked package or configuration file names them,
/// while a cache below a tracked package's `node_modules` is named.
#[test]
fn opened_folders_follow_tracked_packages_and_not_the_folders_of_the_checkout() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        b"[package]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "Cargo.lock",
        b"[[package]]\nname = \"own\"\nversion = \"0.1.0\"\n",
    );
    fixture.write("pkg/package.json", b"{}\n");
    fixture.mkdir("pkg/node_modules/inner/.cache");
    for index in 0..40 {
        fixture.mkdir(format!("untracked/shelf_{index}/tray").as_str());
    }
    fixture.track(&["Cargo.toml", "Cargo.lock", "pkg/package.json"]);

    let (output, opened): (Output, usize) = fixture.leave_out_counting_opened_folders(true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(
        named.contains(&String::from("pkg/node_modules/inner/.cache")),
        "{named:?}"
    );
    // Only `pkg/node_modules` and its `inner` folder are opened;
    // the untracked shelves and their trays cost none.
    assert!(
        opened <= 4,
        "opened {opened} folders for three tracked paths: {named:?}"
    );
}

/// What:
/// A folder holding a tracked file or a person's untracked work is never named.
/// Why:
/// A copy must never leave out tracked state or work no tool can rebuild,
/// even when an untracked package folder lies beside a tracked one.
#[test]
fn a_folder_holding_tracked_files_or_a_persons_work_is_never_named() {
    let fixture: Fixture = Fixture::new();
    fixture.write("pkg/package.json", b"{}\n");
    fixture.write("pkg/.cache/kept.txt", b"kept\n");
    fixture.write("pkg/notes.txt", b"untracked work\n");
    fixture.mkdir("pkg/src/.cache");
    fixture.write("pkg/src/work.txt", b"untracked work\n");
    fixture.write(
        "person/Cargo.toml",
        b"[package]\nname = \"person\"\nversion = \"0.1.0\"\n",
    );
    fixture.mkdir("person/src/.cache");
    fixture.write("person/src/work.txt", b"untracked work\n");
    fixture.write("person/target/debug/.cargo-build-lock", b"");
    fixture.mkdir("person/target/debug/incremental");
    fixture.track(&["pkg/package.json", "pkg/.cache/kept.txt"]);

    let output: Output = fixture.leave_out_with(true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    assert!(!named.contains(&String::from("pkg/.cache")), "{named:?}");
    assert!(
        !named
            .iter()
            .any(|path| return path == "pkg" || path.starts_with("pkg/")),
        "{named:?}"
    );
    assert!(
        !named
            .iter()
            .any(|path| return path == "person" || path.starts_with("person/")),
        "{named:?}"
    );
}

/// What:
/// Every package and build configuration marker names the caches beside it,
/// and a `.cargo/config.toml` names the target folder it declares.
/// Why:
/// The candidate walk must look at the same markers the package managers write output beside,
/// while a cache with no marker beside it is copied along.
#[test]
fn each_package_or_configuration_marker_names_its_output_folder() {
    let fixture: Fixture = Fixture::new();
    fixture.write("node/package.json", b"{}\n");
    fixture.write("local/tsconfig.build.json", b"{}\n");
    fixture.write("gradle/build.gradle.kts", b"\n");
    fixture.write("zig/build.zig.zon", b".{}\n");
    fixture.write("pnpm/pnpm-workspace.yaml", b"packages: []\n");
    fixture.write(
        "cargo/Cargo.toml",
        b"[package]\nname = \"cargo\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "cargo/Cargo.lock",
        b"[[package]]\nname = \"cargo\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "tool/.cargo/config.toml",
        b"[build]\ntarget-dir = \"out\"\n",
    );
    fixture.write(
        "tool/Cargo.toml",
        b"[package]\nname = \"tool\"\nversion = \"0.1.0\"\n",
    );
    fixture.write(
        "tool/Cargo.lock",
        b"[[package]]\nname = \"tool\"\nversion = \"0.1.0\"\n",
    );
    fixture.mkdir("node/.cache/typescript");
    fixture.mkdir("local/.zig-cache");
    fixture.mkdir("gradle/build/central-consumer/.gradle");
    fixture.mkdir("zig/.zig-cache");
    fixture.mkdir("pnpm/.pnpm-store/v11");
    fixture.mkdir("cargo/target/debug/incremental");
    fixture.write("tool/out/debug/.cargo-build-lock", b"");
    fixture.mkdir("tool/out/debug/incremental");
    fixture.mkdir("untracked/.cache");
    fixture.track(&[
        "node/package.json",
        "local/tsconfig.build.json",
        "gradle/build.gradle.kts",
        "zig/build.zig.zon",
        "pnpm/pnpm-workspace.yaml",
        "cargo/Cargo.toml",
        "cargo/Cargo.lock",
        "tool/Cargo.toml",
        "tool/Cargo.lock",
        "tool/.cargo/config.toml",
    ]);

    let output: Output = fixture.leave_out_with(true);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let named: Vec<String> = named_paths(&output);
    for expected in [
        "node/.cache",
        "local/.zig-cache",
        "gradle/build/central-consumer/.gradle",
        "zig/.zig-cache",
        "pnpm/.pnpm-store",
        "cargo/target",
        "tool/out/debug",
    ] {
        assert!(named.contains(&String::from(expected)), "{named:?}");
    }
    assert!(
        !named.contains(&String::from("untracked/.cache")),
        "{named:?}"
    );
}
