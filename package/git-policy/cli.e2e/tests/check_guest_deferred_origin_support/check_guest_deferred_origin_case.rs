//! What:
//!  One disposable deferred-origin fixture case:
//!  its directories,
//!  fixed PATH stand-ins,
//!  captured environment and actual record.
//! Why:
//!  Every captured case runs in its own disposable tree with only inert local
//!  stand-ins on PATH and no inherited session variables.
//!  The same case can
//!  run through the library entry or the compiled executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const caseDir = await freshRoot(name);
//! // make stand-in links, write config and inputs, run driver, read records
//! ```

/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

/// Import JSON's value type for case inputs and records.
/// What:
///     `Value` holds the fixture's input and expected JSON objects (sibling
///     typed structs would fix one case shape).
/// Why:
///     Cases are compared as whole JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const input = testCase.input;
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import the ordered map for the isolated child environment.
/// What:
///     `BTreeMap` owns one variable per name in deterministic order (siblings
///     `HashMap` is unordered and `Vec` needs duplicate handling).
/// Why:
///     Every child receives exactly this environment,
/// clearing inherited ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { ... };
/// ```
use std::collections::BTreeMap;

/// Import filesystem calls for the disposable case folders.
/// What:
///     `fs` creates folders and writes the case config and preexisting files,
///     and `Permissions` states the runtime folder's owner-only mode (sibling
///     `DirBuilder` only creates folders).
/// Why:
///     Each case owns fresh isolated directories and files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// Import the compiled executable path and command runner for binary cases.
/// What:
///     `Command` starts the deferred-origin executable with its cleared
///     environment and captured streams (sibling `spawn` streams separately).
/// Why:
///     CLI caller cases prove the real executable's exit status and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the shared recipe runner path for call normalization.
/// What:
///     `guest_recipe_path` is the absolute recipe driver path every `node`
///     recipe call names (sibling `guest_recipe_argument_words` builds words).
/// Why:
///     The committed fixture stores that path as `<recipe-driver>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECIPE_DRIVER = resolve(import.meta.dirname, '../../zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts');
/// ```
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;

/// Import the production runner that starts stand-ins through the supervisor.
/// What:
///     `SupervisorProgramRunner::with_environment` runs one command array with
///     a replaced environment (sibling `new` inherits this process's).
/// Why:
///     A library case gives every child only the case's fixed PATH and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// Import the driver library entries under test.
/// What:
///     `parse_deferred_origin_command` parses the clap line;
///     `DeferredOriginEnvironment` carries backend and provider facts;
///     `run_deferred_origin_command` executes one step.
/// Why:
///     The fixture cases run the same parsing and execution entry the binary
///     uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = parseDeferredOriginCommand(argv);
/// await runDeferredOriginCommand(command, environment, defaultLogDir, packageRoot, runner, reporter);
/// ```
use git_policy_cli_e2e::check_guest_deferred_origin::run_deferred_origin_command;
use git_policy_cli_e2e::check_guest_deferred_origin_command::parse_deferred_origin_command;
use git_policy_cli_e2e::check_guest_deferred_origin_environment::DeferredOriginEnvironment;

/// Import the case helpers from this support folder.
use super::check_guest_deferred_origin_fixture::{
    bool_field,
    cases_from_text,
    file_record,
    fresh_root,
    log_files,
    materialize_word,
    normalize_text,
    normalize_value,
    read_calls,
    snapshot_record,
    string_field,
    tiny_package_root,
};
use super::check_guest_deferred_origin_reporter::CapturingReporter;
use super::check_guest_deferred_origin_stand_in::install_stand_ins;

/// The environment variable naming the stand-in config file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG_VARIABLE = 'CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CONFIG';
/// ```
const CONFIG_VARIABLE: &str = "CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CONFIG";

/// The environment variable naming the stand-in call record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLS_VARIABLE = 'CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CALLS';
/// ```
const CALLS_VARIABLE: &str = "CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_CALLS";

/// The environment variable naming the stand-in counter file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTERS_VARIABLE = 'CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_COUNTERS';
/// ```
const COUNTERS_VARIABLE: &str = "CHECK_GUEST_DEFERRED_ORIGIN_STANDIN_COUNTERS";

/// One output folder path as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path;
/// ```
fn path_word(path: &Path) -> String {
    // What: Convert a path into owned text for an argument or variable.
    // Why:  Commands and fixture records compare strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(path);
    // ```
    return path.to_string_lossy().into_owned();
}

/// Put one variable into the case environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// env[name] = value;
/// ```
fn set_variable(
    variables: &mut BTreeMap<String, String>,
    name: &str,
    value: &str,
) {
    // What: Copy the name and value into the owned environment map.
    // Why:  One map is handed to every child of the case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env[name] = value;
    // ```
    variables.insert(name.to_owned(), value.to_owned());
}

/// Build an object JSON value from named fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // What: Insert each named field into a fresh map.
    // Why:  The actual case record has the same field names as the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.fromEntries(pairs);
    // ```
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Run one case through the library and answer its exit code and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = parseDeferredOriginCommand(argv);
/// await runDeferredOriginCommand(command, environment, defaultLogDir, packageRoot, runner, reporter);
/// ```
fn run_through_library(
    argv: &[String],
    base_env: &BTreeMap<String, String>,
    case_dir: &Path,
    default_log_text: &str,
    package_root: &Path,
) -> (i64, String, String) {
    // What: Parse the case's command line with the driver's clap grammar.
    // Why:  Every captured case uses the documented flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parseDeferredOriginCommand(argv);
    // ```
    let command = match parse_deferred_origin_command(argv) {
        Ok(parsed) => parsed,
        Err(error) => panic!("fixture command line parses: {error}"),
    };
    // What: Build the environment facts the case's child process would see.
    // Why:  Backend selection and provider records come from the same variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { backendEnv: baseEnv.MVM_BACKEND, home: join(caseDir, 'home'), providerRecordsOverride: baseEnv.MVM_PROVIDER_RECORDS_DIR };
    // ```
    machine_records::a_library_call_reads_this_cases_machine_records(
        case_dir.join("home").as_path(),
        base_env
            .get("MVM_PROVIDER_RECORDS_DIR")
            .map(String::as_str),
    );
    let environment: DeferredOriginEnvironment = DeferredOriginEnvironment {
        backend_env: base_env.get("MVM_BACKEND").cloned(),
        home: case_dir.join("home"),
        provider_records_override: base_env.get("MVM_PROVIDER_RECORDS_DIR").cloned(),
    };
    // What: Build the supervisor runner with only the case environment.
    // Why:  No inherited session variable reaches any child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pairs = Object.entries(baseEnv);
    // ```
    let pairs: Vec<(String, String)> = base_env
        .iter()
        .map(|(name, value)| return (name.clone(), value.clone()))
        .collect();
    let mut runner: SupervisorProgramRunner = SupervisorProgramRunner::with_environment(pairs);
    // What: Build a reporter that stores the lifecycle lines.
    // Why:  The comparison checks stdout and stderr text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reporter = { stdout: [], stderr: [], keptGuest() {}, ... };
    // ```
    let mut reporter: CapturingReporter = CapturingReporter::default();
    // What: Run the driver command and keep its first refusal.
    // Why:  The exit status and printed error line match a failed process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await runDeferredOriginCommand(...); } catch (error) { console.error(String(error)); process.exitCode = 1; }
    // ```
    let result = run_deferred_origin_command(
        &command,
        &environment,
        default_log_text,
        package_root,
        &mut runner,
        &mut reporter,
    );
    // What: Form the exit status and final refusal line.
    // Why:  The executable prints `name: message` and exits one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exitCode = 0; // or 1 and stderr.push(`${name}: ${message}`)
    // ```
    let exit_code: i64 = match result {
        Ok(()) => 0,
        Err(refusal) => {
            reporter
                .stderr_lines
                .push(format!("{}: {}", refusal.name(), refusal.message()));
            1
        }
    };
    // What: Join the reporter's stdout lines each with a newline.
    // Why:  `println!` ends every output line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = reporter.stdout.map(line => line + '\n').join('');
    // ```
    let mut stdout: String = String::new();
    for line in &reporter.stdout_lines {
        stdout.push_str(line.as_str());
        stdout.push('\n');
    }
    // What: Join the reporter's stderr lines with one newline between them.
    // Why:  The fixture omits the trailing newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = reporter.stderr.join('\n');
    // ```
    let stderr: String = reporter.stderr_lines.join("\n");
    return (exit_code, stdout, stderr);
}

/// Run one case through the compiled executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(driver, argv, { env: baseEnv });
/// ```
fn run_through_binary(
    argv: &[String],
    base_env: &BTreeMap<String, String>,
    case_dir: &Path,
) -> (i64, String, String) {
    // What: Start the compiled driver with no inherited environment.
    // Why:  Only the case's fixed PATH and folders reach its children.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(driver, argv, { cwd: caseDir, env: baseEnv });
    // ```
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_deferred_origin"));
    let _ = command.args(argv);
    let _ = command.current_dir(case_dir);
    command.env_clear();
    for (name, value) in base_env {
        let _ = command.env(name, value);
    }
    // What: Wait for the executable and capture both streams.
    // Why:  The case compares exit status and output text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync(driver, argv, { env });
    // ```
    let output = command.output().expect("the driver executable runs");
    // What: Read the exit code, or minus one when none exists.
    // Why:  A scripted refusal exits one and a success exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exitCode = output.status ?? -1;
    // ```
    let exit_code: i64 = match output.status.code() {
        Some(code) => i64::from(code),
        None => -1,
    };
    return (
        exit_code,
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    );
}

/// Trim the final newlines the captured stderr normalization removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (text.endsWith('\n')) text = text.slice(0, -1);
/// ```
fn trim_trailing_newlines(text: &str) -> String {
    // What: Remove each trailing newline character.
    // Why:  The reference stderr ends at the last printable character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.replace(/\n+$/u, '');
    // ```
    let mut out: String = text.to_owned();
    while out.ends_with('\n') {
        out.pop();
    }
    return out;
}

/// Build the actual JSON record of one captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ exitCode, stdout, stderr, calls, logDirectory, logFiles, snapshot });
/// ```
pub fn run_case(
    case: &Value,
    use_binary: bool,
) -> Value {
    // What: Read the case name and its input object.
    // Why:  The name prefixes the disposable folder and the input holds every
    //       scripted fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = testCase.name; const input = testCase.input;
    // ```
    let case_name: &str = string_field(case, "name");
    let input: &Value = &case["input"];
    // What: Make this case's own disposable directory.
    // Why:  No two cases share logs, stand-ins or provider records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await freshRoot(`deferred-origin-${name}-`);
    // ```
    let root: tempfile::TempDir = fresh_root(format!("deferred-origin-{case_name}-").as_str());
    let case_dir: &Path = root.path();
    // What: Make the isolated home, temporary, XDG and binary folders.
    // Why:  Every child writes only below this case's directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(join(caseDir, 'home'), { recursive: true });
    // ```
    for folder in [
        "home",
        "tmp",
        "cache",
        "config",
        "data",
        "state",
        "runtime",
        "bin",
        "check-home",
    ] {
        // What: Create one folder inside the case directory.
        // Why:  The fixed environment names each of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await mkdir(join(caseDir, folder), { recursive: true });
        // ```
        let path: PathBuf = case_dir.join(folder);
        fs::create_dir_all(path.as_path()).expect("the case folder is made");
    }
    // What: Give the runtime folder the owner-only mode.
    // Why:  Programs that keep sockets require this mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(join(caseDir, 'runtime'), 0o700);
    // ```
    let runtime: PathBuf = case_dir.join("runtime");
    fs::set_permissions(runtime.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the runtime folder is owner only");
    // What: Install the three native stand-in links in the fixed PATH folder.
    // Why:  The driver reaches no real program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeStandInNodePrograms({ folder: join(caseDir, 'bin'), programs: { node, mvm, tar } });
    // ```
    let bin_dir: PathBuf = case_dir.join("bin");
    install_stand_ins(bin_dir.as_path());
    // What: Write the stand-in config and name its record files.
    // Why:  Every child process reads the answers and appends calls there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configPath = join(caseDir, 'standin.json');
    // await writeFile(configPath, JSON.stringify(input.standin));
    // ```
    let config_path: PathBuf = case_dir.join("standin.json");
    let config_text: String =
        serde_json::to_string(&input["standin"]).expect("stand-in config serializes");
    fs::write(config_path.as_path(), format!("{config_text}\n"))
        .expect("the stand-in config is written");
    let calls_path: PathBuf = case_dir.join("calls.jsonl");
    let counters_path: PathBuf = case_dir.join("counters.json");
    // What: Write every preexisting file the case names.
    // Why:  A virtual provider record or other input must exist before the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [relative, content] of Object.entries(input.preexisting ?? {})) writeFile(join(caseDir, relative), content);
    // ```
    if let Some(preexisting) = input["preexisting"].as_object() {
        for (relative_path, content_value) in preexisting {
            // What: Take the file text from the fixture value.
            // Why:  Every preexisting entry is a text file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const content = contentValue;
            // ```
            let Some(content) = content_value.as_str() else {
                continue;
            };
            // What: Make the target's parents and write its bytes.
            // Why:  The provider record folder may not exist yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdir(dirname(target), { recursive: true }); writeFile(target, content);
            // ```
            let target: PathBuf = case_dir.join(relative_path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("the preexisting parent folder is made");
            }
            fs::write(target.as_path(), content).expect("the preexisting file is written");
        }
    }
    // What: Materialize the fixture command line with this case's directory.
    // Why:  Every `<case>` path becomes a disposable absolute path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = input.argv.map(word => word.replaceAll('<case>', caseDir));
    // ```
    let argv: Vec<String> = match input["argv"].as_array() {
        Some(words) => words
            .iter()
            .map(|word| return materialize_word(word.as_str().unwrap_or(""), case_dir))
            .collect(),
        None => Vec::new(),
    };
    // What: Build the complete fixed environment for every child.
    // Why:  PATH holds only the inert stand-ins and no session variable leaks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { PATH: binDir, HOME: join(caseDir, 'home'), ... };
    // ```
    let mut base_env: BTreeMap<String, String> = BTreeMap::new();
    set_variable(&mut base_env, "PATH", path_word(bin_dir.as_path()).as_str());
    for (variable_name, folder) in [
        ("HOME", "home"),
        ("TMPDIR", "tmp"),
        ("XDG_RUNTIME_DIR", "runtime"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
        ("CHECK_HOME", "check-home"),
    ] {
        // What: Insert one folder path under the case directory.
        // Why:  Each program keeps its state inside the disposable tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env[name] = join(caseDir, folder);
        // ```
        let value: String = path_word(case_dir.join(folder).as_path());
        set_variable(&mut base_env, variable_name, value.as_str());
    }
    set_variable(
        &mut base_env,
        CONFIG_VARIABLE,
        path_word(config_path.as_path()).as_str(),
    );
    set_variable(
        &mut base_env,
        CALLS_VARIABLE,
        path_word(calls_path.as_path()).as_str(),
    );
    set_variable(
        &mut base_env,
        COUNTERS_VARIABLE,
        path_word(counters_path.as_path()).as_str(),
    );
    // What: Overlay the case's own environment variables.
    // Why:  `MVM_BACKEND` and provider record paths vary per case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of Object.entries(input.env ?? {})) env[name] = value.replaceAll('<case>', caseDir);
    // ```
    if let Some(fixture_env) = input["env"].as_object() {
        for (variable_name, value_value) in fixture_env {
            // What: Take the variable's text and replace case placeholders.
            // Why:  The environment is text the child reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // env[name] = materializeWord(value, caseDir);
            // ```
            let Some(value) = value_value.as_str() else {
                continue;
            };
            let materialized: String = materialize_word(value, case_dir);
            set_variable(&mut base_env, variable_name, materialized.as_str());
        }
    }
    // What: Build the scratch default log folder this case uses when
    // `--log-dir` is absent.
    // Why:  Tests never touch the repository's real default log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = join(caseDir, 'default-logs');
    // ```
    let default_log_path: PathBuf = case_dir.join("default-logs");
    let default_log_text: String = path_word(default_log_path.as_path());
    // What: Build a tiny package root for the snapshot copy.
    // Why:  A real repository copy would repeat hundreds of megabytes per case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = tinyPackageRoot(caseDir);
    // ```
    let package_root: PathBuf = tiny_package_root(case_dir);
    // What: Run the case through the chosen entry.
    // Why:  Library cases keep snapshot copies tiny; binary cases prove the CLI.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = mode === 'binary' ? runThroughBinary(...) : runThroughLibrary(...);
    // ```
    let (exit_code, stdout_raw, stderr_raw) = if use_binary {
        // What: Refuse a binary case that would use the repository default
        // log folder.
        // Why:  A test must never write into the package's real target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (input.defaultLogDir) throw new Error('binary case needs an explicit log dir');
        // ```
        if bool_field(input, "defaultLogDir") {
            panic!("the binary case {case_name} would write the repository default log folder");
        }
        // What: Run the compiled executable with this case's words and env.
        // Why:  CLI caller controls prove the real entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runThroughBinary(argv, baseEnv, caseDir);
        // ```
        run_through_binary(argv.as_slice(), &base_env, case_dir)
    } else {
        // What: Run the reusable library entry with the tiny package root.
        // Why:  Fixture comparisons avoid copying the repository tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runThroughLibrary(argv, baseEnv, caseDir, defaultLogDir, packageRoot);
        // ```
        run_through_library(
            argv.as_slice(),
            &base_env,
            case_dir,
            default_log_text.as_str(),
            package_root.as_path(),
        )
    };
    // What: Order the literal path replacements longest first.
    // Why:  The scratch default path lies inside the case directory and must
    //       become `<default-log-dir>` before the case becomes `<case>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replacements = [[defaultLogDir, '<default-log-dir>'], [recipeDriver, '<recipe-driver>'], [caseDir, '<case>']];
    // ```
    let recipe_path: String = path_word(guest_recipe_path().as_path());
    let replacements: Vec<(String, String)> = vec![
        (default_log_text.clone(), String::from("<default-log-dir>")),
        (recipe_path, String::from("<recipe-driver>")),
        (path_word(case_dir), String::from("<case>")),
    ];
    // What: Normalize the actual streams into the fixture's placeholder form.
    // Why:  Timestamps and scratch paths are the only varying parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = normalizeText(stdoutRaw, replacements);
    // const stderr = normalizeText(stderrRaw, replacements).replace(/\n+$/u, '');
    // ```
    let stdout: String = normalize_text(stdout_raw.as_str(), &replacements);
    let stderr: String =
        trim_trailing_newlines(normalize_text(stderr_raw.as_str(), &replacements).as_str());
    // What: Choose the actual log folder and build its record.
    // Why:  A default-log case writes below the scratch default folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = input.defaultLogDir ? defaultLogPath : join(caseDir, 'logs');
    // ```
    let log_dir: PathBuf = if bool_field(input, "defaultLogDir") {
        default_log_path
    } else {
        case_dir.join("logs")
    };
    // What: Build and normalize the log folder record.
    // Why:  Its path and mode are compared with the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDirectory = fileRecord(logDir);
    // ```
    let mut log_directory_record: Value = file_record(log_dir.as_path());
    normalize_value(&mut log_directory_record, &replacements);
    // What: Build and normalize every log file record.
    // Why:  Contents, modes and paths are compared for each log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logFileRecords = logFiles(logDir).map(record => normalize(record));
    // ```
    let mut log_file_records: Vec<Value> = log_files(log_dir.as_path());
    for record in &mut log_file_records {
        normalize_value(record, &replacements);
    }
    // What: Read and normalize the recorded child calls.
    // Why:  Program names, argument arrays and their order are compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = normalize(readCalls(callsPath));
    // ```
    let mut calls: Value = read_calls(calls_path.as_path());
    normalize_value(&mut calls, &replacements);
    // What: Read the snapshot folder facts.
    // Why:  The fixture proves whether the snapshot was made and copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = snapshotRecord(logDir);
    // ```
    let snapshot: Value = snapshot_record(log_dir.as_path());
    return object_of(vec![
        ("exitCode", Value::from(exit_code)),
        ("stdout", Value::String(stdout)),
        ("stderr", Value::String(stderr)),
        ("calls", calls),
        ("logDirectory", log_directory_record),
        ("logFiles", Value::Array(log_file_records)),
        ("snapshot", snapshot),
    ]);
}

/// Read one committed case document from embedded text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readCases(cliCasesText);
/// ```
pub fn cases_of(document_text: &str) -> Vec<Value> {
    // What: Delegate to the fixture parser.
    // Why:  Both integration test files read the same shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return casesFromText(documentText);
    // ```
    return cases_from_text(document_text);
}
