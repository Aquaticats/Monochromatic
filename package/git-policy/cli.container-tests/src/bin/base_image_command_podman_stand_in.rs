//! What:
//!  An inert Podman stand-in for the base image command controls.
//! Why:
//!  The controls exercise image lookups,
//!  pulls,
//!  builds and container queries without a real engine or network;
//!  this program records each argument array and answers from a fixture configuration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const args = process.argv.slice(2); appendFileSync(log, JSON.stringify(args) + '\n'); process.exit(answer.status);
//! ```

/// Import JSON values for reading the answer configuration.
///
/// What:
///     `serde_json::Value` reads the arbitrary answer object;
///     its sibling typed structs would need one layout per verb.
/// Why:
///     one configuration file supplies pull,
///     inspect,
///     build and run answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(configPath, 'utf8'));
/// ```
use serde_json::Value;
/// Import filesystem appends and reads for the call log and sequence state.
///
/// What:
///     `std::fs` opens the log,
///     reads the state file and writes updated sequence indexes;
///     its sibling `tokio::fs` needs an async runtime in a stand-in that exits immediately.
/// Why:
///     the stand-in must run synchronously and leave its call log before exiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    write,
};
/// Import `Write` for the log and captured answer streams.
///
/// What:
///     `Write` writes whole byte strings to a file or standard stream;
///     its sibling `println!` cannot write to the log file.
/// Why:
///     each answer is written exactly with the newline the TypeScript stand-in adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(answer.stdout + '\n');
/// ```
use std::io::Write;
/// Import `Duration` and `thread` for a held answer.
///
/// What:
///     `thread::sleep` holds a call until the deadline stops this process;
///     its sibling returning at once would not exercise the deadline branch.
/// Why:
///     the fuzz deadline controls configure a held verb.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => {}, 600000);
/// ```
use std::thread;
/// Import the duration type of a held answer.
///
/// What:
///     `Duration` is a length of time as whole seconds and nanoseconds,
///     not a timestamp;
///     its sibling `Instant` marks a moment.
/// Why:
///     both held answers sleep for `Duration::from_secs(600)` until the test's deadline stops the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => {}, 600_000);
/// ```
use std::time::Duration;

/// What:
///  The CachyOS latest references the wildcard inspect key matches.
/// Why:
///  fixture inputs use `<cachyos-image>` for the host-resolved reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowed = ['docker.io/cachyos/cachyos-v4:latest', 'docker.io/cachyos/cachyos-v3:latest', 'docker.io/cachyos/cachyos:latest'];
/// ```
const CACHYOS_IMAGES: [&str; 3] = [
    "docker.io/cachyos/cachyos-v4:latest",
    "docker.io/cachyos/cachyos-v3:latest",
    "docker.io/cachyos/cachyos:latest",
];

/// What:
///  `Answer` is one configured stdout,
///  stderr,
///  status and hold flag.
///  Its siblings `serde_json::Value` would require field parsing at each use.
/// Why:
///  the stand-in reads one answer per verb and prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInAnswer = { stdout: string; stderr: string; status: number; holds: boolean; child?: boolean };
/// ```
struct Answer {
    /// Text to write to standard output,
    /// or empty for nothing.
    stdout: String,
    /// Text to write to standard error,
    /// or empty for nothing.
    stderr: String,
    /// Process status to exit with.
    status: i32,
    /// Whether the program holds its call until stopped by a deadline.
    holds: bool,
    /// Whether a held call also starts a child that holds the call.
    spawn_child: bool,
}

/// What:
///  Parses one answer object from the fixture configuration.
/// Why:
///  every configured verb has the same answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(value): StandInAnswer
/// ```
fn answer_of(value: &Value) -> Answer {
    // What: `stdout` borrows the configured text or an empty literal.
    // Why:  A missing output field writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = value.stdout ?? '';
    // ```
    let stdout: &str = value
        .get("stdout")
        .and_then(Value::as_str)
        .unwrap_or_default();
    // What: `stderr` borrows the configured error text or an empty literal.
    // Why:  A missing error field writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = value.stderr ?? '';
    // ```
    let stderr: &str = value
        .get("stderr")
        .and_then(Value::as_str)
        .unwrap_or_default();
    // What: `status` is the configured status or zero.
    // Why:  Missing status means a successful answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = value.status ?? 0;
    // ```
    let status: i32 = match value.get("status").and_then(Value::as_i64) {
        Some(code) => i32::try_from(code).unwrap_or(0),
        None => 0,
    };
    // What: `holds` reports whether this answer sleeps without answering.
    // Why:  The deadline controls configure a held verb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = value.holds === true;
    // ```
    let holds: bool = value.get("holds").and_then(Value::as_bool).unwrap_or(false);
    // What: `spawn_child` reports whether a held answer starts a child too.
    // Why:  A whole-tree stop control checks that the descendant also ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = value.child === true;
    // ```
    let spawn_child: bool = value.get("child").and_then(Value::as_bool).unwrap_or(false);
    // What: returns the parsed answer record.
    // Why:  The runner prints and exits from these fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { stdout: String(stdout), stderr: String(stderr), status, holds, spawn_child };
    // ```
    return Answer {
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        status,
        holds,
        spawn_child,
    };
}

/// What:
///  Reads the sequence index for one stand-in key and advances it.
/// Why:
///  a case can answer an inspect target with one list of answers,
///  such as missing before a build and present after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = existsSync(statePath) ? JSON.parse(readFileSync(statePath, 'utf8')) : {};
/// const index = state[key] ?? 0; state[key] = index + 1; writeFileSync(statePath, JSON.stringify(state));
/// ```
fn next_sequence_index(
    state_path: &str,
    key: &str,
) -> u64 {
    // What: `text` is the saved state file or empty text when none exists.
    // Why:  The first call starts every sequence at zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = existsSync(statePath) ? readFileSync(statePath, 'utf8') : '';
    // ```
    let text: String = read_to_string(state_path).unwrap_or_default();
    // What: `state` is the parsed JSON object or an empty object.
    // Why:  A malformed or missing state starts fresh.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = text === '' ? {} : JSON.parse(text);
    // ```
    let mut state: Value = match serde_json::from_str(text.as_str()) {
        Ok(parsed) => parsed,
        Err(_error) => Value::Object(serde_json::Map::new()),
    };
    // What: `object` is the mutable state map.
    // Why:  The key's next index is read and updated there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!state[key]) state[key] = 0;
    // ```
    let object = match state.as_object_mut() {
        Some(map) => map,
        None => {
            // What: `map` creates a new state object when the parsed value was not one.
            // Why:  The index must still be recorded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state = {};
            // ```
            state = Value::Object(serde_json::Map::new());
            match state.as_object_mut() {
                Some(created) => created,
                None => return 0,
            }
        }
    };
    // What: `index` is the current sequence position or zero.
    // Why:  Each call advances by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = state[key] ?? 0;
    // ```
    let index: u64 = object.get(key).and_then(Value::as_u64).unwrap_or_default();
    // What: `.insert` records the next sequence position.
    // Why:  The following call reads the advanced value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state[key] = index + 1;
    // ```
    object.insert(key.to_owned(), Value::from(index + 1));
    // What: `serialized` is the state text to save.
    // Why:  The next process invocation reads the saved state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const serialized = JSON.stringify(state);
    // ```
    let serialized: String = match serde_json::to_string(&state) {
        Ok(text_value) => text_value,
        Err(_error) => String::from("{}"),
    };
    // What: `write` saves the state file.
    // Why:  The sequence survives between stand-in processes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(statePath, serialized);
    // ```
    let _written: Result<(), std::io::Error> = write(state_path, serialized.as_bytes());
    // What: returns the index this call used.
    // Why:  The caller picks that element from the sequence array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return index;
    // ```
    return index;
}

/// What:
///  Chooses the configured answer for one Podman argument array.
/// Why:
///  the fixture configuration keys each verb and run command by what the caller asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (args[0] === 'pull') answer = config.pull; else if (args[0] === 'image' && args[1] === 'inspect') ...
/// ```
fn answer_for(
    config: &Value,
    arguments: &[String],
) -> Value {
    // What: `first` borrows the verb word or an empty literal.
    // Why:  The configuration branches on the first argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = args[0] ?? '';
    // ```
    let first: &str = match arguments.first() {
        Some(word) => word.as_str(),
        None => "",
    };
    // What: `second` borrows the second word or an empty literal.
    // Why:  `image inspect` is recognized by the first two words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = args[1] ?? '';
    // ```
    let second: &str = match arguments.get(1) {
        Some(word) => word.as_str(),
        None => "",
    };
    // What: `chosen` is the raw configured answer or nothing.
    // Why:  A missing verb uses the empty answer below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answer;
    // ```
    let mut chosen: Option<Value> = None;
    // What: `if first == "pull"` reads the pull answer.
    // Why:  Pull is keyed by its verb alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first === 'pull') answer = config.pull;
    // ```
    if first == "pull" {
        // What: copies the configured pull answer when present.
        // Why:  The answer is owned before sequence indexing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer = config.pull;
        // ```
        chosen = config.get("pull").cloned();
    } else if first == "image" && second == "inspect" {
        // What: `target` is the inspected reference or empty text.
        // Why:  The inspect answer is keyed by that reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = args[2] ?? '';
        // ```
        let target: &str = match arguments.get(2) {
            Some(word) => word.as_str(),
            None => "",
        };
        // What: `inspect` borrows the configured inspect table.
        // Why:  The target key or wildcard chooses the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inspect = config.inspect ?? {};
        // ```
        let inspect: Option<&serde_json::Map<String, Value>> =
            config.get("inspect").and_then(Value::as_object);
        // What: `if let Some` looks up the target key first.
        // Why:  A specific reference wins over the wildcard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer = inspect[target];
        // ```
        if let Some(table) = inspect {
            // What: copies a target-specific answer when present.
            // Why:  Some cases answer two references differently.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answer = table[target];
            // ```
            chosen = table.get(target).cloned();
            // What: `wildcard` borrows the `<cachyos-image>` placeholder answer.
            // Why:  The fixture normalizes the host-resolved CachyOS reference.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wildcard = inspect['<cachyos-image>'];
            // ```
            let wildcard: Option<&Value> = table.get("<cachyos-image>");
            // What: `if` uses the wildcard answer for any allowed CachyOS image.
            // Why:  The host CPU level may differ between runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === undefined && wildcard !== undefined && allowed.includes(target)) answer = wildcard;
            // ```
            if chosen.is_none() && wildcard.is_some() && CACHYOS_IMAGES.contains(&target) {
                // What: copies the wildcard answer into the chosen slot.
                // Why:  The later null check sees a configured answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // answer = wildcard;
                // ```
                chosen = wildcard.cloned();
            }
            // What: `if chosen.is_none()` uses an answer recorded under another allowed CachyOS reference.
            // Why:  fixtures recorded the host-resolved reference one CPU level produced, and another level must still consume that recording.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === undefined && allowed.includes(target)) answer = allowed.map(key => inspect[key]).find(value => value !== undefined);
            // ```
            if chosen.is_none() && CACHYOS_IMAGES.contains(&target) {
                for image in CACHYOS_IMAGES {
                    if let Some(answer) = table.get(image) {
                        chosen = Some(answer.clone());
                        break;
                    }
                }
            }
            // What: `if chosen.is_none()` falls back to the default inspect answer.
            // Why:  Missing tagged images use the default.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === undefined) answer = inspect.default;
            // ```
            if chosen.is_none() {
                // What: copies the default inspect answer when present.
                // Why:  The fixture config names one default for absent images.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // answer = table['default'];
                // ```
                chosen = table.get("default").cloned();
            }
        }
    } else if first == "build" {
        // What: copies the configured build answer.
        // Why:  Build is keyed by its verb alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer = config.build;
        // ```
        chosen = config.get("build").cloned();
    } else if first == "run" {
        // What: `run_table` borrows the configured run answers.
        // Why:  A command word inside the arguments chooses the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const run = config.run ?? {};
        // ```
        let run_table: Option<&serde_json::Map<String, Value>> =
            config.get("run").and_then(Value::as_object);
        // What: `if let Some` scans each non-default key.
        // Why:  The pacman,
        //  Git,
        //  rustc and control queries have distinct words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [key, value] of Object.entries(run)) if (key !== 'default' && args.includes(key)) { answer = value; break; }
        // ```
        if let Some(table) = run_table {
            // What: `for` visits each run answer key.
            // Why:  One key's word occurs in the argument array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [key, value] of Object.entries(table)) { ... }
            // ```
            for (key, value) in table {
                // What: `if key != "default"` skips the fallback key.
                // Why:  The fallback is checked after the specific words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (key === 'default') continue;
                // ```
                if key == "default" {
                    // What: continues to the next key.
                    // Why:  `default` is not a command word in the arguments.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // continue;
                    // ```
                    continue;
                }
                // What: `if arguments.iter().any` checks whether any word equals the key.
                // Why:  The answer matches a command word the query contains.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (args.includes(key)) { answer = value; break; }
                // ```
                if arguments.iter().any(|word| return word == key) {
                    // What: copies the matching answer.
                    // Why:  The first matching command word supplies it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // answer = value; break;
                    // ```
                    chosen = Some(value.clone());
                    // What: stops scanning after the first match.
                    // Why:  Only one command word describes the query.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // break;
                    // ```
                    break;
                }
            }
            // What: `if chosen.is_none()` reads the default run answer.
            // Why:  Control container runs have no command word to key on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === undefined) answer = run.default;
            // ```
            if chosen.is_none() {
                // What: copies the configured default run answer.
                // Why:  The download control run has no inner command words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // answer = table.default;
                // ```
                chosen = run_table
                    .and_then(|answers| return answers.get("default"))
                    .cloned();
            }
        }
    } else {
        // What: copies the configured top-level default answer.
        // Why:  An unknown verb uses the same default field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer = config.default;
        // ```
        chosen = config.get("default").cloned();
    }
    // What: returns the chosen answer or null.
    // Why:  The caller supplies the empty default when nothing was configured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer;
    // ```
    return chosen.unwrap_or(Value::Null);
}

/// What:
///  Writes one configured stream when its text is non-empty and flushes it.
/// Why:
///  the stand-in adds one newline after non-empty text exactly as the TypeScript stand-in does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text !== '') stream.write(text + '\n');
/// ```
fn write_stream(
    mut stream: impl Write,
    text: &str,
) {
    // What: `if !text.is_empty()` avoids writing a lone newline for an empty answer.
    // Why:  A missing output field writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text !== '') stream.write(text + '\n');
    // ```
    if !text.is_empty() {
        // What: writes the text and the trailing newline.
        // Why:  The captured answers do not include the final line break.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stream.write(text + '\n');
        // ```
        let _written: Result<(), std::io::Error> = stream.write_all(text.as_bytes());
        let _newline: Result<(), std::io::Error> = stream.write_all(b"\n");
        let _flushed: Result<(), std::io::Error> = stream.flush();
    }
}

/// What:
///  Runs the inert Podman stand-in for one invocation.
/// Why:
///  the controls start it by its `podman` name on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level stand-in script body
/// ```
fn main() {
    // What: `called_as` is the program word this executable was linked as.
    // Why:  the node link stands in for the owner's wrapper writer and answers its two name lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calledAs = process.argv[1];
    // ```
    let called_as: String = std::env::args().next().unwrap_or_default();
    // What: `invoked_as_node` reports whether this link is the node stand-in.
    // Why:  podman calls answer from the fixture configuration while node calls answer the shared wrapper writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invokedAsNode = calledAs.endsWith('/node');
    // ```
    let invoked_as_node: bool = called_as.rsplit('/').next() == Some("node");
    // What: `arguments` owns every word after the program name.
    // Why:  The fixture configuration matches on these words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // What: `if arguments.first() == "--hold-child"` runs the held child mode.
    // Why:  A whole-tree stop control starts this child from a held answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (args[0] === '--hold-child') { setTimeout(() => {}, 600000); }
    // ```
    if arguments.first().map(String::as_str) == Some("--hold-child") {
        // What: holds this child until its parent's stop reaches it.
        // Why:  The control looks for no process naming the fixture directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setTimeout(() => {}, 600000);
        // ```
        thread::sleep(Duration::from_secs(600));
        // What: returns after an impossible hold.
        // Why:  The process normally ends by a deadline stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: `config_path` is the fixture configuration file path.
    // Why:  Each case writes its own answer table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configPath = process.env.BASE_IMAGE_STANDIN_CONFIG;
    // ```
    let config_path: String = match std::env::var("BASE_IMAGE_STANDIN_CONFIG") {
        Ok(value) => value,
        Err(_error) => {
            // What: exits one when the configuration path is absent.
            // Why:  No answer can be chosen without the fixture file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(1);
            // ```
            std::process::exit(1);
        }
    };
    // What: `log_path` is the fixture call log path.
    // Why:  Every invocation appends its argument array there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logPath = process.env.BASE_IMAGE_STANDIN_LOG;
    // ```
    let log_path: String = match std::env::var("BASE_IMAGE_STANDIN_LOG") {
        Ok(value) => value,
        Err(_error) => {
            // What: exits one when the call log path is absent.
            // Why:  The control cannot inspect calls without the log.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(1);
            // ```
            std::process::exit(1);
        }
    };
    // What: `log_text` is the argument array rendered as one JSON line.
    // Why:  The controls compare the recorded calls with the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logText = JSON.stringify(args) + '\n';
    // ```
    let log_text: String = match serde_json::to_string(&arguments) {
        Ok(text) => format!("{text}\n"),
        Err(_error) => String::from("[]\n"),
    };
    // What: `opened` opens the log file for appending.
    // Why:  More than one call appends to the same log in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(logPath, logText);
    // ```
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path.as_str())
    {
        let _written: Result<(), std::io::Error> = file.write_all(log_text.as_bytes());
    }
    // What: `if invoked_as_node` answers the owner's wrapper writer program with its two static name lines.
    // Why:  The writer prints its file name and mount destination from
    //  `package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts`,
    //  whose values are `PACMAN_MIRROR_RETRY_WRAPPER_FILE_NAME` and
    //  `PACMAN_MIRROR_RETRY_MOUNT_DESTINATION` in `package/test-harness/core-matrix/src/pacman-mirror-retry.ts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (invokedAsNode) { process.stdout.write('pacman\n/usr/local/bin/pacman\n'); return 0; }
    // ```
    if invoked_as_node {
        // What: writes the wrapper file name line and the mount destination line.
        // Why:  the build mount helper reads exactly these two owner lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write('pacman\n/usr/local/bin/pacman\n');
        // ```
        write_stream(std::io::stdout(), "pacman\n/usr/local/bin/pacman");
        // What: returns after answering the writer call.
        // Why:  no fixture configuration applies to the node role.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: `config_text` is the configuration file's text.
    // Why:  The answer table is parsed from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = JSON.parse(readFileSync(configPath, 'utf8'));
    // ```
    let config_text: String = match read_to_string(config_path.as_str()) {
        Ok(text) => text,
        Err(_error) => {
            // What: exits one when the configuration cannot be read.
            // Why:  The stand-in has no answer to give.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(1);
            // ```
            std::process::exit(1);
        }
    };
    // What: `config` is the parsed answer table or null.
    // Why:  `answer_for` reads its verb fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = JSON.parse(configText);
    // ```
    let config: Value = match serde_json::from_str(config_text.as_str()) {
        Ok(parsed) => parsed,
        Err(_error) => Value::Null,
    };
    // What: `chosen` is the verb's configured answer or null.
    // Why:  An array is indexed by sequence state below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let chosen = answerFor(config, args);
    // ```
    let mut chosen: Value = answer_for(&config, arguments.as_slice());
    // What: `if chosen.is_array()` chooses one answer from the list.
    // Why:  Sequence answers model a missing image before a build and present after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Array.isArray(answer)) { const index = state[stateKey] ?? 0; answer = answer[Math.min(index, answer.length - 1)]; state[stateKey] = index + 1; }
    // ```
    if chosen.is_array() {
        // What: `first` is the verb word or empty text.
        // Why:  The sequence key starts with the verb.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const verb = args[0] ?? '';
        // ```
        let first: &str = match arguments.first() {
            Some(word) => word.as_str(),
            None => "",
        };
        // What: `state_key` names the sequence: inspect target or verb.
        // Why:  Different inspect targets advance independently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stateKey = args[0] === 'image' && args[1] === 'inspect' ? `inspect:${args[2]}` : args[0];
        // ```
        let state_key: String =
            if first == "image" && arguments.get(1).map(String::as_str) == Some("inspect") {
                // What: builds the inspect sequence key from its target.
                // Why:  The derived image and CachyOS image sequences are separate.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // `inspect:${args[2]}`
                // ```
                format!(
                    "inspect:{}",
                    arguments.get(2).map(String::as_str).unwrap_or("")
                )
            } else {
                // What: uses the verb word as the sequence key.
                // Why:  Pull and build sequences are keyed by their verb.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // args[0]
                // ```
                first.to_owned()
            };
        // What: `state_path` is the sequence state file beside the log.
        // Why:  Each call reads and updates the saved index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const statePath = logPath + '.state.json';
        // ```
        let state_path: String = format!("{log_path}.state.json");
        // What: `index` is the next sequence position.
        // Why:  The selected element advances on every call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = nextSequenceIndex(statePath, stateKey);
        // ```
        let index: u64 = next_sequence_index(state_path.as_str(), state_key.as_str());
        // What: `items` borrows the configured sequence list.
        // Why:  The index picks one element.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const items = answer;
        // ```
        if let Some(items) = chosen.as_array() {
            // What: `position` clamps the index to the last element.
            // Why:  The TypeScript repeats the last answer after the list ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const position = Math.min(index, items.length - 1);
            // ```
            let position: usize = match usize::try_from(index) {
                Ok(value) => value.min(items.len().saturating_sub(1)),
                Err(_error) => items.len().saturating_sub(1),
            };
            // What: `selected` is the chosen answer value or null.
            // Why:  The fields are parsed from it below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answer = items[position];
            // ```
            chosen = match items.get(position) {
                Some(value) => value.clone(),
                None => Value::Null,
            };
        }
    }
    // What: `answer` is the parsed fields of the chosen answer.
    // Why:  The stand-in prints its text and exits with its status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = answerOf(chosen ?? {});
    // ```
    let answer: Answer = answer_of(&chosen);
    // What: `if answer.holds` holds the call instead of answering.
    // Why:  A held verb lets the caller's deadline stop the whole process tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.holds) { setTimeout(() => {}, 600000); }
    // ```
    if answer.holds {
        // What: `if answer.spawn_child` starts a same-named child holding too.
        // Why:  A stop that kills only the leader leaves this child running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (answer.child) spawn(child, ['--hold-child']);
        // ```
        if answer.spawn_child
            && let Ok(program) = std::env::current_exe()
        {
            // What: `spawned` starts the child that holds the call.
            // Why:  The control checks that no process naming the fixture remains.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawn(process.execPath, ['--eval', 'setTimeout(() => {}, 600000)', directory], { stdio: 'ignore' });
            // ```
            let _spawned = std::process::Command::new(program)
                .arg("--hold-child")
                .arg(log_path.as_str())
                .spawn();
        }
        // What: holds this process until the deadline stops it.
        // Why:  The caller's deadline must end the command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setTimeout(() => {}, 600000);
        // ```
        thread::sleep(Duration::from_secs(600));
        // What: returns after an impossible hold.
        // Why:  The process normally ends by the caller's stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What: writes the configured stdout text with its newline.
    // Why:  The captured answer's stdout reaches the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.stdout !== '') process.stdout.write(answer.stdout + '\n');
    // ```
    let standard_output = std::io::stdout();
    write_stream(standard_output, answer.stdout.as_str());
    // What: writes the configured stderr text with its newline.
    // Why:  The captured answer's stderr reaches the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.stderr !== '') process.stderr.write(answer.stderr + '\n');
    // ```
    let standard_error = std::io::stderr();
    write_stream(standard_error, answer.stderr.as_str());
    // What: exits with the configured status.
    // Why:  The caller judges zero and nonzero statuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(answer.status);
    // ```
    std::process::exit(answer.status);
}
