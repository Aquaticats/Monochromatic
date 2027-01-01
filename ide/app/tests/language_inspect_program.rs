//! What:
//!     Starts the built `ide-language-inspect` program with a plan file,
//!     as the inspect tasks do,
//!     and reads its exit status and what it printed.
//! Why:
//!     The other language tests drive the worker inside their own process.
//!     Only a started program shows the lines a person reads from an inspection.
//!
//!     The plan run here asks for the unconfined setup, as the language tests do:
//!     the confined one needs `bwrap`, which the test container does not hold.
//!     What confinement does is measured by the manual `inspect:language-confinement` task.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('ide-language-inspect', () => { /* spawnSync(program, [planPath]); read the JSON lines */ });
//! ```

use monochromatic_empty_home as _;

/// Import the macro that builds a JSON value from JSON-looking source.
/// What:
///     `ide_app` is this crate's own library,
///     and `json_value!` is its wrapper of the `json!` macro of `serde_json`
///     (a macro,
///     marked by `!`,
///     writes code while the program is built).
/// Why:
///     The plan and the expected records are written as JSON,
///     and the plain `json!` is refused by this repository's lint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object literal.
/// ```
use ide_app::json_value;

/// Import the type of any JSON value.
/// What:
///     `serde_json` is the widely used JSON library of Rust,
///     and `Value` is one parsed value of any shape:
///     object,
///     array,
///     text,
///     number,
///     truth value or null.
/// Why:
///     The program prints one JSON object per line,
///     and the test reads members of each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;

/// Import the file system calls.
/// What:
///     `std` is the library that ships with Rust,
///     and `fs` is its module of file system calls
///     (a module is a named group of items).
/// Why:
///     The plan file and the sample project have to be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the type of a borrowed file system path.
/// What:
///     `Path` is a view of a path that someone else owns.
///     Its sibling `PathBuf` owns its text and can grow.
/// Why:
///     The disposable folder is only lent to the function that starts the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its arguments and its variables,
///     and then starts it.
///     Its sibling `Child` is a program that already runs.
/// Why:
///     The tests start the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the record of a finished program.
/// What:
///     `Output` holds the exit status and the bytes of both output streams.
///     Its sibling `ExitStatus` holds the status alone.
/// Why:
///     Every test reads all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the maker of a folder that is removed when it is no longer held.
/// What:
///     `tempfile` is the common Rust library for scratch files,
///     and `TempDir` is a folder of its own that is deleted when the value is dropped
///     (leaves the block that holds it).
/// Why:
///     Each test works in a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use tempfile::TempDir;

/// What:
///     `fn disposable() -> TempDir` makes a fresh folder below the package's test scratch root,
///     which leaves a checkout when a repository above the build directory would change what a fixture sees.
///     `-> TempDir` names the type that comes back.
/// Why:
///     The system's temporary folder is not used by this repository,
///     and a fixture under a checkout would find the checkout's `.git` above it as a workspace root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const disposable = () => mkdtempDisposable(join(testScratchRoot(), 'inspect-'));
/// ```
fn disposable() -> TempDir {
    // What:     `tempdir_in(..)` makes the folder; `.expect("...")` ends the test with this message when it fails.
    //           `return` hands the folder to the caller.
    // Why:      Without a folder there is nothing to test in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtempDisposable(join(testScratchRoot(), 'inspect-'));
    // ```
    return tempfile::tempdir_in(ide_app::test_scratch_root()).expect("disposable folder");
}

/// What:
///     `fn inspect(root: &Path, arguments: &[&Path]) -> Output` starts the built program in `root`
///     with a home and a cache folder below it,
///     waits for it and gives back what it did.
///     `&[&Path]` lends a list of borrowed paths;
///     its sibling `Vec<PathBuf>` owns both.
/// Why:
///     The program keeps state under its cache folder,
///     which must not be a person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspect(root: string, args: readonly string[]): SpawnSyncReturns<Buffer>;
/// ```
fn inspect(
    root: &Path,
    arguments: &[&Path],
) -> Output {
    // What:     `Command::new` names the program; `env!("CARGO_BIN_EXE_ide-language-inspect")` pastes in the path
    //           of the built program. `.args` adds the arguments, `.current_dir` sets the folder it starts in,
    //           `.env` sets one variable (`root.join("..")` is a path below the folder),
    //           `.env_remove` takes one away, and `.output()` starts it and collects both streams.
    // Why:      `RUST_LOG` of the machine would change what is printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnSync(programPath, args, { cwd: root, env: { ...env, HOME, XDG_CACHE_HOME } });
    // ```
    return Command::new(env!("CARGO_BIN_EXE_ide-language-inspect"))
        .args(arguments)
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env_remove("RUST_LOG")
        .output()
        .expect("start ide-language-inspect");
}

/// What:
///     `fn assert_fails_saying(output: &Output, words: &str)` checks a failed run:
///     a status that is not success,
///     nothing on standard output and `words` on standard error.
///     `&str` is borrowed text;
///     its sibling `String` owns its text.
/// Why:
///     Each refusal is checked the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertFailsSaying(output: SpawnSyncReturns<Buffer>, words: string): void;
/// ```
fn assert_fails_saying(
    output: &Output,
    words: &str,
) {
    // What:     `String::from_utf8_lossy(&..)` reads bytes as text, replacing what is not UTF-8;
    //           `&output.stderr` lends the bytes.
    // Why:      The words are looked for in the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = output.stderr.toString();
    // ```
    let said = String::from_utf8_lossy(&output.stderr);
    // What:     `assert!` ends the test unless the condition holds; `{said}` in the message is filled with the text.
    //           `!` in front of `success()` negates it.
    // Why:      A run that cannot do its plan must not report success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(output.status !== 0 && said.includes(words) && output.stdout.length === 0);
    // ```
    assert!(!output.status.success(), "{said}");
    // The program's own words name what was wrong.
    assert!(said.contains(words), "{said}");
    // No observation was printed.
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
}

/// What:
///     `#[test]` marks a function the test runner calls.
///     This one gives the program no plan,
///     a plan that is not there,
///     one that is not JSON
///     and one whose project is not there.
/// Why:
///     Each is a mistake a person makes,
///     and each must name what was wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a call that cannot be carried out names why', () => {});
/// ```
#[test]
fn a_call_that_cannot_be_carried_out_names_why() {
    // The folder holding the plans of this test.
    let folder = disposable();
    // What:     `.path()` lends the folder's path.
    // Why:      The program is started in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = folder.path;
    // ```
    let root = folder.path();
    // What:     `&[]` lends an empty list; `&inspect(..)` lends the record to the check.
    // Why:      Without a plan the program prints how to call it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertFailsSaying(inspect(root, []), 'Usage: ide-language-inspect <plan.json>');
    // ```
    assert_fails_saying(
        &inspect(root, &[]),
        "Usage: ide-language-inspect <plan.json>",
    );
    // A plan file that is not there.
    let missing = root.join("absent.json");
    // What:     `&format!(..)` lends an owned text built with the path in it; `.display()` renders a path as text.
    // Why:      The refusal names the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertFailsSaying(inspect(root, [missing]), `Cannot read plan ${missing}`);
    // ```
    assert_fails_saying(
        &inspect(root, &[&missing]),
        &format!("Cannot read plan {}", missing.display()),
    );
    // A plan that is not JSON.
    let garbled = root.join("garbled.json");
    // What:     `fs::write` puts the text into the file.
    // Why:      The program reads it from disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(garbled, 'not a plan');
    // ```
    fs::write(&garbled, "not a plan").expect("write the garbled plan");
    // Decoding it fails.
    assert_fails_saying(&inspect(root, &[&garbled]), "Cannot decode the plan");
    // A plan whose project folder is not there.
    let adrift = root.join("adrift.json");
    // The folder it names.
    let project = root.join("no-such-project");
    // What:     `json_value!` builds the plan; `.to_string()` renders it as JSON text.
    // Why:      The program must say which folder it could not find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(adrift, JSON.stringify({ project, steps: [] }));
    // ```
    fs::write(
        &adrift,
        json_value!({ "project": project, "steps": [] }).to_string(),
    )
    .expect("write the plan without a project");
    // The refusal names the folder.
    assert_fails_saying(
        &inspect(root, &[&adrift]),
        &format!("Cannot resolve project {}", project.display()),
    );
}

/// What:
///     This test runs a whole plan against the crate's scripted language server:
///     open a file,
///     wait until the server is ready,
///     ask what stands at a place,
///     close.
/// Why:
///     The printed lines are the result of an inspection,
///     so each step's line and the server's answer are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a plan is carried out and every observation printed', () => {});
/// ```
#[test]
fn a_plan_is_carried_out_against_a_language_server_and_each_observation_is_printed() {
    // The folder holding the project and the plan.
    let folder = disposable();
    // Its path, lent for the whole test.
    let root = folder.path();
    // The sample project inside it.
    let project = root.join("project");
    // What:     `create_dir` makes the folder; `&project` lends its path.
    // Why:      The plan names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(project);
    // ```
    fs::create_dir(&project).expect("sample project");
    // The one file the plan opens.
    fs::write(project.join("main.scripted"), "alpha beta\n").expect("sample file");
    // What:     `format!` builds the definition of a made-up language served by the scripted server.
    //           `{{` and `}}` would stand for braces; `{program}` is filled with the built server's path.
    //           `r#"..."#` is a raw text, in which quotes stand for themselves.
    // Why:      No real language server is installed in the test container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const languages = `[language-server.scripted-ls]\ncommand = '${program}'\n...`;
    // ```
    let languages = format!(
        r#"
[language-server.scripted-ls]
command = '{program}'
timeout = 20

[[language]]
name = "scripted"
scope = "source.scripted"
file-types = ["scripted"]
roots = []
language-servers = ["scripted-ls"]
"#,
        program = env!("CARGO_BIN_EXE_ide-scripted-lsp"),
    );
    // The plan file.
    let plan = root.join("plan.json");
    // What:     The plan as JSON: the project, the extra languages and the steps in order.
    //           `"at": 6` is the place of the `b` in `alpha beta`.
    // Why:      These are the steps a person writes into a plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(plan, JSON.stringify({ project, unconfined: true, extra_languages: languages, steps }));
    // ```
    fs::write(
        &plan,
        json_value!({
            "project": project,
            "unconfined": true,
            "extra_languages": languages,
            "steps": [
                { "do": "open", "file": "main.scripted" },
                { "do": "ready", "seconds": 20 },
                { "do": "request", "kind": "hover", "at": 6, "until": "hover", "seconds": 20 },
                { "do": "close" },
            ],
        })
        .to_string(),
    )
    .expect("write the plan");
    // Run it.
    let output = inspect(root, &[&plan]);
    // The log, kept to explain a failure.
    let log = String::from_utf8_lossy(&output.stderr);
    // A carried out plan is a success.
    assert!(output.status.success(), "{log}");
    // What:     `let mut records: Vec<Value>` is a growable list (`mut` allows adding to it) of parsed values.
    //           `Vec::new()` starts it empty.
    //           `.lines()` walks the printed text line by line,
    //           `serde_json::from_str(line)` parses one, and `.push` adds it.
    // Why:      Each line is one observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = output.stdout.toString().split('\n').map(JSON.parse);
    // ```
    let mut records: Vec<Value> = Vec::new();
    // Every printed line is one JSON object.
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        records.push(serde_json::from_str(line).expect("a JSON line"));
    }
    // What:     `steps` collects what was done and its result from the lines that report a step.
    //           `for record in &records` lends each line;
    //           `record.get("step")` is "something or nothing", and `.is_some()` asks which.
    //           `record["do"].clone()` copies the member out.
    // Why:      The other lines report the server and its replies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = records.filter((r) => 'step' in r).map((r) => [r.do, r.result]);
    // ```
    let mut steps: Vec<(Value, Value)> = Vec::new();
    // Only step lines are kept.
    for record in &records {
        // A step line has a number.
        if record.get("step").is_some() {
            // Its verb and its result.
            steps.push((record["do"].clone(), record["result"].clone()));
        }
    }
    // What:     `vec![..]` writes a list; each element is a pair of the step's name and its result.
    // Why:      Every step must have been carried out, the hover on the first attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(steps, [['Open', { sent: true }], /* ... */]);
    // ```
    assert_eq!(
        steps,
        vec![
            (json_value!("Open"), json_value!({ "sent": true })),
            (json_value!("Ready"), json_value!({ "ready": true })),
            (
                json_value!("Request"),
                json_value!({ "attempts": 1, "complete": true, "matched": true })
            ),
            (json_value!("Close"), json_value!({ "sent": true })),
        ],
        "{log}"
    );
    // What:     `answers` collects the hover text of every reply line.
    // Why:      The server answers with the line and the character under the asked place,
    //           which proves the program asked at that place of that file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = records.flatMap((r) => r.reply ? [r.reply.outcome.text] : []);
    // ```
    let mut answers: Vec<Value> = Vec::new();
    // Only reply lines carry an outcome.
    for record in &records {
        // A reply line has a `reply` member.
        if let Some(reply) = record.get("reply") {
            // The answer's text.
            answers.push(reply["outcome"]["text"].clone());
        }
    }
    // One question, one answer.
    assert_eq!(
        answers,
        vec![json_value!("line=alpha beta char=b")],
        "{log}"
    );
    // What:     `records.last()` is the last line, or nothing for an empty list; `.expect` insists there is one.
    // Why:      A plan carried out to its end says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(records.at(-1).done, true);
    // ```
    assert_eq!(
        records.last().expect("a last line")["done"],
        json_value!(true)
    );
}
