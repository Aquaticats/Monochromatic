//! What:
//!  One timed reading of one arm on one dataset:
//!  it writes four kibibytes to a new file in a folder,
//!  syncs that file when told `sync`,
//!  closes it and removes it.
//! Why:
//!  The disk half of the search for how many agents this machine carries is this measurement,
//!  and nothing in this repository took it
//!  (`doc/handover/agents-at-once-on-this-machine.md`,
//!  "What counts as the ceiling").
//! Gotcha:
//!  It is Rust and not Node because every user unit on this host inherits `NODE_OPTIONS=--permission-audit`,
//!  and Node 26.13.1 then refuses every form of syncing
//!  (`doc/research/node-permission-default-with-npm.md`,
//!  "Keeping durability under the default").
//!  One file,
//!  no dependencies,
//!  built with `rustc --edition 2024 -C opt-level=3`,
//!  which is the shape the owner asked for on 2026-11-18.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node main.ts <folder> <sync|no-sync>: writes 4096 bytes, fsyncs on 'sync', unlinks, exits 0
//! const bytes = Buffer.alloc(4096, 0x78); const fd = openSync(name, 'wx');
//! writeSync(fd, bytes); if (arm === 'sync') fsyncSync(fd); closeSync(fd); unlinkSync(name);
//! ```

/// What:
///  One `use` imports every standard item this file needs:
///  `env` holds the program's words
///  (its sibling `env::args_os` takes bytes),
///  `fs::File` is the handle to one open file
///  (beside `OpenOptions` and the free `fs::write`),
///  `io::Write` is the interface that gives `File` its `write_all`,
///  close to a TS interface,
///  `path::Path` and `path::PathBuf` are a borrowed path and an owned one,
///  `process::ExitCode` is what `main` returns,
///  and `time::SystemTime` with `time::UNIX_EPOCH` is the wall clock.
/// Why:
///  The program needs the handle,
///  the path,
///  the clock and its own exit status,
///  and nothing outside the standard library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { argv } from 'node:process';
/// import { closeSync, fsyncSync, openSync, unlinkSync, writeSync } from 'node:fs';
/// ```
use std::{
    env,
    fs::{
        File,
        remove_file,
    },
    io::Write,
    path::{
        Path,
        PathBuf,
    },
    process::ExitCode,
    time::{
        SystemTime,
        UNIX_EPOCH,
    },
};

/// What:
///  `BYTES_WRITTEN` is four kibibytes as a `usize`,
///  the unsigned integer wide enough to index any byte of memory here.
///  Its siblings `u32`,
///  `u64` and `i32` are not what `write_all` and slice lengths take,
///  so this choice leaves no cast in the code.
/// Why:
///  The criterion names 4 KiB exactly
///  (`doc/handover/agents-at-once-on-this-machine.md:307`),
///  and another size would measure another question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTES_WRITTEN = 4096;
/// ```
const BYTES_WRITTEN: usize = 4096;

/// What:
///  `SYNC_ARM` is the word that picks the measured arm.
///  `&str` is borrowed text living as long as the program,
///  where its sibling `String` is an owned buffer,
///  and `&str` is picked because the word is fixed at compile time.
/// Why:
///  The caller's word is compared with it and the reading prints it,
///  so the word is spelled once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYNC_ARM = 'sync';
/// ```
const SYNC_ARM: &str = "sync";

/// What:
///  `NO_SYNC_ARM` is the word that picks the control arm:
///  the same write with no sync,
///  and the same `&str` choice as the word above,
///  for the same reason.
/// Why:
///  A control must be a word a caller can type,
///  so the loop times it with the same tool on the same dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_SYNC_ARM = 'no-sync';
/// ```
const NO_SYNC_ARM: &str = "no-sync";

/// What:
///  `FILE_NAME` is the stem of every file this program makes.
/// Why:
///  A reader who finds one knows which program left it,
///  and the page names the snapshot-free dataset's file by this stem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_NAME = 'disk-ceiling-probe-file';
/// ```
const FILE_NAME: &str = "disk-ceiling-probe-file";

/// What:
///  `USAGE_STATUS` is the exit status for a call this program cannot use,
///  as a `u8`,
///  the width an exit status has.
/// Why:
///  A mistyped arm must not be read as a fast sync,
///  so its status differs from a disk error's and from zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE_STATUS = 2;
/// ```
const USAGE_STATUS: u8 = 2;

/// What:
///  `FAILURE_STATUS` is the exit status for a disk error:
///  a folder that cannot be written,
///  or a sync the kernel refused.
/// Why:
///  A reading on a disk that refused the write is no reading at all,
///  and hyperfine must be able to see that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILURE_STATUS = 1;
/// ```
const FAILURE_STATUS: u8 = 1;

/// What:
///  `main` is the entry point the operating system calls,
///  and the `ExitCode` it returns becomes this process's exit status.
///  Its sibling shape,
///  a `main` returning nothing,
///  always answers 0 and so could not report a refused call.
/// Why:
///  The loop and hyperfine read that status to tell a measurement from a failed run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number
/// ```
fn main() -> ExitCode {
    // What:
    //  `words` holds every word after the program's own path,
    //  read from `env::args` and collected into a `Vec`,
    //  a growable list that owns its items
    //  (`&[T]` borrows and `[T; N]` is fixed length).
    //  `.collect()` gathers an iterator into the type the binding names.
    // Why:
    //  The folder and the arm are read once,
    //  so a mistyped call is refused before any file is touched.
    // Gotcha:
    //  `.skip(1)` drops the program's own path,
    //  as `argv.slice(2)` drops it in Node;
    //  without it the path would be read as the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = argv.slice(2);
    // ```
    let words: Vec<String> = env::args().skip(1).collect();

    // What:
    //  `words.len() != 2` requires a folder and an arm and nothing else,
    //  `.len()` being the number of items.
    // Why:
    //  A call missing either can take no reading,
    //  and guessing would measure the wrong thing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (words.length !== 2) { ... }
    // ```
    if words.len() != 2 {
        // What:
        //  `return refuse();` ends `main` with whatever `refuse` answers,
        //  which is the usage line and the status for an unusable call.
        // Why:
        //  Both ways to mistype a call go through one function,
        //  so the two cannot drift apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return refuse();
        // ```
        return refuse();
    }

    // What:
    //  `folder` is the dataset's path,
    //  built from the first word:
    //  `&words[0]` lends that element instead of moving it out of the list,
    //  and `PathBuf::from` turns borrowed text into an owned path.
    // Why:
    //  The caller names the folder,
    //  so one program measures either dataset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = words[0];
    // ```
    let folder = PathBuf::from(&words[0]);

    // What:
    //  `syncs` is read out of the second word:
    //  `as_str()` borrows it as `&str`,
    //  and `match` picks the first pattern that fits,
    //  demanding that every outcome be answered.
    // Why:
    //  Both legal words and the refusal live in one place,
    //  beside the constants they come from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const syncs = words[1] === SYNC_ARM ? true : words[1] === NO_SYNC_ARM ? false : refuse();
    // ```
    let syncs = match words[1].as_str() {
        // What:
        //  A pattern holding a constant's own value,
        //  answered with `true`;
        //  with no `;` it is the `match`'s value.
        // Why:
        //  This run must sync,
        //  which is the arm the criterion measures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // (the measured arm)
        // ```
        SYNC_ARM => true,
        // What:
        //  The same shape for the control arm,
        //  answered with `false`,
        //  and with no `;` so it is the `match`'s value.
        // Why:
        //  This run must not sync,
        //  so the sync's cost is the only difference between the two arms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // (the control arm)
        // ```
        NO_SYNC_ARM => false,
        // What:
        //  Any other word ends `main` with the usage line and status 2.
        //  `_` is the pattern for a value it does not name.
        // Why:
        //  A misspelled arm must not be guessed as either arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return refuse();
        // ```
        _ => return refuse(),
    };

    // What:
    //  `take_reading` takes the reading,
    //  and this `match` turns what it answers into the exit status.
    //  `Result<(), String>` is "the unit value,
    //  or the text of what failed";
    //  its sibling `Option<T>` says only that there is nothing,
    //  never why,
    //  so `Result` is picked.
    // Why:
    //  A reading and a failed run must not look alike to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { takeReading(folder, syncs); return 0; } catch (error) { return 1; }
    // ```
    match take_reading(&folder, syncs) {
        // What:
        //  The success member holds the unit value `()`,
        //  Rust's "no data" type,
        //  and with no `;` this block's value is status 0.
        // Why:
        //  A reading was taken,
        //  so the caller must read this run as a measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        Ok(()) => ExitCode::SUCCESS,
        // What:
        //  The failure member binds the line,
        //  which the block prints to standard error before answering status 1.
        // Why:
        //  The line names the folder and the kernel's words,
        //  so a failed round says which dataset broke.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(line); return FAILURE_STATUS;
        // ```
        Err(line) => {
            eprintln!("{line}",);
            ExitCode::from(FAILURE_STATUS)
        }
    }
}

/// What:
///  `refuse` prints the usage line to standard error,
///  then answers the status for a call this program cannot use.
///  `eprintln!` is the macro that writes one line there,
///  the `!` marking a macro,
///  code the compiler expands,
///  where its sibling `println!` writes to standard output.
/// Why:
///  Both refusals print the same line and answer the same status,
///  so one function holds them.
/// Gotcha:
///  `!` here is not negation,
///  and TS has no macros at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(): number { console.error(usage); return USAGE_STATUS; }
/// ```
fn refuse() -> ExitCode {
    // What:
    //  The usage line,
    //  where `{SYNC_ARM}` inside the template is a named place Rust fills from the constant in scope,
    //  and TS would write `${SYNC_ARM}`.
    // Why:
    //  A session that mistyped the start line reads the two words it may use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(`usage: <this program> <folder> <${SYNC_ARM}|${NO_SYNC_ARM}>`);
    // ```
    eprintln!("usage: <this program> <folder> <{SYNC_ARM}|{NO_SYNC_ARM}>",);

    // What:
    //  `ExitCode::from` converts a `u8` into the status value,
    //  which with no `;` is this function's value.
    // Why:
    //  Status 2 says no file was written and no reading was taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return USAGE_STATUS;
    // ```
    ExitCode::from(USAGE_STATUS)
}

/// What:
///  `take_reading` makes a new file in the folder,
///  writes 4096 bytes,
///  syncs when `syncs` says so,
///  closes the file and removes it.
///  `&Path` borrows the folder and gives it back,
///  and `String` owns the failure text,
///  where `&str` could not outlive the call.
/// Why:
///  One function holds the whole sequence,
///  so both arms run exactly the same calls but for the sync.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeReading(folder: string, syncs: boolean): void  // throws on a disk error
/// ```
fn take_reading(
    folder: &Path,
    syncs: bool,
) -> Result<(), String> {
    // What:
    //  The path of this run's own file,
    //  built from the stem,
    //  the process number and the wall clock's nanoseconds,
    //  then placed under the folder by `join`.
    //  `duration_since(UNIX_EPOCH)` answers a `Result`,
    //  and `unwrap_or_default()` answers zero for a clock that stands before 1970,
    //  while `as_nanos` answers a `u128`,
    //  which no clock reading can overflow.
    // Why:
    //  Two runs never share a name,
    //  so the creation below cannot collide with a file another run made.
    // Gotcha:
    //  `unwrap_or_default()` drops the error it replaces,
    //  which is intended here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(folder, `${FILE_NAME}-${process.pid}-${nanos}`);
    // ```
    let path = folder.join(format!(
        "{FILE_NAME}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH,)
            .unwrap_or_default()
            .as_nanos(),
    ));

    // What:
    //  `File::create_new` creates the file and fails when one of that name exists,
    //  `&path` lending the path read-only.
    //  Its sibling `File::create` would write over an existing file,
    //  so `create_new` is picked:
    //  a reading is of a file this run made.
    //  `.map_err` turns the operating system's error into this function's line,
    //  and the `?` after it returns that line from this function when anything failed.
    // Why:
    //  The measured work starts at this line,
    //  so a folder that cannot hold a file fails before any sync.
    // Gotcha:
    //  `?` is not "ignore";
    //  it returns early with the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file = createNew(path);  // throws when the folder refuses
    // ```
    let mut file = File::create_new(&path).map_err(|error| failure_line(&path, &error))?;

    // What:
    //  The four kibibytes,
    //  as a fixed-length array of one repeated byte:
    //  `b'x'` is a byte literal,
    //  and the `;` inside the brackets means "repeat this value this many times".
    //  `[T; N]` is the fixed-length array,
    //  where its sibling `Vec<T>` grows,
    //  picked because the length is a constant and nothing is allocated inside a measurement.
    // Why:
    //  The payload is made once,
    //  before the file work starts.
    // Gotcha:
    //  The brackets are not a TS array literal with a separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.alloc(BYTES_WRITTEN, 0x78);
    // ```
    let bytes = [b'x'; BYTES_WRITTEN];

    // What:
    //  `write_all` writes every byte,
    //  `&bytes` lending the array.
    //  It keeps writing until nothing is left,
    //  where `write` may write only part,
    //  so `write_all` is picked:
    //  a partial write would measure fewer than 4 KiB.
    // Why:
    //  These are the bytes the criterion names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeSync(fd, bytes);
    // ```
    file.write_all(&bytes)
        .map_err(|error| failure_line(&path, &error))?;

    // What:
    //  The sync runs on the measured arm only.
    // Why:
    //  The sync is the one difference between the measurement and its control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (syncs) { ... }
    // ```
    if syncs {
        // What:
        //  `sync_all` flushes the file's bytes and its metadata,
        //  then waits until the storage says they are durable.
        //  Its sibling `sync_data` skips the metadata,
        //  and `sync_all` is picked because the page's record says the probe syncs with it.
        // Why:
        //  This is the call the criterion is about,
        //  and the call this host's Node refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fsyncSync(fd);
        // ```
        file.sync_all()
            .map_err(|error| failure_line(&path, &error))?;
    }

    // What:
    //  `drop` closes the file at this line,
    //  by handing the value to the function that runs its destructor;
    //  Rust closes a file when its value goes out of scope.
    //  `drop` is picked so the close happens outside the sync and before the removal.
    // Why:
    //  The page's record says each run closes its file and then removes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // closeSync(fd);
    // ```
    drop(file);

    // What:
    //  `remove_file` deletes this run's file,
    //  so a hold of thousands of rounds leaves nothing behind.
    // Why:
    //  The probe runs once a minute for hours,
    //  in two datasets of the pool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(path);
    // ```
    remove_file(&path).map_err(|error| failure_line(&path, &error))?;

    // What:
    //  The success member of `Result`,
    //  wrapping the unit value,
    //  and with no `;` it is this function's value.
    // Why:
    //  The caller learns the whole sequence finished,
    //  which is what becomes status 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    Ok(())
}

/// What:
///  `failure_line` builds the one line a disk error is reported with:
///  the path and the kernel's own words.
///  `&std::io::Error` borrows the error,
///  and `String` owns the message this call builds.
/// Why:
///  A round that fails while a real hold runs must say which dataset's folder broke,
///  in the kernel's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureLine(path: string, error: Error): string
/// ```
fn failure_line(
    path: &Path,
    error: &std::io::Error,
) -> String {
    // What:
    //  The message joins the path and the error's own text.
    //  `display()` is the lossy text of a path,
    //  because a path is bytes and not necessarily text,
    //  and `{error}` in the template calls the error's own text.
    //  No `;`, so it is the return value.
    // Why:
    //  One log line names both the folder and the reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${path}: ${error.message}`;
    // ```
    format!("{}: {error}", path.display(),)
}
