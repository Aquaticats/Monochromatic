//! What:
//! The controls of a background install over a copied folder's pnpm links:
//! the worker relinks links that still lead to the source folder,
//! a killed worker leaves work the next install finishes,
//! and a folder whose links already lead into itself is only read.
//! Why:
//! A copy of a checkout keeps symbolic links that name the source checkout,
//! so the background worker must rewrite them in the new folder,
//! survive being killed part way,
//! and leave a folder that needs no relink untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = runChromapm(['install', '--frozen-lockfile', '--background']);
//! await waitForTheWorker(); expect(readLink(link)).toContain(destination);
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Imports the signal call that kills a worker part way through.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Imports the file-system module that builds the fixture and reads its links.
use std::fs;
/// Imports the permission bits that make a stand-in program executable.
use std::os::unix::fs::PermissionsExt;
/// Imports the symbolic-link call the fixture uses for its copied pnpm link.
use std::os::unix::fs::symlink;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the process types the controls start and read.
use std::process::{
    Command,
    Output,
};
/// Imports the clock for each bounded wait.
use std::time::{
    Duration,
    Instant,
};

/// Imports the plan and lock reader and writer,
/// so the fixture signs its lock as the program does.
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
/// Imports the scope kind the lock names.
use chromapm::toolchain::scope::ScopeKind;

/// The plan the fixture writes:
/// an empty tool list,
/// so no download competes with the relink.
const PLAN: &str = r#"{"schemaVersion": 1, "tools": {}}"#;

/// The unsigned lock matching `PLAN`,
/// signed by the fixture through `render_lock`.
const UNSIGNED_LOCK: &str =
    r#"{"schemaVersion": 1, "generatedFrom": "chromapm.plan.jsonc", "tools": {}}"#;

/// The line the install prints before the worker relinks packages.
const RELINKING_LINE: &str = "relinking packages in the background";

/// What:
/// A disposable home,
/// a source folder holding pnpm link layout,
/// and a copy of that folder carrying links that still name the source.
/// Why:
/// Every control starts from the same copied folder and only changes the stand-in pnpm it puts on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { directory: TempDir; home: string; source: string; copy: string; bin: string };
/// ```
struct Fixture {
    /// The disposable directory holding every path of one control.
    directory: tempfile::TempDir,
    /// The copy's path below the disposable directory.
    copy_relative: PathBuf,
}

impl Fixture {
    /// Builds the source folder,
    /// copies it with `cp --archive` into `copy`,
    /// and writes the plan and signed lock in the copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fixture = new Fixture('#!/bin/sh\n');
    /// expect(readLink(fixture.copy + '/node_modules/dep')).toBe(fixture.source + '/node_modules/.pnpm/dep');
    /// ```
    fn new() -> Fixture {
        return Fixture::with_copy_at(Path::new("copy"));
    }

    /// Builds the same fixture with the copy at `copy_relative`,
    /// so a test can put the copy at another depth than the source.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fixture = Fixture.withCopyAt('kept/copy');
    /// ```
    fn with_copy_at(copy_relative: &Path) -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let fixture = Fixture {
            directory,
            copy_relative: copy_relative.to_path_buf(),
        };
        fs::create_dir_all(fixture.home()).expect("make the home");
        fs::create_dir_all(fixture.bin()).expect("make the stand-in folder");
        fs::create_dir_all(fixture.source().join("node_modules/.pnpm/dep"))
            .expect("make the source package");
        fs::write(
            fixture.source().join("node_modules/.pnpm/dep/index.js"),
            b"module.exports = 1;\n",
        )
        .expect("write the package file");
        fs::write(
            fixture.source().join("pnpm-lock.yaml"),
            b"lockfileVersion: '9.0'\n",
        )
        .expect("write the pnpm lockfile");
        symlink(
            fixture.source().join("node_modules/.pnpm/dep"),
            fixture.source().join("node_modules/dep"),
        )
        .expect("make the source link");
        if let Some(parent) = fixture.copy().parent() {
            fs::create_dir_all(parent).expect("make the copy's parent folder");
        }
        let status = Command::new("cp")
            .args(["--archive"])
            .arg(fixture.source())
            .arg(fixture.copy())
            .status()
            .expect("start cp");
        assert!(status.success(), "cp copies the fixture folder");
        let parsed = parse_lock(ScopeKind::Repo, UNSIGNED_LOCK, "the fixture lock")
            .expect("the fixture lock parses");
        fs::write(fixture.copy().join("chromapm.plan.jsonc"), PLAN).expect("write the plan");
        fs::write(
            fixture.copy().join("chromapm.lock.json"),
            render_lock(&parsed.lock),
        )
        .expect("write the signed lock");
        fixture.write_pnpm(relinking_pnpm());
        return fixture;
    }

    /// The disposable home.
    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    /// The folder that holds the stand-in pnpm.
    fn bin(&self) -> PathBuf {
        return self.directory.path().join("bin");
    }

    /// The folder the copy is made from.
    fn source(&self) -> PathBuf {
        return self.directory.path().join("source");
    }

    /// The copied folder the install runs in.
    fn copy(&self) -> PathBuf {
        return self.directory.path().join(self.copy_relative.as_path());
    }

    /// The file the stand-in pnpm appends its argument line to.
    fn calls(&self) -> PathBuf {
        return self.directory.path().join("pnpm-calls");
    }

    /// The file the stand-in pnpm writes when its first run starts.
    fn started(&self) -> PathBuf {
        return self.directory.path().join("pnpm-started");
    }

    /// The file that releases the first stand-in pnpm from its wait.
    fn release(&self) -> PathBuf {
        return self.directory.path().join("pnpm-release");
    }

    /// The file that names the first stand-in pnpm's process id.
    fn tool_pid(&self) -> PathBuf {
        return self.directory.path().join("pnpm-pid");
    }

    /// Writes an executable stand-in pnpm with `body` after its argument record.
    fn write_pnpm(
        &self,
        body: &str,
    ) {
        let path: PathBuf = self.bin().join("pnpm");
        fs::write(
            &path,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n{body}\n",
                self.calls().display()
            ),
        )
        .expect("write the stand-in pnpm");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .expect("make the stand-in executable");
    }

    /// Runs the built command in the copy with a cleared environment.
    fn run(
        &self,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(self.copy())
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin().display()))
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .output()
            .expect("run chromapm");
    }

    /// The fetch record folder under the disposable home.
    fn fetch_folder(&self) -> PathBuf {
        return self
            .home()
            .join(".local/share/monochromatic-dev/chromapm/fetches");
    }

    /// The names of the files a background worker keeps under the home.
    fn fetch_files(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.fetch_folder()) else {
            return Vec::new();
        };
        return entries
            .flatten()
            .map(|entry| return entry.file_name().to_string_lossy().into_owned())
            .collect();
    }

    /// Waits until the worker removed its record and lock,
    /// the event that says its work ended.
    fn wait_for_the_worker_event(&self) {
        let started = Instant::now();
        loop {
            if self.fetch_files().is_empty() {
                return;
            }
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "the worker never removed its record: {:?}",
                self.fetch_files()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Reads the worker's process id from the one JSON record.
    fn worker_pid(&self) -> Option<u32> {
        for name in self.fetch_files() {
            if !name.ends_with(".json") {
                continue;
            }
            let text: String =
                fs::read_to_string(self.fetch_folder().join(name)).unwrap_or_default();
            let value: serde_json::Value = text.parse().unwrap_or_default();
            if let Some(pid) = value
                .get("worker_pid")
                .and_then(|candidate| return candidate.as_u64())
                && pid != 0
            {
                return Some(u32::try_from(pid).expect("pid fits"));
            }
        }
        return None;
    }
}

impl Drop for Fixture {
    /// Stops any stand-in pnpm or worker a failed control left running.
    fn drop(&mut self) {
        let _ = fs::write(self.release(), b"abort");
        if let Ok(text) = fs::read_to_string(self.tool_pid())
            && let Ok(raw) = text.trim().parse::<i32>()
            && let Some(tool_pid) = Pid::from_raw(raw)
        {
            let _ = kill_process(tool_pid, Signal::KILL);
        }
        if let Some(worker_pid) = self.worker_pid()
            && let Some(worker) = Pid::from_raw(worker_pid as i32)
        {
            let _ = kill_process(worker, Signal::KILL);
        }
    }
}

/// Recursively reads every symbolic link under `folder`
/// and answers their resolved targets,
/// without following a link while walking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targets = linksUnder(folder).map((link) => realpath(dirname(link) + '/' + readlink(link)));
/// ```
fn resolved_links_under(folder: &Path) -> Vec<PathBuf> {
    let mut links: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current)
            .expect("read node_modules entry")
            .flatten()
        {
            let path: PathBuf = entry.path();
            let kind = entry.file_type().expect("read entry kind");
            if kind.is_symlink() {
                let target: PathBuf = fs::read_link(&path).expect("read link target");
                let joined: PathBuf = match target.is_absolute() {
                    true => target,
                    false => path.parent().expect("link parent").join(target),
                };
                links.push(fs::canonicalize(&joined).expect("resolve link target"));
            } else if kind.is_dir() {
                pending.push(path);
            }
        }
    }
    return links;
}

/// The stand-in pnpm that rewrites each copied link to the folder's own `.pnpm` directory.
fn relinking_pnpm() -> &'static str {
    return r#"for link in node_modules/*; do
  [ -L "$link" ] || continue
  name=${link##*/}
  rm "$link"
  ln -s ".pnpm/$name" "$link"
done"#;
}

/// The virtual store path a fixture source writes in its `.modules.yaml`:
/// the climb from `<directory>/source/node_modules` to `<directory>/home/.local/share/pnpm/store/v11/links`.
const STALE_VIRTUAL_STORE_DIR: &str = "../../home/.local/share/pnpm/store/v11/links";

/// The virtual store path the fixture copy one level deeper needs:
/// the climb from `<directory>/kept/copy/node_modules` to `<directory>/home/.local/share/pnpm/store/v11/links`.
const RELINKED_VIRTUAL_STORE_DIR: &str = "../../../home/.local/share/pnpm/store/v11/links";

/// Writes the copy's `.modules.yaml` in the pretty JSON shape pnpm 12 writes
/// (`write_modules_manifest` in `pnpm/crates/modules-yaml/src/lib.rs` at pnpm 12.31.0),
/// with `virtualStoreDir` the value a source at the shallower place wrote.
fn write_the_modules_file(
    fixture: &Fixture,
    virtual_store_dir: &str,
) {
    let store_dir: PathBuf = fixture.home().join(".local/share/pnpm/store/v11");
    let text: String = format!(
        "{{\n  \"storeDir\": \"{}\",\n  \"virtualStoreDir\": \"{virtual_store_dir}\",\n  \"virtualStoreDirMaxLength\": 120\n}}\n",
        store_dir.display()
    );
    fs::write(fixture.copy().join("node_modules/.modules.yaml"), text)
        .expect("write the copied modules file");
    fs::create_dir_all(fixture.home().join(".local/share/pnpm/store/v11/links"))
        .expect("make the store links folder");
}

/// The stand-in pnpm's body:
/// run `relink` and then write `virtual_store_dir` into `.modules.yaml`,
/// the way pnpm rewrites the file after a relink.
fn pnpm_that_writes_the_virtual_store(
    relink: &str,
    virtual_store_dir: &str,
) -> String {
    return format!(
        "{relink}\nprintf '{{\"virtualStoreDir\":\"%s\"}}\\n' '{virtual_store_dir}' > node_modules/.modules.yaml\n"
    );
}

/// What:
/// A copy whose direct links point at pnpm's store by absolute paths,
/// as a file-by-file copy leaves them,
/// is relinked when its `.modules.yaml` still names the old place's relative virtual store;
/// the next install only reads it,
/// and an unparsable file does not refuse one.
/// Why:
/// Such a copy keeps no direct link outside the folder and pnpm's store,
/// so the direct-link check misses it while `pnpm run` fails with `ERR_PNPM_UNEXPECTED_VIRTUAL_STORE`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = Fixture.withCopyAt('kept/copy');
/// writeModulesFile(fixture, STALE); fixture.run(install); expect(stdout).toContain(RELINKING_LINE);
/// fixture.waitForTheWorkerEvent(); const calls = read(callsFile);
/// const second = fixture.run(install); expect(second.stdout).not.toContain(RELINKING_LINE); expect(read(callsFile)).toBe(calls);
/// writeFile(modules, 'not a modules file'); const third = fixture.run(install); expect(third.status).toBe(0); expect(third.stdout).not.toContain(RELINKING_LINE);
/// ```
#[test]
fn a_background_install_relinks_a_copy_whose_modules_file_names_an_old_virtual_store() {
    let fixture = Fixture::with_copy_at(Path::new("kept/copy"));
    let store_dep: PathBuf = fixture.home().join(".local/share/pnpm/store/v11/links/dep");
    fs::create_dir_all(&store_dep).expect("make the store package");
    fs::write(store_dep.join("index.js"), b"module.exports = 1;\n")
        .expect("write the store package file");
    let root_link: PathBuf = fixture.copy().join("node_modules/dep");
    fs::remove_file(&root_link).expect("remove the copied source link");
    symlink(&store_dep, &root_link).expect("link the root package into pnpm's store");
    write_the_modules_file(&fixture, STALE_VIRTUAL_STORE_DIR);
    assert!(
        !fixture
            .copy()
            .join("node_modules")
            .join(STALE_VIRTUAL_STORE_DIR)
            .exists(),
        "the stale relative virtual store must lead nowhere"
    );
    assert!(
        fixture
            .copy()
            .join("node_modules")
            .join(RELINKED_VIRTUAL_STORE_DIR)
            .is_dir(),
        "the relinked relative virtual store must name the store links folder"
    );
    let body: String =
        pnpm_that_writes_the_virtual_store(relinking_pnpm(), RELINKED_VIRTUAL_STORE_DIR);
    fixture.write_pnpm(body.as_str());
    let first = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&first.stdout),
        String::from_utf8_lossy(&first.stderr)
    );
    let first_stdout: String = String::from_utf8_lossy(&first.stdout).into_owned();
    assert!(first_stdout.contains(RELINKING_LINE), "{first_stdout}");
    fixture.wait_for_the_worker_event();
    let modules: String = fs::read_to_string(fixture.copy().join("node_modules/.modules.yaml"))
        .expect("read the relinked modules file");
    assert!(
        modules.contains(RELINKED_VIRTUAL_STORE_DIR),
        "the relinked modules file did not name the right virtual store: {modules}"
    );
    let calls: String = fs::read_to_string(fixture.calls()).expect("read pnpm calls");
    let second = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&second.stdout),
        String::from_utf8_lossy(&second.stderr)
    );
    let second_stdout: String = String::from_utf8_lossy(&second.stdout).into_owned();
    assert!(
        !second_stdout.contains(RELINKING_LINE),
        "the relinked copy relinked again: {second_stdout}"
    );
    assert_eq!(
        fs::read_to_string(fixture.calls()).expect("read pnpm calls after the second call"),
        calls,
        "pnpm ran on a copy whose virtual store already resolves right"
    );
    fs::write(
        fixture.copy().join("node_modules/.modules.yaml"),
        b"not a modules file\n",
    )
    .expect("break the modules file");
    let third = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        third.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&third.stdout),
        String::from_utf8_lossy(&third.stderr)
    );
    let third_stdout: String = String::from_utf8_lossy(&third.stdout).into_owned();
    assert!(
        !third_stdout.contains(RELINKING_LINE),
        "an unparsable modules file refused or relinked the install: {third_stdout}"
    );
    assert_eq!(
        fs::read_to_string(fixture.calls()).expect("read pnpm calls after the third call"),
        calls,
        "pnpm ran on an unparsable modules file"
    );
    let external_store: PathBuf = fixture.directory.path().join("external-store");
    fs::create_dir_all(&external_store).expect("make a virtual store outside the folder");
    write_the_modules_file(&fixture, external_store.to_string_lossy().as_ref());
    let fourth = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        fourth.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&fourth.stdout),
        String::from_utf8_lossy(&fourth.stderr)
    );
    let fourth_stdout: String = String::from_utf8_lossy(&fourth.stdout).into_owned();
    assert!(
        !fourth_stdout.contains(RELINKING_LINE),
        "a virtual store that stands outside the folder was relinked: {fourth_stdout}"
    );
    assert_eq!(
        fs::read_to_string(fixture.calls()).expect("read pnpm calls after the fourth call"),
        calls,
        "pnpm ran on a folder whose virtual store stands where its absolute path says"
    );
}

/// What:
/// A copy whose root link points inside itself while a link below the root still leads into the source folder
/// is relinked when its `.modules.yaml` names the old place's virtual store.
/// Why:
/// The direct-link check reads only the entries directly under `node_modules`,
/// and a copy at another depth leaves links below the root wrong while its root link looks right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = Fixture.withCopyAt('kept/copy'); fixture.rootDep = '.pnpm/dep';
/// symlink(sourceDep, 'package/one/node_modules/dep'); writeModulesFile(fixture, STALE);
/// expect(fixture.run(install).stdout).toContain(RELINKING_LINE);
/// fixture.waitForTheWorkerEvent(); expect(realpath('package/one/node_modules/dep')).toStartWith(realpath(copy));
/// ```
#[test]
fn a_background_install_relinks_a_copy_whose_links_only_below_the_root_leave_it() {
    let fixture = Fixture::with_copy_at(Path::new("kept/copy"));
    let root_link: PathBuf = fixture.copy().join("node_modules/dep");
    fs::remove_file(&root_link).expect("remove the copied source link");
    symlink(".pnpm/dep", &root_link).expect("make the root link point inside the copy");
    let nested_modules: PathBuf = fixture.copy().join("package/one/node_modules");
    fs::create_dir_all(&nested_modules).expect("make the package's modules folder");
    let nested_link: PathBuf = nested_modules.join("dep");
    symlink(
        fixture.source().join("node_modules/.pnpm/dep"),
        &nested_link,
    )
    .expect("make the nested link point into the source folder");
    write_the_modules_file(&fixture, STALE_VIRTUAL_STORE_DIR);
    let relink: String = format!(
        "{}\nrm package/one/node_modules/dep\nln -s ../../../node_modules/.pnpm/dep package/one/node_modules/dep",
        relinking_pnpm()
    );
    let body: String =
        pnpm_that_writes_the_virtual_store(relink.as_str(), RELINKED_VIRTUAL_STORE_DIR);
    fixture.write_pnpm(body.as_str());
    let first = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&first.stdout),
        String::from_utf8_lossy(&first.stderr)
    );
    let first_stdout: String = String::from_utf8_lossy(&first.stdout).into_owned();
    assert!(first_stdout.contains(RELINKING_LINE), "{first_stdout}");
    fixture.wait_for_the_worker_event();
    let copy: PathBuf = fs::canonicalize(fixture.copy()).expect("resolve copy");
    let resolved: PathBuf = fs::canonicalize(&nested_link).expect("resolve the nested link");
    assert!(
        resolved.starts_with(&copy),
        "the nested link target {} leaves the copy {}",
        resolved.display(),
        copy.display()
    );
    let calls: String = fs::read_to_string(fixture.calls()).expect("read pnpm calls");
    let second = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&second.stdout),
        String::from_utf8_lossy(&second.stderr)
    );
    let second_stdout: String = String::from_utf8_lossy(&second.stdout).into_owned();
    assert!(
        !second_stdout.contains(RELINKING_LINE),
        "the relinked copy relinked again: {second_stdout}"
    );
    assert_eq!(
        fs::read_to_string(fixture.calls()).expect("read pnpm calls after the second call"),
        calls,
        "pnpm ran on a copy whose links already lead inside it"
    );
}

/// What:
/// A background install over a copied folder relinks its pnpm links into the copy.
/// Why:
/// The copy's links still name the source folder until the worker relinks them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = fixture.run(['install', '--frozen-lockfile', '--background']);
/// expect(run.stdout).toContain(RELINKING_LINE); fixture.waitForTheWorkerEvent();
/// expect(resolvedLinksUnder(copy).every((target) => target.startsWith(realpath(copy)))).toBe(true);
/// ```
#[test]
fn a_background_install_relinks_the_pnpm_links_of_a_copied_folder() {
    let fixture = Fixture::new();
    let run = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout: String = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(stdout.contains(RELINKING_LINE), "{stdout}");
    fixture.wait_for_the_worker_event();
    let copy: PathBuf = fs::canonicalize(fixture.copy()).expect("resolve copy");
    let links: Vec<PathBuf> = resolved_links_under(&fixture.copy().join("node_modules"));
    assert!(!links.is_empty(), "the fixture holds a link");
    for target in &links {
        assert!(
            target.starts_with(&copy),
            "link target {} leaves the copy {}",
            target.display(),
            copy.display()
        );
    }
    let source: PathBuf = fs::canonicalize(fixture.source()).expect("resolve source");
    let source_link: PathBuf =
        fs::canonicalize(fixture.source().join("node_modules/dep")).expect("resolve source link");
    assert!(
        source_link.starts_with(&source),
        "the source link stayed in the source"
    );
}

/// What:
/// A worker killed half way leaves work the next background install finishes.
/// Why:
/// The record stays with an unfinished relink and the next install starts a worker again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.run(['install', '--frozen-lockfile', '--background']);
/// await waitFor(started); kill(workerPid); release('abort');
/// const next = fixture.run(['install', '--frozen-lockfile', '--background']);
/// fixture.waitForTheWorkerEvent(); expect(linkTarget).toContain(copy);
/// ```
#[test]
fn a_killed_worker_leaves_the_relink_for_the_next_call_to_finish() {
    let fixture = Fixture::new();
    let body: String = format!(
        r#"if [ ! -e '{started}' ]; then
  : > '{started}'
  echo $$ > '{pid}'
  while [ ! -e '{release}' ]; do sleep 0.02; done
  if [ "$(cat '{release}')" = abort ]; then exit 1; fi
fi
{relink}"#,
        started = fixture.started().display(),
        pid = fixture.tool_pid().display(),
        release = fixture.release().display(),
        relink = relinking_pnpm(),
    );
    fixture.write_pnpm(&body);
    let first = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&first.stdout),
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        String::from_utf8_lossy(&first.stdout).contains(RELINKING_LINE),
        "{}",
        String::from_utf8_lossy(&first.stdout)
    );
    let started = Instant::now();
    while !fixture.started().exists() || !fixture.tool_pid().exists() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the stand-in pnpm never started"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let worker_started = Instant::now();
    let worker_pid: u32 = loop {
        if let Some(pid) = fixture.worker_pid() {
            break pid;
        }
        assert!(
            worker_started.elapsed() < Duration::from_secs(5),
            "the record never named the worker"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    kill_process(
        Pid::from_raw(worker_pid as i32).expect("worker pid"),
        Signal::KILL,
    )
    .expect("kill the worker");
    let tool_pid: u32 = fs::read_to_string(fixture.tool_pid())
        .expect("read tool pid")
        .trim()
        .parse()
        .expect("tool pid is a number");
    fs::write(fixture.release(), b"abort").expect("release the first pnpm");
    let released = Instant::now();
    while Path::new(&format!("/proc/{tool_pid}")).exists() {
        assert!(
            released.elapsed() < Duration::from_secs(5),
            "the first pnpm stayed alive"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    while Path::new(&format!("/proc/{worker_pid}")).exists() {
        assert!(
            released.elapsed() < Duration::from_secs(5),
            "the killed worker stayed alive"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let copy_text: String = fixture.copy().to_string_lossy().into_owned();
    let status = fixture.run(&["fetch", "status", "--folder", copy_text.as_str()]);
    assert_eq!(status.status.code(), Some(0));
    let status_text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&status.stdout),
        String::from_utf8_lossy(&status.stderr)
    );
    assert!(
        status_text.contains("relinking packages")
            && status_text.contains("the worker ended before it was done"),
        "{status_text}"
    );
    let next = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        next.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&next.stdout),
        String::from_utf8_lossy(&next.stderr)
    );
    assert!(
        String::from_utf8_lossy(&next.stdout).contains(RELINKING_LINE),
        "{}",
        String::from_utf8_lossy(&next.stdout)
    );
    fixture.wait_for_the_worker_event();
    let copy: PathBuf = fs::canonicalize(fixture.copy()).expect("resolve copy");
    let links: Vec<PathBuf> = resolved_links_under(&fixture.copy().join("node_modules"));
    assert!(!links.is_empty(), "the fixture holds a link");
    for target in &links {
        assert!(
            target.starts_with(&copy),
            "link target {} leaves the copy {}",
            target.display(),
            copy.display()
        );
    }
}

/// What:
/// A folder whose links already lead into itself is only read by a background install.
/// Why:
/// After one relink the links no longer lead to another folder,
/// so a later install must not start pnpm or rewrite them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.run(['install', '--frozen-lockfile', '--background']); fixture.waitForTheWorkerEvent();
/// const target = readLink(link); const calls = lines(fixture.calls());
/// const second = fixture.run(['install', '--frozen-lockfile', '--background']);
/// expect(second.stdout).not.toContain(RELINKING_LINE); expect(readLink(link)).toBe(target);
/// expect(lines(fixture.calls()).length).toBe(calls.length);
/// ```
#[test]
fn a_folder_whose_links_already_lead_inside_it_is_only_read() {
    let fixture = Fixture::new();
    let first = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&first.stdout),
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        String::from_utf8_lossy(&first.stdout).contains(RELINKING_LINE),
        "{}",
        String::from_utf8_lossy(&first.stdout)
    );
    fixture.wait_for_the_worker_event();
    let link: PathBuf = fixture.copy().join("node_modules/dep");
    let target: PathBuf = fs::read_link(&link).expect("read relinked target");
    let calls: String = fs::read_to_string(fixture.calls()).expect("read pnpm calls");
    let second = fixture.run(&["install", "--frozen-lockfile", "--background"]);
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&second.stdout),
        String::from_utf8_lossy(&second.stderr)
    );
    let second_stdout: String = String::from_utf8_lossy(&second.stdout).into_owned();
    assert!(
        !second_stdout.contains(RELINKING_LINE),
        "a folder whose links lead inside it relinked again: {second_stdout}"
    );
    assert_eq!(
        fs::read_link(&link).expect("read target after second call"),
        target,
        "the link changed on a call that should only read it"
    );
    assert_eq!(
        fs::read_to_string(fixture.calls()).expect("read pnpm calls after second call"),
        calls,
        "pnpm ran on a folder whose links already lead inside it"
    );
}
