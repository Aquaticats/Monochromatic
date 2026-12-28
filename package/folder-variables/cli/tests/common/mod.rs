#![allow(dead_code)]
//! What:
//! A disposable home and a real shell in a pseudo-terminal for the hook tests.
//! Why:
//! Typing into the three real shells is the only way to prove that `cd project && command` works
//! and that an unchanged prompt starts no program.

/// Import the file functions.
use std::fs;
/// Import reading and writing the terminal.
use std::io::{
    Read,
    Write,
};
/// Import the Unix file mode bits and symlink.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the channel from the terminal reader thread.
use std::sync::mpsc::{
    self,
    Receiver,
    RecvTimeoutError,
};
/// Import the thread for reading the terminal.
use std::thread;
/// Import time limits.
use std::time::{
    Duration,
    Instant,
};

/// Import the shell names and prompt marks.
use folder_variables::doing_what_is_asked::offering_to_every_shell::{
    shell_with_a_hook,
    tool,
};
use folder_variables::shells::Shell;
use monochromatic_putting_a_hook_into_every_shell::settings_files_of_shells::SettingsFile;
use monochromatic_putting_a_hook_into_every_shell::the_line_of_a_shell::line_for;

/// Import portable-pty's terminal types.
use portable_pty::{
    Child,
    CommandBuilder,
    MasterPty,
    PtySize,
    native_pty_system,
};

/// Import the disposable folder maker.
use tempfile::TempDir;

/// The control of the bash hook's speed tests.
pub mod starting_the_smallest_program;

/// What:
/// The line that loads the hook in one shell.
/// Why:
/// A test writes it into the start file it gives the shell.
pub fn hook_line(shell: Shell) -> String {
    return line_for(&tool(), shell_with_a_hook(shell));
}

/// What:
/// Writes the current line of folder-variables into all four start files of a world.
/// Why:
/// A test of something else can start from a computer whose shells have the hook.
pub fn install_hook_lines(world: &World) {
    let variable = |name: &str| -> Option<std::ffi::OsString> {
        return match name {
            "XDG_CONFIG_HOME" => Some(world.home.join(".config").into_os_string()),
            "ZDOTDIR" => Some(world.home.clone().into_os_string()),
            _ => None,
        };
    };
    for shell in shells() {
        let file = SettingsFile::of(shell_with_a_hook(shell), &world.home, variable)
            .expect("names the start file");
        file.add_the_line(&tool()).expect("add the line");
    }
}

/// What:
/// The start file that belongs to one shell in a world.
/// Why:
/// Tests of init check the file that the line is written into.
pub fn start_file_of(
    world: &World,
    shell: Shell,
) -> PathBuf {
    return match shell {
        Shell::Bash => world.home.join(".bashrc"),
        Shell::Zsh => world.home.join(".zshrc"),
        Shell::Fish => world.home.join(".config").join("fish").join("config.fish"),
        Shell::Pwsh => world
            .home
            .join(".config")
            .join("powershell")
            .join("Microsoft.PowerShell_profile.ps1"),
    };
}

/// What:
/// Finds an executable program on PATH.
/// Why:
/// A test that installs into real shells needs their real paths.
pub fn program_on_path(name: &str) -> PathBuf {
    let Some(path_value) = std::env::var_os("PATH") else {
        panic!("PATH is not set, so {name} cannot be found");
    };
    for folder in std::env::split_paths(&path_value) {
        let candidate: PathBuf = folder.join(name);
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_file()
            && (metadata.permissions().mode() & 0o111) != 0
        {
            return candidate;
        }
    }
    panic!("{name} is not installed on PATH");
}

/// The prompt every test shell prints.
pub const PROMPT: &str = "P> ";
/// The mark a shell prints after a command finishes.
pub const PROMPT_READY: &str = "\x1b]99;ready\x07";
/// How long a test waits for the shell to answer.
/// Why:
/// A loaded computer can take longer than a quiet one to start PowerShell.
const WAIT_LIMIT: Duration = Duration::from_secs(30);

/// What:
/// Finds the real PowerShell 7 program.
/// Why:
/// The tests type into a real pwsh,
/// either from PATH or from the checkout's toolchain folder.
pub fn pwsh_binary() -> PathBuf {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(path_value) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&path_value));
    }
    if let Some(checkout_root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3) {
        folders.push(checkout_root.join(".cache").join("chromapm-bin"));
    }
    for directory in folders {
        let candidate: PathBuf = directory.join("pwsh");
        if let Ok(metadata) = fs::metadata(&candidate)
            && metadata.is_file()
            && (metadata.permissions().mode() & 0o111) != 0
        {
            return candidate;
        }
    }
    panic!(
        "pwsh is not installed: it is on neither PATH nor this checkout's .cache/chromapm-bin; install it with `pants --no-pantsd run //:chromapm.install` in the repository root"
    );
}

/// What:
/// Quotes one text as a PowerShell single-quoted literal.
/// Why:
/// Fixture paths and test values go into commands typed into pwsh.
pub fn pwsh_quote(text: &str) -> String {
    return format!("'{}'", text.replace('\'', "''"));
}

/// What:
/// The shells every hook test runs in.
/// Why:
/// Each hook promise is checked in bash,
/// zsh,
/// fish and PowerShell.
pub fn shells() -> [Shell; 4] {
    return [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::Pwsh];
}

/// What:
/// The command that prints one variable as `VAL=<value>`.
/// Why:
/// Every shell states its variable differently.
pub fn print_var_command(
    shell: Shell,
    name: &str,
) -> String {
    return match shell {
        Shell::Pwsh => format!("Write-Output \"VAL=<$env:{name}>\""),
        Shell::Bash | Shell::Zsh | Shell::Fish => {
            format!("printf 'VAL=<%s>\\n' \"${name}\"")
        }
    };
}

/// What:
/// The command that sets one variable to a fixed text.
/// Why:
/// A person's command has its own syntax in each shell.
pub fn set_var_command(
    shell: Shell,
    name: &str,
    value: &str,
) -> String {
    return match shell {
        Shell::Bash | Shell::Zsh => {
            let escaped: String = value.replace('\'', "'\\''");
            format!("export {name}='{escaped}'")
        }
        Shell::Fish => {
            let escaped: String = value.replace('\\', "\\\\").replace('\'', "\\'");
            format!("set -gx {name} '{escaped}'")
        }
        Shell::Pwsh => format!("$env:{name} = {}", pwsh_quote(value)),
    };
}

/// What:
/// The command that removes one variable.
/// Why:
/// Unsetting has its own syntax in each shell.
pub fn unset_var_command(
    shell: Shell,
    name: &str,
) -> String {
    return match shell {
        Shell::Bash | Shell::Zsh => format!("unset {name}"),
        Shell::Fish => format!("set -e -g {name}"),
        Shell::Pwsh => format!("$env:{name} = $null"),
    };
}

/// What:
/// The command that writes one variable's exact text to a file.
/// Why:
/// The value-with-shell-signs test compares the bytes the shell holds.
pub fn write_var_to_file_command(
    shell: Shell,
    name: &str,
    path: &Path,
) -> String {
    let path_text: String = path.display().to_string();
    return match shell {
        Shell::Pwsh => format!(
            "[System.IO.File]::WriteAllText({}, $env:{name}, [System.Text.UTF8Encoding]::new($false))",
            pwsh_quote(&path_text)
        ),
        Shell::Bash | Shell::Zsh | Shell::Fish => {
            format!("printf '%s' \"${name}\" > {}", pwsh_quote(&path_text))
        }
    };
}

/// What:
/// A command that succeeds and does nothing.
/// Why:
/// A prompt check after an ordinary command must start no program.
pub fn noop_command(shell: Shell) -> String {
    return match shell {
        Shell::Pwsh => String::from("$null = 1"),
        Shell::Bash | Shell::Zsh | Shell::Fish => String::from("true"),
    };
}

/// The terminal questions fish may ask,
/// with the answers it accepts.
const QUERIES: [(&[u8], &[u8]); 7] = [
    (b"\x1b]11;?\x1b\\", b"\x1b]11;rgb:0000/0000/0000\x1b\\"),
    (b"\x1b]11;?\x07", b"\x1b]11;rgb:0000/0000/0000\x1b\\"),
    (b"\x1b]10;?\x1b\\", b"\x1b]10;rgb:ffff/ffff/ffff\x1b\\"),
    (b"\x1b]10;?\x07", b"\x1b]10;rgb:ffff/ffff/ffff\x1b\\"),
    (b"\x1b[6n", b"\x1b[1;1R"),
    (b"\x1b[c", b"\x1b[?62;22c"),
    (b"\x1b[0c", b"\x1b[?62;22c"),
];

/// What:
/// A disposable home folder and the binary under test.
/// Why:
/// Every test gets its own home,
/// allowed file and project folders.
pub struct World {
    /// The disposable folder,
    /// deleted when the world drops.
    _temp: TempDir,
    /// The home folder of the shell.
    pub home: PathBuf,
    /// The folder with the program on PATH.
    pub bin: PathBuf,
    /// The path of the built binary.
    pub binary: PathBuf,
}

/// What:
/// Makes a world with an optional allowed file.
/// Why:
/// Most tests start from a home where the allowed file already exists.
pub fn world(allowed: Option<&str>) -> World {
    let temp: TempDir = tempfile::Builder::new()
        .prefix("folder-variables-test-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("make the disposable test folder");
    let home: PathBuf = temp.path().join("home");
    let bin: PathBuf = home.join("bin");
    let config: PathBuf = home.join(".config").join("folder-variables");
    let state: PathBuf = home.join("state");
    fs::create_dir_all(&bin).expect("make bin folder");
    fs::create_dir_all(&config).expect("make config folder");
    fs::create_dir_all(&state).expect("make state folder");
    let binary: PathBuf = PathBuf::from(env!("CARGO_BIN_EXE_folder-variables"));
    symlink(&binary, bin.join("folder-variables")).expect("link the binary on PATH");
    if let Some(text) = allowed {
        fs::write(config.join("allowed.jsonc"), text).expect("write allowed file");
    }
    return World {
        _temp: temp,
        home,
        bin,
        binary,
    };
}

/// What:
/// Makes a folder under the world's home and returns it.
/// Why:
/// The tests put project folders under the home so `~/...` patterns match.
pub fn folder(
    world: &World,
    relative: &str,
) -> PathBuf {
    let path: PathBuf = world.home.join(relative);
    fs::create_dir_all(&path).expect("make folder");
    return path;
}

/// What:
/// Writes a project's `.folder-variables.jsonc` in a folder.
/// Why:
/// The hook reads the nearest file from the current folder upwards.
pub fn write_project(
    folder: &Path,
    text: &str,
) {
    fs::write(folder.join(".folder-variables.jsonc"), text).expect("write project file");
}

/// What:
/// Replaces the binary on the shell's PATH with a script that logs each start.
/// Why:
/// A prompt without a change must log no start.
pub fn log_starts(world: &World) -> PathBuf {
    let log: PathBuf = world.home.join("starts.log");
    let script: String = format!(
        "#!/bin/sh\nprintf 'started\\n' >> {}\nexec {} \"$@\"\n",
        world.home.join("starts.log").display(),
        world.binary.display()
    );
    let place: PathBuf = world.bin.join("folder-variables");
    let _ = fs::remove_file(&place);
    fs::write(&place, script).expect("write logging wrapper");
    let mut permissions = fs::metadata(&place).expect("stat wrapper").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&place, permissions).expect("make wrapper executable");
    return log;
}

/// What:
/// A live shell process in a pseudo-terminal.
/// Why:
/// Tests type commands and read what the shell prints.
pub struct Session {
    /// The terminal child.
    child: Option<Box<dyn Child + Send + Sync>>,
    /// The writing side of the terminal.
    writer: Option<Box<dyn Write + Send>>,
    /// Keep the master side alive while reading.
    _master: Option<Box<dyn MasterPty + Send>>,
    /// What the reader thread sends.
    receiver: Option<Receiver<Vec<u8>>>,
    /// Everything printed so far.
    raw: Vec<u8>,
    /// Bytes not yet searched for terminal questions.
    scan: Vec<u8>,
}

/// What:
/// The answer of a shell to one command line.
/// Why:
/// The caller needs the text since that line was typed to check its result.
pub struct Answer {
    /// Everything the shell printed while this line ran.
    pub text: String,
}

impl Session {
    /// What:
    /// Starts one shell in a pseudo-terminal with the hook loaded.
    /// Why:
    /// The tests pass lines loaded before or after the hook to check both orders.
    pub fn start(
        shell: Shell,
        world: &World,
        before_hook: &[String],
        after_hook: &[String],
    ) -> Session {
        return Session::start_with_prompt(shell, world, before_hook, after_hook, PROMPT);
    }

    /// What:
    /// Starts one shell and waits for its own prompt text.
    /// Why:
    /// A person's `fish_prompt` replaces the test prompt.
    pub fn start_with_prompt(
        shell: Shell,
        world: &World,
        before_hook: &[String],
        after_hook: &[String],
        prompt: &str,
    ) -> Session {
        let path: PathBuf = start_file(world, shell, before_hook, after_hook, prompt);
        let program: String = match shell {
            Shell::Bash => String::from("bash"),
            Shell::Zsh => String::from("zsh"),
            Shell::Fish => String::from("fish"),
            Shell::Pwsh => pwsh_binary().display().to_string(),
        };
        let arguments: Vec<String> = match shell {
            Shell::Bash => vec![
                String::from("--noprofile"),
                String::from("--rcfile"),
                path.display().to_string(),
                String::from("-i"),
            ],
            Shell::Zsh | Shell::Fish => vec![String::from("-i")],
            Shell::Pwsh => vec![
                String::from("-NoLogo"),
                String::from("-NoProfile"),
                String::from("-NoExit"),
                String::from("-Command"),
                format!(". {}", pwsh_quote(&path.display().to_string())),
            ],
        };
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 160,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("open pseudo-terminal");
        let mut command = CommandBuilder::new(program);
        command.env_clear();
        command.env("HOME", world.home.display().to_string());
        let mut path_folders: Vec<String> = vec![world.bin.display().to_string()];
        if let Some(parent) = pwsh_binary().parent() {
            path_folders.push(parent.display().to_string());
        }
        path_folders.push(String::from("/usr/bin"));
        path_folders.push(String::from("/bin"));
        command.env("PATH", path_folders.join(":"));
        command.env(
            "XDG_CONFIG_HOME",
            world.home.join(".config").display().to_string(),
        );
        command.env(
            "XDG_STATE_HOME",
            world.home.join("state").display().to_string(),
        );
        command.env(
            "XDG_DATA_HOME",
            world.home.join("data").display().to_string(),
        );
        command.env("ZDOTDIR", world.home.display().to_string());
        command.env("TERM", "xterm-256color");
        command.env("LANG", "C.UTF-8");
        command.env("POWERSHELL_TELEMETRY_OPTOUT", "1");
        command.env("POWERSHELL_UPDATECHECK", "Off");
        command.env("USER", "test");
        command.env("LOGNAME", "test");
        command.env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", world.home.join("no-bus").display()),
        );
        command.cwd(&world.home);
        for argument in &arguments {
            command.arg(argument);
        }
        let child = pair.slave.spawn_command(command).expect("start the shell");
        let reader = pair.master.try_clone_reader().expect("clone pty reader");
        let writer = pair.master.take_writer().expect("take pty writer");
        drop(pair.slave);
        let (sender, receiver) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            let mut tty = reader;
            let mut buffer: [u8; 4096] = [0; 4096];
            loop {
                match tty.read(&mut buffer) {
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
        let mut session = Session {
            child: Some(child),
            writer: Some(writer),
            _master: Some(pair.master),
            receiver: Some(receiver),
            raw: Vec::new(),
            scan: Vec::new(),
        };
        session.wait_for(prompt, WAIT_LIMIT);
        session.wait_quiet(Duration::from_millis(150));
        return session;
    }

    /// What:
    /// Types one line and waits for the next prompt mark.
    /// Why:
    /// The mark is printed after the shell finishes the line.
    pub fn type_line(
        &mut self,
        line: &str,
    ) -> Answer {
        let mark: usize = self.raw.len();
        if let Some(writer) = self.writer.as_mut() {
            writer.write_all(line.as_bytes()).expect("write line");
            writer.write_all(b"\r").expect("write enter");
            writer.flush().expect("flush terminal");
        }
        let started: Instant = Instant::now();
        while started.elapsed() < WAIT_LIMIT {
            if self.since(mark).contains(PROMPT_READY) {
                break;
            }
            if !self.poll(Duration::from_millis(20))
                && started.elapsed() > Duration::from_millis(200)
            {
                continue;
            }
        }
        if !self.since(mark).contains(PROMPT_READY) {
            panic!(
                "shell did not show its prompt mark after {line:?}: {}",
                self.since(mark)
            );
        }
        self.wait_quiet(Duration::from_millis(60));
        return Answer {
            text: self.since(mark),
        };
    }

    /// What:
    /// Waits until a text appears in what the shell printed.
    /// Why:
    /// A test checks each condition after the shell has answered it.
    pub fn wait_for(
        &mut self,
        needle: &str,
        limit: Duration,
    ) {
        let started: Instant = Instant::now();
        while started.elapsed() < limit {
            if String::from_utf8_lossy(&self.raw).contains(needle) {
                return;
            }
            self.poll(Duration::from_millis(20));
        }
        panic!(
            "shell did not print {needle:?} within the limit: {}",
            String::from_utf8_lossy(&self.raw)
        );
    }

    /// What:
    /// Waits until no new output arrives for a quiet period.
    /// Why:
    /// A prompt that starts no program prints nothing more.
    pub fn wait_quiet(
        &mut self,
        quiet: Duration,
    ) {
        let deadline: Instant = Instant::now() + Duration::from_secs(3);
        loop {
            let now = Instant::now();
            if now >= deadline {
                return;
            }
            let remaining = deadline.duration_since(now);
            let wait = if quiet < remaining { quiet } else { remaining };
            if !self.poll(wait) {
                return;
            }
        }
    }

    /// What:
    /// The text printed after a mark.
    /// Why:
    /// Expected output from an earlier line must not count.
    pub fn since(
        &self,
        mark: usize,
    ) -> String {
        return String::from_utf8_lossy(&self.raw[mark..]).into_owned();
    }

    /// Reads one chunk and answers fish's terminal questions.
    fn poll(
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
            Err(RecvTimeoutError::Timeout) | Err(RecvTimeoutError::Disconnected) => false,
        };
    }

    /// Answers the terminal questions found in a new chunk.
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
            let Some((_, end, response)) = best else {
                break;
            };
            if let Some(writer) = self.writer.as_mut() {
                let _ = writer.write_all(&response);
                let _ = writer.flush();
            }
            self.scan.drain(..end);
        }
        if self.scan.len() > 64 {
            let keep = self.scan.len() - 64;
            self.scan.drain(..keep);
        }
    }
}

impl Drop for Session {
    /// Stops the shell and lets go of the terminal.
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.writer = None;
        self._master = None;
        self.receiver = None;
    }
}

/// Writes the start file of one shell.
fn start_file(
    world: &World,
    shell: Shell,
    before_hook: &[String],
    after_hook: &[String],
    prompt: &str,
) -> PathBuf {
    let (first, marker, hook, path): (String, String, String, PathBuf) = match shell {
        Shell::Bash => (
            format!("PS1='{prompt}'\nHISTFILE=/dev/null\n"),
            String::from(
                "__test_mark_prompt() { printf '\\033]99;ready\\007'; }\nif [[ ${PROMPT_COMMAND[*]-} != *__test_mark_prompt* ]]; then\n  if [[ $(declare -p PROMPT_COMMAND 2> /dev/null) == 'declare -a'* ]]; then\n    PROMPT_COMMAND+=(__test_mark_prompt)\n  else\n    PROMPT_COMMAND=\"${PROMPT_COMMAND:+$PROMPT_COMMAND$'\\n'}__test_mark_prompt\"\n  fi\nfi\n",
            ),
            hook_line(shell),
            world.home.join("bashrc"),
        ),
        Shell::Zsh => (
            format!("PS1='{prompt}'\nHISTFILE=/dev/null\nHISTSIZE=0\nSAVEHIST=0\n"),
            String::from(
                "__test_mark_prompt() { print -rn -- $'\\e]99;ready\\a'; }\nprecmd_functions+=(__test_mark_prompt)\n",
            ),
            hook_line(shell),
            world.home.join(".zshrc"),
        ),
        Shell::Fish => (
            String::from("function fish_greeting; end\n"),
            String::from(
                "function __test_mark_prompt --on-event fish_prompt\n  printf '\\e]99;ready\\a'\nend\n",
            ),
            hook_line(shell),
            world.home.join(".config").join("fish").join("config.fish"),
        ),
        Shell::Pwsh => (
            String::new(),
            String::new(),
            hook_line(shell),
            world.home.join("pwsh_start.ps1"),
        ),
    };
    let prompt_line: String = match shell {
        Shell::Fish => format!("function fish_prompt; printf '{prompt}'; end\n"),
        Shell::Pwsh => format!(
            "function global:prompt {{ return \"`e]99;ready`a\" + {} }}\n",
            pwsh_quote(prompt)
        ),
        Shell::Bash | Shell::Zsh => String::new(),
    };
    let mut text: String = first;
    text.push_str(&prompt_line);
    for line in before_hook {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str(&marker);
    text.push_str(&hook);
    text.push('\n');
    for line in after_hook {
        text.push_str(line);
        text.push('\n');
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make start file folder");
    }
    fs::write(&path, text).expect("write start file");
    return path;
}

/// Finds a byte sequence inside a byte slice.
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
