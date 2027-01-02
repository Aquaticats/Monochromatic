//! What:
//!     Compares the Rust bringing back of `--pull` files with today's TypeScript functions on the same guest paths,
//!     the same stand-in reader answers and the same host folders,
//!     including hostile names.
//! Why:
//!     A named file must arrive with the same bytes,
//!     name and refusal as today,
//!     and a broken transfer must leave no half file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture.bring-back-results.ts drives resultTargetsForOs and bringBackRunCommitResults
//! // with a made-up reader; the Rust side calls the same-shaped functions here.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only on Unix.
// Why:      the comparison uses Node, a symbolic link and permission bits.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the functions under test.
use monochromatic_mvm::bringing_back_what_a_command_left::files_a_command_left::{
    GUEST_CHECKOUT_DIR,
    GuestPathStyle,
    ResultFailure,
    ResultTarget,
    bring_back_results,
    exit_status_with_what_came_back,
    refuse_folder_target,
    result_targets,
};
/// Import the JSON type both drivers exchange.
use serde_json::Value;
/// Import the sorted sets and maps the comparison reads.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the filesystem calls that set up and read the host folders.
use std::fs;
/// Import Unix permission bits for the mode and read-only cases.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// Import the path types both programs work in.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder that starts Node on today's functions.
use std::process::Command;
/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// One stand-in guest file:
/// its bytes,
/// or the reason the reader refuses it.
enum GuestAnswer {
    /// Bytes the reader gives back.
    Bytes(Vec<u8>),
    /// Reason text the reader fails with,
    /// as today's caught `Error.message`.
    Refused(String),
}

/// The one input both sides run:
/// guest paths,
/// style,
/// answers and command status.
struct Case {
    /// Paths the caller named with `--pull`.
    guest_paths: Vec<String>,
    /// Path style of the guest.
    style: GuestPathStyle,
    /// Style word the TypeScript driver reads.
    style_word: &'static str,
    /// Answers by resolved guest path,
    /// the path today's joining builds.
    guest_files: BTreeMap<String, GuestAnswer>,
    /// Status the guest command ended with.
    command_exit_code: i32,
}

/// Build one JSON object from its field pairs.
fn object_of(fields: Vec<(&str, Value)>) -> Value {
    let mut map: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, value) in fields {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Build one JSON array from borrowed strings.
fn strings_value(words: &[String]) -> Value {
    let mut rows: Vec<Value> = Vec::new();
    for word in words {
        rows.push(Value::from(word.clone()));
    }
    return Value::Array(rows);
}

/// Build the case's JSON input for today's driver.
fn today_input(case: &Case) -> Value {
    // What: the guest map with each answer in the fixture's shape.
    // Why:  both readers must fail or give bytes on the same words.
    let mut guest_files: serde_json::Map<String, Value> = serde_json::Map::new();
    for (path, answer) in &case.guest_files {
        let word: Value = match answer {
            GuestAnswer::Bytes(bytes) => {
                Value::from(String::from_utf8(bytes.clone()).expect("stand-in bytes are text"))
            }
            GuestAnswer::Refused(reason) => object_of(vec![("error", Value::from(reason.clone()))]),
        };
        guest_files.insert(path.clone(), word);
    }
    return object_of(vec![
        ("commandExitCode", Value::from(case.command_exit_code)),
        ("guestFiles", Value::Object(guest_files)),
        ("machineName", Value::from("stand-in-machine")),
        ("style", Value::from(case.style_word)),
        ("targetsFromGuestPaths", strings_value(&case.guest_paths)),
    ]);
}

/// Run today's functions through the stand-in driver in `folder`.
fn run_today(
    case: &Case,
    folder: &Path,
) -> Value {
    let input_path: PathBuf = folder.join("driver-input.json");
    fs::write(input_path.as_path(), today_input(case).to_string())
        .expect("the driver input must be writable");
    let view_path: PathBuf = folder.join("view");
    fs::create_dir_all(view_path.as_path()).expect("the view folder must be creatable");
    let fixture: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR",)).join("tests/fixture.bring-back-results.ts");
    let output = Command::new("node")
        .arg(fixture.as_os_str())
        .arg(input_path.as_os_str())
        .arg(view_path.as_os_str())
        .output()
        .expect("Node must start to run today's functions");
    assert!(
        output.status.success(),
        "today's driver must end 0: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let text: String = String::from_utf8(output.stdout).expect("the driver prints UTF-8 JSON");
    return serde_json::from_str(text.trim()).expect("the driver prints one JSON line");
}

/// Run the Rust functions on the case in `folder`,
/// answering like today's driver.
fn run_rust(
    case: &Case,
    folder: &Path,
) -> Value {
    let view_path: PathBuf = folder.join("view");
    fs::create_dir_all(view_path.as_path()).expect("the view folder must be creatable");
    let targets_answer = result_targets(case.guest_paths.as_slice(), case.style);
    let refusal: Option<String> = match &targets_answer {
        Err(reason) => Some(reason.clone()),
        Ok(_targets) => Option::None,
    };
    let mut failures: Vec<ResultFailure> = Vec::new();
    if let Ok(targets) = targets_answer {
        let mut read_file = |resolved: &str| -> Result<Vec<u8>, String> {
            return match case.guest_files.get(resolved) {
                Some(GuestAnswer::Bytes(bytes)) => Ok(bytes.clone()),
                Some(GuestAnswer::Refused(reason)) => Err(reason.clone()),
                Option::None => Err(format!("stand-in has no guest file {resolved}")),
            };
        };
        failures = bring_back_results(
            view_path.as_path(),
            targets.as_slice(),
            GUEST_CHECKOUT_DIR,
            case.style,
            &mut read_file,
        );
    }
    let mut lines: Vec<String> = Vec::new();
    let exit_code: i32 = {
        let mut speak = |line: &str| {
            lines.push(line.to_owned());
        };
        exit_status_with_what_came_back(case.command_exit_code, failures.as_slice(), &mut speak)
    };
    let targets_json: Value = match result_targets(case.guest_paths.as_slice(), case.style) {
        Ok(found) => {
            let mut rows: Vec<Value> = Vec::new();
            for target in found {
                rows.push(object_of(vec![
                    ("guestPath", Value::from(target.guest_path)),
                    ("hostPath", Value::from(target.host_name)),
                ]));
            }
            Value::Array(rows)
        }
        Err(_reason) => Value::Null,
    };
    let mut failure_rows: Vec<Value> = Vec::new();
    for failure in &failures {
        failure_rows.push(object_of(vec![
            ("guestPath", Value::from(failure.guest_path.clone())),
            ("reason", Value::from(failure.reason.clone())),
        ]));
    }
    return object_of(vec![
        ("exitCode", Value::from(exit_code)),
        ("failures", Value::Array(failure_rows)),
        ("lines", strings_value(&lines)),
        ("refusal", refusal.map_or(Value::Null, Value::from)),
        ("targets", targets_json),
    ]);
}

/// List one view folder as relative names with bytes,
/// kinds and modes.
fn tree_listing(
    root: &Path,
    folder: &Path,
    rows: &mut BTreeSet<String>,
) {
    let mut names: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(folder).expect("the view folder must read") {
        names.push(entry.expect("each entry must read").path());
    }
    names.sort();
    for path in names {
        let relative: PathBuf = path
            .strip_prefix(root)
            .expect("each path stands under the view")
            .to_path_buf();
        let shown: String = relative.to_string_lossy().into_owned();
        let metadata = fs::symlink_metadata(path.as_path()).expect("each entry must stat");
        let kind = metadata.file_type();
        if kind.is_symlink() {
            rows.insert(format!(
                "{shown} link->{}",
                fs::read_link(path.as_path())
                    .expect("the link must read")
                    .to_string_lossy()
            ));
        } else if kind.is_dir() {
            rows.insert(format!("{shown} dir"));
            tree_listing(root, path.as_path(), rows);
        } else {
            rows.insert(format!(
                "{shown} mode-{:o} {}",
                metadata.permissions().mode() & 0o777,
                String::from_utf8_lossy(&fs::read(path.as_path()).expect("the file must read"))
            ));
        }
    }
}

/// The tree a run left in `folder/view`.
fn tree_of(folder: &Path) -> BTreeSet<String> {
    let mut rows: BTreeSet<String> = BTreeSet::new();
    tree_listing(
        folder.join("view").as_path(),
        folder.join("view").as_path(),
        &mut rows,
    );
    return rows;
}

/// Make the two case folders and run a setup hook in each view.
fn case_folders(setup: &dyn Fn(&Path)) -> (TempDir, TempDir) {
    let today_root: TempDir = Builder::new()
        .prefix("mvm-left-today-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR",))
        .expect("today's folder must be creatable");
    let rust_root: TempDir = Builder::new()
        .prefix("mvm-left-rust-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR",))
        .expect("the Rust folder must be creatable");
    let _ = setup;
    return (today_root, rust_root);
}

/// Run one case on both sides and compare targets,
/// failures,
/// lines,
/// status and trees.
///
/// The setup hook runs inside each side's `view` folder after creation.
fn compare_case(
    case: &Case,
    setup: &dyn Fn(&Path),
) -> (Value, Value, BTreeSet<String>, BTreeSet<String>) {
    let (today_root, rust_root) = case_folders(setup);
    fs::create_dir_all(today_root.path().join("view")).expect("today's view must be creatable");
    fs::create_dir_all(rust_root.path().join("view")).expect("the Rust view must be creatable");
    setup(today_root.path().join("view").as_path());
    setup(rust_root.path().join("view").as_path());
    let today: Value = run_today(case, today_root.path());
    let rust: Value = run_rust(case, rust_root.path());
    let today_tree: BTreeSet<String> = tree_of(today_root.path());
    let rust_tree: BTreeSet<String> = tree_of(rust_root.path());
    // What: write rights restored on both views.
    // Why:  a read-only view would leak its disposable folder on removal.
    for root in [today_root.path(), rust_root.path()] {
        let _ = fs::set_permissions(
            root.join("view").as_path(),
            fs::Permissions::from_mode(0o755),
        );
    }
    return (today, rust, today_tree, rust_tree);
}

/// Assert the two drivers agree on everything the case compares.
fn assert_agree(
    today: &Value,
    rust: &Value,
    today_tree: &BTreeSet<String>,
    rust_tree: &BTreeSet<String>,
) {
    assert_eq!(today["targets"], rust["targets"], "targets differ");
    assert_eq!(today["refusal"], rust["refusal"], "refusals differ");
    assert_eq!(today["failures"], rust["failures"], "failures differ");
    assert_eq!(today["lines"], rust["lines"], "spoken lines differ");
    assert_eq!(today["exitCode"], rust["exitCode"], "exit statuses differ");
    assert_eq!(today_tree, rust_tree, "host trees differ");
}

/// Resolved guest paths for the posix cases,
/// spelled out per case.
fn posix_case(
    guest_paths: Vec<String>,
    guest_files: BTreeMap<String, GuestAnswer>,
    command_exit_code: i32,
) -> Case {
    return Case {
        guest_paths,
        style: GuestPathStyle::Posix,
        style_word: "posix",
        guest_files,
        command_exit_code,
    };
}

/// Bytes for one stand-in guest file from its text.
fn bytes_of(text: &str) -> GuestAnswer {
    return GuestAnswer::Bytes(text.as_bytes().to_vec());
}

/// Several files come back,
/// including a traversal and an absolute guest path.
#[test]
fn several_files_come_back_with_todays_names_and_bytes() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/log.txt"),
        bytes_of("the log\n"),
    );
    files.insert("/root/report.json".to_owned(), bytes_of("{\"ok\":true}\n"));
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/../escape.txt"),
        bytes_of("escaped name, host basename\n"),
    );
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/sub/deep.txt"),
        bytes_of("deep\n"),
    );
    let case: Case = posix_case(
        vec![
            "log.txt".to_owned(),
            "/root/report.json".to_owned(),
            "../escape.txt".to_owned(),
            "sub/deep.txt".to_owned(),
        ],
        files,
        0,
    );
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
    assert_agree(&today, &rust, &today_tree, &rust_tree);
    assert_eq!(rust["exitCode"], Value::from(0));
}

/// One missing file among several:
/// the others still arrive,
/// status becomes 1.
#[test]
fn one_missing_file_keeps_the_others_and_turns_status_to_one() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(format!("{GUEST_CHECKOUT_DIR}/one.txt"), bytes_of("one\n"));
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/gone.txt"),
        GuestAnswer::Refused("stand-in: no such guest file".to_owned()),
    );
    files.insert(format!("{GUEST_CHECKOUT_DIR}/two.txt"), bytes_of("two\n"));
    let case: Case = posix_case(
        vec![
            "one.txt".to_owned(),
            "gone.txt".to_owned(),
            "two.txt".to_owned(),
        ],
        files,
        0,
    );
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
    assert_agree(&today, &rust, &today_tree, &rust_tree);
    assert_eq!(rust["exitCode"], Value::from(1));
    assert_eq!(
        rust["lines"],
        strings_value(&["could not bring back gone.txt: stand-in: no such guest file".to_owned()])
    );
}

/// A nonzero command status stays when a file is missing,
/// and the line is still spoken.
#[test]
fn nonzero_command_status_stays_when_a_file_is_missing() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/gone.txt"),
        GuestAnswer::Refused("stand-in: no such guest file".to_owned()),
    );
    let case: Case = posix_case(vec!["gone.txt".to_owned()], files, 7);
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
    assert_agree(&today, &rust, &today_tree, &rust_tree);
    assert_eq!(rust["exitCode"], Value::from(7));
}

/// A guest path holding a newline arrives under that same host name on both sides.
#[test]
fn a_name_with_a_newline_keeps_its_name() {
    let named: String = "a.txt\nb.txt".to_owned();
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/{named}"),
        bytes_of("newline\n"),
    );
    let case: Case = posix_case(vec![named], files, 0);
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
    assert_agree(&today, &rust, &today_tree, &rust_tree);
}

/// Windows guest paths map by both separators and resolve as today's code resolves them.
#[test]
fn windows_paths_map_and_resolve_like_todays() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert("C:\\Temp\\out.txt".to_owned(), bytes_of("win abs\n"));
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}\\rel\\file.txt"),
        bytes_of("win rel\n"),
    );
    files.insert("C:/fwd/z.txt".to_owned(), bytes_of("win fwd\n"));
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}\\plain.txt"),
        bytes_of("win plain\n"),
    );
    let case: Case = Case {
        guest_paths: vec![
            "C:\\Temp\\out.txt".to_owned(),
            "rel\\file.txt".to_owned(),
            "C:/fwd/z.txt".to_owned(),
            "plain.txt".to_owned(),
        ],
        style: GuestPathStyle::Windows,
        style_word: "windows",
        guest_files: files,
        command_exit_code: 0,
    };
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
    assert_agree(&today, &rust, &today_tree, &rust_tree);
}

/// Paths naming no file are refused with today's sentence on both sides.
#[test]
fn paths_naming_no_file_are_refused_with_todays_sentence() {
    let posix_refused: [&str; 7] = ["", ".", "..", "/root/out/", "a/..", "a/.", "/"];
    for refused in posix_refused {
        let case: Case = posix_case(vec![refused.to_owned()], BTreeMap::new(), 0);
        let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
        assert_agree(&today, &rust, &today_tree, &rust_tree);
        assert_eq!(
            rust["refusal"],
            Value::from(format!(
                "run-commit --pull needs a file path, and '{refused}' names no file"
            ))
        );
    }
    let windows_refused: [&str; 2] = ["a\\", "C:\\"];
    for refused in windows_refused {
        let case: Case = Case {
            guest_paths: vec![refused.to_owned()],
            style: GuestPathStyle::Windows,
            style_word: "windows",
            guest_files: BTreeMap::new(),
            command_exit_code: 0,
        };
        let (today, rust, today_tree, rust_tree) = compare_case(&case, &|_view| {});
        assert_agree(&today, &rust, &today_tree, &rust_tree);
        assert_eq!(
            rust["refusal"],
            Value::from(format!(
                "run-commit --pull needs a file path, and '{refused}' names no file"
            ))
        );
    }
}

/// A folder standing at the host target fails on both sides and stays a folder.
///
/// Today's reason is Node's `EISDIR` sentence;
/// the Rust reason is this crate's own folder sentence,
/// so only the guest path,
/// status and tree are compared here.
#[test]
fn a_folder_at_the_target_fails_and_stands() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(format!("{GUEST_CHECKOUT_DIR}/adir"), bytes_of("bytes\n"));
    let case: Case = posix_case(vec!["adir".to_owned()], files, 0);
    let make_folder = |view: &Path| {
        fs::create_dir_all(view.join("adir")).expect("the folder target must be creatable");
    };
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &make_folder);
    assert_eq!(
        today["failures"][0]["guestPath"],
        rust["failures"][0]["guestPath"]
    );
    assert_eq!(today["exitCode"], rust["exitCode"]);
    assert_eq!(today_tree, rust_tree);
    let reason: String = rust["failures"][0]["reason"]
        .as_str()
        .expect("the Rust failure gives a reason")
        .to_owned();
    assert!(
        reason.contains("is a folder"),
        "the Rust refusal names the folder: {reason}"
    );
}

/// The check a later run calls before it starts refuses a folder target first.
#[test]
fn the_before_the_run_check_refuses_a_folder_target() {
    let root: TempDir = Builder::new()
        .prefix("mvm-left-check-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR",))
        .expect("the check folder must be creatable");
    fs::create_dir_all(root.path().join("adir")).expect("the folder must be creatable");
    let targets: Vec<ResultTarget> = result_targets(
        &["adir".to_owned(), "plain.txt".to_owned()],
        GuestPathStyle::Posix,
    )
    .expect("both names are files");
    let refused: Result<(), String> = refuse_folder_target(root.path(), targets.as_slice());
    assert_eq!(
        refused,
        Err("run-commit --pull needs a file path, and 'adir' is a folder".to_owned())
    );
    let plain_only: Vec<ResultTarget> =
        result_targets(&["plain.txt".to_owned()], GuestPathStyle::Posix)
            .expect("the name is a file");
    assert_eq!(
        refuse_folder_target(root.path(), plain_only.as_slice()),
        Ok(())
    );
}

/// A symbolic link at the host target:
/// today follows it,
/// the Rust piece refuses it.
///
/// Measured on today's functions (probe in the run report):
/// today's `writeFile` overwrites the link's victim and reports no failure.
/// The Rust piece must not write through a link,
/// so this case asserts the deliberate divergence instead of agreement.
#[test]
fn a_symbolic_link_at_the_target_is_refused_not_followed() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/link.txt"),
        bytes_of("pulled\n"),
    );
    let case: Case = posix_case(vec!["link.txt".to_owned()], files, 0);
    let make_link = |view: &Path| {
        fs::write(view.join("victim.txt"), "VICTIM").expect("the victim must be writable");
        symlink(
            view.join("victim.txt").as_path(),
            view.join("link.txt").as_path(),
        )
        .expect("the link must be creatable");
    };
    let (today, rust, _today_tree, rust_tree) = compare_case(&case, &make_link);
    assert_eq!(
        today["failures"],
        Value::Array(Vec::new()),
        "today follows the link"
    );
    assert_eq!(rust["failures"][0]["guestPath"], Value::from("link.txt"));
    assert_eq!(rust["exitCode"], Value::from(1));
    assert!(
        rust_tree.iter().any(|row| {
            return row.starts_with("victim.txt mode-") && row.ends_with("VICTIM");
        }),
        "the victim keeps its bytes: {rust_tree:?}"
    );
}

/// A folder without the right to write refuses a fresh target on both sides,
/// and leaves neither a half file nor a temporary file behind.
#[test]
fn an_unwritable_folder_never_leaves_half_a_file() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(
        format!("{GUEST_CHECKOUT_DIR}/report.txt"),
        bytes_of("new bytes\n"),
    );
    let case: Case = posix_case(vec!["report.txt".to_owned()], files, 0);
    let make_readonly = |view: &Path| {
        fs::set_permissions(view, fs::Permissions::from_mode(0o555))
            .expect("the folder must be chmoddable");
    };
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &make_readonly);
    assert_eq!(today["exitCode"], rust["exitCode"]);
    if rust["exitCode"] == 1 {
        assert_eq!(today_tree, rust_tree);
        assert!(
            rust_tree.iter().all(|row| {
                return !row.contains("new bytes");
            }),
            "no half file stands: {rust_tree:?}"
        );
        assert!(
            rust_tree.iter().all(|row| {
                return !row.contains("mvm-pull");
            }),
            "no temporary file stands: {rust_tree:?}"
        );
    }
}

/// An existing file keeps its permission bits when the pulled bytes replace it.
#[test]
fn an_existing_file_keeps_its_mode() {
    let mut files: BTreeMap<String, GuestAnswer> = BTreeMap::new();
    files.insert(format!("{GUEST_CHECKOUT_DIR}/mode.txt"), bytes_of("new\n"));
    let case: Case = posix_case(vec!["mode.txt".to_owned()], files, 0);
    let make_mode = |view: &Path| {
        fs::write(view.join("mode.txt"), "old\n").expect("the old file must be writable");
        fs::set_permissions(
            view.join("mode.txt").as_path(),
            fs::Permissions::from_mode(0o600),
        )
        .expect("the mode must be settable");
    };
    let (today, rust, today_tree, rust_tree) = compare_case(&case, &make_mode);
    assert_agree(&today, &rust, &today_tree, &rust_tree);
}

/// Two guest paths with one host name:
/// the later one wins,
/// in order,
/// on the Rust side.
#[test]
fn duplicate_host_names_last_one_wins_in_order() {
    let root: TempDir = Builder::new()
        .prefix("mvm-left-dup-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR",))
        .expect("the duplicate folder must be creatable");
    let targets: Vec<ResultTarget> = result_targets(
        &["a/x.txt".to_owned(), "b/x.txt".to_owned()],
        GuestPathStyle::Posix,
    )
    .expect("both names map to one host name");
    let answers: BTreeMap<String, Vec<u8>> = BTreeMap::from([
        (
            format!("{GUEST_CHECKOUT_DIR}/a/x.txt"),
            b"from a\n".to_vec(),
        ),
        (
            format!("{GUEST_CHECKOUT_DIR}/b/x.txt"),
            b"from b\n".to_vec(),
        ),
    ]);
    let mut read_file = |resolved: &str| -> Result<Vec<u8>, String> {
        return answers
            .get(resolved)
            .cloned()
            .ok_or_else(|| format!("stand-in has no guest file {resolved}"));
    };
    let failures: Vec<ResultFailure> = bring_back_results(
        root.path(),
        targets.as_slice(),
        GUEST_CHECKOUT_DIR,
        GuestPathStyle::Posix,
        &mut read_file,
    );
    assert_eq!(failures, Vec::new());
    assert_eq!(
        fs::read(root.path().join("x.txt")).expect("the host file must read"),
        b"from b\n".to_vec()
    );
    let mut leftovers: BTreeSet<String> = BTreeSet::new();
    tree_listing(root.path(), root.path(), &mut leftovers);
    assert_eq!(
        leftovers.len(),
        1,
        "no temporary file stands: {leftovers:?}"
    );
}
