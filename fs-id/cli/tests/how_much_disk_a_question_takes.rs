//! What:
//! What one plain start of `fs-id` for one path does to the drive:
//! which files are opened and read,
//! which path is looked at,
//! what is changed,
//! and which programs are started.
//! Why:
//! A person or script runs `fs-id` for one path and waits for the answer.
//! A fast drive hides disk work,
//! so it is counted and never timed:
//! the target path is looked at once while it is canonicalized
//! and its filesystem is asked of the kernel once;
//! a stand-in `findmnt` that cannot answer is read once and started once,
//! and the runtime number answers;
//! nothing is opened,
//! read or changed at the target path,
//! and no other program is started.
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
///     `use std::fs;` imports the standard library's file-system module.
/// Why:
///     The fixture makes folders,
///     a target file and the stand-in `findmnt` script,
///     and reads the temporary folder's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync, writeFileSync, mkdirSync, chmodSync, statSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `use std::io;` imports the input/output module,
///     whose `Result` this test returns and whose `Error` name its error conversion uses.
/// Why:
///     Creating the fixture can fail,
///     and a failing test reports that failure as its error value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws errors instead of returning a Result.
/// ```
use std::io;
/// What:
///     `use std::os::unix::fs::PermissionsExt;` imports the trait that adds `set_mode` to file permissions.
/// Why:
///     The operating system starts the stand-in `findmnt` script only when it is executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///     `use std::path::Path;` imports the borrowed path type (its owned sibling is `PathBuf`).
/// Why:
///     The allowance helper takes a path it only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings in Node.
/// ```
use std::path::Path;
/// What:
///     `use std::process::Command;` imports the builder that configures and starts a program.
/// Why:
///     The test starts the counter with a chosen environment and working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     `const COUNTER: &str = ...` is the path of the program that counts,
///     built from this crate's folder by `concat!` and `env!`.
/// Why:
///     A Rust test cannot import the TypeScript counter,
///     so it starts it from its source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTER = `${thisCrate}/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts`;
/// ```
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// What:
///     One look at the target path while its links are followed,
///     a `readlink` call that the counter counts as a look.
///     `u32` is an unsigned 32-bit number;
///     its siblings `u64` and `usize` are wider or platform-sized and no JSON count needs them.
/// Why:
///     Canonicalizing the path asks about its last part once;
///     its parent folders each get one look from the once rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOKS_AT_THE_TARGET_WHEN_CANONICALIZING = 1;
/// ```
const LOOKS_AT_THE_TARGET_WHEN_CANONICALIZING: u32 = 1;

/// What:
///     The `statfs` calls one answer about a path's filesystem makes:
///     one through `rustix::fs::statfs` for the filesystem type,
///     and one through `rustix::fs::statvfs` for `f_fsid`,
///     which itself asks `statfs` because Linux has no `statvfs` system call
///     (`rustix-1.1.7/src/backend/linux_raw/fs/syscalls.rs:953`).
///     `u32` is an unsigned 32-bit number;
///     its siblings `u64` and `usize` are wider or platform-sized and no JSON count needs them.
/// Why:
///     The test allows the kernel's one answer about the target path,
///     whose two calls come from `kernel_filesystem` in `asking_this_computer.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATFS_CALLS_FOR_ONE_KERNEL_ANSWER = 2;
/// ```
const STATFS_CALLS_FOR_ONE_KERNEL_ANSWER: u32 = 2;

/// What:
///     The body of the stand-in script named `findmnt`:
///     a shell script that exits with status 1 and prints nothing.
/// Why:
///     A real `findmnt` depends on the filesystem of the machine the test runs on.
///     This stand-in makes `fs-id` take its runtime-number path on every machine;
///     it is not a capture of any program's output and says nothing about how a real `findmnt` words a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_FINDMNT_SCRIPT = '#!/bin/sh\nexit 1\n';
/// ```
const STAND_IN_FINDMNT_SCRIPT: &str = "#!/bin/sh\nexit 1\n";

/// What:
///     The words that begin the counter's failure message and its log.
/// Why:
///     Both name the one question this test counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHAT_IS_COUNTED = 'one plain fs-id question for one path';
/// ```
const WHAT_IS_COUNTED: &str = "one plain fs-id question for one path";

/// What:
///     `fn json_text` writes borrowed text as a JSON string,
///     with its quotes,
///     backslashes and control characters escaped.
/// Why:
///     The counter reads its allowances as JSON,
///     and a path is put into one at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonText(value: string): string { return JSON.stringify(value); }
/// ```
fn json_text(text: &str) -> String {
    // What:     `String::from("\"")` makes an owned text that grows,
    //           starting with JSON's opening quote.
    //           `String` owns a growable UTF-8 buffer; its sibling `&str` only borrows one.
    // Why:      Escapes and the path are written into that buffer one piece at a time.
    // Gotcha:   Rust string literals escape backslashes, so `\"` here is one quote character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written: string = '"';
    // ```
    let mut written: String = String::from("\"");
    // What:     `text.chars()` walks the text's characters,
    //           each a Unicode scalar value, and the loop names it `character`.
    // Why:      Only characters that JSON escapes may be replaced; every other character passes through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) {
    // ```
    for character in text.chars() {
        // What:     `match` compares `character` against the patterns below,
        //           taking the first arm that fits.
        // Why:      Each character needs its own JSON escape, or no escape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (character) { ... }
        // ```
        match character {
            // What: `'\\'` is one backslash; `push_str("\\\\")` appends two into `written`.
            // Why: JSON writes one backslash as two.
            '\\' => written.push_str("\\\\"),
            // What: `'"'` is one double quote; `push_str("\\\"")` appends a backslash and a quote.
            // Why: JSON writes one double quote as backslash and quote.
            '"' => written.push_str("\\\""),
            // What: `'\n'` is one line feed; `push_str("\\n")` appends backslash and the letter n.
            // Why: A raw line feed may not stand inside a JSON string.
            '\n' => written.push_str("\\n"),
            // What: `'\r'` is one carriage return; `push_str("\\r")` appends backslash and the letter r.
            // Why: A raw carriage return may not stand inside a JSON string.
            '\r' => written.push_str("\\r"),
            // What: `'\t'` is one tab; `push_str("\\t")` appends backslash and the letter t.
            // Why: A raw tab may not stand inside a JSON string.
            '\t' => written.push_str("\\t"),
            // What:     `other` is any character not named above;
            //           `as u32` reads its Unicode number as an unsigned 32-bit integer.
            // Why:      Every other control character takes a `\u` escape with four hexadecimal digits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default:
            //   if (character.codePointAt(0)! < 0x20) written += `\\u${character.codePointAt(0)!.toString(16).padStart(4, '0')}`;
            // ```
            other if (other as u32) < 0x20 => {
                // `format!` builds the escape text; `push_str` appends it to `written`.
                written.push_str(&format!("\\u{:04x}", other as u32));
            }
            // What: `other` is any remaining character; `push(other)` appends it unchanged.
            // Why: JSON strings hold every other Unicode character as it stands.
            other => written.push(other),
        }
    }
    // What:     `push('"')` appends JSON's closing quote.
    // Why:      The opening quote needs its partner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // written += '"';
    // ```
    written.push('"');
    // What:     `return written;` hands the owned JSON string back to the caller.
    // Why:      The caller puts it into the allowance text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written;
    // ```
    return written;
}

/// What:
///     The text of the one `--allow` the counter is given:
///     a JSON object naming the target path,
///     allowing the looks it needs and no open or read.
/// Why:
///     The counter already allows one look at each file and folder;
///     the target file gets the canonicalizing look and the kernel's answer,
///     and its contents are never read,
///     so an open or read of it fails the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowance = JSON.stringify({ path: target, stats: LOOKS + STATFS, opens: 0, reads: 0, bytesRead: 0 });
/// ```
fn allowance_for_target(target: &Path) -> String {
    // What:     `target.display().to_string()` reads the path in the system's display form as owned text.
    // Why:      JSON holds text, and the display form outlives the borrow of the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathText: string = target;
    // ```
    let path_text: String = target.display().to_string();
    // What:     `json_text(&path_text)` quotes the text; `&` lends it without giving it away.
    // Why:      A path could hold a quote or backslash and break the JSON object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathJson: string = jsonText(pathText);
    // ```
    let path_json: String = json_text(&path_text);
    // What:     `+` adds the canonicalizing look to the kernel answer's calls.
    // Why:      The counter allows at most this many looks at the target path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowedStats: number = LOOKS_AT_THE_TARGET_WHEN_CANONICALIZING + STATFS_CALLS_FOR_ONE_KERNEL_ANSWER;
    // ```
    let allowed_stats: u32 =
        LOOKS_AT_THE_TARGET_WHEN_CANONICALIZING + STATFS_CALLS_FOR_ONE_KERNEL_ANSWER;
    // What:     `format!` fills the named pieces into the JSON object's text.
    // Why:      The counter reads it as one allowance; `0` opens, reads and bytes say the path is not opened or read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `{"path":${pathJson},"stats":${allowedStats},"opens":0,"reads":0,"bytesRead":0}`;
    // ```
    return format!(
        "{{\"path\":{path_json},\"stats\":{allowed_stats},\"opens\":0,\"reads\":0,\"bytesRead\":0}}",
    );
}

#[test]
fn one_plain_start_looks_at_the_path_once_reads_its_findmnt_once_and_starts_it_once()
-> io::Result<()> {
    // What:     `tempdir_in` makes an empty folder under the one given, removed when `scratch` goes out of use.
    // Why:      The test's counted folder, its working folder and its stand-in program live in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scratch = mkdtemp(join(process.env.CARGO_TARGET_TMPDIR, 'fs-id-question-'));
    // ```
    let scratch = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))?;
    // What:     `canonicalize` follows every link in a path, and `?` returns a failure at once.
    // Why:      The counter names files as the system does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = realpathSync(scratch.path);
    // ```
    let base = fs::canonicalize(scratch.path())?;
    // What:     `join("counted")` makes a path inside `base`; its sibling `counted` holds everything counted.
    // Why:      The working folder stays outside the counted folder,
    //           so work of the shell that starts the stand-in script is not counted as `fs-id`'s.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counted = join(base, 'counted');
    // ```
    let counted = base.join("counted");
    // What: `join("elsewhere")` makes the working folder beside the counted folder.
    // Why: The counter places relative paths under the folder the command starts in, and this one is not counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = join(base, 'elsewhere');
    // ```
    let elsewhere = base.join("elsewhere");
    // What: `join("work")` makes the folder that holds the one path asked about.
    // Why: The path is inside the counted folder, so its looks are counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = join(counted, 'work');
    // ```
    let work = counted.join("work");
    // What: `join("bin")` makes the folder that holds the stand-in `findmnt`.
    // Why: The stand-in is found first on the search path and is inside the counted folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bin = join(counted, 'bin');
    // ```
    let bin = counted.join("bin");
    // What:     `for folder in [...]` walks the three paths; `create_dir_all` makes each folder and missing parents.
    //           `&work` borrows a path without giving it away.
    // Why:      The fixture's folders exist before any file is written into them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of [work, bin, elsewhere]) mkdirSync(folder, { recursive: true });
    // ```
    for folder in [&work, &bin, &elsewhere] {
        fs::create_dir_all(folder)?;
    }
    // What: `join("asked")` makes the one file path `fs-id` is asked about.
    // Why: The counter needs a path inside the counted folder to look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(work, 'asked');
    // ```
    let target = work.join("asked");
    // What:     `fs::write` makes or replaces the file with the text given.
    // Why:      The target path exists; its contents are never read by the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(target, 'asked\n');
    // ```
    fs::write(&target, "asked\n")?;
    // What: `join("findmnt")` makes the stand-in program's path.
    // Why: The search path puts it before the system's own `findmnt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standIn = join(bin, 'findmnt');
    // ```
    let stand_in = bin.join("findmnt");
    // What:     `fs::write` writes the script's text into the file, and `?` returns any error.
    // Why:      The script is the one file `fs-id`'s started program reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(standIn, STAND_IN_FINDMNT_SCRIPT);
    // ```
    fs::write(&stand_in, STAND_IN_FINDMNT_SCRIPT)?;
    // What:     `fs::metadata` reads the file's permissions, and `permissions()` returns them as a value that can change.
    //           The sibling `fs::symlink_metadata` would not follow a link.
    // Why:      The script must be marked executable before the operating system starts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const permissions = statSync(standIn).mode;
    // ```
    let mut permissions = fs::metadata(&stand_in)?.permissions();
    // What:     `set_mode(0o755)` sets owner, group and others to read and execute, and the owner to write.
    // Why:      The operating system runs the stand-in script, and no other account may change it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // permissions |= 0o755;
    // ```
    permissions.set_mode(0o755);
    // What:     `fs::set_permissions` writes the changed permissions back to the file.
    // Why:      Without it the start of the stand-in fails with permission denied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(standIn, 0o755);
    // ```
    fs::set_permissions(&stand_in, permissions)?;
    // What:     `var_os` reads a variable as the system holds it; `unwrap_or_default` gives an empty one when unset.
    // Why:      `node`, `strace` and the stand-in are found on the search path the tests run with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = process.env.PATH ?? '';
    // ```
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    // What:     `vec![bin.clone()]` makes a growable list with the stand-in's folder first;
    //           `.clone()` copies the path because the list now owns it.
    // Why:      The stand-in `findmnt` must be found before the system's one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = [bin];
    // ```
    let mut folders = vec![bin.clone()];
    // What:     `split_paths` reads a search path as a list of folders, and `extend` adds each to `folders`.
    // Why:      The inherited folders stay behind the fixture's stand-in folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folders.push(...inherited.split(':'));
    // ```
    folders.extend(std::env::split_paths(&inherited));
    // What:     `join_paths` writes the list back as one search path;
    //           `map_err(io::Error::other)` turns its text error into an input/output error for `?`.
    // Why:      Both `node` and `strace` are found there, and the command gets it as `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = folders.join(':');
    // ```
    let search_path = std::env::join_paths(folders).map_err(io::Error::other)?;
    let mut counter = Command::new("node");
    // What:     `.arg` adds one argument and `.args` a list of them;
    //           each call gives the command back, so the calls chain.
    // Why:      The counter takes the folder to count, the file the job cannot do without, the program
    //           the command has to start, what the job needs beyond one look at each file, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', WHAT_IS_COUNTED, '--folder', counted, '--starts', 'findmnt', '--must-open', standIn, '--allow', allowance, '--', fsIdBinary, target];
    // ```
    counter
        .arg(COUNTER)
        .args(["--what", WHAT_IS_COUNTED, "--folder"])
        .arg(&counted)
        .args(["--starts", "findmnt", "--must-open"])
        .arg(&stand_in)
        .arg("--allow")
        .arg(allowance_for_target(&target))
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_fs-id"))
        .arg(&target)
        .env_clear()
        .env("PATH", search_path)
        .env("HOME", &elsewhere)
        .current_dir(&elsewhere);
    let output = counter.output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // What:     `from_utf8_lossy` reads the bytes as text, putting a replacement mark where they are not text.
    // Why:      The answer line is checked without needing the bytes to be valid text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = new TextDecoder().decode(output.stdout);
    // ```
    let stdout = String::from_utf8_lossy(&output.stdout);
    // What: `starts_with` checks the line begins with the escaped path and a tab, the first of four fields.
    // Why: The answer is about the one path given, not another.
    assert!(
        stdout.starts_with(&format!("{}\t", target.display())),
        "the record did not begin with the asked path: {stdout}"
    );
    // What: `contains` checks the third field says the identity lasts only until a reboot.
    // Why: The stand-in gave no UUID, so the runtime number is the expected answer.
    assert!(
        stdout.contains("\truntime\t"),
        "the record did not name a runtime identity: {stdout}"
    );
    return Ok(());
}
