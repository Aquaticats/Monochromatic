//! What:
//!     Times `mvm --backend gcloud exec` answered by this program against today's TypeScript program run directly,
//!     in turns on the clock,
//!     over the same Compute Engine and ssh stand-ins both use.
//! Why:
//!     The command is now answered without starting Node for its own logic,
//!     and the timing shows it is not slower than today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-gcloud-exec-is.test.ts: alternate the Rust mvm and node cli.ts exec.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the program under test and the stand-ins exist on Unix alone.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Declare the shared sandbox and stand-ins;
/// this binary uses only the subset the timed call needs.
#[allow(dead_code)]
mod gcloud_exec_support;

/// Import the shared helpers.
use gcloud_exec_support::{
    BIN,
    NAME,
    Sandbox,
    TestServer,
    clear_requests,
    gcloud_calls,
    make_sandbox,
    node_on_path,
    open_kept_connection,
    ordinary_instance,
    program_command,
    ssh_calls,
    start_server,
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
/// Import the filesystem calls that reset the sandbox between turns.
use std::fs;
/// Import the owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the clock types.
use std::time::{
    Duration,
    Instant,
};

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

/// The two programs that take turns and the environment both read.
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
    /// Node's absolute path for the control arm.
    node_path: PathBuf,
    /// The stand-in server both programs talk to.
    _server: TestServer,
    /// The sandbox the Rust program reads.
    rust_sandbox: Sandbox,
    /// The sandbox today's program reads.
    ts_sandbox: Sandbox,
}

/// Clear one turn's logs so every turn starts alike while the kept connection still stands.
fn reset_sandbox(sandbox: &Sandbox) {
    for file in ["ssh-calls.jsonl", "gcloud-calls.jsonl", "guest-ran.jsonl"] {
        fs::remove_file(sandbox.state.join(file)).ok();
    }
    fs::remove_dir_all(sandbox.state.join("guest")).ok();
    fs::remove_file(sandbox.node_marker.as_path()).ok();
    fs::remove_file(sandbox.node_args.as_path()).ok();
}

/// Time one turn of the named side.
impl TimeASide for Programs {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let sandbox: &Sandbox = if side == Side::Subject {
            &self.rust_sandbox
        } else {
            &self.ts_sandbox
        };
        reset_sandbox(sandbox);
        clear_requests(&self._server);
        let args: [&str; 4] = ["exec", NAME, "--", "true"];
        let mut command: std::process::Command = if side == Side::Subject {
            program_command(
                Path::new(BIN),
                &[],
                args.as_slice(),
                sandbox,
                &self._server,
                &[],
            )
        } else {
            let cli_text: &str = self
                .script_path
                .to_str()
                .expect("the checkout path must be UTF-8");
            program_command(
                self.node_path.as_path(),
                &[cli_text],
                args.as_slice(),
                sandbox,
                &self._server,
                &[],
            )
        };
        let started: Instant = Instant::now();
        let output = command.output().expect("the timed program must start");
        let elapsed: Duration = started.elapsed();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(
            output.status.code(),
            Some(0),
            "the timed program must exit 0: {stderr}"
        );
        assert_eq!(
            output.stdout.as_slice(),
            b"",
            "the timed program must print nothing on standard output"
        );
        assert_eq!(
            output.stderr.as_slice(),
            b"",
            "the timed program must print nothing on standard error"
        );
        assert!(
            !sandbox.node_marker.exists(),
            "the program must answer without starting Node"
        );
        assert_eq!(
            ssh_calls(sandbox).len(),
            2,
            "the probe and the command must travel the kept connection"
        );
        assert!(gcloud_calls(sandbox).is_empty());
        return elapsed;
    }
}

/// Answering `--backend gcloud exec` takes at most a quarter more time than today's program alone.
#[test]
fn gcloud_exec_costs_at_most_a_quarter_over_running_todays_program_directly() {
    let node: PathBuf = node_on_path();
    let script_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let server: TestServer = start_server(vec![ordinary_instance()]);
    let rust_sandbox: Sandbox = make_sandbox("mvm-fast-gcloud-exec-", node.as_path());
    let ts_sandbox: Sandbox = make_sandbox("mvm-fast-gcloud-exec-ts-", node.as_path());
    open_kept_connection(&rust_sandbox, &server, node.as_path());
    open_kept_connection(&ts_sandbox, &server, node.as_path());
    let mut programs: Programs = Programs {
        script_path,
        node_path: node,
        _server: server,
        rust_sandbox,
        ts_sandbox,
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
    judged.expect_within("mvm --backend gcloud exec answered in Rust");
}
