//! What:
//! What becomes of the start files of a person.
//! Why:
//! They hold years of work,
//! and nothing but our own lines may change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settings files of shells', () => {});
//! ```

/// What:
/// Files and links.
/// Why:
/// Every test writes a start file or a link to one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Who may use a file and links on Unix.
/// Why:
/// Both have to stay as they are,
/// and Windows makes links only with special rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// What:
/// The type for a borrowed path.
/// Why:
/// Every test has a home folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// A folder for one test,
/// which is deleted when the test ends.
/// Why:
/// The settings of this computer stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use crate::a_folder_for_one_test::fixture;

/// What:
/// The type under test and the shells.
/// Why:
/// Every shell is tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_files_of_shells.ts';
/// ```
use super::SettingsFile;
use crate::a_tool_with_a_hook::Tool;
use crate::the_shells::Shell;

/// A tool of these tests.
fn demo_tool(shells: &[Shell]) -> Tool {
    return Tool::new(
        "demo",
        "# Loads the hook of demo. To change that, type: demo init",
        "demo init",
        shells,
    );
}

/// What:
/// A start file inside the folder of one test.
/// Why:
/// These tests are about the file's bytes,
/// and on Windows the real PowerShell profile lies outside every test folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileIn = (home: string, shell: Shell): SettingsFile => ({ shell, path: join(home, shell.name()) });
/// ```
fn file_in(
    home: &Path,
    shell: Shell,
) -> SettingsFile {
    return SettingsFile {
        shell,
        path: home.join(shell.name()),
    };
}

/// Adding the line and removing it again leaves every kind of file as it was.
#[test]
fn a_file_is_as_before_afterwards() {
    let shells = Shell::ALL;
    let tool = demo_tool(&shells);
    for shell in shells {
        for before in [
            "",
            "one\n",
            "one\n\n",
            "one\n\n# two\nthree\n",
            "the last line has no line break",
        ] {
            let home = fixture("settings");
            let file = file_in(&home, shell);
            if !before.is_empty() {
                fs::create_dir_all(file.path.parent().expect("is in a folder")).expect("makes");
                fs::write(&file.path, before).expect("writes");
            }
            assert!(!file.has_the_line(&tool).expect("reads"), "{shell:?}");
            file.add_the_line(&tool).expect("adds");
            assert!(file.has_the_line(&tool).expect("reads"));
            let once = fs::read(&file.path).expect("reads");
            let with_it = String::from_utf8(once).expect("is text");
            assert!(with_it.starts_with(before), "{shell:?}: {with_it:?}");
            assert!(
                with_it.contains(&format!("{}\n{}\n", tool.comment, file.line(&tool))),
                "{shell:?}: {with_it:?}"
            );
            file.add_the_line(&tool).expect("adds again");
            assert_eq!(
                fs::read(&file.path).expect("reads"),
                with_it.as_bytes(),
                "{shell:?}: adding twice changed the bytes"
            );
            file.remove_the_line(&tool).expect("removes");
            assert_eq!(
                fs::read(&file.path).expect("reads"),
                before.as_bytes(),
                "{shell:?}: after removing"
            );
        }
    }
}

/// The forms that the READMEs of our tools show count as the line already being there.
#[test]
fn lines_written_by_hand_count_as_there() {
    for (tool, lines) in [
        (
            Tool::new(
                "before-enter",
                "# before-enter",
                "before-enter init",
                &[Shell::Fish, Shell::Bash, Shell::Zsh],
            ),
            vec![
                (Shell::Bash, "eval \"$(before-enter init bash)\""),
                (Shell::Zsh, "eval \"$(before-enter init zsh)\""),
                (Shell::Fish, "before-enter init fish | source"),
            ],
        ),
        (
            Tool::new(
                "async-prompt",
                "# async-prompt",
                "async-prompt init",
                &Shell::ALL,
            ),
            vec![
                (Shell::Bash, "eval \"$(async-prompt init bash)\""),
                (Shell::Zsh, "eval \"$(async-prompt init zsh)\""),
                (Shell::Fish, "async-prompt init fish | source"),
                (
                    Shell::Pwsh,
                    "Invoke-Expression (async-prompt init pwsh | Out-String)",
                ),
            ],
        ),
        (
            Tool::new("chromapm", "# chromapm", "chromapm init", &Shell::ALL),
            vec![
                (Shell::Bash, "eval \"$(chromapm init bash)\""),
                (Shell::Zsh, "eval \"$(chromapm init zsh)\""),
                (Shell::Fish, "chromapm init fish | source"),
                (
                    Shell::Pwsh,
                    "Invoke-Expression (chromapm init pwsh | Out-String)",
                ),
            ],
        ),
        (
            Tool::new(
                "folder-variables",
                "# folder-variables",
                "folder-variables init",
                &[Shell::Fish, Shell::Bash, Shell::Zsh],
            ),
            vec![
                (Shell::Bash, "eval \"$(folder-variables init bash)\""),
                (Shell::Zsh, "eval \"$(folder-variables init zsh)\""),
                (Shell::Fish, "folder-variables init fish | source"),
            ],
        ),
    ] {
        for (shell, line) in lines {
            let home = fixture("settings-written-by-hand");
            let file = file_in(&home, shell);
            fs::create_dir_all(file.path.parent().expect("is in a folder")).expect("makes");
            let before = format!("one\n{line}\ntwo\n");
            fs::write(&file.path, &before).expect("writes");
            assert!(file.has_the_line(&tool).expect("reads"), "{line}");
            file.add_the_line(&tool).expect("adds nothing");
            if tool.name == "before-enter" {
                let text = fs::read_to_string(&file.path).expect("reads");
                assert!(text.trim_end().ends_with(&file.line(&tool)), "{text}");
                assert_eq!(text.matches(&file.line(&tool)).count(), 1, "{text}");
            } else {
                assert_eq!(
                    fs::read_to_string(&file.path).expect("reads"),
                    before,
                    "{line}"
                );
            }
            file.remove_the_line(&tool).expect("removes");
            assert_eq!(
                fs::read_to_string(&file.path).expect("reads"),
                "one\ntwo\n",
                "{line}"
            );
        }
    }
}

/// What:
/// A line of an earlier command is replaced by the current line when the line is added,
/// and taken out when the line is removed.
/// Why:
/// An old command would fail after an update,
/// so its line must not stay beside the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = demo_tool(&[Shell::Bash]).replacingEarlierStartCommands(['demo hook']);
/// expect(addTheLine(tool, 'bash', 'one\neval "$(demo hook bash)"\ntwo\n')).toBe('one\ntwo\n# Loads...\n...');
/// ```
#[test]
fn an_earlier_command_line_is_replaced_and_removed() {
    let home = fixture("settings-earlier-command");
    let tool = demo_tool(&[Shell::Bash]).replacing_earlier_start_commands(&["demo hook"]);
    let file = SettingsFile::of(Shell::Bash, &home, |_| return None).expect("names the start file");
    fs::write(&file.path, "one\neval \"$(demo hook bash)\"\ntwo\n").expect("writes");
    assert!(!file.has_the_line(&tool).expect("reads"));
    assert!(file.has_any_line(&tool).expect("reads"));
    file.add_the_line(&tool).expect("adds");
    let added = fs::read_to_string(&file.path).expect("reads");
    assert!(!added.contains("demo hook"), "{added}");
    assert!(added.contains(&file.line(&tool)), "{added}");
    assert!(added.contains(&tool.comment), "{added}");
    file.remove_the_line(&tool).expect("removes");
    assert_eq!(fs::read_to_string(&file.path).expect("reads"), "one\ntwo\n");
}

/// What:
/// A before-enter line with the old command in the middle is replaced at the end.
/// Why:
/// The new line has to come after everything else that changes what Enter does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(file.addTheLine(beforeEnter)).toBe('one\ntwo\n# Checks...\nbefore-enter init bash\n');
/// ```
#[test]
fn an_old_before_enter_line_in_the_middle_ends_up_last() {
    let home = fixture("settings-before-enter-old-middle");
    let tool = Tool::new(
        "before-enter",
        "# Checks typed lines before they run. To change that, type: before-enter init",
        "before-enter init",
        &[Shell::Bash],
    )
    .replacing_earlier_start_commands(&["before-enter hook"]);
    let file = SettingsFile::of(Shell::Bash, &home, |_| return None).expect("names the start file");
    fs::write(&file.path, "one\neval \"$(before-enter hook bash)\"\ntwo\n").expect("writes");
    file.add_the_line(&tool).expect("adds");
    let text = fs::read_to_string(&file.path).expect("reads");
    assert!(!text.contains("before-enter hook"), "{text}");
    assert!(text.starts_with("one\ntwo\n"), "{text}");
    assert!(text.trim_end().ends_with(&file.line(&tool)), "{text}");
}

/// What:
/// A new line goes before a before-enter line even with the old command.
/// Why:
/// Before-enter has to stay behind every other hook after an update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(text.indexOf(other.comment)).toBeLessThan(text.indexOf('before-enter hook'));
/// ```
#[test]
fn a_new_line_goes_before_an_old_before_enter_line_in_the_middle() {
    let home = fixture("settings-before-enter-old-middle-other");
    let other = demo_tool(&[Shell::Bash]);
    let file = SettingsFile::of(Shell::Bash, &home, |_| return None).expect("names the start file");
    fs::write(&file.path, "one\neval \"$(before-enter hook bash)\"\ntwo\n").expect("writes");
    file.add_the_line(&other).expect("adds the other tool");
    let text = fs::read_to_string(&file.path).expect("reads");
    let other_at = text
        .find(&other.comment)
        .expect("the other comment is there");
    let old_at = text
        .find("before-enter hook")
        .expect("the old line is there");
    assert!(other_at < old_at, "{text}");
}

/// A comment that names the command is not our line,
/// and a line of the same tool for another shell is not either.
#[test]
fn comments_and_other_shells_do_not_count() {
    let home = fixture("settings-comments");
    let tool = demo_tool(&[Shell::Bash, Shell::Zsh]);
    let file = file_in(&home, Shell::Bash);
    for other in [
        "# eval \"$(demo init bash)\"\n",
        "eval \"$(demo init zsh)\"\n",
    ] {
        fs::write(&file.path, other).expect("writes");
        assert!(!file.has_the_line(&tool).expect("reads"), "{other}");
    }
}

/// What:
/// A link stays a link,
/// and the file behind it keeps who may use it.
/// Why:
/// A person keeps a start file in their own folder behind a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lstatSync(file.path).isSymbolicLink()).toBe(true);
/// ```
#[cfg(unix)]
#[test]
fn a_link_and_its_rights_stay() {
    let home = fixture("settings-behind-a-link");
    let real = home.join("dotfiles");
    fs::write(&real, "one\n").expect("writes");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).expect("sets");
    let tool = demo_tool(&[Shell::Zsh]);
    let file = file_in(&home, Shell::Zsh);
    symlink(&real, &file.path).expect("links");
    file.add_the_line(&tool).expect("adds");
    assert!(
        fs::symlink_metadata(&file.path)
            .expect("is there")
            .is_symlink()
    );
    assert!(
        fs::read_to_string(&real)
            .expect("reads")
            .contains(&tool.comment)
    );
    let mode = fs::metadata(&real).expect("is there").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    file.remove_the_line(&tool).expect("removes");
    assert_eq!(fs::read_to_string(&real).expect("reads"), "one\n");
}

/// A new line goes in front of before-enter,
/// so before-enter stays after everything that changes what Enter does.
#[test]
fn before_enter_stays_last() {
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        let home = fixture("settings-before-enter");
        let file = file_in(&home, shell);
        fs::create_dir_all(file.path.parent().expect("is in a folder")).expect("makes");
        let before_tool = Tool::new(
            "before-enter",
            "# Checks typed lines before they run. To change that, type: before-enter init",
            "before-enter init",
            &[shell],
        );
        let other = demo_tool(&[shell]);
        fs::write(&file.path, "one\n\n").expect("writes");
        file.add_the_line(&before_tool).expect("adds before-enter");
        let with_before_enter = fs::read_to_string(&file.path).expect("reads");
        file.add_the_line(&other).expect("adds the other tool");
        let text = fs::read_to_string(&file.path).expect("reads");
        let other_at = text
            .find(&format!("{}\n", other.comment))
            .expect("the other comment is there");
        let before_enter_at = text
            .find(&format!("{}\n", before_tool.comment))
            .expect("the before-enter comment is there");
        assert!(other_at < before_enter_at, "{shell:?}: {text}");
        assert!(
            text.trim_end().ends_with(&file.line(&before_tool)),
            "{text}"
        );
        file.remove_the_line(&other)
            .expect("removes the other tool");
        assert_eq!(
            fs::read_to_string(&file.path).expect("reads"),
            with_before_enter,
            "{shell:?}"
        );
        file.remove_the_line(&before_tool)
            .expect("removes before-enter");
        assert_eq!(
            fs::read_to_string(&file.path).expect("reads"),
            "one\n\n",
            "{shell:?}"
        );
    }
}

/// A file that cannot be written says why,
/// and the caller can go on with the other shells.
#[test]
fn a_file_that_cannot_be_written_is_an_error() {
    let home = fixture("settings-cannot-write");
    let tool = demo_tool(&Shell::ALL);
    let file = file_in(&home, Shell::Bash);
    fs::create_dir_all(&file.path).expect("makes a folder in the file's place");
    let problem = file
        .add_the_line(&tool)
        .expect_err("reads a folder as no file");
    assert!(
        problem.kind() == std::io::ErrorKind::IsADirectory
            || problem.kind() == std::io::ErrorKind::PermissionDenied,
        "{problem}"
    );
    assert!(
        file.has_the_line(&tool).is_err(),
        "reading the folder must fail too"
    );
    let _path: &Path = file.path.as_path();
}

/// What:
/// A line that a person put into a block of their own stays where it is,
/// the answer says so,
/// and the same line outside of the block goes.
/// Why:
/// bash and zsh refuse a file with an empty `if`,
/// and then nothing in it counts any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => file.removeTheLine(tool)).toThrow(/block/); expect(read(file.path)).toBe(withoutTheOther);
/// ```
#[test]
fn a_line_inside_of_a_block_stays_and_is_named() {
    for shell in [Shell::Bash, Shell::Zsh] {
        let tool = demo_tool(&[shell]);
        let home = fixture("settings-block");
        let file = file_in(&home, shell);
        let block: String = format!(
            "if [ -n \"$HOME\" ]; then\n    eval \"$(demo init {})\"\nfi\n",
            shell.name()
        );
        let alone: String = format!("eval \"$(demo init {})\"\n", shell.name());
        fs::write(&file.path, format!("{block}{alone}")).expect("writes");
        let problem = file.remove_the_line(&tool).expect_err("says that it stays");
        assert!(problem.to_string().contains("block"), "{problem}");
        assert_eq!(fs::read_to_string(&file.path).expect("reads"), block);
    }
}
