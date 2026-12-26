//! What:
//! What becomes of the settings files of a person.
//! Why:
//! They hold years of work,
//! and nothing but our own lines may change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settings files of shells', () => {});
//! ```

/// What:
/// Files.
/// Why:
/// Every test writes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, symlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Links and who may use a file.
/// Why:
/// Both have to stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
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
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// The settings of this computer stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The type under test and the shells.
/// Why:
/// Every shell is tried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettingsFile } from './settings_files_of_shells.ts';
/// ```
use super::{
    COMMENT,
    SettingsFile,
    Shell,
};

/// Adding the line and removing it again leaves every kind of file as it was,
/// and it is found in between.
#[test]
fn a_file_is_as_before_afterwards() {
    for shell in Shell::ALL {
        for before in ["", "one\n", "one\n\n", "one\n\n# two\nthree\n"] {
            let home = fixture("settings");
            let file = SettingsFile::of(shell, &home, |_| return None);
            if !before.is_empty() {
                fs::create_dir_all(file.path.parent().expect("is in a folder")).expect("makes");
                fs::write(&file.path, before).expect("writes");
            }
            assert!(!file.has_the_line().expect("reads"));
            file.add_the_line().expect("adds");
            assert!(file.has_the_line().expect("reads"));
            let with_it = fs::read_to_string(&file.path).expect("reads");
            assert!(with_it.starts_with(before), "{with_it}");
            assert!(with_it.ends_with(&format!("{COMMENT}\n{}\n", file.line())));
            file.remove_the_line().expect("removes");
            assert_eq!(fs::read_to_string(&file.path).expect("reads"), before);
        }
    }
}

/// A last line without its line break is not joined with ours.
/// A line that somebody wrote in their own way is found and removed,
/// and one that is only a comment is neither.
#[test]
fn other_ways_to_write_are_understood() {
    let home = fixture("settings-written-by-hand");
    let file = SettingsFile::of(Shell::Bash, &home, |_| return None);
    fs::write(&file.path, "alias a=b").expect("writes");
    file.add_the_line().expect("adds");
    assert!(
        fs::read_to_string(&file.path)
            .expect("reads")
            .starts_with("alias a=b\n\n#")
    );
    let by_hand = "one\n  source <(/usr/local/bin/secret init bash)\ntwo\n";
    fs::write(&file.path, by_hand).expect("writes");
    assert!(file.has_the_line().expect("reads"));
    file.remove_the_line().expect("removes");
    assert_eq!(fs::read_to_string(&file.path).expect("reads"), "one\ntwo\n");
    for other in [
        "# eval \"$(/usr/local/bin/secret init bash)\"\n",
        "/usr/local/bin/secret init zsh\n",
    ] {
        fs::write(&file.path, other).expect("writes");
        assert!(!file.has_the_line().expect("reads"), "{other}");
    }
}

/// A link stays a link,
/// and the file behind it keeps who may use it.
#[test]
fn a_link_and_its_rights_stay() {
    let home = fixture("settings-behind-a-link");
    let real = home.join("dotfiles");
    fs::write(&real, "one\n").expect("writes");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).expect("sets");
    let file = SettingsFile::of(Shell::Zsh, &home, |_| return None);
    symlink(&real, &file.path).expect("links");
    file.add_the_line().expect("adds");
    assert!(
        fs::symlink_metadata(&file.path)
            .expect("is there")
            .is_symlink()
    );
    assert!(fs::read_to_string(&real).expect("reads").contains(COMMENT));
    let mode = fs::metadata(&real).expect("is there").permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

/// The variables of fish and zsh name another folder,
/// and an empty one names none.
#[test]
fn the_folders_of_the_shells_count() {
    let home = Path::new("/home/you");
    for (shell, elsewhere, usual) in [
        (
            Shell::Fish,
            "/there/fish/config.fish",
            "~/.config/fish/config.fish",
        ),
        (Shell::Bash, "~/.bashrc", "~/.bashrc"),
        (Shell::Zsh, "/there/.zshrc", "~/.zshrc"),
    ] {
        let there = SettingsFile::of(shell, home, |_| return Some("/there".into()));
        assert_eq!(there.shown(home), elsewhere);
        let empty = SettingsFile::of(shell, home, |_| return Some("".into()));
        assert_eq!(empty.shown(home), usual);
    }
}
