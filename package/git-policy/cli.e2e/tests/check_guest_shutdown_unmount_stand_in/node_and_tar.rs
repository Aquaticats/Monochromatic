//! What:
//!  The inert recipe-child `node` and host `tar` stand-ins for the
//!  shutdown-unmount driver controls.
//! Why:
//!  The driver starts recipe steps through `node` and creates its snapshot
//!  archive through `tar`,
//!  and these stand-ins answer from each case's answer file without running
//!  Node,
//!  a shell or a real archive tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (program === 'node') ... else if (program === 'tar') ...
//! ```

/// Import the shared answer readers and call recorder.
/// What:
///     The record helpers read answers and record each invocation.
/// Why:
///     The node and tar stand-ins use the same answer and recording rules as
///     the mvm stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAnswers, recordCall } from './records.ts';
/// ```
use crate::records::{
    RecordedCall,
    integer_answer,
    read_answers,
    record_call,
};

/// Import the sorted map for the recorded node environment.
/// What:
///     `BTreeMap` keys named variables deterministically with an optional
///     value for JSON null.
/// Why:
///     The captured recipe call records the selected home and XDG variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env: Record<string, string | null> = {};
/// ```
use std::collections::BTreeMap;

/// Import filesystem and explicit-mode operations.
/// What:
///     `create_dir_all` makes the stand-in machine store,
///     and `OpenOptions` with `OpenOptionsExt::mode` writes the empty archive
///     with its captured mode.
/// Why:
///     The captured fixture records the archive file mode as `644`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(store, { recursive: true });
/// writeFileSync(archive, '', { mode: 0o644 });
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
};
use std::os::unix::fs::OpenOptionsExt;

/// Import the shared POSIX join helper.
/// What:
///     `join_posix` builds the stand-in machine store path the way Node's
///     `path.join` does.
/// Why:
///     The TypeScript stand-in joined the home path with its fixed parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import the JSON value type.
/// What:
///     `Value` holds the case's answers object.
/// Why:
///     The recipe failures and create-store switch come from that document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde_json::Value;

/// What:
///  Answer one recipe-child `node` invocation and record its selected environment.
/// Why:
///  The create,
///  prepare and destroy steps run the recipe through `node`,
///  and the environment records pin the check-home rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, JSON.stringify({ program: 'node', args, env }) + '\n');
/// if (createStore && step === 'create' && name !== '') mkdirSync(..., { recursive: true });
/// process.exitCode = failures[step + ' ' + name] ?? 0;
/// ```
pub(crate) fn answer_node(args: &[String]) -> Result<i32, String> {
    let names: [&str; 9] = [
        "HOME",
        "TMPDIR",
        "TMP",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_RUNTIME_DIR",
        "XDG_STATE_HOME",
        "CHECK_HOME",
    ];
    let mut environment: BTreeMap<String, Option<String>> = BTreeMap::new();
    for name in names {
        if let Ok(value) = std::env::var(name) {
            environment.insert(name.to_owned(), Some(value));
        }
    }
    let session_bus: Option<String> = match std::env::var("DBUS_SESSION_BUS_ADDRESS") {
        Ok(value) => Some(value),
        Err(_absent) => None,
    };
    environment.insert(String::from("DBUS_SESSION_BUS_ADDRESS"), session_bus);
    let answers: Value = read_answers()?;
    record_call(&RecordedCall {
        program: "node",
        args: args.to_vec(),
        env: Some(environment),
    })?;
    let step: &str = args.get(1).map(String::as_str).unwrap_or("");
    let name_index: Option<usize> = args.iter().position(|word| return word == "--name");
    let name: String = match name_index {
        Some(at) => args.get(at + 1).cloned().unwrap_or_default(),
        None => String::new(),
    };
    let create_store: bool = answers
        .get("createStore")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if create_store && step == "create" && !name.is_empty() {
        let home: String = std::env::var("HOME").unwrap_or_default();
        let folder_parts: Vec<String> = vec![
            home,
            String::from(".local"),
            String::from("share"),
            String::from("mvm"),
            String::from("vms"),
            name.clone(),
            String::from("shared"),
        ];
        let store: String = join_posix(folder_parts.as_slice());
        if let Err(error) = create_dir_all(store.as_str()) {
            return Err(format!(
                "the stand-in machine store could not be made: {error}"
            ));
        }
    }
    let failure_key: String = format!("{step} {name}");
    let configured: Option<i32> = answers
        .get("recipeFailures")
        .and_then(|failures| return failures.get(failure_key.as_str()))
        .and_then(Value::as_i64)
        .and_then(|number| return i32::try_from(number).ok());
    return Ok(configured.unwrap_or(0));
}

/// What:
///  Answer one host `tar` invocation and write an empty archive file.
/// Why:
///  The snapshot push asks `tar` to create the archive the guest build would
///  unpack,
///  and the captured fixture records its argument words and file mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, JSON.stringify({ program: 'tar', args }) + '\n');
/// if (status === 0) writeFileSync(args[args.indexOf('--file') + 1], '');
/// ```
pub(crate) fn answer_tar(args: &[String]) -> Result<i32, String> {
    let answers: Value = read_answers()?;
    record_call(&RecordedCall {
        program: "tar",
        args: args.to_vec(),
        env: None,
    })?;
    let status: i32 = integer_answer(&answers, "tarStatus").unwrap_or(0);
    if status != 0 {
        return Ok(status);
    }
    let file_index: Option<usize> = args.iter().position(|word| return word == "--file");
    if let Some(at) = file_index
        && let Some(file_word) = args.get(at + 1)
        && let Err(error) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o644)
            .open(file_word.as_str())
    {
        return Err(format!("the tar archive could not be written: {error}"));
    }
    return Ok(0);
}
