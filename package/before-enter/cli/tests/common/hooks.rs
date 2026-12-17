//! What:
//! A disposable-home driver for real bash,
//! zsh and fish sessions through a pseudo-terminal.
//! Why:
//! The hook tests must prove behavior in real shells,
//! answer fish's terminal questions at startup,
//! and count files a command created instead of reading the screen.

/// What:
/// The part of the standard library that reads and writes files.
/// Why:
/// Each shell gets a home folder with a start file,
/// rules and a history of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fs } from 'std';
/// ```
use std::fs;

/// What:
/// A trait,
/// which is a set of methods a type can offer;
/// this one reads bytes from an input.
/// Why:
/// What the shell shows is read from the pretend terminal,
/// which needs this trait.
use std::io::Read;

/// What:
/// A trait,
/// which is a set of methods a type can offer;
/// this one writes bytes to an output.
/// Why:
/// Keys are typed by writing to the pretend terminal,
/// which needs this trait.
use std::io::Write;

/// What:
/// A trait,
/// which is a set of methods a type can offer;
/// this one adds Unix file modes to file permissions.
/// Why:
/// A stand-in for the program has to be made executable,
/// and a shell is only usable when it is.
use std::os::unix::fs::PermissionsExt;

/// What:
/// A function that makes a link to a file.
/// Why:
/// The shell finds the program by its name,
/// so a link with that name stands in a folder on its `PATH`.
use std::os::unix::fs::symlink;

/// What:
/// A file path lent by someone else;
/// its sibling `PathBuf` is owned.
/// Why:
/// Most helpers only look at a path,
/// so they are lent one.
use std::path::Path;

/// What:
/// A file path that this code owns;
/// its sibling `Path` is only lent.
/// Why:
/// The session keeps the paths of its home folder and its files.
use std::path::PathBuf;

/// What:
/// A channel,
/// which carries values from one thread to another.
/// Why:
/// Reading from a terminal waits until something comes,
/// so a thread reads and passes on what it got.
use std::sync::mpsc;

/// What:
/// The end of a channel where values come out.
/// Why:
/// The test takes the output from here when it wants to look.
use std::sync::mpsc::Receiver;

/// What:
/// Why nothing came out of a channel in time:
/// nothing was sent,
/// or the other end is gone.
/// Why:
/// Silence for a while is normal,
/// and it must not be taken for a shell that ended.
use std::sync::mpsc::RecvTimeoutError;

/// What:
/// The part of the standard library that runs code beside other code.
/// Why:
/// The reading has to go on while the test types.
use std::thread;

/// What:
/// A length of time.
/// Why:
/// Every wait for a shell has a limit,
/// so a broken hook fails a test instead of blocking it.
use std::time::Duration;

/// What:
/// A moment,
/// for measuring how long something took.
/// Why:
/// Says when such a limit is reached.
use std::time::Instant;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Start files,
/// history and the order to load the hook differ between the three.
use before_enter::reading_shell_text::shell_names::Shell;

/// What:
/// A program running in a pretend terminal,
/// from the `portable_pty` library.
/// Why:
/// The shell has to be ended when the test is over.
use portable_pty::Child;

/// What:
/// A description of a program to start in a pretend terminal,
/// from the `portable_pty` library.
/// Why:
/// Starts the shell with only the environment variables the test gives it.
use portable_pty::CommandBuilder;

/// What:
/// The side of a pretend terminal where a person would sit,
/// from the `portable_pty` library.
/// Why:
/// Closing it is how the shell notices that its terminal is gone.
use portable_pty::MasterPty;

/// What:
/// How many rows and columns a pretend terminal has,
/// from the `portable_pty` library.
/// Why:
/// A shell wraps long lines by the width of its terminal,
/// so the width is fixed.
use portable_pty::PtySize;

/// What:
/// A function that gives the pretend terminals of this operating system,
/// from the `portable_pty` library.
/// Why:
/// A shell only runs its line editor when it believes it is in a terminal.
use portable_pty::native_pty_system;

/// The prompt marker every test shell prints.
const PROMPT: &str = "P> ";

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
        .windows(needle.len())
        .position(|window| return window == needle);
}

/// Finds the path of one shell on the test process's own path.
pub fn shell_path(shell: Shell) -> Option<PathBuf> {
    let name: &str = match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
    };
    let path_value: std::ffi::OsString = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path_value) {
        let candidate: PathBuf = directory.join(name);
        let Ok(metadata) = fs::metadata(&candidate) else {
            continue;
        };
        if metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0 {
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
    let name: &str = match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
    };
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
    };
}

/// One live shell process and its disposable home.
pub struct Session {
    shell: Shell,
    home_owner: tempfile::TempDir,
    home: PathBuf,
    program: PathBuf,
    arguments: Vec<String>,
    environment: Vec<(String, String)>,
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    child: Option<Box<dyn Child + Send + Sync>>,
    receiver: Option<Receiver<Vec<u8>>>,
    raw: Vec<u8>,
    scan: Vec<u8>,
    /// How many terminal questions the driver answered.
    pub answered_queries: usize,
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
        symlink(before_enter_binary(), bin_dir.join("before-enter"))
            .expect("link the before-enter binary");
        Session::write_rules_in(&home, rules);
        Session::write_start_file(shell, &home, extra_lines);
        prepare(&home);
        let program: PathBuf =
            shell_path(shell).expect("the test checks that its shell is installed before starting");
        let arguments: Vec<String> = match shell {
            Shell::Bash => vec![
                String::from("--noprofile"),
                String::from("--rcfile"),
                home.join("bashrc").display().to_string(),
                String::from("-i"),
            ],
            Shell::Zsh | Shell::Fish => vec![String::from("-i")],
        };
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
            (String::from("USER"), String::from("test")),
            (String::from("LOGNAME"), String::from("test")),
        ];
        let mut session = Session {
            shell,
            home_owner,
            home,
            program,
            arguments,
            environment,
            master: None,
            writer: None,
            child: None,
            receiver: None,
            raw: Vec::new(),
            scan: Vec::new(),
            answered_queries: 0,
        };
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
    ) {
        let mut text: String = String::new();
        text.push_str("PS1='P> '\n");
        match shell {
            Shell::Bash => {
                text.push_str(&format!(
                    "HISTFILE={}\nHISTSIZE=1000\nHISTFILESIZE=1000\n",
                    home.join("bash_history").display()
                ));
                for line in extra_lines {
                    text.push_str(line);
                    text.push('\n');
                }
                text.push_str(hook_line(Shell::Bash));
                text.push('\n');
                fs::write(home.join("bashrc"), text).expect("write bashrc");
            }
            Shell::Zsh => {
                text.push_str(&format!(
                    "HISTFILE={}\nHISTSIZE=1000\nSAVEHIST=1000\nunsetopt EXTENDED_HISTORY\n",
                    home.join("zsh_history").display()
                ));
                for line in extra_lines {
                    text.push_str(line);
                    text.push('\n');
                }
                text.push_str(hook_line(Shell::Zsh));
                text.push('\n');
                fs::write(home.join(".zshrc"), text).expect("write zshrc");
            }
            Shell::Fish => {
                text.clear();
                text.push_str("function fish_prompt; echo -n 'P> '; end\n");
                text.push_str("function fish_greeting; end\n");
                for line in extra_lines {
                    text.push_str(line);
                    text.push('\n');
                }
                text.push_str(hook_line(Shell::Fish));
                text.push('\n');
                let config: PathBuf = home.join("config").join("fish");
                fs::create_dir_all(&config).expect("make fish config folder");
                fs::write(config.join("config.fish"), text).expect("write fish config");
            }
        }
    }

    /// What:
    /// Spawns the shell process on a new pseudo-terminal.
    /// Why:
    /// Restarting in the same home proves per-session behavior.
    fn spawn_process(&mut self) {
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("open pseudo-terminal");
        let mut command = CommandBuilder::new(&self.program);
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
        drop(pair.slave);
        let (sender, receiver) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            let mut tty_reader = reader;
            let mut buffer: [u8; 4096] = [0; 4096];
            loop {
                match tty_reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        if sender.send(buffer[..count].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        self.master = Some(pair.master);
        self.writer = Some(writer);
        self.child = Some(child);
        self.receiver = Some(receiver);
        let started: Instant = Instant::now();
        loop {
            if Instant::now().duration_since(started) > Duration::from_secs(5) {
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
        self.wait_quiet(Duration::from_millis(200));
    }

    /// What:
    /// Stops the current shell and starts a new one in the same home.
    /// Why:
    /// A new shell is a new session and must report mistakes again.
    pub fn restart(&mut self) {
        self.stop_child();
        self.raw.clear();
        self.scan.clear();
        self.spawn_process();
    }

    /// What:
    /// Stops the shell process and drops its pty handles.
    /// Why:
    /// Tests must leave no shell process behind.
    fn stop_child(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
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
        let name: &str = match self.shell {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
        };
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
        };
    }

    /// What:
    /// Replaces the before-enter program with a slow or failing stand-in.
    pub fn replace_program(
        &self,
        content: &str,
    ) {
        let path: PathBuf = self.home.join("bin").join("before-enter");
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
        if let Some(writer) = self.writer.as_mut() {
            writer.write_all(text.as_bytes()).expect("write pty input");
            writer.flush().expect("flush pty input");
        }
    }

    /// What:
    /// Types one line and presses Enter.
    pub fn type_line(
        &mut self,
        line: &str,
    ) {
        self.write_text(&format!("{line}\r"));
        self.wait_quiet(Duration::from_millis(250));
    }

    /// What:
    /// Types one line,
    /// presses Enter,
    /// and waits for a file to appear.
    pub fn type_line_until_file(
        &mut self,
        line: &str,
        path: &Path,
    ) -> bool {
        self.write_text(&format!("{line}\r"));
        return self.wait_for_file(path, Duration::from_secs(3));
    }

    /// What:
    /// Reads one chunk from the reader thread and handles its terminal questions.
    fn poll_once(
        &mut self,
        timeout: Duration,
    ) -> bool {
        let received = match self.receiver.as_ref() {
            Some(receiver) => receiver.recv_timeout(timeout),
            None => return false,
        };
        return match received {
            Ok(chunk) => {
                self.answer_queries(&chunk);
                self.raw.extend_from_slice(&chunk);
                true
            }
            Err(RecvTimeoutError::Timeout) => false,
            Err(RecvTimeoutError::Disconnected) => false,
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
        self.scan.extend_from_slice(chunk);
        loop {
            let mut best: Option<(usize, usize, Vec<u8>)> = None;
            for (query, response) in QUERIES {
                if let Some(position) = find_bytes(&self.scan, query)
                    && best
                        .as_ref()
                        .is_none_or(|(start, _, _)| return position < *start)
                {
                    best = Some((position, position + query.len(), response.to_vec()));
                }
            }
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
                    break;
                }
            }
            let Some((start, end, response)) = best else {
                break;
            };
            if let Some(writer) = self.writer.as_mut() {
                let _ = writer.write_all(&response);
                let _ = writer.flush();
            }
            self.answered_queries += 1;
            self.scan.drain(..end);
            let _ = start;
        }
        if self.scan.len() > 64 {
            let keep: usize = self.scan.len() - 64;
            self.scan.drain(..keep);
        }
    }

    /// What:
    /// Waits until no new output arrives for the given quiet time.
    pub fn wait_quiet(
        &mut self,
        quiet: Duration,
    ) {
        let deadline: Instant = Instant::now() + Duration::from_secs(4);
        loop {
            let now: Instant = Instant::now();
            if now >= deadline {
                break;
            }
            let remaining: Duration = deadline.duration_since(now);
            let wait: Duration = if quiet < remaining { quiet } else { remaining };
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
        let deadline: Instant = Instant::now() + timeout;
        loop {
            let start: usize = offset.min(self.raw.len());
            let text: String = String::from_utf8_lossy(&self.raw[start..]).to_string();
            if text.contains(needle) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            self.poll_once(Duration::from_millis(20));
        }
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
        let _ = &self.home_owner;
    }
}
