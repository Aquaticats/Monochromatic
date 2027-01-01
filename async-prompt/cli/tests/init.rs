#![cfg(unix)]

//! What:
//! Checks the `async-prompt init` command:
//! the hooks of bash,
//! zsh,
//! fish and PowerShell are valid shell code,
//! no shell prints a placeholder,
//! and an unknown shell is refused.
//! Why:
//! A person adds the printed hook to a shell's start file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/init.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the child process types.
/// What:
/// `Command` describes a program and `Stdio` chooses what its streams connect to.
/// Why:
/// The test starts the built program and bash's syntax checker directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import the write trait.
/// What:
/// `Write` gives `write_all` to a child's standard input pipe.
/// Why:
/// The bash syntax check receives the printed hook on standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stdin.write takes the hook text.
/// ```
use std::io::Write;

/// What:
/// The path of the built `async-prompt` program for these tests.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// The tests run the built binary the way a person does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binary = process.env.CARGO_BIN_EXE_async_prompt!;
/// ```
const BINARY: &str = env!("CARGO_BIN_EXE_async-prompt");

/// What:
/// Runs `async-prompt` with the given arguments and returns its status,
/// output and error.
/// `&[&str]` is a borrowed slice of borrowed argument texts (sibling:
/// `Vec<String>`,
/// owned).
/// Why:
/// Every init test needs the built program's exact output and exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(arguments_: string[]): Output
/// ```
fn run(arguments: &[&str]) -> std::process::Output {
    // `Command::new(BINARY)` describes the built program.
    let mut command: Command = Command::new(BINARY);
    // `.args(arguments)` adds the borrowed arguments in order.
    command.args(arguments);
    // `.output()` waits for the run and collects its status and streams.
    return command.output().expect("start async-prompt init");
}

/// What:
/// `init bash` prints a non-empty hook that bash's own parser accepts.
/// Why:
/// The hook is sourced as shell code,
/// so a syntax error would break every prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('init bash prints valid bash', () => {
///   const output = spawnSync(BINARY, ['init', 'bash']);
///   expect(output.status).toBe(0);
///   const checked = spawnSync('bash', ['-n'], { input: output.stdout });
///   expect(checked.status).toBe(0);
/// });
/// ```
#[test]
fn init_bash_prints_a_hook_bash_parses() {
    // `output` holds the built program's status and output.
    let output = run(&["init", "bash"]);
    // A failed `init` must not be mistaken for a hook.
    assert!(
        output.status.success(),
        "init bash failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // An empty hook would pass `bash -n` while doing nothing.
    assert!(!output.stdout.is_empty(), "init bash printed an empty hook");
    // `bash -n` reads the hook from standard input and checks its syntax.
    let mut checker: std::process::Child = Command::new("bash")
        .arg("-n")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start bash -n");
    // `stdin.take()` moves the pipe out so the test can write the whole hook and close it.
    let mut stdin = checker.stdin.take().expect("bash -n stdin pipe");
    // `write_all` sends the printed hook bytes into the syntax checker.
    stdin
        .write_all(&output.stdout)
        .expect("write hook to bash -n");
    // Dropping the pipe sends end-of-input so bash finishes checking.
    std::mem::drop(stdin);
    // `wait_with_output` reads the checked status and stderr.
    let checked = checker.wait_with_output().expect("wait for bash -n");
    // A syntax error fails the status and names the line on stderr.
    assert!(
        checked.status.success(),
        "bash -n refused the hook: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

/// What:
/// `init zsh` prints a non-empty hook that zsh's own parser accepts.
/// Why:
/// The hook is sourced as shell code,
/// so a syntax error would break every prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('init zsh prints valid zsh', () => {
///   const output = spawnSync(BINARY, ['init', 'zsh']);
///   expect(output.status).toBe(0);
///   const checked = spawnSync('zsh', ['-n'], { input: output.stdout });
///   expect(checked.status).toBe(0);
/// });
/// ```
#[test]
fn init_zsh_prints_a_hook_zsh_parses() {
    // `output` holds the built program's status and output.
    let output = run(&["init", "zsh"]);
    // A failed `init` must not be mistaken for a hook.
    assert!(
        output.status.success(),
        "init zsh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // An empty hook would pass `zsh -n` while doing nothing.
    assert!(!output.stdout.is_empty(), "init zsh printed an empty hook");
    // `zsh -n` reads the hook from standard input and checks its syntax.
    let mut checker: std::process::Child = Command::new("zsh")
        .arg("-n")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start zsh -n");
    // `stdin.take()` moves the pipe out so the test can write the whole hook and close it.
    let mut stdin = checker.stdin.take().expect("zsh -n stdin pipe");
    // `write_all` sends the printed hook bytes into the syntax checker.
    stdin
        .write_all(&output.stdout)
        .expect("write hook to zsh -n");
    // Dropping the pipe sends end-of-input so zsh finishes checking.
    std::mem::drop(stdin);
    // `wait_with_output` reads the checked status and stderr.
    let checked = checker.wait_with_output().expect("wait for zsh -n");
    // A syntax error fails the status and names the line on stderr.
    assert!(
        checked.status.success(),
        "zsh -n refused the hook: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

/// What:
/// `init fish` prints a non-empty hook that fish's own parser accepts.
/// Why:
/// The hook is sourced as shell code,
/// so a syntax error would break every prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('init fish prints valid fish', () => {
///   const output = spawnSync(BINARY, ['init', 'fish']);
///   expect(output.status).toBe(0);
///   const checked = spawnSync('fish', ['--no-execute'], { input: output.stdout });
///   expect(checked.status).toBe(0);
/// });
/// ```
#[test]
fn init_fish_prints_a_hook_fish_parses() {
    // `output` holds the built program's status and output.
    let output = run(&["init", "fish"]);
    // A failed `init` must not be mistaken for a hook.
    assert!(
        output.status.success(),
        "init fish failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // An empty hook would pass `fish --no-execute` while doing nothing.
    assert!(!output.stdout.is_empty(), "init fish printed an empty hook");
    // `fish --no-execute` reads the hook from standard input and checks its syntax.
    let mut checker: std::process::Child = Command::new("fish")
        .arg("--no-execute")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start fish --no-execute");
    // `stdin.take()` moves the pipe out so the test can write the whole hook and close it.
    let mut stdin = checker.stdin.take().expect("fish --no-execute stdin pipe");
    // `write_all` sends the printed hook bytes into the syntax checker.
    stdin
        .write_all(&output.stdout)
        .expect("write hook to fish --no-execute");
    // Dropping the pipe sends end-of-input so fish finishes checking.
    std::mem::drop(stdin);
    // `wait_with_output` reads the checked status and stderr.
    let checked = checker
        .wait_with_output()
        .expect("wait for fish --no-execute");
    // A syntax error fails the status and names the line on stderr.
    assert!(
        checked.status.success(),
        "fish --no-execute refused the hook: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

/// What:
/// Every shell `init` accepts prints a built hook of its own:
/// none says it is not built yet,
/// and no two are the same text.
/// Why:
/// Each shell's hook is filled;
/// a placeholder or a copied hook would leave a shell without its prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every shell prints its own built hook', () => {
///   const texts = ['bash', 'zsh', 'fish', 'pwsh'].map((shell) => spawnSync(BINARY, ['init', shell]).stdout);
///   for (const text of texts) expect(text).not.toContain('not built yet');
///   expect(new Set(texts).size).toBe(texts.length);
/// });
/// ```
#[test]
fn every_shell_prints_its_own_built_hook() {
    // `texts` collects each shell's printed hook.
    let mut texts: Vec<String> = Vec::new();
    for name in ["bash", "zsh", "fish", "pwsh"] {
        // `output` is the built program's answer for this shell word.
        let output = run(&["init", name]);
        assert!(
            output.status.success(),
            "init {name} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        // `String::from_utf8` owns the printed text and fails on invalid bytes.
        let text: String = String::from_utf8(output.stdout)
            .unwrap_or_else(|_| panic!("init {name} output is UTF-8"));
        assert!(
            !text.contains("not built yet"),
            "init {name} must print a built hook: {text:?}"
        );
        texts.push(text);
    }
    for (index, text) in texts.iter().enumerate() {
        for other in &texts[index + 1..] {
            assert_ne!(text, other, "two shells must not print the same hook");
        }
    }
}

/// What:
/// `init pwsh` and `init powershell` print the same non-empty hook,
/// not a one-line placeholder.
/// Why:
/// PowerShell on Linux has a real hook;
/// both accepted shell words must pick it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pwsh prints the PowerShell hook', () => {
///   const pwsh = spawnSync(BINARY, ['init', 'pwsh']);
///   expect(pwsh.status).toBe(0);
///   expect(pwsh.stdout).not.toContain('not built yet');
///   const powershell = spawnSync(BINARY, ['init', 'powershell']);
///   expect(powershell.stdout).toEqual(pwsh.stdout);
/// });
/// ```
#[test]
fn init_prints_the_powershell_hook_for_both_words() {
    // `pwsh_output` is the hook printed for `pwsh`.
    let pwsh_output = run(&["init", "pwsh"]);
    assert!(
        pwsh_output.status.success(),
        "init pwsh failed: {}",
        String::from_utf8_lossy(&pwsh_output.stderr)
    );
    // `pwsh_text` is the owned output text.
    let pwsh_text: String = String::from_utf8(pwsh_output.stdout)
        .unwrap_or_else(|_| panic!("init pwsh output is UTF-8"));
    assert!(!pwsh_text.is_empty(), "init pwsh printed an empty hook");
    assert!(
        !pwsh_text.contains("not built yet"),
        "init pwsh must print the built hook, not the placeholder: {pwsh_text:?}"
    );
    assert!(
        pwsh_text.lines().count() > 1,
        "init pwsh must print the multi-line hook: {pwsh_text:?}"
    );
    // `powershell_output` is the hook printed for the long shell word.
    let powershell_output = run(&["init", "powershell"]);
    assert!(
        powershell_output.status.success(),
        "init powershell failed: {}",
        String::from_utf8_lossy(&powershell_output.stderr)
    );
    assert_eq!(
        String::from_utf8(powershell_output.stdout).expect("powershell output is UTF-8"),
        pwsh_text,
        "pwsh and powershell must print the same hook"
    );
}

/// What:
/// `init pwsh` prints a hook PowerShell's parser accepts.
/// Why:
/// The hook is sourced as PowerShell code,
/// so a syntax error would break every prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pwsh accepts the hook syntax', () => {
///   const output = spawnSync(BINARY, ['init', 'pwsh']);
///   const checked = spawnSync('pwsh', ['-NoLogo', '-NoProfile', '-NonInteractive', '-Command', parserScript], { input: output.stdout });
///   expect(checked.status).toBe(0);
/// });
/// ```
#[test]
fn init_pwsh_prints_a_hook_pwsh_parses() {
    // `pwsh` is the installed PowerShell program; a missing one fails the test.
    let pwsh = pwsh_program();
    // `output` holds the printed hook bytes.
    let output = run(&["init", "pwsh"]);
    assert!(
        output.status.success(),
        "init pwsh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The parser script reads the hook on standard input and reports syntax errors.
    let parser_script: &str = "$text = [Console]::In.ReadToEnd(); $tokens = $null; $errors = $null; [System.Management.Automation.Language.Parser]::ParseInput($text, [ref]$tokens, [ref]$errors) | Out-Null; if ($errors.Count -gt 0) { $errors | ForEach-Object { [Console]::Error.WriteLine($_.Message) }; exit 1 }";
    // `checker` runs PowerShell's own parser over the hook text.
    let mut checker: std::process::Child = Command::new(&pwsh)
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            parser_script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start pwsh parser");
    // `stdin` receives the hook and then closes.
    let mut stdin = checker.stdin.take().expect("pwsh parser stdin pipe");
    stdin
        .write_all(&output.stdout)
        .expect("write hook to pwsh parser");
    std::mem::drop(stdin);
    // `checked` holds the parser's status and error text.
    let checked = checker.wait_with_output().expect("wait for pwsh parser");
    assert!(
        checked.status.success(),
        "pwsh refused the hook: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

/// What:
/// Finds `pwsh`:
/// on `PATH` first,
/// then in this checkout's own toolchain folder `.cache/chromapm-bin`,
/// where `pants --no-pantsd run //:chromapm.install` links it;
/// fails with that install step when neither has it.
/// Why:
/// The syntax check runs PowerShell's own parser,
/// and a missing program must fail the test instead of passing without checking anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshProgram(): string { ... } // throws when pwsh is not installed
/// ```
fn pwsh_program() -> std::path::PathBuf {
    // `folders` lists where to look: every `PATH` folder, then the checkout's toolchain folder.
    let mut folders: Vec<std::path::PathBuf> = Vec::new();
    if let Some(path_value) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&path_value));
    }
    // `CARGO_MANIFEST_DIR` is `package/async-prompt/cli`; three folders up is the checkout root.
    if let Some(checkout_root) = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
    {
        folders.push(checkout_root.join(".cache").join("chromapm-bin"));
    }
    for directory in folders {
        // `candidate` is this folder's `pwsh` path.
        let candidate = directory.join("pwsh");
        // `metadata` follows a link and asks whether the path is there.
        if let Ok(metadata) = std::fs::metadata(&candidate) {
            use std::os::unix::fs::PermissionsExt;
            if metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0 {
                return candidate;
            }
        }
    }
    panic!(
        "pwsh is not installed: it is on neither PATH nor this checkout's .cache/chromapm-bin; install it with `pants --no-pantsd run //:chromapm.install` in the repository root"
    );
}

/// What:
/// An unknown shell word fails and names the accepted shells.
/// Why:
/// A mistyped shell name must not print an empty hook that silently does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('unknown shell is refused', () => {
///   const output = spawnSync(BINARY, ['init', 'tcsh']);
///   expect(output.status).not.toBe(0);
///   expect(output.stderr.toString()).toContain('unknown shell tcsh');
/// });
/// ```
#[test]
fn init_refuses_an_unknown_shell() {
    // `output` is the failed run's status and streams.
    let output = run(&["init", "tcsh"]);
    // The refusal must end nonzero.
    assert!(!output.status.success(), "init tcsh must fail");
    // The error names both the refused word and the accepted shells.
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("unknown shell tcsh"),
        "init refusal must name the shell: {stderr}"
    );
    assert!(
        stderr.contains("bash") && stderr.contains("zsh") && stderr.contains("fish"),
        "init refusal must name the accepted shells: {stderr}"
    );
}
