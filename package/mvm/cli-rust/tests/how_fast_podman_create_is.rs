//! What:
//!     Times `mvm --backend podman create <name>` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the Podman stand-in both use.
//! Why:
//!     The command is now answered without starting Node,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-podman-create-is.test.ts: alternate the Rust mvm and node cli.ts create.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the filesystem calls that write the stand-in and its folders.
use std::fs;
/// Import `PermissionsExt` to make the stand-in script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts one program.
use std::process::Command;
/// Import the clock span types.
use std::time::{
    Duration,
    Instant,
};

/// Import the comparison of two programs that take turns.
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import what the subject is held to.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The warm-up rounds thrown away before counting.
const WARM_UP_ROUNDS: usize = 1;

/// The counted rounds before the first verdict.
const COUNTED_ROUNDS: usize = 20;

/// The counted rounds at most before a failing verdict.
const COUNTED_ROUNDS_AT_MOST: usize = 30;

/// Most times the Rust program may take what the direct program takes.
const MOST_TIMES_DIRECT: f64 = 1.25;

/// Most the two control arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// Write the stand-in script both programs start as Podman.
/// What:
///     `fn write_stand_in(bin: &Path) -> String` writes an executable shell script that answers `ps` with an empty list
///     and every other command with success.
///     Its sibling is the test's `make_sandbox` in `podman_create/support.rs`.
/// Why:
///     Both arms pay the same stand-in start and need no state to time the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = `#!/bin/sh\nif [ "$1" = "ps" ]; then printf '[]\\n'; fi\nexit 0\n`;
/// ```
fn write_stand_in(bin: &Path) -> String {
    let script: PathBuf = bin.join("podman-create-stand-in");
    fs::write(
        script.as_path(),
        "#!/bin/sh\nif [ \"$1\" = \"ps\" ]; then printf '[]\\n'; fi\nexit 0\n",
    )
    .expect("the stand-in must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the stand-in must be executable");
    return script
        .to_str()
        .expect("the stand-in path must be UTF-8")
        .to_owned();
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// The `MVM_PODMAN_COMMAND` value naming the stand-in.
    podman_command: String,
    /// The folder holding both programs' home.
    home: PathBuf,
    /// The folder with no lock file above it.
    nolock: PathBuf,
    /// The provider-record folder both programs read.
    records: PathBuf,
    /// The disposable root kept alive while the turns run.
    _root: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Run the call once through the Rust program or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "podman", "create", "pc-fast"]);
            built
        } else {
            let mut direct = Command::new("node");
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "podman", "create", "pc-fast"]);
            direct
        };
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("PATH", std::env::var_os("PATH").unwrap_or_default());
        command.env("MVM_PODMAN_COMMAND", self.podman_command.as_str());
        command.env("MVM_DEV_TOOLS_LOCK_ROOT", self.nolock.as_os_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert!(
            stderr.contains("is a container on this workstation (podman)"),
            "the timed program must print today's note: {stderr:?}"
        );
        return elapsed;
    }
}

/// Answering `--backend podman create` takes at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts create in turns', () => { ... });
/// ```
#[test]
fn podman_create_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-podman-create-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let nolock: PathBuf = PathBuf::from("/");
    let records: PathBuf = root.path().join("provider-records");
    let stand_in: String = write_stand_in(bin.as_path());
    let podman_command: String =
        serde_json::to_string(&[stand_in]).expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        podman_command,
        home,
        nolock,
        records,
        _root: root,
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DIRECT,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    judged.expect_within("mvm --backend podman create answered in Rust");
}
