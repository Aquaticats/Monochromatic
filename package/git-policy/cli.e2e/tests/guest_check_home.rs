//! What:
//!  Controls that every guest driver hands its children the shared check-home environment.
//! Why:
//!  The TypeScript helpers read `CHECK_HOME`,
//!  make the seven check folders,
//!  replace `HOME`,
//!  `TMPDIR`,
//!  `TMP` and the four `XDG_` folders,
//!  pass `CHECK_HOME` on and remove the session bus and inherited runtime directory.
//!  A real run with no named folder leaves every inherited variable standing.
//!  These controls drive the real driver binaries with inert stand-ins only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const given = await environmentAGuestDriversChildIsGiven();
//! ```

/// Import the bounded child wait.
/// What:
///  `output_of_within_bound` waits for a started driver with a deadline and captures both streams.
/// Why:
///  A hung driver fails the control instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync(driver, argv, { timeout: 30_000, env });
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// Import the shared POSIX path join.
/// What:
///  `join_posix` spells the child paths as the TypeScript `path.join` does.
/// Why:
///  The expected environment names the same normalized paths the helper hands its child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(folder, 'home');
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import JSON values for the stand-in's recorded invocation lines.
/// What:
///  `Value` parses one record line and reads its fields.
/// Why:
///  The stand-in writes one JSON object per child invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(line);
/// ```
use serde_json::Value;

/// Import filesystem,
/// permissions and symlink calls for disposable fixtures.
/// What:
///  `fs` makes folders and reads records,
///  `PermissionsExt` states the runtime folder's mode and
///  `symlink` links the inert stand-in under the program names a driver starts.
/// Why:
///  Every case runs only in its own target-folder scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, readFile, symlink } from 'node:fs';
/// ```
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// Import path types for the disposable case folders.
/// What:
///  `Path` borrows a case folder and `PathBuf` owns joined fixture paths.
/// Why:
///  Every path stays under the case's own temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the child process builder and output record.
/// What:
///  `Command` starts the real driver binary with an explicit environment;
///  `Output` carries its status and streams.
/// Why:
///  The controls drive the user boundary without touching process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(driver, args, { env });
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the duration type for the child wait bound.
/// What:
///  `Duration::from_secs` states one bounded wait for each driver run.
/// Why:
///  A driver that hangs must end inside a stated ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALL_CEILING = 30_000;
/// ```
use std::time::Duration;

/// The maximum time one driver invocation may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALL_CEILING = 30_000;
/// ```
const CALL_CEILING: Duration = Duration::from_secs(30);

/// Run the same checks separately for each binary so a failure in one driver cannot hide another.
macro_rules! check_each_driver {
    ($($driver:ident),+ $(,)?) => {
        $(
            mod $driver {
                /// Cargo sets this variable for every compiled integration test binary.
                const PROGRAM: &str = env!(concat!("CARGO_BIN_EXE_", stringify!($driver)));

                #[test]
                fn every_guest_driver_child_gets_the_named_check_home_and_loses_the_session_places() {
                    super::check_named(stringify!($driver), PROGRAM);
                }

                #[test]
                fn without_a_named_check_home_every_guest_driver_child_keeps_the_started_environment() {
                    super::check_inherited(stringify!($driver), PROGRAM);
                }

                #[test]
                fn every_guest_driver_refuses_an_unmakeable_check_home_before_starting_a_child() {
                    super::check_refused(stringify!($driver), PROGRAM);
                }
            }
        )+
    };
}

check_each_driver!(
    check_guest_adoption,
    check_guest_cancel_and_settle,
    check_guest_checkout_boot,
    check_guest_deferred_origin,
    check_guest_doctor,
    check_guest_forced_act,
    check_guest_git_lock,
    check_guest_lost_events,
    check_guest_propagation,
    check_guest_removal_force,
    check_guest_removal_lineage,
    check_guest_settling,
    check_guest_shutdown_unmount,
    check_guest_slot_move,
    check_guest_snapshot_schedule,
    check_guest_start_probe,
    check_guest_zfs_step_21,
    measure_guest_zfs_step_22,
);

/// The seven folders one named check home contains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECK_HOME_FOLDERS = ['home', 'runtime', 'tmp', 'cache', 'config', 'data', 'state'];
/// ```
const CHECK_HOME_FOLDER_NAMES: &[&str] =
    &["home", "runtime", "tmp", "cache", "config", "data", "state"];

/// The permission bits of the named check home's runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNTIME_MODE = 0o700;
/// ```
const RUNTIME_MODE: u32 = 0o700;

/// The guest name every control asks the driver to create.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_NAME = 'zt-r1';
/// ```
const GUEST_NAME: &str = "zt-r1";

/// The variable that makes the stand-in recipe step also write the machine folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITE_MACHINE_STORE_VARIABLE = 'GUEST_CHECK_HOME_WRITE_MACHINE_STORE';
/// ```
const WRITE_MACHINE_STORE_VARIABLE: &str = "GUEST_CHECK_HOME_WRITE_MACHINE_STORE";

/// One scenario for the folder a run names in `CHECK_HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckHomeScenario = 'named' | 'absent' | 'empty' | 'unmakeable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CheckHomeScenario {
    /// The run names a disposable check-home folder.
    Named,
    /// The run names no `CHECK_HOME` variable.
    Absent,
    /// The run names an empty `CHECK_HOME` variable.
    Empty,
    /// The run names a check-home folder below a regular file.
    Unmakeable,
}

/// One recorded child invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChildInvocation = { program: string; args: string[]; environment: Record<string, string> };
/// ```
struct ChildInvocation {
    /// The program name the child was started under.
    program: String,
    /// Its complete argument words.
    args: Vec<String>,
    /// Its complete environment.
    environment: BTreeMap<String, String>,
}

/// Make one disposable case folder under this crate's target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(packageTarget, 'guest-check-home-'));
/// ```
fn fresh_case(prefix: &str) -> tempfile::TempDir {
    // Name the target folder that owns every disposable case.
    // Why: No control writes outside the build directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(manifestDir, 'target', 'guest-check-home-tests');
    // ```
    let base_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("guest-check-home-tests");
    fs::create_dir_all(base_folder.as_path()).expect("the case scratch base is made");
    // Create one unique folder inside that base.
    // Why: Two controls never share a record or environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await mkdtemp(join(base, prefix));
    // ```
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base_folder.as_path())
        .expect("the disposable case folder is made");
}

/// Put one variable into a map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// environment[name] = value;
/// ```
fn set_variable(
    environment: &mut BTreeMap<String, String>,
    relation_name: &str,
    relation_value: &str,
) {
    // Store the owned variable name and value.
    // Why: The child receives this complete map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // environment[relationName] = relationValue;
    // ```
    environment.insert(relation_name.to_owned(), relation_value.to_owned());
}

/// Prepare one case's folders,
/// stand-in links and optional blocker file.
/// What:
///  `prepare_case` creates the started home,
///  temporary folder,
///  session runtime,
///  stand-in bin links and the failure blocker.
/// Why:
///  Every scenario starts from the same disposable layout and inert PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(caseRoot); symlink(standIn, join(bin, 'node'));
/// ```
fn prepare_case(
    case_root: &Path,
    scenario: CheckHomeScenario,
) {
    // Make the folders one run needs before it starts.
    // Why: The runtime folder must exist with its owner-only mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['bin', 'started-home', 'started-tmp', 'session-runtime']) mkdir(join(caseRoot, name));
    // ```
    for folder_name in [
        "bin",
        "started-home",
        "started-tmp",
        "session-runtime",
        "logs",
    ] {
        // Join one folder path below the case root.
        // Why: Every fixture path stays inside the temporary case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = join(caseRoot, folderName);
        // ```
        let folder_path: PathBuf = case_root.join(folder_name);
        fs::create_dir_all(folder_path.as_path()).expect("the case folder is made");
    }
    // State the session runtime folder's owner-only mode.
    // Why: A program that keeps a socket expects this mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmod(join(caseRoot, 'session-runtime'), 0o700);
    // ```
    fs::set_permissions(
        case_root.join("session-runtime").as_path(),
        fs::Permissions::from_mode(RUNTIME_MODE),
    )
    .expect("the session runtime mode is set");
    // Link the inert stand-in under every program name the drivers start.
    // Why: The closed PATH reaches no real mvm,
    // node or tar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['mvm', 'node', 'tar']) symlink(standIn, join(bin, name));
    // ```
    let stand_in_program: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_guest_check_home_stand_in"));
    for program_name in ["mvm", "node", "tar"] {
        // Link one stand-in name inside the fixed bin folder.
        // Why: The driver resolves the program by its name through PATH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = join(bin, programName);
        // ```
        let link_path: PathBuf = case_root.join("bin").join(program_name);
        symlink(stand_in_program.as_path(), link_path.as_path())
            .expect("the inert stand-in link is made");
    }
    if scenario == CheckHomeScenario::Unmakeable {
        // Write a regular file where the named folder expects a parent directory.
        // Why: Creating every folder below it must fail without touching host state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFile(join(caseRoot, 'blocker'), 'not a directory\n');
        // ```
        fs::write(case_root.join("blocker"), "not a directory\n")
            .expect("the blocker file is written");
    }
}

/// Build the complete environment one driver is started with.
/// What:
///  `driver_environment` gives the driver its disposable home,
///  runtime,
///  temporary folder,
///  session bus address,
///  closed stand-in PATH and scenario's `CHECK_HOME`.
/// Why:
///  The injected map proves what each real driver hands its children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: bin, HOME, XDG_RUNTIME_DIR, DBUS_SESSION_BUS_ADDRESS, CHECK_HOME, ... };
/// ```
fn driver_environment(
    case_root: &Path,
    scenario: CheckHomeScenario,
) -> BTreeMap<String, String> {
    // Start from an empty map so this child inherits only stated variables.
    // Why: No host variable can decide a control's result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = {};
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    // Build each controlled value as owned text.
    // Why: Command::env takes borrowed or owned text without process state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(caseRoot, 'bin');
    // ```
    let bin_text: String = case_root.join("bin").to_string_lossy().into_owned();
    let home_text: String = case_root
        .join("started-home")
        .to_string_lossy()
        .into_owned();
    let temporary_text: String = case_root.join("started-tmp").to_string_lossy().into_owned();
    let runtime_text: String = case_root
        .join("session-runtime")
        .to_string_lossy()
        .into_owned();
    let bus_text: String = format!(
        "unix:path={}",
        case_root.join("session-bus").to_string_lossy()
    );
    let record_text: String = case_root
        .join("children.jsonl")
        .to_string_lossy()
        .into_owned();
    set_variable(&mut environment, "PATH", bin_text.as_str());
    set_variable(&mut environment, "HOME", home_text.as_str());
    set_variable(&mut environment, "TMPDIR", temporary_text.as_str());
    set_variable(&mut environment, "TMP", temporary_text.as_str());
    set_variable(&mut environment, "XDG_RUNTIME_DIR", runtime_text.as_str());
    set_variable(
        &mut environment,
        "DBUS_SESSION_BUS_ADDRESS",
        bus_text.as_str(),
    );
    set_variable(&mut environment, "MVM_BACKEND", "libvirt");
    set_variable(
        &mut environment,
        "GUEST_CHECK_HOME_RECORD",
        record_text.as_str(),
    );
    set_variable(&mut environment, "FIXTURE_EXTRA", "kept");
    set_variable(&mut environment, "LANG", "C");
    set_variable(&mut environment, "LC_ALL", "C");
    match scenario {
        CheckHomeScenario::Named => {
            // Name the disposable folder this scenario makes through CHECK_HOME.
            // Why: The driver creates its seven child folders from this word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // environment.CHECK_HOME = join(caseRoot, 'check-home');
            // ```
            let check_home_text: String =
                case_root.join("check-home").to_string_lossy().into_owned();
            set_variable(&mut environment, "CHECK_HOME", check_home_text.as_str());
        }
        CheckHomeScenario::Empty => {
            // Name the variable with empty text, as an unconfigured run does.
            // Why: An empty variable means no check home was named.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // environment.CHECK_HOME = '';
            // ```
            set_variable(&mut environment, "CHECK_HOME", "");
        }
        CheckHomeScenario::Unmakeable => {
            // Name a folder below a regular file so creating it must fail.
            // Why: The driver must refuse before starting a child.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // environment.CHECK_HOME = join(caseRoot, 'blocker', 'check-home');
            // ```
            let blocked_text: String = case_root
                .join("blocker")
                .join("check-home")
                .to_string_lossy()
                .into_owned();
            set_variable(&mut environment, "CHECK_HOME", blocked_text.as_str());
        }
        CheckHomeScenario::Absent => {}
    }
    return environment;
}

/// Build the environment a child of the driver is expected to receive.
/// What:
///  `expected_child_environment` returns the inherited map unchanged when no check home is named,
///  or removes the session places,
///  replaces every temporary path and passes `CHECK_HOME` on.
/// Why:
///  The test compares the stand-in's complete environment with this map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = { ...inherited }; delete kept.DBUS_SESSION_BUS_ADDRESS; delete kept.XDG_RUNTIME_DIR; Object.assign(kept, folders, { CHECK_HOME: folder });
/// ```
fn expected_child_environment(
    driver_map: &BTreeMap<String, String>,
    named_folder: Option<&str>,
) -> BTreeMap<String, String> {
    let Some(folder_text) = named_folder else {
        // A real run names no check home and keeps every inherited variable.
        // Why: Existing behavior outside a check stays unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ...inherited };
        // ```
        return driver_map.clone();
    };
    // Start the expected child map from the inherited variables without session places.
    // Why: The check child never inherits the account's bus or old runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = { ...inherited }; delete expected.DBUS_SESSION_BUS_ADDRESS; delete expected.XDG_RUNTIME_DIR;
    // ```
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    for (variable_name, variable_value) in driver_map {
        if variable_name == "DBUS_SESSION_BUS_ADDRESS" || variable_name == "XDG_RUNTIME_DIR" {
            continue;
        }
        expected.insert(variable_name.clone(), variable_value.clone());
    }
    // Join every folder below the named root as Node's path.join does.
    // Why: The helper hands these exact normalized path texts to its child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(folder, 'home'); ...
    // ```
    let folder_owned: String = folder_text.to_owned();
    let home_text: String = join_posix(&[folder_owned.clone(), String::from("home")]);
    let temporary_text: String = join_posix(&[folder_owned.clone(), String::from("tmp")]);
    let runtime_text: String = join_posix(&[folder_owned.clone(), String::from("runtime")]);
    let cache_text: String = join_posix(&[folder_owned.clone(), String::from("cache")]);
    let config_text: String = join_posix(&[folder_owned.clone(), String::from("config")]);
    let data_text: String = join_posix(&[folder_owned.clone(), String::from("data")]);
    let state_text: String = join_posix(&[folder_owned.clone(), String::from("state")]);
    // Write the check home's own values over the inherited map.
    // Why: These nine names are the complete check-home environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Object.assign(expected, { CHECK_HOME: folder, HOME: home, TMPDIR: temporary, TMP: temporary, XDG_RUNTIME_DIR: runtime, XDG_CACHE_HOME: cache, XDG_CONFIG_HOME: config, XDG_DATA_HOME: data, XDG_STATE_HOME: state });
    // ```
    set_variable(&mut expected, "CHECK_HOME", folder_owned.as_str());
    set_variable(&mut expected, "HOME", home_text.as_str());
    set_variable(&mut expected, "TMPDIR", temporary_text.as_str());
    set_variable(&mut expected, "TMP", temporary_text.as_str());
    set_variable(&mut expected, "XDG_RUNTIME_DIR", runtime_text.as_str());
    set_variable(&mut expected, "XDG_CACHE_HOME", cache_text.as_str());
    set_variable(&mut expected, "XDG_CONFIG_HOME", config_text.as_str());
    set_variable(&mut expected, "XDG_DATA_HOME", data_text.as_str());
    set_variable(&mut expected, "XDG_STATE_HOME", state_text.as_str());
    return expected;
}

/// List every difference between one child's environment and the expected map.
/// What:
///  `child_environment_problems` answers missing names,
///  wrong values and unexpected names in sorted order.
/// Why:
///  The guard is separated from the controls so rejected fixtures prove it sees faults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [...missing, ...wrong, ...unexpected];
/// ```
fn child_environment_problems(
    actual_map: &BTreeMap<String, String>,
    expected_map: &BTreeMap<String, String>,
) -> Vec<String> {
    // Collect each disagreement in a deterministic order.
    // Why: A failing control names every difference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const problems = [];
    // ```
    let mut problems: Vec<String> = Vec::new();
    for (variable_name, expected_value) in expected_map {
        match actual_map.get(variable_name) {
            None => {
                // Report one variable the child never received.
                // Why: Missing CHECK_HOME or an inherited variable is a propagation fault.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // problems.push(`missing ${name}`);
                // ```
                problems.push(format!("missing {variable_name}"));
            }
            Some(actual_value) if actual_value != expected_value => {
                // Report one variable whose child value differs.
                // Why: Wrong home,
                // runtime or path is a wrong propagation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // problems.push(`wrong ${name}`);
                // ```
                problems.push(format!(
                    "wrong {variable_name}: got {actual_value:?}, expected {expected_value:?}"
                ));
            }
            Some(_matching_value) => {}
        }
    }
    for actual_name in actual_map.keys() {
        if !expected_map.contains_key(actual_name) {
            // Report one variable the child should not have received.
            // Why: An inherited session bus or stale folder is a leak.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // problems.push(`unexpected ${name}`);
            // ```
            problems.push(format!("unexpected {actual_name}"));
        }
    }
    problems.sort();
    return problems;
}

/// Read every child invocation recorded in one case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(recordPath, 'utf8').trim().split('\n').map(JSON.parse);
/// ```
fn read_child_invocations(record_path: &Path) -> Vec<ChildInvocation> {
    // Read the whole JSON-lines file when the case wrote one.
    // Why: A refused run writes no file and starts no child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = existsSync(path) ? readFileSync(path, 'utf8') : '';
    // ```
    let text: String = match fs::read_to_string(record_path) {
        Ok(found) => found,
        Err(_missing) => return Vec::new(),
    };
    // Parse each non-empty line into one typed invocation record.
    // Why: The controls compare every invocation of a driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invocations = [];
    // ```
    let mut invocations: Vec<ChildInvocation> = Vec::new();
    for line_text in text.lines() {
        if line_text.trim().is_empty() {
            continue;
        }
        // Read the JSON object one stand-in invocation appended.
        // Why: Its fields are the only source of the observed environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = JSON.parse(line);
        // ```
        let parsed_value: Value = serde_json::from_str(line_text).expect("a child record is JSON");
        // Copy the program name text.
        // Why: A failure message names which child received the environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = value.program;
        // ```
        let program_text: String = parsed_value
            .get("program")
            .and_then(Value::as_str)
            .expect("the record names its program")
            .to_owned();
        // Copy every argument word in order.
        // Why: The record proves the driver reached the expected command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = value.args;
        // ```
        let mut argument_words: Vec<String> = Vec::new();
        if let Some(argument_values) = parsed_value.get("args").and_then(Value::as_array) {
            for argument_value in argument_values {
                if let Some(argument_text) = argument_value.as_str() {
                    argument_words.push(argument_text.to_owned());
                }
            }
        }
        // Copy every recorded environment variable.
        // Why: The guard compares the complete child environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = value.environment;
        // ```
        let mut invocation_environment: BTreeMap<String, String> = BTreeMap::new();
        if let Some(environment_object) = parsed_value.get("environment").and_then(Value::as_object)
        {
            for (variable_name, variable_value) in environment_object {
                if let Some(variable_text) = variable_value.as_str() {
                    invocation_environment.insert(variable_name.clone(), variable_text.to_owned());
                }
            }
        }
        invocations.push(ChildInvocation {
            program: program_text,
            args: argument_words,
            environment: invocation_environment,
        });
    }
    return invocations;
}

/// Start one real guest driver's `create` step in one disposable case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(driver, ['create', '--name', 'zt-r1', '--log-dir', logs], { cwd: caseRoot, env });
/// ```
fn run_guest_driver(
    driver_binary: &str,
    case_root: &Path,
    environment: &BTreeMap<String, String>,
) -> Output {
    // Build the child process with its complete isolated environment.
    // Why: The driver never reads this test process's own settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(driver, args, { cwd: caseRoot, env });
    // ```
    let mut command: Command = Command::new(driver_binary);
    command.current_dir(case_root);
    command.env_clear();
    for (variable_name, variable_value) in environment {
        command.env(variable_name, variable_value);
    }
    // Name the disposable log folder as text.
    // Why: The driver creates its log folder only inside the case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logs = join(caseRoot, 'logs');
    // ```
    let log_folder: PathBuf = case_root.join("logs");
    let log_text: String = log_folder.to_string_lossy().into_owned();
    command.args([
        "create",
        "--name",
        GUEST_NAME,
        "--log-dir",
        log_text.as_str(),
    ]);
    // Wait for the driver under the stated bound.
    // Why: A stuck driver fails rather than holding the suite open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await boundedWait(command, CALL_CEILING);
    // ```
    return output_of_within_bound(&mut command, CALL_CEILING)
        .expect("the guest driver starts and ends inside its bound");
}

/// Check the named scenario for every guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const driver of drivers) expect(childEnvironment).toEqual(expected);
/// ```
fn check_named(
    driver_name: &str,
    driver_binary: &str,
) {
    // Make one disposable case for this driver and scenario.
    // Why: No two cases share a check home or a record file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = await freshCase(`named-${driverName}-`);
    // ```
    let scratch: tempfile::TempDir = fresh_case(format!("named-{driver_name}-").as_str());
    let case_root: &Path = scratch.path();
    prepare_case(case_root, CheckHomeScenario::Named);
    let driver_map: BTreeMap<String, String> =
        driver_environment(case_root, CheckHomeScenario::Named);
    let output: Output = run_guest_driver(driver_binary, case_root, &driver_map);
    // Fail before the environment guard when the driver itself did not finish.
    // Why: A missing child record would otherwise be the only symptom.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(0);
    // ```
    assert!(
        output.status.success(),
        "driver {driver_name} create succeeded; stderr: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let check_home_text: String = driver_map
        .get("CHECK_HOME")
        .expect("the named scenario sets CHECK_HOME")
        .clone();
    let expected_map: BTreeMap<String, String> =
        expected_child_environment(&driver_map, Some(check_home_text.as_str()));
    let invocations: Vec<ChildInvocation> =
        read_child_invocations(case_root.join("children.jsonl").as_path());
    assert!(
        !invocations.is_empty(),
        "driver {driver_name} started at least one child"
    );
    // Count the recipe create steps the driver reached.
    // Why: One create step starts the recipe once rather than twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(invocations.filter((invocation) => invocation.program === 'node').length).toBe(1);
    // ```
    let recipe_steps: usize = invocations
        .iter()
        .filter(|invocation| return invocation.program == "node")
        .count();
    assert_eq!(
        recipe_steps, 1,
        "driver {driver_name} starts the recipe create step once"
    );
    for invocation in &invocations {
        // Check that each child received its command arguments.
        // Why: A stand-in invocation proves the driver reached a real child step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(invocation.args.length).toBeGreaterThan(0);
        // ```
        assert!(
            !invocation.args.is_empty(),
            "driver {driver_name} child {} received arguments",
            invocation.program
        );
        // Check the complete child environment against the expected map.
        // Why: Any missing or wrong variable is a propagation fault.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(childEnvironmentProblems(invocation.environment, expected)).toEqual([]);
        // ```
        let problems: Vec<String> =
            child_environment_problems(&invocation.environment, &expected_map);
        assert!(
            problems.is_empty(),
            "driver {driver_name} child {} environment problems: {problems:?}",
            invocation.program
        );
    }
    // Check that every named folder was made below CHECK_HOME.
    // Why: The child paths must exist before any child starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of folders) expect(statSync(join(checkHome, name)).isDirectory()).toBe(true);
    // ```
    let check_home_folder: PathBuf = PathBuf::from(check_home_text.as_str());
    for folder_name in CHECK_HOME_FOLDER_NAMES {
        // Test one folder's existence as a directory.
        // Why: The helper makes all seven folders recursively.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(statSync(join(checkHome, folderName)).isDirectory()).toBe(true);
        // ```
        assert!(
            check_home_folder.join(folder_name).is_dir(),
            "driver {driver_name} made check-home folder {folder_name}"
        );
    }
    // Read the runtime folder's actual permission bits.
    // Why: A runtime folder must belong to this account alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(statSync(join(checkHome, 'runtime')).mode & 0o777).toBe(0o700);
    // ```
    let runtime_mode: u32 = fs::metadata(check_home_folder.join("runtime"))
        .expect("the runtime folder metadata reads")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(
        runtime_mode, RUNTIME_MODE,
        "driver {driver_name} runtime folder mode"
    );
}

/// Check the absent and empty `CHECK_HOME` scenarios for every guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const driver of drivers) expect(childEnvironment).toEqual(startedEnvironment);
/// ```
fn check_inherited(
    driver_name: &str,
    driver_binary: &str,
) {
    for scenario in [CheckHomeScenario::Absent, CheckHomeScenario::Empty] {
        // Make one disposable case for this driver and missing-variable scenario.
        // Why: Both absence and empty text mean the run named no check home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scratch = await freshCase(`unset-${driverName}-${scenario}-`);
        // ```
        let scratch: tempfile::TempDir = fresh_case(format!("unset-{driver_name}-").as_str());
        let case_root: &Path = scratch.path();
        prepare_case(case_root, scenario);
        let driver_map: BTreeMap<String, String> = driver_environment(case_root, scenario);
        let output: Output = run_guest_driver(driver_binary, case_root, &driver_map);
        // Require the driver to finish its create step in both cases.
        // Why: Existing behavior outside a check stays unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(output.status).toBe(0);
        // ```
        assert!(
            output.status.success(),
            "driver {driver_name} {scenario:?} create succeeded; stderr: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        let expected_map: BTreeMap<String, String> = expected_child_environment(&driver_map, None);
        let invocations: Vec<ChildInvocation> =
            read_child_invocations(case_root.join("children.jsonl").as_path());
        assert!(
            !invocations.is_empty(),
            "driver {driver_name} {scenario:?} started at least one child"
        );
        for invocation in &invocations {
            // Check that the child inherited the started environment unchanged.
            // Why: No home,
            // runtime or session variable may change outside a check.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(childEnvironmentProblems(invocation.environment, expected)).toEqual([]);
            // ```
            let problems: Vec<String> =
                child_environment_problems(&invocation.environment, &expected_map);
            assert!(
                problems.is_empty(),
                "driver {driver_name} {scenario:?} child {} environment problems: {problems:?}",
                invocation.program
            );
        }
        // Check that the run made no check-home folder without naming one.
        // Why: Only a named variable makes the seven temporary folders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(existsSync(join(caseRoot, 'check-home'))).toBe(false);
        // ```
        assert!(
            !case_root.join("check-home").exists(),
            "driver {driver_name} {scenario:?} made no check-home folder"
        );
    }
}

/// Check the unmakeable `CHECK_HOME` scenario for every guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const driver of drivers) expect(() => run(driver)).toThrow(/ENOTDIR/);
/// ```
fn check_refused(
    driver_name: &str,
    driver_binary: &str,
) {
    // Make one disposable case whose CHECK_HOME lies below a regular file.
    // Why: Folder creation must fail without touching host state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = await freshCase(`failure-${driverName}-`);
    // ```
    let scratch: tempfile::TempDir = fresh_case(format!("failure-{driver_name}-").as_str());
    let case_root: &Path = scratch.path();
    prepare_case(case_root, CheckHomeScenario::Unmakeable);
    let driver_map: BTreeMap<String, String> =
        driver_environment(case_root, CheckHomeScenario::Unmakeable);
    let output: Output = run_guest_driver(driver_binary, case_root, &driver_map);
    let invocations: Vec<ChildInvocation> =
        read_child_invocations(case_root.join("children.jsonl").as_path());
    // Check that no child started before the check-home failure.
    // Why: A child handed no temporary home could write outside the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(invocationCount).toBe(0);
    // ```
    assert!(
        invocations.is_empty(),
        "driver {driver_name} started a child before check-home failure: {:?}",
        invocations
            .iter()
            .map(|invocation| return invocation.program.as_str())
            .collect::<Vec<&str>>()
    );
    // Check that the driver ended nonzero with a named refusal.
    // Why: The failure is reported rather than silently ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(1);
    // ```
    assert!(
        !output.status.success(),
        "driver {driver_name} refused the unmakeable check home"
    );
    let stderr_text: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr_text.contains("Error"),
        "driver {driver_name} named the refusal: {stderr_text}"
    );
}

/// Prove the environment guard accepts the named map and rejects missing or wrong propagation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(childEnvironmentProblems(allowed, allowed)).toEqual([]);
/// for (const rejected of rejectedMaps) expect(childEnvironmentProblems(rejected, allowed)).not.toEqual([]);
/// ```
#[test]
fn the_environment_guard_rejects_missing_and_wrong_propagation() {
    // Build one complete inherited map naming the started session places.
    // Why: The rejected cases each change one fact of the allowed environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = { HOME: '/started/home', XDG_RUNTIME_DIR: '/session/runtime', ... };
    // ```
    let mut inherited: BTreeMap<String, String> = BTreeMap::new();
    set_variable(&mut inherited, "PATH", "/closed/bin");
    set_variable(&mut inherited, "HOME", "/started/home");
    set_variable(&mut inherited, "XDG_RUNTIME_DIR", "/session/runtime");
    set_variable(
        &mut inherited,
        "DBUS_SESSION_BUS_ADDRESS",
        "unix:path=/session/bus",
    );
    set_variable(&mut inherited, "FIXTURE_EXTRA", "kept");
    set_variable(&mut inherited, "CHECK_HOME", "/a/check");
    let allowed: BTreeMap<String, String> =
        expected_child_environment(&inherited, Some("/a/check"));
    // Prove the allowed fixture has no problem.
    // Why: A guard that rejects everything says nothing about a wrong propagation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(childEnvironmentProblems(allowed, allowed)).toEqual([]);
    // ```
    assert!(
        child_environment_problems(&allowed, &allowed).is_empty(),
        "the allowed named child environment has no problems"
    );
    // Check that each single-fault fixture is rejected by its own variable name.
    // Why: Missing CHECK_HOME,
    // wrong home,
    // leaked bus,
    // wrong runtime and lost inherited variable are separate controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkRejected(missingCheckHome, 'CHECK_HOME'); ...
    // ```
    let mut missing_check_home: BTreeMap<String, String> = allowed.clone();
    missing_check_home.remove("CHECK_HOME");
    let missing_problems: Vec<String> = child_environment_problems(&missing_check_home, &allowed);
    assert!(
        missing_problems
            .iter()
            .any(|problem| return problem.contains("CHECK_HOME")),
        "a missing CHECK_HOME is rejected: {missing_problems:?}"
    );
    let mut wrong_home: BTreeMap<String, String> = allowed.clone();
    wrong_home.insert(String::from("HOME"), String::from("/started/home"));
    let home_problems: Vec<String> = child_environment_problems(&wrong_home, &allowed);
    assert!(
        home_problems
            .iter()
            .any(|problem| return problem.contains("HOME")),
        "a started home in place of the check home is rejected: {home_problems:?}"
    );
    let mut leaked_bus: BTreeMap<String, String> = allowed.clone();
    leaked_bus.insert(
        String::from("DBUS_SESSION_BUS_ADDRESS"),
        String::from("unix:path=/session/bus"),
    );
    let bus_problems: Vec<String> = child_environment_problems(&leaked_bus, &allowed);
    assert!(
        bus_problems
            .iter()
            .any(|problem| return problem.contains("DBUS_SESSION_BUS_ADDRESS")),
        "a leaked session bus is rejected: {bus_problems:?}"
    );
    let mut wrong_runtime: BTreeMap<String, String> = allowed.clone();
    wrong_runtime.insert(
        String::from("XDG_RUNTIME_DIR"),
        String::from("/session/runtime"),
    );
    let runtime_problems: Vec<String> = child_environment_problems(&wrong_runtime, &allowed);
    assert!(
        runtime_problems
            .iter()
            .any(|problem| return problem.contains("XDG_RUNTIME_DIR")),
        "the inherited runtime directory is rejected: {runtime_problems:?}"
    );
    let mut lost_inherited: BTreeMap<String, String> = allowed.clone();
    lost_inherited.remove("FIXTURE_EXTRA");
    let inherited_problems: Vec<String> = child_environment_problems(&lost_inherited, &allowed);
    assert!(
        inherited_problems
            .iter()
            .any(|problem| return problem.contains("FIXTURE_EXTRA")),
        "a lost inherited variable is rejected: {inherited_problems:?}"
    );
    // Prove the missing-variable branch accepts the unchanged inherited map.
    // Why: Without CHECK_HOME,
    // the started home and session bus must remain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = expectedChildEnvironment(inherited, undefined);
    // expect(childEnvironmentProblems(plain, plain)).toEqual([]);
    // ```
    let plain_expected: BTreeMap<String, String> = expected_child_environment(&inherited, None);
    assert!(
        child_environment_problems(&plain_expected, &plain_expected).is_empty(),
        "the unnamed inherited environment has no problems"
    );
    let mut rewritten_without_name: BTreeMap<String, String> = plain_expected.clone();
    rewritten_without_name.insert(String::from("HOME"), String::from("/a/check/home"));
    let rewrite_problems: Vec<String> =
        child_environment_problems(&rewritten_without_name, &plain_expected);
    assert!(
        rewrite_problems
            .iter()
            .any(|problem| return problem.contains("HOME")),
        "a rewrite without the variable is rejected: {rewrite_problems:?}"
    );
}

/// What:
///  List every path below one home's machine store,
///  or none when the store is absent.
/// Why:
///  The store controls compare the exact folders a recipe step made under a home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdir(join(home, '.local/share/mvm/vms'), { recursive: true }).catch(() => []).sort();
/// ```
fn store_paths_under_home(home: &Path) -> Vec<String> {
    // Build the machine store folder path below the home.
    // Why: A local create writes `.local/share/mvm/vms` below HOME.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const store = join(home, '.local', 'share', 'mvm', 'vms');
    // ```
    let store: PathBuf = home.join(".local").join("share").join("mvm").join("vms");
    // Return no paths when the store folder was never made.
    // Why: An unwritten store is an empty answer rather than an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(store)) return [];
    // ```
    if !store.exists() {
        return Vec::new();
    }
    // Walk the store iteratively and collect each relative path.
    // Why: The old control compares the exact set of folders a create made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = []; const pending = [store]; while (pending.length) { ... }
    // ```
    let mut relative_paths: Vec<String> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![store.clone()];
    while let Some(current) = pending.pop() {
        let entries = fs::read_dir(current.as_path()).expect("the store folder is readable");
        for entry_result in entries {
            let entry = entry_result.expect("a store entry is readable");
            let entry_path: PathBuf = entry.path();
            let relative = entry_path
                .strip_prefix(store.as_path())
                .expect("an entry stands below the store");
            relative_paths.push(relative.to_string_lossy().replace('\\', "/"));
            let file_type = entry.file_type().expect("the entry type is readable");
            if file_type.is_dir() {
                pending.push(entry_path);
            }
        }
    }
    relative_paths.sort();
    return relative_paths;
}

/// What:
///  The expected store paths a recipe create makes for the control guest.
/// Why:
///  Both the check-home and started-home arms expect the same two folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [GUEST_NAME, join(GUEST_NAME, 'shared')];
/// ```
fn expected_store_paths() -> Vec<String> {
    return vec![String::from(GUEST_NAME), format!("{GUEST_NAME}/shared")];
}

/// What:
///  Run one driver's create step with a stand-in that makes the machine store.
/// Why:
///  The store controls share the disposable layout and complete environment check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = await runCreate({ driver, folders, checkHome });
/// ```
fn run_store_writing_create(
    driver_binary: &str,
    scenario: CheckHomeScenario,
    prefix: &str,
) -> (tempfile::TempDir, Output) {
    // Make one disposable case and lay out its folders and stand-ins.
    // Why: No store control writes outside its own case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = await freshCase(prefix); prepareCase(scratch.path, scenario);
    // ```
    let scratch: tempfile::TempDir = fresh_case(prefix);
    prepare_case(scratch.path(), scenario);
    // Copy the driver environment and turn on the store-writing stand-in.
    // Why: The same child environment is checked with one extra control variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { ...driverEnvironment(caseRoot, scenario), [WRITE_MACHINE_STORE_VARIABLE]: '1' };
    // ```
    let mut driver_map: BTreeMap<String, String> = driver_environment(scratch.path(), scenario);
    set_variable(&mut driver_map, WRITE_MACHINE_STORE_VARIABLE, "1");
    // Run the real driver and let the stand-in recipe step write the store.
    // Why: The control reads the store the shipped driver made under the child's HOME.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await runGuestDriver(driverBinary, caseRoot, environment);
    // ```
    let output: Output = run_guest_driver(driver_binary, scratch.path(), &driver_map);
    assert!(
        output.status.success(),
        "driver {driver_binary} create succeeded; stderr: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return (scratch, output);
}

/// What:
///  A named check home keeps the recipe's machine store inside the check home.
/// Why:
///  Nothing a check's children make may land in the account home it replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathsUnder(checkHomeStore)).toEqual([GUEST_NAME, join(GUEST_NAME, 'shared')]);
/// expect(pathsUnder(startedStore)).toEqual([]);
/// ```
#[test]
fn snapshot_schedule_check_home_keeps_the_recipe_store_inside_the_check_home() {
    let (scratch, _output): (tempfile::TempDir, Output) = run_store_writing_create(
        env!("CARGO_BIN_EXE_check_guest_snapshot_schedule"),
        CheckHomeScenario::Named,
        "store-check-home-sanoid-",
    );
    let case_root: &Path = scratch.path();
    assert_eq!(
        store_paths_under_home(case_root.join("check-home/home").as_path()),
        expected_store_paths(),
        "the check home holds the recipe store"
    );
    assert_eq!(
        store_paths_under_home(case_root.join("started-home").as_path()),
        Vec::<String>::new(),
        "the home the check started with holds no store"
    );
}

/// What:
///  Without a named check home the recipe store lands under the started home.
/// Why:
///  The doctor and snapshot-schedule drivers keep the inherited home outside a check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathsUnder(startedStore)).toEqual([GUEST_NAME, join(GUEST_NAME, 'shared')]);
/// ```
#[test]
fn without_a_named_check_home_the_recipe_store_lands_under_the_started_home() {
    let drivers: [(&str, &str); 2] = [
        (
            "check_guest_doctor",
            env!("CARGO_BIN_EXE_check_guest_doctor"),
        ),
        (
            "check_guest_snapshot_schedule",
            env!("CARGO_BIN_EXE_check_guest_snapshot_schedule"),
        ),
    ];
    for (driver_name, driver_binary) in drivers {
        let (scratch, _output): (tempfile::TempDir, Output) = run_store_writing_create(
            driver_binary,
            CheckHomeScenario::Absent,
            "store-started-home-",
        );
        let case_root: &Path = scratch.path();
        assert_eq!(
            store_paths_under_home(case_root.join("started-home").as_path()),
            expected_store_paths(),
            "{driver_name} writes the recipe store under the started home"
        );
        assert!(
            !case_root.join("check-home").exists(),
            "{driver_name} makes no check-home folder without naming one"
        );
    }
}
