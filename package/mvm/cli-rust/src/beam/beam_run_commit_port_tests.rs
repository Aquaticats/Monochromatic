//! What:
//!     Compares this crate's run-commit template answers with today's
//!     TypeScript port over the same Beam stand-in worlds.
//! Why:
//!     The Rust port piece is not called by a command yet,
//!     so these controls are its only comparison with today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-run-commit-port.test.ts: write two identical stand-in worlds, run both ports, compare.
//! ```

/// Import the port functions under test and their failure formatter.
use super::{
    MachineGoneReason,
    create_template,
    list_templates,
    machine_gone_after_pull,
    remove_template,
    template_failure_text,
};
/// Import the Beam command words a call starts with.
use crate::beam::beam_list_command::BeamCommand;
/// Import one Beam answer for the formatter controls.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;
/// Import the real search path a child finds Node on.
use monochromatic_empty_home::real_search_path;
/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller handed to every port call,
///     `WhoAskedParts` builds one from a test's environment and streams,
///     and `AskedToEnd` is the command's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     Each case reads its stand-in folder from this caller's environment rather than the test process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};
/// Import the map that holds one command's environment.
use std::collections::HashMap;
/// Import the owned operating-system string type of one environment entry.
use std::ffi::OsString;
/// Import the filesystem calls that build each world.
use std::fs;
/// Import the owned path type for the stand-in and driver paths.
use std::path::PathBuf;
/// Import the process builder that starts today's TypeScript port.
use std::process::Command;
/// Import the lock that keeps one case's stand-in folder from another case.
use std::sync::Mutex;
/// Import the clock for the turns control.
use std::time::Instant;
/// Import the disposable folder builder.
use tempfile::TempDir;

/// Serializes the cases,
/// because a Rust port call reads the stand-in folder from its environment.
static CASE_LOCK: Mutex<()> = Mutex::new(());

/// Runs today's TypeScript port over the same stand-in world as the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const driver = async (op) => { ... };
/// ```
const DRIVER_TS: &str = r#"
import { writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const op = process.env.MVM_TEST_OP ?? '';
const templateModule = await import(pathToFileURL(process.env.MVM_TEST_TEMPLATE_MODULE ?? '').href);
const portModule = await import(pathToFileURL(process.env.MVM_TEST_PORT_MODULE ?? '').href);
const goneModule = await import(pathToFileURL(process.env.MVM_TEST_GONE_MODULE ?? '').href);
const machineName = process.env.MVM_TEST_MACHINE ?? '';
const templateName = process.env.MVM_TEST_TEMPLATE ?? '';
const worktree = process.env.MVM_TEST_WORKTREE ?? '';
let result;
try {
  if (op === 'list') {
    result = { names: await templateModule.listBeamTemplates() };
  } else if (op === 'create') {
    await portModule.beamRunCommitPort.createTemplate({
      machineName,
      templateName,
      templatePresent: false,
      ...(worktree === '' ? {} : { worktree }),
    });
    result = { ok: true };
  } else if (op === 'remove') {
    await portModule.beamRunCommitPort.removeTemplate({ templateName });
    result = { ok: true };
  } else if (op === 'gone') {
    const reason = await portModule.beamRunCommitPort.machineGoneAfterPull(machineName);
    result = (reason === goneModule.MACHINE_STILL_STANDS)
      ? { gone: 'still-stands' }
      : (reason.kind === 'because')
        ? { because: reason.words }
        : (reason.kind === 'spot-taken-back')
          ? { gone: 'spot-taken-back' }
          : { gone: 'unknown' };
  } else {
    throw new Error(`unknown op ${op}`);
  }
} catch (error) {
  result = { error: error instanceof Error ? error.message : String(error) };
}
writeFileSync(process.env.MVM_TEST_RESULT_FILE ?? '', JSON.stringify(result));
"#;

/// One case's folder and stand-in state.
struct Sandbox {
    /// The folder kept alive while the case runs.
    _root: TempDir,
    /// The stand-in state folder holding `world.json` and the call log.
    state: PathBuf,
    /// The results folder holding the driver and its answer file.
    work: PathBuf,
}

/// Build a sandbox holding one stand-in world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sandbox = (world) => { writeFileSync(join(state, 'world.json'), JSON.stringify(world)); };
/// ```
fn make_sandbox(world: &serde_json::Value) -> Sandbox {
    // What: a disposable folder this case owns.
    // Why:  the stand-in reads its world from a folder only this case owns.
    let root: TempDir = tempfile::Builder::new()
        .prefix("beam-port-")
        .tempdir()
        .expect("the case folder must be creatable");
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(state.join("world.json").as_path(), world.to_string())
        .expect("the world file must be writable");
    let work: PathBuf = root.path().join("work");
    fs::create_dir_all(work.as_path()).expect("the work folder must be creatable");
    return Sandbox {
        _root: root,
        state,
        work,
    };
}

/// The Beam command both ports start:
/// Node on the stand-in script.
fn beam_command() -> BeamCommand {
    // What: the stand-in script today's TypeScript tests use.
    // Why:  both ports ask it, so its call log and world are comparable.
    let stand_in: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    return BeamCommand {
        executable: String::from("node"),
        leading: vec![
            stand_in
                .to_str()
                .expect("the stand-in path must be UTF-8")
                .to_owned(),
        ],
    };
}

/// The parameters one case passes to both ports.
struct Case {
    /// The operation word both ports receive.
    op: &'static str,
    /// The machine name without mvm's prefix.
    machine: &'static str,
    /// The template name.
    template: &'static str,
    /// The worktree words,
    /// empty for none.
    worktree: &'static str,
}

/// Parse one JSON text the test builds by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = (text) => JSON.parse(text);
/// ```
fn parsed_json(text: String) -> serde_json::Value {
    return serde_json::from_str(text.as_str()).expect("the built JSON must parse");
}

/// Make who asked for one port call over this case's stand-in world.
/// What:
///     `who_for_port_call` builds a caller whose environment names the stand-in's world folder and Node's search path.
///     Its sibling is the case's Rust answer below.
/// Why:
///     Every port call reads its environment and streams from this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForPortCall(sandbox) { return WhoAsked.fromParts({ words: [], environment: new Map([['MVM_FAKE_BEAM_DIR', sandbox.state], ['PATH', realSearchPath()]]), ... }); }
/// ```
fn who_for_port_call(sandbox: &Sandbox) -> WhoAsked {
    // What: this caller's environment naming the stand-in world and the search path Node sits on.
    // Why:  the stand-in reads the world from the caller's environment and Beam's command is found on its PATH.
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    environment.insert(
        OsString::from("MVM_FAKE_BEAM_DIR"),
        sandbox.state.as_os_str().to_owned(),
    );
    environment.insert(OsString::from("PATH"), real_search_path());
    // What: the caller with those variables and sink streams.
    // Why:  the port call reads every fact from this value.
    return WhoAsked::from_parts(WhoAskedParts {
        words: Vec::new(),
        environment,
        working_folder: Some(sandbox.work.clone()),
        home: Some(sandbox._root.path().to_path_buf()),
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Answer one case with the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rustAnswer = async (c) => { ... };
/// ```
fn rust_answer(
    case: &Case,
    sandbox: &Sandbox,
) -> serde_json::Value {
    let _guard = CASE_LOCK
        .lock()
        .expect("the case lock must not be poisoned");
    // What: this case's caller naming the stand-in world.
    // Why:  the port call reads the world folder from its caller's environment.
    let who: WhoAsked = who_for_port_call(sandbox);
    let command: BeamCommand = beam_command();
    if case.op == "list" {
        return match list_templates(&who, &command) {
            Ok(names) => parsed_json(format!("{{\"names\": {}}}", serde_json::Value::from(names))),
            Err(message) => parsed_json(format!(
                "{{\"error\": {}}}",
                serde_json::Value::from(message)
            )),
        };
    }
    if case.op == "create" {
        let worktree: Option<&str> = if case.worktree.is_empty() {
            None
        } else {
            Some(case.worktree)
        };
        return match create_template(&who, &command, case.machine, case.template, worktree) {
            Ok(()) => parsed_json(String::from("{\"ok\": true}")),
            Err(message) => parsed_json(format!(
                "{{\"error\": {}}}",
                serde_json::Value::from(message)
            )),
        };
    }
    if case.op == "remove" {
        return match remove_template(&who, &command, case.template) {
            Ok(()) => parsed_json(String::from("{\"ok\": true}")),
            Err(message) => parsed_json(format!(
                "{{\"error\": {}}}",
                serde_json::Value::from(message)
            )),
        };
    }
    return match machine_gone_after_pull(&who, &command, case.machine) {
        super::MachinePresence::StillStands => {
            parsed_json(String::from("{\"gone\": \"still-stands\"}"))
        }
        super::MachinePresence::Gone {
            reason: MachineGoneReason::Because {
                words,
            },
        } => parsed_json(format!(
            "{{\"because\": {}}}",
            serde_json::Value::from(words)
        )),
        super::MachinePresence::Gone {
            reason: MachineGoneReason::SpotTakenBack,
        } => parsed_json(String::from("{\"gone\": \"spot-taken-back\"}")),
        super::MachinePresence::Gone {
            reason: MachineGoneReason::Unknown,
        } => parsed_json(String::from("{\"gone\": \"unknown\"}")),
    };
}

/// Answer one case with today's TypeScript port over the same stand-in world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tsAnswer = async (c) => { ... };
/// ```
fn ts_answer(
    case: &Case,
    sandbox: &Sandbox,
) -> serde_json::Value {
    // What: the Node driver script, written once into this case's folder.
    // Why:  node --eval cannot read a multi-line script with import paths from an argument reliably.
    let driver: PathBuf = sandbox.work.join("driver.ts");
    fs::write(driver.as_path(), DRIVER_TS).expect("the driver must be writable");
    let result_file: PathBuf = sandbox.work.join("result.json");
    // What: the checkout's TypeScript sources today's port and template functions live in.
    // Why:  both modules are imported by today's program itself.
    let cli_src: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cli/src");
    let template_module: PathBuf = cli_src.join("backend/beam/run-commit-template.ts");
    let port_module: PathBuf = cli_src.join("backend/beam/run-commit-port.ts");
    let gone_module: PathBuf = cli_src.join("backend/run-commit/machine-gone.ts");
    // What: the stand-in command today's runner reads from its variable.
    // Why:  without it the TypeScript port would ask the real Beam CLI.
    let stand_in: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    let beam_command_text: String = serde_json::to_string(&[
        "node",
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let output = Command::new("node")
        .arg(driver.as_path())
        .env("MVM_BEAM_COMMAND", beam_command_text)
        .env("MVM_FAKE_BEAM_DIR", sandbox.state.as_os_str())
        .env("MVM_TEST_OP", case.op)
        .env("MVM_TEST_MACHINE", case.machine)
        .env("MVM_TEST_TEMPLATE", case.template)
        .env("MVM_TEST_WORKTREE", case.worktree)
        .env("MVM_TEST_RESULT_FILE", result_file.as_os_str())
        .env("MVM_TEST_TEMPLATE_MODULE", template_module.as_os_str())
        .env("MVM_TEST_PORT_MODULE", port_module.as_os_str())
        .env("MVM_TEST_GONE_MODULE", gone_module.as_os_str())
        .output()
        .expect("today's TypeScript port must start");
    assert!(
        output.status.success(),
        "today's TypeScript port must answer the case: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let text: String =
        fs::read_to_string(result_file.as_path()).expect("the driver must write its answer");
    return serde_json::from_str(text.as_str()).expect("the driver answer must be JSON");
}

/// Read the stand-in's call log as sorted lines.
fn sorted_calls(state: &std::path::Path) -> String {
    let text: String = fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines() {
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines.sort();
    return lines.join("\n");
}

/// Read the stand-in's world file text.
fn world_text(state: &std::path::Path) -> String {
    return fs::read_to_string(state.join("world.json"))
        .expect("the stand-in world must stay readable");
}

/// Read the world a port left,
/// without the moment the stand-in stamped on a saved template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = JSON.parse(readFileSync(worldPath, 'utf8')); for (const t of Object.values(left.templates ?? {})) delete t.createdAtMs;
/// ```
fn normalized_world(state: &std::path::Path) -> serde_json::Value {
    let mut left: serde_json::Value =
        serde_json::from_str(world_text(state).as_str()).expect("the world left must be JSON");
    if let Some(templates) = left
        .get_mut("templates")
        .and_then(serde_json::Value::as_object_mut)
    {
        for record in templates.values_mut() {
            if let Some(object) = record.as_object_mut() {
                object.remove("createdAtMs");
            }
        }
    }
    return left;
}

/// Run both ports over identical stand-in worlds and require the same answer,
/// calls and world left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, case, world) => { ... };
/// ```
fn check_both(
    name: &str,
    case: &Case,
    world: serde_json::Value,
) -> serde_json::Value {
    // What: the two worlds, one per port.
    // Why:  a save or removal changes the world, so neither port may see the other's work.
    let rust_sandbox: Sandbox = make_sandbox(&world);
    let ts_sandbox: Sandbox = make_sandbox(&world);
    let rust_result: serde_json::Value = rust_answer(case, &rust_sandbox);
    let ts_result: serde_json::Value = ts_answer(case, &ts_sandbox);
    assert_eq!(
        rust_result, ts_result,
        "both ports must answer {name} alike"
    );
    assert_eq!(
        sorted_calls(rust_sandbox.state.as_path()),
        sorted_calls(ts_sandbox.state.as_path()),
        "both ports must ask Beam the same questions for {name}"
    );
    assert_eq!(
        normalized_world(rust_sandbox.state.as_path()),
        normalized_world(ts_sandbox.state.as_path()),
        "both ports must leave the same stand-in world for {name}"
    );
    return rust_result;
}

/// Build one world from its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (machines, templates, scenario) => ({ machines, templates, ...scenario });
/// ```
fn world(
    machines: Vec<(&str, Option<&str>, Option<&str>)>,
    templates: Vec<&str>,
    scenario: Vec<(&str, serde_json::Value)>,
) -> serde_json::Value {
    let mut machine_map = serde_json::Map::new();
    for (name, template, status) in machines {
        let mut spec = serde_json::Map::new();
        spec.insert("cpu".to_owned(), serde_json::Value::from(4_000));
        spec.insert("memory".to_owned(), serde_json::Value::from(8_192));
        spec.insert("cpu_tier".to_owned(), serde_json::Value::from("spot"));
        let mut record = serde_json::Map::new();
        record.insert("name".to_owned(), serde_json::Value::from(name));
        record.insert(
            "status".to_owned(),
            serde_json::Value::from(status.unwrap_or("running")),
        );
        record.insert("spec".to_owned(), serde_json::Value::Object(spec));
        if let Some(template_name) = template {
            record.insert(
                "template".to_owned(),
                serde_json::Value::from(template_name),
            );
        }
        machine_map.insert(name.to_owned(), serde_json::Value::Object(record));
    }
    let mut template_map = serde_json::Map::new();
    for name in templates {
        template_map.insert(name.to_owned(), serde_json::Value::from(true));
    }
    let mut root = serde_json::Map::new();
    root.insert(
        "machines".to_owned(),
        serde_json::Value::Object(machine_map),
    );
    root.insert(
        "templates".to_owned(),
        serde_json::Value::Object(template_map),
    );
    for (key, value) in scenario {
        root.insert(key.to_owned(), value);
    }
    return serde_json::Value::Object(root);
}

/// The templates Beam lists are the names a run may start from,
/// in order,
/// and a hostile world with a failed or odd listing answers today's refusal.
#[test]
fn lists_templates_like_today() {
    let plain: Case = Case {
        op: "list",
        machine: "",
        template: "",
        worktree: "",
    };
    let names: serde_json::Value = check_both(
        "two templates",
        &plain,
        world(
            Vec::new(),
            vec!["wt-b", "wt-a", "mvm-dt-00000001-01234567"],
            Vec::new(),
        ),
    );
    assert_eq!(
        names,
        parsed_json(String::from(
            r#"{"names": ["mvm-dt-00000001-01234567", "wt-a", "wt-b"]}"#
        ))
    );
    let failed: serde_json::Value = check_both(
        "a listing Beam refused",
        &plain,
        world(
            Vec::new(),
            Vec::new(),
            vec![(
                "templateListFails",
                serde_json::Value::from("quota: 0123456789abcdef; token sk-secret-0123456789"),
            )],
        ),
    );
    let message: &str = failed["error"]
        .as_str()
        .expect("a failed listing must answer an error");
    assert!(
        message.starts_with("the beam command for vm template list exited 1: "),
        "the failure must name the listing and its status: {message}"
    );
    let hostile: serde_json::Value = check_both(
        "a templates value that is a list",
        &plain,
        world(
            Vec::new(),
            Vec::new(),
            vec![(
                "templates",
                parsed_json(String::from(r#"[{"name": "wt-a"}, 5]"#)),
            )],
        ),
    );
    assert_eq!(
        hostile,
        parsed_json(String::from(r#"{"names": ["0", "1"]}"#))
    );
}

/// The running machine is saved under the run's template name,
/// with the worktree description when one is given,
/// in the same call and failure words.
#[test]
fn saves_a_template_like_today() {
    let plain: Case = Case {
        op: "create",
        machine: "wt-e1a2b3c4",
        template: "wt-0123456789ab",
        worktree: "",
    };
    let saved: serde_json::Value = check_both(
        "a template with no worktree",
        &plain,
        world(Vec::new(), Vec::new(), Vec::new()),
    );
    assert_eq!(saved, parsed_json(String::from(r#"{"ok": true}"#)));
    let described: Case = Case {
        worktree: "/home/user/work tree",
        ..plain
    };
    check_both(
        "a template with worktree words",
        &described,
        world(Vec::new(), Vec::new(), Vec::new()),
    );
    let refused: serde_json::Value = check_both(
        "a save Beam refused",
        &plain,
        world(
            Vec::new(),
            Vec::new(),
            vec![("templateCreateFails", serde_json::Value::from("disk full"))],
        ),
    );
    let message: &str = refused["error"]
        .as_str()
        .expect("a failed save must answer an error");
    assert!(
        message.starts_with(
            "the beam command for saving template wt-0123456789ab from mvm-wt-e1a2b3c4 exited 1: "
        ),
        "the failure must name both names and the status: {message}"
    );
}

/// A template is replaced by removing the old one then saving the new one,
/// and a removal Beam refused or never answered keeps today's sentence.
#[test]
fn removes_a_template_like_today() {
    let remove: Case = Case {
        op: "remove",
        machine: "",
        template: "wt-0123456789ab",
        worktree: "",
    };
    let removed: serde_json::Value = check_both(
        "a template that stands",
        &remove,
        world(Vec::new(), vec!["wt-0123456789ab"], Vec::new()),
    );
    assert_eq!(removed, parsed_json(String::from(r#"{"ok": true}"#)));
    let refused: serde_json::Value = check_both(
        "a removal Beam refused",
        &remove,
        world(
            Vec::new(),
            vec!["wt-0123456789ab"],
            vec![("templateRmFails", serde_json::Value::from("still in use"))],
        ),
    );
    assert_eq!(
        refused["error"].as_str(),
        Some(
            "the beam command for removing template wt-0123456789ab exited 1: Error: still in use"
        )
    );
    let timed_out: ProgramAnswer = ProgramAnswer {
        status: None,
        stdout: String::new(),
        stderr: String::from("stuck removing\n"),
        timed_out: true,
    };
    assert_eq!(
        template_failure_text("removing template wt-a", &timed_out),
        "the beam command for removing template wt-a did not finish before its deadline; it said: stuck removing"
    );
}

/// A machine that still runs or starts still stands,
/// one listed as stopped
/// or absent is gone with Beam's reason,
/// and Beam's unbeatable answer stands.
#[test]
fn says_whether_a_machine_still_stands_like_today() {
    let gone: Case = Case {
        op: "gone",
        machine: "wt-e1a2b3c4",
        template: "",
        worktree: "",
    };
    let running: serde_json::Value = check_both(
        "a running machine",
        &gone,
        world(
            vec![("mvm-wt-e1a2b3c4", None, Some("running"))],
            Vec::new(),
            Vec::new(),
        ),
    );
    assert_eq!(
        running,
        parsed_json(String::from(r#"{"gone": "still-stands"}"#))
    );
    let starting: serde_json::Value = check_both(
        "a starting machine",
        &gone,
        world(
            vec![("mvm-wt-e1a2b3c4", None, Some("starting"))],
            Vec::new(),
            Vec::new(),
        ),
    );
    assert_eq!(
        starting,
        parsed_json(String::from(r#"{"gone": "still-stands"}"#))
    );
    let absent: serde_json::Value = check_both(
        "an absent machine",
        &gone,
        world(Vec::new(), Vec::new(), Vec::new()),
    );
    assert_eq!(absent, parsed_json(String::from(r#"{"gone": "unknown"}"#)));
    let preempted_machines: serde_json::Value = parsed_json(String::from(
        r#"{"mvm-wt-e1a2b3c4": {"name": "mvm-wt-e1a2b3c4", "status": "stopped", "stop_reason": "preempted", "spec": {"cpu": 4000, "memory": 8192}}}"#,
    ));
    let preempted: serde_json::Value = check_both(
        "a machine Beam took back",
        &gone,
        world(
            Vec::new(),
            Vec::new(),
            vec![("machines", preempted_machines)],
        ),
    );
    assert_eq!(
        preempted,
        parsed_json(String::from(r#"{"gone": "spot-taken-back"}"#))
    );
    let crashed_machines: serde_json::Value = parsed_json(String::from(
        r#"{"mvm-wt-e1a2b3c4": {"name": "mvm-wt-e1a2b3c4", "status": "error", "error": "  host power lost  ", "spec": {"cpu": 4000, "memory": 8192}}}"#,
    ));
    let crashed: serde_json::Value = check_both(
        "a machine with a reason",
        &gone,
        world(Vec::new(), Vec::new(), vec![("machines", crashed_machines)]),
    );
    assert_eq!(
        crashed,
        parsed_json(String::from(
            r#"{"because": "Beam reported host power lost"}"#
        ))
    );
    let unreadable: serde_json::Value = check_both(
        "a listing that could not be read",
        &gone,
        world(
            Vec::new(),
            Vec::new(),
            vec![("listFails", serde_json::Value::from("connection refused"))],
        ),
    );
    assert_eq!(
        unreadable,
        parsed_json(String::from(r#"{"gone": "still-stands"}"#))
    );
    let malformed: serde_json::Value = check_both(
        "a listing that printed no JSON",
        &gone,
        world(
            Vec::new(),
            Vec::new(),
            vec![("listAnswer", serde_json::Value::from("not json"))],
        ),
    );
    assert_eq!(
        malformed,
        parsed_json(String::from(r#"{"gone": "still-stands"}"#))
    );
}

/// The stand-in's call log records the exact Beam words both ports ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('asks beam vm template create with both names and the description', () => { ... });
/// ```
#[test]
fn asks_beam_the_same_words_as_today() {
    let case: Case = Case {
        op: "create",
        machine: "wt-e1a2b3c4",
        template: "wt-0123456789ab",
        worktree: "/tmp/wt",
    };
    let sandbox: Sandbox = make_sandbox(&world(Vec::new(), Vec::new(), Vec::new()));
    let _ = rust_answer(&case, &sandbox);
    let calls: String = sorted_calls(sandbox.state.as_path());
    let expected: String = format!(
        "{}",
        parsed_json(String::from(
            r#"{"args": ["--no-input", "--json", "vm", "template", "create", "mvm-wt-e1a2b3c4", "wt-0123456789ab", "--description", "mvm worktree /tmp/wt"]}"#
        ))
    );
    assert_eq!(
        calls, expected,
        "the save must ask Beam the exact words today's program asks"
    );
}

/// The two ports that take turns for the listing timing.
struct ListingPrograms {
    /// The one stand-in world both ports list from.
    sandbox: Sandbox,
}

/// Time one listing turn of the named side.
impl monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide
    for ListingPrograms
{
    fn time(
        &mut self,
        side: monochromatic_speed_comparison_in_turns::comparing_two_programs::Side,
    ) -> std::time::Duration {
        let started: Instant = Instant::now();
        if side == monochromatic_speed_comparison_in_turns::comparing_two_programs::Side::Subject {
            let _guard = CASE_LOCK
                .lock()
                .expect("the case lock must not be poisoned");
            let who: WhoAsked = who_for_port_call(&self.sandbox);
            let listed: Vec<String> =
                list_templates(&who, &beam_command()).expect("the Rust listing must answer");
            assert_eq!(listed, vec!["wt-a".to_owned()]);
        } else {
            let case: Case = Case {
                op: "list",
                machine: "",
                template: "",
                worktree: "",
            };
            let answered: serde_json::Value = ts_answer(&case, &self.sandbox);
            assert_eq!(
                answered,
                parsed_json(String::from(r#"{"names": ["wt-a"]}"#))
            );
        }
        return started.elapsed();
    }
}

/// The Rust listing answers in turns with today's port over the same stand-in,
/// and is not slower than it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes no longer than today in turns', () => { ... });
/// ```
#[test]
fn listing_takes_no_longer_than_todays_port_in_turns() {
    let mut programs: ListingPrograms = ListingPrograms {
        sandbox: make_sandbox(&world(Vec::new(), vec!["wt-a"], Vec::new())),
    };
    let judged =
        monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs(
            &mut programs,
            monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds {
                warm_up: 1,
                at_least: 3,
                at_most: 6,
            },
            monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds {
                figure:
                    monochromatic_speed_comparison_in_turns::judging_the_turns::Figure::NearFastest,
                most_times: 1.25,
                most_control_spread: 2.0,
            },
        );
    judged.expect_within("the Rust template listing answered against today's port");
}
