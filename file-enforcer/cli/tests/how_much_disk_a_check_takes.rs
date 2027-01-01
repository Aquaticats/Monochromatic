//! What:
//! What one plain `file-enforcer check` of a small folder whose files are all as configured does to the drive,
//! and which programs it starts.
//! Why:
//! Every check a person waits for and every push's file check runs it,
//! and it compares each managed file with what the configuration says.
//! A fast drive hides disk work,
//! so it is counted and never timed:
//! the configuration,
//! the rule's input and its generated file are each read once whole;
//! the view looks at an input's handle before and after its bytes,
//! and the runtime's read-to-end asks its size once more;
//! the worktree root is looked at while finding the config and each handshake asks for its identity;
//! the server is started once,
//! makes its runtime folder and removes its socket once on exit,
//! and no other path is opened,
//! listed or changed.
//!
//! The counting is the repository's own,
//! in `package/test-harness/core`,
//! run here as a program because a Rust test cannot import it.
//! It needs Linux and `strace`.

// What:     `#![cfg(...)]` with a leading `!` keeps this whole file out of every other system's tests.
// Why:      `strace` is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// What:
/// `use std::fs;` imports the standard library's file-system module.
/// Why:
/// The fixture writes the config,
/// the rule's input and the generated file,
/// and canonicalizes its temp folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, realpathSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::io;` imports the input/output module,
/// whose `Result` this test returns.
/// Why:
/// Creating the fixture can fail,
/// and a failing test reports that failure as its error value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws errors instead of returning a Result.
/// ```
use std::io;
/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that adds `from_mode` to permissions.
/// Why:
/// The runtime folder must belong to this account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// chmodSync(runtime, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
/// Why:
/// The allowance helper and the runtime base take paths it only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings in Node.
/// ```
use std::path::Path;
/// What:
/// `use std::process::Command;` imports the builder that configures and starts a program.
/// Why:
/// The test starts the counter with a chosen environment and working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// The program that counts,
/// by its source.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// The configuration of the small folder:
/// one rule that builds `CLAUDE.md` from a fixed first line and `AGENTS.md`.
const CONFIG: &str = r#"{"rules": [{"kind": "concat", "id": "claude", "output": "CLAUDE.md", "parts": ["head\n", {"file": "AGENTS.md"}]}]}"#;

/// The config file's name,
/// which discovery looks for above the working folder.
const CONFIG_FILE: &str = "file-enforcer.config.jsonc";
/// The file the rule reads.
const AGENTS_FILE: &str = "AGENTS.md";
/// The file the rule generates.
const GENERATED_FILE: &str = "CLAUDE.md";
/// The runtime folder the server makes under `$XDG_RUNTIME_DIR`.
const RUNTIME_FOLDER: &str = "file-enforcer";
/// The address of a session bus that is not there,
/// so a notification cannot reach a desktop.
const NO_SESSION_BUS: &str = "no-session-bus";
/// The idle time the server gets:
/// one whole second,
/// long enough to answer its client,
/// then off on its own.
const IDLE_SECONDS: &str = "1";

/// Looks at the config file the job needs:
/// discovery asks whether it is a file,
/// and the runtime's read asks its size before reserving the buffer.
const LOOKS_AT_THE_CONFIG: u32 = 2;

/// Looks at one input file the view reads:
/// metadata on the open handle before and after the bytes,
/// and the size the runtime's read-to-end asks to reserve the buffer.
const LOOKS_AT_ONE_INPUT: u32 = 3;

/// Canonicalizations of the work folder:
/// finding the config,
/// naming the endpoint,
/// the server's startup identity and the client's handshake identity each make one,
/// and each also looks at the fixture root on the way.
const CANONICALIZES_THE_WORKTREE: u32 = 4;

/// Metadata looks at the work folder the two worktree identities make:
/// one at server startup and one in the client's handshake.
const WORKTREE_IDENTITY_METADATA: u32 = 2;

/// Looks at the fixture root and the work folder one periodic identity check during the idle second makes.
/// A removed root must still stop the server,
/// so one check can run before the idle time ends.
const ROOT_LOOKS_IN_ONE_PERIODIC_CHECK: u32 = 1;
const WORK_LOOKS_IN_ONE_PERIODIC_CHECK: u32 = 2;

/// Looks at the fixture root the check can make:
/// the canonicalizations above,
/// plus one periodic identity check.
const LOOKS_AT_THE_FIXTURE_ROOT: u32 =
    CANONICALIZES_THE_WORKTREE + ROOT_LOOKS_IN_ONE_PERIODIC_CHECK;

/// Looks at the work folder the check can make:
/// the canonicalizations and metadata looks above,
/// plus one periodic identity check.
const LOOKS_AT_THE_WORK_FOLDER: u32 =
    CANONICALIZES_THE_WORKTREE + WORKTREE_IDENTITY_METADATA + WORK_LOOKS_IN_ONE_PERIODIC_CHECK;

/// Looks at `$XDG_RUNTIME_DIR`:
/// `verify_owner_only` asks its metadata once before using it.
const LOOKS_AT_THE_RUNTIME_BASE: u32 = 1;

/// Looks at the server's runtime folder:
/// whether it exists is asked once,
/// and `verify_owner_only` asks its metadata once after making it.
const LOOKS_AT_THE_RUNTIME_FOLDER: u32 = 2;

/// Changes each path the server makes or removes under the runtime folder gets:
/// the runtime folder is made once,
/// and the socket is removed once when the server exits.
const MADE_OR_REMOVED_ONCE: u32 = 1;

/// A kind of work the job never does on a path.
const NONE: u32 = 0;

/// What:
/// The text of one `--allow`:
/// a JSON object,
/// built by `serde_json` so that a path is quoted as JSON quotes it.
/// Why:
/// The counter is told what the job needs beyond reading each file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowance = JSON.stringify({ [place]: path, ...kinds });
/// ```
fn allowance(
    place: &str,
    path: &Path,
    kinds: &[(&str, serde_json::Value)],
) -> String {
    // What:     `Map::new()` is an empty JSON object; `insert` adds one entry, taking owned values.
    // Why:      The place and each kind become one entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object: Record<string, unknown> = { [place]: path };
    // ```
    let mut object = serde_json::Map::new();
    object.insert(
        place.to_string(),
        serde_json::Value::from(path.display().to_string()),
    );
    for (kind, most) in kinds {
        object.insert((*kind).to_string(), most.clone());
    }
    return serde_json::Value::Object(object).to_string();
}

#[test]
fn a_plain_check_reads_each_file_once_and_starts_one_server() -> io::Result<()> {
    // What:     `tempdir_in` makes an empty folder under the one given, removed when `scratch` goes out of use.
    // Why:      The fixture's work and home folders live in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scratch = mkdtemp(join(process.env.CARGO_TARGET_TMPDIR, 'file-enforcer-'));
    // ```
    let scratch = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))?;
    // What:     `canonicalize` follows every link in a path.
    // Why:      The counter names files as the system does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = realpathSync(scratch.path);
    // ```
    let root = fs::canonicalize(scratch.path())?;
    let work = root.join("work");
    let home = root.join("home");
    for folder in [&work, &home] {
        fs::create_dir(folder)?;
    }
    // What:     `var` reads an environment variable as a string, failing when it is unset.
    // Why:      The runtime folder is too long for a socket under the target folder,
    //           so it lives under the test's own home,
    //           as the crate's other binary tests do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(process.env.HOME!, 'temp/agent/fe-cli-tests');
    // ```
    let runtime_base =
        Path::new(&std::env::var("HOME").expect("HOME is set")).join("temp/agent/fe-cli-tests");
    fs::create_dir_all(&runtime_base)?;
    let runtime = tempfile::tempdir_in(&runtime_base)?;
    // What:     `set_permissions` changes a path's permission bits.
    // Why:      The server refuses a runtime folder another account can enter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(runtime.path(), 0o700);
    // ```
    fs::set_permissions(runtime.path(), fs::Permissions::from_mode(0o700))?;
    fs::write(work.join(CONFIG_FILE), CONFIG)?;
    fs::write(work.join(AGENTS_FILE), "body\n")?;
    fs::write(work.join(GENERATED_FILE), "head\nbody\n")?;
    let runtime_folder = runtime.path().join(RUNTIME_FOLDER);
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let number = |count: u32| return serde_json::Value::from(count);
    let allowances = [
        // The fixture root is only looked at while the work folder's path is canonicalized,
        // and possibly by one periodic identity check; it is never opened, listed or changed.
        allowance(
            "path",
            &root,
            &[
                ("stats", number(LOOKS_AT_THE_FIXTURE_ROOT)),
                ("opens", number(NONE)),
                ("listings", number(NONE)),
                ("changes", number(NONE)),
            ],
        ),
        // The work folder is only looked at by the canonicalizations and identity checks; it is not listed.
        allowance(
            "path",
            &work,
            &[
                ("stats", number(LOOKS_AT_THE_WORK_FOLDER)),
                ("opens", number(NONE)),
                ("listings", number(NONE)),
                ("changes", number(NONE)),
            ],
        ),
        // Finding the config asks whether it is a file, and the runtime's read asks its size.
        allowance(
            "path",
            &work.join(CONFIG_FILE),
            &[("stats", number(LOOKS_AT_THE_CONFIG))],
        ),
        // The view asks an input handle's metadata before and after its bytes, and read-to-end asks its size.
        allowance(
            "path",
            &work.join(AGENTS_FILE),
            &[("stats", number(LOOKS_AT_ONE_INPUT))],
        ),
        allowance(
            "path",
            &work.join(GENERATED_FILE),
            &[("stats", number(LOOKS_AT_ONE_INPUT))],
        ),
        // The chosen runtime base is verified as owner-only once and is never opened, listed or changed.
        allowance(
            "path",
            runtime.path(),
            &[
                ("stats", number(LOOKS_AT_THE_RUNTIME_BASE)),
                ("opens", number(NONE)),
                ("listings", number(NONE)),
                ("changes", number(NONE)),
            ],
        ),
        // The server asks whether its folder exists, makes it once, and verifies its owner and mode.
        allowance(
            "path",
            &runtime_folder,
            &[
                ("stats", number(LOOKS_AT_THE_RUNTIME_FOLDER)),
                ("changes", number(MADE_OR_REMOVED_ONCE)),
                ("opens", number(NONE)),
                ("listings", number(NONE)),
            ],
        ),
        // Only the startup lock under the runtime folder is opened once;
        // the folder is made once and the socket is removed once.
        allowance(
            "under",
            runtime.path(),
            &[("changes", number(MADE_OR_REMOVED_ONCE))],
        ),
    ];
    // What:     `.arg` adds one argument and `.args` a list of them; each gives the command back,
    //           so the calls chain.
    // Why:      The counter takes the folders to count, the files the check cannot do without,
    //           what the job needs beyond one read of each, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', 'one plain check', '--folder', root, '--folder', runtime, '--starts', 'file-enforcer'];
    // ```
    let mut counter = Command::new("node");
    counter
        .arg(COUNTER)
        .args([
            "--what",
            "one plain check of a folder whose files are all as they should be",
            "--folder",
        ])
        .arg(&root)
        .arg("--folder")
        .arg(runtime.path())
        .args(["--starts", "file-enforcer", "--must-open"])
        .arg(work.join(CONFIG_FILE))
        .arg("--must-open")
        .arg(work.join(AGENTS_FILE))
        .arg("--must-open")
        .arg(work.join(GENERATED_FILE));
    for stated in &allowances {
        counter.arg("--allow").arg(stated);
    }
    // What:     `env!("CARGO_BIN_EXE_file-enforcer")` is the path of the program Cargo built for these tests.
    // Why:      The check counted is the one this build ships.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // counter.args(['--', builtBinary, 'check']);
    // ```
    let output = counter
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_file-enforcer"))
        .arg("check")
        .env_clear()
        // What:     `var_os` reads a variable as the system holds it; `unwrap_or_default` gives an empty
        //           one when it is unset.
        // Why:      `node` and `strace` are found on the search path the tests run with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env.PATH = process.env.PATH ?? '';
        // env.HOME = home;
        // env.XDG_RUNTIME_DIR = runtime;
        // ```
        .env("PATH", inherited)
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", runtime.path())
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!(
                "unix:path={}",
                runtime.path().join(NO_SESSION_BUS).display()
            ),
        )
        .env("FILE_ENFORCER_IDLE_SECONDS", IDLE_SECONDS)
        .current_dir(&work)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // What:     `from_utf8_lossy` reads bytes as text.
    // Why:      A check that failed to parse or plan would exit clean without comparing anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(stdout.includes('"code":"check-clean"'));
    // ```
    let answer = String::from_utf8_lossy(&output.stdout);
    assert!(
        answer.contains("\"code\":\"check-clean\"") && answer.contains("\"drifted\":0"),
        "the counted check did not report a clean tree: {answer}"
    );
    return Ok(());
}
