//! What:
//!  A native inert stand-in for the `mvm`,
//!  `node` and `tar` programs the adoption guest driver starts in tests.
//! Why:
//!  The tests exercise real command construction,
//!  logs and refusal paths without a guest,
//!  VM,
//!  container service,
//!  ZFS tool or network.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  A stand-in invocation word is named by its last component as Node spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path'; posix.basename(value);
/// ```
use monochromatic_fs_path::basename;
/// Import the filesystem module and the file open options the stand-in writes its trace with.
///
/// What:
///     `std::fs` is Rust's filesystem module,
///     and `OpenOptions` builds a file handle with chosen create and append flags;
///     its sibling `fs::write` would overwrite the trace on every call.
/// Why:
///     the stand-in appends one line per invocation to its trace file and reads its control files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    OpenOptions,
};
/// Import the `Write` trait that gives a file handle its `writeln!` method.
///
/// What:
///     `Write` is the trait with the writing methods of a byte sink;
///     its sibling `BufWriter` would buffer the lines instead of writing each at once.
/// Why:
///     each traced invocation is written to the log as one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(traceFile, `${line}\n`);
/// ```
use std::io::Write;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined control file path the stand-in returns.
/// Why:
///     the stand-in joins a controls folder with a file name and reads it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the function that ends the process with a status code.
///
/// What:
///     `exit` ends the whole process at once with the code it is given;
///     its sibling returning an `ExitCode` would only end the main function.
/// Why:
///     the stand-in answers a finished call as a program that exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(code);
/// ```
use std::process::exit;

/// Append one JSON-encoded invocation line to the trace file.
fn trace(
    program: &str,
    args: &[String],
) {
    let Some(path) = std::env::var_os("CHECK_GUEST_ADOPTION_TRACE") else {
        return;
    };
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let mut record: Vec<String> = vec![program.to_owned()];
    record.extend(args.iter().cloned());
    if let Ok(text) = serde_json::to_string(&record) {
        let _ = writeln!(file, "{text}");
    }
}

/// The control file path inside the disposable controls folder.
fn control_path(name: &str) -> PathBuf {
    let dir =
        std::env::var_os("CHECK_GUEST_ADOPTION_CONTROLS").unwrap_or_else(|| return ".".into());
    return Path::new(&dir).join(name);
}

/// Read one control file as text.
fn control_text(name: &str) -> Option<String> {
    return fs::read_to_string(control_path(name)).ok();
}

/// Read one control status file with a fallback.
fn control_status(
    name: &str,
    fallback: i32,
) -> i32 {
    let Some(text) = control_text(name) else {
        return fallback;
    };
    return text.trim().parse::<i32>().unwrap_or(fallback);
}

/// The last line of one text,
/// as `tail --lines=1` prints it.
fn last_line(text: &str) -> String {
    let trimmed: &str = text.strip_suffix('\n').unwrap_or(text);
    return trimmed.rsplit('\n').next().unwrap_or("").to_owned();
}

/// Which guest script control file one guest script reads.
fn guest_control_name(script: &str) -> &'static str {
    if script.contains("DELEGATION") {
        return "guest-delegation.log";
    }
    if script.contains("SNAPDIR") {
        return "guest-snapdir.log";
    }
    if script.contains(
        "findmnt --target /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities",
    ) {
        return "guest-store-dataset.log";
    }
    return "guest-other.log";
}

/// Handle one `mvm` invocation.
fn handle_mvm(args: &[String]) {
    let Some(at) = args.iter().position(|word| {
        return word == "push" || word == "pull" || word == "exec" || word == "list";
    }) else {
        exit(0);
    };
    let subcommand: &str = args[at].as_str();
    if subcommand == "push" {
        exit(0);
    }
    if subcommand == "list" {
        if let Some(output) = control_text("list.stdout") {
            print!("{output}");
        }
        exit(control_status("list.status", 0));
    }
    if subcommand == "pull" {
        let source: String = args.get(at + 2).cloned().unwrap_or_default();
        let destination: String = args.get(at + 3).cloned().unwrap_or_default();
        let base: String = basename(source.as_str()).to_owned();
        let status: i32 = control_status(&format!("{base}.status"), 0);
        if status != 0 {
            exit(status);
        }
        let source_control: PathBuf = control_path(&base);
        if !source_control.exists() {
            exit(1);
        }
        if fs::copy(&source_control, &destination).is_err() {
            exit(1);
        }
        exit(0);
    }
    let after: &[String] = match args[at..].iter().position(|word| return word == "--") {
        Some(position) => &args[at + position + 1..],
        None => exit(0),
    };
    let last: String = after.last().cloned().unwrap_or_default();
    if last.ends_with(".launch.sh") {
        let base: String = basename(last.as_str()).to_owned();
        let log: &str = base.strip_suffix(".launch.sh").unwrap_or(&base);
        exit(control_status(&format!("{log}.launcher-status"), 0));
    }
    if after.iter().any(|word| return word == "tail") {
        let base: String = basename(last.as_str()).to_owned();
        if let Some(text) = control_text(&base) {
            println!("{}", last_line(&text));
            exit(0);
        }
        exit(1);
    }
    if after.iter().any(|word| return word == "test")
        && after.iter().any(|word| return word == "-e")
    {
        let base: String = basename(last.as_str()).to_owned();
        exit(control_status(&format!("{base}.test"), 1));
    }
    if after.iter().any(|word| return word == "--directory")
        && after.iter().any(|word| return word == "install")
    {
        if let Some(output) = control_text("shared-folder.stdout") {
            print!("{output}");
        }
        exit(control_status("shared-folder.status", 0));
    }
    let control: &str = guest_control_name(&last);
    if let Some(output) = control_text(control) {
        print!("{output}");
    }
    let status: i32 = match control_text(&format!("{control}.exit")) {
        Some(text) => text.trim().parse::<i32>().unwrap_or(0),
        None => std::env::var("CHECK_GUEST_ADOPTION_EXEC_STATUS")
            .ok()
            .and_then(|value| return value.parse::<i32>().ok())
            .unwrap_or(0),
    };
    exit(status);
}

/// Handle one `node` recipe invocation.
fn handle_node(args: &[String]) {
    let step: String = args.get(1).cloned().unwrap_or_default();
    if let Some(output) = control_text(&format!("{step}.node-stdout")) {
        print!("{output}");
    }
    if let Some(text) = control_text(&format!("{step}.node-stderr")) {
        eprint!("{text}");
    }
    exit(control_status(&format!("{step}.node-status"), 0));
}

/// Run the invoked inert program.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let program: String = basename(
        args.first()
            .map(|value| return value.as_str())
            .unwrap_or(""),
    )
    .to_owned();
    let rest: &[String] = if args.is_empty() {
        &args[..]
    } else {
        &args[1..]
    };
    trace(program.as_str(), rest);
    if program == "mvm" {
        handle_mvm(rest);
    }
    if program == "node" {
        handle_node(rest);
    }
    exit(0);
}
