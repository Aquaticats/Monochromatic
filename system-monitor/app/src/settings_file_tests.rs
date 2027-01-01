//! What:
//!     The controls of `settings_file.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('SettingsFile', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './settings_file.ts';
/// ```
use super::*;
/// What:
///     A folder that is deleted at the end of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtemp } from 'node:fs/promises';
/// ```
use tempfile::TempDir;

/// A folder of its own for each test,
/// inside the folder that Cargo builds into.
fn folder() -> TempDir {
    return TempDir::new_in(concat!(env!("CARGO_MANIFEST_DIR"), "/target"))
        .expect("the build folder can be written to");
}

/// The file in a folder that is not there yet.
fn file_in(folder: &TempDir) -> (PathBuf, SettingsFile) {
    let path: PathBuf = folder.path().join("new/settings.jsonc");
    return (path.clone(), SettingsFile::new(Some(path)));
}

/// Settings with this span.
fn spanning(seconds: u32) -> Settings {
    return Settings {
        span: seconds,
        ..Settings::default()
    };
}

/// Writes a file as an editor does,
/// and makes sure that the time of its last change is another one.
fn write_by_hand(
    path: &Path,
    text: &str,
) {
    let before: Option<Stamp> = stamp_of(path);
    fs::write(path, text).expect("the file can be written");
    while stamp_of(path) == before {
        fs::write(path, text).expect("the file can be written");
    }
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_missing_file_changes_nothing_and_is_made_by_the_first_save() {
    let folder: TempDir = folder();
    let (path, mut file) = file_in(&folder);
    assert_eq!(file.look(), None);
    assert_eq!(file.problem(), None);
    assert!(!path.exists());

    file.save(&spanning(60));
    assert_eq!(file.problem(), None);
    let (_same, mut next) = file_in(&folder);
    assert_eq!(next.look(), Some(spanning(60)));
}

#[test]
fn its_own_saves_are_no_news() {
    let folder: TempDir = folder();
    let (_path, mut file) = file_in(&folder);
    file.save(&spanning(60));
    assert_eq!(file.look(), None);
}

#[test]
fn a_change_by_hand_is_news_once() {
    let folder: TempDir = folder();
    let (path, mut file) = file_in(&folder);
    file.save(&spanning(60));
    write_by_hand(&path, "{ \"span_seconds\": 120 }");
    assert_eq!(file.look(), Some(spanning(120)));
    assert_eq!(file.look(), None);
}

#[test]
fn a_file_with_a_mistake_is_never_written_over() {
    let folder: TempDir = folder();
    let (path, mut file) = file_in(&folder);
    file.save(&spanning(60));
    write_by_hand(&path, "{ \"span_seconds\": 5 } // not done yet");
    assert_eq!(file.look(), None);
    let problem: String = file.problem().expect("there is a mistake");
    assert!(problem.contains("changes are not saved until it is fixed"));
    assert!(problem.contains("settings.jsonc\nLine 1: "), "{problem}");

    file.save(&spanning(600));
    assert_eq!(
        fs::read_to_string(&path).expect("the file is there"),
        "{ \"span_seconds\": 5 } // not done yet"
    );

    write_by_hand(&path, "// done\n{ \"span_seconds\": 50 }");
    assert_eq!(file.look(), Some(spanning(50)));
    assert_eq!(file.problem(), None);
    file.save(&spanning(600));
    let text: String = fs::read_to_string(&path).expect("the file is there");
    assert_eq!(text, "// done\n{\n  \"span_seconds\": 600,\n}\n");
}

#[test]
fn a_deleted_file_changes_nothing_and_comes_back_with_the_next_save() {
    let folder: TempDir = folder();
    let (path, mut file) = file_in(&folder);
    file.save(&spanning(60));
    fs::remove_file(&path).expect("the file is there");
    assert_eq!(file.look(), None);
    file.save(&spanning(60));
    assert!(path.exists());
}

#[test]
fn a_link_stays_a_link_and_the_rights_stay_the_same() {
    let folder: TempDir = folder();
    let real: PathBuf = folder.path().join("real.jsonc");
    let link: PathBuf = folder.path().join("settings.jsonc");
    fs::write(&real, "").expect("the folder is there");
    fs::set_permissions(&real, Permissions::from_mode(0o640)).expect("the file is ours");
    std::os::unix::fs::symlink(&real, &link).expect("the folder is there");
    let mut file: SettingsFile = SettingsFile::new(Some(link.clone()));
    file.save(&spanning(60));
    assert!(link.is_symlink());
    let mode: u32 = fs::metadata(&real)
        .expect("the file is there")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o640);
    assert!(
        fs::read_to_string(&real)
            .expect("the file is there")
            .contains("\"span_seconds\": 60")
    );
}

#[test]
fn a_file_that_cannot_be_written_is_named() {
    let folder: TempDir = folder();
    // A file stands where the folder has to be, which stops even an administrator.
    fs::write(folder.path().join("new"), "").expect("the folder is there");
    let (_path, mut file) = file_in(&folder);
    file.save(&spanning(60));
    let problem: String = file.problem().expect("it cannot be written");
    assert!(
        problem.starts_with("The settings could not be saved.\n"),
        "{problem}"
    );
}

#[test]
fn without_a_home_folder_nothing_is_kept() {
    let mut file: SettingsFile = SettingsFile::new(None);
    assert_eq!(file.look(), None);
    file.save(&spanning(60));
    assert_eq!(file.problem(), None);
    assert_eq!(file.shown_path(), "");
}
