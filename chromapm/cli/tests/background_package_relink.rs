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
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        let fixture = Fixture {
            directory,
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
        return self.directory.path().join("copy");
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
