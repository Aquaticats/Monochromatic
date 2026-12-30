//! What:
//!  Replays the scratch holder and removal fixtures and ports the reference scratch controls.
//! Why:
//!  holder detection,
//!  removal waiting,
//!  failure wording and tree removal stay covered on native helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ name: removeScratchRoot.name, children: [ ... ] });
//! ```

/// Shared fixture reading and normalization.
use crate::measure_git_support::{
    JsonValue,
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    field,
    fixture_directory,
    helper_binary,
    load_fixture,
    maybe_field,
    normalize_text,
    string_value,
};
/// The scratch holder and removal functions under control.
use git_policy_cli_bench::measure_git_scratch::{
    DEFAULT_HOLDER_DEADLINE_MILLISECONDS,
    Holder,
    find_holders,
    remove_scratch_root,
};
/// Process control for disposable stand-in writers.
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
/// Wait durations for bounded fixture polls.
use std::time::{
    Duration,
    Instant,
};

/// The committed scratch document.
const SCRATCH_FIXTURE: &str = include_str!("../../fixtures/service-measurement/scratch.json");

/// Spawn the native write-holder helper in a disposable root with an open stdin pipe.
fn spawn_writer(root: &std::path::Path) -> (Child, Option<ChildStdin>) {
    // What: Start the helper in write-holder mode with piped stdin.
    // Why:  dropping the stdin handle tells the helper to end with code zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(process.execPath, ['--eval', writerProgram, root], { cwd: root, stdio: ['pipe', 'ignore', 'ignore'] });
    // ```
    let mut child: Child = Command::new(helper_binary())
        .arg("write-holder")
        .arg("30000")
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("write-holder helper starts");
    let input: Option<ChildStdin> = child.stdin.take();
    return (child, input);
}

/// Wait until the helper is seen holding the root as its working directory and wrote a file.
async fn wait_until_writer_holds(
    root: &std::path::Path,
    canonical_text: &str,
) {
    // What: Bound the readiness poll by ten seconds.
    // Why:  a writer that never holds the tree fails the control instead of hanging.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let poll = 0; poll < polls; poll += 1) { if (cwd === canonical && written.length > 0) return; await pause(10); }
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    loop {
        let holders: Vec<Holder> =
            find_holders(std::path::Path::new(canonical_text)).expect("holder scan succeeds");
        let wrote: bool = std::fs::read_dir(root.join("pack"))
            .map(|mut entries| {
                return entries.next().is_some();
            })
            .unwrap_or(false);
        if !holders.is_empty() && wrote {
            return;
        }
        if Instant::now() >= deadline {
            panic!("writer neither held {} nor wrote in it", root.display());
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Wait for a child to exit with try_wait under a bounded poll.
async fn wait_for_exit(
    child: &mut Child,
    bound: Duration,
) -> std::process::ExitStatus {
    // What: Poll try_wait until the child exits or the bound passes.
    // Why:  the test waits on its own child without blocking the runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await once(child, 'exit');
    // ```
    let deadline: Instant = Instant::now() + bound;
    loop {
        match child.try_wait().expect("child status is readable") {
            Some(status) => return status,
            None => {
                if Instant::now() >= deadline {
                    panic!("child did not exit within the test bound");
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
    }
}

/// What:
///  Wait until a program that holds `root` shows its command line,
///  for five seconds at most.
/// Why:
///  The start of a program is reported while the kernel is still putting it in place.
///  It holds its folder by then,
///  and its command line reads as empty for a moment longer,
///  so a test that names the command has to wait for the command and not for the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!(await findHolders(root)).some((holder) => holder.command !== '')) await wait(10);
/// ```
fn wait_until_a_holder_shows_its_command(root: &std::path::Path) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let holders = find_holders(root).expect("holder scan succeeds");
        if holders
            .iter()
            .any(|holder| return !holder.command.is_empty())
        {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Run the captured holder deadline,
/// quiet,
/// held and removal cases.
#[tokio::test]
async fn scratch_fixture_cases_match() {
    let fixture: JsonValue = load_fixture(SCRATCH_FIXTURE);
    for case in cases_with_operation(&fixture, "DEFAULT_HOLDER_DEADLINE_MILLISECONDS") {
        let expected = match expected_value(case) {
            JsonValue::Number(value) => *value as u64,
            _ => panic!("default deadline is a number"),
        };
        assert_eq!(
            DEFAULT_HOLDER_DEADLINE_MILLISECONDS,
            expected,
            "{}",
            case_id(case)
        );
    }
    for case in cases_with_operation(&fixture, "findHolders") {
        // What: Make a quiet tree or a tree held by an inert sleeper.
        // Why:  the captured cases distinguish no holder from one holder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(await findHolders(await realpath(root))).toEqual(case.expected.value);
        // ```
        let temp = fixture_directory("measure-git-holders-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("pack")).expect("pack dir exists");
        let canonical = std::fs::canonicalize(root.as_path()).expect("root resolves");
        let canonical_text: String = canonical.to_string_lossy().into_owned();
        let expected_items = expected_value(case);
        let held: bool = match expected_items {
            JsonValue::Array(items) => !items.is_empty(),
            _ => panic!("holders expected value is an array"),
        };
        let mut sleeper: Option<Child> = None;
        if held {
            // What: Start `/bin/sleep 30` with the tree as its working directory.
            // Why:  the sleeper holds the tree through its cwd link.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const child = spawn('/bin/sleep', ['30'], { cwd: root, detached: true, stdio: 'ignore' });
            // ```
            let child = Command::new("/bin/sleep")
                .arg("30")
                .current_dir(canonical.as_path())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("sleeper starts");
            sleeper = Some(child);
            wait_until_a_holder_shows_its_command(canonical.as_path());
        }
        let holders = find_holders(canonical.as_path()).expect("holder scan succeeds");
        if let Some(child) = sleeper.as_mut() {
            let child_pid: String = child.id().to_string();
            let expected_entries = match expected_items {
                JsonValue::Array(items) => items.as_slice(),
                _ => panic!("holders expected value is an array"),
            };
            assert_eq!(holders.len(), expected_entries.len(), "{}", case_id(case));
            for (index, expected_entry) in expected_entries.iter().enumerate() {
                let holder: &Holder = &holders[index];
                assert_eq!(holder.pid.to_string(), child_pid, "{}", case_id(case));
                assert_eq!(
                    holder.command,
                    string_value(field(expected_entry, "command")),
                    "{}",
                    case_id(case)
                );
                assert_eq!(
                    normalize_text(holder.via.as_str(), &[(canonical_text.as_str(), "<root>")]),
                    string_value(field(expected_entry, "via")),
                    "{}",
                    case_id(case)
                );
                assert!(
                    matches!(field(expected_entry, "pid"), JsonValue::String(_)),
                    "{}",
                    case_id(case)
                );
            }
            let _killed = child.kill();
            let _reaped = child.wait();
        } else {
            assert!(holders.is_empty(), "{}", case_id(case));
            assert!(matches!(expected_items, JsonValue::Array(items) if items.is_empty()));
        }
    }
    for case in cases_with_operation(&fixture, "removeScratchRoot") {
        // What: Build a quiet tree or a held tree for the removal case.
        // Why:  removal succeeds quietly and refuses while a holder lives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await removeScratchRoot({ root, deadlineMilliseconds });
        // ```
        let temp = fixture_directory("measure-git-remove-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("pack")).expect("pack dir exists");
        let canonical = std::fs::canonicalize(root.as_path()).expect("root resolves");
        let expected_object: &JsonValue = field(case, "expected");
        let has_error = matches!(
            maybe_field(expected_object, "error"),
            Some(JsonValue::Object(_))
        );
        if !has_error {
            remove_scratch_root(root.as_path(), Some(250))
                .await
                .expect("quiet tree removes");
            let removed: bool = match field(expected_value(case), "removed") {
                JsonValue::Bool(value) => *value,
                _ => panic!("removed value is a boolean"),
            };
            assert_eq!(!root.exists(), removed, "{}", case_id(case));
            continue;
        }
        // What: Start the sleeper as a steady holder for the refusal case.
        // Why:  the failure message names its process number, command and cwd link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn('/bin/sleep', ['30'], { cwd: root, detached: true, stdio: 'ignore' });
        // ```
        let mut child = Command::new("/bin/sleep")
            .arg("30")
            .current_dir(canonical.as_path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("sleeper starts");
        let child_pid: String = child.id().to_string();
        wait_until_a_holder_shows_its_command(canonical.as_path());
        let error = remove_scratch_root(root.as_path(), Some(250))
            .await
            .expect_err("held tree is not removed");
        let root_text: String = root.to_string_lossy().into_owned();
        let canonical_text: String = canonical.to_string_lossy().into_owned();
        let message: String = normalize_text(
            error.to_string().as_str(),
            &[
                (child_pid.as_str(), "<pid>"),
                (canonical_text.as_str(), "<root>"),
                (root_text.as_str(), "<root>"),
            ],
        );
        let (expected_name, expected_message) = expected_error(case);
        assert_eq!(error.name(), expected_name, "{}", case_id(case));
        assert_eq!(message, expected_message, "{}", case_id(case));
        let still_expected: bool = match field(expected_value(case), "stillThere") {
            JsonValue::Bool(value) => *value,
            _ => panic!("stillThere is a boolean"),
        };
        assert_eq!(root.exists(), still_expected, "{}", case_id(case));
        let _killed = child.kill();
        let _reaped = child.wait();
        remove_scratch_root(root.as_path(), Some(250))
            .await
            .expect("tree removes after holder ends");
    }
}

/// Replaces TS test:
/// waits for a detached writer,
/// then removes the tree whole.
#[tokio::test]
async fn waits_for_a_detached_writer_then_removes_the_tree_whole() {
    // What: Start a native writer that keeps writing into the tree while held.
    // Why:  removal must wait rather than race the writer and fail with a nonempty directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removal = removeScratchRoot({ root, deadlineMilliseconds: DEFAULT_HOLDER_DEADLINE_MILLISECONDS });
    // expect(await answeredWithin({ promise: removal, milliseconds: 1000 })).toBe(false);
    // ```
    let temp = fixture_directory("measure-git-writer-wait-");
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("pack")).expect("pack dir exists");
    let canonical = std::fs::canonicalize(root.as_path()).expect("root resolves");
    let canonical_text: String = canonical.to_string_lossy().into_owned();
    let (mut writer, input) = spawn_writer(root.as_path());
    wait_until_writer_holds(root.as_path(), canonical_text.as_str()).await;
    let removal = remove_scratch_root(root.as_path(), Some(DEFAULT_HOLDER_DEADLINE_MILLISECONDS));
    let answered: bool = tokio::time::timeout(Duration::from_millis(1000), removal)
        .await
        .is_ok();
    assert!(!answered);
    drop(input);
    let status = wait_for_exit(&mut writer, Duration::from_secs(10)).await;
    assert_eq!(status.code(), Some(0));
    remove_scratch_root(root.as_path(), Some(DEFAULT_HOLDER_DEADLINE_MILLISECONDS))
        .await
        .expect("tree removes after writer ends");
    assert!(!root.exists());
}

/// Replaces TS test:
/// fails naming a process that still holds the tree at the deadline,
/// and leaves the tree.
#[tokio::test]
async fn fails_naming_a_process_that_still_holds_the_tree_at_the_deadline_and_leaves_the_tree() {
    // What: Keep a native writer alive through the removal deadline.
    // Why:  the refusal names the process, its command and cwd link and leaves the tree in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(removeScratchRoot({ root, deadlineMilliseconds: 250 })).rejects.toThrow(root);
    // ```
    let temp = fixture_directory("measure-git-writer-fail-");
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("pack")).expect("pack dir exists");
    let canonical = std::fs::canonicalize(root.as_path()).expect("root resolves");
    let canonical_text: String = canonical.to_string_lossy().into_owned();
    let (mut writer, input) = spawn_writer(root.as_path());
    wait_until_writer_holds(root.as_path(), canonical_text.as_str()).await;
    let error = remove_scratch_root(root.as_path(), Some(250))
        .await
        .expect_err("held tree is not removed");
    let message: String = error.to_string();
    assert!(message.contains(root.to_string_lossy().as_ref()));
    assert!(message.contains("holds cwd"));
    assert!(message.contains(format!("{} (", writer.id()).as_str()));
    assert!(root.exists());
    drop(input);
    let status = wait_for_exit(&mut writer, Duration::from_secs(10)).await;
    assert_eq!(status.code(), Some(0));
    remove_scratch_root(root.as_path(), Some(250))
        .await
        .expect("tree removes after writer ends");
    assert!(!root.exists());
}

/// Replaces TS test:
/// finds no holder in a quiet tree.
#[test]
fn finds_no_holder_in_a_quiet_tree() {
    // What: Scan a fresh tree with only an empty pack directory.
    // Why:  no unrelated process should hold the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await findHolders(await realpath(tree.path))).toEqual([]);
    // ```
    let temp = fixture_directory("measure-git-quiet-");
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("pack")).expect("pack dir exists");
    let canonical = std::fs::canonicalize(root.as_path()).expect("root resolves");
    let holders = find_holders(canonical.as_path()).expect("holder scan succeeds");
    assert!(holders.is_empty());
}
