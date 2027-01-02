#![allow(dead_code)]
//! What:
//!     Builds the Beam stand-in sandbox,
//!     its world value and the command both programs start.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::file_sink_off;
/// Import a type the helpers in this module use.
use crate::{
    Sandbox,
    TRAP_NODE_STATUS,
};
/// Import a type the helpers in this module use.
use serde_json::Value;
/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::os::unix::fs::PermissionsExt as _;
/// Import a type the helpers in this module use.
use std::path::{
    Path,
    PathBuf,
};
/// Import a type the helpers in this module use.
use std::process::Command;
/// Import a type the helpers in this module use.
use tempfile::{
    Builder,
    TempDir,
};

/// Build a sandbox with a trap `node` and the chosen world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeSandbox = (prefix, worldValue) => ({ root, home, bin, state });
/// ```
pub(crate) fn make_sandbox(
    prefix: &str,
    world_value: Value,
) -> Sandbox {
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the sandbox must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    let state: PathBuf = root.path().join("beam-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    fs::write(state.join("world.json").as_path(), world_value.to_string())
        .expect("the world file must be writable");
    let node_marker: PathBuf = root.path().join("node-started");
    let node_args: PathBuf = root.path().join("node-args");
    let records: PathBuf = root.path().join("provider-records");
    let node_script: PathBuf = bin.join("node");
    fs::write(
        node_script.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> \"{}\"\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'node-started\\n'\nexit {TRAP_NODE_STATUS}\n",
            node_marker.display(),
            node_args.display()
        ),
    )
    .expect("the trap node must be writable");
    fs::set_permissions(node_script.as_path(), fs::Permissions::from_mode(0o700))
        .expect("the trap node must be executable");
    return Sandbox {
        _root: root,
        home,
        bin,
        state,
        node_marker,
        node_args,
        records,
    };
}

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, node) => spawn(program, [...words, '--backend', 'beam', ...args], { env });
/// ```
pub(crate) fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    node: &Path,
) -> Command {
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    let encoded: String = serde_json::to_string(&[
        node.to_str().expect("the Node path must be UTF-8"),
        stand_in.to_str().expect("the stand-in path must be UTF-8"),
    ])
    .expect("the stand-in command must encode as JSON");
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "beam"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_BEAM_COMMAND", encoded);
    command.env("MVM_FAKE_BEAM_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    return file_sink_off::with_file_sink_off(command);
}

/// Add one field to a built world object.
/// What:
///     `fn with_field` puts a named JSON value beside `machines`.
///     Its sibling is building every possible field in `world` itself.
/// Why:
///     Each failure scenario adds only the one scenario field it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withField = (value, key, field) => ({ ...value, [key]: field });
/// ```
pub(crate) fn with_field(
    mut value: Value,
    key: &str,
    field: Value,
) -> Value {
    // What: the world's top-level object, borrowed mutably to add one field.
    // Why:  a built world always has a top-level object.
    let object = value
        .as_object_mut()
        .expect("a built world is always an object");
    object.insert(key.to_owned(), field);
    return value;
}

/// Build one stand-in world from machine records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = (machines) => ({ machines });
/// ```
pub(crate) fn world(machines: Vec<(&str, Value)>) -> Value {
    // What: the map from full machine name to record.
    // Why:  the stand-in keys its world machines by their names.
    let mut machine_map = serde_json::Map::new();
    for (name, machine) in machines {
        machine_map.insert(name.to_owned(), machine);
    }
    // What: the world object holding the machines map.
    // Why:  the stand-in reads `world.json` with a top-level `machines` field.
    let mut root = serde_json::Map::new();
    root.insert("machines".to_owned(), Value::Object(machine_map));
    return Value::Object(root);
}

/// Read the stand-in's world file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worldText = (state) => readFileSync(join(state, 'world.json'), 'utf8');
/// ```
pub(crate) fn world_text(state: &Path) -> String {
    return fs::read_to_string(state.join("world.json"))
        .expect("the stand-in world must stay readable");
}
