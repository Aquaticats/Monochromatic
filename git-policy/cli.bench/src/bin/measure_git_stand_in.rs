//! What:
//!  Native stand-in programs for the latency benchmark's Rust controls.
//! Why:
//!  the controls need a service,
//!  wrapper,
//!  strace and scratch writer without Node or shell fixture programs.
//!  This binary is test support only and is not a released benchmark entry point.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stand-in programs written under the fixture root
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `Read` and `Write` read the holder's stdin and write stand-in diagnostics.
/// Why:
///  the writer ends when its parent closes stdin and the service logs one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.on('end', () => process.exit(0)); process.stderr.write('...');
/// ```
use std::io::{
    Read,
    Write,
};
/// What:
///  `Path` reads the invoked program name from the command line.
/// Why:
///  symlink names select the failing service and the wrapped git behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use std::path::Path;
/// What:
///  `AtomicBool`,
///  `Ordering` and `Arc` signal the holder to end when stdin closes.
/// Why:
///  a child with no signal handler ends through its input pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', () => process.exit(0));
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// What:
///  `Duration` and `Instant` bound the holder's own writes.
/// Why:
///  a writer whose parent vanished ends itself at its hold limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(() => process.exit(2), holdMilliseconds);
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  `SERVICE_WORDS` names the wrapper's service mode words.
/// Why:
///  the stand-in recognizes the exact service invocation the benchmark starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_WORDS = ['monochromatic-git-policy-cli', 'service', 'run'];
/// ```
const SERVICE_WORDS: [&str; 3] = ["monochromatic-git-policy-cli", "service", "run"];

/// What:
///  `STATUS_WORDS` names the wrapper's service status question.
/// Why:
///  the stand-in answers the reachability check like the wrapped executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_WORDS = ['monochromatic-git-policy-cli', 'service', 'status'];
/// ```
const STATUS_WORDS: [&str; 3] = ["monochromatic-git-policy-cli", "service", "status"];

/// What:
///  Return the invoked file name of the program.
/// Why:
///  a symlink named `failing-service` or `strace` selects that stand-in behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// basename(process.argv[1] ?? '')
/// ```
fn invoked_name() -> String {
    // What: Read the executable argument as an owned path.
    // Why:  the helper needs only its final segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = process.argv[1] ?? '';
    // ```
    let first: Option<std::ffi::OsString> = std::env::args_os().next();
    return match first {
        Some(path) => Path::new(path.as_os_str())
            .file_name()
            .map(|name| {
                return name.to_string_lossy().into_owned();
            })
            .unwrap_or_default(),
        None => String::new(),
    };
}

/// What:
///  Start at `index` and compare a fixed word list prefix.
/// Why:
///  service and status modes depend on the leading wrapper words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// words.every((word, at) => args[at] === word)
/// ```
fn starts_with_words(
    arguments: &[String],
    words: &[&str],
) -> bool {
    if arguments.len() < words.len() {
        return false;
    }
    for (index, word) in words.iter().enumerate() {
        if arguments[index].as_str() != *word {
            return false;
        }
    }
    return true;
}

/// What:
///  Serve one fake commit service by recording its arguments and listening on `--path`.
/// Why:
///  the service cases observe the exact arguments and socket acceptance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(socket + '.arguments', JSON.stringify(args)); createServer().listen(socket);
/// ```
fn service_mode(arguments: &[String]) -> ! {
    // What: Find the socket path after `--path`.
    // Why:  the service binds and records beside the socket it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const socket = arguments[arguments.indexOf('--path') + 1];
    // ```
    let mut socket_path: Option<String> = None;
    let mut index: usize = 0;
    while index < arguments.len() {
        if arguments[index].as_str() == "--path" {
            socket_path = arguments.get(index + 1).cloned();
            break;
        }
        index += 1;
    }
    let Some(socket) = socket_path else {
        std::process::exit(3);
    };
    // What: Record the service argument array next to its socket.
    // Why:  the controls compare the exact service words and options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(socket + '.arguments', JSON.stringify(arguments));
    // ```
    let recorded_arguments = serde_json::to_string(&arguments.to_vec()).unwrap_or_default();
    let _written = std::fs::write(format!("{socket}.arguments"), recorded_arguments);
    // What: Write one landing line to standard error.
    // Why:
    //  the program's evidence reads the service log's answered lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stderr.write('answered request=service-stand-in\n');
    // ```
    let _logged = std::io::stderr().write_all(b"answered request=service-stand-in\n");
    // What: Bind the socket and accept connections forever.
    // Why:  the benchmark waits for a successful connection and stops the process later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // createServer().listen(socket); setInterval(() => {}, 1000);
    // ```
    let listener = match std::os::unix::net::UnixListener::bind(socket.as_str()) {
        Ok(bound) => bound,
        Err(_) => std::process::exit(4),
    };
    loop {
        match listener.accept() {
            Ok((_stream, _address)) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// What:
///  Answer the service status question from files in the sample home.
/// Why:
///  controls set status,
///  stderr or a signal ending and compare the wrapper failure text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env.XDG_RUNTIME_DIR) process.exit(98); process.stderr.write(stderr); process.exit(status);
/// ```
fn status_mode() -> ! {
    // What: Read the sample home directory from the environment.
    // Why:  the status files live beside the fixture's home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = process.env.HOME;
    // ```
    let home: std::path::PathBuf = match std::env::var_os("HOME") {
        Some(value) => std::path::PathBuf::from(value),
        None => std::process::exit(97),
    };
    // What: Read the optional status and stderr fixture files.
    // Why:  an absent status file means the wrapper reports success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statusText = readFileSync(join(home, 'status'), 'utf8').trim();
    // ```
    let status_text: String = match std::fs::read_to_string(home.join("status")) {
        Ok(text) => text.trim().to_string(),
        Err(_) => String::from("0"),
    };
    let stderr_text: String = std::fs::read_to_string(home.join("stderr")).unwrap_or_default();
    let _written = std::io::stderr().write_all(stderr_text.as_bytes());
    if status_text.as_str() == "signal" {
        // What: End this process by SIGTERM.
        // Why:  the wrapper answer then has no exit status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(process.pid, 'SIGTERM');
        // ```
        if let Some(pid) = rustix::process::Pid::from_raw(std::process::id() as i32) {
            let _sent = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
        }
        std::thread::sleep(Duration::from_secs(5));
        std::process::exit(143);
    }
    if status_text.as_str() == "0" && std::env::var_os("XDG_RUNTIME_DIR").is_none() {
        // What: Exit 98 when no runtime directory reached the wrapped command.
        // Why:  the wrapper requires the run's runtime directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!process.env.XDG_RUNTIME_DIR) process.exit(98);
        // ```
        std::process::exit(98);
    }
    // What: Exit with the configured status code.
    // Why:  the control compares that exact code and stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(Number(status));
    // ```
    match status_text.parse::<i32>() {
        Ok(code) => std::process::exit(code),
        Err(_) => std::process::exit(1),
    }
}

/// What:
///  Answer one wrapped `git` call as the benchmark's captured stand-in.
/// Why:
///  the measure controls observe event order,
///  failures and commit timing lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(log, ['git', ...args].join('|') + '|runtime=' + (runtime ? 'set' : 'unset') + '\n');
/// ```
fn git_mode(arguments: &[String]) -> ! {
    // What: Read the sample home directory and whether a runtime directory is set.
    // Why:  the log and its configuration live under the sample home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = process.env.HOME; const runtime = process.env.XDG_RUNTIME_DIR ? 'set' : 'unset';
    // ```
    let home: std::path::PathBuf = match std::env::var_os("HOME") {
        Some(value) => std::path::PathBuf::from(value),
        None => std::process::exit(97),
    };
    // What: Build the invocation log line in the reference format.
    // Why:  the measure corpus compares the exact event order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = ['git', ...args].join('|') + '|runtime=' + runtime + '\n';
    // ```
    let runtime_word: &str = if std::env::var_os("XDG_RUNTIME_DIR").is_some() {
        "set"
    } else {
        "unset"
    };
    let mut fields: Vec<String> = vec![String::from("git")];
    fields.extend(arguments.iter().cloned());
    let line: String = format!("{}|runtime={runtime_word}\n", fields.join("|"));
    // What: Append the invocation line to the home log file.
    // Why:  the measure cases compare the recorded event sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(join(home, 'git-stand-in.log'), line);
    // ```
    if let Ok(mut log) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("git-stand-in.log"))
    {
        let _written = log.write_all(line.as_bytes());
    }
    // What: Read the optional failure configuration.
    // Why:  a control fails one wrapped call with a chosen status and stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = JSON.parse(readFileSync(join(home, 'git-stand-in-config.json'), 'utf8'));
    // ```
    let mut fail_on_call: Option<i64> = None;
    let mut fail_status: i32 = 1;
    let mut fail_stderr: String = String::new();
    if let Ok(text) = std::fs::read_to_string(home.join("git-stand-in-config.json"))
        && let Ok(config) = serde_json::from_str::<serde_json::Value>(text.as_str())
    {
        fail_on_call = config.get("failOnCall").and_then(serde_json::Value::as_i64);
        fail_status = config
            .get("failStatus")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(1) as i32;
        fail_stderr = config
            .get("failStderr")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string();
    }
    // What: Increment and store the wrapped invocation count.
    // Why:  a configured failure triggers on one chosen call number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Number(readFileSync(counterPath, 'utf8')) + 1;
    // ```
    let counter_path = home.join("git-stand-in-count");
    let previous: i64 = match std::fs::read_to_string(counter_path.as_path()) {
        Ok(text) => text.trim().parse::<i64>().unwrap_or(0),
        Err(_) => 0,
    };
    let count: i64 = previous + 1;
    let _stored = std::fs::write(counter_path, count.to_string());
    if fail_on_call == Some(count) {
        // What: Write the configured stderr and exit with the configured status.
        // Why:  the measure failure case compares that status and text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(failStderr); process.exit(failStatus);
        // ```
        let _written = std::io::stderr().write_all(fail_stderr.as_bytes());
        std::process::exit(fail_status);
    }
    if arguments.first().map(String::as_str) == Some("commit") {
        // What: Append one wrapped commit timing line in the repository's Git directory.
        // Why:  the program's evidence reads the record written by a wrapped commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sample = message.slice('--message=perf '.length); appendFileSync(timing, JSON.stringify({ phase: 'wrapped', sample: Number(sample) }) + '\n');
        // ```
        let mut sample: i64 = 0;
        for argument in arguments {
            if let Some(text) = argument.strip_prefix("--message=perf ") {
                sample = text.parse::<i64>().unwrap_or(0);
            }
        }
        // What: Read the current working directory as the repository root.
        // Why:  the timing file belongs to the repository the sample commits in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cwd = process.cwd();
        // ```
        let repository: std::path::PathBuf = match std::env::current_dir() {
            Ok(path) => path,
            Err(_) => std::process::exit(96),
        };
        let timing_path = repository
            .join(".git")
            .join("monochromatic-git-policy-cli-commit-timing.jsonl");
        let timing_line: String = format!("{{\"phase\":\"wrapped\",\"sample\":{sample}}}\n");
        if let Ok(mut timing) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(timing_path)
        {
            let _written = timing.write_all(timing_line.as_bytes());
        }
    }
    std::process::exit(0);
}

/// What:
///  Write the trace invocation argument array to the requested output path.
/// Why:
///  the timed and measure controls compare the exact strace argument order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = args.indexOf('--output'); writeFileSync(args[at + 1], JSON.stringify(args)); process.exit(0);
/// ```
fn strace_mode(arguments: &[String]) -> ! {
    // What: Find the output path after `--output`.
    // Why:  the stand-in writes the argument array where strace would write its record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = arguments[arguments.indexOf('--output') + 1];
    // ```
    let mut index: usize = 0;
    while index < arguments.len() {
        if arguments[index].as_str() == "--output" {
            if let Some(output) = arguments.get(index + 1) {
                // What: Serialize the whole argument array as compact JSON.
                // Why:  the captured trace content is the strace argument list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeFileSync(output, JSON.stringify(arguments));
                // ```
                let body = serde_json::to_string(&arguments.to_vec()).unwrap_or_default();
                let _written = std::fs::write(output, body);
            }
            break;
        }
        index += 1;
    }
    std::process::exit(0);
}

/// What:
///  Write a fixed public key for the signing key tests or fail with the fixed refusal.
/// Why:
///  the signing key cases check the allowed-signers text and command failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = args[args.indexOf('-f') + 1]; writeFileSync(key + '.pub', 'ssh-ed25519 AAAATESTFIXED perf\n');
/// ```
fn ssh_keygen_mode(
    arguments: &[String],
    failing: bool,
) -> ! {
    if failing {
        // What: Write the captured command refusal and exit one.
        // Why:  makeSigningKey reports the command failure sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write('keygen refused\n'); process.exit(1);
        // ```
        let _written = std::io::stderr().write_all(b"keygen refused\n");
        std::process::exit(1);
    }
    // What: Find the key path after `-f`.
    // Why:  ssh-keygen writes the public key beside its private key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = arguments[arguments.indexOf('-f') + 1];
    // ```
    let mut index: usize = 0;
    while index < arguments.len() {
        if arguments[index].as_str() == "-f" {
            if let Some(key) = arguments.get(index + 1) {
                // What: Write the fixed public key line beside the private key path.
                // Why:  the allowed-signers file contains this fixed line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeFileSync(key + '.pub', 'ssh-ed25519 AAAATESTFIXED perf\n');
                // ```
                let _written =
                    std::fs::write(format!("{key}.pub"), "ssh-ed25519 AAAATESTFIXED perf\n");
            }
            break;
        }
        index += 1;
    }
    std::process::exit(0);
}

/// What:
///  Write new files into `pack` until stdin closes or the hold time passes.
/// Why:
///  the scratch controls need a live holder whose writes end cleanly under test control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setInterval(write, 10); process.stdin.on('end', () => process.exit(0));
/// ```
fn write_holder_mode(arguments: &[String]) -> ! {
    // What: Read the fixed hold limit in milliseconds from the first mode argument.
    // Why:  a writer whose parent vanished ends itself instead of writing for a day.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hold = Number(process.argv[3]);
    // ```
    let hold_milliseconds: u64 = arguments
        .get(1)
        .and_then(|text| {
            return text.parse::<u64>().ok();
        })
        .unwrap_or(30_000);
    // What: Start from the repository directory the parent set as cwd.
    // Why:  the writer's working directory is the tree it holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = process.cwd();
    // ```
    let root: std::path::PathBuf = match std::env::current_dir() {
        Ok(path) => path,
        Err(_) => std::process::exit(96),
    };
    // What: `closed` flips when the parent closes the stdin pipe.
    // Why:  the test ends the writer by dropping its stdin handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ended = false; process.stdin.on('end', () => { ended = true; });
    // ```
    let closed: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let reader_flag: Arc<AtomicBool> = Arc::clone(&closed);
    std::thread::spawn(move || {
        let mut buffer: [u8; 1] = [0; 1];
        let mut input = std::io::stdin();
        loop {
            match input.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if reader_flag.load(Ordering::SeqCst) {
                        break;
                    }
                }
            }
        }
        reader_flag.store(true, Ordering::SeqCst);
    });
    // What: Loop writing one new file every ten milliseconds.
    // Why:  removal starting while the writer lives meets a directory that stays nonempty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0; while (true) { writeFileSync(root + '/pack/tmp_' + index, 'x'); index += 1; await pause(10); }
    // ```
    let began: Instant = Instant::now();
    let mut index: usize = 0;
    loop {
        if closed.load(Ordering::SeqCst) {
            std::process::exit(0);
        }
        let target = root.join("pack").join(format!("tmp_{index}"));
        if std::fs::write(target, b"x").is_err() {
            std::process::exit(1);
        }
        index += 1;
        if began.elapsed() >= Duration::from_millis(hold_milliseconds) {
            std::process::exit(2);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///  Dispatch the stand-in behavior from the invoked name and arguments.
/// Why:
///  one native helper serves every fixture control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (name === 'failing-service') process.exit(3); else if (...) ...
/// ```
fn main() {
    // What: Read the invoked file name and argument list.
    // Why:  symlink name and leading words select each stand-in mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = basename(process.argv[1] ?? ''); const args = process.argv.slice(2);
    // ```
    let name: String = invoked_name();
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|value| {
            return value.to_string_lossy().into_owned();
        })
        .collect();
    if name.as_str() == "failing-service" {
        // What: End immediately without listening.
        // Why:  the service failure case expects an ended child and a named refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(3);
        // ```
        std::process::exit(3);
    }
    if name.as_str() == "strace" {
        strace_mode(arguments.as_slice());
    }
    if name.as_str() == "ssh-keygen" {
        ssh_keygen_mode(arguments.as_slice(), false);
    }
    if name.as_str() == "ssh-keygen-fail" {
        ssh_keygen_mode(arguments.as_slice(), true);
    }
    if arguments.first().map(String::as_str) == Some("write-holder") {
        write_holder_mode(arguments.as_slice());
    }
    if starts_with_words(arguments.as_slice(), &STATUS_WORDS) {
        status_mode();
    }
    if starts_with_words(arguments.as_slice(), &SERVICE_WORDS) {
        service_mode(arguments.as_slice());
    }
    if name.as_str() == "git" {
        git_mode(arguments.as_slice());
    }
    std::process::exit(0);
}
