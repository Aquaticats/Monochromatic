//! What:
//! The controls of `chromapm package-links`:
//! the dependency links and files one folder gives another,
//! the links that leave the destination,
//! the leave-outs and refusals,
//! the account state the command never writes,
//! and the growth of the work with the packages.
//! Why:
//! The Git program's merge build folder calls this command instead of copying `node_modules` itself,
//! so its destination must hold what the Git program used to put there,
//! while the command writes only below the destination and leaves the account alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = runChromapm(['package-links', '--folder', destination, '--from', source]);
//! expect(result.stdout).toEqual('');
//! ```

use monochromatic_empty_home as _;

/// What:
/// Imports the sorted map the account snapshot keeps its entries in.
/// Why:
/// Comparing two snapshots needs a deterministic order.
use std::collections::BTreeMap;
/// What:
/// Imports the file-system module and the permissions trait.
/// Why:
/// Each control builds a small source checkout and checks the modes of copied files.
use std::fs;
/// What:
/// Imports the trait that sets a fixture file's mode.
/// Why:
/// One control checks that a regular file keeps its executable mode.
use std::os::unix::fs::PermissionsExt;
/// What:
/// Imports the symlink constructor for the unix implementations Linux and macOS build.
/// Why:
/// The dependency tree the command walks holds symbolic links.
use std::os::unix::fs::symlink;
/// What:
/// Imports the borrowed and owned path types.
/// Why:
/// Every fixture and argument is one of these two.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// Imports the child process builder and its output record.
/// Why:
/// These controls run the built `chromapm` binary as a caller does.
use std::process::{
    Command,
    Output,
};

/// What:
/// The name the workspace file has,
/// in the source folder this command reads.
/// Why:
/// Which folders hold packages comes from this file.
const WORKSPACE_FILE: &str = "pnpm-workspace.yaml";

/// What:
/// One disposable source folder,
/// destination folder and account folder.
/// Why:
/// Every control needs the same three places and the same empty home.
struct Fixture {
    /// The root of this control's disposable tree.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// What:
    /// Makes a fixture with an empty source,
    /// destination and account.
    /// Why:
    /// The controls add only the files their claim is about.
    fn new() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
        for relative in [
            "source",
            "destination",
            "account/home",
            "account/data",
            "account/state",
            "account/config",
            "account/cache",
        ] {
            fs::create_dir_all(directory.path().join(relative)).expect("make fixture folder");
        }
        fs::write(directory.path().join("account/data/sentinel"), b"sentinel")
            .expect("write account sentinel");
        return Fixture {
            directory,
        };
    }

    /// The source folder the command reads.
    fn source(&self) -> PathBuf {
        return self.directory.path().join("source");
    }

    /// The destination folder the command writes.
    fn destination(&self) -> PathBuf {
        return self.directory.path().join("destination");
    }

    /// The account folder the command must leave alone.
    fn account(&self) -> PathBuf {
        return self.directory.path().join("account");
    }

    /// Writes one file under `base`,
    /// making the folders above it.
    fn write_under(
        &self,
        base: &Path,
        relative: &str,
        bytes: &[u8],
    ) {
        let path: PathBuf = base.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make parent folder");
        }
        fs::write(path, bytes).expect("write fixture file");
    }

    /// Writes one file under the source folder.
    fn write_source(
        &self,
        relative: &str,
        bytes: &[u8],
    ) {
        self.write_under(self.source().as_path(), relative, bytes);
    }

    /// Makes one folder under the source folder.
    fn mkdir_source(
        &self,
        relative: &str,
    ) {
        fs::create_dir_all(self.source().join(relative)).expect("make source folder");
    }

    /// Writes one symbolic link under the source folder.
    fn symlink_source(
        &self,
        relative: &str,
        target: &str,
    ) {
        let path: PathBuf = self.source().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make link folder");
        }
        symlink(target, path).expect("make source link");
    }

    /// Writes `pnpm-workspace.yaml` with the given package patterns.
    fn workspace(
        &self,
        patterns: &[&str],
    ) {
        let mut text: String = String::new();
        if patterns.is_empty() {
            text.push_str("packages: []\n");
        } else {
            text.push_str("packages:\n");
            for pattern in patterns {
                text.push_str(format!("  - '{pattern}'\n").as_str());
            }
        }
        self.write_source(WORKSPACE_FILE, text.as_bytes());
    }

    /// Runs `chromapm package-links` with the fixture's two folders and `extra` words.
    fn run(
        &self,
        extra: &[&str],
    ) -> Output {
        return self.run_folders(self.destination().as_path(), self.source().as_path(), extra);
    }

    /// Runs `chromapm package-links` with chosen folders and `extra` words.
    fn run_folders(
        &self,
        destination: &Path,
        source: &Path,
        extra: &[&str],
    ) -> Output {
        let mut command: Command = self.command();
        command.args([
            "package-links",
            "--folder",
            destination.to_str().expect("utf-8 destination"),
            "--from",
            source.to_str().expect("utf-8 source"),
        ]);
        command.args(extra);
        return command.output().expect("run chromapm package-links");
    }

    /// Builds the command with the fixture's empty account environment.
    fn command(&self) -> Command {
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command
            .env_clear()
            .env("HOME", self.account().join("home"))
            .env("XDG_DATA_HOME", self.account().join("data"))
            .env("XDG_STATE_HOME", self.account().join("state"))
            .env("XDG_CONFIG_HOME", self.account().join("config"))
            .env("XDG_CACHE_HOME", self.account().join("cache"))
            .env("PATH", "/usr/bin:/bin")
            .current_dir(self.directory.path());
        return command;
    }
}

/// What:
/// One folder's whole tree as text entries keyed by path.
/// Why:
/// A control compares the account folder before and after the command.
fn snapshot_of(root: &Path) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    snapshot_into(root, root, &mut found);
    return found;
}

/// Adds one folder's entries to the snapshot,
/// without following links.
fn snapshot_into(
    root: &Path,
    current: &Path,
    found: &mut BTreeMap<String, String>,
) {
    let mut entries: Vec<PathBuf> = fs::read_dir(current)
        .expect("list snapshot folder")
        .map(|entry| return entry.expect("read snapshot entry").path())
        .collect();
    entries.sort();
    for path in entries {
        let relative: String = path
            .strip_prefix(root)
            .expect("entry below snapshot root")
            .to_string_lossy()
            .into_owned();
        let metadata = fs::symlink_metadata(path.as_path()).expect("stat snapshot entry");
        let mode: u32 = metadata.permissions().mode() & 0o777;
        if metadata.file_type().is_symlink() {
            let target: String = fs::read_link(path.as_path())
                .expect("read snapshot link")
                .to_string_lossy()
                .into_owned();
            found.insert(relative, format!("link:{mode}:{target}"));
        } else if metadata.is_dir() {
            found.insert(relative, format!("dir:{mode}"));
            snapshot_into(root, path.as_path(), found);
        } else {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("read snapshot file");
            found.insert(
                relative,
                format!("file:{mode}:{}", String::from_utf8_lossy(bytes.as_slice())),
            );
        }
    }
}

/// Runs `chromapm leaves-out` on `fixture`'s source with an empty tracked list.
/// Why:
/// One control ties the caches this command leaves out to what `leaves-out` names.
fn leaves_out_of(fixture: &Fixture) -> Vec<PathBuf> {
    let tracked: PathBuf = fixture.directory.path().join("tracked-paths");
    fs::write(tracked.as_path(), b"").expect("write empty tracked list");
    let output: Output = fixture
        .command()
        .args([
            "leaves-out",
            "--folder",
            fixture.source().to_str().expect("utf-8 source"),
            "--tracked-paths",
            tracked.to_str().expect("utf-8 tracked list"),
        ])
        .output()
        .expect("run chromapm leaves-out");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let mut named: Vec<PathBuf> = Vec::new();
    for part in output.stdout.split(|byte| return *byte == 0) {
        if !part.is_empty() {
            named.push(PathBuf::from(String::from_utf8_lossy(part).into_owned()));
        }
    }
    return named;
}

/// The tree copy,
/// the links and the modes.
#[path = "package_links/a_tree_of_links_and_files.rs"]
mod a_tree_of_links_and_files;

/// The leave-outs,
/// the workspace file and the refusals.
#[path = "package_links/leave_outs_and_refusals.rs"]
mod leave_outs_and_refusals;

/// The account folder,
/// the programs and the connections.
#[path = "package_links/the_account_and_programs.rs"]
mod the_account_and_programs;

/// The entries of `node_modules` the command takes and leaves out.
#[path = "package_links/the_pnpm_entries.rs"]
mod the_pnpm_entries;

/// The verb's help and the growth of the work.
#[path = "package_links/the_verb_and_growth.rs"]
mod the_verb_and_growth;
