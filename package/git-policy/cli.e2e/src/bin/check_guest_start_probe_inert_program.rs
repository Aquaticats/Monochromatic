//! What:
//! an inert stand-in for the guest programs the start-probe driver runs.
//! Why:
//! tests exercise real command construction and logs without a guest.

/// Import the filesystem calls the stand-in makes for its controls and traces.
///
/// What:
///     `std::fs` is Rust's filesystem module and `OpenOptions` opens the trace with create and append flags;
///     their sibling `fs::write` would overwrite the trace on every call.
/// Why:
///     the stand-in appends its trace lines,
///     reads its control files and writes archive files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    OpenOptions,
};
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with a byte sink's writing methods;
///     its sibling `BufWriter` would buffer the lines instead of writing each at once.
/// Why:
///     each traced invocation is written to the trace as one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(tracePath, `${line}\n`);
/// ```
use std::io::Write;
/// Import the `PermissionsExt` trait that sets a file mode from a number.
///
/// What:
///     `PermissionsExt` adds `from_mode` to a file's permissions on Unix;
///     its sibling the plain permissions type would take only the read-only flag.
/// Why:
///     a pulled or archived file gets mode `0o644` the way the captured cases show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, 0o644);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined control file paths the stand-in returns.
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
///     each handler answers a finished call as a program that exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(code);
/// ```
use std::process::exit;

/// The file name of one invocation word.
///
/// What:
///     takes the last path segment of the word,
///     or the whole word when it has none;
///     its sibling the standard library's file name would return nothing for a trailing slash.
/// Why:
///     the stand-in decides its role from the program name it was invoked under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function basename(value: string): string { return path.basename(value); }
/// ```
fn basename(value: &str) -> String {
    return Path::new(value)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_else(|| return value.to_owned());
}

/// Escape one word for the hand-built JSON trace line.
///
/// What:
///     escapes quotes,
///     backslashes,
///     newlines,
///     carriage returns,
///     tabs and control characters;
///     its sibling `serde_json` would pull the whole serializer into this inert stand-in.
/// Why:
///     the trace line is hand-built JSON and a word may carry any of these characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonEscape(text: string): string { return JSON.stringify(text).slice(1, -1); }
/// ```
fn json_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    return out;
}

/// Append one invocation line to the trace file.
///
/// What:
///     builds a JSON array of the program and its argument words and appends one line,
///     doing nothing when the trace variable is unset;
///     its sibling a typed writer would need the trace format's types.
/// Why:
///     the captured cases compare the exact program and argument arrays in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trace(program: string, args: string[]): void
/// ```
fn trace(
    program: &str,
    args: &[String],
) {
    let Some(path) = std::env::var_os("CHECK_GUEST_START_PROBE_TRACE") else {
        return;
    };
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let mut words: Vec<String> = vec![program.to_owned()];
    words.extend(args.iter().cloned());
    let encoded: Vec<String> = words
        .iter()
        .map(|word| return format!("\"{}\"", json_escape(word.as_str())))
        .collect();
    let _ = writeln!(file, "[{}]", encoded.join(","));
}

/// The controls folder this case keeps its scripted files in.
///
/// What:
///     reads the case's controls variable,
///     answering `.` when it is unset;
///     its sibling a fixed folder would let two cases read each other's controls.
/// Why:
///     every scripted answer the stand-in replays comes from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlsDir(): string { return process.env.CHECK_GUEST_START_PROBE_CONTROLS ?? '.'; }
/// ```
fn controls_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CHECK_GUEST_START_PROBE_CONTROLS") {
        return PathBuf::from(dir);
    }
    return PathBuf::from(".");
}

/// The path of one control file inside the controls folder.
///
/// What:
///     joins the controls folder with the file name;
///     its sibling a path relative to the working directory would miss the case folder.
/// Why:
///     each scripted answer and status is read from its own named control file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlPath(name: string): string { return join(controlsDir(), name); }
/// ```
fn control_path(name: &str) -> PathBuf {
    return controls_dir().join(name);
}

/// Read one control file as text,
/// absent when it stands nowhere.
///
/// What:
///     reads the named control file and answers nothing when the read fails;
///     its sibling a strict read would refuse every case that scripted no answer.
/// Why:
///     most answers are optional:
///     a case scripts only the controls it cares about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlText(name: string): string | undefined
/// ```
fn control_text(name: &str) -> Option<String> {
    return fs::read_to_string(control_path(name)).ok();
}

/// Read one control file as a status number,
/// with its fallback.
///
/// What:
///     parses the named control file's trimmed text as a number,
///     answering the fallback when the file is absent or not a number;
///     its sibling `control_text` alone would hand back text an exit cannot take.
/// Why:
///     each scripted answer may name the status its program exits with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlStatus(name: string, fallback: number): number
/// ```
fn control_status(
    name: &str,
    fallback: i32,
) -> i32 {
    let Some(text) = control_text(name) else {
        return fallback;
    };
    return text.trim().parse::<i32>().unwrap_or(fallback);
}

/// The last line of a control file's text.
///
/// What:
///     drops one trailing newline and answers the text after the last remaining newline;
///     its sibling the first line would answer the header instead of the result line.
/// Why:
///     a scripted output file's result is printed on its last line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastLine(text: string): string { return text.replace(/\n$/, '').split('\n').at(-1) ?? ''; }
/// ```
fn last_line(text: &str) -> String {
    let trimmed: &str = text.strip_suffix('\n').unwrap_or(text);
    return trimmed.rsplit('\n').next().unwrap_or("").to_owned();
}

/// Which test arm a scripted command text belongs to.
///
/// What:
///     looks for each arm's marker sentence in the command text and answers its arm name,
///     or `guest-other` when none matches;
///     its sibling a whole-text comparison would miss the marker inside a wrapper shell line.
/// Why:
///     a case scripts one answer per arm,
///     so the stand-in must tell the arms apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armName(script: string): string
/// ```
fn arm_name(script: &str) -> &'static str {
    if script.contains("GREEN done") {
        return "green";
    }
    if script.contains("NO-CONFIGURATION done") {
        return "no-configuration";
    }
    if script.contains("M1 key control done") {
        return "m1-key";
    }
    if script.contains("M1 read-write control done") {
        return "m1-read-write";
    }
    if script.contains("M2 controls done") {
        return "m2-controls";
    }
    if script.contains("M3 kill matrix done") {
        return "m3-kill";
    }
    if script.contains("M7 scan arms done") {
        return "m7-scan";
    }
    if script.contains("M9 fixture done") {
        return "m9-busy";
    }
    if script.contains("SKIP done") {
        return "gate-skip";
    }
    if script.contains("TIMING done") {
        return "timings";
    }
    if script.contains("BOOT-FIRST done") {
        return "timings-boot-first";
    }
    if script.contains("RED the arm did not meet") {
        return "red";
    }
    if script.contains("zpool create -f -o cachefile=none") {
        return "probe-dataset";
    }
    return "guest-other";
}

/// The status of the next scripted poll response in turn.
///
/// What:
///     reads the `poll-statuses` control file,
///     answering the shared fallback when absent,
///     and otherwise the status at the counter's index,
///     repeating the last when the list ends;
///     its sibling answering the first status would keep one poll from settling.
/// Why:
///     the settling tests script a poll that is nonzero at first and succeeds later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextPollStatus(): number
/// ```
fn next_poll_status() -> i32 {
    let Some(text) = control_text("poll-statuses") else {
        return control_status("true.status", 0);
    };
    if text.trim() == "all-nonzero" {
        return 1;
    }
    let statuses: Vec<i32> = text
        .lines()
        .filter(|line| return !line.trim().is_empty())
        .map(|line| return line.trim().parse::<i32>().unwrap_or(1))
        .collect();
    if statuses.is_empty() {
        return 0;
    }
    let count_path: PathBuf = control_path("poll-count");
    let index: usize = fs::read_to_string(count_path.as_path())
        .ok()
        .and_then(|value| return value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let _ = fs::write(count_path.as_path(), format!("{}\n", index + 1));
    let at: usize = if index < statuses.len() {
        index
    } else {
        statuses.len() - 1
    };
    return statuses[at];
}

/// Replay one `mvm` call from the controls folder's scripted answers.
///
/// What:
///     answers `push`,
///     `pull`,
///     `list` and `exec` from their control files,
///     ends quietly for any other subcommand,
///     and exits with the scripted status;
///     its sibling running a real `mvm` would need a guest this stand-in avoids.
/// Why:
///     the start-probe cases replay real `mvm` calls without starting a guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleMvm(args: string[]): void
/// ```
fn handle_mvm(args: &[String]) {
    let Some(at) = args.iter().position(|word| {
        return word == "push" || word == "pull" || word == "exec" || word == "list";
    }) else {
        exit(0);
    };
    let subcommand: &str = args[at].as_str();
    if subcommand == "push" {
        if let Some(output) = control_text("push.stdout") {
            print!("{output}");
        }
        exit(control_status("push.status", 0));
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
        let base: String = basename(source.as_str());
        let status: i32 = control_status(
            format!("pull-{base}.status").as_str(),
            control_status("pull.status", 0),
        );
        if status != 0 {
            exit(status);
        }
        let source_control: PathBuf = control_path(base.as_str());
        if !source_control.exists() {
            exit(1);
        }
        if fs::copy(source_control.as_path(), destination.as_str()).is_err() {
            exit(1);
        }
        let _ = fs::set_permissions(destination.as_str(), fs::Permissions::from_mode(0o644));
        exit(0);
    }
    let after: &[String] = match args[at..].iter().position(|word| return word == "--") {
        Some(position) => &args[at + position + 1..],
        None => exit(0),
    };
    if after.first().map(|word| return word.as_str()) == Some("systemctl") {
        if let Some(output) = control_text("reboot.stdout") {
            print!("{output}");
        }
        exit(control_status("reboot.status", 0));
    }
    if after.first().map(|word| return word.as_str()) == Some("true") {
        exit(next_poll_status());
    }
    let last: String = after.last().cloned().unwrap_or_default();
    if last.ends_with(".launch.sh") {
        let base: String = basename(last.as_str());
        let log: &str = base.strip_suffix(".launch.sh").unwrap_or(&base);
        exit(control_status(format!("{log}.launcher-status").as_str(), 0));
    }
    if after.iter().any(|word| return word == "tail")
        && after.iter().any(|word| return word == "--lines=1")
    {
        let base: String = basename(last.as_str());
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
        exit(control_status(format!("{base}.test").as_str(), 1));
    }
    if after.iter().any(|word| return word == "install")
        && after.iter().any(|word| return word == "--directory")
    {
        if let Some(output) = control_text("shared-folder.stdout") {
            print!("{output}");
        }
        exit(control_status("shared-folder.status", 0));
    }
    let script: String = after.join(" ");
    let category: &str = arm_name(script.as_str());
    if let Some(output) = control_text(format!("exec-{category}.stdout").as_str())
        .or_else(|| return control_text("exec.stdout"))
    {
        print!("{output}");
    }
    let status: i32 = control_status(
        format!("exec-{category}.status").as_str(),
        control_status("exec.status", 0),
    );
    exit(status);
}

/// Replay one `node` call from the controls folder's scripted answers.
///
/// What:
///     prints the scripted stdout and stderr of the step word the call names
///     and exits with its scripted status;
///     its sibling running real Node would need the runtime this stand-in avoids.
/// Why:
///     the start-probe recipe calls `node` and the cases compare its output and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleNode(args: string[]): void
/// ```
fn handle_node(args: &[String]) {
    let step: String = args.get(1).cloned().unwrap_or_default();
    if let Some(output) = control_text(format!("{step}.node-stdout").as_str()) {
        print!("{output}");
    }
    if let Some(text) = control_text(format!("{step}.node-stderr").as_str()) {
        eprint!("{text}");
    }
    exit(control_status(format!("{step}.node-status").as_str(), 0));
}

/// Replay one `tar` call from the controls folder's scripted answers.
///
/// What:
///     writes an inert archive file where the call's `--file` option names one,
///     prints scripted stdout and exits with the scripted status;
///     its sibling running real `tar` would read and write real archives.
/// Why:
///     the start-probe cases check the archive path and the status `tar` answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleTar(args: string[]): void
/// ```
fn handle_tar(args: &[String]) {
    if let Some(at) = args.iter().position(|word| return word == "--file")
        && let Some(path) = args.get(at + 1)
    {
        let _ = fs::write(path.as_str(), b"inert archive\n");
        let _ = fs::set_permissions(path.as_str(), fs::Permissions::from_mode(0o644));
    }
    if let Some(output) = control_text("tar.stdout") {
        print!("{output}");
    }
    exit(control_status("tar.status", 0));
}

/// Trace this call and replay the role the invoked program name gives.
///
/// What:
///     reads its own program name and argument words,
///     appends the trace line,
///     and dispatches to the `mvm`,
///     `node` or `tar` handler,
///     or answers the scripted `python3` status;
///     its sibling `std::process::exit` at the end would skip the trace flush.
/// Why:
///     each case installs this one program under the three names the driver calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void
/// ```
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let program: String = basename(
        args.first()
            .map(|value| return value.as_str())
            .unwrap_or(""),
    );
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
    if program == "tar" {
        handle_tar(rest);
    }
    if program == "python3" {
        exit(control_status("python3.status", 0));
    }
    exit(0);
}
