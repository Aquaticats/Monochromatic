//! What:
//! Checks the `async-prompt init` command:
//! bash's and PowerShell's hooks are valid shell code,
//! zsh and fish each get their own one-line placeholder,
//! and an unknown shell is refused.
//! Why:
//! A person adds the printed hook to a shell's start file,
//! and a later piece fills zsh's and fish's hooks separately.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/init.test.ts
//! ```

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
/// `&str` is borrowed fixed text (sibling: `String`, owned).
/// Why:
/// The tests run the built binary the way a person does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binary = process.env.CARGO_BIN_EXE_async_prompt!;
/// ```
const BINARY: &str = env!("CARGO_BIN_EXE_async-prompt");

/// What:
/// Runs `async-prompt` with the given arguments and returns its status, output and error.
/// `&[&str]` is a borrowed slice of borrowed argument texts (sibling: `Vec<String>`, owned).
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
/// The hook is sourced as shell code, so a syntax error would break every prompt.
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
    assert!(
        !output.stdout.is_empty(),
        "init bash printed an empty hook"
    );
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
/// Each not-built shell gets its own one-line hook saying it is not built yet.
/// Why:
/// Two later pieces fill zsh and fish separately without touching the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('other shells have one-line placeholders', () => {
///   for (const shell of ['zsh', 'fish']) {
///     const output = spawnSync(BINARY, ['init', shell]);
///     expect(output.stdout.split('\\n').filter(Boolean)).toHaveLength(1);
///     expect(output.stdout).toContain('not built yet');
///   }
/// });
/// ```
#[test]
fn init_prints_own_not_built_yet_text_for_other_shells() {
    // `names` lists the shell words each later piece will fill.
    let names: [&str; 2] = ["zsh", "fish"];
    // `texts` collects each output to prove the two are different files' texts.
    let mut texts: Vec<String> = Vec::new();
    for name in names {
        // `output` is the built program's answer for this shell word.
        let output = run(&["init", name]);
        // The command must succeed for every shell.
        assert!(
            output.status.success(),
            "init {name} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        // `String::from_utf8` owns the printed text and fails on invalid bytes.
        let text: String = String::from_utf8(output.stdout)
            .unwrap_or_else(|_| panic!("init {name} output is UTF-8"));
        // The placeholder is one line plus its final newline.
        assert_eq!(
            text.trim_end_matches('\n').lines().count(),
            1,
            "init {name} must print one placeholder line: {text:?}"
        );
        // The line must say the hook is not built yet.
        assert!(
            text.contains("not built yet"),
            "init {name} must say it is not built yet: {text:?}"
        );
        texts.push(text);
    }
    // Each shell's text names its own shell, so no two placeholders are the same copy.
    assert_ne!(texts[0], texts[1], "zsh and fish placeholders must differ");
}

/// What:
/// `init pwsh` and `init powershell` print the same non-empty hook, not a
/// one-line placeholder.
/// Why:
/// PowerShell on Linux has a real hook; both accepted shell words must pick it.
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
/// `init pwsh` prints a hook PowerShell's parser accepts when `pwsh` is installed.
/// Why:
/// The hook is sourced as PowerShell code, so a syntax error would break every prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pwsh accepts the hook syntax when installed', () => {
///   if (!which('pwsh')) return;
///   const output = spawnSync(BINARY, ['init', 'pwsh']);
///   const checked = spawnSync('pwsh', ['-NoLogo', '-NoProfile', '-NonInteractive', '-Command', parserScript], { input: output.stdout });
///   expect(checked.status).toBe(0);
/// });
/// ```
#[test]
fn init_pwsh_prints_a_hook_pwsh_parses_when_installed() {
    // `Some(pwsh)` is the installed PowerShell program, or the test skips.
    let Some(pwsh) = pwsh_on_path() else {
        println!("skipping init_pwsh_prints_a_hook_pwsh_parses_when_installed: pwsh is not on PATH");
        return;
    };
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
/// Finds `pwsh` on the fixture's search path.
/// `Option<PathBuf>` is the first executable path or `None` when no `pwsh` is installed.
/// Why:
/// The syntax check and the hook tests run the real shell when it is present and
/// skip clearly when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshOnPath(): string | undefined { ... }
/// ```
fn pwsh_on_path() -> Option<std::path::PathBuf> {
    // `PATH` is the list of folders to search.
    let path_value = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path_value) {
        // `candidate` is this folder's `pwsh` path.
        let candidate = directory.join("pwsh");
        // `metadata` asks whether the path exists.
        if let Ok(metadata) = std::fs::metadata(&candidate) {
            use std::os::unix::fs::PermissionsExt;
            if metadata.is_file() && (metadata.permissions().mode() & 0o111) != 0 {
                return Some(candidate);
            }
        }
    }
    return None;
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
    assert!(
        !output.status.success(),
        "init tcsh must fail"
    );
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
