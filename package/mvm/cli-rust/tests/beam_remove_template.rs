//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend beam remove-template <name>`,
//!     over the Beam stand-in the TypeScript tests use,
//!     comparing both programs' streams,
//!     exit status,
//!     calls and world left.
//! Why:
//!     The Rust program removes a kept Beam template without starting Node,
//!     keeps today's words and status for every plain and refused case,
//!     and asks Beam the same questions as today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // beam-remove-template.test.ts: write two identical stand-in worlds, run both programs, compare all results.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in and `/bin/sh` are Unix calls.
#![cfg(unix)]

/// Import the shared helpers of this job.
mod building_a_beam_stand_in_world;
/// Import the shared helpers this file uses.
use building_a_beam_stand_in_world::make_sandbox;
use building_a_beam_stand_in_world::program_command;
use building_a_beam_stand_in_world::world_text;

/// Import the helper that finds Node on this test process's `PATH`.
use monochromatic_empty_home::node_on_path;

/// Import the shared helpers of this job.
mod normalizing_program_output;
/// Import the shared helpers this file uses.
use normalizing_program_output::normalized_info_times;

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the JSON value type that writes the stand-in's world.
use serde_json::Value;
/// Import the filesystem calls that build the sandbox and read its results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import `PermissionsExt` to make the trap `node` script executable.
use std::os::unix::fs::PermissionsExt as _;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts each program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// The built `mvm` binary under test.
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The trap `node` script's exit status,
/// chosen so only the trap can have produced it.
const TRAP_NODE_STATUS: i32 = 23;

/// Longest a Beam template name may have,
/// copied from `BEAM_FULL_NAME_MAX_CHARS` in `package/mvm/cli/src/backend/machine-name-rules.ts:16`.
const BEAM_TEMPLATE_NAME_MAX_CHARS: usize = 24;

/// A long worktree template name cut to fit Beam's template limit,
/// copied from the Beam template column of the worked examples in
/// `package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md:290-309`.
const WORKTREE_TEMPLATE_NAME: &str = "memory-rented-0e03e855";

/// Name of the machine that booted from the template in the plural-user case.
const FIRST_TEMPLATE_USER: &str = "mvm-wt-e1a2b3c4";

/// Name of the second machine that booted from the same template.
const SECOND_TEMPLATE_USER: &str = "mvm-wt-e5f6a7b8";

/// A template name with an underscore,
/// which mvm cannot accept for Beam.
const INVALID_TEMPLATE_NAME: &str = "wt_bad";

/// A dev-tools template name mvm refuses as not a run-commit template.
const DEVTOOLS_TEMPLATE_NAME: &str = "mvm-dt-00000001-01234567";

/// One case's disposable folder and its stand-in state.
struct Sandbox {
    /// The root kept alive while the case runs.
    _root: TempDir,
    /// The home folder both programs read.
    home: PathBuf,
    /// The only folder on the Rust program's `PATH`.
    bin: PathBuf,
    /// The stand-in's state folder holding `world.json` and the call log.
    state: PathBuf,
    /// The file the trap `node` writes when anything starts it.
    node_marker: PathBuf,
    /// The file the trap `node` writes its arguments to.
    node_args: PathBuf,
    /// The provider-record folder both programs read through `MVM_PROVIDER_RECORDS_DIR`.
    records: PathBuf,
}

/// Build one machine record the stand-in's world holds.
/// What:
///     `fn stand_in_machine` builds one object with `name`,
///     `status`,
///     `spec` and the optional template it booted from.
///     Its sibling is the stand-in's typed `StandInMachine` in TypeScript.
/// Why:
///     The stand-in prints these records back as its `vm list` answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInMachine = (name, template) => ({ name, status: 'running', spec: { cpu: 4000, memory: 8192, cpu_tier: 'spot' }, ...(template ? { template } : {}) });
/// ```
fn stand_in_machine(
    name: &str,
    template: Option<&str>,
) -> Value {
    // What: the spec block holding the numbers mvm reads.
    // Why:  the stand-in copies the record unchanged into its JSON list.
    let mut spec = serde_json::Map::new();
    spec.insert("cpu".to_owned(), Value::from(4_000));
    spec.insert("memory".to_owned(), Value::from(8_192));
    spec.insert("cpu_tier".to_owned(), Value::from("spot"));
    // What: the machine record itself.
    // Why:  the stand-in's `vm list` prints every world record in order.
    let mut record = serde_json::Map::new();
    record.insert("name".to_owned(), Value::from(name));
    record.insert("status".to_owned(), Value::from("running"));
    record.insert("spec".to_owned(), Value::Object(spec));
    if let Some(template_name) = template {
        // What: the template the machine booted from.
        // Why:  today's remove-template refuses while a listed machine names the template.
        record.insert("template".to_owned(), Value::from(template_name));
    }
    // What: `Value::Object` wraps the map as one JSON object.
    // Why:  the world stores records as JSON values.
    return Value::Object(record);
}

/// Build one stand-in world from templates and optional scenario fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (templates, scenario) => ({ machines: {}, templates, ...scenario });
/// ```
fn world(
    machine_templates: Vec<(&str, Option<&str>)>,
    templates: Vec<&str>,
    scenario: Vec<(&str, Value)>,
) -> Value {
    // What: the map from full machine name to record.
    // Why:  the stand-in keys its world machines by their names.
    let mut machine_map = serde_json::Map::new();
    for (name, template) in machine_templates {
        machine_map.insert(name.to_owned(), stand_in_machine(name, template));
    }
    // What: the map from template name to its record marker.
    // Why:  a boolean true is the stand-in's planted-template record.
    let mut template_map = serde_json::Map::new();
    for name in templates {
        template_map.insert(name.to_owned(), Value::from(true));
    }
    // What: the world object holding machines and templates.
    // Why:  the stand-in reads both maps from `world.json`.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    root.insert("templates".to_owned(), Value::Object(template_map));
    for (key, value) in scenario {
        // What: each scenario field this case adds.
        // Why:  failure and stuck-removal worlds need one field each.
        root.insert(key.to_owned(), value);
    }
    // What: `Value::Object` wraps the world as one JSON object.
    // Why:  the stand-in's world file is a JSON object.
    return Value::Object(root);
}

/// Read the stand-in's call log as sorted lines.
/// What:
///     `fn sorted_calls` reads `calls.jsonl` and sorts its lines.
///     Its sibling is a whole log string,
/// which two concurrent listing calls can order differently.
/// Why:
///     Today's program starts the template and machine listings together,
/// so only the set of calls is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sortedCalls = (state) => { try { return readFileSync(join(state, 'calls.jsonl'), 'utf8').trim().split('\n').sort().join('\n'); } catch { return ''; } };
/// ```
fn sorted_calls(state: &Path) -> String {
    // What: the call log text, or empty text when the stand-in was never called.
    // Why:  a refusal before any call leaves no log file.
    let text: String = fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
    // What: each finished call line.
    // Why:  sorting makes the two concurrent listing calls comparable.
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines() {
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines.sort();
    return lines.join("\n");
}

/// Run the Rust program and today's program over identical sandboxes and compare every result.
/// What:
///     `fn check_both` prepares two sandboxes from one world,
///     runs the Rust program in one and today's TypeScript program in the other,
///     and requires the same exit status,
///     streams (outside the logged moment),
///     sorted stand-in calls and world left.
///     Its sibling is the hanging case that starts both programs at once.
/// Why:
///     One call removes a template or leaves it,
/// so each program needs its own world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkBoth = (name, args, worldValue) => { ... };
/// ```
fn check_both(
    name: &str,
    args: &[&str],
    world_value: Value,
) -> (Sandbox, Sandbox, Output) {
    // What: locate Node and the checkout's TypeScript program.
    // Why:  the direct run and the stand-in need their absolute paths.
    let node: PathBuf = node_on_path();
    let cli_path: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts"))
            .expect("the checkout's TypeScript program must resolve");
    let cli_text: String = cli_path
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    // What: the two sandboxes, one per program, with the same world.
    // Why:  a removal changes the template list, so neither program may see the other's work.
    let rust_sandbox: Sandbox = make_sandbox("mvm-beam-remove-template-", world_value.clone());
    let mut ts_sandbox: Sandbox = make_sandbox("mvm-beam-remove-template-ts-", world_value);
    // What: the same HOME path for both programs.
    // Why:  a refusal could name a host path, and both answers must hold that same path byte for byte.
    ts_sandbox.home = rust_sandbox.home.clone();
    // What: the Rust program's answer.
    // Why:  it must answer without starting Node.
    let rust_output: Output =
        program_command(Path::new(BIN), &[], args, &rust_sandbox, node.as_path())
            .output()
            .expect("the Rust program must start");
    assert!(
        !rust_sandbox.node_marker.exists(),
        "the Rust program must answer {name} without starting Node; trap args: {}",
        fs::read_to_string(rust_sandbox.node_args.as_path()).unwrap_or_default()
    );
    // What: today's TypeScript program's answer over the same world.
    // Why:  every compared field must match it.
    let ts_output: Output = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        args,
        &ts_sandbox,
        node.as_path(),
    )
    .output()
    .expect("the TypeScript program must start");
    assert_eq!(
        (
            rust_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(rust_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(rust_output.stderr.as_slice()).into_owned()
        ),
        (
            ts_output.status.code(),
            normalized_info_times(String::from_utf8_lossy(ts_output.stdout.as_slice()).as_ref()),
            String::from_utf8_lossy(ts_output.stderr.as_slice()).into_owned()
        ),
        "the two programs must answer {name} alike; rust stdout={:?} stderr={:?} ts stdout={:?} stderr={:?}",
        String::from_utf8_lossy(rust_output.stdout.as_slice()),
        String::from_utf8_lossy(rust_output.stderr.as_slice()),
        String::from_utf8_lossy(ts_output.stdout.as_slice()),
        String::from_utf8_lossy(ts_output.stderr.as_slice()),
    );
    assert_eq!(
        sorted_calls(rust_sandbox.state.as_path()),
        sorted_calls(ts_sandbox.state.as_path()),
        "both programs must ask Beam the same questions for {name}"
    );
    assert_eq!(
        world_text(rust_sandbox.state.as_path()),
        world_text(ts_sandbox.state.as_path()),
        "both programs must leave the same stand-in world for {name}"
    );
    return (rust_sandbox, ts_sandbox, rust_output);
}

/// A kept template is removed and both programs print the same lines.
#[test]
fn removes_a_kept_template() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a template that stands",
        &["remove-template", "wt-keep"],
        world(Vec::new(), vec!["wt-keep"], Vec::new()),
    );
    assert_eq!(output.status.code(), Some(0));
    // What: the world left after the removal.
    // Why:  the template must no longer be listed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert_eq!(
        left.get("templates"),
        Some(&Value::Object(serde_json::Map::new())),
        "the template must be gone from Beam"
    );
}

/// A name that no template carries is refused with today's words and changes nothing.
#[test]
fn refuses_a_name_no_template_carries() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a name no template carries",
        &["remove-template", "wt-missing"],
        world(Vec::new(), Vec::new(), Vec::new()),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("no kept run-commit template named wt-missing")
            && stderr.contains("nothing was removed"),
        "the refusal must say the template does not exist: {stderr:?}"
    );
    // What: the world left after the refusal.
    // Why:  no template may have been added or removed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert_eq!(
        left.get("templates"),
        Some(&Value::Object(serde_json::Map::new())),
        "the world must hold no templates"
    );
}

/// Two machines that booted from one template both stop its removal.
#[test]
fn refuses_while_two_machines_carry_the_template() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "two machines using the template",
        &["remove-template", "wt-busy"],
        world(
            vec![
                (FIRST_TEMPLATE_USER, Some("wt-busy")),
                (SECOND_TEMPLATE_USER, Some("wt-busy")),
            ],
            vec!["wt-busy"],
            Vec::new(),
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("still used by Beam machine(s)")
            && stderr.contains(FIRST_TEMPLATE_USER)
            && stderr.contains(SECOND_TEMPLATE_USER)
            && stderr.contains("those machines")
            && stderr.contains("nothing was removed"),
        "the refusal must name both machines: {stderr:?}"
    );
}

/// A removal Beam refuses keeps the template and prints today's masked words.
#[test]
fn keeps_the_template_when_beam_refuses_the_removal() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a refused removal",
        &["remove-template", "wt-keep"],
        world(
            Vec::new(),
            vec!["wt-keep"],
            vec![(
                "templateRmFails",
                Value::from("permission denied at 203.0.113.7"),
            )],
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("the beam command for removing template wt-keep exited 1")
            && !stderr.contains("203.0.113.7"),
        "the refusal must word Beam's refusal and mask the address: {stderr:?}"
    );
    // What: the world left after the failed removal.
    // Why:  the template must still be listed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let templates = left
        .get("templates")
        .and_then(Value::as_object)
        .expect("the world left must hold a templates object");
    assert!(
        templates.contains_key("wt-keep"),
        "the template must still stand after Beam refused: {templates:?}"
    );
}

/// A removal that leaves the template listed says so and exits nonzero.
#[test]
fn refuses_when_the_template_stays_listed_after_removal() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a removal that leaves the template",
        &["remove-template", "wt-keep"],
        world(
            Vec::new(),
            vec!["wt-keep"],
            vec![("templateRmLeaves", Value::from(true))],
        ),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("removing the Beam run-commit template wt-keep left it listed by Beam"),
        "the refusal must say the template stayed listed: {stderr:?}"
    );
}

/// A name mvm cannot accept is refused before any Beam call.
#[test]
fn refuses_a_name_mvm_cannot_have() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "an invalid template name",
        &["remove-template", INVALID_TEMPLATE_NAME],
        world(Vec::new(), Vec::new(), Vec::new()),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("invalid template name \"wt_bad\"")
            && stderr
                .contains("only letters, digits, and hyphens are allowed for Beam template names"),
        "the refusal must word the invalid name: {stderr:?}"
    );
}

/// A long worktree template name cut to Beam's template limit is removed.
#[test]
fn removes_a_long_worktree_template_name() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a long worktree template name",
        &["remove-template", WORKTREE_TEMPLATE_NAME],
        world(Vec::new(), vec![WORKTREE_TEMPLATE_NAME], Vec::new()),
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(
        WORKTREE_TEMPLATE_NAME.len() > 20
            && WORKTREE_TEMPLATE_NAME.len() <= BEAM_TEMPLATE_NAME_MAX_CHARS,
        "the case must test a worktree template name longer than a machine name"
    );
    // What: the world left after the removal.
    // Why:  a template name longer than the machine limit must still be removed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    assert_eq!(
        left.get("templates"),
        Some(&Value::Object(serde_json::Map::new())),
        "the long template must be gone from Beam"
    );
}

/// A dev-tools template that is not listed is refused with today's remove-image advice.
#[test]
fn refuses_an_unlisted_devtools_template_name() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "an unlisted dev-tools template name",
        &["remove-template", DEVTOOLS_TEMPLATE_NAME],
        world(Vec::new(), Vec::new(), Vec::new()),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("the name is an mvm dev-tools template")
            && stderr.contains("mvm --backend beam remove-image"),
        "the refusal must point at remove-image: {stderr:?}"
    );
}

/// A listed dev-tools template is refused as not a run-commit template and left.
#[test]
fn refuses_a_listed_devtools_template() {
    let (rust_sandbox, _ts_sandbox, output) = check_both(
        "a listed dev-tools template",
        &["remove-template", DEVTOOLS_TEMPLATE_NAME],
        world(Vec::new(), vec![DEVTOOLS_TEMPLATE_NAME], Vec::new()),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("is an mvm dev-tools template, not a run-commit template")
            && stderr.contains("mvm --backend beam remove-image"),
        "the refusal must point at remove-image: {stderr:?}"
    );
    // What: the world left after the refusal.
    // Why:  the dev-tools template must not be removed.
    let left: Value = serde_json::from_str(world_text(rust_sandbox.state.as_path()).as_str())
        .expect("the world left must be JSON");
    let templates = left
        .get("templates")
        .and_then(Value::as_object)
        .expect("the world left must hold a templates object");
    assert!(
        templates.contains_key(DEVTOOLS_TEMPLATE_NAME),
        "the dev-tools template must still stand: {templates:?}"
    );
}

/// A machine standing under the typed name is refused and named with destroy.
#[test]
fn refuses_a_machine_name_and_names_destroy() {
    let (_rust_sandbox, _ts_sandbox, output) = check_both(
        "a machine name instead of a template",
        &["remove-template", "dev"],
        world(vec![("mvm-dev", None)], Vec::new(), Vec::new()),
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains("machine named mvm-dev stands instead")
            && stderr.contains("mvm --backend beam destroy dev"),
        "the refusal must name the standing machine and destroy: {stderr:?}"
    );
}
