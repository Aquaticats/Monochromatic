//! What:
//! Checks the `async-prompt init` command:
//! bash's, zsh's and fish's hooks are valid shell,
//! each unbuilt shell gets its own one-line placeholder,
//! and an unknown shell is refused.
//! Why:
//! A person adds the printed hook to a shell's start file,
//! and a later piece fills PowerShell's hook separately.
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
/// `init zsh` prints a non-empty hook that zsh's own parser accepts.
/// Why:
/// The hook is sourced as shell code, so a syntax error would break every prompt.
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
    assert!(
        !output.stdout.is_empty(),
        "init zsh printed an empty hook"
    );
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
/// The hook is sourced as shell code, so a syntax error would break every prompt.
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
    assert!(
        !output.stdout.is_empty(),
        "init fish printed an empty hook"
    );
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
    let checked = checker.wait_with_output().expect("wait for fish --no-execute");
    // A syntax error fails the status and names the line on stderr.
    assert!(
        checked.status.success(),
        "fish --no-execute refused the hook: {}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

/// What:
/// Each not-built shell gets its own one-line hook saying it is not built yet.
/// Why:
/// A later piece fills PowerShell's hook without touching the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('other shells have one-line placeholders', () => {
///   for (const shell of ['pwsh']) {
///     const output = spawnSync(BINARY, ['init', shell]);
///     expect(output.stdout.split('\\n').filter(Boolean)).toHaveLength(1);
///     expect(output.stdout).toContain('not built yet');
///   }
/// });
/// ```
#[test]
fn init_prints_own_not_built_yet_text_for_other_shells() {
    // `names` lists the shell word the later piece will fill.
    let names: [&str; 1] = ["pwsh"];
    // `texts` collects each output to prove the placeholder is its own file's text.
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
    // The built fish hook is not the placeholder.
    let fish_output = run(&["init", "fish"]);
    let fish_text: String = String::from_utf8(fish_output.stdout).expect("fish output is UTF-8");
    assert!(!fish_text.contains("not built yet"), "fish hook must be built");
    assert_ne!(fish_text, texts[0], "fish and pwsh hooks must differ");
    // The built zsh hook is not the placeholder either.
    let zsh_output = run(&["init", "zsh"]);
    let zsh_text: String = String::from_utf8(zsh_output.stdout).expect("zsh output is UTF-8");
    assert!(!zsh_text.contains("not built yet"), "zsh hook must be built");
    assert_ne!(zsh_text, texts[0], "zsh and pwsh hooks must differ");
    assert_ne!(zsh_text, fish_text, "zsh and fish hooks must differ");
    // `powershell` is the other accepted spelling of `pwsh` and prints the same hook.
    let powershell = run(&["init", "powershell"]);
    assert!(
        powershell.status.success(),
        "init powershell failed: {}",
        String::from_utf8_lossy(&powershell.stderr)
    );
    assert_eq!(
        String::from_utf8(powershell.stdout).expect("powershell output is UTF-8"),
        texts[0],
        "pwsh and powershell must print the same hook"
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
