//! What:
//! The controls of `chromapm init bash`,
//! `chromapm init zsh`,
//! `chromapm init fish` and `chromapm init pwsh`,
//! typed into those four real shells through their start files.
//! Why:
//! A hook text is a program in four shell languages,
//! and only the real shell proves that `cd project && command` works,
//! that leaving takes exactly the added folders away,
//! that an unallowed list warns once and a change on disk counts at the next command,
//! and that the texts pass each shell's own syntax checker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-shell-hooks-of-a-checkouts-folder-list.test.ts
//! for (const shell of ['bash', 'zsh', 'fish', 'pwsh']) expect(runShell(fixture, shell, env, prelude, commands)).toContain(marker);
//! ```

use monochromatic_empty_home as _;

/// What:
/// the shared fixture and shell runner beside this test.
/// Why:
/// every control builds the same disposable checkout and types into a real shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shellHooks from './shell_hooks/mod.ts';
/// ```
#[path = "shell_hooks/mod.rs"]
mod shell_hooks;

/// What:
/// `fs` reads and writes the checker files and the fixture folders.
/// Why:
/// The syntax checks write each printed text to its own file and the controls create extra folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, mkdirSync, readFileSync, existsSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `PermissionsExt` adds the numeric Unix mode to file permissions.
/// Why:
/// The trap programs must be executable for the shell to try them if the hook calls one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `PathBuf` is an owned path.
/// Why:
/// The fixture and the checker keep paths of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are plain strings in TS.
/// ```
use std::path::PathBuf;
/// What:
/// `Command` starts the shell checkers.
/// Why:
/// Each shell's own checker must read the file the command printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// the four shell names in the order every control runs them.
/// Why:
/// all four shells must behave alike,
/// and one list keeps a run from skipping one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['bash', 'zsh', 'fish', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["bash", "zsh", "fish", "pwsh"];

/// What:
/// One shell's line that prints the exported folder record or `unset` with a named marker.
/// Why:
/// The record travels to child shells through the environment,
/// and each shell spells an unset variable differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printRecord(shell: string, label: string): string { ... }
/// ```
fn print_record(
    shell: &str,
    label: &str,
) -> String {
    if shell == "pwsh" {
        return format!(
            "if ($null -eq [System.Environment]::GetEnvironmentVariable('CHROMAPM_FOLDERS_ON_PATH')) {{ Write-Output (\"@@\" + \"RECORD_{label}:unset\") }} else {{ Write-Output (\"@@\" + \"RECORD_{label}:\" + [System.Environment]::GetEnvironmentVariable('CHROMAPM_FOLDERS_ON_PATH')) }}"
        );
    }
    if shell == "fish" {
        return format!(
            "set --query CHROMAPM_FOLDERS_ON_PATH; and echo \"@@\"RECORD_{label}:(string join : -- $CHROMAPM_FOLDERS_ON_PATH); or echo \"@@\"RECORD_{label}:unset"
        );
    }
    return format!("echo \"@@\"RECORD_{label}:\"${{CHROMAPM_FOLDERS_ON_PATH-unset}}\"");
}

/// What:
/// Reads the text one `print_record` marker printed out of a shell's output.
/// Why:
/// Checks compare the whole record without depending on a prompt's colors or control codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printedRecord(output: string, label: string): string { ... }
/// ```
fn printed_record(
    output: &str,
    label: &str,
) -> String {
    let marker: String = format!("@@RECORD_{label}:");
    let start: usize = match output.find(&marker) {
        Some(index) => index,
        None => panic!("no record {label} in output:\n{output}"),
    };
    let rest: &str = &output[start + marker.len()..];
    let stop: usize = match rest.find(['\r', '\n', '\x1b']) {
        Some(index) => index,
        None => rest.len(),
    };
    return rest[..stop].to_string();
}

/// What:
/// The three printed hook texts are accepted by bash -n,
/// zsh -n and fish --no-execute.
/// Why:
/// The texts live in files with their own extensions,
/// and each shell's checker is the proof that its own language parses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [shell, checker] of [['bash','-n'],['zsh','-n'],['fish','--no-execute']]) expect(spawnSync(shell, [checker, file]).status).toBe(0);
/// ```
#[test]
fn each_shell_checker_accepts_the_printed_hook_text() {
    for shell in SHELLS {
        let text: String = shell_hooks::hook_text(shell);
        let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("checker scratch");
        let extension: &str = match shell {
            "bash" => "bash",
            "zsh" => "zsh",
            "pwsh" => "ps1",
            _ => "fish",
        };
        let file: PathBuf = directory.path().join(format!("hook.{extension}"));
        fs::write(&file, &text).expect("write the printed text");
        if shell == "pwsh" {
            let parser_program: &str = "$t=$null;$e=$null;[void][System.Management.Automation.Language.Parser]::ParseFile($env:PWSH_CHECK_FILE,[ref]$t,[ref]$e); if ($e.Count -gt 0) { foreach ($x in $e) { [Console]::Error.WriteLine($x.Message) }; exit 1 }";
            let answer = Command::new(shell_hooks::pwsh_binary())
                .env_clear()
                .env("HOME", directory.path())
                .env("XDG_STATE_HOME", directory.path())
                .env("PWSH_CHECK_FILE", &file)
                .args(["-NoProfile", "-Command", parser_program])
                .output()
                .expect("run the PowerShell parser");
            assert!(
                answer.status.success(),
                "{shell} rejected its hook text: {}",
                String::from_utf8_lossy(&answer.stderr)
            );
            continue;
        }
        let (checker, flag): (&str, &str) = match shell {
            "bash" => ("bash", "-n"),
            "zsh" => ("zsh", "-n"),
            _ => ("fish", "--no-execute"),
        };
        let answer = Command::new(checker)
            .arg(flag)
            .arg(&file)
            .output()
            .expect("run the shell checker");
        assert!(
            answer.status.success(),
            "{shell} rejected its hook text: {}",
            String::from_utf8_lossy(&answer.stderr)
        );
    }
}

/// What:
/// Inside an allowed checkout,
/// `cd project && command`,
/// `pushd` and `popd` work in all four shells,
/// folders stand behind the person's own,
/// and leaving takes exactly the added folders away.
/// Why:
/// This is the main promise:
/// a checkout's folders follow the folder with no extra Enter and only while inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of SHELLS) {
///   const output = runShell(fixture, shell, [], '', `cd ${project} && project-tool ...`);
///   expect(printedPath(output, 'in')).toEqual([personBin, '/usr/bin', '/bin', scripts, tabFolder]);
/// }
/// ```
#[test]
fn folders_follow_cd_pushd_and_popd_in_all_four_shells() {
    let tab_folder: &str = "folder with\ta tab";
    let list: String = format!("# a comment line\nscripts\n{tab_folder}\n");
    let fixture = shell_hooks::fixture(&list, true);
    let tab_path = fixture.project.join(tab_folder);
    fs::create_dir_all(&tab_path).expect("make the folder whose name holds a tab");
    shell_hooks::write_executable(&tab_path.join("tab-tool"), "@@TOOL:tab");
    let project = fixture.project.display().to_string();
    let outside = fixture.outside.display().to_string();
    for shell in SHELLS {
        let in_line: String = shell_hooks::print_path(shell, "in");
        let out_line: String = shell_hooks::print_path(shell, "out");
        let pop_line: String = shell_hooks::print_path(shell, "pop");
        let absent: String = shell_hooks::absent_command(shell, "project-tool");
        let commands: String = format!(
            "cd {project} && project-tool && both-tool && tab-tool\n{in_line}\ncd {outside}\n{absent}\n{out_line}\npushd {project} > /dev/null && project-tool\npopd > /dev/null\n{absent}\n{pop_line}\n"
        );
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        assert!(
            output.contains("@@TOOL:project"),
            "{shell}: project-tool did not run inside the checkout:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:tab"),
            "{shell}: a folder holding a tab did not reach PATH:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:both-person"),
            "{shell}: the person's folder did not stand ahead of the checkout's:\n{output}"
        );
        assert!(
            !output.contains("@@TOOL:both-project"),
            "{shell}: the checkout's copy beat the person's own:\n{output}"
        );
        assert_eq!(
            output.matches("@@GONE").count(),
            2,
            "{shell}: leaving did not take the folder away:\n{output}"
        );
        let expected: Vec<String> = vec![
            fixture.person_bin.display().to_string(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
            fixture.project.join("scripts").display().to_string(),
            tab_path.display().to_string(),
        ];
        assert_eq!(
            shell_hooks::printed_path(&output, "in"),
            expected,
            "{shell}: folders inside the checkout were in the wrong order:\n{output}"
        );
        let after: Vec<String> = vec![
            fixture.person_bin.display().to_string(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
        ];
        assert_eq!(
            shell_hooks::printed_path(&output, "out"),
            after,
            "{shell}: leaving did not restore PATH:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "pop"),
            after,
            "{shell}: popd did not restore PATH:\n{output}"
        );
    }
}

/// What:
/// A worktree's own list counts inside it and the outer checkout's list does not.
/// Why:
/// A worktree inside a checkout is its own checkout,
/// and the outer list would add folders of another tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(printedPath(output, 'inner')).toContain(join(inner, 'inner-scripts'));
/// expect(printedPath(output, 'inner')).not.toContain(join(outer, 'outer-scripts'));
/// ```
#[test]
fn a_worktrees_own_list_counts_and_the_outer_one_does_not() {
    let fixture = shell_hooks::fixture("outer-scripts\n", true);
    fs::create_dir_all(fixture.project.join(".git")).expect("make the outer git folder");
    fs::create_dir_all(fixture.project.join("outer-scripts")).expect("make the outer folder");
    let inner = fixture.project.join("worktree");
    fs::create_dir_all(inner.join(".chromapm")).expect("make the inner list folder");
    fs::create_dir_all(inner.join("inner-scripts")).expect("make the inner folder");
    fs::create_dir_all(inner.join("sub")).expect("make a folder inside the worktree");
    fs::write(inner.join(".git"), "gitdir: somewhere\n").expect("write the worktree git file");
    fs::write(
        inner.join(".chromapm").join("environment.list"),
        "inner-scripts\n",
    )
    .expect("write the inner list");
    shell_hooks::write_allowed_copy(&fixture.state, &inner);
    let bare = fixture.project.join("worktree-without-a-list");
    fs::create_dir_all(bare.join("sub")).expect("make a folder inside the empty worktree");
    fs::write(bare.join(".git"), "gitdir: somewhere\n")
        .expect("write the empty worktree's git file");
    let inner_sub = inner.join("sub").display().to_string();
    let bare_sub = bare.join("sub").display().to_string();
    let outer = fixture.project.display().to_string();
    for shell in SHELLS {
        let inner_line: String = shell_hooks::print_path(shell, "inner");
        let bare_line: String = shell_hooks::print_path(shell, "bare");
        let outer_line: String = shell_hooks::print_path(shell, "outer");
        let commands: String = format!(
            "cd {inner_sub}\n{inner_line}\ncd {bare_sub}\n{bare_line}\ncd {outer}\n{outer_line}\n"
        );
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        let inner_path: Vec<String> = shell_hooks::printed_path(&output, "inner");
        assert!(
            inner_path.contains(&inner.join("inner-scripts").display().to_string()),
            "{shell}: the worktree's own folder was not added:\n{output}"
        );
        assert!(
            !inner_path.contains(&fixture.project.join("outer-scripts").display().to_string()),
            "{shell}: the outer checkout's folder leaked into the worktree:\n{output}"
        );
        let bare_path: Vec<String> = shell_hooks::printed_path(&output, "bare");
        assert!(
            !bare_path.contains(&fixture.project.join("outer-scripts").display().to_string()),
            "{shell}: the outer checkout's folder leaked into a worktree with no list:\n{output}"
        );
        let outer_path: Vec<String> = shell_hooks::printed_path(&output, "outer");
        assert!(
            outer_path.contains(&fixture.project.join("outer-scripts").display().to_string()),
            "{shell}: the outer checkout's own folder did not return:\n{output}"
        );
    }
}

/// What:
/// An unallowed list adds nothing and warns once with `chromapm allow`,
/// not at every prompt.
/// Why:
/// A downloaded project asks first and the warning must not repeat at each prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runShell(fixtureWithoutCopy, shell, [], '', `cd ${project}\ntrue\ntrue\ntrue\n`);
/// expect(output.match(/chromapm allow/g)).toHaveLength(1);
/// ```
#[test]
fn an_unallowed_list_adds_nothing_and_warns_once() {
    let fixture = shell_hooks::fixture("scripts\n", false);
    shell_hooks::prepare_allowed_folders(&fixture.state, &fixture.project);
    let project = fixture.project.display().to_string();
    for shell in SHELLS {
        shell_hooks::remove_allowed_copy(&fixture.state, &fixture.project);
        let before_line: String = shell_hooks::print_path(shell, "before");
        let noop: &str = shell_hooks::noop_line(shell);
        let commands: String =
            format!("cd {project}\n{noop}\n{noop}\n{noop}\n{before_line}\n{noop}\n");
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        assert_eq!(
            output.matches("chromapm allow").count(),
            1,
            "{shell}: the unallowed warning did not appear exactly once:\n{output}"
        );
        let before_path: Vec<String> = shell_hooks::printed_path(&output, "before");
        assert!(
            !before_path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: an unallowed list added a folder:\n{output}"
        );
    }
}

/// What:
/// The hint about a list that is not allowed comes on every entering and when the list changed,
/// and not while a person moves around inside of the project.
/// Why:
/// Somebody who comes back needs it again,
/// and one that repeats itself is soon overlooked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runShell(fixture, shell, [], '', `cd ${project}\ncd inside\ncd ..\ncd /\ncd ${project}\necho more >> ${list}\ntrue\n`);
/// expect(output.match(/chromapm allow/g)).toHaveLength(3);
/// ```
#[test]
fn an_unallowed_list_warns_on_every_entering_and_not_inside() {
    let fixture = shell_hooks::fixture("scripts\n", false);
    shell_hooks::prepare_allowed_folders(&fixture.state, &fixture.project);
    let project = fixture.project.display().to_string();
    std::fs::create_dir_all(fixture.project.join("inside")).expect("make a folder of the project");
    for shell in SHELLS {
        shell_hooks::remove_allowed_copy(&fixture.state, &fixture.project);
        let noop: &str = shell_hooks::noop_line(shell);
        let inside: String =
            format!("cd {project}\ncd inside\ncd ..\ncd inside\ncd {project}\n{noop}\n");
        let moving: String = shell_hooks::run_shell(&fixture, shell, &[], "", &inside);
        assert_eq!(
            moving.matches("chromapm allow").count(),
            1,
            "{shell}: moving around inside of the project repeated the hint:\n{moving}"
        );
        let again: String = format!("cd {project}\ncd /\ncd {project}\n{noop}\n");
        let returning: String = shell_hooks::run_shell(&fixture, shell, &[], "", &again);
        assert_eq!(
            returning.matches("chromapm allow").count(),
            2,
            "{shell}: coming back into the project did not bring the hint again:\n{returning}"
        );
        let changing: String = format!(
            "cd {project}\n{noop}\necho more-{shell} >> .chromapm/environment.list\n{noop}\n{noop}\n"
        );
        let changed: String = shell_hooks::run_shell(&fixture, shell, &[], "", &changing);
        assert_eq!(
            changed.matches("chromapm allow").count(),
            2,
            "{shell}: a changed list did not bring the hint again:\n{changed}"
        );
    }
}

/// What:
/// An allow or forbid in the terminal changes PATH at the next command without another `cd`.
/// Why:
/// A person answering the question must see the result at once,
/// and taking the answer back must work the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runShell(fixture, shell, [], '', `cd project\ncp list allowed\nproject-tool\nrm allowed\ncommand -v project-tool || echo GONE`);
/// expect(output).toContain('@@TOOL:project');
/// expect(output).toContain('@@GONE');
/// ```
#[test]
fn an_allow_or_forbid_in_the_terminal_counts_at_the_next_command() {
    let fixture = shell_hooks::fixture("scripts\n", false);
    shell_hooks::prepare_allowed_folders(&fixture.state, &fixture.project);
    let project = fixture.project.display().to_string();
    let binary: &str = env!("CARGO_BIN_EXE_chromapm");
    for shell in SHELLS {
        shell_hooks::remove_allowed_copy(&fixture.state, &fixture.project);
        let after_line: String = shell_hooks::print_path(shell, "after");
        let chromapm: String = shell_hooks::chromapm_invocation(shell);
        let absent: String = shell_hooks::absent_command(shell, "project-tool");
        let commands: String = format!(
            "cd {project}\n{chromapm} allow --yes\nproject-tool\n{after_line}\n{chromapm} forbid\n{absent}\n"
        );
        let output: String =
            shell_hooks::run_shell(&fixture, shell, &[("CHROMAPM", binary)], "", &commands);
        assert!(
            output.contains("@@TOOL:project"),
            "{shell}: an allow in the terminal did not count at the next command:\n{output}"
        );
        let after_path: Vec<String> = shell_hooks::printed_path(&output, "after");
        assert!(
            after_path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: the allowed folder was not on PATH:\n{output}"
        );
        assert!(
            output.contains("@@GONE"),
            "{shell}: a forbid in the terminal did not take the folder away at the next command:\n{output}"
        );
    }
}

/// What:
/// A folder already on PATH is never duplicated or taken away,
/// a folder the person adds meanwhile stays,
/// and a removed folder is not put back.
/// Why:
/// The owner chose that a person may always set PATH and that only what the hook added leaves with the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(printedPath(preloaded, 'in')).toEqual([personBin, scripts, '/usr/bin', '/bin']);
/// expect(printedPath(preloaded, 'out')).toEqual([personBin, scripts, '/usr/bin', '/bin']);
/// ```
#[test]
fn a_folder_the_person_had_or_changed_stays_as_they_left_it() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let scripts = fixture.project.join("scripts").display().to_string();
    let preloaded: String = format!("{}:{scripts}:/usr/bin:/bin", fixture.person_bin.display());
    let project = fixture.project.display().to_string();
    let outside = fixture.outside.display().to_string();
    for shell in SHELLS {
        let in_line: String = shell_hooks::print_path(shell, "prein");
        let out_line: String = shell_hooks::print_path(shell, "preout");
        let commands: String = format!("cd {project}\n{in_line}\ncd {outside}\n{out_line}\n");
        let output: String =
            shell_hooks::run_shell(&fixture, shell, &[("PATH", &preloaded)], "", &commands);
        let expected: Vec<String> = vec![
            fixture.person_bin.display().to_string(),
            scripts.clone(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
        ];
        assert_eq!(
            shell_hooks::printed_path(&output, "prein"),
            expected,
            "{shell}: a preexisting folder was duplicated or moved:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "preout"),
            expected,
            "{shell}: a preexisting folder was taken away on leaving:\n{output}"
        );
        let changed_before: String = match shell {
            "fish" => {
                let mut parts: Vec<String> = vec![
                    fixture.person_bin.display().to_string(),
                    "/usr/bin".to_string(),
                    "/bin".to_string(),
                    "/extra/bin".to_string(),
                ];
                let mut command = String::from("set -gx PATH");
                for part in &parts {
                    command.push_str(&format!(" '{part}'"));
                }
                parts.clear();
                command
            }
            "pwsh" => format!(
                "$env:PATH = '{}:/usr/bin:/bin:/extra/bin'",
                fixture.person_bin.display()
            ),
            _ => format!(
                "PATH='{}:/usr/bin:/bin:/extra/bin'",
                fixture.person_bin.display()
            ),
        };
        let changed_in: String = shell_hooks::print_path(shell, "changein");
        let changed_out: String = shell_hooks::print_path(shell, "changeout");
        let changed_commands: String =
            format!("cd {project}\n{changed_before}\n{changed_in}\ncd {outside}\n{changed_out}\n");
        let changed_output: String =
            shell_hooks::run_shell(&fixture, shell, &[], "", &changed_commands);
        let changed_expected: Vec<String> = vec![
            fixture.person_bin.display().to_string(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
            "/extra/bin".to_string(),
        ];
        assert_eq!(
            shell_hooks::printed_path(&changed_output, "changein"),
            changed_expected,
            "{shell}: the person's change inside the checkout did not stand:\n{changed_output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&changed_output, "changeout"),
            changed_expected,
            "{shell}: leaving put a folder back or removed the person's own:\n{changed_output}"
        );
    }
}

/// What:
/// An agent shell puts the three shadow folders first in the order search,
/// pnpm and cargo,
/// and an ordinary shell puts them behind the person's own folders with the rest of the list.
/// Why:
/// `.cache/path.bash` did that for agents,
/// and the hook replaces it without changing a person's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(path.slice(0, 3)).toEqual([search, pnpm, cargo]);
/// expect(path.indexOf(personBin)).toBeLessThan(path.indexOf(scripts));
/// ```
#[test]
fn an_agent_shell_gets_the_shadow_folders_first() {
    let list: &str =
        "scripts\n.cache/search-shadow-bin\n.cache/pnpm-shadow-bin\n.cache/cargo-shadow-bin\n";
    let fixture = shell_hooks::fixture(list, true);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ] {
        fs::create_dir_all(fixture.project.join(relative)).expect("make a shadow folder");
    }
    let project = fixture.project.display().to_string();
    let search_bin = fixture
        .project
        .join(".cache/search-shadow-bin")
        .display()
        .to_string();
    let pnpm_bin = fixture
        .project
        .join(".cache/pnpm-shadow-bin")
        .display()
        .to_string();
    let cargo_bin = fixture
        .project
        .join(".cache/cargo-shadow-bin")
        .display()
        .to_string();
    let scripts = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let agent_variable: &str = match shell {
            "bash" => "CLAUDECODE",
            "zsh" => "PI_CODING_AGENT",
            "pwsh" => "CLAUDE_CODE_ENTRYPOINT",
            _ => "CODEX_THREAD_ID",
        };
        let agent_line: String = shell_hooks::print_path(shell, "agent");
        let agent_commands: String = format!("cd {project}\n{agent_line}\n");
        let agent_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[(agent_variable, "1")],
            "",
            &agent_commands,
        );
        let agent_path: Vec<String> = shell_hooks::printed_path(&agent_output, "agent");
        assert_eq!(
            &agent_path[..3],
            &[search_bin.clone(), pnpm_bin.clone(), cargo_bin.clone(),],
            "{shell}: the shadow folders were not first in order:\n{agent_output}"
        );
        let person_position: usize = agent_path
            .iter()
            .position(|entry| return entry == &fixture.person_bin.display().to_string())
            .expect("the person's folder is on PATH");
        let scripts_position: usize = agent_path
            .iter()
            .position(|entry| return entry == &scripts)
            .expect("the scripts folder is on PATH");
        assert!(
            person_position < scripts_position,
            "{shell}: a checkout folder stood ahead of the person's own in an agent shell:\n{agent_output}"
        );
        let plain_line: String = shell_hooks::print_path(shell, "plain");
        let plain_commands: String = format!("cd {project}\n{plain_line}\n");
        let plain_output: String =
            shell_hooks::run_shell(&fixture, shell, &[], "", &plain_commands);
        let plain_path: Vec<String> = shell_hooks::printed_path(&plain_output, "plain");
        let plain_person: usize = plain_path
            .iter()
            .position(|entry| return entry == &fixture.person_bin.display().to_string())
            .expect("the person's folder is on PATH");
        let plain_search: usize = plain_path
            .iter()
            .position(|entry| return entry == &search_bin)
            .expect("the search folder is on PATH");
        assert!(
            plain_person < plain_search,
            "{shell}: an ordinary shell put a shadow folder ahead of the person's own:\n{plain_output}"
        );
    }
}

/// What:
/// Every one of the five agent variables marks the shell as an agent in every shell.
/// Why:
/// `.cache/path.bash` names five variables,
/// and any one of them alone must turn the order around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of AGENT_VARIABLES) expect(firstThree(path)).toEqual(shadowFolders);
/// ```
#[test]
fn each_of_the_five_agent_variables_counts() {
    let list: &str =
        "scripts\n.cache/search-shadow-bin\n.cache/pnpm-shadow-bin\n.cache/cargo-shadow-bin\n";
    let fixture = shell_hooks::fixture(list, true);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ] {
        fs::create_dir_all(fixture.project.join(relative)).expect("make a shadow folder");
    }
    let project = fixture.project.display().to_string();
    let search_bin = fixture
        .project
        .join(".cache/search-shadow-bin")
        .display()
        .to_string();
    for shell in SHELLS {
        for name in [
            "CLAUDECODE",
            "CLAUDE_CODE_ENTRYPOINT",
            "MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING",
            "PI_CODING_AGENT",
            "CODEX_THREAD_ID",
        ] {
            let path_line: String = shell_hooks::print_path(shell, "agentvar");
            let commands: String = format!("cd {project}\n{path_line}\n");
            let output: String =
                shell_hooks::run_shell(&fixture, shell, &[(name, "")], "", &commands);
            let path: Vec<String> = shell_hooks::printed_path(&output, "agentvar");
            assert_eq!(
                path.first().map(String::as_str),
                Some(search_bin.as_str()),
                "{shell}: {name} did not mark an agent shell:\n{output}"
            );
        }
    }
}

/// What:
/// A non-interactive agent bash finds `cargo` after `cd DIR` through `BASH_ENV` and through functions exported with `declare -f`.
/// Why:
/// Agents run `bash -c 'cd DIR && cargo ...'` with no prompt and no terminal,
/// and both ways of loading the hook functions into that bash must work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runBashWithBashEnv()).toContain('@@TOOL:shadow-cargo');
/// expect(runBashWithExportedFunctions()).toContain('@@TOOL:shadow-cargo');
/// ```
#[test]
fn agent_bash_without_a_prompt_finds_cargo_through_bash_env_and_exported_functions() {
    let list: &str = "scripts\n.cache/cargo-shadow-bin\n.cache/chromapm-bin\n";
    let fixture = shell_hooks::fixture(list, true);
    let shadow_cargo = fixture.project.join(".cache/cargo-shadow-bin/cargo");
    let real_cargo = fixture.project.join(".cache/chromapm-bin/cargo");
    shell_hooks::write_executable(&shadow_cargo, "@@TOOL:shadow-cargo");
    shell_hooks::write_executable(&real_cargo, "@@TOOL:real-cargo");
    let hook_file: PathBuf = fixture.directory.path().join("hook.bash");
    fs::write(&hook_file, shell_hooks::hook_text("bash")).expect("write the bash hook file");
    let project = fixture.project.display().to_string();
    let bash_program: String = shell_hooks::program_path("bash");
    let path_value: String = shell_hooks::base_path(&fixture);
    let bash_env_answer = Command::new(&bash_program)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", &path_value)
        .env("CLAUDECODE", "1")
        .env("BASH_ENV", &hook_file)
        .args(["-c", &format!("cd {project} && cargo")])
        .current_dir(&fixture.outside)
        .output()
        .expect("run bash with BASH_ENV");
    let bash_env_text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&bash_env_answer.stdout),
        String::from_utf8_lossy(&bash_env_answer.stderr)
    );
    assert!(
        bash_env_answer.status.success() && bash_env_text.contains("@@TOOL:shadow-cargo"),
        "BASH_ENV did not reach cargo after cd:\n{bash_env_text}"
    );
    let parent_script: String = format!(
        "source '{}'\nexport -f $(compgen -A function)\nbash -c 'cd {project} && cargo'\n",
        hook_file.display()
    );
    let exported_answer = Command::new(&bash_program)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", &path_value)
        .env("CLAUDECODE", "1")
        .args(["-c", &parent_script])
        .current_dir(&fixture.outside)
        .output()
        .expect("run bash with exported functions");
    let exported_text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&exported_answer.stdout),
        String::from_utf8_lossy(&exported_answer.stderr)
    );
    assert!(
        exported_answer.status.success() && exported_text.contains("@@TOOL:shadow-cargo"),
        "exported functions did not reach cargo after cd:\n{exported_text}"
    );
    let plain_answer = Command::new(&bash_program)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", &path_value)
        .env("CLAUDECODE", "1")
        .args(["-c", &format!("cd {project} && cargo")])
        .current_dir(&fixture.outside)
        .output()
        .expect("run bash without the hook");
    let plain_text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&plain_answer.stdout),
        String::from_utf8_lossy(&plain_answer.stderr)
    );
    assert!(
        !plain_text.contains("@@TOOL:shadow-cargo"),
        "a plain bash child found cargo without the hook:\n{plain_text}"
    );
}

/// What:
/// A bash with `set -euo pipefail` and its own `PROMPT_COMMAND` goes on working,
/// and the exit status of the last command stays visible to the next one.
/// Why:
/// The hook adds a prompt command to the person's own,
/// and its functions must survive strict options and failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runShell(fixture, 'bash', [], `set -euo pipefail\nPROMPT_COMMAND='echo "@@"USERPROMPT'`, commands);
/// expect(output).toContain('@@USERPROMPT');
/// expect(output).toContain('@@STATUS:1');
/// ```
#[test]
fn bash_with_strict_options_and_its_own_prompt_command_goes_on_working() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let project = fixture.project.display().to_string();
    let outside = fixture.outside.display().to_string();
    let prelude_string: &str = "set -euo pipefail\nPROMPT_COMMAND='echo \"@@\"USERPROMPT'";
    let prelude_array: &str = "set -euo pipefail\nPROMPT_COMMAND=('echo \"@@\"USERPROMPT')";
    for prelude in [prelude_string, prelude_array] {
        let commands: String = format!(
            "cd {project} && project-tool | cat\necho \"@@\"STATUS:$?\n! true\necho \"@@\"STATUS:$?\necho \"@@\"ALIVE\ncd {outside}\ncommand -v project-tool || echo \"@@\"GONE\n"
        );
        let output: String = shell_hooks::run_shell(&fixture, "bash", &[], prelude, &commands);
        assert!(
            output.contains("@@USERPROMPT"),
            "the person's PROMPT_COMMAND did not run:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:project"),
            "the hook did not put the checkout on PATH under strict options:\n{output}"
        );
        assert!(
            output.contains("@@STATUS:1"),
            "the last command's exit status did not stay:\n{output}"
        );
        assert!(
            output.contains("@@ALIVE"),
            "set -e ended the shell after a failed command:\n{output}"
        );
        assert!(
            output.contains("@@GONE"),
            "leaving did not take the checkout off PATH:\n{output}"
        );
    }
}

/// What:
/// A fish prompt written by the person keeps running beside the hook,
/// and a failed command's status stays.
/// Why:
/// The hook must not replace fish_prompt,
/// and a shell's `$status` must still be the last command's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runShell(fixture, 'fish', [], 'function fish_prompt; echo "@@"OWNPROMPT; end', 'false\necho "@@"STATUS:$status');
/// expect(output).toContain('@@OWNPROMPT');
/// expect(output).toContain('@@STATUS:1');
/// ```
#[test]
fn fish_prompt_written_by_the_person_goes_on_working() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let project = fixture.project.display().to_string();
    let prelude: &str = "function fish_prompt; echo \"@@\"OWNPROMPT; end";
    let commands: String = format!(
        "cd {project} && project-tool\nfalse\necho \"@@\"STATUS:$status\necho \"@@\"ALIVE\n"
    );
    let output: String = shell_hooks::run_shell(&fixture, "fish", &[], prelude, &commands);
    assert!(
        output.contains("@@OWNPROMPT"),
        "the person's fish_prompt did not run:\n{output}"
    );
    assert!(
        output.contains("@@TOOL:project"),
        "the hook did not put the checkout on PATH in fish:\n{output}"
    );
    assert!(
        output.contains("@@STATUS:1"),
        "fish's status of the last command did not stay:\n{output}"
    );
    assert!(
        output.contains("@@ALIVE"),
        "the fish session did not continue after a failed command:\n{output}"
    );
}

/// What:
/// An ordinary prompt and a `cd` start no program and use no regular expression.
/// Why:
/// The brief forbids a program,
/// jq or a regex engine in the hook on a prompt or `cd`,
/// and a PATH holding only traps for their names catches any call by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runShell(fixture, shell, [['PATH', trapDir]], '', `cd ${project}\n:\ncd ..\n`);
/// expect(existsSync(trapMarker)).toBe(false);
/// ```
#[test]
fn an_ordinary_prompt_and_cd_start_no_program() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let trap_dir: PathBuf = fixture.directory.path().join("trap-bin");
    fs::create_dir_all(&trap_dir).expect("make the trap folder");
    let trap_marker: PathBuf = fixture.directory.path().join("a-program-was-started");
    let names: [&str; 10] = [
        "realpath", "stat", "cat", "cmp", "jq", "tr", "sed", "awk", "grep", "dirname",
    ];
    for name in names {
        let script: String = format!(
            "#!/bin/sh\necho '{name}' >> '{}'\nexit 1\n",
            trap_marker.display()
        );
        let target: PathBuf = trap_dir.join(name);
        fs::write(&target, script).expect("write a trap program");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755))
            .expect("make the trap executable");
    }
    let trap_path: String = trap_dir.display().to_string();
    let project = fixture.project.display().to_string();
    let outside = fixture.outside.display().to_string();
    for shell in SHELLS {
        let in_line: String = shell_hooks::print_path(shell, "trapin");
        let noop: &str = shell_hooks::noop_line(shell);
        let commands: String =
            format!("cd {project}\n{in_line}\ncd {outside}\n{noop}\ncd {project}\n{noop}\n");
        let output: String =
            shell_hooks::run_shell(&fixture, shell, &[("PATH", &trap_path)], "", &commands);
        assert!(
            !trap_marker.exists(),
            "{shell}: the hook started a program on a prompt or cd: {:?}",
            fs::read_to_string(&trap_marker).unwrap_or_default()
        );
        let path: Vec<String> = shell_hooks::printed_path(&output, "trapin");
        assert!(
            path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: the hook did not work with no program on PATH:\n{output}"
        );
    }
}

/// What:
/// A checkout whose physical path holds a tab and whose folders lie under a long chain of folders works.
/// Why:
/// The allowed list lives under the checkout's physical path,
/// so a tab there and a total path longer than one name must work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = fixtureNamed('scripts\n', true, 'project\twith\ttabs');
/// expect(runShell(...)).toContain('@@TOOL:project');
/// ```
#[test]
fn a_tabbed_checkout_path_and_a_long_folder_chain_work() {
    let fixture = shell_hooks::fixture_named("scripts\n", true, &format!("project\twith\ttabs"));
    let mut deep_project: PathBuf = fixture.directory.path().join("deep");
    for index in 0..12 {
        deep_project.push(format!("a_very_long_folder_name_{index:02}_"));
    }
    deep_project.push("checkout");
    fs::create_dir_all(deep_project.join(".chromapm")).expect("make the deep list folder");
    fs::create_dir_all(deep_project.join("scripts")).expect("make the deep scripts folder");
    fs::write(
        deep_project.join(".chromapm").join("environment.list"),
        "scripts\n",
    )
    .expect("write the deep list");
    shell_hooks::write_executable(
        &deep_project.join("scripts").join("deep-tool"),
        "@@TOOL:deep",
    );
    shell_hooks::write_allowed_copy(&fixture.state, &deep_project);
    let deep_display = deep_project.display().to_string();
    for shell in SHELLS {
        let tab_line: String = shell_hooks::print_path(shell, "tabbed");
        let deep_line: String = shell_hooks::print_path(shell, "deep");
        let tabbed = fixture.project.display().to_string();
        let tabbed_reference: String = shell_hooks::env_reference(shell, "TABBED_PROJECT");
        let commands: String = format!(
            "cd {tabbed_reference} && project-tool\n{tab_line}\ncd '{deep_display}' && deep-tool\n{deep_line}\n"
        );
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TABBED_PROJECT", &tabbed)],
            "",
            &commands,
        );
        assert!(
            output.contains("@@TOOL:project"),
            "{shell}: a checkout path with a tab did not work:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:deep"),
            "{shell}: a long checkout path did not work:\n{output}"
        );
        let tab_path: Vec<String> = shell_hooks::printed_path(&output, "tabbed");
        assert!(
            tab_path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: the tabbed checkout's folder was missing:\n{output}"
        );
        let deep_path: Vec<String> = shell_hooks::printed_path(&output, "deep");
        assert!(
            deep_path.contains(&deep_project.join("scripts").display().to_string()),
            "{shell}: the long checkout's folder was missing:\n{output}"
        );
    }
}

/// What:
/// A fish shell inside a checkout starts an agent bash,
/// and that bash uses the checkout's shadow tools,
/// then a worktree's own list,
/// then leaves both.
/// Why:
/// A new shell inherits PATH but not the hook's own state,
/// so the exported record must let it take the outer folders away before adding its own folder's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(record).toContain('shadow-cargo');
/// expect(childBashOutput).toContain('@@TOOL:inner-shadow-cargo');
/// ```
#[test]
fn a_fish_shell_starts_an_agent_bash_that_follows_the_record_into_a_worktree() {
    let list: &str = "scripts\n.cache/chromapm-bin\n.cache/search-shadow-bin\n.cache/pnpm-shadow-bin\n.cache/cargo-shadow-bin\n";
    let fixture = shell_hooks::fixture(list, true);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
        ".cache/chromapm-bin",
    ] {
        fs::create_dir_all(fixture.project.join(relative)).expect("make a tool folder");
    }
    shell_hooks::write_executable(
        &fixture.project.join(".cache/search-shadow-bin/rg"),
        "@@TOOL:shadow-rg",
    );
    shell_hooks::write_executable(
        &fixture.project.join(".cache/pnpm-shadow-bin/pnpm"),
        "@@TOOL:shadow-pnpm",
    );
    shell_hooks::write_executable(
        &fixture.project.join(".cache/cargo-shadow-bin/cargo"),
        "@@TOOL:shadow-cargo",
    );
    shell_hooks::write_executable(
        &fixture.project.join(".cache/chromapm-bin/cargo"),
        "@@TOOL:real-cargo",
    );
    let inner = fixture.project.join("worktree");
    fs::create_dir_all(inner.join(".chromapm")).expect("make the worktree list folder");
    fs::create_dir_all(inner.join("inner-scripts")).expect("make the worktree scripts folder");
    fs::create_dir_all(inner.join(".cache/cargo-shadow-bin"))
        .expect("make the worktree shadow folder");
    fs::write(inner.join(".git"), "gitdir: somewhere\n").expect("write the worktree git file");
    fs::write(inner.join(".chromapm/environment.list"), "inner-scripts\n")
        .expect("write the worktree list");
    shell_hooks::write_allowed_copy(&fixture.state, &inner);
    shell_hooks::write_executable(
        &inner.join(".cache/cargo-shadow-bin/cargo"),
        "@@TOOL:inner-shadow-cargo",
    );
    let hook_file: PathBuf = fixture.directory.path().join("hook.bash");
    fs::write(&hook_file, shell_hooks::hook_text("bash")).expect("write the bash hook file");
    let hook_path: String = hook_file.display().to_string();
    let outer_display: String = fixture.project.display().to_string();
    let inner_display: String = inner.display().to_string();
    let outside_display: String = fixture.outside.display().to_string();
    let inner_bash_script: String = format!(
        "echo \"@@\"BASH_OUTER:$(cargo) $(pnpm) $(rg)\n\
         echo \"@@\"RECORD_BASH_OUTER:$CHROMAPM_FOLDERS_ON_PATH\n\
         cd {inner_display} && echo \"@@\"BASH_INNER:$(cargo)\n\
         echo \"@@\"RECORD_BASH_INNER:$CHROMAPM_FOLDERS_ON_PATH\n\
         cd {outside_display}\n\
         command -v project-tool || echo \"@@\"BASH_GONE\n\
         echo \"@@\"RECORD_BASH_OUT:${{CHROMAPM_FOLDERS_ON_PATH-unset}}"
    );
    let fish_in_record: String = print_record("fish", "FISH_IN");
    let fish_out_record: String = print_record("fish", "FISH_OUT");
    let commands: String = format!(
        "cd {outer_display}\n\
         {fish_in_record}\n\
         bash -c '{inner_bash_script}'\n\
         echo \"@@\"FISH_STILL:$(cargo)\n\
         cd {outside_display}\n\
         {fish_out_record}\n\
         command -v project-tool; or echo \"@@\"FISH_GONE\n"
    );
    let output: String = shell_hooks::run_shell(
        &fixture,
        "fish",
        &[("CLAUDECODE", "1"), ("BASH_ENV", &hook_path)],
        "",
        &commands,
    );
    let search_bin: String = fixture
        .project
        .join(".cache/search-shadow-bin")
        .display()
        .to_string();
    let pnpm_bin: String = fixture
        .project
        .join(".cache/pnpm-shadow-bin")
        .display()
        .to_string();
    let cargo_bin: String = fixture
        .project
        .join(".cache/cargo-shadow-bin")
        .display()
        .to_string();
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let chromapm_bin: String = fixture
        .project
        .join(".cache/chromapm-bin")
        .display()
        .to_string();
    let outer_record: String =
        format!("{search_bin}:{pnpm_bin}:{cargo_bin}:{scripts}:{chromapm_bin}");
    let inner_record: String = format!(
        "{}:{}",
        inner.join(".cache/cargo-shadow-bin").display(),
        inner.join("inner-scripts").display()
    );
    assert!(
        output.contains("@@BASH_OUTER:@@TOOL:shadow-cargo @@TOOL:shadow-pnpm @@TOOL:shadow-rg"),
        "the agent bash did not put the shadow tools first:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "FISH_IN"),
        outer_record,
        "fish did not export the folders it added:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "BASH_OUTER"),
        outer_record,
        "the child bash did not adopt and rebuild the outer record:\n{output}"
    );
    assert!(
        output.contains("@@BASH_INNER:@@TOOL:inner-shadow-cargo"),
        "the child bash did not use the worktree's own shadow cargo:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "BASH_INNER"),
        inner_record,
        "the child bash did not replace the outer folders with the worktree's:\n{output}"
    );
    assert!(
        output.contains("@@BASH_GONE"),
        "the child bash left a checkout folder on PATH after leaving both:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "BASH_OUT"),
        "unset",
        "the child bash kept the record after leaving both:\n{output}"
    );
    assert!(
        output.contains("@@FISH_STILL:@@TOOL:shadow-cargo"),
        "the child bash changed fish's own PATH:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "FISH_OUT"),
        "unset",
        "fish kept the record after leaving the checkout:\n{output}"
    );
    assert!(
        output.contains("@@FISH_GONE"),
        "fish left a checkout folder on PATH after leaving:\n{output}"
    );
}

/// What:
/// Each shell exports the folders it added in `CHROMAPM_FOLDERS_ON_PATH` and unsets it on leaving.
/// Why:
/// A child shell needs one variable to know what the hook added,
/// and an empty record must not stay in the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(printedRecord(output, 'IN')).toBe(scripts);
/// expect(printedRecord(output, 'OUT')).toBe('unset');
/// ```
#[test]
fn each_shell_exports_the_added_folders_and_clears_the_record_on_leaving() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    for shell in SHELLS {
        let in_record: String = print_record(shell, "IN");
        let out_record: String = print_record(shell, "OUT");
        let commands: String = format!("cd {project}\n{in_record}\ncd {outside}\n{out_record}\n");
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        assert_eq!(
            printed_record(&output, "IN"),
            scripts,
            "{shell}: the exported record did not name the added folder:\n{output}"
        );
        assert_eq!(
            printed_record(&output, "OUT"),
            "unset",
            "{shell}: the record stayed after leaving:\n{output}"
        );
    }
}

/// What:
/// A shell started inside a checkout adopts an inherited record,
/// ignores record folders that are not on PATH,
/// and keeps folders outside the record.
/// Why:
/// A child shell of a checkout must take the inherited folders away on leaving,
/// while a person's own folder and a folder they removed stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(insidePath).toEqual([personBin, '/usr/bin', '/bin', extra, scripts]);
/// expect(leftPath).toEqual([personBin, '/usr/bin', '/bin', extra]);
/// ```
#[test]
fn a_shell_started_inside_a_checkout_adopts_the_record_and_ignores_missing_folders() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let extra: String = fixture
        .directory
        .path()
        .join("extra-bin")
        .display()
        .to_string();
    let missing: &str = "/never/in/this/checkout/bin";
    let preloaded: String = format!(
        "{}:/usr/bin:/bin:{scripts}:{extra}",
        fixture.person_bin.display()
    );
    let inherited_record: String = format!("{scripts}:{missing}");
    let outside: String = fixture.outside.display().to_string();
    for shell in SHELLS {
        let start_path: String = shell_hooks::print_path(shell, "START");
        let start_record: String = print_record(shell, "START");
        let left_path: String = shell_hooks::print_path(shell, "LEFT");
        let left_record: String = print_record(shell, "LEFT");
        let commands: String =
            format!("{start_path}\n{start_record}\ncd {outside}\n{left_path}\n{left_record}\n");
        let output: String = shell_hooks::run_shell_from(
            &fixture,
            shell,
            &fixture.project,
            &[
                ("PATH", &preloaded),
                ("CHROMAPM_FOLDERS_ON_PATH", &inherited_record),
            ],
            "",
            &commands,
        );
        let expected_start: Vec<String> = vec![
            fixture.person_bin.display().to_string(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
            extra.clone(),
            scripts.clone(),
        ];
        let expected_left: Vec<String> = vec![
            fixture.person_bin.display().to_string(),
            "/usr/bin".to_string(),
            "/bin".to_string(),
            extra.clone(),
        ];
        assert_eq!(
            shell_hooks::printed_path(&output, "START"),
            expected_start,
            "{shell}: the inherited folders were not adopted and rebuilt:\n{output}"
        );
        assert_eq!(
            printed_record(&output, "START"),
            scripts,
            "{shell}: the record kept a missing folder or lost the added one:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "LEFT"),
            expected_left,
            "{shell}: leaving did not remove the adopted folder or removed another one:\n{output}"
        );
        assert_eq!(
            printed_record(&output, "LEFT"),
            "unset",
            "{shell}: the adopted record stayed after leaving:\n{output}"
        );
    }
}

/// What:
/// A shell started outside every checkout removes the folders an inherited record says a checkout added.
/// Why:
/// A tmux server or another shell started inside a checkout keeps its environment after leaving,
/// so a new shell there must not keep the old checkout's folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(path).toEqual([personBin, '/usr/bin', '/bin', extra]);
/// expect(record).toBe('unset');
/// ```
#[test]
fn a_shell_started_outside_removes_the_folders_an_inherited_record_names() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let extra: String = fixture
        .directory
        .path()
        .join("extra-bin")
        .display()
        .to_string();
    let preloaded: String = format!(
        "{}:/usr/bin:/bin:{scripts}:{extra}",
        fixture.person_bin.display()
    );
    let inherited_record: String = format!("{scripts}:/never/in/this/checkout/bin");
    let expected: Vec<String> = vec![
        fixture.person_bin.display().to_string(),
        "/usr/bin".to_string(),
        "/bin".to_string(),
        extra,
    ];
    for shell in SHELLS {
        let path_line: String = shell_hooks::print_path(shell, "OUT");
        let record_line: String = print_record(shell, "OUT");
        let commands: String = format!("{path_line}\n{record_line}\n");
        let output: String = shell_hooks::run_shell_from(
            &fixture,
            shell,
            &fixture.outside,
            &[
                ("PATH", &preloaded),
                ("CHROMAPM_FOLDERS_ON_PATH", &inherited_record),
            ],
            "",
            &commands,
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "OUT"),
            expected,
            "{shell}: a shell outside kept an inherited checkout folder or removed another one:\n{output}"
        );
        assert_eq!(
            printed_record(&output, "OUT"),
            "unset",
            "{shell}: a shell outside kept an inherited record:\n{output}"
        );
    }
}

/// What:
/// In an agent shell the three shadow folders stand first even when they were already on PATH elsewhere.
/// Why:
/// An agent must find the shadow tools before the person's tools and the rest of the checkout's folders,
/// and a folder that was already on PATH must not be duplicated or taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(path.slice(0, 3)).toEqual([search, pnpm, cargo]);
/// expect(path).toEqual([search, pnpm, cargo, personBin, '/usr/bin', '/bin', scripts]);
/// ```
#[test]
fn agent_shadow_folders_already_on_path_still_stand_first() {
    let list: &str =
        "scripts\n.cache/search-shadow-bin\n.cache/pnpm-shadow-bin\n.cache/cargo-shadow-bin\n";
    let fixture = shell_hooks::fixture(list, true);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ] {
        fs::create_dir_all(fixture.project.join(relative)).expect("make a shadow folder");
    }
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let search: String = fixture
        .project
        .join(".cache/search-shadow-bin")
        .display()
        .to_string();
    let pnpm: String = fixture
        .project
        .join(".cache/pnpm-shadow-bin")
        .display()
        .to_string();
    let cargo: String = fixture
        .project
        .join(".cache/cargo-shadow-bin")
        .display()
        .to_string();
    let preloaded: String = format!(
        "{}:/usr/bin:/bin:{scripts}:{search}:{pnpm}:{cargo}",
        fixture.person_bin.display()
    );
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let expected: Vec<String> = vec![
        search.clone(),
        pnpm.clone(),
        cargo.clone(),
        fixture.person_bin.display().to_string(),
        "/usr/bin".to_string(),
        "/bin".to_string(),
        scripts.clone(),
    ];
    for shell in SHELLS {
        let agent_variable: &str = match shell {
            "bash" => "CLAUDECODE",
            "zsh" => "PI_CODING_AGENT",
            "pwsh" => "CLAUDE_CODE_ENTRYPOINT",
            _ => "CODEX_THREAD_ID",
        };
        let in_path: String = shell_hooks::print_path(shell, "IN");
        let out_path: String = shell_hooks::print_path(shell, "OUT");
        let out_record: String = print_record(shell, "OUT");
        let commands: String =
            format!("cd {project}\n{in_path}\ncd {outside}\n{out_path}\n{out_record}\n");
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[(agent_variable, "1"), ("PATH", &preloaded)],
            "",
            &commands,
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "IN"),
            expected,
            "{shell}: a shadow folder already on PATH did not stand first or was duplicated:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "OUT"),
            expected,
            "{shell}: leaving took away or moved a folder the hook had not added:\n{output}"
        );
        assert_eq!(
            printed_record(&output, "OUT"),
            "unset",
            "{shell}: a folder already on PATH was recorded as added:\n{output}"
        );
    }
}

/// What:
/// bash keeps the option meaning of `cd -P`,
/// `cd -L`,
/// `pushd -n` and `popd -n` through the hook.
/// Why:
/// Handing the typed words to the builtin unchanged keeps an option from becoming a folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output).toContain('@@CD_P_OK');
/// expect(output).toContain('@@PUSHD_N_OK');
/// ```
#[test]
fn bash_cd_and_pushd_hand_on_the_persons_options() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let commands: String = format!(
        "cd -P {project} && project-tool && echo \"@@\"CD_P_OK\n\
         cd {outside}\n\
         cd -L {project} && project-tool && echo \"@@\"CD_L_OK\n\
         cd {outside}\n\
         pushd -n {project} > /dev/null && echo \"@@\"PUSHD_N_OK\n\
         echo \"@@\"PUSHD_PWD:$PWD\n\
         popd -n > /dev/null && echo \"@@\"POPD_N_OK\n\
         echo \"@@\"POPD_PWD:$PWD\n"
    );
    let output: String = shell_hooks::run_shell(&fixture, "bash", &[], "", &commands);
    assert!(
        output.contains("@@CD_P_OK"),
        "cd -P did not reach the builtin with its option:\n{output}"
    );
    assert!(
        output.contains("@@CD_L_OK"),
        "cd -L did not reach the builtin with its option:\n{output}"
    );
    assert_eq!(
        output.matches("@@TOOL:project").count(),
        2,
        "the checkout's folder did not follow both `cd` options:\n{output}"
    );
    assert!(
        output.contains("@@PUSHD_N_OK"),
        "pushd -n did not reach the builtin with its option:\n{output}"
    );
    assert!(
        output.contains(&format!("@@PUSHD_PWD:{outside}")),
        "pushd -n changed the folder:\n{output}"
    );
    assert!(
        output.contains("@@POPD_N_OK"),
        "popd -n did not reach the builtin with its option:\n{output}"
    );
    assert!(
        output.contains(&format!("@@POPD_PWD:{outside}")),
        "popd -n changed the folder:\n{output}"
    );
}

/// What:
/// A bash PROMPT_COMMAND ending in `;`,
/// a space or a line break keeps working with the hook added.
/// Why:
/// Joining the hook on the same line after a trailing `;` or line break would make a syntax error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const promptCommand of ['echo hi;', 'echo hi ', 'echo hi\n']) expect(runShell(promptCommand)).toContain('@@USERPROMPT');
/// ```
#[test]
fn bash_prompt_commands_ending_in_semicolon_space_or_newline_keep_working() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let project: String = fixture.project.display().to_string();
    let commands: String = format!("cd {project} && project-tool\necho \"@@\"DONE\n");
    let preludes: [&str; 3] = [
        "PROMPT_COMMAND='echo \"@@\"USERPROMPT;'",
        "PROMPT_COMMAND='echo \"@@\"USERPROMPT '",
        "PROMPT_COMMAND=$'echo \"@@\"USERPROMPT\\n'",
    ];
    for prelude in preludes {
        let output: String = shell_hooks::run_shell(&fixture, "bash", &[], prelude, &commands);
        assert!(
            output.contains("@@USERPROMPT"),
            "PROMPT_COMMAND did not run with prelude {prelude:?}:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:project"),
            "the checkout's folder was not added with prelude {prelude:?}:\n{output}"
        );
        assert!(
            !output.contains("syntax error"),
            "the hook made PROMPT_COMMAND a syntax error with prelude {prelude:?}:\n{output}"
        );
        assert!(
            output.contains("@@DONE"),
            "the shell did not continue with prelude {prelude:?}:\n{output}"
        );
    }
}

/// What:
/// A bash with its own `cd`,
/// `pushd` and `popd` functions keeps them through the hook,
/// and loading the hook twice wraps them once.
/// Why:
/// The person's function may have its own options,
/// and the hook must still refresh before the next command of `cd dir && command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output).toContain('@@PERSON_CD:1');
/// expect(output.matches('@@PERSON_CD:1')).toHaveLength(2);
/// ```
#[test]
fn bash_wraps_the_persons_directory_functions_once() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let hook_file: PathBuf = fixture.directory.path().join("hook.bash");
    fs::write(&hook_file, shell_hooks::hook_text("bash")).expect("write the bash hook file");
    let hook_path: String = hook_file.display().to_string();
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let prelude: &str = "cd() {\n  if [[ $1 == --person-flag ]]; then\n    shift\n    echo \"@@\"PERSON_FLAG_CD\n  else\n    echo \"@@\"PERSON_PLAIN_CD\n  fi\n  builtin cd \"$@\"\n}\npushd() {\n  echo \"@@\"PERSON_PUSHD\n  builtin pushd \"$@\" > /dev/null\n}\npopd() {\n  echo \"@@\"PERSON_POPD\n  builtin popd \"$@\" > /dev/null\n}";
    let commands: String = format!(
        "cd --person-flag {project} && project-tool && echo \"@@\"FIRST_CD_OK\n\
         cd {outside}\n\
         pushd {project} && project-tool && echo \"@@\"FIRST_PUSHD_OK\n\
         popd && (command -v project-tool || echo \"@@\"FIRST_GONE)\n\
         source '{hook_path}'\n\
         cd --person-flag {project} && project-tool && echo \"@@\"SECOND_CD_OK\n\
         cd {outside}\n"
    );
    let output: String = shell_hooks::run_shell(&fixture, "bash", &[], prelude, &commands);
    assert_eq!(
        output.matches("@@PERSON_FLAG_CD").count(),
        2,
        "the person's cd did not run once for each flagged command or lost its option:\n{output}"
    );
    assert_eq!(
        output.matches("@@PERSON_PLAIN_CD").count(),
        2,
        "the person's cd did not run for each plain command:\n{output}"
    );
    assert_eq!(
        output.matches("@@PERSON_PUSHD").count(),
        1,
        "the person's pushd did not run once:\n{output}"
    );
    assert_eq!(
        output.matches("@@PERSON_POPD").count(),
        1,
        "the person's popd did not run once:\n{output}"
    );
    for marker in [
        "@@FIRST_CD_OK",
        "@@FIRST_PUSHD_OK",
        "@@FIRST_GONE",
        "@@SECOND_CD_OK",
    ] {
        assert!(
            output.contains(marker),
            "{marker} was not reached through the person's functions:\n{output}"
        );
    }
    assert_eq!(
        output.matches("@@TOOL:project").count(),
        3,
        "the checkout's folder did not follow the person's functions:\n{output}"
    );
}

/// What:
/// A second hook wrapping `cd` works whether it loads before the chromapm hook or after it.
/// Why:
/// Both orders must keep each wrapper once and still refresh before the following command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const order of ['before', 'after']) {
///   expect(output.matches('@@SECOND_HOOK').length).toBe(2);
///   expect(output).toContain(`@@${order}_CD_OK`);
/// }
/// ```
#[test]
fn bash_wraps_cd_with_a_second_hook_loaded_before_and_after() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let hook_file: PathBuf = fixture.directory.path().join("hook.bash");
    fs::write(&hook_file, shell_hooks::hook_text("bash")).expect("write the bash hook file");
    let hook_path: String = hook_file.display().to_string();
    let second_hook_file: PathBuf = fixture.directory.path().join("second-hook.bash");
    let second_hook_text: &str = r#"if ! declare -F __test_second_hook_installed >/dev/null 2>&1; then
  if declare -F cd >/dev/null 2>&1; then
    __test_second_keep_cd() {
      local definition
      definition=$(declare -f cd)
      eval "__test_second_previous_cd${definition#cd}"
    }
    __test_second_keep_cd
    unset -f __test_second_keep_cd
  fi
  cd() {
    echo "@@"SECOND_HOOK
    if declare -F __test_second_previous_cd >/dev/null 2>&1; then
      __test_second_previous_cd "$@"
    else
      builtin cd "$@"
    fi
  }
  __test_second_hook_installed() {
    return 0
  }
fi
"#;
    fs::write(&second_hook_file, second_hook_text).expect("write the second hook file");
    let second_hook_path: String = second_hook_file.display().to_string();
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let before_commands: String = format!(
        "source '{hook_path}'\n\
         cd -P {project} && project-tool && echo \"@@\"BEFORE_CD_OK\n\
         cd {outside}\n\
         command -v project-tool || echo \"@@\"BEFORE_GONE\n"
    );
    let before_output: String = shell_hooks::run_shell(
        &fixture,
        "bash",
        &[],
        &format!("source '{second_hook_path}'"),
        &before_commands,
    );
    assert_eq!(
        before_output.matches("@@SECOND_HOOK").count(),
        2,
        "the second hook did not wrap cd once when loaded first:\n{before_output}"
    );
    assert!(
        before_output.contains("@@BEFORE_CD_OK") && before_output.contains("@@BEFORE_GONE"),
        "the folder refresh did not follow the second hook loaded first:\n{before_output}"
    );
    let after_commands: String = format!(
        "source '{second_hook_path}'\n\
         source '{hook_path}'\n\
         cd -P {project} && project-tool && echo \"@@\"AFTER_CD_OK\n\
         cd {outside}\n\
         command -v project-tool || echo \"@@\"AFTER_GONE\n"
    );
    let after_output: String = shell_hooks::run_shell(&fixture, "bash", &[], "", &after_commands);
    assert_eq!(
        after_output.matches("@@SECOND_HOOK").count(),
        2,
        "the second hook did not wrap cd once when loaded last:\n{after_output}"
    );
    assert!(
        after_output.contains("@@AFTER_CD_OK") && after_output.contains("@@AFTER_GONE"),
        "the folder refresh did not follow the second hook loaded last:\n{after_output}"
    );
}

/// What:
/// A checkout reached through a link adds its real folders.
/// Why:
/// The list was allowed for the real place,
/// and two names for one folder would stand on PATH twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlinkSync(project, link); expect(pathAfter(`cd ${link}`)).toContain(`${project}/scripts`);
/// ```
#[test]
fn a_checkout_behind_a_link_adds_its_real_folders() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let link = fixture.directory.path().join("linked");
    std::os::unix::fs::symlink(&fixture.project, &link).expect("make the link");
    let real: String = fs::canonicalize(&fixture.project)
        .expect("resolve the checkout")
        .join("scripts")
        .display()
        .to_string();
    for shell in SHELLS {
        let commands: String = format!(
            "cd {}\n{}\n",
            link.display(),
            shell_hooks::print_path(shell, "linked")
        );
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        let path: Vec<String> = shell_hooks::printed_path(&output, "linked");
        assert!(path.contains(&real), "{shell}: {path:?}");
        assert!(
            !path.contains(&link.join("scripts").display().to_string()),
            "{shell}: {path:?}"
        );
    }
}

/// What:
/// A star in a list stays a star,
/// and the shell goes on replacing stars afterwards.
/// Why:
/// The list was allowed as it is written.
/// A star that stood for other folders would add what nobody saw,
/// and a shell that stopped replacing them would be broken for the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(path).toContain(`${project}/*`); expect(output).toContain('@@STAR:scripts');
/// ```
#[test]
fn a_star_in_a_list_stands_for_nothing_else() {
    let fixture = shell_hooks::fixture("*\nscripts\n", true);
    let project: String = fs::canonicalize(&fixture.project)
        .expect("resolve the checkout")
        .display()
        .to_string();
    for shell in SHELLS {
        let commands: String =
            format!("cd {project}\n{}\n", shell_hooks::print_path(shell, "star"));
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        let path: Vec<String> = shell_hooks::printed_path(&output, "star");
        assert!(path.contains(&format!("{project}/*")), "{shell}: {path:?}");
        assert!(
            path.contains(&format!("{project}/scripts")),
            "{shell}: {path:?}"
        );
        let ending: String = format!("ls {project}/script*\n");
        let listed: String =
            shell_hooks::run_shell(&fixture, shell, &[], "", &format!("cd {project}\n{ending}"));
        assert!(listed.contains("project-tool"), "{shell}: {listed}");
    }
}

/// What:
/// A list with a NUL byte in it adds nothing.
/// Why:
/// A shell may stop reading there,
/// and then two different lists would look the same to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathAfter('cd project')).not.toContain(`${project}/scripts`);
/// ```
#[test]
fn a_list_with_a_nul_byte_adds_nothing() {
    let fixture = shell_hooks::fixture("scripts\n\0other\n", true);
    for shell in SHELLS {
        let commands: String = format!(
            "cd {}\n{}\n",
            fixture.project.display(),
            shell_hooks::print_path(shell, "nul")
        );
        let output: String = shell_hooks::run_shell(&fixture, shell, &[], "", &commands);
        let path: Vec<String> = shell_hooks::printed_path(&output, "nul");
        assert!(
            !path
                .iter()
                .any(|folder| return folder.ends_with("/scripts")),
            "{shell}: {path:?}"
        );
    }
}

/// What:
/// The PowerShell prompt function sees a list that changed on disk,
/// and the person's own prompt function keeps working beside it.
/// Why:
/// PowerShell has no pre-command hook,
/// so a change made in the terminal counts at the next prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prompts = output.split('@@OWNPROMPT_PATH:');
/// expect(prompts[1]).not.toContain('new-scripts');
/// expect(prompts.at(-1)).toContain('new-scripts');
/// ```
#[test]
fn pwsh_prompt_function_sees_a_changed_list_and_keeps_the_persons_prompt() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let new_folder = fixture.project.join("new-scripts");
    fs::create_dir_all(&new_folder).expect("make the new folder");
    shell_hooks::write_executable(&new_folder.join("new-tool"), "@@TOOL:new");
    let changed_list: PathBuf = fixture.directory.path().join("changed-list");
    fs::write(&changed_list, "scripts\nnew-scripts\n").expect("write the changed list");
    let changed_allowed: PathBuf = fixture.directory.path().join("changed-allowed");
    fs::write(&changed_allowed, "scripts\nnew-scripts\n").expect("write the changed allowed copy");
    let allowed: PathBuf = shell_hooks::allowed_file(&fixture.state, &fixture.project);
    let prelude: String = "function prompt { return (\"@@\" + \"OWNPROMPT_PATH:\" + $env:PATH + \"`n@@OWNPROMPT> \") }".to_string();
    let project: String = fixture.project.display().to_string();
    let commands: String = format!(
        // mv and not cp: on ZFS a copy of a file that was just written waits until the disk has it,
        // which took this test from two seconds to a minute on a busy disk
        // (doc/troubleshooting/zfs-block-cloning-waits-for-a-freshly-written-source-to-sync.md).
        "cd {project}\nmv '{}' '.chromapm/environment.list'\nmv '{}' '{}'\n$null = $true\nproject-tool\nnew-tool\n",
        changed_list.display(),
        changed_allowed.display(),
        allowed.display()
    );
    let output: String = shell_hooks::run_shell(&fixture, "pwsh", &[], &prelude, &commands);
    let marker: &str = "@@OWNPROMPT_PATH:";
    let mut paths: Vec<String> = Vec::new();
    for part in output.split(marker).skip(1) {
        let stop: usize = part.find(['\r', '\n']).unwrap_or(part.len());
        paths.push(part[..stop].to_string());
    }
    assert!(
        paths.len() >= 2,
        "the person's prompt did not run:\n{output}"
    );
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let new_scripts: String = new_folder.display().to_string();
    assert!(
        paths[1].contains(&scripts),
        "the first prompt after entering did not see the list:\n{output}"
    );
    assert!(
        !paths[1].contains(&new_scripts),
        "a prompt saw the changed folder before the list changed:\n{output}"
    );
    let last: &String = paths.last().expect("a last prompt path");
    assert!(
        last.contains(&new_scripts),
        "the prompt function did not see the changed list:\n{output}"
    );
    assert!(
        output.contains("@@OWNPROMPT>"),
        "the person's own prompt text did not appear:\n{output}"
    );
    assert!(
        output.contains("@@TOOL:new"),
        "the changed folder did not reach the next command:\n{output}"
    );
}

/// What:
/// A person's own PowerShell prompt function keeps working,
/// and still sees the last command's status,
/// whether the hook loads before it or after it.
/// Why:
/// The hook must wrap a prompt already loaded and must not break one loaded after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const order of ['before', 'after']) {
///   expect(output).toContain('@@PERSON_PROMPT');
///   expect(output).toContain('@@TOOL:project');
///   expect(output).toContain('ok=False');
/// }
/// ```
#[test]
fn pwsh_persons_prompt_works_with_the_hook_loaded_before_and_after() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let hook_file: PathBuf = fixture.directory.path().join("hook.ps1");
    fs::write(&hook_file, shell_hooks::hook_text("pwsh")).expect("write the pwsh hook file");
    let hook_path: String = shell_hooks::pwsh_terminal::quote_pwsh_path(&hook_file);
    let project: String = fixture.project.display().to_string();
    let person_prompt: &str = "function prompt { return (\"@@PERSON_PROMPT ok=$? > \") }";
    let commands: String = format!(
        "cd {project} && project-tool\n/bin/sh -c 'exit 7'\nWrite-Output (\"@@\" + \"AFTER\")\n"
    );
    let before_output: String =
        shell_hooks::run_shell(&fixture, "pwsh", &[], person_prompt, &commands);
    for marker in ["@@PERSON_PROMPT", "@@TOOL:project", "@@AFTER", "ok=False"] {
        assert!(
            before_output.contains(marker),
            "the person's prompt loaded before the hook lost {marker}:\n{before_output}"
        );
    }
    let after_prelude: String = format!(". {hook_path}\n{person_prompt}");
    let after_output: String =
        shell_hooks::run_shell_arm(&fixture, "pwsh", &[], &after_prelude, &commands, false);
    for marker in ["@@PERSON_PROMPT", "@@TOOL:project", "@@AFTER", "ok=False"] {
        assert!(
            after_output.contains(marker),
            "the person's prompt loaded after the hook lost {marker}:\n{after_output}"
        );
    }
}

/// What:
/// A second PowerShell hook that wraps the location handler and the prompt
/// works whether it loads before or after the chromapm hook.
/// Why:
/// PowerShell holds one LocationChangedAction and one prompt function,
/// and each hook must chain the one already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const order of ['before', 'after']) {
///   expect(output).toContain('@@SECOND_PROMPT@@');
///   expect(output).toContain('@@TOOL:project');
///   expect(log).toContain('LOC');
/// }
/// ```
#[test]
fn pwsh_second_hook_works_before_and_after_the_chromapm_hook() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let hook_file: PathBuf = fixture.directory.path().join("hook.ps1");
    fs::write(&hook_file, shell_hooks::hook_text("pwsh")).expect("write the pwsh hook file");
    let hook_path: String = shell_hooks::pwsh_terminal::quote_pwsh_path(&hook_file);
    let second_file: PathBuf = fixture.directory.path().join("second-hook.ps1");
    let second_text: &str = r#"$global:__second_previous_location = $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction
$ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = {
  param($sender, $eventArgs)
  $previous = $global:__second_previous_location
  if ($null -ne $previous) {
    foreach ($handler in $previous.GetInvocationList()) {
      try { $null = $handler.DynamicInvoke($sender, $eventArgs) } catch { }
    }
  }
  [System.IO.File]::AppendAllText($env:SECOND_LOG, "LOC`n")
}
$global:__second_previous_prompt = (Get-Command prompt -CommandType Function -ErrorAction SilentlyContinue).ScriptBlock
function global:prompt {
  $previous = $global:__second_previous_prompt
  $out = ''
  if ($null -ne $previous) { try { $out = & $previous } catch { } }
  [System.IO.File]::AppendAllText($env:SECOND_LOG, "PROMPT`n")
  return ([string]$out + "`n@@SECOND_PROMPT@@`n")
}
"#;
    fs::write(&second_file, second_text).expect("write the second hook file");
    let second_path: String = shell_hooks::pwsh_terminal::quote_pwsh_path(&second_file);
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let absent: String = shell_hooks::absent_command("pwsh", "project-tool");
    let commands: String = format!(
        "cd {project} && project-tool\nWrite-Output (\"@@\" + \"ORDER_OK\")\ncd {outside}\n{absent}\n"
    );
    for order in ["before", "after"] {
        let log: PathBuf = fixture.directory.path().join(format!("second-log-{order}"));
        let log_text: String = log.display().to_string();
        let (prelude, with_hook): (String, bool) = if order == "before" {
            (format!(". {second_path}"), true)
        } else {
            (format!(". {hook_path}\n. {second_path}"), false)
        };
        let output: String = shell_hooks::run_shell_arm(
            &fixture,
            "pwsh",
            &[("SECOND_LOG", &log_text)],
            &prelude,
            &commands,
            with_hook,
        );
        for marker in [
            "@@TOOL:project",
            "@@ORDER_OK",
            "@@SECOND_PROMPT@@",
            "@@GONE",
        ] {
            assert!(
                output.contains(marker),
                "order {order}: the second hook lost {marker}:\n{output}"
            );
        }
        let recorded: String = fs::read_to_string(&log).unwrap_or_default();
        assert!(
            recorded.matches("LOC").count() >= 2,
            "order {order}: the second location handler did not run:\n{recorded}"
        );
        assert!(
            recorded.contains("PROMPT"),
            "order {order}: the second prompt function did not run:\n{recorded}"
        );
    }
}

/// What:
/// A person's own PSReadLine key binding keeps working
/// whether the hook loads before it or after it.
/// Why:
/// The hook must not replace the shell's line editor or its key handlers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const order of ['before', 'after']) {
///   session.send('\x07');
///   expect(session.collected()).toContain('@@KEY@@');
/// }
/// ```
#[test]
fn pwsh_key_bindings_go_on_working_with_the_hook_loaded_before_and_after() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let hook_file: PathBuf = fixture.directory.path().join("hook.ps1");
    fs::write(&hook_file, shell_hooks::hook_text("pwsh")).expect("write the pwsh hook file");
    let hook_path: String = shell_hooks::pwsh_terminal::quote_pwsh_path(&hook_file);
    let handler: &str = "Set-PSReadLineKeyHandler -Key Ctrl+g -ScriptBlock { param($key, $arg) [System.IO.File]::AppendAllText($env:KEY_LOG, 'KEY') }";
    for order in ["before", "after"] {
        let (prelude, with_hook): (String, bool) = if order == "before" {
            (handler.to_string(), true)
        } else {
            (format!(". {hook_path}\n{handler}"), false)
        };
        let log: PathBuf = fixture.directory.path().join(format!("key-log-{order}"));
        let log_text: String = log.display().to_string();
        let mut session = shell_hooks::start_pwsh_session(
            &fixture,
            &fixture.outside,
            &[("KEY_LOG", &log_text)],
            &prelude,
            with_hook,
        );
        let project: String = fixture.project.display().to_string();
        let mark: usize = session.collected_len();
        session.send_line(&format!("cd {project} && project-tool"));
        session.wait_for_bytes_after(
            "the hook works beside the key binding",
            mark,
            b"@@TOOL:project",
            shell_hooks::pwsh_terminal::MOST_WAIT,
        );
        let prompt_end: usize = session.wait_for_bytes_after(
            "the prompt after the hook command",
            mark,
            b"@@PWSH_READY@@",
            shell_hooks::pwsh_terminal::MOST_WAIT,
        );
        session.wait_for_query_after_position(prompt_end, shell_hooks::pwsh_terminal::MOST_WAIT);
        session.send("\u{7}");
        let deadline = std::time::Instant::now() + shell_hooks::pwsh_terminal::MOST_WAIT;
        // What:
        // `unwrap_or_default` gives an empty text while the file is not there.
        // Why:
        // The shell creates the file first and writes the word into it afterwards,
        // so a file that stands there can still be empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (readTextOrEmpty(log) === '') await sleep(20);
        // ```
        while fs::read_to_string(&log).unwrap_or_default().is_empty() {
            assert!(
                std::time::Instant::now() < deadline,
                "order {order}: the person's key binding did not run:\n{}",
                String::from_utf8_lossy(session.collected())
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(
            fs::read_to_string(&log).unwrap_or_default(),
            "KEY",
            "order {order}: the key handler wrote another text"
        );
        let cancel_mark: usize = session.collected_len();
        session.send("\u{3}");
        let cancel_end: usize = session.wait_for_bytes_after(
            "the prompt after Ctrl+C",
            cancel_mark,
            b"@@PWSH_READY@@",
            shell_hooks::pwsh_terminal::MOST_WAIT,
        );
        session.wait_for_query_after_position(cancel_end, shell_hooks::pwsh_terminal::MOST_WAIT);
        let _output: Vec<u8> = session.finish();
    }
}

/// What:
/// Paths and list lines holding quotes,
/// a backtick,
/// a dollar sign,
/// a line break and characters outside ASCII stay plain text in PowerShell.
/// Why:
/// A value that reached PowerShell as code could run a command or lose a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(path).toContain(`${project}/$(Set-Content -Path PWNED -Value x)`);
/// expect(existsSync(marker)).toBe(false);
/// ```
#[test]
fn pwsh_quotes_the_backtick_the_dollar_sign_and_other_characters_as_text() {
    let names: [&str; 8] = [
        "folder with space",
        "folder'single",
        "folder\"double",
        "folder`backtick",
        "folder$dollar",
        "folder-é-中文",
        "$(Set-Content -Path PWNED -Value x)",
        "`Set-Content -Path PWNED2 -Value x`",
    ];
    let mut list: String = String::from("scripts\n");
    for name in names {
        list.push_str(name);
        list.push('\n');
    }
    let fixture = shell_hooks::fixture_named(&list, true, "checkout'\"`$dollar-é");
    for name in names {
        fs::create_dir_all(fixture.project.join(name)).expect("make a folder with a hard name");
    }
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let absent: String = shell_hooks::absent_command("pwsh", "project-tool");
    let commands: String = format!(
        "Set-Location -LiteralPath $env:CHROMAPM_TEST_PROJECT\nproject-tool\n{}\nSet-Location -LiteralPath $env:CHROMAPM_TEST_OUTSIDE\n{absent}\n",
        shell_hooks::print_path("pwsh", "quoted")
    );
    let output: String = shell_hooks::run_shell(
        &fixture,
        "pwsh",
        &[
            ("CHROMAPM_TEST_PROJECT", &project),
            ("CHROMAPM_TEST_OUTSIDE", &outside),
        ],
        "",
        &commands,
    );
    assert!(
        output.contains("@@TOOL:project"),
        "a checkout with hard characters in its path did not work:\n{output}"
    );
    assert!(
        output.contains("@@GONE"),
        "leaving did not take the folder away:\n{output}"
    );
    let path: Vec<String> = shell_hooks::printed_path(&output, "quoted");
    for name in names {
        let expected: String = format!("{project}/{name}");
        assert!(
            path.contains(&expected),
            "the literal folder {expected:?} was not on PATH: {path:?}\n{output}"
        );
    }
    for marker in ["PWNED", "PWNED2"] {
        for folder in [
            &fixture.project,
            &fixture.outside,
            &fixture.directory.path().to_path_buf(),
        ] {
            assert!(
                !folder.join(marker).exists(),
                "a list line ran as PowerShell code and made {marker} in {}",
                folder.display()
            );
        }
    }
    let newline_fixture = shell_hooks::fixture_named("scripts\n", true, "line\nbreak'\"`$é");
    let newline_project: String = newline_fixture.project.display().to_string();
    let newline_outside: String = newline_fixture.outside.display().to_string();
    let newline_commands: String = format!(
        "Set-Location -LiteralPath $env:CHROMAPM_TEST_PROJECT\nproject-tool\nSet-Location -LiteralPath $env:CHROMAPM_TEST_OUTSIDE\n{absent}\n"
    );
    let newline_output: String = shell_hooks::run_shell(
        &newline_fixture,
        "pwsh",
        &[
            ("CHROMAPM_TEST_PROJECT", &newline_project),
            ("CHROMAPM_TEST_OUTSIDE", &newline_outside),
        ],
        "",
        &newline_commands,
    );
    assert!(
        newline_output.contains("@@TOOL:project"),
        "a checkout path holding a line break did not work:\n{newline_output}"
    );
    assert!(
        newline_output.contains("@@GONE"),
        "leaving a checkout path holding a line break did not restore PATH:\n{newline_output}"
    );
}

/// What:
/// A mistake inside the hook never stops the person's PowerShell command or prompt.
/// Why:
/// A hook that throws on every folder change or prompt would make the shell unusable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output).toContain('@@ALIVE');
/// expect(output).toContain('@@STILL_ALIVE');
/// ```
#[test]
fn pwsh_a_mistake_inside_the_hook_never_stops_a_command_or_prompt() {
    let fixture = shell_hooks::fixture("scripts\n", true);
    let project: String = fixture.project.display().to_string();
    let outside: String = fixture.outside.display().to_string();
    let commands: String = format!(
        "cd {project} && project-tool\nfunction global:__chromapm_refresh {{ throw 'planted mistake' }}\ncd {outside}\ncd {project} && Write-Output (\"@@\" + \"ALIVE\")\n$null = $true\nWrite-Output (\"@@\" + \"STILL_ALIVE\")\n"
    );
    let output: String = shell_hooks::run_shell(&fixture, "pwsh", &[], "", &commands);
    assert!(
        output.contains("@@TOOL:project"),
        "the hook was not active before the planted mistake:\n{output}"
    );
    assert!(
        output.contains("@@ALIVE"),
        "a thrown hook stopped the person's command:\n{output}"
    );
    assert!(
        output.contains("@@STILL_ALIVE"),
        "a thrown hook stopped the next prompt or command:\n{output}"
    );
}

/// What:
/// A pwsh shell inside a checkout starts an agent bash that follows the shared record,
/// uses the checkout's shadow tools,
/// and leaves the record unset while pwsh keeps its own folders.
/// Why:
/// The exported record must be shared with shells of other kinds started inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(printedRecord(output, 'PWSH_IN')).toBe(outerRecord);
/// expect(output).toContain('@@TOOL:shadow-cargo');
/// ```
#[test]
fn a_pwsh_shell_starts_an_agent_bash_that_follows_the_shared_record() {
    let list: &str = "scripts\n.cache/chromapm-bin\n.cache/search-shadow-bin\n.cache/pnpm-shadow-bin\n.cache/cargo-shadow-bin\n";
    let fixture = shell_hooks::fixture(list, true);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
        ".cache/chromapm-bin",
    ] {
        fs::create_dir_all(fixture.project.join(relative)).expect("make a tool folder");
    }
    shell_hooks::write_executable(
        &fixture.project.join(".cache/search-shadow-bin/rg"),
        "@@TOOL:shadow-rg",
    );
    shell_hooks::write_executable(
        &fixture.project.join(".cache/pnpm-shadow-bin/pnpm"),
        "@@TOOL:shadow-pnpm",
    );
    shell_hooks::write_executable(
        &fixture.project.join(".cache/cargo-shadow-bin/cargo"),
        "@@TOOL:shadow-cargo",
    );
    shell_hooks::write_executable(
        &fixture.project.join(".cache/chromapm-bin/cargo"),
        "@@TOOL:real-cargo",
    );
    let hook_file: PathBuf = fixture.directory.path().join("hook.bash");
    fs::write(&hook_file, shell_hooks::hook_text("bash")).expect("write the bash hook file");
    let hook_path: String = hook_file.display().to_string();
    let outer_display: String = fixture.project.display().to_string();
    let outside_display: String = fixture.outside.display().to_string();
    let inner_bash_script: String = format!(
        "echo \"@@\"BASH_OUTER:$(cargo) $(pnpm) $(rg)\necho \"@@\"RECORD_BASH_OUTER:$CHROMAPM_FOLDERS_ON_PATH\ncd {outside_display} && (command -v project-tool || echo \"@@\"BASH_GONE)\necho \"@@\"RECORD_BASH_OUT:${{CHROMAPM_FOLDERS_ON_PATH-unset}}"
    );
    let pwsh_in_record: String = print_record("pwsh", "PWSH_IN");
    let pwsh_out_record: String = print_record("pwsh", "PWSH_OUT");
    let absent: String = shell_hooks::absent_command("pwsh", "project-tool");
    let commands: String = format!(
        "cd {outer_display}\n{pwsh_in_record}\nbash -c $env:INNER_BASH_SCRIPT\ncargo\ncd {outside_display}\n{pwsh_out_record}\n{absent}\n"
    );
    let output: String = shell_hooks::run_shell(
        &fixture,
        "pwsh",
        &[
            ("CLAUDECODE", "1"),
            ("BASH_ENV", &hook_path),
            ("INNER_BASH_SCRIPT", &inner_bash_script),
        ],
        "",
        &commands,
    );
    let search_bin: String = fixture
        .project
        .join(".cache/search-shadow-bin")
        .display()
        .to_string();
    let pnpm_bin: String = fixture
        .project
        .join(".cache/pnpm-shadow-bin")
        .display()
        .to_string();
    let cargo_bin: String = fixture
        .project
        .join(".cache/cargo-shadow-bin")
        .display()
        .to_string();
    let scripts: String = fixture.project.join("scripts").display().to_string();
    let chromapm_bin: String = fixture
        .project
        .join(".cache/chromapm-bin")
        .display()
        .to_string();
    let outer_record: String =
        format!("{search_bin}:{pnpm_bin}:{cargo_bin}:{scripts}:{chromapm_bin}");
    assert_eq!(
        printed_record(&output, "PWSH_IN"),
        outer_record,
        "pwsh did not export the folders it added:\n{output}"
    );
    assert!(
        output.contains("@@BASH_OUTER:@@TOOL:shadow-cargo @@TOOL:shadow-pnpm @@TOOL:shadow-rg"),
        "the child agent bash did not put the shadow tools first:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "BASH_OUTER"),
        outer_record,
        "the child bash did not adopt and rebuild the outer record:\n{output}"
    );
    assert!(
        output.contains("@@BASH_GONE"),
        "the child bash left a checkout folder on PATH after leaving:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "BASH_OUT"),
        "unset",
        "the child bash kept the record after leaving:\n{output}"
    );
    assert!(
        output.contains("@@TOOL:shadow-cargo"),
        "pwsh lost its own shadow cargo after the child bash ran:\n{output}"
    );
    assert_eq!(
        printed_record(&output, "PWSH_OUT"),
        "unset",
        "pwsh kept the record after leaving:\n{output}"
    );
    assert!(
        output.contains("@@GONE"),
        "pwsh left a checkout folder on PATH:\n{output}"
    );
}
