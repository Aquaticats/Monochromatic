//! What:
//! Each line this package writes is loaded by its real shell.
//! Why:
//! A line that only looks right in Rust can still fail in the shell that reads it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/each_written_line_is_loaded_by_its_real_shell.test.ts
//! ```

/// What:
/// Installing a fake tool needs a file that may be started.
/// Why:
/// The written line runs it only when the program is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `statSync(path).mode`.
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
/// Files and the processes that run the shells.
/// Why:
/// Every test writes a start file and starts one shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// The types for paths.
/// Why:
/// The home folder and the fake program are paths.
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
/// A folder for one test.
/// Why:
/// No start file of this computer is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The parts under test.
/// Why:
/// The test adds the line and then asks the shell what it did with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile, Shell, Tool } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    settings_files_of_shells::SettingsFile,
    the_shells::Shell,
};

/// The tool of these tests.
fn sample_tool(shells: &[Shell]) -> Tool {
    return Tool::new(
        "sample-tool",
        "# Loads the hook of sample-tool. To change that, type: sample-tool init",
        "sample-tool init",
        shells,
    );
}

/// Writes the fake program that prints a hook for the shell it is asked for.
fn fake_program(home: &Path) -> PathBuf {
    let bin: PathBuf = home.join("bin");
    std::fs::create_dir_all(&bin).expect("makes the bin folder");
    let program: PathBuf = bin.join("sample-tool");
    let text: &str = "#!/bin/sh\n\
case \"$2\" in\n\
fish) printf 'set --global SAMPLE_TOOL_LOADED fish\\n' ;;\n\
bash) printf 'SAMPLE_TOOL_LOADED=bash; export SAMPLE_TOOL_LOADED\\n' ;;\n\
zsh) printf 'SAMPLE_TOOL_LOADED=zsh; export SAMPLE_TOOL_LOADED\\n' ;;\n\
pwsh) printf '$global:SAMPLE_TOOL_LOADED = \"pwsh\"\\n' ;;\n\
esac\n";
    std::fs::write(&program, text).expect("writes the fake program");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("makes it runnable");
    return bin;
}

/// Finds `pwsh` on `PATH` first,
/// then in this checkout's `.cache/chromapm-bin`.
fn pwsh_program() -> PathBuf {
    let mut folders: Vec<PathBuf> = Vec::new();
    if let Some(paths) = std::env::var_os("PATH") {
        folders.extend(std::env::split_paths(&paths));
    }
    if let Some(root) = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3) {
        folders.push(root.join(".cache").join("chromapm-bin"));
    }
    for folder in folders {
        let candidate: PathBuf = folder.join("pwsh");
        if let Ok(metadata) = std::fs::metadata(&candidate)
            && metadata.is_file()
            && metadata.permissions().mode() & 0o111 != 0
        {
            return candidate;
        }
    }
    panic!("pwsh is not installed; install it with pants run //:chromapm.install");
}

/// Runs one shell with the home folder of this test.
fn run_shell(
    shell: Shell,
    home: &Path,
    bin: &Path,
) -> String {
    let path_value: std::ffi::OsString = std::env::join_paths([
        bin.to_path_buf(),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ])
    .expect("joins the search path");
    let mut command: Command = match shell {
        Shell::Fish => {
            let mut command = Command::new("fish");
            command
                .arg("-i")
                .arg("-c")
                .arg("printf %s $SAMPLE_TOOL_LOADED");
            command
        }
        Shell::Bash => {
            let mut command = Command::new("bash");
            command
                .arg("-i")
                .arg("-c")
                .arg("printf %s \"$SAMPLE_TOOL_LOADED\"");
            command
        }
        Shell::Zsh => {
            let mut command = Command::new("zsh");
            command
                .arg("-i")
                .arg("-c")
                .arg("printf %s \"$SAMPLE_TOOL_LOADED\"");
            command
        }
        Shell::Pwsh => {
            let mut command = Command::new(pwsh_program());
            command
                .arg("-NoLogo")
                .arg("-NonInteractive")
                .arg("-Command")
                .arg("if ($global:SAMPLE_TOOL_LOADED) { $global:SAMPLE_TOOL_LOADED }");
            command
        }
    };
    command
        .env_clear()
        .env("HOME", home)
        .env("PATH", &path_value)
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = command.output().expect("the shell starts");
    assert!(
        output.status.success(),
        "{shell:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// PowerShell's own answer for `$PROFILE` is the file this package writes.
#[test]
fn powershell_profile_matches_the_real_pwsh() {
    let home = fixture("pwsh-profile");
    let computed: PathBuf = Shell::Pwsh.start_file(&home, |_| return None);
    let output = Command::new(pwsh_program())
        .env_clear()
        .env("HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .args([
            "-NoProfile",
            "-NoLogo",
            "-NonInteractive",
            "-Command",
            "$PROFILE",
        ])
        .output()
        .expect("pwsh starts");
    assert!(
        output.status.success(),
        "pwsh failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let asked = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    assert_eq!(asked, computed.display().to_string());
}

/// The line written for each shell loads the hook of a tool that is there,
/// and does nothing when the tool is gone.
#[test]
fn each_written_line_is_loaded_by_its_real_shell() {
    for shell in Shell::ALL {
        let home = fixture("shell-loads-line");
        let bin: PathBuf = fake_program(&home);
        let tool = sample_tool(&[shell]);
        let file = SettingsFile::of(shell, &home, |_| return None);
        file.add_the_line(&tool).expect("adds the line");
        let loaded: String = run_shell(shell, &home, &bin);
        assert_eq!(loaded, shell.name(), "{shell:?}: {loaded}");
        let hidden_bin: PathBuf = home.join("empty-bin");
        std::fs::create_dir_all(&hidden_bin).expect("makes an empty folder");
        let missing: String = run_shell(shell, &home, &hidden_bin);
        assert_eq!(missing, "", "{shell:?} without the tool: {missing}");
    }
}

/// What:
/// Reads the start file in a shell in which nobody types,
/// as the program of an agent does,
/// and answers what the sample tool left there.
/// Why:
/// fish reads its file by itself in every shell,
/// and bash and zsh only when they are told to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const loadedWithoutAPrompt = (shell: Shell, home: string, bin: string): string => run(shell, ['-c', readsTheFileAndPrints]);
/// ```
fn loaded_without_a_prompt(
    shell: Shell,
    home: &Path,
    bin: &Path,
) -> String {
    let words: &str = match shell {
        Shell::Fish => "printf %s \"$SAMPLE_TOOL_LOADED\"",
        Shell::Bash => ". \"$HOME/.bashrc\"; printf %s \"$SAMPLE_TOOL_LOADED\"",
        Shell::Zsh => ". \"$HOME/.zshrc\"; printf %s \"$SAMPLE_TOOL_LOADED\"",
        Shell::Pwsh => panic!("PowerShell reads its profile in the same way for both"),
    };
    let output = Command::new(shell.name())
        .args(["-c", words])
        .env_clear()
        .env("HOME", home)
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .output()
        .expect("the shell starts");
    assert!(
        output.status.success(),
        "{shell:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// What:
/// Without a prompt a hook is loaded only when its tool says that it counts there too.
/// Why:
/// A prompt that an agent's shell draws helps nobody,
/// and an agent without the folders of the project does not find its tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(loadedWith(tool)).toBe(''); expect(loadedWith(inShellsWithoutAPromptToo(tool))).toBe(shell);
/// ```
#[test]
fn only_a_tool_that_says_so_counts_without_a_prompt() {
    for shell in [Shell::Fish, Shell::Bash, Shell::Zsh] {
        for (tool, wanted) in [
            (sample_tool(&[shell]), ""),
            (
                sample_tool(&[shell]).in_shells_without_a_prompt_too(),
                shell.name(),
            ),
        ] {
            let home = fixture("shell-without-a-prompt");
            let bin: PathBuf = fake_program(&home);
            let file = SettingsFile::of(shell, &home, |_| return None);
            file.add_the_line(&tool).expect("adds the line");
            assert_eq!(
                loaded_without_a_prompt(shell, &home, &bin),
                wanted,
                "{shell:?}: {}",
                file.line(&tool)
            );
            assert_eq!(
                run_shell(shell, &home, &bin),
                shell.name(),
                "{shell:?} with a prompt: {}",
                file.line(&tool)
            );
        }
    }
}
