//! What:
//! The controls of `chromapm init` and `chromapm doctor`:
//! the lines `init` puts into the start files of a home of their own,
//! the hook they give to real bash,
//! zsh and fish started without a prompt,
//! the list offered once while no shell has the line,
//! and the old `.cache/path` line the doctor names.
//! Why:
//! A hook is only proven when the real shell loads the line `init` wrote in a home of its own,
//! and no control may read or write the start files of this account.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // init-puts-its-hook-into-every-shell.test.ts
//! expect(runInitEveryShell(home)).toBe(0);
//! expect(runRealShellWithoutAPrompt(shell, home)).toContain('@@TOOL:project');
//! ```

/// What:
/// The disposable checkout and the names of the real shells this test starts.
/// Why:
/// Its fixture owns the home,
/// the state folder and the checkout,
/// and its helpers find the real bash,
/// zsh,
/// fish and pwsh on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shellHooks from './shell_hooks/mod.ts';
/// ```
#[path = "shell_hooks/mod.rs"]
mod shell_hooks;

/// What:
/// File-system operations and the link that puts the built program on the search path.
/// Why:
/// Each test writes start files and links the built `chromapm` into the fixture's own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync, symlinkSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The borrowed and owned path types.
/// Why:
/// The fixture folders and start files are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Starting a child program and reading its two streams and its exit status.
/// Why:
/// Every control runs the built `chromapm` or a real shell with an environment of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
/// The comment `chromapm init` writes above its line.
/// Why:
/// Each start file is checked for the line and for the comment that explains it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = "# Puts a checkout's folders on PATH after cd. To change that, type: chromapm init";
/// ```
const COMMENT: &str =
    "# Puts a checkout's folders on PATH after cd. To change that, type: chromapm init";

/// What:
/// The names of the four shells in the order every control runs them.
/// Why:
/// All four start files are checked,
/// and the controls that start a shell without a prompt start bash,
/// zsh and fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['fish', 'bash', 'zsh', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["fish", "bash", "zsh", "pwsh"];

/// What:
/// The search path that finds the built `chromapm` and all four real shells.
/// Why:
/// `init --every-shell` offers every shell whose program is on `PATH`,
/// and the hook line finds `chromapm` there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPath(fixture: Fixture): string {
///   const folders = [fixture.personBin, ...shellProgramParents, '/usr/bin', '/bin'];
///   return folders.join(':');
/// }
/// ```
fn search_path(fixture: &shell_hooks::Fixture) -> String {
    let mut folders: Vec<PathBuf> = vec![fixture.person_bin.clone()];
    for name in ["bash", "zsh", "fish"] {
        let program: PathBuf = PathBuf::from(shell_hooks::program_path(name));
        if let Some(parent) = program.parent() {
            folders.push(parent.to_path_buf());
        }
    }
    let pwsh: PathBuf = PathBuf::from(shell_hooks::pwsh_binary());
    if let Some(parent) = pwsh.parent() {
        folders.push(parent.to_path_buf());
    }
    folders.push(PathBuf::from("/usr/bin"));
    folders.push(PathBuf::from("/bin"));
    return std::env::join_paths(folders)
        .expect("join the search path")
        .into_string()
        .expect("the search path is text");
}

/// What:
/// Links the built `chromapm` into the fixture's person folder.
/// Why:
/// The line in a start file checks that `chromapm` is on `PATH` before it calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putChromapmOnPath(fixture: Fixture): void {
///   symlinkSync(process.env.CARGO_BIN_EXE_chromapm, join(fixture.personBin, 'chromapm'));
/// }
/// ```
fn put_chromapm_on_path(fixture: &shell_hooks::Fixture) {
    let link: PathBuf = fixture.person_bin.join("chromapm");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_chromapm"), &link)
        .expect("link the built chromapm into the fixture's person folder");
}

/// What:
/// The path where an install keeps its newest `chromapm` copy under the fixture's data home.
/// Why:
/// `init` links `~/.local/bin/chromapm` to that copy when `chromapm` is not found on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newestInstalledCopy = (fixture: Fixture) =>
///   join(fixture.home, '.local/share/monochromatic-dev/toolchain/chromapm/current/chromapm');
/// ```
fn newest_installed_copy(fixture: &shell_hooks::Fixture) -> PathBuf {
    return fixture
        .home
        .join(".local")
        .join("share")
        .join("monochromatic-dev")
        .join("toolchain")
        .join("chromapm")
        .join("current")
        .join("chromapm");
}

/// What:
/// Writes an installed `chromapm` copy at the newest copy's path that is the built program.
/// Why:
/// A control needs the copy `init` links to before it can prove a new terminal finds `chromapm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function put_newest_chromapm_copy(fixture: Fixture): string {
///   const copy = newestInstalledCopy(fixture);
///   mkdirSync(dirname(copy), { recursive: true });
///   symlinkSync(process.env.CARGO_BIN_EXE_chromapm, copy);
///   return copy;
/// }
/// ```
fn put_newest_chromapm_copy(fixture: &shell_hooks::Fixture) -> PathBuf {
    let copy: PathBuf = newest_installed_copy(fixture);
    let folder: PathBuf = copy
        .parent()
        .expect("the newest copy stands in a folder")
        .to_path_buf();
    fs::create_dir_all(&folder).expect("make the newest copy's folder");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_chromapm"), &copy)
        .expect("put the built chromapm at the newest copy's path");
    return copy;
}

/// What:
/// The link `init` makes in the fixture person's `~/.local/bin`.
/// Why:
/// A new terminal finds `chromapm` through this link when it is on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const personBinLink = (fixture: Fixture) => join(fixture.home, '.local/bin/chromapm');
/// ```
fn person_bin_link(fixture: &shell_hooks::Fixture) -> PathBuf {
    return fixture
        .home
        .join(".local")
        .join("bin")
        .join("chromapm");
}

/// What:
/// Both streams of a child as one text,
/// for a diagnostic that may be on either.
/// Why:
/// `init` writes its answer on standard output and its remarks on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bothStreams = (output: Output) => output.stdout.toString() + output.stderr.toString();
/// ```
fn both_streams(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// Runs the built `chromapm` in the fixture's home with its own search path.
/// Why:
/// A control must not read this account's home,
/// state folder or configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runChromapm(fixture: Fixture, args: string[]): Output {
///   return spawnSync(env.CARGO_BIN_EXE_chromapm, args, { env: { HOME: fixture.home, PATH: searchPath(fixture), ... }, encoding: 'buffer' });
/// }
/// ```
fn run_chromapm(
    fixture: &shell_hooks::Fixture,
    arguments: &[&str],
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .args(arguments)
        .current_dir(&fixture.outside)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("XDG_CONFIG_HOME", fixture.home.join(".config"))
        .env("ZDOTDIR", &fixture.home)
        .env("PATH", search_path(fixture))
        .env("TERM", "dumb")
        .env("LANG", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run chromapm");
}

/// What:
/// Answers the start file of one shell under the fixture's home.
/// Why:
/// The controls read the line `init` wrote and check the doctor's finding names the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFile(fixture: Fixture, shell: string): string {
///   if (shell === 'bash') return join(fixture.home, '.bashrc');
///   if (shell === 'zsh') return join(fixture.home, '.zshrc');
///   if (shell === 'fish') return join(fixture.home, '.config/fish/config.fish');
///   return join(fixture.home, '.config/powershell/Microsoft.PowerShell_profile.ps1');
/// }
/// ```
fn start_file(
    fixture: &shell_hooks::Fixture,
    shell: &str,
) -> PathBuf {
    return match shell {
        "bash" => fixture.home.join(".bashrc"),
        "zsh" => fixture.home.join(".zshrc"),
        "fish" => fixture
            .home
            .join(".config")
            .join("fish")
            .join("config.fish"),
        "pwsh" => fixture
            .home
            .join(".config")
            .join("powershell")
            .join("Microsoft.PowerShell_profile.ps1"),
        _ => panic!("unknown shell {shell}"),
    };
}

/// What:
/// Runs one real shell without a prompt,
/// reading the start file as an agent's program does,
/// and runs a command of the fixture's checkout.
/// Why:
/// The hook counts in shells without a prompt,
/// and only a real shell proves the written line gives the checkout's folder there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithoutAPrompt(fixture: Fixture, shell: string, project: string): Output {
///   const script = shell === 'fish' ? `cd ${project}; project-tool` : `. "$HOME/.${shell}rc"; cd ${project} && project-tool`;
///   return spawnSync(programPath(shell), shell === 'bash' ? ['--noprofile','--norc','-c', script] : ['-f','-c', script], { env });
/// }
/// ```
fn run_without_a_prompt(
    fixture: &shell_hooks::Fixture,
    shell: &str,
) -> Output {
    let project: String = fixture.project.display().to_string();
    if shell == "pwsh" {
        let profile: String = start_file(fixture, shell)
            .display()
            .to_string()
            .replace('\'', "''");
        let mut command = Command::new(shell_hooks::pwsh_binary());
        command.args([
            "-NoLogo",
            "-NoProfile",
            "-Command",
            &format!(
                ". '{profile}'; Set-Location -LiteralPath '{project}'; project-tool"
            ),
        ]);
        return command
            .env_clear()
            .env("HOME", &fixture.home)
            .env("XDG_STATE_HOME", &fixture.state)
            .env("XDG_CONFIG_HOME", fixture.home.join(".config"))
            .env("ZDOTDIR", &fixture.home)
            .env("PATH", search_path(fixture))
            .env("TERM", "dumb")
            .env("LANG", "C.UTF-8")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .expect("start the real shell");
    }
    let program: String = shell_hooks::program_path(shell);
    let mut command: Command = match shell {
        "bash" => {
            let mut command = Command::new(program);
            command.args([
                "--noprofile",
                "--norc",
                "-c",
                &format!(". \"$HOME/.bashrc\"; cd {project} && project-tool"),
            ]);
            command
        }
        "zsh" => {
            let mut command = Command::new(program);
            command.args([
                "-f",
                "-c",
                &format!(". \"$HOME/.zshrc\"; cd {project} && project-tool"),
            ]);
            command
        }
        "fish" => {
            let mut command = Command::new(program);
            command.args(["-c", &format!("cd {project}; project-tool")]);
            command
        }
        _ => panic!("no shell without a prompt for {shell}"),
    };
    return command
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("XDG_CONFIG_HOME", fixture.home.join(".config"))
        .env("ZDOTDIR", &fixture.home)
        .env("PATH", search_path(fixture))
        .env("TERM", "dumb")
        .env("LANG", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("start the real shell");
}

/// What:
/// `init --every-shell` writes the comment and the line into each of the four start files,
/// and real bash,
/// zsh and fish started without a prompt find the checkout's command.
/// Why:
/// The line must work in a shell without a prompt,
/// and each shell reads its own start file.
#[test]
fn init_every_shell_writes_lines_the_four_real_shells_load_without_a_prompt() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    put_chromapm_on_path(&fixture);
    let done = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        done.status.success(),
        "init --every-shell failed: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    for shell in SHELLS {
        let file: PathBuf = start_file(&fixture, shell);
        let text: String = fs::read_to_string(&file).expect("read the start file init wrote");
        assert!(text.contains(COMMENT), "{shell}: {text}");
        assert!(
            text.contains(&format!("chromapm init {shell}")),
            "{shell}: {text}"
        );
    }
    for shell in ["bash", "zsh", "fish"] {
        let output: Output = run_without_a_prompt(&fixture, shell);
        assert!(
            output.status.success(),
            "{shell} without a prompt failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let printed: String = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(
            printed.contains("@@TOOL:project"),
            "{shell} without a prompt did not find the checkout's command: {printed:?} {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// What:
/// A hand-written line with the old `chromapm hook` command is replaced by the new line,
/// and `--no-shell` takes every line out again.
/// Why:
/// The old command is gone,
/// so its line would fail after an update,
/// and removing the hook must leave the person's file as it was.
#[test]
fn init_replaces_an_old_hook_line_and_no_shell_takes_it_out() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    put_chromapm_on_path(&fixture);
    let bashrc: PathBuf = start_file(&fixture, "bash");
    fs::write(&bashrc, "one\neval \"$(chromapm hook bash)\"\ntwo\n").expect("write the old line");
    let done = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        done.status.success(),
        "init --every-shell failed: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    let replaced: String = fs::read_to_string(&bashrc).expect("read the replaced start file");
    assert!(!replaced.contains("chromapm hook"), "{replaced}");
    assert!(replaced.contains(COMMENT), "{replaced}");
    assert!(replaced.contains("chromapm init bash"), "{replaced}");
    assert!(
        replaced.contains("one\n") && replaced.contains("two\n"),
        "{replaced}"
    );
    let removed = run_chromapm(&fixture, &["init", "--no-shell"]);
    assert!(
        removed.status.success(),
        "init --no-shell failed: {}",
        String::from_utf8_lossy(&removed.stderr)
    );
    assert_eq!(
        fs::read_to_string(&bashrc).expect("read the start file after removal"),
        "one\ntwo\n"
    );
    for shell in SHELLS {
        if shell == "bash" {
            continue;
        }
        let file: PathBuf = start_file(&fixture, shell);
        let text: String = fs::read_to_string(&file).unwrap_or_default();
        assert!(
            !text.contains(&format!("chromapm init {shell}")),
            "{shell}: {text}"
        );
    }
}

/// What:
/// `init SHELL` prints the hook text of each of the four shells,
/// offers no list while piped,
/// and `init` without a terminal names the command that needs no question.
/// Why:
/// A start file pipes `init SHELL` into the shell,
/// so a non-terminal call must print the hook text and nothing else.
#[test]
fn init_shell_prints_the_hook_and_a_list_needs_a_terminal() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    put_chromapm_on_path(&fixture);
    let files: [(&str, &str); 4] = [
        ("bash", "chromapm.bash"),
        ("fish", "chromapm.fish"),
        ("pwsh", "chromapm.ps1"),
        ("zsh", "chromapm.zsh"),
    ];
    for (shell, file_name) in files {
        let answer: Output = run_chromapm(&fixture, &["init", shell]);
        assert!(
            answer.status.success(),
            "init {shell}: {}",
            String::from_utf8_lossy(&answer.stderr)
        );
        assert!(
            answer.stderr.is_empty(),
            "init {shell} wrote on standard error: {}",
            String::from_utf8_lossy(&answer.stderr)
        );
        let expected: String = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join("toolchain")
                .join("the_shell_hooks_of_a_checkouts_folder_list")
                .join(file_name),
        )
        .expect("read the hook text file");
        assert_eq!(String::from_utf8_lossy(&answer.stdout), expected, "{shell}");
    }
    let list: Output = run_chromapm(&fixture, &["init"]);
    assert_eq!(list.status.code(), Some(1));
    let words: String = String::from_utf8_lossy(&list.stderr).into_owned();
    assert!(
        words.contains("this list needs a person at a terminal"),
        "{words}"
    );
    assert!(words.contains("chromapm init --every-shell"), "{words}");
    let gone: Output = run_chromapm(&fixture, &["hook", "bash"]);
    assert!(!gone.status.success(), "the old hook verb is gone");
}

/// What:
/// `init --every-shell` links `~/.local/bin/chromapm` to the newest installed copy when `chromapm` is not on `PATH`,
/// and a new terminal of each of the four shells loads the hook.
/// Why:
/// The line in a start file only works when a new terminal finds `chromapm`,
/// and the link plus the folder the line adds to `PATH` must prove that in real shells.
#[test]
fn init_every_shell_links_the_newest_copy_and_each_real_shell_loads_its_hook() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let newest: PathBuf = put_newest_chromapm_copy(&fixture);
    let done = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        done.status.success(),
        "init --every-shell failed: {}",
        both_streams(&done)
    );
    let link: PathBuf = person_bin_link(&fixture);
    let target: PathBuf = fs::read_link(&link).expect("read ~/.local/bin/chromapm");
    assert_eq!(target, newest, "the link names the newest installed copy");
    let words: String = both_streams(&done);
    assert!(words.contains("~/.local/bin is not on PATH"), "{words}");
    for shell in SHELLS {
        let file: PathBuf = start_file(&fixture, shell);
        let shown: String = file
            .strip_prefix(&fixture.home)
            .expect("the start file is under the home")
            .display()
            .to_string();
        assert!(
            words.contains(&format!("~/{shown}")),
            "{shell}: the answer does not name its start file: {words}"
        );
    }
    for shell in SHELLS {
        let output: Output = run_without_a_prompt(&fixture, shell);
        assert!(
            output.status.success(),
            "{shell} without a prompt failed: {}",
            both_streams(&output)
        );
        let printed: String = both_streams(&output);
        assert!(
            printed.contains("@@TOOL:project"),
            "{shell} without a prompt did not find the checkout's command: {printed:?}"
        );
    }
    let clean: Output = run_chromapm(&fixture, &["doctor"]);
    assert!(
        clean.status.success(),
        "doctor failed after init: {}",
        both_streams(&clean)
    );
    assert!(
        String::from_utf8_lossy(&clean.stdout).contains("Everything is in order."),
        "{}",
        String::from_utf8_lossy(&clean.stdout)
    );
}

/// What:
/// A foreign file at `~/.local/bin/chromapm` is never replaced,
/// `init` names it,
/// and `doctor` reports that a start file's line finds no `chromapm` on the new terminal's `PATH`.
/// Why:
/// A person's file must survive,
/// and a hook whose program cannot be found must be named as a finding.
#[test]
fn init_names_a_foreign_file_at_the_link_and_doctor_reports_the_missing_program() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    put_newest_chromapm_copy(&fixture);
    let link: PathBuf = person_bin_link(&fixture);
    if let Some(folder) = link.parent() {
        fs::create_dir_all(folder).expect("make the person's bin folder");
    }
    fs::write(&link, "not our link\n").expect("write a foreign file where the link goes");
    let done = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        done.status.success(),
        "init --every-shell failed: {}",
        both_streams(&done)
    );
    let metadata = fs::symlink_metadata(&link).expect("inspect the foreign file");
    assert!(metadata.file_type().is_file(), "the foreign file stays a file");
    assert_eq!(
        fs::read_to_string(&link).expect("read the foreign file"),
        "not our link\n"
    );
    let words: String = both_streams(&done);
    assert!(
        words.contains("~/.local/bin/chromapm"),
        "the answer names the file that stayed: {words}"
    );
    let found: Output = run_chromapm(&fixture, &["doctor"]);
    assert_eq!(found.status.code(), Some(1));
    let finding: String = both_streams(&found);
    assert!(
        finding.contains("chromapm is not found on the PATH a new terminal begins with"),
        "{finding}"
    );
    assert!(
        finding.contains("bash: ~/.bashrc"),
        "the finding names the shell with the line: {finding}"
    );
}

/// What:
/// A second `init --every-shell` changes neither the link nor a start file,
/// and `init --no-shell` leaves the link and says so.
/// Why:
/// Making the same link twice must change nothing,
/// and the program stays usable after the hook is taken out.
#[test]
fn init_twice_changes_nothing_and_no_shell_leaves_the_link() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let newest: PathBuf = put_newest_chromapm_copy(&fixture);
    let first = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        first.status.success(),
        "first init --every-shell failed: {}",
        both_streams(&first)
    );
    let link: PathBuf = person_bin_link(&fixture);
    assert_eq!(
        fs::read_link(&link).expect("read the link the first run made"),
        newest
    );
    let before: Vec<Option<String>> = SHELLS
        .iter()
        .map(|shell| return fs::read_to_string(start_file(&fixture, shell)).ok())
        .collect();
    let second = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        second.status.success(),
        "second init --every-shell failed: {}",
        both_streams(&second)
    );
    assert_eq!(
        fs::read_link(&link).expect("read the link after the second run"),
        newest
    );
    let after: Vec<Option<String>> = SHELLS
        .iter()
        .map(|shell| return fs::read_to_string(start_file(&fixture, shell)).ok())
        .collect();
    assert_eq!(before, after, "the second run changes no start file");
    let removed = run_chromapm(&fixture, &["init", "--no-shell"]);
    assert!(
        removed.status.success(),
        "init --no-shell failed: {}",
        both_streams(&removed)
    );
    assert_eq!(
        fs::read_link(&link).expect("the link stays after --no-shell"),
        newest
    );
    let words: String = both_streams(&removed);
    assert!(
        words.contains("~/.local/bin/chromapm"),
        "--no-shell says that the link stays: {words}"
    );
    for shell in SHELLS {
        let text: String = fs::read_to_string(start_file(&fixture, shell)).unwrap_or_default();
        assert!(
            !text.contains(&format!("chromapm init {shell}")),
            "{shell}: {text}"
        );
    }
}

/// What:
/// `doctor` reports a clean home after `init --every-shell`,
/// says a start-file line that loads an old `.cache/path` file can be taken out,
/// and names the start file and line without naming `init` while the shell has its line.
/// Why:
/// The old path files go away,
/// and a person needs to know which start-file line to remove.
#[test]
fn doctor_names_a_start_file_line_that_loads_an_old_path_file() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    put_chromapm_on_path(&fixture);
    let done = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        done.status.success(),
        "init --every-shell failed: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    let clean: Output = run_chromapm(&fixture, &["doctor"]);
    assert!(
        clean.status.success(),
        "doctor failed after init: {}",
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(
        String::from_utf8_lossy(&clean.stdout).contains("Everything is in order."),
        "{}",
        String::from_utf8_lossy(&clean.stdout)
    );
    let bashrc: PathBuf = start_file(&fixture, "bash");
    let mut bash_text: String = fs::read_to_string(&bashrc).expect("read bash's start file");
    bash_text.push_str(". /work/checkout/.cache/path.bash\n");
    fs::write(&bashrc, &bash_text).expect("append the old path line");
    let bash_line: usize = bash_text
        .lines()
        .position(|line| return line.contains(".cache/path.bash"))
        .expect("the old line is there")
        + 1;
    let fish_config: PathBuf = start_file(&fixture, "fish");
    let mut fish_text: String = fs::read_to_string(&fish_config).expect("read fish's start file");
    fish_text.push_str("source /work/checkout/.cache/path.fish\n");
    fs::write(&fish_config, &fish_text).expect("append the old path line");
    let fish_line: usize = fish_text
        .lines()
        .position(|line| return line.contains(".cache/path.fish"))
        .expect("the old line is there")
        + 1;
    let found: Output = run_chromapm(&fixture, &["doctor"]);
    assert_eq!(found.status.code(), Some(1));
    let words: String = String::from_utf8_lossy(&found.stdout).into_owned();
    assert!(
        words.contains(&format!(
            "bash: ~/.bashrc line {bash_line} loads .cache/path.bash, which is no longer needed"
        )),
        "{words}"
    );
    assert!(
        words.contains(&format!(
            "fish: ~/.config/fish/config.fish line {fish_line} loads .cache/path.fish, which is no longer needed"
        )),
        "{words}"
    );
    assert!(words.contains("can be taken out"), "{words}");
    assert!(!words.contains("chromapm init"), "{words}");
    assert!(
        fs::read_to_string(&bashrc)
            .expect("read bash's start file")
            .contains(".cache/path.bash"),
        "doctor changes nothing"
    );
}

/// What:
/// `doctor` names the whole block around an old `.cache/path` line,
/// and names `chromapm init` only for a shell that has no line of `chromapm`.
/// Why:
/// A person removes the block the line belongs to,
/// and a shell that already has its line needs no instruction to add one.
#[test]
fn doctor_names_the_whole_old_path_block_and_names_init_only_without_the_line() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    put_chromapm_on_path(&fixture);
    let done = run_chromapm(&fixture, &["init", "--every-shell"]);
    assert!(
        done.status.success(),
        "init --every-shell failed: {}",
        both_streams(&done)
    );
    let bashrc: PathBuf = start_file(&fixture, "bash");
    let mut bash_text: String = fs::read_to_string(&bashrc).expect("read bash's start file");
    let block: &str = "# Loads the old PATH file.\nif [ -r /work/checkout/.cache/path.bash ]; then\n  . /work/checkout/.cache/path.bash\nfi\n";
    bash_text.push_str(block);
    fs::write(&bashrc, &bash_text).expect("append the old path block");
    let first: usize = bash_text
        .lines()
        .position(|line| return line.contains("# Loads the old PATH file."))
        .expect("the block comment is there")
        + 1;
    let last: usize = bash_text
        .lines()
        .position(|line| return line.trim() == "fi")
        .expect("the block end is there")
        + 1;
    let found = run_chromapm(&fixture, &["doctor"]);
    assert_eq!(found.status.code(), Some(1));
    let words: String = String::from_utf8_lossy(&found.stdout).into_owned();
    assert!(
        words.contains(&format!(
            "bash: ~/.bashrc lines {first}-{last} load .cache/path.bash, which is no longer needed"
        )),
        "{words}"
    );
    assert!(words.contains("can be taken out"), "{words}");
    assert!(!words.contains("chromapm init"), "{words}");
    let other = shell_hooks::fixture("scripts\n", true);
    let fish_config: PathBuf = start_file(&other, "fish");
    if let Some(folder) = fish_config.parent() {
        fs::create_dir_all(folder).expect("make fish's config folder");
    }
    fs::write(&fish_config, "source /work/checkout/.cache/path.fish\n")
        .expect("write an old path line without a chromapm line");
    let missing = run_chromapm(&other, &["doctor"]);
    assert_eq!(missing.status.code(), Some(1));
    let missing_words: String = String::from_utf8_lossy(&missing.stdout).into_owned();
    let old_fish_line: &str = missing_words
        .lines()
        .find(|line| return line.contains(".cache/path.fish"))
        .expect("the old fish line is named");
    assert!(old_fish_line.contains("can be taken out"), "{old_fish_line}");
    assert!(
        old_fish_line.contains("chromapm init"),
        "a shell without its line is told to run init: {old_fish_line}"
    );
}

/// What:
/// `doctor` without a terminal offers the list once in one sentence with `--every-shell`,
/// and does not offer it again on the next call.
/// Why:
/// An agent is not asked a question,
/// and a person at a terminal sees the list once.
#[test]
fn doctor_offers_the_list_once_without_a_terminal() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let first: Output = run_chromapm(&fixture, &["doctor"]);
    let first_words: String = String::from_utf8_lossy(&first.stderr).into_owned();
    assert!(
        first_words.contains("no shell has its hook yet"),
        "{first_words}"
    );
    assert!(
        first_words.contains("chromapm init --every-shell"),
        "{first_words}"
    );
    let second: Output = run_chromapm(&fixture, &["doctor"]);
    let second_words: String = String::from_utf8_lossy(&second.stderr).into_owned();
    assert!(
        !second_words.contains("no shell has its hook yet"),
        "{second_words}"
    );
}
