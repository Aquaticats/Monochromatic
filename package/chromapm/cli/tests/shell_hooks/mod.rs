#![allow(dead_code)]
//! What:
//! The disposable checkout and shell drivers the hook tests share.
//! Why:
//! Every control types into real bash,
//! zsh and fish sessions through their start files,
//! and the allowed list,
//! the checkout list and the person's own programs must belong to a fixture
//! rather than to this account.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shell-hooks/mod.ts
//! export function fixture(list: string, allowed: boolean): Fixture
//! export function runShell(fixture: Fixture, shell: string, env: Env, prelude: string, commands: string): string
//! ```

pub mod pwsh_terminal;

/// What:
/// `std::fs` is the standard library's file and directory functions.
/// Why:
/// The fixture writes lists,
/// start files and executable stand-ins,
/// and reads the trap marker back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, readFileSync, existsSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `std::io::Write` is the trait that gives a child's standard input a `write_all` method.
/// Why:
/// Each interactive shell reads its typed lines from standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `child.stdin.write(text)`.
/// ```
use std::io::Write;
/// What:
/// `PermissionsExt` adds the numeric Unix mode to file permissions.
/// Why:
/// The stand-in programs must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `Path` and `PathBuf` are borrowed and owned paths.
/// Why:
/// The fixture keeps its folders and builds the allowed list's path under the state folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Command`,
/// `Output` and `Stdio` start a child,
/// hold what it printed,
/// and say where its streams go.
/// Why:
/// The tests start the built `chromapm` binary and real shells.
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
/// `Duration` is a span of time used for bounded waits.
/// Why:
/// Every wait for a pwsh prompt has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout takes milliseconds.
/// ```
use std::time::Duration;

/// What:
/// A disposable checkout with a home,
/// a state folder,
/// a person's bin folder and a folder outside any checkout.
/// Why:
/// Every test builds one fixture so no control reads or writes the account's own files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { directory: TempDir; home: string; state: string; personBin: string; project: string; outside: string }
/// ```
pub struct Fixture {
    /// The owned temporary directory that keeps the fixture alive.
    pub directory: tempfile::TempDir,
    /// The home folder handed to every shell.
    pub home: PathBuf,
    /// The state folder handed through `XDG_STATE_HOME`.
    pub state: PathBuf,
    /// The person's own program folder,
    /// first on the fixture's `PATH`.
    pub person_bin: PathBuf,
    /// The checkout under test.
    pub project: PathBuf,
    /// A folder outside every checkout.
    pub outside: PathBuf,
}

/// What:
/// Writes one stand-in program that prints `marker` and does nothing else.
/// Why:
/// A command that ran from a folder proves that folder reached `PATH`,
/// with no other behavior to guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeExecutable(path: string, marker: string): void {
///   mkdirSync(dirname(path), { recursive: true });
///   writeFileSync(path, `#!/bin/sh\necho '${marker}'\n`);
///   chmodSync(path, 0o755);
/// }
/// ```
pub fn write_executable(
    path: &Path,
    marker: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make the stand-in's folder");
    }
    fs::write(path, format!("#!/bin/sh\necho '{marker}'\n")).expect("write the stand-in");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

/// What:
/// Creates a disposable fixture with its plan-less checkout,
/// its two programs and its allowed copy.
/// Why:
/// Most controls need the same two names in the person's folder and in the checkout's scripts folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(list: string, allowed: boolean): Fixture { return fixtureNamed(list, allowed, 'project'); }
/// ```
pub fn fixture(
    list: &str,
    allowed: bool,
) -> Fixture {
    return fixture_named(list, allowed, "project");
}

/// What:
/// Creates the same fixture with a chosen checkout folder name.
/// Why:
/// A checkout path with a tab or a deep path is the subject of its own control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureNamed(list: string, allowed: boolean, name: string): Fixture { ... }
/// ```
pub fn fixture_named(
    list: &str,
    allowed: bool,
    name: &str,
) -> Fixture {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let home = directory.path().join("home");
    let state = directory.path().join("state");
    let person_bin = directory.path().join("person-bin");
    let project = directory.path().join(name);
    let outside = directory.path().join("outside");
    for folder in [&home, &state, &person_bin, &project, &outside] {
        fs::create_dir_all(folder).expect("make a fixture folder");
    }
    fs::create_dir_all(project.join(".chromapm")).expect("make the list folder");
    fs::create_dir_all(project.join("scripts")).expect("make the scripts folder");
    fs::write(project.join(".chromapm").join("environment.list"), list)
        .expect("write the checkout list");
    write_executable(&person_bin.join("person-tool"), "@@TOOL:person");
    write_executable(&person_bin.join("both-tool"), "@@TOOL:both-person");
    write_executable(
        &project.join("scripts").join("project-tool"),
        "@@TOOL:project",
    );
    write_executable(
        &project.join("scripts").join("both-tool"),
        "@@TOOL:both-project",
    );
    if allowed {
        write_allowed_copy(&state, &project);
    }
    return Fixture {
        directory,
        home,
        state,
        person_bin,
        project,
        outside,
    };
}

/// What:
/// Answers the allowed copy's path for one checkout under a state folder.
/// Why:
/// The hook and the controls name the same file,
/// built from the checkout's physical path with its leading slash taken off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedFile(state: string, project: string): string {
///   const physical = realpathSync(project).slice(1);
///   return join(state, 'monochromatic-dev/allowed-lists', physical, 'list');
/// }
/// ```
pub fn allowed_file(
    state: &Path,
    project: &Path,
) -> PathBuf {
    let physical: PathBuf = fs::canonicalize(project).expect("resolve the checkout");
    let relative: &Path = physical.strip_prefix("/").unwrap_or(&physical);
    return state
        .join("monochromatic-dev")
        .join("allowed-lists")
        .join(relative)
        .join("list");
}

/// What:
/// Writes the checkout's list byte for byte at the allowed copy's path,
/// making its folders first.
/// Why:
/// This is the state `chromapm allow` and a person's `chromapm install` leave behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAllowedCopy(state: string, project: string): void {
///   const target = allowedFile(state, project);
///   mkdirSync(dirname(target), { recursive: true });
///   copyFileSync(join(project, '.chromapm/environment.list'), target);
/// }
/// ```
pub fn write_allowed_copy(
    state: &Path,
    project: &Path,
) {
    let target: PathBuf = allowed_file(state, project);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).expect("make the allowed list's folders");
    }
    let bytes: Vec<u8> = fs::read(project.join(".chromapm").join("environment.list"))
        .expect("read the checkout list");
    fs::write(target, bytes).expect("write the allowed copy");
}

/// What:
/// Makes the allowed list's folders without writing its file.
/// Why:
/// The allow-at-the-next-command control creates the file later from a shell command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareAllowedFolders(state: string, project: string): void {
///   mkdirSync(dirname(allowedFile(state, project)), { recursive: true });
/// }
/// ```
pub fn prepare_allowed_folders(
    state: &Path,
    project: &Path,
) {
    let target: PathBuf = allowed_file(state, project);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).expect("make the allowed list's folders");
    }
}

/// What:
/// Removes the allowed copy of one checkout.
/// Why:
/// Tests of a forbidden list and of a later allow start from no allowed copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAllowedCopy(state: string, project: string): void { rmSync(allowedFile(state, project), { force: true }); }
/// ```
pub fn remove_allowed_copy(
    state: &Path,
    project: &Path,
) {
    let target: PathBuf = allowed_file(state, project);
    if target.exists() {
        fs::remove_file(target).expect("remove the allowed copy");
    }
}

/// What:
/// Answers the fixture's base `PATH`:
/// the person's folder first and the system folders after it.
/// Why:
/// A shell still needs `/usr/bin` for the fixture's copy and remove commands,
/// while the person's folder stays first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function basePath(fixture: Fixture): string { return `${fixture.personBin}:/usr/bin:/bin`; }
/// ```
pub fn base_path(fixture: &Fixture) -> String {
    return format!("{}:/usr/bin:/bin", fixture.person_bin.display());
}

/// What:
/// Finds a program on the test process's own `PATH`.
/// Why:
/// A shell is started by its absolute path so a fixture's `PATH` cannot hide it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programPath(name: string): string { return execFileSync('sh', ['-c', `command -v ${name}`]).toString().trim(); }
/// ```
/// What:
/// Finds the real `pwsh` program on `PATH` or in this checkout's `.cache/chromapm-bin`.
/// Why:
/// The hook tests run a real PowerShell,
/// and a missing program must fail instead of passing without checking anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshBinary(): string {
///   for (const folder of [...PATH.split(':'), join(repoRoot, '.cache/chromapm-bin')]) {
///     const candidate = join(folder, 'pwsh');
///     if (existsSync(candidate)) return candidate;
///   }
///   throw new Error('pwsh is not installed');
/// }
/// ```
pub fn pwsh_binary() -> String {
    if let Ok(found) = std::panic::catch_unwind(|| return program_path("pwsh")) {
        return found;
    }
    if let Some(checkout_root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3) {
        let candidate: PathBuf = checkout_root
            .join(".cache")
            .join("chromapm-bin")
            .join("pwsh");
        if candidate.is_file() {
            return candidate.display().to_string();
        }
    }
    return program_path("pwsh");
}

/// What:
/// Answers a shell's line that does nothing,
/// used where a test only writes a new prompt.
/// Why:
/// Each shell spells the no-op differently,
/// and pwsh has no `:` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noopLine(shell: string): string { return shell === 'pwsh' ? '$null = $true' : 'true'; }
/// ```
pub fn noop_line(shell: &str) -> &'static str {
    if shell == "pwsh" {
        return "$null = $true";
    }
    return "true";
}

/// What:
/// Answers a shell's line that prints the @GONE marker when a command is not on PATH.
/// Why:
/// The tests prove a folder left PATH after leaving a checkout in every shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absentCommand(shell: string, name: string): string {
///   return shell === 'pwsh'
///     ? `if (-not (Get-Command ${name} -ErrorAction SilentlyContinue)) { Write-Output ("@@" + "GONE") }`
///     : `command -v ${name} || echo "@@"GONE`;
/// }
/// ```
pub fn absent_command(
    shell: &str,
    name: &str,
) -> String {
    if shell == "pwsh" {
        return format!(
            "if (-not (Get-Command {name} -ErrorAction SilentlyContinue)) {{ Write-Output (\"@@\" + \"GONE\") }}"
        );
    }
    return format!("command -v {name} || echo \"@@\"GONE");
}

/// What:
/// Answers a shell's spelling of an environment variable reference.
/// Why:
/// A path with spaces or tabs reaches the shell as one value through its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function envReference(shell: string, name: string): string {
///   return shell === 'pwsh' ? `$env:${name}` : `"$${name}"`;
/// }
/// ```
pub fn env_reference(
    shell: &str,
    name: &str,
) -> String {
    if shell == "pwsh" {
        return format!("$env:{name}");
    }
    return format!("\"${name}\"");
}

/// What:
/// Answers a shell's spelling of a call to the built chromapm binary named by `CHROMAPM`.
/// Why:
/// The allow and forbid tests run the program from the environment path in every shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chromapmInvocation(shell: string): string {
///   return shell === 'pwsh' ? '& $env:CHROMAPM' : '"$CHROMAPM"';
/// }
/// ```
pub fn chromapm_invocation(shell: &str) -> String {
    if shell == "pwsh" {
        return "& $env:CHROMAPM".to_string();
    }
    return "\"$CHROMAPM\"".to_string();
}

pub fn program_path(name: &str) -> String {
    let answer: Output = Command::new("sh")
        .args(["-c", &format!("command -v {name}")])
        .output()
        .expect("ask sh where the program is");
    assert!(
        answer.status.success(),
        "{} is not installed: {}",
        name,
        String::from_utf8_lossy(&answer.stderr)
    );
    return String::from_utf8_lossy(&answer.stdout).trim().to_string();
}

/// What:
/// Runs the built `chromapm hook <shell>` and answers the exact text it prints.
/// Why:
/// Every shell session loads the text the command prints,
/// not a copy from this crate's source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hookText(shell: string): string {
///   const answer = spawnSync(chromapm, ['hook', shell], { encoding: 'utf8' });
///   if (answer.status !== 0 || answer.stderr !== '') throw new Error(answer.stderr);
///   return answer.stdout;
/// }
/// ```
pub fn hook_text(shell: &str) -> String {
    let answer: Output = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .args(["hook", shell])
        .output()
        .expect("start chromapm hook");
    assert!(
        answer.status.success(),
        "chromapm hook {shell}: {}",
        String::from_utf8_lossy(&answer.stderr)
    );
    assert!(
        answer.stderr.is_empty(),
        "chromapm hook {shell} wrote on standard error: {}",
        String::from_utf8_lossy(&answer.stderr)
    );
    return String::from_utf8(answer.stdout).expect("the hook text is UTF-8");
}

/// What:
/// Answers one shell's line that prints its `PATH` with a named marker.
/// Why:
/// Each shell spells array and string variables differently,
/// and a marker lets the test read one line back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printPath(shell: string, label: string): string {
///   return shell === 'fish' ? `echo "@@"PATH_${label}:(string join : $PATH)` : `echo "@@"PATH_${label}:"$PATH"`;
/// }
/// ```
pub fn print_path(
    shell: &str,
    label: &str,
) -> String {
    if shell == "pwsh" {
        return format!("Write-Output (\"@@\" + \"PATH_{label}:\" + $env:PATH)");
    }
    if shell == "fish" {
        return format!("echo \"@@\"PATH_{label}:(string join : $PATH)");
    }
    return format!("echo \"@@\"PATH_{label}:\"$PATH\"");
}

/// What:
/// Reads the `PATH` one printed marker named out of a shell's output.
/// Why:
/// Checks compare whole entries in order without depending on a prompt's colors or control codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printedPath(output: string, label: string): string[] {
///   const start = output.indexOf(`@@PATH_${label}:`);
///   if (start < 0) throw new Error(`no PATH ${label} in ${output}`);
///   const rest = output.slice(start + `@@PATH_${label}:`.length);
///   return rest.split(/[\r\n\x1b]/)[0].split(':');
/// }
/// ```
pub fn printed_path(
    output: &str,
    label: &str,
) -> Vec<String> {
    let needle: String = format!("@@PATH_{label}:");
    let start: usize = match output.find(&needle) {
        Some(index) => index,
        None => panic!("no PATH {label} in output:\n{output}"),
    };
    let rest: &str = &output[start + needle.len()..];
    let stop: usize = rest.find(['\r', '\n', '\x1b']).unwrap_or(rest.len());
    return rest[..stop].split(':').map(str::to_string).collect();
}

/// What:
/// Runs one interactive shell with the hook text in its start file and the typed commands on its input.
/// Why:
/// The controls must type into the real shells,
/// and bash and zsh read piped input while fish needs a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShell(fixture: Fixture, shell: string, env: [string, string][], prelude: string, commands: string): string { ... }
/// ```
pub fn run_shell(
    fixture: &Fixture,
    shell: &str,
    extra_env: &[(&str, &str)],
    prelude: &str,
    commands: &str,
) -> String {
    return run_shell_from(
        fixture,
        shell,
        &fixture.outside,
        extra_env,
        prelude,
        commands,
    );
}

/// What:
/// Runs one interactive shell starting in a chosen folder.
/// Why:
/// A shell that begins inside a checkout must adopt an inherited folder record on its first refresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShellFrom(fixture, shell, startDir, env, prelude, commands): string { ... }
/// ```
pub fn run_shell_from(
    fixture: &Fixture,
    shell: &str,
    start_dir: &Path,
    extra_env: &[(&str, &str)],
    prelude: &str,
    commands: &str,
) -> String {
    return run_shell_arm_from(
        fixture, shell, start_dir, extra_env, prelude, commands, true,
    );
}

/// What:
/// Runs one interactive shell with or without the hook text in its start file.
/// Why:
/// The speed test times the same shell with the hook and without it in alternating turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShellArm(fixture, shell, env, prelude, commands, withHook): string { ... }
/// ```
pub fn run_shell_arm(
    fixture: &Fixture,
    shell: &str,
    extra_env: &[(&str, &str)],
    prelude: &str,
    commands: &str,
    with_hook: bool,
) -> String {
    return run_shell_arm_from(
        fixture,
        shell,
        &fixture.outside,
        extra_env,
        prelude,
        commands,
        with_hook,
    );
}

/// What:
/// Builds the environment one interactive pwsh session receives.
/// Why:
/// Every pwsh session starts with the same disposable home,
/// state folder and base PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshEnvironment(fixture: Fixture, extra: [string, string][]): [string, string][] { ... }
/// ```
fn pwsh_environment(
    fixture: &Fixture,
    extra_env: &[(&str, &str)],
) -> Vec<(String, String)> {
    let mut environment: Vec<(String, String)> = vec![
        ("HOME".to_string(), fixture.home.display().to_string()),
        (
            "XDG_STATE_HOME".to_string(),
            fixture.state.display().to_string(),
        ),
        ("PATH".to_string(), base_path(fixture)),
        ("SHELL".to_string(), "/bin/sh".to_string()),
        ("TERM".to_string(), "xterm-256color".to_string()),
        ("LANG".to_string(), "C.UTF-8".to_string()),
        ("LC_ALL".to_string(), "C.UTF-8".to_string()),
    ];
    for (name, value) in extra_env {
        environment.retain(|entry| return entry.0 != *name);
        environment.push((name.to_string(), value.to_string()));
    }
    return environment;
}

/// Starts one interactive pwsh session with the chosen prelude and hook and waits for its first prompt.
/// Why:
/// A key-binding control sends raw keys,
/// which the line-based runner cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPwshSession(fixture, startDir, env, prelude, withHook): PwshSession { ... }
/// ```
pub fn start_pwsh_session(
    fixture: &Fixture,
    start_dir: &Path,
    extra_env: &[(&str, &str)],
    prelude: &str,
    with_hook: bool,
) -> pwsh_terminal::PwshSession {
    let text: String = if with_hook {
        hook_text("pwsh")
    } else {
        String::new()
    };
    let _profile: PathBuf = pwsh_terminal::write_profile(&fixture.home, prelude, &text);
    let environment: Vec<(String, String)> = pwsh_environment(fixture, extra_env);
    let mut session: pwsh_terminal::PwshSession =
        pwsh_terminal::PwshSession::start(&pwsh_binary(), &environment, start_dir, 120);
    let prompt_end: usize = session.wait_for_bytes(
        "initial pwsh prompt",
        b"@@PWSH_READY@@",
        Duration::from_secs(20),
    );
    session.wait_for_query_after_position(prompt_end, Duration::from_secs(2));
    return session;
}

/// What:
/// Runs one interactive shell from a chosen folder with or without the hook text.
/// Why:
/// The nested controls and the speed test share one runner so no arm forgets a variable or a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runShellArmFrom(fixture, shell, startDir, env, prelude, commands, withHook): string { ... }
/// ```
fn run_shell_arm_from(
    fixture: &Fixture,
    shell: &str,
    start_dir: &Path,
    extra_env: &[(&str, &str)],
    prelude: &str,
    commands: &str,
    with_hook: bool,
) -> String {
    let shell_program: String = program_path(shell);
    let text: String = if with_hook {
        hook_text(shell)
    } else {
        String::new()
    };
    let input: String = format!("{commands}\nexit\n");
    if shell == "bash" {
        let rcfile: PathBuf = fixture.directory.path().join("hook-start.bash");
        fs::write(&rcfile, format!("{prelude}\nPS1='@@READY@@ '\n{text}\n"))
            .expect("write bash start file");
        return finish_shell_run(fixture, shell_program, rcfile, start_dir, extra_env, input);
    }
    if shell == "zsh" {
        fs::write(
            fixture.home.join(".zshrc"),
            format!("{prelude}\nPROMPT='@@READY@@ '\nunsetopt PROMPT_SP\n{text}\n"),
        )
        .expect("write zsh start file");
        let mut command = Command::new(&shell_program);
        command
            .env_clear()
            .env("HOME", &fixture.home)
            .env("XDG_STATE_HOME", &fixture.state)
            .env("PATH", base_path(fixture))
            .env("SHELL", "/bin/sh")
            .env("TERM", "dumb")
            .arg("-i")
            .current_dir(start_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, value) in extra_env {
            command.env(name, value);
        }
        let mut child = command.spawn().expect("start zsh");
        write_input(&mut child, &input);
        let output = child.wait_with_output().expect("wait for zsh");
        return combined(&output);
    }
    if shell == "pwsh" {
        let mut session: pwsh_terminal::PwshSession =
            start_pwsh_session(fixture, start_dir, extra_env, prelude, with_hook);
        for line in commands.lines() {
            let start: usize = session.collected_len();
            session.send_line(line);
            let prompt_end: usize = session.wait_for_bytes_after(
                "pwsh prompt after a typed line",
                start,
                b"@@PWSH_READY@@",
                Duration::from_secs(20),
            );
            session.wait_for_query_after_position(prompt_end, Duration::from_secs(2));
        }
        let output: Vec<u8> = session.finish();
        return String::from_utf8_lossy(&output).into_owned();
    }
    assert_eq!(shell, "fish");
    let config_folder: PathBuf = fixture.home.join(".config").join("fish");
    fs::create_dir_all(&config_folder).expect("make fish's config folder");
    let fish_config: PathBuf = config_folder.join("config.fish");
    fs::write(
        &fish_config,
        format!("function fish_prompt; echo \"@@\"READY; end\n{prelude}\n{text}\n"),
    )
    .expect("write fish start file");
    let script_program: String = program_path("script");
    let command_line: String = format!(
        "{} -i --no-config --features=-query-terminal -C \"source '{}'\"",
        shell_program.replace('"', "\\\""),
        fish_config.display()
    );
    let mut command = Command::new(&script_program);
    command
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", base_path(fixture))
        .env("SHELL", "/bin/sh")
        .env("TERM", "dumb")
        .args(["-qec", &command_line, "/dev/null"])
        .current_dir(start_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("start fish");
    write_input(&mut child, &input);
    let output = child.wait_with_output().expect("wait for fish");
    return combined(&output);
}

/// What:
/// Finishes a bash run by writing its input and waiting for its output.
/// Why:
/// The extra environment and input share one place so no arm forgets a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishBash(fixture: Fixture, shellProgram: string, rcfile: string, env: [string, string][], input: string): string { ... }
/// ```
fn finish_shell_run(
    fixture: &Fixture,
    shell_program: String,
    rcfile: PathBuf,
    start_dir: &Path,
    extra_env: &[(&str, &str)],
    input: String,
) -> String {
    let mut command = Command::new(&shell_program);
    command
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", base_path(fixture))
        .env("SHELL", "/bin/sh")
        .env("TERM", "dumb")
        .args(["--noprofile", "--rcfile"])
        .arg(&rcfile)
        .arg("-i")
        .current_dir(start_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("start bash");
    write_input(&mut child, &input);
    let output = child.wait_with_output().expect("wait for bash");
    return combined(&output);
}

/// What:
/// Writes the typed lines and closes the child's standard input.
/// Why:
/// An interactive shell reads until the end of input after its last command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeInput(child: Child, input: string): void { child.stdin.write(input); child.stdin.end(); }
/// ```
fn write_input(
    child: &mut std::process::Child,
    input: &str,
) {
    if let Some(mut stream) = child.stdin.take() {
        let _ = stream.write_all(input.as_bytes());
    }
}

/// What:
/// Joins a child's standard output and standard error as UTF-8 text with lossy replacement.
/// Why:
/// The controls look for markers in either stream because prompts often go to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function combined(output: Output): string { return output.stdout.toString() + output.stderr.toString(); }
/// ```
fn combined(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
