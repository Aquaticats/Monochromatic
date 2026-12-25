//! The rule,
//! run over the table of cases in `cases.json`.

use super::*;

/// The paths of one case,
/// owned so that `Named` can borrow them.
fn entries(case: &serde_json::Value) -> Vec<(PathBuf, bool)> {
    let mut found: Vec<(PathBuf, bool)> = Vec::new();
    for entry in case["named"].as_array().expect("named is a list") {
        match entry["folder"].as_str() {
            Some(folder) => found.push((PathBuf::from(folder), true)),
            None => found.push((
                PathBuf::from(entry["file"].as_str().expect("a file or a folder")),
                false,
            )),
        }
    }
    return found;
}

#[test]
fn every_case_of_the_table_answers_as_written() {
    let table: serde_json::Value =
        serde_json::from_str(include_str!("cases.json")).expect("the table is JSON");
    let cases = table.as_array().expect("the table is a list");
    assert!(!cases.is_empty());
    let mut wrong: Vec<String> = Vec::new();
    for case in cases {
        let paths = entries(case);
        let named: Vec<Named> = paths
            .iter()
            .map(|(path, is_folder)| {
                return Named {
                    path,
                    is_folder: *is_folder,
                };
            })
            .collect();
        let mounts: Vec<PathBuf> = case["mounts"]
            .as_array()
            .expect("mounts is a list")
            .iter()
            .map(|point| return PathBuf::from(point.as_str().expect("a mount point is text")))
            .collect();
        let expected: Option<PathBuf> = case["opened"].as_str().map(PathBuf::from);
        let answered = common_folder(&named, &mounts);
        if answered != expected {
            wrong.push(format!("{}: {answered:?}, not {expected:?}", case["name"]));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_relative_path_with_nothing_in_common_names_no_folder() {
    let named = [
        Named {
            path: Path::new("one/a.flac"),
            is_folder: false,
        },
        Named {
            path: Path::new("two/b.flac"),
            is_folder: false,
        },
    ];
    assert_eq!(common_folder(&named, &[]), None);
}

#[cfg(unix)]
#[test]
fn names_that_are_not_text_are_compared_like_any_other() {
    use std::os::unix::ffi::OsStrExt;
    let folder = Path::new("/music").join(std::ffi::OsStr::from_bytes(b"\xff\xfe"));
    let first = folder.join("a.flac");
    let second = folder.join(std::ffi::OsStr::from_bytes(b"\xc3.flac"));
    let named = [
        Named {
            path: &first,
            is_folder: false,
        },
        Named {
            path: &second,
            is_folder: false,
        },
    ];
    assert_eq!(
        common_folder(&named, &[PathBuf::from("/")]),
        Some(folder.clone())
    );
}
