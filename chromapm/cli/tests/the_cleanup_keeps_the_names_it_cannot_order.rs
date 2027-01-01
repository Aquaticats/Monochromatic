//! What:
//! End-to-end controls of the count the cleanup keeps over a tool's version names:
//! four names that are a prefix and a whole number keep the two highest numbers,
//! names the version order cannot tell apart are all kept,
//! and the run says one line naming the tool and the names it kept that way.
//! Why:
//! The second-pass read of `0.2.7-alpha.35` found the pass deleting a newer build of a real store because the
//! version order answers Equal for such names and the listing order then decided
//! (`doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md` M2);
//! the controls in `prune_cargo_tests` state the rule,
//! while these run the built binary over a disposable store of this machine's own layout,
//! which is what a person meets and what a `--dry-run` prints.
//! Nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.

use monochromatic_empty_home as _;

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};

/// Imports the marker the archive route writes last,
/// which is what shows an install of a copy finished.
use chromapm::toolchain::archive_staging::COMPLETE_MARKER;

/// What:
/// The tool id the store's folder is made from,
/// the folder name that id becomes under the toolchain root,
/// and the one program its lock row declares.
/// Why:
/// The fixture is the machine-wide store's own shape,
/// where the folder is the id with `:` and `/` written as `-`,
/// and a copy whose declared program is missing is not a finished version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL_ID = 'github:lemonade-sdk/llamacpp-rocm';
/// const TOOL_FOLDER = 'github-lemonade-sdk-llamacpp-rocm';
/// const A_PROGRAM = 'llama-server';
/// ```
const TOOL_ID: &str = "github:lemonade-sdk/llamacpp-rocm";
/// The folder name that id becomes under the toolchain root.
const TOOL_FOLDER: &str = "github-lemonade-sdk-llamacpp-rocm";
/// The one program the lock row declares for the tool.
const A_PROGRAM: &str = "llama-server";

/// What:
/// The variable that names the directory a run reads as this account's process table,
/// and the name of the folder inside the fixture that such a run reads.
/// Why:
/// The prune keeps every copy a process that hides what it runs may have opened,
/// so a control of the built binary hands the run a table it owns;
/// a named table that exists and holds nothing names no process and keeps nothing,
/// and the folder has to exist,
/// because one this run cannot list keeps every copy.
/// The variable's name is spelled here as well as in the crate because an integration test links the library
/// without its test-only items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TABLE_A_CONTROL_NAMES = 'CHROMAPM_TEST_PROCESS_TABLE';
/// const A_TABLE_THAT_NAMES_NO_PROCESS = 'a-table-that-names-no-process';
/// ```
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The name of the folder inside the fixture that stands for this account's process table.
const A_TABLE_THAT_NAMES_NO_PROCESS: &str = "a-table-that-names-no-process";

/// What:
/// A throwaway tree a control runs the pass in:
/// a home,
/// the four XDG folders,
/// and a machine-wide lock naming one version of the tool.
/// Why:
/// Every command reads its scope from the environment,
/// so a tree of the tool's own is what keeps these controls off this machine's real store;
/// the lock is what keeps a version beside the count,
/// and the store under the data home is the layout a release archive installs into.
struct Fixture {
    /// The one directory the whole tree lives under.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// What:
    /// `fn new(pinned: &str) -> Fixture` makes the tree and writes the machine-wide lock at `pinned`.
    /// Why:
    /// A lock names the tool at one version whatever the store holds,
    /// so one constructor serves every control and only the pin it states differs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFixture(pinned: string): Fixture {
    ///   const directory = mkdtemp(join(CARGO_TARGET_TMPDIR, 'cleanup-order-'));
    ///   for (const under of ['home', 'config', 'data', 'cache', 'state']) mkdirSync(join(directory, under));
    ///   writeFileSync(lockPath(directory), JSON.stringify({ tools: { [TOOL_ID]: { request: `${TOOL_ID}@latest`, route: 'archive', version: pinned, bins: [A_PROGRAM] } } }));
    ///   return { directory };
    /// }
    /// ```
    fn new(pinned: &str) -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        for under in ["home", "config", "data", "cache", "state"] {
            fs::create_dir_all(directory.path().join(under)).expect("make a folder of the tree");
        }
        fs::create_dir_all(directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS))
            .expect("make the process table the fixture owns");
        let fixture = Fixture {
            directory,
        };
        let lock: String = format!(
            "{{\"tools\":{{\"{TOOL_ID}\":{{\"request\":\"{TOOL_ID}@latest\",\"route\":\"archive\",\
             \"version\":\"{pinned}\",\"bins\":[\"{A_PROGRAM}\"]}}}}}}"
        );
        fs::write(fixture.lock_file(), lock).expect("write the machine-wide lock");
        return fixture;
    }

    /// What:
    /// The lock file of the machine-wide scope under this tree.
    /// Why:
    /// The pass refuses a scope whose lock is absent,
    /// so every control writes the one it means at this path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function lockFile(): string { return join(this.directory, 'config', 'monochromatic-dev', 'toolchain', 'chromapm.lock.json'); }
    /// ```
    fn lock_file(&self) -> PathBuf {
        let mut path: PathBuf = self.directory.path().join("config");
        path.push("monochromatic-dev");
        path.push("toolchain");
        fs::create_dir_all(&path).expect("make the machine-wide config folder");
        return path.join("chromapm.lock.json");
    }

    /// What:
    /// The machine-wide toolchain root the pass walks.
    /// Why:
    /// A release archive installs one folder per version under `<data home>/monochromatic-dev/toolchain-global`,
    /// which is the store the release read's dry listing named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function store(): string { return join(this.directory, 'data', 'monochromatic-dev', 'toolchain-global'); }
    /// ```
    fn store(&self) -> PathBuf {
        let mut path: PathBuf = self.directory.path().join("data");
        path.push("monochromatic-dev");
        path.push("toolchain-global");
        return path;
    }

    /// What:
    /// Writes one finished copy of the tool at `version` and answers its directory.
    /// Why:
    /// A copy is a version of the tool only when an install finished there,
    /// which is the program the lock declares under `bin` and the completion marker written last;
    /// a copy without them would be kept for another reason and the count would judge nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeAFinishedCopy(version: string): string {
    ///   const copy = join(store(), TOOL_FOLDER, version);
    ///   mkdirSync(join(copy, 'bin'), { recursive: true });
    ///   writeFileSync(join(copy, 'bin', A_PROGRAM), '#!/bin/sh\n'); chmodSync(join(copy, 'bin', A_PROGRAM), 0o755);
    ///   writeFileSync(join(copy, COMPLETE_MARKER), `${TOOL_ID} ${version}\n`);
    ///   return copy;
    /// }
    /// ```
    fn write_a_finished_copy(
        &self,
        version: &str,
    ) -> PathBuf {
        let copy: PathBuf = self.store().join(TOOL_FOLDER).join(version);
        let program: PathBuf = copy.join("bin").join(A_PROGRAM);
        fs::create_dir_all(copy.join("bin")).expect("make the copy's bin folder");
        fs::write(&program, "#!/bin/sh\nexit 0\n").expect("write the program");
        let mut permissions = fs::metadata(&program)
            .expect("read the program's mode")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&program, permissions).expect("make the program executable");
        fs::write(copy.join(COMPLETE_MARKER), format!("{TOOL_ID} {version}\n"))
            .expect("write the completion marker the archive route writes last");
        return copy;
    }

    /// What:
    /// Runs `store prune --global --dry-run` over this tree and answers what the binary said.
    /// Why:
    /// A dry run is the state a person reads before deciding,
    /// and it deletes nothing,
    /// so one fixture can be judged once and left as it is;
    /// the environment is emptied first so nothing of this machine's own scope or bus reaches the child,
    /// and the process table it reads is the fixture's own empty one,
    /// so the verdict is the code's and not whichever processes this account is running.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dryRun(): { stdout: string; stderr: string; status: number } {
    ///   return spawnSync(BINARY, ['prune', '--toolchain', '--global', '--dry-run'], { cwd: join(this.directory, 'home'), env: { HOME: join(this.directory, 'home'), PATH: '/usr/bin:/bin', XDG_CONFIG_HOME: join(this.directory, 'config'), XDG_DATA_HOME: join(this.directory, 'data'), XDG_CACHE_HOME: join(this.directory, 'cache'), XDG_STATE_HOME: join(this.directory, 'state'), CHROMAPM_TEST_PROCESS_TABLE: join(this.directory, A_TABLE_THAT_NAMES_NO_PROCESS) } });
    /// }
    /// ```
    fn dry_run(&self) -> Output {
        let home: PathBuf = self.directory.path().join("home");
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(["store", "prune", "--global", "--dry-run"])
            .current_dir(&home)
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
            .env("XDG_DATA_HOME", self.directory.path().join("data"))
            .env("XDG_CACHE_HOME", self.directory.path().join("cache"))
            .env("XDG_STATE_HOME", self.directory.path().join("state"))
            .env(
                A_TABLE_A_CONTROL_NAMES,
                self.directory.path().join(A_TABLE_THAT_NAMES_NO_PROCESS),
            )
            .output()
            .expect("run chromapm");
    }
}

/// What:
/// The paths the dry run's report names for deletion,
/// as a set.
/// Why:
/// Every line of that report is `would delete <path>`,
/// and what these controls decide is which folders that report names and not the order the walk happened to read
/// them in,
/// which is the file system's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsWouldDelete(output: Output): Set<string> {
///   return new Set(output.stdout.split('\n').filter((line) => line.startsWith('would delete ')).map((line) => line.slice('would delete '.length)));
/// }
/// ```
fn the_paths_it_would_delete(output: &Output) -> BTreeSet<String> {
    let text: String = String::from_utf8_lossy(&output.stdout).to_string();
    let mut paths: BTreeSet<String> = BTreeSet::new();
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("would delete ") {
            paths.insert(path.to_string());
        }
    }
    return paths;
}

/// What:
/// Four finished copies of the tool whose names are a prefix and a whole number,
/// one of them pinned,
/// keep the two highest numbers and name the older two for deletion.
/// Why:
/// `b1398` and `b1399` are Equal to the version order,
/// so a count that reads only that order keeps whichever two the file system listed first,
/// which the release read met as the deletion of `b1398` and the keeping of `b1392`;
/// the highest two numbers are `b1399` and `b1398`,
/// and `b1399` is pinned besides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = newFixture('b1399');
/// const older = new Set(['b1391', 'b1392'].map((version) => fixture.writeAFinishedCopy(version)));
/// const newer = ['b1398', 'b1399'].map((version) => fixture.writeAFinishedCopy(version));
/// const output = fixture.dryRun();
/// expect(output.status).toBe(0);
/// expect(thePathsWouldDelete(output)).toEqual(older);
/// expect(output.stderr).not.toContain('cannot tell which of them is the newer');
/// ```
#[test]
fn four_build_numbered_names_keep_the_two_highest_numbers() {
    let fixture = Fixture::new("b1399");
    let mut older: BTreeSet<String> = BTreeSet::new();
    for version in ["b1391", "b1392"] {
        older.insert(fixture.write_a_finished_copy(version).display().to_string());
    }
    for version in ["b1398", "b1399"] {
        fixture.write_a_finished_copy(version);
    }
    let output: Output = fixture.dry_run();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        the_paths_it_would_delete(&output),
        older,
        "the two older build numbers are the folders the count leaves out: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        !String::from_utf8_lossy(&output.stderr).contains("cannot tell which of them is the newer"),
        "the order placed these names, so no line about an unplaceable one is owed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// Three finished copies whose names are git revisions of 40 hexadecimal digits,
/// one of them pinned,
/// are all kept,
/// and the run says one line naming the tool and the two names it kept for want of an order.
/// Why:
/// The version order answers Equal for all three,
/// and a count that deleted one of them would delete a version it cannot place;
/// the two unpinned ones stay for want of an order,
/// and the pinned one stays because the lock names it,
/// so the line is about the two the order could not place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const revisions = ['0123456789abcdef0123456789abcdef01234567', '89abcdef0123456789abcdef0123456789abcdef', 'fedcba9876543210fedcba9876543210fedcba98'];
/// const fixture = newFixture(revisions[1]);
/// for (const revision of revisions) fixture.writeAFinishedCopy(revision);
/// const output = fixture.dryRun();
/// expect(output.status).toBe(0);
/// expect(thePathsWouldDelete(output)).toEqual([]);
/// expect(output.stderr).toContain(`chromapm: kept ${revisions[0]}, ${revisions[2]} of ${TOOL_FOLDER}: this cleanup cannot tell which of them is the newer, so it kept them instead of the two newest; delete a directory by hand if no lock of yours wants it`);
/// ```
#[test]
fn names_the_version_order_cannot_sort_are_kept_and_named_in_one_line() {
    let revisions: [&str; 3] = [
        "0123456789abcdef0123456789abcdef01234567",
        "89abcdef0123456789abcdef0123456789abcdef",
        "fedcba9876543210fedcba9876543210fedcba98",
    ];
    let fixture = Fixture::new(revisions[1]);
    for revision in revisions {
        fixture.write_a_finished_copy(revision);
    }
    let output: Output = fixture.dry_run();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        the_paths_it_would_delete(&output),
        BTreeSet::new(),
        "no revision goes for being outside a count that cannot place it: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let said: String = String::from_utf8_lossy(&output.stderr).to_string();
    let owed: String = format!(
        "chromapm: kept {}, {} of {TOOL_FOLDER}: this cleanup cannot tell which of them is the newer, so it kept \
         them instead of the two newest; delete a directory by hand if no lock of yours wants it",
        revisions[0], revisions[2]
    );
    assert!(
        said.contains(&owed),
        "the run says one line naming the tool and the names it kept for want of an order: {said}"
    );
}

/// What:
/// The release read's own control is unchanged:
/// the dotted names `1.0.1 1.0.2 1.0.8 1.0.9` with `1.0.9` pinned keep the two newest,
/// and the two older ones are the folders the dry run names.
/// Why:
/// A tool whose names the version order already places must be judged exactly as before,
/// so this control holds the change beside the state it must not touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = newFixture('1.0.9');
/// const older = new Set(['1.0.1', '1.0.2'].map((version) => fixture.writeAFinishedCopy(version)));
/// for (const version of ['1.0.8', '1.0.9']) fixture.writeAFinishedCopy(version);
/// const output = fixture.dryRun();
/// expect(thePathsWouldDelete(output)).toEqual(older);
/// ```
#[test]
fn the_dotted_names_keep_the_two_newest_and_the_older_two_are_named() {
    let fixture = Fixture::new("1.0.9");
    let mut older: BTreeSet<String> = BTreeSet::new();
    for version in ["1.0.1", "1.0.2"] {
        older.insert(fixture.write_a_finished_copy(version).display().to_string());
    }
    for version in ["1.0.8", "1.0.9"] {
        fixture.write_a_finished_copy(version);
    }
    let output: Output = fixture.dry_run();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        the_paths_it_would_delete(&output),
        older,
        "the two newest dotted names and the pinned one stay: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}
