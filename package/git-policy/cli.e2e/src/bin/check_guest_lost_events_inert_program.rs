//! What:
//!  A native inert stand-in for the `mvm`,
//!  `node`,
//!  `tar` and extracted test program the lost-event guest driver starts in tests.
//! Why:
//!  The tests exercise real command construction,
//!  logs and refusal paths without a guest,
//!  VM,
//!  container service,
//!  ZFS tool or network.

/// Import the filesystem module the stand-in reads and writes its state with.
///
/// What:
///     `std::fs` is Rust's filesystem module;
///     its sibling `std::io` holds streams rather than files.
/// Why:
///     the stand-in reads its control files and writes markers and state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with a byte sink's writing methods;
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

/// The file name of one invocation word.
fn basename(value: &str) -> String {
    return Path::new(value)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_else(|| return value.to_owned());
}

/// Append one JSON-encoded invocation line to the trace file.
fn trace(args: &[String]) {
    let Some(path) = std::env::var_os("CHECK_GUEST_LOST_EVENTS_TRACE") else {
        return;
    };
    let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    if let Ok(text) = serde_json::to_string(args) {
        let _ = writeln!(file, "{text}");
    }
}

/// The control file path inside the disposable controls folder.
fn control_path(name: &str) -> PathBuf {
    let directory =
        std::env::var_os("CHECK_GUEST_LOST_EVENTS_CONTROLS").unwrap_or_else(|| return ".".into());
    return Path::new(&directory).join(name);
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

/// Print the stdout and stderr control text of one prefix.
fn print_controls(prefix: &str) {
    if let Some(text) = control_text(&format!("{prefix}.stdout")) {
        print!("{text}");
    }
    if let Some(text) = control_text(&format!("{prefix}.stderr")) {
        eprint!("{text}");
    }
}

/// The last line of one text,
/// as `tail --lines=1` prints it.
fn last_line(text: &str) -> String {
    let trimmed = text.strip_suffix('\n').unwrap_or(text);
    return trimmed.rsplit('\n').next().unwrap_or("").to_owned();
}

/// Handle one invocation of the extracted native test binary.
fn handle_binary_list() {
    print_controls("binary-list");
    exit(control_status("binary-list.status", 0));
}

/// Handle one `node` recipe invocation.
fn handle_node(rest: &[String]) {
    let step = rest.get(1).cloned().unwrap_or_default();
    if let Some(text) = control_text(&format!("{step}.node-stdout")) {
        print!("{text}");
    }
    if let Some(text) = control_text(&format!("{step}.node-stderr")) {
        eprint!("{text}");
    }
    exit(control_status(&format!("{step}.node-status"), 0));
}

/// Handle one `tar` listing or extraction invocation.
fn handle_tar(rest: &[String]) {
    if rest.iter().any(|word| return word == "--list") {
        print_controls("tar.list");
        exit(control_status("tar.list.status", 0));
    }
    if rest.iter().any(|word| return word == "--extract") {
        let status: i32 = control_status("tar.extract.status", 0);
        if status != 0 {
            print_controls("tar.extract");
            exit(status);
        }
        let directory: String = rest
            .iter()
            .position(|word| return word == "--directory")
            .and_then(|at| return rest.get(at + 1))
            .cloned()
            .unwrap_or_default();
        let member: String = rest
            .iter()
            .position(|word| return word == "--")
            .and_then(|at| return rest.get(at + 1))
            .cloned()
            .unwrap_or_default();
        let destination = Path::new(&directory).join(member.as_str());
        if let Some(parent) = destination.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let kind: String =
            control_text("tar.extract.kind").unwrap_or_else(|| return String::from("file"));
        match kind.trim() {
            "directory" => {
                let _ = fs::create_dir_all(destination.as_path());
            }
            "missing" => {}
            _ => {
                if destination.exists() {
                    let _ = fs::remove_file(destination.as_path());
                }
                if fs::copy("/proc/self/exe", destination.as_path()).is_err() {
                    exit(1);
                }
            }
        }
        print_controls("tar.extract");
        exit(0);
    }
    print_controls("tar");
    exit(control_status("tar.status", 0));
}

/// Handle one `mvm` invocation.
fn handle_mvm(rest: &[String]) {
    let Some(at) = rest.iter().position(|word| {
        return word == "push" || word == "pull" || word == "exec" || word == "list";
    }) else {
        exit(0);
    };
    let subcommand: &str = rest[at].as_str();
    if subcommand == "list" {
        print_controls("list");
        exit(control_status("list.status", 0));
    }
    if subcommand == "push" {
        print_controls("push");
        exit(control_status("push.status", 0));
    }
    if subcommand == "pull" {
        let source: String = rest.get(at + 2).cloned().unwrap_or_default();
        let destination: String = rest.get(at + 3).cloned().unwrap_or_default();
        let base: String = basename(source.as_str());
        let status: i32 = control_status(&format!("{base}.status"), 0);
        if status != 0 {
            print_controls("pull");
            exit(status);
        }
        let source_control: PathBuf = control_path(base.as_str());
        if !source_control.exists() {
            exit(1);
        }
        if fs::copy(source_control.as_path(), Path::new(destination.as_str())).is_err() {
            exit(1);
        }
        print_controls("pull");
        exit(0);
    }
    let Some(separator) = rest[at..].iter().position(|word| return word == "--") else {
        exit(0);
    };
    let after: &[String] = &rest[at + separator + 1..];
    let last: String = after.last().cloned().unwrap_or_default();
    if after.iter().any(|word| return word == "tail") {
        let base: String = basename(last.as_str());
        if let Some(text) = control_text(&format!("{base}.tail")) {
            println!("{}", last_line(text.as_str()));
            exit(0);
        }
        if let Some(text) = control_text(base.as_str()) {
            println!("{}", last_line(text.as_str()));
            exit(0);
        }
        exit(1);
    }
    if after.iter().any(|word| return word == "test")
        && after.iter().any(|word| return word == "-e")
    {
        let base: String = basename(last.as_str());
        exit(control_status(&format!("{base}.test"), 1));
    }
    if after.iter().any(|word| return word == "install")
        && after.iter().any(|word| return word == "--directory")
    {
        print_controls("shared-folder");
        exit(control_status("shared-folder.status", 0));
    }
    if last.ends_with(".launch.sh") {
        let base: String = basename(last.as_str());
        let log: &str = base.strip_suffix(".launch.sh").unwrap_or(base.as_str());
        print_controls(&format!("{log}.launcher"));
        exit(control_status(&format!("{log}.launcher-status"), 0));
    }
    let control: &str = if last.contains("sha256sum --check") {
        "install-zed-test.log"
    } else if last.contains("--exact zfs_lost_event_triggers_guest::zfs_lost_event_triggers_guest")
    {
        "lost-event-judge.log"
    } else if last.contains("zpool create zfsr9") {
        "lost-event-arm.log"
    } else {
        "guest-other.log"
    };
    if let Some(text) = control_text(control) {
        print!("{text}");
    }
    if let Some(text) = control_text(&format!("{control}.stderr")) {
        eprint!("{text}");
    }
    exit(control_status(&format!("{control}.exit"), 0));
}

/// Run the invoked inert program.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    trace(args.as_slice());
    let program: String = basename(args.first().map(|word| return word.as_str()).unwrap_or(""));
    let rest: &[String] = if args.is_empty() {
        &args[..]
    } else {
        &args[1..]
    };
    if program.starts_with("native_binary-") {
        handle_binary_list();
    }
    if program == "node" {
        handle_node(rest);
    }
    if program == "tar" {
        handle_tar(rest);
    }
    if program == "mvm" {
        handle_mvm(rest);
    }
    print_controls(program.as_str());
    exit(control_status(&format!("{program}.status"), 0));
}
