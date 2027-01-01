//! What:
//!  The names of the two programs a binary-level control starts,
//! and the time bound every wrapped command and every native Git read runs under.
//! Why:
//!  The fixture,
//! the observation and the helpers that start commands all need them and none depends on another's files,
//! so they live in a file that imports nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const builtWrapper = () => process.env["NEXTEST_BIN_EXE_monochromatic-git-policy-cli"];
//! export const REAL_GIT = "/usr/bin/git";
//! export const TIME_BOUND_SECONDS = 5;
//! ```

/// Resolve the binary once for the whole test process.
/// Nextest exports the path it extracted,
/// which can differ from the build path even on the same machine.
/// Without that variable a direct test executable uses Cargo's original path.
pub fn built_wrapper() -> &'static str {
    static EXECUTABLE: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| {
            match std::env::var("NEXTEST_BIN_EXE_monochromatic-git-policy-cli") {
                Ok(path) => return path,
                Err(std::env::VarError::NotPresent) => {
                    return env!("CARGO_BIN_EXE_monochromatic-git-policy-cli").to_owned();
                }
                Err(error) => panic!("cannot read the Git wrapper path from nextest: {error}"),
            }
        });
    return EXECUTABLE.as_str();
}

/// The real Git 2.56.0 executable installed in the verification image.
pub const REAL_GIT: &str = "/usr/bin/git";

/// The environment variable a bounded command of the harness carries its bound in,
/// in whole seconds.
/// Why:
/// A bound that needs no outside program is kept by the harness's own wait
/// (`binary_support_observation_bound.rs`),
/// so the command itself carries the figure the wait reads,
/// and the wait removes the variable before the command runs,
/// or the variable is one the command's own environment never holds.
/// A wait through the shared bound finds a child by this variable in `/proc/<pid>/environ`
/// when a control starts the command itself (`binary_supervisor_monitor.rs`).
pub const COMMAND_BOUND_VARIABLE: &str = "MONOCHROMATIC_TEST_COMMAND_BOUND_SECONDS";

/// What:
///  the global configuration file every fixture Git of these binary tests reads,
///  one file with the unit tests'.
///  `env!("CARGO_MANIFEST_DIR")` is this package's folder,
///  read while the test is built,
///  and `concat!` joins it to the file's place into one constant `&str`.
/// Why:
///  Its `maintenance.auto=false` keeps a fixture's Git from leaving a detached process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_GLOBAL_CONFIG = join(packageFolder, 'src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig');
/// ```
pub const FIXTURE_GLOBAL_CONFIG: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../git-policy-test-fixtures/core-rust/src/the_fixtures_a_git_policy_test_starts/the_global_git_configuration_of_every_fixture.gitconfig"
);

/// What:
///  The bound of one Git query,
///  in seconds as the text `timeout` takes,
///  where the query is one a control makes while it checks that a killed or failed run left the repository
///  recoverable.
///  The text is a borrowed slice of bytes (`&str` rather than an owned `String`):
/// `timeout` reads it once as an argument and needs no buffer of its own.
/// Why ten:
///  the twelve queries one sweep of
///  `fault_trace::a_merge_killed_at_each_pwrite64_leaves_a_recoverable_checkout` made took 3.05 ms to 62.4 ms,
///  measured 2026-11-30T10:38:14-05:00 on this host at a load average of 226 to 260,
///  where the same query on a checkout no kill touched took 3.61 ms to 4.35 ms,
///  so ten seconds is more than a hundred and sixty times the slowest of them.
/// Why not `NATIVE_GIT_BOUND_SECONDS`:
///  a fixture command that writes its bytes and waits for a flush runs under the shared bound,
///  whose number is the guard's backstop and whose progress the guard watches
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  and a recovery's query writes nothing and waits for no flush:
///  a bound of its own keeps every fixture command that does write on the shared bound,
///  and a query that hangs fails in a window of its own,
///  which names the query instead of the fixture's window
///  (cause P of `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RECOVERY_QUERY_BOUND_SECONDS = '10';
/// ```
pub const RECOVERY_QUERY_BOUND_SECONDS: &str = "10";

/// The wall-clock backstop,
/// in seconds,
/// of the shared bound:
/// a hang guard of the test harness,
/// not a requirement on the wrapper,
/// which has no time limit on a wrapped command;
///  the one latency requirement is that a commit made through the wrapper takes less than 5 seconds longer than the
///  same commit made with native Git.
/// Real commands here finish in milliseconds.
/// The bound that fails a hung command quickly is not this one but the supervisor's (`binary_supervisor.rs`):
/// it ends a command whose process tree shows no progress for five seconds or has used ten seconds of processor time,
/// and it does not count time spent waiting for the disk or for the processor,
/// which other sessions on a shared host stretch without limit.
/// A mutant that loops or deadlocks still fails every affected control within seconds.
pub const TIME_BOUND_SECONDS: &str = crate::supervisor_limits::SHARED_BACKSTOP_SECONDS;

/// The bound of one native Git command this harness runs for its own oracle or its fixtures,
/// as the text `timeout` takes:
/// the shared backstop,
/// which is the line the supervisor watches.
/// Why the shared backstop and not a number of its own:
///  a fixture's read of native Git is one Git command,
///  which is the work the shared bound is sized for,
///  so the progress guard watches it the way it watches a wrapped command
///  (`binary_supervisor.rs`):
///  a read that is waiting for the disk,
/// or for the processor,
/// is waited for,
///  and one that shows nothing for the window,
/// or burns the processor budget,
/// is ended with its reason named.
///  The number in the line is then a wall clock that only stops a hang.
/// Why it was sixty seconds until 2026-11-30:
///  the whole container gate on `main` at `2005f92347` met that bound with a `git config` write that a loaded
///  host's disk held past it,
/// and the control that ran it failed naming the bound rather than the code
///  (issue 6479).
///  A bound that a slow host can reach measures the host.
pub const NATIVE_GIT_BOUND_SECONDS: &str = TIME_BOUND_SECONDS;
