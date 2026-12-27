//! What:
//! End-to-end controls of the folders a checkout adds to `PATH`,
//! of the list `chromapm install` writes,
//! and of the records `chromapm allow` and `chromapm forbid` keep in the person's state folder.
//! Why:
//! The shell hooks are another package's work,
//! so this file holds the two files those hooks read:
//! the list under the checkout and the allowed list under the state folder.
//! Every control runs the built binary in a disposable home,
//! state folder and checkout,
//! so nothing reads or writes this account's own files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-folders-a-checkout-adds-to-path.test.ts
//! for (const control of controls) expect(control.run(fixture).status).toBe(control.expected)
//! ```

/// Imports the file-system functions the fixture writes with and the controls read back through.
use std::fs;
/// Imports the two path types:
/// `Path` is a borrowed path and `PathBuf` is an owned one.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Command` and `Output`,
/// the builder of the child process and the exit status and streams it left.
use std::process::{
    Command,
    Output,
};

/// Imports the SHA-256 helper the test uses to state the hash it expects in the state folder.
use chromapm::toolchain::hash::sha256_hex;
/// Imports the lock reader and writer,
/// so the fixture signs its lock the way the program signs one.
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
/// Imports the plan file name the root search reads.
use chromapm::toolchain::scope::PLAN_FILE_NAME;
/// Imports the scope kind a lock is parsed for.
use chromapm::toolchain::scope::ScopeKind;

/// What:
/// The list file's path relative to a checkout.
/// Why:
/// Every control names the same file,
/// and a second spelling in the test would hide a rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_RELATIVE_PATH = '.chromapm/environment.list'
/// ```
const LIST_RELATIVE_PATH: &str = ".chromapm/environment.list";

/// What:
/// The state file's path relative to `XDG_STATE_HOME`.
/// Why:
/// The hooks and `chromapm allow` read one file,
/// so the test names the exact spelling the README states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOWED_FILE_RELATIVE_PATH = 'monochromatic-dev/allowed-lists'
/// ```
const ALLOWED_FILE_RELATIVE_PATH: &str = "monochromatic-dev/allowed-lists";

/// What:
/// A throwaway tree a control runs in:
/// one temporary folder holding the home,
/// the state folder and the checkout.
/// Why:
/// The binary finds all three from the environment and the working directory,
/// so a disposable tree keeps every control off this account's real files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { directory: TempDir; root: string; home: string; state: string }
/// ```
struct Fixture {
    /// Keeps the disposable directory alive until the fixture drops.
    directory: tempfile::TempDir,
    /// The checkout the command runs in.
    root: PathBuf,
    /// The home folder handed to the command.
    home: PathBuf,
    /// The state folder handed to the command through `XDG_STATE_HOME`.
    state: PathBuf,
}

/// What:
/// Builds the fixture tree and writes the plan text it is given.
/// Why:
/// Every arm starts from a checkout with a plan,
/// a home and a state folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(plan: string): Fixture {
///   const directory = tempdir(); const root = join(directory, 'work'); const home = join(directory, 'home'); const state = join(directory, 'state')
///   mkdir(home); mkdir(state); mkdir(root); writeFile(join(root, 'chromapm.plan.jsonc'), plan)
///   return { directory, root, home, state }
/// }
/// ```
fn fixture(plan: &str) -> Fixture {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("fixture root");
    // What: the three folders the fixture owns are made before any command starts.
    // Why: a command that cannot find its home or checkout fails for a reason the test did not mean to test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['work', 'home', 'state']) mkdirSync(join(directory, name), { recursive: true })
    // ```
    let root: PathBuf = directory.path().join("work");
    let home: PathBuf = directory.path().join("home");
    let state: PathBuf = directory.path().join("state");
    for folder in [&root, &home, &state] {
        fs::create_dir_all(folder).expect("make a fixture folder");
    }
    fs::write(root.join(PLAN_FILE_NAME), plan).expect("write the plan");
    return Fixture {
        directory,
        root,
        home,
        state,
    };
}

/// What:
/// Runs the built binary in the fixture with the given arguments and standard input.
/// Why:
/// One runner keeps every arm's environment identical:
/// a cleared environment with only `HOME`,
/// `PATH` and `XDG_STATE_HOME` set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(fixture: Fixture, args: string[], input: string): Output {
///   return spawnSync(binary, args, { cwd: fixture.root, input, env: { HOME: fixture.home, PATH: fixture.home, XDG_STATE_HOME: fixture.state } })
/// }
/// ```
fn run(
    fixture: &Fixture,
    args: &[&str],
    input: &str,
) -> Output {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .env("HOME", &fixture.home)
        .env("PATH", &fixture.home)
        .env("XDG_STATE_HOME", &fixture.state)
        .current_dir(&fixture.root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start chromapm");
    // What: the child's standard input is written and closed before the wait below.
    // Why: a command that asks a question reads the answer and reaches its end only after the pipe closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin.write(input); child.stdin.end()
    // ```
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes()).expect("write the answer");
    }
    return child.wait_with_output().expect("wait for chromapm");
}

/// What:
/// The text a finished command printed on both streams,
/// for a failure message.
/// Why:
/// A failing assertion carries the command's own words,
/// so a red run names why it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function said(output: Output): string { return output.stdout.toString() + output.stderr.toString() }
/// ```
fn said(output: &Output) -> String {
    return format!(
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// The allowed-list record line for one checkout and list hash.
/// Why:
/// Both the install arm and the allow arm compare the state file against one exact spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLine(hash: string, checkout: string): string { return `${hash}\t${checkout}\n` }
/// ```
fn record_line(
    hash: &str,
    checkout: &Path,
) -> String {
    return format!("{hash}\t{}\n", checkout.display());
}

/// What:
/// The plan of a checkout with no tools and two folder entries,
/// one holding a whole-segment star.
/// Why:
/// It is the smallest shape the brief says a project without tools may have,
/// and it exercises both expansions.
const PLAN_WITH_FOLDERS: &str = r#"{
  "schemaVersion": 1,
  "environment": {
    "folders": ["scripts", "package/*/*/node_modules/.bin"],
  },
}
"#;

/// What:
/// `chromapm install` writes the one list of folders,
/// only when it changes,
/// and allows the list it wrote.
/// Why:
/// The list is what a shell reads line by line after `cd`,
/// and the record is what tells the hook that this
/// computer allowed it.
#[test]
fn install_writes_the_list_only_when_it_changes_and_allows_its_own_list() {
    let fixture = fixture(PLAN_WITH_FOLDERS);
    for folder in [
        "scripts",
        "package/alpha/one/node_modules/.bin",
        "package/beta/two/node_modules/.bin",
        "package/alpha/one/src",
    ] {
        fs::create_dir_all(fixture.root.join(folder)).expect("make a folder the plan names");
    }
    let plan_path = fixture.root.join(PLAN_FILE_NAME);
    let updated = run(&fixture, &["update"], "");
    assert!(updated.status.success(), "{}", said(&updated));
    let installed = run(&fixture, &["install"], "");
    assert!(installed.status.success(), "{}", said(&installed));
    let list_path = fixture.root.join(LIST_RELATIVE_PATH);
    let expected: String = "scripts\npackage/alpha/one/node_modules/.bin\npackage/beta/two/node_modules/.bin\n".to_string();
    let first = fs::read_to_string(&list_path).expect("the list is written");
    assert_eq!(first, expected, "{}", said(&installed));
    let hash: String = sha256_hex(first.as_bytes());
    let canonical_root: PathBuf = fs::canonicalize(&fixture.root).expect("the checkout exists");
    let allowed_path: PathBuf = fixture.state.join(ALLOWED_FILE_RELATIVE_PATH);
    let allowed = fs::read_to_string(&allowed_path).expect("install records the allowed list");
    assert_eq!(allowed, record_line(&hash, &canonical_root));
    // What: the inode of the list before the unchanged install runs again.
    // Why: an install that rewrites the same bytes would replace the file's inode, which is what the rule forbids.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inodeBefore = statSync(listPath).ino
    // ```
    let inode_before = std::os::unix::fs::MetadataExt::ino(
        &fs::metadata(&list_path).expect("the list exists"),
    );
    let repeated = run(&fixture, &["install"], "");
    assert!(repeated.status.success(), "{}", said(&repeated));
    let inode_after = std::os::unix::fs::MetadataExt::ino(
        &fs::metadata(&list_path).expect("the list exists"),
    );
    assert_eq!(inode_before, inode_after, "an unchanged list is not rewritten");
    fs::write(
        &plan_path,
        r#"{"schemaVersion":1,"environment":{"folders":["scripts","tools-bin","package/*/*/node_modules/.bin"]}}"#,
    )
    .expect("change the plan");
    fs::create_dir_all(fixture.root.join("tools-bin")).expect("make the added folder");
    let changed = run(&fixture, &["install"], "");
    assert!(changed.status.success(), "{}", said(&changed));
    let second = fs::read_to_string(&list_path).expect("the list is written");
    assert_eq!(
        second,
        "scripts\ntools-bin\npackage/alpha/one/node_modules/.bin\npackage/beta/two/node_modules/.bin\n"
    );
    let changed_inode = std::os::unix::fs::MetadataExt::ino(
        &fs::metadata(&list_path).expect("the list exists"),
    );
    assert_ne!(inode_before, changed_inode, "a changed list is replaced in one step");
    let new_hash: String = sha256_hex(second.as_bytes());
    let allowed_after = fs::read_to_string(&allowed_path).expect("the new list is allowed");
    assert_eq!(allowed_after, record_line(&new_hash, &canonical_root));
    let _keep: &tempfile::TempDir = &fixture.directory;
}

/// What:
/// A checkout whose plan declares a tool lists chromapm's own command folder first,
/// although the plan never names that folder.
/// Why:
/// The shell hook adds the list in order,
/// so the checkout's own installed commands must come before a folder
/// the plan names.
#[test]
fn install_lists_the_command_folder_of_chromapm_before_the_plans_folders() {
    let plan = r#"{
  "schemaVersion": 1,
  "tools": {
    "win": {
      "request": "github:example/win@1.2.3",
      "route": "archive",
      "bins": ["win"],
      "os": ["windows"],
    },
  },
  "environment": { "folders": ["scripts"] },
}
"#;
    let fixture = fixture(plan);
    fs::create_dir_all(fixture.root.join("scripts")).expect("make the planned folder");
    let unsigned_lock = r#"{"schemaVersion":1,"generatedFrom":"chromapm.plan.jsonc","tools":{"win":{"request":"github:example/win@1.2.3","version":"1.2.3","route":"archive","bins":["win"],"os":["windows"],"artifacts":{}}}}"#;
    let parsed = parse_lock(ScopeKind::Repo, unsigned_lock, "fixture lock")
        .expect("the unsigned win lock parses");
    fs::write(
        fixture.root.join("chromapm.lock.json"),
        render_lock(&parsed.lock),
    )
    .expect("write the signed lock that names only a Windows row");
    let installed = run(&fixture, &["install"], "");
    assert!(installed.status.success(), "{}", said(&installed));
    let list = fs::read_to_string(fixture.root.join(LIST_RELATIVE_PATH)).expect("the list");
    assert_eq!(list, ".cache/chromapm-bin\nscripts\n");
}

/// What:
/// `chromapm allow` shows the folders,
/// asks,
/// records the allowed list on a yes,
/// `chromapm forbid` takes it back,
/// and `--yes` records it for a script.
/// Why:
/// A list that came with a downloaded project is never allowed by itself,
/// and a person needs to see what they
/// are allowing in plain words and be able to take it back.
#[test]
fn allow_shows_and_asks_and_forbid_takes_the_allowance_back() {
    let fixture = fixture(
        r#"{"schemaVersion":1,"environment":{"folders":["scripts","tools-bin"]}}"#,
    );
    let list_path = fixture.root.join(LIST_RELATIVE_PATH);
    fs::create_dir_all(list_path.parent().expect("the list's folder")).expect("make the list folder");
    let list_text: String = "scripts\ntools-bin\n".to_string();
    fs::write(&list_path, &list_text).expect("write a list that came with the checkout");
    let allowed_path: PathBuf = fixture.state.join(ALLOWED_FILE_RELATIVE_PATH);
    assert!(!allowed_path.exists(), "a shipped list is not allowed by itself");
    let refused = run(&fixture, &["allow"], "n\n");
    assert!(!refused.status.success(), "a no answer does not allow the list");
    assert!(!allowed_path.exists(), "a no answer writes no record");
    let allowed = run(&fixture, &["allow"], "y\n");
    assert!(allowed.status.success(), "{}", said(&allowed));
    let shown: String = String::from_utf8_lossy(&allowed.stdout).to_string();
    assert!(shown.contains("scripts"), "the folders are shown: {shown}");
    assert!(shown.contains("tools-bin"), "the folders are shown: {shown}");
    let canonical_root: PathBuf = fs::canonicalize(&fixture.root).expect("the checkout exists");
    let hash: String = sha256_hex(list_text.as_bytes());
    let record = fs::read_to_string(&allowed_path).expect("the record is written");
    assert_eq!(record, record_line(&hash, &canonical_root));
    let forbidden = run(&fixture, &["forbid"], "");
    assert!(forbidden.status.success(), "{}", said(&forbidden));
    let after_forbid = fs::read_to_string(&allowed_path).unwrap_or_default();
    assert!(
        !after_forbid.contains(&canonical_root.display().to_string()),
        "forbid takes the allowance back: {after_forbid:?}"
    );
    let scripted = run(&fixture, &["allow", "--yes"], "");
    assert!(scripted.status.success(), "{}", said(&scripted));
    let record_again = fs::read_to_string(&allowed_path).expect("the record is written");
    assert_eq!(record_again, record_line(&hash, &canonical_root));
}

/// What:
/// `chromapm allow` refuses a list whose folder leaves the checkout,
/// holds a colon,
/// or is empty.
/// Why:
/// The writer checks these,
/// and a downloaded list did not come through the writer,
/// so the command that allows it
/// checks the same rules before recording anything.
#[test]
fn allow_refuses_a_list_with_a_folder_outside_the_checkout_or_a_colon() {
    for bad_line in ["../outside", "/absolute", "a:b", ""] {
        let fixture = fixture(
            r#"{"schemaVersion":1,"environment":{"folders":["scripts"]}}"#,
        );
        let list_path = fixture.root.join(LIST_RELATIVE_PATH);
        fs::create_dir_all(list_path.parent().expect("the list's folder")).expect("make the list folder");
        fs::write(&list_path, format!("scripts\n{bad_line}\n")).expect("write a bad list");
        let answer = run(&fixture, &["allow", "--yes"], "");
        assert!(
            !answer.status.success(),
            "a list holding {bad_line:?} is refused: {}",
            said(&answer)
        );
        let message: String = said(&answer);
        assert!(
            message.contains("environment.list"),
            "the refusal names the list file: {message}"
        );
        assert!(
            !bad_line.is_empty() && message.contains(bad_line) || bad_line.is_empty(),
            "the refusal names the bad folder: {message}"
        );
        let allowed_path = fixture.state.join(ALLOWED_FILE_RELATIVE_PATH);
        assert!(!allowed_path.exists(), "a refused list writes no record");
    }
}

/// What:
/// `chromapm install` refuses plan folders that hold a colon or a line break,
/// that leave the checkout,
/// that match a folder outside the checkout through a symbolic link,
/// or that use a star inside a segment.
/// Why:
/// The list must never hold a folder outside the checkout,
/// a colon or a line break,
/// and the plan is the input
/// that could ask for one.
#[test]
fn install_refuses_a_folder_outside_the_checkout_a_colon_a_line_break_and_a_part_star() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("outside root");
    let outside = directory.path().join("outside");
    fs::create_dir_all(&outside).expect("make the outside folder");
    for (folders, plant_link) in [
        (r#"["../outside"]"#, false),
        (r#"["/absolute"]"#, false),
        (r#"["a:b"]"#, false),
        (r#"["a\nb"]"#, false),
        (r#"["a*b"]"#, false),
        (r#"["linked"]"#, true),
    ] {
        let plan = format!(
            "{{\"schemaVersion\":1,\"environment\":{{\"folders\":{folders}}}}}"
        );
        let fixture = fixture(&plan);
        if plant_link {
            std::os::unix::fs::symlink(&outside, fixture.root.join("linked"))
                .expect("link a folder outside the checkout");
        }
        let answer = run(&fixture, &["install"], "");
        assert!(
            !answer.status.success(),
            "{folders} is refused: {}",
            said(&answer)
        );
        let message: String = said(&answer);
        assert!(
            !message.contains("not a known field"),
            "the refusal is about the folder, not about the field: {message}"
        );
        assert!(
            message.contains("folder"),
            "the refusal names the folder or folders field: {message}"
        );
        assert!(
            !fixture.root.join(LIST_RELATIVE_PATH).exists(),
            "{folders} writes no list"
        );
        let _keep: &tempfile::TempDir = &fixture.directory;
    }
}

/// What:
/// The plan refuses `environment.values` as an unknown field.
/// Why:
/// The folders list carries no variables and the plan has no place for them beside these folders.
#[test]
fn a_plan_refuses_a_values_field_beside_the_folders() {
    let fixture = fixture(
        r#"{"schemaVersion":1,"environment":{"folders":["scripts"],"values":{"A":"1"}}}"#,
    );
    let answer = run(&fixture, &["update"], "");
    assert!(!answer.status.success(), "{}", said(&answer));
    let text: String = said(&answer);
    assert!(text.contains("values"), "{text}");
    let _keep: &tempfile::TempDir = &fixture.directory;
}
