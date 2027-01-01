//! What:
//! What one search started through the shadow takes beside the search itself:
//! which files are opened and which programs are started.
//! Why:
//! Every `rg`,
//! `grep` or `find` of an agent or a script starts this program first,
//! so each of them pays for what it does before the real tool runs.
//! A fast drive hides disk work,
//! so it is counted and never timed:
//! the real tool is found on the search path,
//! looked at while choosing it and again on the open file as it starts,
//! and started once;
//! the folder and link that give it its own name are made and removed;
//! the searched file is read once.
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

use std::fs;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

/// The program that counts,
/// by its source.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// Opens of the real tool the job needs:
/// one while choosing it on the search path,
/// to see that it is no shadow,
/// and one on the file that is about to be started,
/// so that nothing put there in between is started.
const LOOKS_AT_THE_REAL_TOOL: u32 = 2;

/// Changes of the folder and of the link that give the started tool its own name:
/// made,
/// then removed.
const MADE_AND_REMOVED: u32 = 2;

/// The word searched for,
/// which the searched file holds.
const SOUGHT: &str = "needle";

/// What:
/// The text of one `--allow`:
/// a JSON object,
/// built by `serde_json` so that a path is quoted as JSON quotes it.
/// Why:
/// The counter is told what the job needs beyond reading each file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowance = JSON.stringify({ path, ...kinds });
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
fn a_search_is_looked_up_once_and_the_real_tool_started_once() -> io::Result<()> {
    // What:     `tempdir_in` makes an empty folder under the one given, removed when `scratch` goes out of use.
    // Why:      The test's own search path, home and runtime folder live in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scratch = mkdtemp(join(process.env.CARGO_TARGET_TMPDIR, 'search-'));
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
    let work = root.join("work");
    let runtime = root.join("run");
    for folder in [&shim, &real, &work] {
        fs::create_dir(folder)?;
    }
    // What:     `DirBuilder::new().mode(0o700)` makes a folder only its owner may enter.
    // Why:      The shadow keeps the start folders only in a runtime folder no other account can reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(runtime, { mode: 0o700 });
    // ```
    fs::DirBuilder::new().mode(0o700).create(&runtime)?;
    symlink(env!("CARGO_BIN_EXE_search-shadow"), shim.join("grep"))?;
    // A copy of the system's own `grep`, so that the looks at the real tool stay inside the counted folder.
    let real_grep = real.join("grep");
    fs::copy("/usr/bin/grep", &real_grep)?;
    let searched = work.join("haystack");
    fs::write(&searched, format!("{SOUGHT}\n"))?;
    // What:     `var_os` reads a variable as the system holds it; `unwrap_or_default` gives an empty one when unset.
    //           `join_paths` writes a list of folders as one search path.
    // Why:      `node` and `strace` are found behind the test's own folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = [shim, real, ...(process.env.PATH ?? '').split(':')].join(':');
    // ```
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let mut folders = vec![shim.clone(), real.clone()];
    folders.extend(std::env::split_paths(&inherited));
    let search_path = std::env::join_paths(folders).map_err(io::Error::other)?;
    let any = serde_json::Value::from("any");
    let mut counter = Command::new("node");
    // What:     `.args` adds a list of arguments, each kept as it is.
    // Why:      The counter takes the folder, the files the search cannot do without, what the job needs beyond one
    //           read of each, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', 'one search', '--folder', root, '--starts', 'grep'];
    // ```
    counter
        .arg(COUNTER)
        .args(["--what", "one search through the shadow", "--folder"])
        .arg(&root)
        .args(["--starts", "grep", "--must-open"])
        .arg(&real_grep)
        .arg("--must-open")
        .arg(&searched)
        .arg("--allow")
        .arg(allowance(
            "under",
            &root,
            &[("stats", any.clone()), ("reads", any)],
        ))
        .arg("--allow")
        .arg(allowance(
            "path",
            &real_grep,
            &[("opens", serde_json::Value::from(LOOKS_AT_THE_REAL_TOOL))],
        ))
        // A record beside the tool would name what it launches; none is there, and each look at the tool asks.
        .arg("--allow")
        .arg(allowance(
            "path",
            &real.join("grep.launch"),
            &[(
                "failedOpens",
                serde_json::Value::from(LOOKS_AT_THE_REAL_TOOL),
            )],
        ))
        .arg("--allow")
        .arg(allowance(
            "under",
            &runtime,
            &[("changes", serde_json::Value::from(MADE_AND_REMOVED))],
        ))
        .arg("--")
        .arg(shim.join("grep"))
        .arg(SOUGHT)
        .arg(&searched)
        .env_clear()
        .env("PATH", search_path)
        .env("HOME", &root)
        .env("XDG_RUNTIME_DIR", &runtime)
        .current_dir(&work);
    let output = counter.output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!("{SOUGHT}\n")
    );
    return Ok(());
}
