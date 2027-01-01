//! What:
//!     Times `mvm --backend utm destroy <name>` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the SSH stand-in both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-utm-destroy-is.test.ts: alternate the Rust mvm and node cli.ts destroy.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-in exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;
/// Import the real home folder helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the filesystem calls that reset the stand-in's world each turn.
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
/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The made-up SSH alias the stand-in answers for.
const HOST_ALIAS: &str = "made-up-speed-mac";

/// The machine name the destroy ends each turn.
const MACHINE_NAME: &str = "yd-01";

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

/// Find Node on this test process's `PATH`.
fn node_on_path() -> PathBuf {
    let path = std::env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in std::env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

/// Reset the world so one turn ends one standing machine with its folder and key folder.
fn reset_turn(
    host_root: &Path,
    hosts: &Path,
    utm_rows: &Path,
    utm_data: &Path,
    root: &Path,
) -> String {
    let _ = fs::remove_dir_all(host_root);
    let _ = fs::remove_dir_all(utm_data);
    fs::create_dir_all(host_root).expect("the host root must be creatable");
    fs::create_dir_all(utm_data).expect("the utm data folder must be creatable");
    let notes: PathBuf = host_root.join("notes");
    fs::create_dir_all(notes.as_path()).expect("the notes folder must be creatable");
    let folder: String = format!("{}/attempt-1", host_root.display());
    fs::create_dir_all(Path::new(folder.as_str())).expect("the attempt folder must be creatable");
    let mut note = serde_json::Map::new();
    note.insert("attempt".to_owned(), Value::from("attempt-1"));
    note.insert("backend".to_owned(), Value::from("utm"));
    note.insert("computer".to_owned(), Value::from("made-up-computer"));
    note.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    note.insert("folder".to_owned(), Value::from(folder.as_str()));
    note.insert("machineId".to_owned(), Value::from("uuid-1"));
    note.insert("name".to_owned(), Value::from(MACHINE_NAME));
    note.insert("pid".to_owned(), Value::from(1));
    note.insert("state".to_owned(), Value::from("ready"));
    fs::write(
        notes.join("attempt-1.json").as_path(),
        Value::Object(note).to_string(),
    )
    .expect("the note file must be writable");
    let key_folder: PathBuf = utm_data.join("keys").join("uuid-1");
    fs::create_dir_all(key_folder.as_path()).expect("the key folder must be creatable");
    fs::write(key_folder.join("id_ed25519"), "made-up-key").expect("the key file must be writable");
    fs::write(utm_rows, "UUID Status Name\nuuid-1 started mvm-yd-01\n")
        .expect("the rows file must be writable");
    let script: PathBuf = root.join("utmctl-stand-in.sh");
    let rows_text: &str = utm_rows.to_str().expect("the rows path must be UTF-8");
    fs::write(
        script.as_path(),
        format!(
            "#!/bin/sh\nif [ \"$1\" = list ]; then\n  cat '{rows_text}'\nelif [ \"$1\" = delete ]; then\n  awk -v id=\"$2\" '$1 != id {{ print }}' '{rows_text}' > '{rows_text}.tmp' && mv '{rows_text}.tmp' '{rows_text}'\nfi\n"
        ),
    )
    .expect("the utmctl stand-in must be writable");
    fs::set_permissions(script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the utmctl stand-in must be executable");
    fs::write(
        hosts,
        format!("{{\"hosts\":{{\"{HOST_ALIAS}\":{{\"backends\":[\"utm\"]}}}}}}"),
    )
    .expect("the hosts file must be writable");
    let words: Vec<String> = vec![
        String::from("sh"),
        script
            .to_str()
            .expect("the utmctl script path must be UTF-8")
            .to_owned(),
    ];
    return serde_json::to_string(&words).expect("the utmctl command must encode as JSON");
}

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node executable that starts the direct arm and the stand-in.
    node: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` value naming the stand-in.
    ssh_command: String,
    /// The `MVM_UTMCTL_COMMAND` value naming the `utmctl` stand-in.
    utmctl_command: String,
    /// The home folder both programs read.
    home: PathBuf,
    /// The runtime folder the socket stands in.
    runtime: PathBuf,
    /// The stand-in state folder.
    state: PathBuf,
    /// The host root folder.
    host_root: PathBuf,
    /// This computer's UTM data folder.
    utm_data: PathBuf,
    /// The UTM rows file.
    utm_rows: PathBuf,
    /// The hosts file.
    hosts: PathBuf,
    /// The provider-record folder both read.
    records: PathBuf,
    /// The empty PATH folder both read.
    bin: PathBuf,
    /// The disposable root kept alive while the turns run.
    root: TempDir,
    /// The runtime folder kept alive while the turns run.
    _runtime: TempDir,
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    /// Reset one standing machine's world,
    /// run the call once through the Rust program or directly,
    /// and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let refreshed: String = reset_turn(
            self.host_root.as_path(),
            self.hosts.as_path(),
            self.utm_rows.as_path(),
            self.utm_data.as_path(),
            self.root.path(),
        );
        let started: Instant = Instant::now();
        let mut command: Command = if side == Side::Subject {
            let mut built = Command::new(BIN);
            built.args(["--backend", "utm", "destroy", MACHINE_NAME]);
            built
        } else {
            let mut direct = Command::new(self.node.as_path());
            direct.arg(self.script_path.as_path());
            direct.args(["--backend", "utm", "destroy", MACHINE_NAME]);
            direct
        };
        command.env_clear();
        command.env("HOME", self.home.as_os_str());
        command.env("PATH", self.bin.as_os_str());
        command.env("XDG_RUNTIME_DIR", self.runtime.as_os_str());
        command.env("MVM_FAKE_HOST_ALIAS", HOST_ALIAS);
        command.env("MVM_FAKE_SSH_DIR", self.state.as_os_str());
        command.env("MVM_HOST_ROOT_FOLDER", self.host_root.as_os_str());
        command.env("MVM_HOSTS_FILE", self.hosts.as_os_str());
        command.env("MVM_HOST_SSH_COMMAND", self.ssh_command.as_str());
        command.env("MVM_HOST_COMMAND_TIMEOUT_MS", "30000");
        command.env("MVM_HOST_CONNECTION_IDLE_SECONDS", "30");
        command.env("MVM_HOST_CONNECTION_PROBE_MS", "500");
        command.env("MVM_UTMCTL_COMMAND", self.utmctl_command.as_str());
        command.env("MVM_UTMCTL_TIMEOUT_MS", "30000");
        command.env("MVM_UTM_DATA_DIR", self.utm_data.as_os_str());
        command.env("MVM_PROVIDER_RECORDS_DIR", self.records.as_os_str());
        command.env("MONOCHROMATIC_WARN", "false");
        command.env("MONOCHROMATIC_LOG_CONSOLE", "off");
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert_eq!(stdout, "", "the timed program must print nothing");
        assert_eq!(
            stderr, "",
            "the timed program must print nothing on standard error"
        );
        assert_eq!(
            self.utmctl_command, refreshed,
            "the utmctl stand-in command must stay the same"
        );
        assert!(
            !self.host_root.join("notes").join("attempt-1.json").exists(),
            "the timed program must remove the note"
        );
        return elapsed;
    }
}

/// Answering `--backend utm destroy` takes at most a quarter more time than today's program alone.
#[test]
fn utm_destroy_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let node: PathBuf = node_on_path();
    let root: TempDir = Builder::new()
        .prefix("mvm-fast-utm-destroy-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the case folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let utm_data: PathBuf = root.path().join("utm-data");
    fs::create_dir_all(utm_data.as_path()).expect("the utm data folder must be creatable");
    let utm_rows: PathBuf = root.path().join("utm-rows.txt");
    let records: PathBuf = root.path().join("records");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("ud-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    let utmctl_command: String = reset_turn(
        host_root.as_path(),
        hosts.as_path(),
        utm_rows.as_path(),
        utm_data.as_path(),
        root.path(),
    );
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let ssh_command: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    let mut programs: Programs = Programs {
        script_path,
        node,
        ssh_command,
        utmctl_command,
        home,
        runtime,
        state,
        host_root,
        utm_data,
        utm_rows,
        hosts,
        records,
        bin,
        root,
        _runtime: runtime_dir,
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
    judged.expect_within("mvm --backend utm destroy answered in Rust");
}
