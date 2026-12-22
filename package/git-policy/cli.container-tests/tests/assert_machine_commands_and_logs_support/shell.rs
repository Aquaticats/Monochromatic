//! Disposable shell fixtures with a closed inert PATH for the shell-bound controls.

use git_policy_cli_container_tests::remote_machine_action_words::{
    CHANGED_SOURCES_LINE_START, RentedAction,
};
use git_policy_cli_container_tests::remote_machine_script::{
    tree_manifest_adoption_line_of, tree_steps_lines_of,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::fs;
use std::fs::File;
use std::fs::FileTimes;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};
use tempfile::TempDir;

/// The closed search path a fixture shell uses,
/// matching the TypeScript fixture environment.
pub const CLOSED_PATH: &str = "/usr/bin:/bin";

/// How far before a run a case sets a source changed while an earlier build ran.
pub const CHANGED_LONG_BEFORE_THE_BUILD_MS: u64 = 3_600_000;

/// How long one shell fixture may run.
pub const SHELL_BOUND: Duration = Duration::from_secs(60);

/// The owner-only mode a stand-in program carries.
pub const EXECUTABLE_MODE: u32 = 0o700;

/// The scratch folder one fixture owns under the package target directory.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-machine-commands-logs-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch folder");
}

/// The isolated environment a fixture child is given.
#[derive(Clone, Debug)]
pub struct ClosedEnvironment {
    pub home: PathBuf,
    pub runtime: PathBuf,
    pub cache: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
    pub temporary: PathBuf,
}

impl ClosedEnvironment {
    /// Make the environment folders inside one fixture root.
    pub fn new_within(root: &Path) -> Self {
        let home: PathBuf = root.join("home");
        let runtime: PathBuf = root.join("runtime");
        let cache: PathBuf = root.join("cache");
        let config: PathBuf = root.join("config");
        let data: PathBuf = root.join("data");
        let state: PathBuf = root.join("state");
        let temporary: PathBuf = root.join("tmp");
        for directory in [&home, &runtime, &cache, &config, &data, &state, &temporary] {
            fs::create_dir_all(directory.as_path()).expect("environment folder");
        }
        return Self {
            home,
            runtime,
            cache,
            config,
            data,
            state,
            temporary,
        };
    }

    /// The variables one child receives,
    /// with the given search path.
    pub fn pairs_with_path(&self, path_text: &str) -> Vec<(String, String)> {
        return vec![
            (String::from("HOME"), self.home.to_string_lossy().into_owned()),
            (
                String::from("XDG_RUNTIME_DIR"),
                self.runtime.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_CACHE_HOME"),
                self.cache.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_CONFIG_HOME"),
                self.config.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_DATA_HOME"),
                self.data.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_STATE_HOME"),
                self.state.to_string_lossy().into_owned(),
            ),
            (
                String::from("TMPDIR"),
                self.temporary.to_string_lossy().into_owned(),
            ),
            (
                String::from("TMP"),
                self.temporary.to_string_lossy().into_owned(),
            ),
            (String::from("LANG"), String::from("C.UTF-8")),
            (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
            (String::from("GIT_CONFIG_GLOBAL"), String::from("/dev/null")),
            (String::from("PATH"), path_text.to_owned()),
        ];
    }

    /// Clear the child environment and apply these variables.
    pub fn apply(
        &self,
        command: &mut Command,
        path_text: &str,
    ) {
        command.env_clear();
        for (name, value) in self.pairs_with_path(path_text) {
            command.env(name, value);
        }
    }
}

/// One fixture folder with a closed child environment and shell runner.
pub struct ShellFixture {
    root: TempDir,
    environment: ClosedEnvironment,
}

impl ShellFixture {
    /// Make one fixture root and its isolated environment folders.
    pub fn new(prefix: &str) -> Self {
        let root: TempDir = scratch_dir(prefix);
        let environment: ClosedEnvironment = ClosedEnvironment::new_within(root.path());
        return Self { root, environment };
    }

    /// The fixture's own root folder.
    pub fn root(&self) -> &Path {
        return self.root.path();
    }

    /// The isolated environment a child is given.
    pub fn environment(&self) -> &ClosedEnvironment {
        return &self.environment;
    }

    /// Run one shell program with a closed inert PATH,
    /// optionally led by stand-in folders.
    pub fn run_sh(
        &self,
        program: &str,
        leading_path: Option<&Path>,
    ) -> Output {
        let path_text: String = match leading_path {
            Some(folder) => format!("{}:{CLOSED_PATH}", folder.to_string_lossy()),
            None => CLOSED_PATH.to_owned(),
        };
        let mut command: Command = Command::new(OsStr::new("sh"));
        command.arg("-c").arg(program);
        self.environment.apply(&mut command, path_text.as_str());
        return output_of_within_bound(&mut command, SHELL_BOUND).expect("shell run finishes");
    }

    /// Write a file at the fixture's host path for one guest path.
    pub fn write_machine_file(
        &self,
        guest_path: &str,
        text: &str,
    ) -> PathBuf {
        let host_path: PathBuf = self.machine_host_path(guest_path);
        if let Some(parent) = host_path.parent() {
            fs::create_dir_all(parent).expect("machine file folder");
        }
        fs::write(host_path.as_path(), text.as_bytes()).expect("machine file");
        return host_path;
    }

    /// The host path that stands in for one guest path.
    pub fn machine_host_path(
        &self,
        guest_path: &str,
    ) -> PathBuf {
        return self
            .root()
            .join("machine")
            .join(guest_path.trim_start_matches('/'));
    }

    /// Write an executable stand-in program into one folder.
    pub fn write_program(
        &self,
        folder: &Path,
        name: &str,
        text: &str,
    ) -> PathBuf {
        fs::create_dir_all(folder).expect("program folder");
        let path: PathBuf = folder.join(name);
        fs::write(path.as_path(), text.as_bytes()).expect("program written");
        fs::set_permissions(path.as_path(), fs::Permissions::from_mode(EXECUTABLE_MODE))
            .expect("program mode");
        return path;
    }
}

/// What one run of a tree's own lines answered.
pub struct TreeRun {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

impl TreeRun {
    /// Both streams as the TypeScript fixture read them.
    pub fn output(&self) -> String {
        return format!("{}{}", self.stdout, self.stderr);
    }
}

/// One disposable machine root,
/// worktree and archive for tree-step controls.
pub struct TreeFixture {
    pub shell: ShellFixture,
    pub machine_root: PathBuf,
    pub worktree: PathBuf,
    pub archive_path: PathBuf,
}

impl TreeFixture {
    /// Make a worktree holding two sources and the archive path one call unpacks.
    pub fn new(prefix: &str) -> Self {
        let shell: ShellFixture = ShellFixture::new(prefix);
        let machine_root: PathBuf = shell.root().join("tree").join("machine");
        let worktree: PathBuf = shell.root().join("tree").join("worktree");
        let archive_path: PathBuf = shell.root().join("tree").join("subject.tar.gz");
        fs::create_dir_all(machine_root.as_path()).expect("machine root");
        fs::create_dir_all(worktree.join("src").as_path()).expect("worktree src");
        fs::write(worktree.join("src").join("a.rs"), "one\n").expect("a.rs");
        fs::write(worktree.join("src").join("b.rs"), "two\n").expect("b.rs");
        return Self {
            shell,
            machine_root,
            worktree,
            archive_path,
        };
    }

    /// Make the archive from the worktree's two sources.
    pub fn archive_worktree(&self) {
        let mut command: Command = Command::new(OsStr::new("tar"));
        command
            .arg("--create")
            .arg("--gzip")
            .arg("--file")
            .arg(self.archive_path.as_path())
            .arg("--directory")
            .arg(self.worktree.as_path())
            .arg("src");
        self.shell
            .environment()
            .apply(&mut command, CLOSED_PATH);
        let output: Output =
            output_of_within_bound(&mut command, SHELL_BOUND).expect("tar finishes");
        assert!(
            output.status.success(),
            "fixture tar exited {:?}: {}{}",
            output.status.code(),
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }

    /// Run the tree's own lines in the fixture shell.
    pub fn run_steps(
        &self,
        action: RentedAction,
        adopt: bool,
    ) -> TreeRun {
        let mut program_lines: Vec<String> = vec![String::from("set -eu")];
        program_lines.extend(tree_steps_lines_of(
            self.machine_root.to_string_lossy().as_ref(),
            self.archive_path.to_string_lossy().as_ref(),
            action,
            None,
        ));
        if adopt {
            program_lines.push(tree_manifest_adoption_line_of(
                self.machine_root.to_string_lossy().as_ref(),
                action,
            ));
        }
        let program: String = program_lines.join("\n");
        let output: Output = self.shell.run_sh(program.as_str(), None);
        return TreeRun {
            status: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        };
    }

    /// Plant the stand-in file Cargo writes as its build output.
    pub fn plant_build_output(&self) -> PathBuf {
        let build_output: PathBuf = self.machine_root.join("dep-info-of-the-build");
        fs::write(build_output.as_path(), []).expect("build output");
        return build_output;
    }

    /// The machine's copy of one repository-relative file.
    pub fn repository_file(
        &self,
        relative: &str,
    ) -> PathBuf {
        return self.machine_root.join("repository").join(relative);
    }
}

/// The line a call prints about the sources whose content changed,
/// or that none did.
pub fn changed_sources_line(output: &str) -> String {
    for line in output.split('\n') {
        if line.starts_with(CHANGED_SOURCES_LINE_START) {
            return line.to_owned();
        }
    }
    panic!("no line starts '{CHANGED_SOURCES_LINE_START}':\n{output}");
}

/// Set a file's time to a whole number of seconds ago,
/// as an archive keeps it.
pub fn set_time_of(
    path: &Path,
    milliseconds_ago: u64,
) {
    let elapsed: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .saturating_sub(Duration::from_millis(milliseconds_ago));
    let changed_at: SystemTime = UNIX_EPOCH + Duration::from_secs(elapsed.as_secs());
    let file: File = fs::File::options()
        .write(true)
        .open(path)
        .expect("fixture file opens for times");
    file.set_times(
        FileTimes::new()
            .set_accessed(changed_at)
            .set_modified(changed_at),
    )
    .expect("fixture file times are set");
}

/// The modification time of a file in milliseconds since the epoch.
pub fn modified_milliseconds(path: &Path) -> f64 {
    let modified: SystemTime = fs::metadata(path)
        .expect("file metadata")
        .modified()
        .expect("file modified time");
    let elapsed: Duration = modified
        .duration_since(UNIX_EPOCH)
        .expect("file time after epoch");
    return elapsed.as_secs_f64() * 1_000.0;
}
