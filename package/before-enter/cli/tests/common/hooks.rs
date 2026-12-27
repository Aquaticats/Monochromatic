//! What:
//! A disposable-home driver for real bash,
//! zsh and fish sessions through a pseudo-terminal.
//! Why:
//! The hook tests must prove behavior in real shells,
//! answer fish's terminal questions at startup,
//! and count files a command created instead of reading the screen.

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Each shell gets a home folder with a start file,
/// rules and a history of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the methods for reading.
/// What:
/// `Read` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard input all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// What the shell shows is read from the pretend terminal,
/// which needs this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// const typed = readFileSync(0, 'utf8'); // 0 is standard input
/// ```
use std::io::Read;

/// Import the methods for writing.
/// What:
/// `Write` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard output all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// Keys are typed by writing to the pretend terminal,
/// which needs this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// Import the file modes of Unix.
/// What:
/// `PermissionsExt` is a trait that adds the numeric modes of Unix,
/// such as `0o755`,
/// to the file permissions of the standard library.
/// Rust keeps it apart because Windows has no such modes.
/// Why:
/// A stand-in for the program has to be made executable,
/// and a shell is only usable when it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the function that makes a link.
/// What:
/// `symlink` makes a file that points to another one.
/// It is under `os::unix` because Windows needs a different call for files and for folders.
/// Why:
/// The shell finds the program by its name,
/// so a link with that name stands in a folder on its `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Most helpers only look at a path,
/// so they are lent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function loadDirectory(directory: string): ParsedFiles;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The session keeps the paths of its home folder and its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the channel between threads.
/// What:
/// `mpsc` stands for "many producers,
/// single consumer":
/// any number of threads may put values in,
/// and one takes them out.
/// A value that was sent belongs to the receiver,
/// so two threads never hold the same one.
/// Why:
/// Reading from a terminal waits until something comes,
/// so a thread reads and passes on what it got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc;

/// Import the end of the channel where values come out.
/// What:
/// `Receiver` can wait for the next value,
/// with or without a time limit.
/// There is only ever one,
/// which the `sc` in `mpsc` stands for.
/// Why:
/// The test takes the output from here when it wants to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MessagePort } from 'node:worker_threads';
/// ```
use std::sync::mpsc::Receiver;

/// Import the two reasons for coming back with nothing.
/// What:
/// `RecvTimeoutError` is either `Timeout`,
/// when nothing came in time,
/// or `Disconnected`,
/// when the sending side is gone and nothing ever will.
/// Why:
/// Silence for a while is normal,
/// and it must not be taken for a shell that ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Nothing = 'timeout' | 'disconnected';
/// const got = await Promise.race([message, timer]);
/// ```
use std::sync::mpsc::RecvTimeoutError;

/// Import the threads.
/// What:
/// `thread` starts a function that runs at the same time as the rest of the program.
/// Unlike a `Worker` in TS it shares the memory of the program,
/// and the compiler checks that this is safe.
/// Why:
/// The reading has to go on while the test types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in,
/// so seconds cannot be taken for milliseconds.
/// Why:
/// Every wait for a shell has a limit,
/// so a broken hook fails a test instead of blocking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// const limit = 3_000;
/// ```
use std::time::Duration;

/// Import the stopwatch.
/// What:
/// `Instant` is a moment on a clock that only runs forward,
/// also when the time of the computer is set back.
/// Its sibling `SystemTime` is the time of day.
/// Why:
/// Says when such a limit is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const started = performance.now();
/// ```
use std::time::Instant;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Start files,
/// history and the order to load the hook differ between the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// What:
/// A function that gives a shell's name as text.
/// Why:
/// Programs,
/// state files and messages all go by the name of the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellName } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::shell_name;

/// Import the program that runs in the terminal.
/// What:
/// `Child` is the started program,
/// which can be asked whether it still runs and can be ended.
/// The one in the standard library is another type and knows nothing of terminals.
/// Why:
/// The shell has to be ended when the test is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type IPty } from 'node-pty';
/// ```
use portable_pty::Child;

/// Import the description of a program for a pretend terminal.
/// What:
/// `CommandBuilder` does for `portable_pty` what `Command` does in the standard library:
/// it holds a program,
/// its arguments and its variables.
/// Why:
/// Starts the shell with only the environment variables the test gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// spawn(shell, words, { env, cwd: home });
/// ```
use portable_pty::CommandBuilder;

/// Import the side of the terminal where the person sits.
/// What:
/// `MasterPty` is the end of the pretend terminal that the test holds.
/// What is written into it counts as typed,
/// and what the program shows can be read from it.
/// Why:
/// Closing it is how the shell notices that its terminal is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type IPty } from 'node-pty';
/// ```
use portable_pty::MasterPty;

/// Import the size of a pretend terminal.
/// What:
/// `PtySize` is the number of rows and columns.
/// A program in the terminal asks for it and lays out its text by it.
/// Why:
/// A shell wraps long lines by the width of its terminal,
/// so the width is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// spawn(shell, words, { cols: 120, rows: 40 });
/// ```
use portable_pty::PtySize;

/// Import the pretend terminals.
/// What:
/// `portable_pty` comes from the terminal WezTerm.
/// It makes a pretend terminal:
/// a program in it behaves as if a person sat there,
/// and the test holds the other end.
/// `native_pty_system` gives the kind that this operating system has.
/// Why:
/// A shell only runs its line editor when it believes it is in a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node-pty';
/// ```
use portable_pty::native_pty_system;

/// Waits for a completed foreground command and reports which shell events arrived.
#[path = "foreground.rs"]
mod foreground;

/// The prompt marker every test shell prints.
const PROMPT: &str = "P> ";

/// The mark a shell prints before a fresh prompt or after a finished command.
const PROMPT_READY: &str = "\x1b]99;ready\x07";

/// The last row of the question a rule asks about a held line.
const QUESTION_ROW: &str = "Esc/Ctrl+C drop";

/// What:
/// The most a test waits for one answer of its shell.
/// Why:
/// A test goes on as soon as the answer is there,
/// so only one that never comes costs all of it.
/// Five seconds were too few on 2026-12-27:
/// five tests ended there with everything in order,
/// on a computer whose programs waited for the disk almost half of the time
/// (doc/when-the-shell-tests-time-out-after-a-question.md).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHELL_RESPONSE_LIMIT_MS = 60_000;
/// ```
pub const SHELL_RESPONSE_LIMIT: Duration = Duration::from_secs(60);

/// How long a typed line that shows neither mark nor question stays quiet.
/// Why:
/// A line the hook drops,
/// edits or leaves unfinished shows neither,
/// and one second is enough for a slow shell to have answered.
const TYPED_LINE_QUIET: Duration = Duration::from_secs(1);

/// The terminal questions fish asks at startup and on each prompt.
const QUERIES: [(&[u8], &[u8]); 7] = [
    (b"\x1b]11;?\x1b\\", b"\x1b]11;rgb:0000/0000/0000\x1b\\"),
    (b"\x1b]11;?\x07", b"\x1b]11;rgb:0000/0000/0000\x1b\\"),
    (b"\x1b]10;?\x1b\\", b"\x1b]10;rgb:ffff/ffff/ffff\x1b\\"),
    (b"\x1b]10;?\x07", b"\x1b]10;rgb:ffff/ffff/ffff\x1b\\"),
    (b"\x1b[6n", b"\x1b[1;1R"),
    (b"\x1b[c", b"\x1b[?62;22c"),
    (b"\x1b[0c", b"\x1b[?62;22c"),
];

/// Finds one byte sequence inside another.
fn find_bytes(
    haystack: &[u8],
    needle: &[u8],
) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    return haystack
        // What:
        // `windows` gives every piece of that length,
        // one byte further each time.
        // Why:
        // The bytes are no valid text while a character is still arriving,
        // so a search in text is not possible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return haystack.indexOf(needle);
        // ```
        .windows(needle.len())
        .position(|window| return window == needle);
}

/// Finds the path of one shell on the test process's own path.
pub fn shell_path(shell: Shell) -> Option<PathBuf> {
    let name: &str = shell_name(shell);
    let path_value: std::ffi::OsString = std::env::var_os("PATH")?;
    // The same places are searched as when a person types the name.
    for directory in std::env::split_paths(&path_value) {
        let candidate: PathBuf = directory.join(name);
        let Ok(metadata) = fs::metadata(&candidate) else {
            continue;
        };
        // `0o111` are the bits that allow running a file,
        // for its owner,
        // its group and everyone.
        if metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0 {
            return Some(candidate);
        }
    }
    // The checkout's toolchain folder holds pwsh when the test task does not put it on the search path.
    if shell == Shell::Pwsh
        && let Some(checkout_root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3)
    {
        let candidate: PathBuf = checkout_root
            .join(".cache")
            .join("chromapm-bin")
            .join("pwsh");
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_file()
            && (metadata.permissions().mode() & 0o111) != 0
        {
            return Some(candidate);
        }
    }
    return None;
}

/// Returns the reason to print when a shell is not installed.
pub fn skip_message(
    shell: Shell,
    case: &str,
) -> String {
    let name: &str = shell_name(shell);
    return format!("skipping {name} case {case}: {name} is not installed");
}

/// The release binary built for this test.
pub fn before_enter_binary() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_before-enter"));
}

/// One command line that installs the hook in a shell's start file.
pub fn hook_line(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => "eval \"$(before-enter init bash)\"",
        Shell::Zsh => "eval \"$(before-enter init zsh)\"",
        Shell::Fish => "before-enter init fish | source",
        Shell::Pwsh => "Invoke-Expression (& before-enter init pwsh | Out-String)",
    };
}

/// Defines a shell function that runs one body in the disposable home.
pub fn function_line(
    shell: Shell,
    name: &str,
    body: &str,
) -> String {
    return match shell {
        Shell::Bash | Shell::Zsh => format!("{name}() {{ {body}; }}"),
        Shell::Fish => format!("function {name}; {body}; end"),
        Shell::Pwsh => format!("function global:{name} {{ {body} }}"),
    };
}

/// One live shell process and its disposable home.
pub struct Session {
    shell: Shell,
    _home_owner: tempfile::TempDir,
    home: PathBuf,
    program: PathBuf,
    arguments: Vec<String>,
    environment: Vec<(String, String)>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    child: Option<Box<dyn Child + Send + Sync>>,
    receiver: Option<Receiver<std::io::Result<Vec<u8>>>>,
    /// The PTY reader ended,
    /// which is different from an idle terminal.
    reader_stopped: Option<String>,
    raw: Vec<u8>,
    scan: Vec<u8>,
    /// How many terminal questions the driver answered.
    pub answered_queries: usize,
    /// Where the output begins that came after the last answer to a question.
    answered_until: usize,
    /// The column this terminal gives when it is asked where the cursor stands.
    cursor_column: usize,
}

/// Methods for the disposable shell session.
impl Session {
    /// What:
    /// Starts one shell with the printed hook in its start file.
    /// Why:
    /// Every test gets a fresh home,
    /// rules folder and shell process.
    pub fn start(
        shell: Shell,
        rules: &[(&str, &str)],
        extra_lines: &[String],
    ) -> Session {
        return Session::start_prepared(shell, rules, extra_lines, |_home| {});
    }

    /// What:
    /// Starts one shell after a test prepares files in its home.
    /// Why:
    /// History seeding and wrapper scripts must exist before the shell starts.
    pub fn start_prepared<F: FnOnce(&Path)>(
        shell: Shell,
        rules: &[(&str, &str)],
        extra_lines: &[String],
        prepare: F,
    ) -> Session {
        return Self::start_with_hook(shell, rules, extra_lines, Some(hook_line(shell)), prepare);
    }

    /// What:
    /// Starts one shell after a test writes the hook into its start file.
    /// Why:
    /// `before-enter init` must be shown to write a start file that a real shell loads.
    pub fn start_after_preparing_the_start_file<F: FnOnce(&Path)>(
        shell: Shell,
        rules: &[(&str, &str)],
        extra_lines: &[String],
        prepare: F,
    ) -> Session {
        return Self::start_with_hook(shell, rules, extra_lines, None, prepare);
    }

    /// Only sessions tracing a reply substitute an instrumented copy of the hook.
    fn start_with_hook<F: FnOnce(&Path)>(
        shell: Shell,
        rules: &[(&str, &str)],
        extra_lines: &[String],
        hook: Option<&str>,
        prepare: F,
    ) -> Session {
        let home_owner: tempfile::TempDir = crate::common::scratch();
        let home: PathBuf = home_owner.path().to_path_buf();
        let bin_dir: PathBuf = home.join("bin");
        let config_dir: PathBuf = home.join("config");
        let state_dir: PathBuf = home.join("state");
        let data_dir: PathBuf = home.join("data");
        fs::create_dir_all(&bin_dir).expect("make bin folder");
        fs::create_dir_all(&config_dir).expect("make config folder");
        fs::create_dir_all(&state_dir).expect("make state folder");
        fs::create_dir_all(&data_dir).expect("make data folder");
        // A link can be replaced by a stand-in later,
        // without touching the program that was built.
        symlink(before_enter_binary(), bin_dir.join("before-enter"))
            .expect("link the before-enter binary");
        Session::write_rules_in(&home, rules);
        Session::write_start_file(shell, &home, extra_lines, hook);
        // The last chance for a test to change something before the shell reads it.
        prepare(&home);
        let program: PathBuf =
            shell_path(shell).expect("the test checks that its shell is installed before starting");
        let arguments: Vec<String> = match shell {
            // bash reads the start file it is given here and not the one of the system.
            Shell::Bash => vec![
                String::from("--noprofile"),
                String::from("--rcfile"),
                home.join(".bashrc").display().to_string(),
                String::from("-i"),
            ],
            Shell::Zsh | Shell::Fish => vec![String::from("-i")],
            Shell::Pwsh => vec![String::from("-NoLogo"), String::from("-i")],
        };
        // Nothing of the person who runs the tests gets in,
        // because the shell sees only these.
        let environment: Vec<(String, String)> = vec![
            (String::from("HOME"), home.display().to_string()),
            (
                String::from("PATH"),
                format!("{}:/usr/bin:/bin", bin_dir.display()),
            ),
            (String::from("TERM"), String::from("xterm-256color")),
            (String::from("LANG"), String::from("C.UTF-8")),
            (
                String::from("XDG_CONFIG_HOME"),
                config_dir.display().to_string(),
            ),
            (
                String::from("XDG_STATE_HOME"),
                state_dir.display().to_string(),
            ),
            (
                String::from("XDG_DATA_HOME"),
                data_dir.display().to_string(),
            ),
            (String::from("ZDOTDIR"), home.display().to_string()),
            // A rule with `notify` posts to this bus, where nothing listens,
            // so no test reaches the desktop of whoever runs it.
            (
                String::from("DBUS_SESSION_BUS_ADDRESS"),
                format!("unix:path={}", home.join("no-session-bus").display()),
            ),
            (String::from("USER"), String::from("test")),
            (String::from("LOGNAME"), String::from("test")),
        ];
        let mut session = Session {
            shell,
            _home_owner: home_owner,
            home,
            program,
            arguments,
            environment,
            master: None,
            writer: None,
            child: None,
            receiver: None,
            reader_stopped: None,
            raw: Vec::new(),
            scan: Vec::new(),
            answered_queries: 0,
            answered_until: 0,
            cursor_column: 1,
        };
        // From here on the shell runs.
        session.spawn_process();
        return session;
    }

    /// What:
    /// Writes the test's rule files inside a disposable home.
    /// Why:
    /// Every rule fixture lives under the home's own config folder.
    pub fn write_rules_in(
        home: &Path,
        rules: &[(&str, &str)],
    ) {
        let folder: PathBuf = home
            .join("config")
            .join("monochromatic-dev")
            .join("before-enter");
        fs::create_dir_all(&folder).expect("make rule folder");
        for (name, content) in rules {
            fs::write(folder.join(name), content).expect("write rule file");
        }
    }

    /// What:
    /// Writes the start file the shell reads on startup.
    /// Why:
    /// The file holds the one line the README gives a person,
    /// after any setup the test needs.
    fn write_start_file(
        shell: Shell,
        home: &Path,
        extra_lines: &[String],
        hook: Option<&str>,
    ) {
        // What each shell needs for the same prompt and a history of its own,
        // and which file it reads at its start.
        let (first_lines, path): (String, PathBuf) = match shell {
            Shell::Bash => (
                format!(
                    "PS1='{PROMPT}'\nHISTFILE={}\nHISTSIZE=1000\nHISTFILESIZE=1000\n",
                    home.join("bash_history").display()
                ),
                home.join(".bashrc"),
            ),
            Shell::Zsh => (
                format!(
                    "PS1='{PROMPT}'\nHISTFILE={}\nHISTSIZE=1000\nSAVEHIST=1000\nunsetopt EXTENDED_HISTORY\n",
                    home.join("zsh_history").display()
                ),
                home.join(".zshrc"),
            ),
            Shell::Fish => (
                format!(
                    "function fish_prompt; echo -n '{PROMPT}'; end\nfunction fish_greeting; end\n"
                ),
                home.join("config").join("fish").join("config.fish"),
            ),
            Shell::Pwsh => (
                format!(
                    "function global:prompt {{ if (-not $global:__before_enter_redrawing_prompt) {{ [Console]::Out.Write(\"$([char]27)]99;ready$([char]7)\") }}; return '{PROMPT}' }}\n"
                ),
                home.join("config")
                    .join("powershell")
                    .join("Microsoft.PowerShell_profile.ps1"),
            ),
        };
        // The mark tells the test driver that the shell finished a command or drew a fresh prompt.
        let mark_lines: &str = match shell {
            Shell::Bash => {
                "__test_mark_prompt() { printf '\\033]99;ready\\007'; }\nif [[ ${PROMPT_COMMAND[*]-} != *__test_mark_prompt* ]]; then\n  if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then\n    PROMPT_COMMAND+=(__test_mark_prompt)\n  else\n    PROMPT_COMMAND=\"${PROMPT_COMMAND:+$PROMPT_COMMAND$'\\n'}__test_mark_prompt\"\n  fi\nfi\n"
            }
            Shell::Zsh => {
                "__test_mark_prompt() { print -rn -- $'\\e]99;ready\\a'; }\nprecmd_functions+=(__test_mark_prompt)\n"
            }
            Shell::Fish => {
                "function __test_mark_prompt --on-event fish_postexec\n  printf '\\e]99;ready\\a'\nend\n"
            }
            Shell::Pwsh => "",
        };
        // The hook comes last,
        // as the README tells a person to do it.
        let text = match hook {
            Some(line) => format!(
                "{first_lines}{}\n{line}\n{mark_lines}",
                extra_lines.join("\n")
            ),
            None => format!("{first_lines}{}\n{mark_lines}", extra_lines.join("\n")),
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).expect("make the folder of the start file");
        }
        fs::write(path, text).expect("write the start file");
    }

    /// What:
    /// Spawns the shell process on a new pseudo-terminal.
    /// Why:
    /// Restarting in the same home proves per-session behavior.
    fn spawn_process(&mut self) {
        let pair = native_pty_system()
            // Wide enough that no line of a test is wrapped.
            .openpty(PtySize {
                rows: 24,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("open pseudo-terminal");
        let mut command = CommandBuilder::new(&self.program);
        // Without this the shell would also get the variables of the test run.
        command.env_clear();
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        command.cwd(&self.home);
        for argument in &self.arguments {
            command.arg(argument);
        }
        let child = pair
            .slave
            .spawn_command(command)
            .expect("spawn the test shell");
        let reader = pair
            .master
            .try_clone_reader()
            .expect("clone the pty reader");
        let writer = pair.master.take_writer().expect("take the pty writer");
        // As long as this end is open here,
        // reading never learns that the shell is gone.
        drop(pair.slave);
        let (sender, receiver) = mpsc::channel();
        self.reader_stopped = None;
        // What:
        // `move` gives the function its own hold on what it uses from outside.
        // Why:
        // Reading waits until something arrives,
        // and the test has to be able to type in the meantime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reading = new Worker(readForever);
        // ```
        thread::spawn(move || {
            let mut tty_reader = reader;
            let mut buffer: [u8; 4096] = [0; 4096];
            loop {
                match tty_reader.read(&mut buffer) {
                    // Nothing more will come once the shell has ended.
                    Ok(0) => break,
                    Ok(count) => {
                        // The test is over when nobody takes the output any more.
                        if sender.send(Ok(buffer[..count].to_vec())).is_err() {
                            break;
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        let _ = sender.send(Err(error));
                        break;
                    }
                }
            }
        });
        self.master = Some(pair.master);
        self.writer = Some(writer);
        self.child = Some(child);
        self.receiver = Some(receiver);
        let started: Instant = Instant::now();
        loop {
            // A hook that breaks the start of the shell ends the test here,
            // with everything the shell said.
            if Instant::now().duration_since(started) > SHELL_RESPONSE_LIMIT {
                panic!(
                    "shell did not show its prompt: {}",
                    String::from_utf8_lossy(&self.raw)
                );
            }
            self.poll_once(Duration::from_millis(20));
            if String::from_utf8_lossy(&self.raw).contains(PROMPT) {
                break;
            }
        }
        // The line editor sets itself up after it has shown the prompt.
        self.wait_quiet(Duration::from_millis(200));
    }

    /// What:
    /// Stops the current shell and starts a new one in the same home.
    /// Why:
    /// A new shell is a new session and must report mistakes again.
    pub fn restart(&mut self) {
        self.stop_child();
        // What the earlier shell said must not be taken for an answer of the new one.
        self.raw.clear();
        self.answered_until = 0;
        self.scan.clear();
        self.spawn_process();
    }

    /// What:
    /// Stops the shell process and drops its pty handles.
    /// Why:
    /// Tests must leave no shell process behind.
    fn stop_child(&mut self) {
        // What:
        // `take` moves the value out and leaves `None`.
        // Why:
        // A shell can only be ended once,
        // also when this is called again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child;
        // this.child = undefined;
        // ```
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        // Letting go of these closes the terminal,
        // which ends what the shell may have started.
        self.writer = None;
        self.master = None;
        self.receiver = None;
    }

    /// What:
    /// Returns the disposable home path.
    pub fn home(&self) -> &Path {
        return &self.home;
    }

    /// What:
    /// Returns the state file path for this shell.
    pub fn state_file(&self) -> PathBuf {
        let name: &str = shell_name(self.shell);
        return self
            .home
            .join("state")
            .join("monochromatic-dev")
            .join("before-enter")
            .join(format!("{name}.state"));
    }

    /// What:
    /// Returns the history file path for this shell.
    pub fn history_file(&self) -> PathBuf {
        return match self.shell {
            Shell::Bash => self.home.join("bash_history"),
            Shell::Zsh => self.home.join("zsh_history"),
            Shell::Fish => self.home.join("data").join("fish").join("fish_history"),
            Shell::Pwsh => self
                .home
                .join("data")
                .join("powershell")
                .join("PSReadLine")
                .join("ConsoleHost_history.txt"),
        };
    }

    /// What:
    /// Replaces the before-enter program with a slow or failing stand-in.
    pub fn replace_program(
        &self,
        content: &str,
    ) {
        let path: PathBuf = self.home.join("bin").join("before-enter");
        // Writing through the link would change the program that was built.
        let _ = fs::remove_file(&path);
        fs::write(&path, content).expect("write the before-enter stand-in");
        let mut permissions = fs::metadata(&path).expect("stat stand-in").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).expect("make stand-in executable");
    }

    /// What:
    /// Removes the before-enter program from the shell's path.
    pub fn remove_program(&self) {
        let _ = fs::remove_file(self.home.join("bin").join("before-enter"));
    }

    /// What:
    /// Restores the real before-enter program on the shell's path.
    pub fn restore_program(&self) {
        let path: PathBuf = self.home.join("bin").join("before-enter");
        let _ = fs::remove_file(&path);
        symlink(before_enter_binary(), path).expect("restore before-enter link");
    }

    /// What:
    /// Overwrites one rule file in the test's home.
    pub fn write_rule(
        &self,
        name: &str,
        content: &str,
    ) {
        let path: PathBuf = self
            .home
            .join("config")
            .join("monochromatic-dev")
            .join("before-enter")
            .join(name);
        fs::write(path, content).expect("write changed rule file");
    }

    /// What:
    /// Writes raw bytes to the terminal input.
    pub fn write_text(
        &mut self,
        text: &str,
    ) {
        self.write_input(text).expect("write pty input");
    }

    /// Let foreground waits report write failures alongside the shell and reader states.
    fn write_input(
        &mut self,
        text: &str,
    ) -> std::io::Result<()> {
        let writer = self.writer.as_mut().expect("live test terminal");
        writer.write_all(text.as_bytes())?;
        return writer.flush();
    }

    /// What:
    /// Types one line and presses Enter,
    /// and waits until the shell has finished the line.
    /// Why:
    /// The next prompt's mark or the question about a held line shows that the shell is done.
    pub fn type_line(
        &mut self,
        line: &str,
    ) {
        let offset: usize = self.raw.len();
        // Enter sends this byte and not a line end.
        self.write_text(&format!("{line}\r"));
        self.wait_for_line_done(offset);
    }

    /// What:
    /// Waits until a typed line's mark or question shows after an offset.
    /// Why:
    /// A dropped,
    /// edited or unfinished line shows neither,
    /// so a second of quiet must end the wait for it.
    fn wait_for_line_done(
        &mut self,
        offset: usize,
    ) {
        loop {
            let start: usize = offset.min(self.raw.len());
            let text: String = String::from_utf8_lossy(&self.raw[start..]).to_string();
            if text.contains(PROMPT_READY) || text.contains(QUESTION_ROW) {
                return;
            }
            if !self.poll_once(TYPED_LINE_QUIET) {
                return;
            }
        }
    }

    /// What:
    /// Reads one chunk from the reader thread and handles its terminal questions.
    fn poll_once(
        &mut self,
        timeout: Duration,
    ) -> bool {
        // Waiting has a limit,
        // because a shell that says nothing is the normal case.
        let received = match self.receiver.as_ref() {
            Some(receiver) => receiver.recv_timeout(timeout),
            None => return false,
        };
        return match received {
            Ok(Ok(chunk)) => {
                // fish waits for these answers before it goes on.
                self.answer_queries(&chunk);
                self.raw.extend_from_slice(&chunk);
                true
            }
            Ok(Err(error)) => {
                self.reader_stopped = Some(format!("read failed: {error}"));
                false
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => {
                self.reader_stopped
                    .get_or_insert_with(|| return String::from("disconnected"));
                false
            }
        };
    }

    /// What:
    /// Answers fish's terminal queries found in a new output chunk.
    /// Why:
    /// Fish asks for device attributes,
    /// cursor position and colors;
    /// an unanswered query delays shell startup.
    fn answer_queries(
        &mut self,
        chunk: &[u8],
    ) {
        // A question can arrive in pieces,
        // so it is looked for in everything that is not answered yet.
        self.scan.extend_from_slice(chunk);
        loop {
            // The question that came first has to be answered first.
            let mut best: Option<(usize, usize, Vec<u8>)> = None;
            for (query, response) in QUERIES {
                if let Some(position) = find_bytes(&self.scan, query)
                    && best
                        .as_ref()
                        .is_none_or(|(start, _, _)| return position < *start)
                {
                    let answer: Vec<u8> = if *query == *b"\x1b[6n" {
                        format!("\x1b[1;{}R", self.cursor_column).into_bytes()
                    } else {
                        response.to_vec()
                    };
                    best = Some((position, position + query.len(), answer));
                }
            }
            // fish also asks for features by name.
            // The answer repeats the names and says that they are not there.
            let dcs_start: Option<usize> = find_bytes(&self.scan, b"\x1bP+q");
            if let Some(start) = dcs_start {
                if let Some(end_offset) = find_bytes(&self.scan[start..], b"\x1b\\") {
                    let end: usize = start + end_offset;
                    if best
                        .as_ref()
                        .is_none_or(|(existing, _, _)| return start < *existing)
                    {
                        let mut response: Vec<u8> = Vec::from(&b"\x1bP0+r"[..]);
                        response.extend_from_slice(&self.scan[start + 4..end]);
                        response.extend_from_slice(b"\x1b\\");
                        best = Some((start, end + 2, response));
                    }
                } else if best
                    .as_ref()
                    .is_none_or(|(existing, _, _)| return start < *existing)
                {
                    // The rest of this question is still on its way.
                    break;
                }
            }
            // No question is left.
            let Some((_, end, response)) = best else {
                break;
            };
            if let Some(writer) = self.writer.as_mut() {
                let _ = writer.write_all(&response);
                let _ = writer.flush();
            }
            self.answered_queries += 1;
            self.scan.drain(..end);
        }
        // Longer than any question,
        // so nothing is lost that could still become one.
        if self.scan.len() > 64 {
            let keep: usize = self.scan.len() - 64;
            self.scan.drain(..keep);
        }
    }

    /// What:
    /// Sends a signal to the program of this session that is asking.
    /// Why:
    /// Other sessions on the same machine can be asking as well,
    /// and only this one has its home as the working folder.
    pub fn signal_asking_program(
        &self,
        signal: &str,
    ) {
        for entry in fs::read_dir("/proc").expect("read /proc").flatten() {
            let folder: PathBuf = entry.path();
            let is_ours: bool = fs::read_link(folder.join("cwd"))
                .is_ok_and(|place| return place == self.home)
                && fs::read_to_string(folder.join("comm"))
                    .is_ok_and(|name| return name.trim() == "before-enter");
            if is_ours {
                let _ = std::process::Command::new("kill")
                    .arg(format!("-{signal}"))
                    .arg(entry.file_name())
                    .status();
            }
        }
    }

    /// What:
    /// Sets where the cursor stands,
    /// counted from 1 as terminals do.
    /// Why:
    /// This terminal keeps no screen,
    /// so only the test knows where the shell has put the cursor.
    pub fn put_cursor_in_column(
        &mut self,
        column: usize,
    ) {
        self.cursor_column = column;
    }

    /// What:
    /// Waits until no new output arrives for the given quiet time.
    pub fn wait_quiet(
        &mut self,
        quiet: Duration,
    ) {
        // A shell that never stops talking must not block the test.
        let deadline: Instant = Instant::now() + Duration::from_secs(4);
        loop {
            let now: Instant = Instant::now();
            if now >= deadline {
                break;
            }
            let remaining: Duration = deadline.duration_since(now);
            let wait: Duration = if quiet < remaining { quiet } else { remaining };
            // Nothing came for that long,
            // so the shell is done with what it was asked.
            if !self.poll_once(wait) {
                break;
            }
        }
    }

    /// What:
    /// Waits until a file the command should create exists.
    pub fn wait_for_file(
        &mut self,
        path: &Path,
        timeout: Duration,
    ) -> bool {
        let deadline: Instant = Instant::now() + timeout;
        loop {
            // The command has run;
            // what it still prints is read before the test goes on.
            if path.exists() {
                self.wait_quiet(Duration::from_millis(80));
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            self.poll_once(Duration::from_millis(20));
        }
    }

    /// What:
    /// Waits until output after an offset contains a text.
    pub fn wait_for_output_after(
        &mut self,
        offset: usize,
        needle: &str,
        timeout: Duration,
    ) -> bool {
        let deadline = Instant::now() + timeout;
        let mut scan_from = offset.min(self.raw.len());
        loop {
            // Only what came after that point counts,
            // because the same text may have been shown before.
            if needle.is_empty() || find_bytes(&self.raw[scan_from..], needle.as_bytes()).is_some()
            {
                return true;
            }
            // A later chunk can finish a marker split between two reads.
            scan_from = scan_from.max(self.raw.len().saturating_sub(needle.len() - 1));
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() || !self.poll_once(remaining) {
                return false;
            }
        }
    }

    /// What:
    /// Waits for the question about a held line.
    /// Why:
    /// A key that comes before the question was meant for something else and is thrown away.
    pub fn wait_for_question(&mut self) {
        let asked: bool =
            self.wait_for_output_after(self.answered_until, QUESTION_ROW, SHELL_RESPONSE_LIMIT);
        assert!(
            asked,
            "shell {:?} did not show the question. Terminal reader: {}",
            self.shell,
            self.reader_stopped.as_deref().unwrap_or("connected")
        );
    }

    /// An arrow or an unknown choice redraws the question.
    /// The next key waits for that redraw.
    pub fn answer_and_redraw(
        &mut self,
        key: &str,
    ) {
        self.wait_for_question();
        self.answered_until = self.raw.len();
        self.write_text(key);
    }

    /// What:
    /// Returns all output the session has read.
    pub fn output(&self) -> String {
        return String::from_utf8_lossy(&self.raw).to_string();
    }

    /// What:
    /// Returns the current output length as an offset for later checks.
    pub fn output_len(&self) -> usize {
        return self.raw.len();
    }

    /// What:
    /// Counts occurrences of one text in the whole session output.
    pub fn count_output(
        &self,
        needle: &str,
    ) -> usize {
        return self.output().matches(needle).count();
    }

    /// What:
    /// Sends an exit command and waits for the shell to end.
    pub fn exit_shell(&mut self) {
        self.write_text("exit\r");
        let deadline: Instant = Instant::now() + Duration::from_secs(3);
        loop {
            self.poll_once(Duration::from_millis(20));
            let exited: bool = match self.child.as_mut() {
                // `try_wait` asks without waiting.
                Some(child) => matches!(child.try_wait(), Ok(Some(_))),
                None => true,
            };
            if exited || Instant::now() >= deadline {
                break;
            }
        }
        self.wait_quiet(Duration::from_millis(80));
    }
}

/// Drops the session's shell and its pty handles.
impl Drop for Session {
    /// What:
    /// Kills the shell when the test ends.
    fn drop(&mut self) {
        self.stop_child();
    }
}
