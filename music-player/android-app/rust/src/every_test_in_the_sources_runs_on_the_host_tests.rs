//! Checks that every test written in this crate's sources is one the host's test run runs.
//!
//! What:
//! The check reads the sources for functions marked `#[test]`,
//! asks the running test binary which tests it holds,
//! and fails for a name that stands in the sources more often than in the binary.
//! Why:
//! A module compiled for Android only takes its tests with it,
//! and `cargo nextest run` leaves them out without a word.
//! Tests of this crate sat like that unrun,
//! and one held a wrong behaviour in place.
//!
//! Limits:
//! a test a macro writes is not read,
//! and two tests of one name are told apart only by their number.

/// Import the folder and file reading functions.
use std::fs;
/// Import the path types for this crate's folder.
use std::path::{
    Path,
    PathBuf,
};
/// Import the type that starts a program,
/// here this test binary itself.
use std::process::Command;

/// The tests that are in the sources and do not run on the host,
/// each with its name and why that is right.
/// A test of the device alone belongs in the instrumented tests;
/// give a reason no host run could replace.
const NOT_RUN_ON_THE_HOST: &[(&str, &str)] = &[];

/// The names of the functions one source text marks as tests,
/// in the order they stand there.
fn test_functions(source: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut marked: bool = false;
    for line in source.lines() {
        let mut text: &str = line.trim();
        if let Some(rest) = text.strip_prefix("#[test]") {
            marked = true;
            text = rest.trim();
        }
        // Between the mark and the function only other attributes and comments may stand.
        if !marked || text.is_empty() || text.starts_with("//") || text.starts_with("#[") {
            continue;
        }
        marked = false;
        let Some((_, after)) = text.split_once("fn ") else {
            continue;
        };
        let name: String = after
            .chars()
            .take_while(|character| return character.is_alphanumeric() || *character == '_')
            .collect();
        names.push(name);
    }
    return names;
}

/// Every Rust file below a folder;
/// a list of folders still to read stands in for recursion.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = vec![folder.to_path_buf()];
    let mut files: Vec<PathBuf> = Vec::new();
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(&next).expect("a source folder") {
            let path: PathBuf = entry.expect("an entry of a source folder").path();
            if path.is_dir() {
                folders.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| return extension == "rs")
            {
                files.push(path);
            }
        }
    }
    return files;
}

/// The last part of every test name this test binary lists with these arguments.
fn listed_tests(arguments: &[&str]) -> Vec<String> {
    let binary: PathBuf = std::env::current_exe().expect("this test binary");
    let output = Command::new(binary)
        .args(["--list", "--format", "terse"])
        .args(arguments)
        .output()
        .expect("the test binary lists its tests");
    assert!(
        output.status.success(),
        "listing the tests failed: {output:?}"
    );
    return String::from_utf8(output.stdout)
        .expect("test names are text")
        .lines()
        .filter_map(|line| return line.strip_suffix(": test"))
        .filter_map(|path| return path.rsplit("::").next())
        .map(str::to_owned)
        .collect();
}

/// How often one name stands in a list.
fn count_of(
    names: &[String],
    wanted: &str,
) -> usize {
    return names.iter().filter(|name| return *name == wanted).count();
}

/// Every test in the sources is compiled for the host and not ignored,
/// or stands in the list with its reason.
#[test]
fn every_test_in_the_sources_runs_on_the_host() {
    let sources: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut written: Vec<String> = Vec::new();
    for file in rust_files(&sources) {
        written.extend(test_functions(
            &fs::read_to_string(&file).expect("readable source"),
        ));
    }
    let held: Vec<String> = listed_tests(&[]);
    let ignored: Vec<String> = listed_tests(&["--ignored"]);
    let own_name: &str = "every_test_in_the_sources_runs_on_the_host";
    assert_eq!(
        count_of(&written, own_name),
        1,
        "the search finds the tests in the sources"
    );
    assert_eq!(
        count_of(&held, own_name),
        1,
        "the listing names the tests of the binary"
    );
    let mut not_run: Vec<&str> = Vec::new();
    for name in &written {
        let run: usize = count_of(&held, name) - count_of(&ignored, name);
        if run < count_of(&written, name) && !not_run.contains(&name.as_str()) {
            not_run.push(name);
        }
    }
    let exempt: Vec<&str> = NOT_RUN_ON_THE_HOST
        .iter()
        .map(|(name, _reason)| return *name)
        .collect();
    for name in &exempt {
        assert!(
            not_run.contains(name),
            "{name} runs or is gone; take it out of NOT_RUN_ON_THE_HOST"
        );
    }
    not_run.retain(|name| return !exempt.contains(name));
    assert!(
        not_run.is_empty(),
        "these tests are written and never run on the host: {not_run:?}. \
         Compile their module under cfg(any(target_os = \"android\", test)), declare its file with mod, \
         or name each in NOT_RUN_ON_THE_HOST with its reason."
    );
}
