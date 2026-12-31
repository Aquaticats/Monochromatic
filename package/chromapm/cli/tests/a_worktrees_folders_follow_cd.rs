//! What:
//! Controls of the shell hooks inside linked Git worktrees,
//! built with the real git in a disposable home of their own:
//! each rule,
//! a false claim of belonging to an allowed checkout,
//! a submodule,
//! an agent shell without a prompt,
//! and `chromapm forbid` in a worktree.
//! Why:
//! The hooks keep a checkout's folders on PATH after `cd`,
//! and a linked worktree made by `git worktree add` must keep its tools in all four shells
//! without reading git or letting a downloaded folder borrow an allowed checkout's folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-worktrees-folders-follow-cd.test.ts
//! for (const shell of ['bash', 'zsh', 'fish', 'pwsh']) expect(runShellInWorktree(shell)).toContain('@@TOOL:project');
//! ```

use monochromatic_empty_home as _;

/// What:
/// The shared fixture and real-shell runner beside this test.
/// Why:
/// Every control starts a real shell with a home,
/// a state folder and a checkout of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shellHooks from './shell_hooks/mod.ts';
/// ```
#[path = "shell_hooks/mod.rs"]
mod shell_hooks;

/// What:
/// The file-system functions that build real repositories and worktrees.
/// Why:
/// The fixture makes a commit and `git worktree add` makes the linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, renameSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The borrowed and owned path types.
/// Why:
/// Worktree paths,
/// fixture paths and test folders are paths.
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
/// Starting the real git and the built chromapm program.
/// Why:
/// Worktrees are made by real git in the fixture home,
/// and `chromapm forbid` and `chromapm doctor` run the built binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// The four shell names in the order every control runs them.
/// Why:
/// All four shells must follow the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHELLS = ['bash', 'zsh', 'fish', 'pwsh'];
/// ```
const SHELLS: [&str; 4] = ["bash", "zsh", "fish", "pwsh"];

/// What:
/// Runs the real git in a fixture's home and checkout.
/// Why:
/// The fixture's repositories must not see this account's git configuration,
/// and plain `git` with only `/usr/bin:/bin` on PATH reaches the distribution's git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function git(fixture: Fixture, args: string[]): string {
///   const answer = spawnSync('git', args, { cwd: fixture.project, env: { HOME: fixture.home, PATH: '/usr/bin:/bin', ... } });
///   if (answer.status !== 0) throw new Error(answer.stderr);
///   return answer.stdout;
/// }
/// ```
fn git(
    fixture: &shell_hooks::Fixture,
    arguments: &[&str],
) -> String {
    let answer: Output = Command::new("git")
        .args(arguments)
        .current_dir(&fixture.project)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LANG", "C.UTF-8")
        .output()
        .expect("run git");
    assert!(
        answer.status.success(),
        "git {arguments:?} failed: {}",
        String::from_utf8_lossy(&answer.stderr)
    );
    return String::from_utf8_lossy(&answer.stdout).into_owned();
}

/// What:
/// Makes the fixture's project a real Git repository with one empty commit.
/// Why:
/// `git worktree add` needs a commit and a repository,
/// while the fixture's list and scripts keep living beside `.git` untracked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repoFixture(list: string, allowed: boolean): Fixture {
///   const fixture = shellHooks.fixture(list, allowed);
///   git(fixture, ['init', '--quiet']);
///   git(fixture, ['-c', 'user.name=Test', '-c', 'user.email=test@example.invalid', 'commit', '--allow-empty', '--quiet', '-m', 'init']);
///   return fixture;
/// }
/// ```
fn repo_fixture(
    list: &str,
    allowed: bool,
) -> shell_hooks::Fixture {
    let fixture = shell_hooks::fixture(list, allowed);
    git(&fixture, &["init", "--quiet"]);
    git(
        &fixture,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "init",
        ],
    );
    return fixture;
}

/// What:
/// Adds one real linked worktree to the fixture's repository.
/// Why:
/// The rules are about a folder whose `.git` is the file real git writes,
/// with the back pointer that proves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addWorktree(fixture: Fixture, target: Path, branch: string): void {
///   mkdirSync(dirname(target), { recursive: true });
///   git(fixture, ['worktree', 'add', '--quiet', '-b', branch, target]);
/// }
/// ```
fn add_worktree(
    fixture: &shell_hooks::Fixture,
    target: &Path,
    branch: &str,
) {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).expect("make the worktree's parent folder");
    }
    let target_text: String = target.display().to_string();
    git(
        fixture,
        &["worktree", "add", "--quiet", "-b", branch, &target_text],
    );
}

/// What:
/// Writes one folder and a stand-in program into a tree.
/// Why:
/// A command that runs from a folder proves that folder reached PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTool(root: string, relative: string, name: string, marker: string): void {
///   mkdirSync(join(root, relative), { recursive: true });
///   shellHooks.writeExecutable(join(root, relative, name), marker);
/// }
/// ```
fn make_tool(
    root: &Path,
    relative: &str,
    name: &str,
    marker: &str,
) {
    let folder: PathBuf = root.join(relative);
    fs::create_dir_all(&folder).expect("make the tool's folder");
    shell_hooks::write_executable(&folder.join(name), marker);
}

/// What:
/// Writes a worktree's own folders list.
/// Why:
/// Rules 2,
/// 3 and 4 differ by whether the worktree has its own list and what bytes it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeWorktreeList(worktree: string, list: string): void {
///   mkdirSync(join(worktree, '.chromapm'), { recursive: true });
///   writeFileSync(join(worktree, '.chromapm/environment.list'), list);
/// }
/// ```
fn write_worktree_list(
    worktree: &Path,
    list: &str,
) {
    let folder: PathBuf = worktree.join(".chromapm");
    fs::create_dir_all(&folder).expect("make the worktree list folder");
    fs::write(folder.join("environment.list"), list).expect("write the worktree list");
}

/// What:
/// Answers one shell's command to enter the folder named by an environment variable.
/// Why:
/// Worktree paths may hold spaces,
/// quotes and a line break,
/// so the tests hand them through the environment and quote them as shell text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cdVariable(shell: string, name: string): string {
///   return shell === 'pwsh' ? `Set-Location -LiteralPath $env:${name}` : `cd "$${name}"`;
/// }
/// ```
fn cd_variable(
    shell: &str,
    name: &str,
) -> String {
    if shell == "pwsh" {
        return format!("Set-Location -LiteralPath $env:{name}");
    }
    return format!("cd \"${name}\"");
}

/// What:
/// The agent variable each shell's control sets.
/// Why:
/// Any one of the five marks an agent shell,
/// and each shell test names a different one so all are reached across the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function agentVariable(shell: string): string { ... }
/// ```
fn agent_variable(shell: &str) -> &'static str {
    return match shell {
        "bash" => "CLAUDECODE",
        "zsh" => "PI_CODING_AGENT",
        "pwsh" => "CLAUDE_CODE_ENTRYPOINT",
        _ => "CODEX_THREAD_ID",
    };
}

/// What:
/// Rule 2:
/// a worktree whose own folders list is allowed uses its own folders.
/// Why:
/// The person allowed exactly this worktree's list on its own path,
/// so its folders follow `cd` even when the main checkout's list differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of SHELLS) {
///   const output = runShell(fixture, shell, [], '', `cd worktree && worktree-tool`);
///   expect(output).toContain('@@TOOL:worktree');
///   expect(path).toContain(worktreeInner);
/// }
/// ```
#[test]
fn worktree_rule_two_uses_its_own_allowed_list_in_all_four_shells() {
    let fixture = repo_fixture("scripts\n", true);
    let worktree: PathBuf = fixture.project.join(".claude/worktrees/rule-two");
    add_worktree(&fixture, &worktree, "rule-two");
    write_worktree_list(&worktree, "inner-scripts\n");
    make_tool(&worktree, "inner-scripts", "inner-tool", "@@TOOL:inner");
    shell_hooks::write_allowed_copy(&fixture.state, &worktree);
    let inner: String = worktree.join("inner-scripts").display().to_string();
    for shell in SHELLS {
        let path_line: String = shell_hooks::print_path(shell, "in");
        let commands: String = format!(
            "{}\ninner-tool\n{path_line}\n",
            cd_variable(shell, "WORKTREE")
        );
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &worktree.display().to_string())],
            "",
            &commands,
        );
        assert!(
            output.contains("@@TOOL:inner"),
            "{shell}: rule 2 did not run the worktree's own tool:\n{output}"
        );
        let path: Vec<String> = shell_hooks::printed_path(&output, "in");
        assert!(
            path.contains(&inner),
            "{shell}: rule 2 did not add the worktree's own folder:\n{output}"
        );
        assert!(
            !path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: rule 2 added the main checkout's folder:\n{output}"
        );
    }
    let doctor_answer: Output = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .arg("doctor")
        .current_dir(&worktree)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run chromapm doctor in the rule 2 worktree");
    let doctor_text: String = format!(
        "{}{}",
        String::from_utf8_lossy(&doctor_answer.stdout),
        String::from_utf8_lossy(&doctor_answer.stderr)
    );
    assert!(
        doctor_text.contains("this checkout's folders list is allowed on this computer"),
        "doctor in a rule 2 worktree did not name rule 2:\n{doctor_text}"
    );
}

/// What:
/// Rule 3:
/// when the worktree's own list has the same bytes as the main checkout's allowed copy,
/// the worktree's own folders apply.
/// Why:
/// The person allowed exactly these folder names for this repository,
/// so the folders are relative to the worktree the person stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of SHELLS) {
///   const output = runShell(fixture, shell, [], '', `cd worktree && project-tool`);
///   expect(output).toContain('@@TOOL:worktree-project');
///   expect(path).toContain(worktreeScripts);
/// }
/// ```
#[test]
fn worktree_rule_three_uses_worktree_folders_when_the_list_matches_main() {
    let fixture = repo_fixture("scripts\n", true);
    let worktree: PathBuf = fixture.project.join(".claude/worktrees/rule-three");
    add_worktree(&fixture, &worktree, "rule-three");
    write_worktree_list(&worktree, "scripts\n");
    make_tool(
        &worktree,
        "scripts",
        "project-tool",
        "@@TOOL:worktree-project",
    );
    let scripts: String = worktree.join("scripts").display().to_string();
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let path_line: String = shell_hooks::print_path(shell, "in");
        let commands: String = format!(
            "{}\nproject-tool\n{path_line}\n",
            cd_variable(shell, "WORKTREE")
        );
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &worktree.display().to_string())],
            "",
            &commands,
        );
        assert!(
            output.contains("@@TOOL:worktree-project"),
            "{shell}: rule 3 did not use the worktree's own folder:\n{output}"
        );
        let path: Vec<String> = shell_hooks::printed_path(&output, "in");
        assert!(
            path.contains(&scripts),
            "{shell}: rule 3 did not add the worktree's folder:\n{output}"
        );
        assert!(
            !path.contains(&main_scripts),
            "{shell}: rule 3 added the main checkout's folder:\n{output}"
        );
        assert!(
            !output.contains("chromapm allow"),
            "{shell}: rule 3 showed the not-allowed hint:\n{output}"
        );
    }
}

/// What:
/// Rule 4:
/// a worktree without its own allowed list uses the main checkout's allowed folders,
/// in all four shells,
/// with a hint once to a person whose worktree list differs and no hint in an agent shell.
/// Why:
/// Nobody can allow each of the many worktrees made each day,
/// and a person still needs to know their worktree has a list they have not allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of SHELLS) {
///   expect(runShellInWorktreeWithoutList()).toContain('@@TOOL:project');
///   expect(runShellInWorktreeWithDifferentList()).toContain('chromapm allow');
///   expect(runAgentShellInWorktreeWithDifferentList()).not.toContain('chromapm allow');
/// }
/// ```
#[test]
fn worktree_rule_four_falls_back_to_the_main_checkout_in_all_four_shells() {
    let fixture = repo_fixture("scripts\n", true);
    let bare: PathBuf = fixture.project.join(".claude/worktrees/rule-four-no-list");
    add_worktree(&fixture, &bare, "rule-four-no-list");
    let differing: PathBuf = fixture.project.join(".claude/worktrees/rule-four-differs");
    add_worktree(&fixture, &differing, "rule-four-differs");
    write_worktree_list(&differing, "inner-scripts\n");
    make_tool(&differing, "inner-scripts", "inner-tool", "@@TOOL:inner");
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        let bare_path_line: String = shell_hooks::print_path(shell, "bare");
        let bare_commands: String = format!(
            "{}\nproject-tool\n{bare_path_line}\n",
            cd_variable(shell, "WORKTREE")
        );
        let bare_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &bare.display().to_string())],
            "",
            &bare_commands,
        );
        assert!(
            bare_output.contains("@@TOOL:project"),
            "{shell}: rule 4 did not run the main checkout's tool in a worktree without a list:\n{bare_output}"
        );
        let bare_path: Vec<String> = shell_hooks::printed_path(&bare_output, "bare");
        assert!(
            bare_path.contains(&main_scripts),
            "{shell}: rule 4 did not add the main checkout's folder:\n{bare_output}"
        );
        assert!(
            !bare_output.contains("chromapm allow"),
            "{shell}: a worktree without a list showed a hint:\n{bare_output}"
        );
        let differing_path_line: String = shell_hooks::print_path(shell, "diff");
        let differing_commands: String = format!(
            "{}\nproject-tool\n{differing_path_line}\n",
            cd_variable(shell, "WORKTREE")
        );
        let differing_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &differing.display().to_string())],
            "",
            &differing_commands,
        );
        assert_eq!(
            differing_output.matches("chromapm allow").count(),
            1,
            "{shell}: a differing worktree list did not show the hint once to a person:\n{differing_output}"
        );
        assert!(
            differing_output.contains("@@TOOL:project"),
            "{shell}: the differing worktree did not get the main checkout's tool:\n{differing_output}"
        );
        let differing_path: Vec<String> = shell_hooks::printed_path(&differing_output, "diff");
        assert!(
            differing_path.contains(&main_scripts),
            "{shell}: the differing worktree did not get the main checkout's folder:\n{differing_output}"
        );
        assert!(
            !differing_path.contains(&differing.join("inner-scripts").display().to_string()),
            "{shell}: the differing worktree used a folder it had not allowed:\n{differing_output}"
        );
        let agent_commands: String = format!("{}\nproject-tool\n", cd_variable(shell, "WORKTREE"));
        let agent_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &differing.display().to_string()),
                (agent_variable(shell), "1"),
            ],
            "",
            &agent_commands,
        );
        assert!(
            agent_output.contains("@@TOOL:project"),
            "{shell}: an agent in a differing worktree did not get the main checkout's tool:\n{agent_output}"
        );
        assert!(
            !agent_output.contains("chromapm allow"),
            "{shell}: an agent in a differing worktree got the hint:\n{agent_output}"
        );
    }
}

/// What:
/// Rule 5:
/// when the main checkout is not allowed,
/// a worktree with its own list says it is not allowed once and adds nothing,
/// and a worktree without a list says nothing and adds nothing.
/// Why:
/// The rule of the main checkout is still the only allowance for fallback,
/// and a worktree without an allowance must not borrow one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shellHooks.removeAllowedCopy(state, main);
/// expect(runShellInWorktreeWithList()).toContain('chromapm allow');
/// expect(runShellInWorktreeWithoutList()).not.toContain('chromapm allow');
/// ```
#[test]
fn worktree_rule_five_when_main_is_not_allowed_behaves_as_before() {
    let fixture = repo_fixture("scripts\n", true);
    let bare: PathBuf = fixture.project.join(".claude/worktrees/rule-five-bare");
    add_worktree(&fixture, &bare, "rule-five-bare");
    let with_list: PathBuf = fixture.project.join(".claude/worktrees/rule-five-list");
    add_worktree(&fixture, &with_list, "rule-five-list");
    write_worktree_list(&with_list, "scripts\n");
    for shell in SHELLS {
        let allowed_commands: String =
            format!("{}\nproject-tool\n", cd_variable(shell, "WORKTREE"));
        let allowed_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &bare.display().to_string())],
            "",
            &allowed_commands,
        );
        assert!(
            allowed_output.contains("@@TOOL:project"),
            "{shell}: the worktree did not get the main checkout's tool while main was allowed:\n{allowed_output}"
        );
    }
    shell_hooks::remove_allowed_copy(&fixture.state, &fixture.project);
    for shell in SHELLS {
        let list_commands: String = format!(
            "{}\n{}\n{}\n",
            cd_variable(shell, "WORKTREE"),
            shell_hooks::noop_line(shell),
            shell_hooks::print_path(shell, "five"),
        );
        let list_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &with_list.display().to_string())],
            "",
            &list_commands,
        );
        assert_eq!(
            list_output.matches("chromapm allow").count(),
            1,
            "{shell}: a worktree with an unallowed list under an unallowed main did not hint once:\n{list_output}"
        );
        let path: Vec<String> = shell_hooks::printed_path(&list_output, "five");
        assert!(
            !path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: the unallowed main checkout's folder leaked into the worktree:\n{list_output}"
        );
        let bare_commands: String = format!(
            "{}\n{}\n{}\n",
            cd_variable(shell, "WORKTREE"),
            shell_hooks::noop_line(shell),
            shell_hooks::print_path(shell, "bare"),
        );
        let bare_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("WORKTREE", &bare.display().to_string())],
            "",
            &bare_commands,
        );
        assert!(
            !bare_output.contains("chromapm allow"),
            "{shell}: a worktree without a list under an unallowed main showed a hint:\n{bare_output}"
        );
        let bare_path: Vec<String> = shell_hooks::printed_path(&bare_output, "bare");
        assert!(
            !bare_path.contains(&fixture.project.join("scripts").display().to_string()),
            "{shell}: the unallowed main checkout's folder leaked into the bare worktree:\n{bare_output}"
        );
    }
}

/// What:
/// A downloaded folder whose `.git` file claims an allowed checkout's worktree gets none of its folders.
/// Why:
/// The back pointer must name this folder's own `.git`,
/// or every downloaded project could borrow an allowed checkout's folders by writing one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(fake, '.git'), readFileSync(join(realWorktree, '.git')));
/// expect(pathInFake).not.toContain(mainScripts);
/// ```
#[test]
fn a_false_claim_to_be_an_allowed_worktree_gets_no_folders() {
    let fixture = repo_fixture("scripts\n", true);
    let real: PathBuf = fixture.project.join(".claude/worktrees/real");
    add_worktree(&fixture, &real, "real");
    let claimed: String = fs::read_to_string(real.join(".git")).expect("read the real .git file");
    let fake: PathBuf = fixture.directory.path().join("downloaded");
    fs::create_dir_all(&fake).expect("make the downloaded folder");
    fs::write(fake.join(".git"), &claimed).expect("write the false claim");
    let fake_with_list: PathBuf = fixture.directory.path().join("downloaded-with-list");
    fs::create_dir_all(&fake_with_list).expect("make the downloaded folder with a list");
    fs::write(fake_with_list.join(".git"), &claimed).expect("write the false claim");
    write_worktree_list(&fake_with_list, "scripts\n");
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    let real_fallback: PathBuf = fixture.project.join(".claude/worktrees/real-fallback");
    add_worktree(&fixture, &real_fallback, "real-fallback");
    for shell in SHELLS {
        let real_commands: String = format!("{}\nproject-tool\n", cd_variable(shell, "TARGET"));
        let real_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &real_fallback.display().to_string())],
            "",
            &real_commands,
        );
        assert!(
            real_output.contains("@@TOOL:project"),
            "{shell}: the real worktree did not get the allowed checkout's tool:\n{real_output}"
        );
        for (target, label) in [(&fake, "fake"), (&fake_with_list, "fakelist")] {
            let commands: String = format!(
                "{}\n{}\n",
                cd_variable(shell, "TARGET"),
                shell_hooks::print_path(shell, label)
            );
            let output: String = shell_hooks::run_shell(
                &fixture,
                shell,
                &[("TARGET", &target.display().to_string())],
                "",
                &commands,
            );
            let path: Vec<String> = shell_hooks::printed_path(&output, label);
            assert!(
                !path.contains(&main_scripts),
                "{shell}: the false claim got the allowed checkout's folder:\n{output}"
            );
        }
    }
}

/// What:
/// A submodule is not a linked worktree and does not get the main checkout's folders.
/// Why:
/// A submodule's `.git` is also a file and points at `.git/modules/`,
/// which must not be read as `.git/worktrees/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(main, ['-c', 'protocol.file.allow=always', 'submodule', 'add', child, 'sub']);
/// expect(pathIn(join(main, 'sub'))).not.toContain(join(main, 'scripts'));
/// ```
#[test]
fn a_submodule_is_not_a_worktree_and_gets_no_main_folders() {
    let fixture = repo_fixture("scripts\n", true);
    let child: PathBuf = fixture.directory.path().join("child-repo");
    fs::create_dir_all(&child).expect("make the child repository folder");
    let child_answer: Output = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&child)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run git init for the child");
    assert!(child_answer.status.success());
    let child_commit: Output = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "child",
        ])
        .current_dir(&child)
        .env_clear()
        .env("HOME", &fixture.home)
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run git commit for the child");
    assert!(child_commit.status.success());
    let child_text: String = child.display().to_string();
    git(
        &fixture,
        &[
            "-c",
            "protocol.file.allow=always",
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "submodule",
            "add",
            "--quiet",
            &child_text,
            "sub",
        ],
    );
    let submodule: PathBuf = fixture.project.join("sub");
    assert!(
        fs::read_to_string(submodule.join(".git"))
            .expect("the submodule has a .git file")
            .starts_with("gitdir: "),
        "the submodule has a .git file"
    );
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    let real_fallback: PathBuf = fixture.project.join(".claude/worktrees/sub-real");
    add_worktree(&fixture, &real_fallback, "sub-real");
    for shell in SHELLS {
        let real_commands: String = format!("{}\nproject-tool\n", cd_variable(shell, "TARGET"));
        let real_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &real_fallback.display().to_string())],
            "",
            &real_commands,
        );
        assert!(
            real_output.contains("@@TOOL:project"),
            "{shell}: the real worktree beside the submodule did not get the main tool:\n{real_output}"
        );
        let commands: String = format!(
            "{}\n{}\n",
            cd_variable(shell, "TARGET"),
            shell_hooks::print_path(shell, "sub")
        );
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("TARGET", &submodule.display().to_string())],
            "",
            &commands,
        );
        let path: Vec<String> = shell_hooks::printed_path(&output, "sub");
        assert!(
            !path.contains(&main_scripts),
            "{shell}: the submodule got the main checkout's folder:\n{output}"
        );
    }
}

/// What:
/// In an agent shell the three shadow folders stand first for rules 3 and 4,
/// with the folders of the place each rule names.
/// Why:
/// An agent must find the shadow tools before the person's tools,
/// and rule 4's folders are the main checkout's while rule 3's are the worktree's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(rule3Path.slice(0, 3)).toEqual(worktreeShadows);
/// expect(rule4Path.slice(0, 3)).toEqual(mainShadows);
/// ```
#[test]
fn agent_shadow_folders_stand_first_for_rules_three_and_four() {
    let list: &str =
        "scripts\n.cache/search-shadow-bin\n.cache/pnpm-shadow-bin\n.cache/cargo-shadow-bin\n";
    let fixture = repo_fixture(list, true);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ] {
        fs::create_dir_all(fixture.project.join(relative)).expect("make the main shadow folder");
        shell_hooks::write_executable(
            &fixture.project.join(relative).join("shadow-tool"),
            "@@TOOL:main-shadow",
        );
    }
    let rule_three: PathBuf = fixture.project.join(".claude/worktrees/rule-three-shadows");
    add_worktree(&fixture, &rule_three, "rule-three-shadows");
    write_worktree_list(&rule_three, list);
    for relative in [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ] {
        fs::create_dir_all(rule_three.join(relative)).expect("make the worktree shadow folder");
        shell_hooks::write_executable(
            &rule_three.join(relative).join("shadow-tool"),
            "@@TOOL:worktree-shadow",
        );
    }
    let rule_four: PathBuf = fixture.project.join(".claude/worktrees/rule-four-shadows");
    add_worktree(&fixture, &rule_four, "rule-four-shadows");
    let main_shadows: Vec<String> = [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ]
    .iter()
    .map(|relative| return fixture.project.join(relative).display().to_string())
    .collect();
    let worktree_shadows: Vec<String> = [
        ".cache/search-shadow-bin",
        ".cache/pnpm-shadow-bin",
        ".cache/cargo-shadow-bin",
    ]
    .iter()
    .map(|relative| return rule_three.join(relative).display().to_string())
    .collect();
    for shell in SHELLS {
        let three_line: String = shell_hooks::print_path(shell, "three");
        let three_commands: String = format!("{}\n{three_line}\n", cd_variable(shell, "WORKTREE"));
        let three_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &rule_three.display().to_string()),
                (agent_variable(shell), "1"),
            ],
            "",
            &three_commands,
        );
        let three_path: Vec<String> = shell_hooks::printed_path(&three_output, "three");
        assert_eq!(
            &three_path[..3],
            worktree_shadows.as_slice(),
            "{shell}: rule 3 did not put the worktree's shadow folders first:\n{three_output}"
        );
        let four_line: String = shell_hooks::print_path(shell, "four");
        let four_commands: String = format!("{}\n{four_line}\n", cd_variable(shell, "WORKTREE"));
        let four_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &rule_four.display().to_string()),
                (agent_variable(shell), "1"),
            ],
            "",
            &four_commands,
        );
        let four_path: Vec<String> = shell_hooks::printed_path(&four_output, "four");
        assert_eq!(
            &four_path[..3],
            main_shadows.as_slice(),
            "{shell}: rule 4 did not put the main checkout's shadow folders first:\n{four_output}"
        );
        assert!(four_path.contains(&fixture.project.join("scripts").display().to_string()));
        assert!(!four_path.contains(&rule_four.join("scripts").display().to_string()));
    }
}

/// What:
/// An agent shell without a prompt goes from the main checkout into a linked worktree within one script.
/// Why:
/// Agents run `bash -c 'cd main && cd worktree && tool'` and the fish,
/// zsh and pwsh equivalents with no prompt,
/// and the worktree must keep the tools without a hint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const shell of SHELLS) expect(runWithoutPrompt(shell)).toContain('@@TOOL:project');
/// ```
#[test]
fn an_agent_shell_without_a_prompt_goes_into_a_worktree_in_one_script() {
    let fixture = repo_fixture("scripts\n", true);
    let worktree: PathBuf = fixture.project.join(".claude/worktrees/no-prompt");
    add_worktree(&fixture, &worktree, "no-prompt");
    write_worktree_list(&worktree, "inner-scripts\n");
    let main_text: String = fixture.project.display().to_string();
    let worktree_text: String = worktree.display().to_string();
    let hook_bash: PathBuf = fixture.directory.path().join("hook.bash");
    let hook_zsh: PathBuf = fixture.directory.path().join("hook.zsh");
    let hook_pwsh: PathBuf = fixture.directory.path().join("hook.ps1");
    fs::write(&hook_bash, shell_hooks::hook_text("bash")).expect("write the bash hook");
    fs::write(&hook_zsh, shell_hooks::hook_text("zsh")).expect("write the zsh hook");
    fs::write(&hook_pwsh, shell_hooks::hook_text("pwsh")).expect("write the pwsh hook");
    let fish_config_folder: PathBuf = fixture.home.join(".config/fish");
    fs::create_dir_all(&fish_config_folder).expect("make fish's config folder");
    fs::write(
        fish_config_folder.join("config.fish"),
        shell_hooks::hook_text("fish"),
    )
    .expect("write fish's start file");
    fs::write(fixture.home.join(".zshrc"), shell_hooks::hook_text("zsh"))
        .expect("write zsh's start file");
    let base_path: String = shell_hooks::base_path(&fixture);
    for shell in SHELLS {
        let script: String = match shell {
            "bash" => {
                format!("cd \"$MAIN\" && cd \"$WORKTREE\" && project-tool && echo @@NO_HINT_CHECK")
            }
            "zsh" => format!(
                ". \"$HOME/.zshrc\"; cd \"$MAIN\" && cd \"$WORKTREE\" && project-tool && echo @@NO_HINT_CHECK"
            ),
            "fish" => format!(
                "cd \"$MAIN\"; and cd \"$WORKTREE\"; and project-tool; and echo @@NO_HINT_CHECK"
            ),
            _ => format!(
                ". '{}'; Set-Location -LiteralPath $env:MAIN; Set-Location -LiteralPath $env:WORKTREE; project-tool; Write-Output '@@NO_HINT_CHECK'",
                hook_pwsh.display()
            ),
        };
        let mut command: Command = if shell == "pwsh" {
            let mut command = Command::new(shell_hooks::pwsh_binary());
            command.args(["-NoLogo", "-NoProfile", "-Command", &script]);
            command
        } else if shell == "bash" {
            let mut command = Command::new(shell_hooks::program_path("bash"));
            command.args(["--noprofile", "--norc", "-c", &script]);
            command
        } else if shell == "zsh" {
            let mut command = Command::new(shell_hooks::program_path("zsh"));
            command.args(["-f", "-c", &script]);
            command
        } else {
            let mut command = Command::new(shell_hooks::program_path("fish"));
            command.args(["-c", &script]);
            command
        };
        command
            .env_clear()
            .env("HOME", &fixture.home)
            .env("XDG_STATE_HOME", &fixture.state)
            .env("PATH", &base_path)
            .env("TERM", "dumb")
            .env("LANG", "C.UTF-8")
            .env("MAIN", &main_text)
            .env("WORKTREE", &worktree_text)
            .env(agent_variable(shell), "1")
            .current_dir(&fixture.outside);
        if shell == "bash" {
            command.env("BASH_ENV", &hook_bash);
        }
        let answer: Output = command
            .output()
            .expect("run the real shell without a prompt");
        let output: String = format!(
            "{}{}",
            String::from_utf8_lossy(&answer.stdout),
            String::from_utf8_lossy(&answer.stderr)
        );
        assert!(
            answer.status.success()
                && output.contains("@@TOOL:project")
                && output.contains("@@NO_HINT_CHECK"),
            "{shell}: an agent shell without a prompt did not follow into the worktree:\n{output}"
        );
        assert!(
            !output.contains("chromapm allow"),
            "{shell}: an agent shell without a prompt got the hint:\n{output}"
        );
    }
    let _ = hook_zsh;
}

/// What:
/// Moving between worktrees and back to the main checkout takes away exactly what was added.
/// Why:
/// Each rule names different folders,
/// and the exported record must restore PATH at every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathAfterMain).toEqual([personBin, '/usr/bin', '/bin', mainScripts]);
/// expect(pathAfterOther).toEqual([personBin, '/usr/bin', '/bin', otherScripts]);
/// expect(pathAfterOutside).toEqual([personBin, '/usr/bin', '/bin']);
/// ```
#[test]
fn moving_between_worktrees_and_back_takes_added_folders_away() {
    let fixture = repo_fixture("scripts\n", true);
    let first: PathBuf = fixture.project.join(".claude/worktrees/first");
    add_worktree(&fixture, &first, "first");
    let second: PathBuf = fixture.project.join(".claude/worktrees/second");
    add_worktree(&fixture, &second, "second");
    write_worktree_list(&second, "other-scripts\n");
    make_tool(&second, "other-scripts", "other-tool", "@@TOOL:other");
    shell_hooks::write_allowed_copy(&fixture.state, &second);
    let base: Vec<String> = vec![
        fixture.person_bin.display().to_string(),
        "/usr/bin".to_string(),
        "/bin".to_string(),
    ];
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    let other_scripts: String = second.join("other-scripts").display().to_string();
    for shell in SHELLS {
        let first_line: String = shell_hooks::print_path(shell, "first");
        let second_line: String = shell_hooks::print_path(shell, "second");
        let main_line: String = shell_hooks::print_path(shell, "main");
        let out_line: String = shell_hooks::print_path(shell, "out");
        let commands: String = format!(
            "{}\n{first_line}\n{}\nother-tool\n{second_line}\n{}\nproject-tool\n{main_line}\n{}\n{out_line}\n",
            cd_variable(shell, "FIRST"),
            cd_variable(shell, "SECOND"),
            cd_variable(shell, "MAIN"),
            cd_variable(shell, "OUTSIDE"),
        );
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("FIRST", &first.display().to_string()),
                ("SECOND", &second.display().to_string()),
                ("MAIN", &fixture.project.display().to_string()),
                ("OUTSIDE", &fixture.outside.display().to_string()),
            ],
            "",
            &commands,
        );
        let mut expected_first: Vec<String> = base.clone();
        expected_first.push(main_scripts.clone());
        let mut expected_second: Vec<String> = base.clone();
        expected_second.push(other_scripts.clone());
        assert_eq!(
            shell_hooks::printed_path(&output, "first"),
            expected_first,
            "{shell}: the first worktree under rule 4 had the wrong PATH:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "second"),
            expected_second,
            "{shell}: the second worktree under rule 2 had the wrong PATH:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "main"),
            expected_first,
            "{shell}: going back to the main checkout had the wrong PATH:\n{output}"
        );
        assert_eq!(
            shell_hooks::printed_path(&output, "out"),
            base,
            "{shell}: leaving both checkouts left folders on PATH:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:other") && output.contains("@@TOOL:project"),
            "{shell}: a tool did not run on the way between checkouts:\n{output}"
        );
    }
}

/// What:
/// Paths with blanks,
/// quotes,
/// a line break and a CRLF `.git` file still follow rule 4.
/// Why:
/// Git writes plain text paths in `.git` and the back pointer,
/// and a hook that splits on spaces or ignores CRLF would lose the worktree's tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathWith(`work tree 'q"`)).toContain(mainScripts);
/// expect(pathWithNewlineAndCrlf()).toContain(mainScripts);
/// ```
#[test]
fn worktrees_with_hard_paths_and_git_file_line_ends_work_in_all_four_shells() {
    let fixture = repo_fixture("scripts\n", true);
    let odd: PathBuf = fixture.project.join(".claude/worktrees/work tree 'q\"");
    add_worktree(&fixture, &odd, "hard-path");
    let crlf: PathBuf = fixture.project.join(".claude/worktrees/crlf");
    add_worktree(&fixture, &crlf, "crlf");
    let git_file: PathBuf = crlf.join(".git");
    let text: String = fs::read_to_string(&git_file).expect("read the .git file");
    fs::write(&git_file, text.replace('\n', "\r\n")).expect("write CRLF into the .git file");
    let newline: PathBuf = fixture.project.join(".claude/worktrees/line\nbreak");
    let parked: PathBuf = fixture.project.join(".claude/worktrees/parked");
    add_worktree(&fixture, &parked, "newline-path");
    let old_name: String = fs::read_to_string(parked.join(".git"))
        .expect("read the newline worktree's .git")
        .trim_end()
        .strip_prefix("gitdir: ")
        .expect("a gitdir line")
        .to_string();
    fs::rename(&parked, &newline).expect("move the worktree to the hard path");
    fs::write(newline.join(".git"), format!("gitdir: {old_name}\n"))
        .expect("write the worktree's .git file");
    fs::write(
        PathBuf::from(&old_name).join("gitdir"),
        format!("{}/.git\n", newline.display()),
    )
    .expect("write the back pointer for the newline path");
    let main_scripts: String = fixture.project.join("scripts").display().to_string();
    for shell in SHELLS {
        for (target, label) in [(&odd, "odd"), (&crlf, "crlf"), (&newline, "newline")] {
            let commands: String = format!(
                "{}\nproject-tool\n{}\n",
                cd_variable(shell, "TARGET"),
                shell_hooks::print_path(shell, label)
            );
            let output: String = shell_hooks::run_shell(
                &fixture,
                shell,
                &[("TARGET", &target.display().to_string())],
                "",
                &commands,
            );
            assert!(
                output.contains("@@TOOL:project"),
                "{shell}: the worktree at a hard path did not get the main tool:\n{output}"
            );
            let path: Vec<String> = shell_hooks::printed_path(&output, label);
            assert!(
                path.contains(&main_scripts),
                "{shell}: the worktree at a hard path did not get the main folder:\n{output}"
            );
        }
    }
}

/// What:
/// A missing or moved main checkout leaves a worktree's own allowed list working and adds no fallback folders.
/// Why:
/// The main checkout's folders cannot be read when it is gone,
/// and the hook must not crash or take another checkout's tools on trust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// renameSync(main, moved);
/// expect(runIn(ownWorktree)).toContain('@@TOOL:own');
/// expect(pathIn(bareWorktree)).not.toContain(movedMainScripts);
/// ```
#[test]
fn a_missing_or_moved_main_checkout_leaves_own_lists_working_and_no_fallback() {
    let fixture = repo_fixture("scripts\n", true);
    let own: PathBuf = fixture.directory.path().join("worktree-own-list");
    add_worktree(&fixture, &own, "own-list");
    write_worktree_list(&own, "inner-scripts\n");
    make_tool(&own, "inner-scripts", "inner-tool", "@@TOOL:own");
    shell_hooks::write_allowed_copy(&fixture.state, &own);
    let bare: PathBuf = fixture.directory.path().join("worktree-bare-moved");
    add_worktree(&fixture, &bare, "bare-moved");
    for shell in SHELLS {
        let before_commands: String = format!("{}\nproject-tool\n", cd_variable(shell, "BARE"));
        let before_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("BARE", &bare.display().to_string())],
            "",
            &before_commands,
        );
        assert!(
            before_output.contains("@@TOOL:project"),
            "{shell}: the worktree did not get the main checkout's tool before main moved:\n{before_output}"
        );
    }
    let moved: PathBuf = fixture.directory.path().join("main-moved");
    fs::rename(&fixture.project, &moved).expect("move the main checkout away");
    let moved_scripts: String = moved.join("scripts").display().to_string();
    for shell in SHELLS {
        let own_commands: String = format!(
            "{}\ninner-tool\n{}\n",
            cd_variable(shell, "OWN"),
            shell_hooks::print_path(shell, "own")
        );
        let own_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("OWN", &own.display().to_string())],
            "",
            &own_commands,
        );
        assert!(
            own_output.contains("@@TOOL:own"),
            "{shell}: the worktree's own list stopped working after the main checkout moved:\n{own_output}"
        );
        let bare_commands: String = format!(
            "{}\n{}\n",
            cd_variable(shell, "BARE"),
            shell_hooks::print_path(shell, "bare")
        );
        let bare_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[("BARE", &bare.display().to_string())],
            "",
            &bare_commands,
        );
        let bare_path: Vec<String> = shell_hooks::printed_path(&bare_output, "bare");
        assert!(
            !bare_path.contains(&moved_scripts),
            "{shell}: a moved main checkout's folder appeared through some other path:\n{bare_output}"
        );
        assert!(
            !bare_output.contains("chromapm allow"),
            "{shell}: a worktree without a list showed a hint after the main checkout moved:\n{bare_output}"
        );
    }
}

/// What:
/// `chromapm forbid` in a worktree wins over rules 3 and 4,
/// and `chromapm allow` there brings its own list back.
/// Why:
/// Taking the allowance back in a worktree must stop the main checkout's allowance from applying there,
/// and allowing the worktree again must restore its own folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runShell(shell, `cd worktree && chromapm forbid && project-tool`);
/// expect(output).toContain('@@GONE');
/// runShell(shell, `cd worktree && chromapm allow --yes && inner-tool`);
/// expect(output).toContain('@@TOOL:inner');
/// ```
#[test]
fn forbid_in_a_worktree_wins_over_rules_three_and_four() {
    let fixture = repo_fixture("scripts\n", true);
    let rule_three: PathBuf = fixture.project.join(".claude/worktrees/forbid-three");
    add_worktree(&fixture, &rule_three, "forbid-three");
    write_worktree_list(&rule_three, "scripts\n");
    make_tool(&rule_three, "scripts", "worktree-tool", "@@TOOL:wt");
    let rule_four: PathBuf = fixture.project.join(".claude/worktrees/forbid-four");
    add_worktree(&fixture, &rule_four, "forbid-four");
    write_worktree_list(&rule_four, "inner-scripts\n");
    make_tool(&rule_four, "inner-scripts", "inner-tool", "@@TOOL:inner");
    let binary: &str = env!("CARGO_BIN_EXE_chromapm");
    for shell in SHELLS {
        let chromapm: String = shell_hooks::chromapm_invocation(shell);
        let absent_main: String = shell_hooks::absent_command(shell, "project-tool");
        let three_commands: String = format!(
            "{}\n{chromapm} forbid\n{absent_main}\n",
            cd_variable(shell, "WORKTREE")
        );
        let three_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &rule_three.display().to_string()),
                ("CHROMAPM", binary),
            ],
            "",
            &three_commands,
        );
        assert!(
            three_output.contains("@@GONE"),
            "{shell}: forbid in a rule 3 worktree did not stop the main checkout's folder:\n{three_output}"
        );
        let allow_commands: String = format!(
            "{}\n{chromapm} allow --yes\nworktree-tool\n",
            cd_variable(shell, "WORKTREE")
        );
        let allow_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &rule_three.display().to_string()),
                ("CHROMAPM", binary),
            ],
            "",
            &allow_commands,
        );
        assert!(
            allow_output.contains("@@TOOL:wt"),
            "{shell}: allow in the rule 3 worktree did not bring its own folder back:\n{allow_output}"
        );
        shell_hooks::remove_allowed_copy(&fixture.state, &rule_three);
        let four_commands: String = format!(
            "{}\n{chromapm} forbid\n{absent_main}\n",
            cd_variable(shell, "WORKTREE")
        );
        let four_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &rule_four.display().to_string()),
                ("CHROMAPM", binary),
            ],
            "",
            &four_commands,
        );
        assert!(
            four_output.contains("@@GONE"),
            "{shell}: forbid in a rule 4 worktree did not stop the main checkout's folder:\n{four_output}"
        );
        let four_allow_commands: String = format!(
            "{}\n{chromapm} allow --yes\ninner-tool\n",
            cd_variable(shell, "WORKTREE")
        );
        let four_allow_output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &rule_four.display().to_string()),
                ("CHROMAPM", binary),
            ],
            "",
            &four_allow_commands,
        );
        assert!(
            four_allow_output.contains("@@TOOL:inner"),
            "{shell}: allow in the rule 4 worktree did not bring its own folder back:\n{four_allow_output}"
        );
        shell_hooks::remove_allowed_copy(&fixture.state, &rule_four);
    }
}

/// What:
/// `chromapm allow` undoes `chromapm forbid` in a worktree that has no folders list of its own,
/// and `forbid` says what it did there.
/// Why:
/// Such a worktree uses its main checkout's folders,
/// so there is no list that could be allowed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runIn(worktree, 'forbid; project-tool')).toContain('gone');
/// expect(runIn(worktree, 'allow; project-tool')).toContain('@@TOOL:project');
/// ```
#[test]
fn allow_undoes_a_forbid_in_a_worktree_without_a_list() {
    let fixture = repo_fixture("scripts\n", true);
    let bare: PathBuf = fixture.project.join(".claude/worktrees/forbid-bare");
    add_worktree(&fixture, &bare, "forbid-bare");
    let binary: &str = env!("CARGO_BIN_EXE_chromapm");
    for shell in SHELLS {
        let chromapm: String = shell_hooks::chromapm_invocation(shell);
        let absent: String = shell_hooks::absent_command(shell, "project-tool");
        let output: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &bare.display().to_string()),
                ("CHROMAPM", binary),
            ],
            "",
            &format!(
                "{}\n{chromapm} forbid\n{absent}\n{chromapm} allow\nproject-tool\n",
                cd_variable(shell, "WORKTREE")
            ),
        );
        assert!(
            output.contains("neither its own nor those of its main checkout"),
            "{shell}: forbid did not say what it ended:\n{output}"
        );
        assert!(
            output.contains("@@GONE"),
            "{shell}: forbid did not end the main checkout's folders:\n{output}"
        );
        assert!(
            output.contains("@@TOOL:project"),
            "{shell}: allow did not bring the main checkout's folders back:\n{output}"
        );
        let in_the_main_checkout: String = shell_hooks::run_shell(
            &fixture,
            shell,
            &[
                ("WORKTREE", &bare.display().to_string()),
                ("CHROMAPM", binary),
            ],
            "",
            &format!(
                "{}\n{chromapm} forbid\ncd ../../..\nproject-tool\n",
                cd_variable(shell, "WORKTREE")
            ),
        );
        assert!(
            in_the_main_checkout.contains("@@TOOL:project"),
            "{shell}: forbid in the worktree reached the main checkout:\n{in_the_main_checkout}"
        );
    }
}

/// What:
/// `chromapm doctor` says which rule holds where one stands.
/// Why:
/// A person in a worktree needs to know why its folders are or are not on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(doctorIn(rule2Worktree).stdout).toContain('rule 2');
/// expect(doctorIn(rule3Worktree).stdout).toContain('rule 3');
/// expect(doctorIn(rule4Worktree).stdout).toContain('rule 4');
/// expect(doctorIn(rule5Worktree).stdout).toContain('rule 5');
/// ```
#[test]
fn doctor_says_which_rule_holds_where_one_stands() {
    let fixture = repo_fixture("scripts\n", true);
    let own: PathBuf = fixture.project.join(".claude/worktrees/doctor-two");
    add_worktree(&fixture, &own, "doctor-two");
    write_worktree_list(&own, "inner-scripts\n");
    shell_hooks::write_allowed_copy(&fixture.state, &own);
    let same: PathBuf = fixture.project.join(".claude/worktrees/doctor-three");
    add_worktree(&fixture, &same, "doctor-three");
    write_worktree_list(&same, "scripts\n");
    let fallback: PathBuf = fixture.project.join(".claude/worktrees/doctor-four");
    add_worktree(&fixture, &fallback, "doctor-four");
    write_worktree_list(&fallback, "inner-scripts\n");
    let run_doctor = |directory: &Path| -> String {
        let answer: Output = Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .arg("doctor")
            .current_dir(directory)
            .env_clear()
            .env("HOME", &fixture.home)
            .env("XDG_STATE_HOME", &fixture.state)
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("run chromapm doctor");
        return format!(
            "{}{}",
            String::from_utf8_lossy(&answer.stdout),
            String::from_utf8_lossy(&answer.stderr)
        );
    };
    let main_text: String = run_doctor(&fixture.project);
    assert!(
        main_text.contains("this checkout's folders list is allowed on this computer"),
        "doctor in the allowed main checkout did not name rule 2:\n{main_text}"
    );
    let own_text: String = run_doctor(&own);
    assert!(
        own_text.contains("this checkout's folders list is allowed on this computer"),
        "doctor in a rule 2 worktree did not name rule 2:\n{own_text}"
    );
    let same_text: String = run_doctor(&same);
    assert!(
        same_text.contains("matches the allowed list of the main checkout"),
        "doctor in a rule 3 worktree did not name rule 3:\n{same_text}"
    );
    let fallback_text: String = run_doctor(&fallback);
    assert!(
        fallback_text.contains("uses the allowed folders of the main checkout"),
        "doctor in a rule 4 worktree did not name rule 4:\n{fallback_text}"
    );
    shell_hooks::remove_allowed_copy(&fixture.state, &fixture.project);
    let five_text: String = run_doctor(&fallback);
    assert!(
        five_text.contains("this checkout's folders list is not allowed on this computer"),
        "doctor in a worktree whose main checkout is not allowed did not name rule 5:\n{five_text}"
    );
}
