//! What:
//! What one command that does not resolve dependencies takes when it goes through the shadow to `cargo`:
//! which files are opened and which programs are started beside what the command itself does.
//! Why:
//! The shadow stands in front of every `cargo` command,
//! so each of them pays for what it does before the real `cargo` runs.
//! A fast drive hides disk work,
//! so it is counted and never timed:
//! the real `cargo` is found on the search path,
//! looked at while choosing it and again on the open file as it starts,
//! and started once;
//! the user's Cargo configuration,
//! the workspace's manifests and the record of the workspace are each read once;
//! the folder and link that give the started program its own name are made and removed;
//! and the shadow opens its own file once.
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

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

/// The program that counts,
/// by its source.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// Opens of the real `cargo` the job needs:
/// one while choosing it on the search path,
/// to see that it is no shadow,
/// and one on the file that is about to be started,
/// so that nothing put there in between is started.
const LOOKS_AT_THE_REAL_CARGO: u32 = 2;

/// Looks for a launcher record beside the real `cargo`,
/// where none is:
/// while choosing it,
/// once to see that it does not lead back to this shadow and once to follow it to a shadow,
/// and once at the moment of the start.
const LOOKS_FOR_A_LAUNCHER_RECORD: u32 = 3;

/// Changes of the folder and of the link that give the started program its own name:
/// made,
/// then removed.
const MADE_AND_REMOVED: u32 = 2;

/// What the stand-in for `cargo`,
/// a copy of `grep`,
/// is asked for and finds:
/// the word is also a `cargo` command of a plugin that compiles,
/// so the shadow passes it on without a look at the dependencies and still records the workspace it builds.
/// `cargo clean` would not do,
/// because it compiles nothing and the shadow records nothing for it.
const PASSED_WORD: &str = "expand";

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

/// The shadow as a person runs it,
/// in the test's own home,
/// on the test's own search path.
fn through_the_shadow(
    program: &Path,
    root: &Path,
    search_path: &OsString,
) -> Command {
    let mut command = Command::new(program);
    // What:     `env_clear` starts from no variable at all.
    // Why:      A setting of the machine would change what the shadow reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { env: { PATH, HOME, CARGO_HOME, XDG_RUNTIME_DIR }, cwd };
    // ```
    command
        .env_clear()
        .env("PATH", search_path)
        .env("HOME", root.join("home"))
        .env("CARGO_HOME", root.join("cargo-home"))
        .env("XDG_RUNTIME_DIR", root.join("run"))
        .current_dir(root.join("work/member"));
    return command;
}

#[test]
fn a_command_is_looked_up_once_and_the_real_cargo_started_once() -> io::Result<()> {
    // What:     `tempdir_in` makes an empty folder under the one given, removed when `scratch` goes out of use.
    // Why:      The test's own search path, homes, workspace and runtime folder live in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scratch = mkdtemp(join(process.env.CARGO_TARGET_TMPDIR, 'command-'));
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
    let shim = root.join("shim");
    let real = root.join("real");
    let member = root.join("work/member");
    let runtime = root.join("run");
    let cargo_home = root.join("cargo-home");
    for folder in [&shim, &real, &member, &cargo_home, &root.join("home")] {
        fs::create_dir_all(folder)?;
    }
    // What:     `DirBuilder::new().mode(0o700)` makes a folder only its owner may enter.
    // Why:      The shadow keeps the start folders only in a runtime folder no other account can reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(runtime, { mode: 0o700 });
    // ```
    fs::DirBuilder::new().mode(0o700).create(&runtime)?;
    let shadow = shim.join("cargo");
    symlink(env!("CARGO_BIN_EXE_cargo-shadow"), &shadow)?;
    // A copy of the system's own `grep` stands in for `cargo`, so that every look at it stays in the counted folder.
    let real_cargo = real.join("cargo");
    fs::copy("/usr/bin/grep", &real_cargo)?;
    let workspace = root.join("work/Cargo.toml");
    fs::write(&workspace, "[workspace]\nmembers = [\"member\"]\n")?;
    let manifest = member.join("Cargo.toml");
    fs::write(
        &manifest,
        "[package]\nname = \"member\"\nversion = \"0.0.0\"\n",
    )?;
    let searched = member.join("haystack");
    fs::write(&searched, format!("{PASSED_WORD}\n"))?;
    let configuration = cargo_home.join("config.toml");
    // A build folder for each workspace, as a developer's configuration sets it, so that the shadow does all it does.
    fs::write(
        &configuration,
        format!(
            "[build]\nbuild-dir = \"{}/build/{{workspace-path-hash}}\"\n",
            cargo_home.display()
        ),
    )?;
    // What:     `var_os` reads a variable as the system holds it; `split_paths` and `join_paths` take a search path
    //           apart and put one together.
    // Why:      `node` and `strace` are found behind the test's own folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = [shim, real, ...(process.env.PATH ?? '').split(':')].join(':');
    // ```
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let mut folders = vec![shim.clone(), real.clone()];
    folders.extend(std::env::split_paths(&inherited));
    let search_path = std::env::join_paths(folders).map_err(io::Error::other)?;
    // The first command of a workspace writes its record; every later one only reads it, and that one is counted.
    let first = through_the_shadow(&shadow, &root, &search_path)
        .args([PASSED_WORD, "haystack"])
        .output()?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let own_file = PathBuf::from(env!("CARGO_BIN_EXE_cargo-shadow"));
    let any = serde_json::Value::from("any");
    let number = |count: u32| return serde_json::Value::from(count);
    let allowances = [
        allowance("under", &root, &[("stats", any.clone()), ("reads", any)]),
        allowance(
            "path",
            &real_cargo,
            &[("opens", number(LOOKS_AT_THE_REAL_CARGO))],
        ),
        allowance(
            "path",
            &real.join("cargo.launch"),
            &[("failedOpens", number(LOOKS_FOR_A_LAUNCHER_RECORD))],
        ),
        allowance("under", &runtime, &[("changes", number(MADE_AND_REMOVED))]),
        // Cargo's database of its downloaded crates, which the shadow repairs when it is damaged; none is here.
        allowance(
            "path",
            &cargo_home.join(".global-cache"),
            &[("failedOpens", number(1))],
        ),
        // The shadow opens its own file to know itself by device and inode, so that it skips itself under any name.
        // A copy that may not read its own file says so when it is stopped, which rests on this open failing.
        allowance(
            "path",
            &own_file,
            &[
                ("opens", number(1)),
                ("stats", serde_json::Value::from("any")),
            ],
        ),
    ];
    let mut counter = through_the_shadow(Path::new("node"), &root, &search_path);
    // What:     `.args` adds a list of arguments, each kept as it is.
    // Why:      The counter takes the folders, the files the command cannot do without, what the job needs beyond one
    //           read of each, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', 'one command', '--folder', root, '--folder', ownFile, '--starts', 'cargo'];
    // ```
    counter
        .arg(COUNTER)
        .args(["--what", "one command through the shadow", "--folder"])
        .arg(&root)
        .arg("--folder")
        .arg(&own_file)
        .args(["--starts", "cargo"]);
    for needed in [
        &real_cargo,
        &configuration,
        &workspace,
        &manifest,
        &searched,
    ] {
        counter.arg("--must-open").arg(needed);
    }
    for stated in &allowances {
        counter.arg("--allow").arg(stated);
    }
    let output = counter
        .arg("--")
        .arg(&shadow)
        .args([PASSED_WORD, "haystack"])
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{PASSED_WORD}\n")
    );
    return Ok(());
}
