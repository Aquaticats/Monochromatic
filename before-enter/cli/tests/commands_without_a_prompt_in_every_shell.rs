//! What:
//! Commands that a program hands to bash,
//! zsh,
//! fish and PowerShell,
//! after `init --every-shell` has written everything into a fresh home.
//! Why:
//! Each shell reads another file before such a command and ends in another way,
//! and only the real shells show that a held command does not run
//! and that every other one runs exactly as without the hook.

#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

mod common;

/// What:
/// The functions for files.
/// Why:
/// The programs that the commands start are written into the home of each test.
use std::fs;

/// What:
/// The rights of a file.
/// Why:
/// Those programs have to be ones that can be started.
use std::os::unix::fs::PermissionsExt;

/// What:
/// Paths.
/// Why:
/// Every test has a home of its own.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A program to start and what came out of it.
/// Why:
/// Every test starts real shells.
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
/// The shells,
/// and where each is installed.
/// Why:
/// A shell that is not here is passed over with a word about it.
use crate::common::hooks::{
    shell_path,
    skip_message,
};
use before_enter::reading_shell_text::shell_names::Shell;

/// The shells that before-enter has a hook for.
const EVERY_SHELL: [Shell; 4] = [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::Pwsh];

/// Holds one program,
/// changes another without a question and only tells about a third.
const RULES: &str = r#"{"rules":[
  {"name":"held","when":"^stand-in\\s+--held(?:\\s|$)","warn":"this is held","hold":true},
  {"name":"changed","rewrite":{"replace":"^old(?<rest>\\s|$)","with":"new${rest}"}},
  {"name":"told","when":"^told(?:\\s|$)","warn":"only telling"}
]}"#;

/// What a program reads that had its command stopped.
const REFUSAL: &str = "before-enter: rule \"held\": this is held\n\
                       before-enter: the command did not run, because nobody can be asked here\n";

/// What:
/// A home in which `init --every-shell` was run.
/// Why:
/// The tests use what a person gets,
/// and not a hook that was put in place by hand.
struct Home {
    /// The folder,
    /// which goes when the test ends.
    folder: tempfile::TempDir,
}

impl Home {
    /// Writes the rules,
    /// the programs and the start files.
    fn new() -> Home {
        let (folder, _rules) = common::home_with_rules(&[("r.jsonc", RULES)]);
        let programs: PathBuf = folder.path().join("bin");
        fs::create_dir(&programs).expect("make the folder of programs");
        for name in ["stand-in", "new", "told"] {
            let program: PathBuf = programs.join(name);
            fs::write(&program, format!("#!/bin/sh\necho \"{name} ran: $*\"\n"))
                .expect("write a program");
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
                .expect("let it be started");
        }
        fs::write(folder.path().join(".bash_profile"), ". ~/.bashrc\n").expect("write a profile");
        let home: Home = Home {
            folder,
        };
        let done: Output = home.init("--every-shell");
        assert_eq!(
            done.status.code(),
            Some(0),
            "{}",
            common::stderr_text(&done)
        );
        return home;
    }

    /// Runs `before-enter init` with one option.
    fn init(
        &self,
        option: &str,
    ) -> Output {
        return common::run_cli_in_home(
            &["init", option],
            "",
            self.path(),
            &[("PATH", &self.search_path()), ("ZDOTDIR", "")],
        );
    }

    /// The folder of this home.
    fn path(&self) -> &Path {
        return self.folder.path();
    }

    /// The programs of the test,
    /// before-enter and the system's own.
    fn search_path(&self) -> String {
        let binary: &Path = Path::new(env!("CARGO_BIN_EXE_before-enter"));
        let pwsh: PathBuf = shell_path(Shell::Pwsh)
            .and_then(|path| return path.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| return PathBuf::from("/usr/bin"));
        return format!(
            "{}:{}:{}:/usr/bin:/bin",
            self.path().join("bin").display(),
            binary
                .parent()
                .expect("the folder of before-enter")
                .display(),
            pwsh.display()
        );
    }

    /// What:
    /// Runs a shell with the given words.
    /// Why:
    /// The variables are the ones a program has after a login,
    /// and nothing of the computer that runs the test.
    fn run(
        &self,
        shell: &Path,
        words: &[&str],
    ) -> Output {
        return Command::new(shell)
            .args(words)
            .current_dir(self.path())
            .env_clear()
            .env("HOME", self.path())
            .env("XDG_CONFIG_HOME", self.path().join("config"))
            .env("XDG_STATE_HOME", self.path().join("state"))
            .env("XDG_DATA_HOME", self.path().join("data"))
            .env("PATH", self.search_path())
            .env("LANG", "C.UTF-8")
            .env("TERM", "dumb")
            .env("NO_COLOR", "1")
            .env("POWERSHELL_TELEMETRY_OPTOUT", "1")
            .env("BASH_ENV", self.hook("bash"))
            .stdin(Stdio::null())
            .output()
            .expect("start the shell");
    }

    /// The file with the hook in one language.
    fn hook(
        &self,
        ending: &str,
    ) -> PathBuf {
        return self
            .path()
            .join("data/monochromatic-dev/before-enter")
            .join(format!("before-a-command-without-a-prompt.{ending}"));
    }
}

/// The installed shells,
/// each with its path.
fn installed(
    shells: &[Shell],
    case: &str,
) -> Vec<(Shell, PathBuf)> {
    return shells
        .iter()
        .filter_map(|shell| {
            let Some(path) = shell_path(*shell) else {
                println!("{}", skip_message(*shell, case));
                return None;
            };
            return Some((*shell, path));
        })
        .collect();
}

/// The option with which each shell takes one command.
fn option_of(shell: Shell) -> &'static str {
    return if shell == Shell::Pwsh {
        "-Command"
    } else {
        "-c"
    };
}

/// This is what the hooks are for.
#[test]
fn a_held_command_runs_in_no_shell() {
    let home: Home = Home::new();
    for (shell, path) in installed(&EVERY_SHELL, "a_held_command_runs_in_no_shell") {
        let output: Output = home.run(&path, &[option_of(shell), "stand-in --held"]);
        assert_eq!(output.status.code(), Some(126), "{shell:?}");
        assert_eq!(common::stdout_text(&output), "", "{shell:?}");
        assert_eq!(common::stderr_text(&output), REFUSAL, "{shell:?}");
    }
    home.init("--no-shell");
    // The same commands without the hooks show that the rule is what stopped them.
    for (shell, path) in installed(&EVERY_SHELL, "a_held_command_runs_in_no_shell") {
        let output: Output = home.run(&path, &[option_of(shell), "stand-in --held"]);
        assert_eq!(
            common::stdout_text(&output),
            "stand-in ran: --held\n",
            "{shell:?}"
        );
    }
}

/// Programs start a shell as a login shell or an interactive one for a command as well,
/// and a shell that reads two start files must not tell the same thing twice.
#[test]
fn login_and_interactive_shells_check_a_command_once() {
    let home: Home = Home::new();
    let case: &str = "login_and_interactive_shells_check_a_command_once";
    for (shell, path) in installed(&[Shell::Bash, Shell::Zsh, Shell::Fish], case) {
        for option in ["-lc", "-ic", "-lic"] {
            let held: Output = home.run(&path, &[option, "stand-in --held"]);
            assert_eq!(held.status.code(), Some(126), "{shell:?} {option}");
            assert_eq!(common::stdout_text(&held), "", "{shell:?} {option}");
            let told: Output = home.run(&path, &[option, "told x"]);
            let messages: String = common::stderr_text(&told);
            assert_eq!(
                messages.matches("only telling").count(),
                1,
                "{shell:?} {option}: {messages}"
            );
            assert!(
                common::stdout_text(&told).contains("told ran: x"),
                "{shell:?} {option}"
            );
        }
    }
}

/// The shell starts again with the changed line,
/// and everything else about it has to stay.
#[test]
fn a_changed_command_keeps_arguments_options_and_exit_code() {
    let home: Home = Home::new();
    let case: &str = "a_changed_command_keeps_arguments_options_and_exit_code";
    for (shell, path) in installed(&EVERY_SHELL, case) {
        let (words, expected): (Vec<&str>, &str) = match shell {
            Shell::Bash | Shell::Zsh => (
                vec![
                    "-ec",
                    "old \"$1\" \"$0\"; sh -c 'exit 7'; echo not reached",
                    "name",
                    "one  two",
                ],
                "new ran: one  two name\n",
            ),
            Shell::Fish => (
                vec!["-c", "old $argv; exit 7", "one  two", "three"],
                "new ran: one  two three\n",
            ),
            Shell::Pwsh => (
                vec!["-NoLogo", "-Command", "old one two; exit 7"],
                "new ran: one two\n",
            ),
        };
        let output: Output = home.run(&path, &words);
        let messages: String = common::stderr_text(&output);
        assert_eq!(
            common::stdout_text(&output),
            expected,
            "{shell:?}: {messages}"
        );
        assert_eq!(output.status.code(), Some(7), "{shell:?}: {messages}");
        assert_eq!(
            messages.matches("changed this command: old").count(),
            1,
            "{shell:?}: {messages}"
        );
    }
    for (shell, path) in installed(&[Shell::Bash, Shell::Zsh, Shell::Fish], case) {
        let question: &str = match shell {
            Shell::Bash => "old x; shopt -q login_shell && echo login",
            Shell::Zsh => "old x; [[ -o login ]] && echo login",
            Shell::Fish | Shell::Pwsh => "old x; status is-login; and echo login",
        };
        let output: Output = home.run(&path, &["-lc", question]);
        assert_eq!(
            common::stdout_text(&output),
            "new ran: x\nlogin\n",
            "{shell:?}"
        );
    }
}

/// Such a command made the hook read itself again and again until 2027-01-01.
#[test]
fn a_command_that_reads_the_start_file_itself_is_checked_once() {
    let home: Home = Home::new();
    let case: &str = "a_command_that_reads_the_start_file_itself_is_checked_once";
    for (shell, path) in installed(&EVERY_SHELL, case) {
        let read: &str = match shell {
            Shell::Bash => ". ~/.bashrc",
            Shell::Zsh => ". ~/.zshenv",
            Shell::Fish => "source $XDG_CONFIG_HOME/fish/config.fish",
            Shell::Pwsh => ". $PROFILE",
        };
        for (program, answer) in [("old", "new ran: x\n"), ("told", "told ran: x\n")] {
            let output: Output =
                home.run(&path, &[option_of(shell), &format!("{read}; {program} x")]);
            assert_eq!(common::stdout_text(&output), answer, "{shell:?}");
            assert_eq!(
                common::stderr_text(&output).lines().count(),
                1,
                "{shell:?}: {}",
                common::stderr_text(&output)
            );
        }
    }
}

/// The shell keeps its process number when it becomes another one,
/// and that other one got a command of its own.
#[test]
fn a_shell_that_takes_the_place_of_a_checked_one_is_checked_too() {
    let home: Home = Home::new();
    let case: &str = "a_shell_that_takes_the_place_of_a_checked_one_is_checked_too";
    for (shell, path) in installed(&[Shell::Bash, Shell::Zsh, Shell::Fish], case) {
        // The name is put together at run time, so the check of the first shell does not see it.
        let name: &str = path
            .file_name()
            .and_then(|name| return name.to_str())
            .expect("a name");
        let output: Output = home.run(
            &path,
            &[
                "-c",
                &format!("old x; exec env {name} -c \"$HELD\" stand-in"),
            ],
        );
        assert!(
            common::stdout_text(&output).starts_with("new ran: x\n"),
            "{shell:?}"
        );
        let inner: Output = Command::new(&path)
            .args(["-c", &format!("old x; exec {name} -c \"$HELD\"")])
            .current_dir(home.path())
            .env_clear()
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("XDG_STATE_HOME", home.path().join("state"))
            .env("XDG_DATA_HOME", home.path().join("data"))
            .env("PATH", home.search_path())
            .env("BASH_ENV", home.hook("bash"))
            .env("HELD", "stand-in --held")
            .stdin(Stdio::null())
            .output()
            .expect("start the shell");
        assert_eq!(common::stdout_text(&inner), "new ran: x\n", "{shell:?}");
        assert_eq!(inner.status.code(), Some(126), "{shell:?}");
    }
}

/// Programs rely on all of this.
#[test]
fn a_command_that_no_rule_matches_runs_as_without_the_hooks() {
    let home: Home = Home::new();
    let bare: Home = Home::new();
    bare.init("--no-shell");
    let case: &str = "a_command_that_no_rule_matches_runs_as_without_the_hooks";
    for (shell, path) in installed(&EVERY_SHELL, case) {
        let all: Vec<Vec<&str>> = match shell {
            Shell::Bash | Shell::Zsh => vec![
                vec!["-c", "echo \"$0 $*\"; exit 7", "name", "one", "two"],
                vec!["-euc", "echo $-; false; echo not reached"],
                vec!["-c", ""],
                vec!["-c", "echo one\n\n\n"],
                vec!["-c", "env | sort"],
                vec!["-c", "trap 'echo trap' EXIT; echo body; exit 3"],
            ],
            Shell::Fish => vec![
                vec!["-c", "echo $argv; exit 7", "one", "two"],
                vec!["-C", "echo first", "-c", "echo second"],
                vec!["-c", ""],
                vec!["-c", "echo one\n\n\n"],
                vec!["-c", "functions --names | string match '*before_enter*'"],
                vec!["--private", "-c", "echo [$fish_private_mode]"],
            ],
            Shell::Pwsh => vec![
                vec!["-Command", "Write-Output one; exit 7"],
                vec!["-NonInteractive", "-c", "echo", "one", "two"],
                vec!["-EncodedCommand", "ZQBjAGgAbwAgAGgAaQA="],
                vec!["-Command", "Write-Output one\n\n"],
            ],
        };
        for words in all {
            let with: Output = home.run(&path, &words);
            let without: Output = bare.run(&path, &words);
            // The two homes have different names, and `env` shows them.
            let plain = |text: String| -> String {
                return text
                    .replace(&home.path().display().to_string(), "HOME")
                    .replace(&bare.path().display().to_string(), "HOME");
            };
            assert_eq!(
                with.status.code(),
                without.status.code(),
                "{shell:?} {words:?}"
            );
            assert_eq!(
                plain(common::stdout_text(&with)),
                plain(common::stdout_text(&without)),
                "{shell:?} {words:?}"
            );
            assert_eq!(
                plain(common::stderr_text(&with)),
                plain(common::stderr_text(&without)),
                "{shell:?} {words:?}"
            );
        }
    }
}

/// A script file is a program of its own and not a command somebody gave,
/// also when an option behind it looks like the one for a command.
#[test]
fn a_script_file_is_not_checked_in_any_shell() {
    let home: Home = Home::new();
    for (shell, path) in installed(&EVERY_SHELL, "a_script_file_is_not_checked_in_any_shell") {
        let script: PathBuf = home.path().join("script.ps1");
        fs::write(&script, "stand-in --held\n").expect("write a script");
        let words: Vec<&str> = vec![
            script.to_str().expect("a plain path"),
            "-c",
            "stand-in --held",
        ];
        let output: Output = home.run(&path, &words);
        assert_eq!(
            common::stdout_text(&output),
            "stand-in ran: --held\n",
            "{shell:?}"
        );
    }
}

/// `ZDOTDIR` is often set in `~/.zshenv` itself,
/// so some programs start zsh with it and others without.
#[test]
fn zsh_is_checked_with_and_without_a_folder_of_its_own() {
    let Some(path) = shell_path(Shell::Zsh) else {
        println!(
            "{}",
            skip_message(
                Shell::Zsh,
                "zsh_is_checked_with_and_without_a_folder_of_its_own"
            )
        );
        return;
    };
    let home: Home = Home::new();
    let folder: PathBuf = home.path().join("zsh");
    fs::create_dir(&folder).expect("make the folder for zsh");
    let moved: &str = folder.to_str().expect("a plain path");
    let done: Output = common::run_cli_in_home(
        &["init", "--every-shell"],
        "",
        home.path(),
        &[("PATH", &home.search_path()), ("ZDOTDIR", moved)],
    );
    assert_eq!(
        done.status.code(),
        Some(0),
        "{}",
        common::stderr_text(&done)
    );
    for variable in [None, Some(moved)] {
        let mut command = Command::new(&path);
        command
            .args(["-c", "stand-in --held"])
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("XDG_STATE_HOME", home.path().join("state"))
            .env("PATH", home.search_path())
            .env_remove("ZDOTDIR")
            .env_remove("BEFORE_ENTER");
        if let Some(zdotdir) = variable {
            command.env("ZDOTDIR", zdotdir);
        }
        let output: Output = command.output().expect("start zsh");
        assert_eq!(output.status.code(), Some(126), "{variable:?}");
    }
}

/// Every place that was written comes back as it was,
/// and a file that was made for a line goes.
#[test]
fn no_shell_leaves_nothing_behind() {
    let home: Home = Home::new();
    let gone: Output = home.init("--no-shell");
    assert_eq!(
        gone.status.code(),
        Some(0),
        "{}",
        common::stderr_text(&gone)
    );
    for ending in ["bash", "zsh", "fish", "ps1"] {
        assert!(!home.hook(ending).exists(), "{ending}");
    }
    assert!(!home.path().join(".zshenv").exists());
    assert!(
        !home
            .path()
            .join("config/environment.d/60-monochromatic-before-enter.conf")
            .exists()
    );
    let again: Output = home.init("--no-shell");
    assert_eq!(common::stdout_text(&again), "");
}

/// A person who runs it twice reads that nothing is left to do,
/// and after the first run what was changed.
#[test]
fn init_names_every_file_it_changed() {
    let home: Home = Home::new();
    let again: Output = home.init("--every-shell");
    assert_eq!(
        common::stdout_text(&again),
        "Every shell here already loads the hook of before-enter.\n"
    );
    let start_file: PathBuf = home.path().join(".bashrc");
    let text: String = fs::read_to_string(&start_file).expect("read the start file");
    let without: String = text
        .lines()
        .filter(|line| {
            return !line.contains("before-a-command-without-a-prompt")
                && !line.contains("bash -c");
        })
        .map(|line| return format!("{line}\n"))
        .collect();
    fs::write(&start_file, without).expect("take the line out by hand");
    let told: String = common::stdout_text(&home.init("--every-shell"));
    assert!(
        told.contains(".bashrc: commands that programs run with bash -c are checked too."),
        "{told}"
    );
    assert_eq!(
        fs::read_to_string(&start_file).expect("read the start file"),
        text
    );
}
