//! What:
//!  Making and removing the disposable directory of a fixture,
//! and the wrapper link inside it.
//! Why:
//!  Making a fixture needs the fixture type and the limits,
//! and nothing in the file of the helpers that run commands uses anything but its result,
//! so the directory work lives in a file of its own.
//!  Where a fixture root is,
//!  how one folder is named and removed,
//!  and the core-dump limit are written once for this target and the library's unit tests in
//!  `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/fixture_support_shared_by_both_test_targets.rs`,
//!  which both include by `#[path]`
//!  (`doc/debt-ledger-2026-11-25.md`,
//!  item 11).
//!  This file keeps what only the binary controls need:
//!  the wrapper link a fixture's `bin/git` points at,
//!  the fixture type itself,
//!  and the report a vanished fixture root is answered with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = await mkdtemp(...); await symlink(wrapper, join(fixture, "bin/git"));
//! ```

use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::forbid_core_dumps;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::made_fixture_folder;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::remove_the_fixture;
use crate::support_fixture_service::Fixture;
/// Ending the programs that run from a fixture's folder,
/// from this test program's own support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endTheProgramsRunningFrom } from './binary_support_fixture_ends_started_services';
/// ```
use crate::support_fixture_ends_started_services::end_the_programs_running_from;
use crate::support_program_names_and_time_bound::built_wrapper;
use crate::support_resource_limits::ServiceLaunch;
/// What:
///  `output_of_within_bound` is the crate's one way to run a command whose wait carries a ceiling of its own;
///  its sibling `output_of` is the wait that ends only when the child does.
/// Why:
///  a fixture's copy of the wrapper's bytes runs under a ceiling rather than holding a control with no end,
///  and that helper is where the ceiling's kill and the reap are written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputOfWithinBound } from 'monochromatic-git-policy-cli/process/captured-child-run-to-its-end';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
/// What:
///  `Duration` is a span of time.
///  Its siblings are `Instant` (a clock reading) and `SystemTime` (a reading that may leave this process).
/// Why:
///  the ceiling this file hands the copy is a `Duration`;
///  every bounded wait of the crate takes one of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///  The shared fixture helpers this file used to define,
///  named here so every `crate::support_fixture_directories::name` and `support::name` path stays the same.
/// Why:
///  Both test targets now read one copy of the helpers
///  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/fixture_support_shared_by_both_test_targets.rs`),
///  and a caller that named one of them through this module goes on working.
/// What:
///  Read the fixture's wrapper once per test process,
/// so its pages are in the page cache before any bounded command starts it,
/// and the wait for a slow disk happens here and not under the 5-second test hang guard.
/// Why:
///  Every fixture's wrapper is a hard link of the built executable,
/// so all fixtures of all test processes share one set of cached pages.
/// Starting an executable that is not cached reads most of the file in its first fault (a 22 MB
///  debug build read 16 MiB;
/// `doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`).
pub fn warm_wrapper(linked: &Path) {
    /// Set once the executable has been read by this process.
    static WARMED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    WARMED.get_or_init(|| {
        use std::io::Read;
        let mut file: std::fs::File =
            std::fs::File::open(linked).expect("open the fixture wrapper");
        let mut chunk: Vec<u8> = vec![0; 1 << 20];
        while file
            .read(chunk.as_mut_slice())
            .expect("read the built wrapper")
            > 0
        {}
    });
}

/// What:
///  Give a fixture its wrapper path:
/// a hard link of the built executable;
/// when the link fails because the fixture is on another filesystem (`EXDEV`),
/// a hard link of the one stored copy of the build in `store_root`;
/// and a data copy only where neither link works.
/// Why:
///  The wrapper never reads its own path except to recognise itself by file identity and to find hook entries by
///  the name it was started under (`real_git_candidate::same_file`,
/// `main.rs`),
/// and no control writes to it,
/// so a private copy bought nothing but 22 MB of writes per fixture and a cold first start of a new inode per test.
///  The fallback follows the link's own failure and not a comparison of device numbers,
/// which bind mounts defeat.
///  The store of a run stands in the run's shared fixture root,
///  so every test process of one run links the one copy
///  (`fixture_in`).
///  169 fixtures that each copied wrote about 3.7 GB (169 times 21.9 MB) in one wave
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`).
pub fn link_built_wrapper(
    built: &Path,
    to: &Path,
    store_root: &Path,
) {
    if let Err(error) = std::fs::hard_link(built, to) {
        let stored: std::io::Result<()> = if error.raw_os_error() == Some(libc::EXDEV) {
            super::wrapper_store::link_stored(built, store_root, to, &mut |_| {})
        } else {
            Err(error)
        };
        if let Err(reason) = stored {
            eprintln!(
                "fixture wrapper: no hard link of {} at {} ({reason}); copying it instead",
                built.display(),
                to.display()
            );
            copy_executable(built, to);
        }
    }
    // After the link, not before: on overlay storage a hard link of an image-layer file copies the file up to a
    // new inode, whose pages are the ones every fixture then shares and the ones a start needs.
    warm_wrapper(to);
}

/// Create a fixture in the fixture root:
///  `<root>/wrapper/monochromatic-git-policy-cli` (hard link of the built executable,
///  of the run's one stored copy of it,
///  or a copy of its bytes,
///  as `fixture_in` says) and `<root>/bin/git` (symbolic link to it).
/// What:
///  Mark any chain-record memory file this test process inherited or made close-on-exec.
/// Why:
///  A control whose fixture work calls the library in this process makes a chain record naming this process,
///  and the record is a descriptor without close-on-exec so a wrapper that replaces itself can carry it;
///  then every wrapper the control starts as a child of this process would read a marker naming its parent
///  and refuse as if a wrapper had started it as Git.
///  A wrapper a person starts from a shell has no such descriptor,
///  so the harness closes it for its children.
pub(crate) fn keep_the_test_process_chain_record_out_of_spawned_wrappers() {
    let Ok(entries) = std::fs::read_dir("/proc/self/fd") else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(target) = std::fs::read_link(entry.path()) else {
            continue;
        };
        let text: String = target.to_string_lossy().into_owned();
        if !text.contains("monochromatic-git-policy-cli-chain-start") {
            continue;
        }
        let Ok(number) = entry.file_name().to_string_lossy().parse::<libc::c_int>() else {
            continue;
        };
        // SAFETY: `fcntl` with `F_SETFD` takes an integer descriptor and a flags word and touches no memory.
        let _set = unsafe { libc::fcntl(number, libc::F_SETFD, libc::FD_CLOEXEC) };
    }
}

pub fn fixture(name: &str) -> Fixture {
    return fixture_in(fixture_root().as_path(), run_fixture_root().as_path(), name);
}

/// What:
///  Whether this run may go on to make a fixture whose name is not valid UTF-8,
///  starting the same test inside a namespace of its own where this run's fixture root refuses such a name.
/// Why:
///   A control that writes such a name proves nothing where the file system refuses it,
///  and it must not pass by returning early either,
///  so the decision and the tmpfs both live in one place
///  (`fixture_root_taking_any_name`,
///  whose doc says how the re-execution works);
///  this wrapper only supplies the root the binary controls use,
///  which is the `test-fixtures/process-<pid>` folder beside the build output,
///  or the `process-<pid>` folder under the directory `CLI_GIT_TEST_ROOT` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!inAFixtureRootTakingAnyName('event_path::events_carry_the_exact_bytes_of_a_name_that_is_not_utf8')) return;
/// ```
pub fn in_a_fixture_root_taking_any_name(test: &str) -> bool {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_root_taking_any_name::in_a_root_taking_any_name(
        fixture_root().as_path(),
        test,
    );
}

/// What:
///  `in_a_fixture_root_taking_any_name` with `deadline` as the window the child that runs the whole control is given.
/// Why:
///  A control that makes a name that is not UTF-8 runs all of its body in that child,
///  so its window covers what the control does:
///  a control that lands change lists past `MAX_CHANGES` does minutes of Git's work on a loaded host,
///  and the file's own `CHILD_TEST_DEADLINE` is sized for a body of a few files
///  (`AGENTS.md` rule `SLW`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!inAFixtureRootTakingAnyNameWithin('service_landing_state::...::a_control', 240_000)) return;
/// ```
pub fn in_a_fixture_root_taking_any_name_within(
    test: &str,
    deadline: std::time::Duration,
) -> bool {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_root_taking_any_name::in_a_root_taking_any_name_within(
        fixture_root().as_path(),
        test,
        deadline,
    );
}

/// What:
///  Create a fixture in `directory` whose wrapper comes from `store_root`,
///  which may be on another filesystem than the build;
///  see `fixture`.
/// Why:
///   The wrapper is a hard link of the built executable where `directory`'s file system is the build's,
///  and otherwise a hard link of the one stored copy of the build in `store_root`
///  (`wrapper_store`,
///  which publishes the copy without a lock and prunes another build's idle ones).
///  The store of a run stands in the run's shared fixture root,
///  so every process of the run links the one copy instead of writing a copy of the whole executable into a folder of
///  its own:
///  the gate's root is a 768 MiB tmpfs,
///  and a copy per process filled it (issue 6488).
///  A control that puts its fixtures on a file system of its own passes that file system as both,
///  because a store on the build's file system cannot be linked there either.
///  Every call names a folder of its own,
///  so two tests that pass the same name never share one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = madeFixtureFolder(directory, 'native-binary', name);
/// linkBuiltWrapper(builtWrapper(), join(root, 'wrapper', 'monochromatic-git-policy-cli'), storeRoot);
/// ```
pub fn fixture_in(
    directory: &Path,
    store_root: &Path,
    name: &str,
) -> Fixture {
    forbid_core_dumps();
    keep_the_test_process_chain_record_out_of_spawned_wrappers();
    let root: PathBuf = made_fixture_folder(directory, "native-binary", name);
    for subdirectory in ["wrapper", "bin", "home"] {
        std::fs::create_dir(root.join(subdirectory)).expect("fixture directory");
    }
    let wrapper: PathBuf = root.join("wrapper/monochromatic-git-policy-cli");
    link_built_wrapper(Path::new(built_wrapper()), wrapper.as_path(), store_root);
    std::os::unix::fs::symlink(&wrapper, root.join("bin/git")).expect("git-named link");
    let answer: PathBuf = root.join("chromapm-leaves-out-answer");
    std::fs::write(answer.as_path(), b"").expect("empty leaves-out answer");
    let cache_answer: PathBuf = root.join("chromapm-cache-folders-answer");
    std::fs::write(cache_answer.as_path(), b"").expect("empty cache-folders answer");
    let cache_calls: PathBuf = root.join("chromapm-cache-folders-calls");
    let calls: PathBuf = root.join("chromapm-forget-calls");
    let package_links_calls: PathBuf = root.join("chromapm-package-links-calls");
    let package_links_action: PathBuf = root.join("bin/chromapm-package-links");
    let script: String = format!(
        "#!/bin/sh\nif [ \"$1\" = \"leaves-out\" ]; then exec cat '{}'; fi\nif [ \"$1\" = \"cache-folders\" ]; then printf '%s\\n' \"$*\" >> '{}'; while IFS= read -r line || [ -n \"$line\" ]; do printf '%s\\n' \"$line\"; done < '{}'; exit 0; fi\nif [ \"$1\" = \"fetch\" ] && [ \"$2\" = \"status\" ]; then printf '%s\\n' \"chromapm fetch: nothing is being fetched in $4\"; exit 0; fi\nif [ \"$1\" = \"forget\" ]; then printf '%s\\n' \"$2\" >> '{}'; exit 0; fi\nif [ \"$1\" = \"package-links\" ]; then printf '%s\\n' \"$*\" >> '{}'; if [ -x '{}' ]; then exec '{}' \"$@\"; fi; exit 0; fi\nexit 1\n",
        answer.display(),
        cache_calls.display(),
        cache_answer.display(),
        calls.display(),
        package_links_calls.display(),
        package_links_action.display(),
        package_links_action.display()
    );
    executable(root.join("bin/chromapm").as_path(), script.as_bytes());
    return Fixture {
        root,
        wrapper,
        service: std::sync::Mutex::new(None),
        service_environment: std::sync::Mutex::new(Vec::new()),
        service_launch: std::sync::Mutex::new(ServiceLaunch::default()),
        socket_folders: std::sync::Mutex::new(
            crate::support_socket_folders::SocketFolders::default(),
        ),
    };
}

/// What:
///  Record the folder lines the fixture's stand-in `chromapm cache-folders` prints.
/// Why:
///  A control about the guard's cache folders writes the answer its stand-in gives,
///  one `owner`,
///  `kind` and path separated by tabs,
///  with the path percent-encoded as chromapm's report writer does
///  (`package/chromapm/cli/src/toolchain/cache_folders.rs`,
///  `push_percent_encoded`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(join(fixture.root, 'chromapm-cache-folders-answer'), folders.map(([o, k, p]) => `${o}\t${k}\t${encode(p)}\n`).join(''));
/// ```
pub fn set_chromapm_cache_folders(
    fixture: &Fixture,
    folders: &[(&str, &str, &Path)],
) {
    let mut text: String = String::new();
    for (owner, kind, path) in folders {
        text.push_str(owner);
        text.push('\t');
        text.push_str(kind);
        text.push('\t');
        text.push_str(percent_encoded_path(path).as_str());
        text.push('\n');
    }
    std::fs::write(
        fixture.root.join("chromapm-cache-folders-answer"),
        text.as_bytes(),
    )
    .expect("recorded cache-folders answer");
}

/// One path as chromapm's report writes it.
fn percent_encoded_path(path: &Path) -> String {
    let mut text: String = String::new();
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(byte) {
            text.push(char::from(*byte));
        } else {
            text.push_str(format!("%{:02X}", *byte).as_str());
        }
    }
    return text;
}

/// What:
///  The argument lines the fixture's stand-in `chromapm` was started with for `cache-folders`.
/// Why:
///  A control checks that chromapm is asked only when the answer decides a guarded command,
///  and with the repository's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = readFileSync(join(fixture.root, 'chromapm-cache-folders-calls'), 'utf8').trim().split('\n');
/// ```
pub fn chromapm_cache_folder_calls(fixture: &Fixture) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(fixture.root.join("chromapm-cache-folders-calls"))
    else {
        return Vec::new();
    };
    return text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(str::to_owned)
        .collect();
}

/// What:
///  Record the answer the fixture's stand-in chromapm prints for `leaves-out`.
/// Why:
///  A test about the wrapper leaving out what chromapm names writes the paths its stand-in gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(join(fixture.root, 'chromapm-leaves-out-answer'), paths.join('\0') + '\0');
/// ```
pub fn record_chromapm_leaves_out(
    fixture: &Fixture,
    paths: &[&str],
) {
    let mut bytes: Vec<u8> = Vec::new();
    for path in paths {
        bytes.extend_from_slice(path.as_bytes());
        bytes.push(0);
    }
    std::fs::write(
        fixture.root.join("chromapm-leaves-out-answer"),
        bytes.as_slice(),
    )
    .expect("recorded leaves-out answer");
}

/// What:
///  The worktree folders the fixture's stand-in `chromapm` was asked to forget,
///  in the order it recorded them.
/// Why:
///  A control checks that a removal ended with the one call that names the removed folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = readFileSync(join(fixture.root, 'chromapm-forget-calls'), 'utf8').trim().split('\\n');
/// ```
pub fn chromapm_forget_calls(fixture: &Fixture) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(fixture.root.join("chromapm-forget-calls")) else {
        return Vec::new();
    };
    return text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(str::to_owned)
        .collect();
}

/// What:
///  The `package-links` calls the fixture's stand-in `chromapm` was started with.
/// Why:
///  A control checks that one merge asks chromapm once for its build folder's package links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = readFileSync(join(fixture.root, 'chromapm-package-links-calls'), 'utf8').trim().split('\n');
/// ```
pub fn chromapm_package_links_calls(fixture: &Fixture) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(fixture.root.join("chromapm-package-links-calls"))
    else {
        return Vec::new();
    };
    return text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(str::to_owned)
        .collect();
}

/// What:
///  Wait,
///  bounded,
///  until the fixture's stand-in `chromapm` recorded a forget call,
///  and answer every call it recorded.
/// Why:
///  A removal answered before its service finishes may record the call after the command returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = await waitUntil(() => chromapmForgetCalls(fixture).length > 0);
/// ```
pub fn wait_for_chromapm_forget_calls(fixture: &Fixture) -> Vec<String> {
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let calls: Vec<String> = chromapm_forget_calls(fixture);
        if !calls.is_empty() {
            return calls;
        }
        assert!(
            began.elapsed() < std::time::Duration::from_secs(30),
            "the stand-in chromapm was not asked to forget within 30 s"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// Remove only the fixture directory a control created,
/// waiting within a bound while it still gains entries,
/// and saying what it still held when the wait ran out.
pub fn remove(fixture: &Fixture) {
    // What:     `&` lends the folder's path, and the answer is the ids of the programs still running from it.
    // Why:      A commit service a command started detached would write into the tree while it is deleted and would
    //           outlive the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stillRunning = endTheProgramsRunningFrom(fixture.root);
    // ```
    let still_running: Vec<i32> = end_the_programs_running_from(&fixture.root);
    // What:     `assert!` fails the test when its first argument is false; `{still_running:?}` prints the list.
    // Why:      A program that could not be ended is named instead of being left behind unsaid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stillRunning.length > 0) throw new Error(`still running: ${stillRunning}`);
    // ```
    assert!(
        still_running.is_empty(),
        "programs running from the fixture's folder survived SIGKILL: {still_running:?}"
    );
    remove_the_fixture(&fixture.root);
}

/// What:
///  The paths one fixture chose,
///  which a control takes out of the text it judges.
/// Why:
///   The folder the fixture's tree stands in,
///  and every folder its sockets stand in,
///  are the paths a wrapper's sentence can carry without the wrapper having written any part of them;
///  a word inside one of those decided a control on 2026-11-14
///  (`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/text_without_the_paths_a_fixture_chose.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = [fixture.root, ...fixture.socketFolders.madeFolders()];
/// ```
pub fn paths_the_fixture_chose(fixture: &Fixture) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = vec![fixture.root.clone()];
    paths.extend(
        fixture
            .socket_folders
            .lock()
            .expect("the fixture's socket folders")
            .made_folders(),
    );
    return paths;
}

/// How long one fixture's copy of the wrapper's bytes may take before this target gives the copy up.
/// Why `PLUMBING_STEP_CEILING`:
///  the crate's ceiling for one quick command step is two minutes,
///  measured at twelve times the slowest read step of the service's 1,651 landings (9,663 ms)
///  (`waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`),
///  and a data copy of the wrapper's bytes is one such plumbing step.
///  It is below the five minutes the test runner takes to end a test,
///  so a `cp` that never returns fails this control by name before the runner ends the control,
///  and it is above the 9,663 ms the slowest read step of the service's landings took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FIXTURE_COPY_IS_GIVEN_UP_AT = PLUMBING_STEP_CEILING;
/// ```
const A_FIXTURE_COPY_IS_GIVEN_UP_AT: Duration =
    git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;

/// What:
///  Copy an executable through a child `cp` process,
///  keeping its mode.
/// Why:
///   A copy made by this process would be open for writing here,
///  with the same "Text file busy" window as `executable` describes.
///  Fixtures reach the wrapper through a hard link (`fixture`),
/// so this is for controls that need a second file with the wrapper's bytes and a different identity.
///  The copy is a real data copy (`--reflink=never`):
/// on btrfs,
/// which also backs overlay storage,
/// the default `cp` clones the extents,
/// and the clone has no pages in the page cache,
/// so the first start of the copy reads
///  most of the executable from disk inside the 5-second test hang guard (a 22 MB debug build read 16 MiB in 4 major faults;
///  `doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`).
/// A data copy leaves the pages it wrote in the cache,
/// and a slow read of the original happens here,
///  where the only bound over it is the crate's ceiling for one plumbing step and not the 5-second test hang guard.
///  `cp` waits through `output_of_within_bound` at `A_FIXTURE_COPY_IS_GIVEN_UP_AT`,
///  so a copy that never returns ends there and this control fails on the status it answered;
///  the answer is the one `.status()` used to give,
///  and the assertion on it is unchanged.
///  What the bound gives up:
///  `cp`'s own standard error is captured into an anonymous file and no longer reaches this test's output,
///  so a refused copy is reported by the assertion's two paths alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync('cp', ['--reflink=never', '--', from, to]);
/// ```
pub fn copy_executable(
    from: &Path,
    to: &Path,
) {
    // What: `Command::new("cp")` builds the copy command, and the four `.arg` calls hand it the two switches and the
    //       two paths; `--` ends the switches so a path that begins with a dash is read as a path.
    // Why:  the copy needs no shell, and `Command` hands the arguments to the program as they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('cp');
    // command.args.push('--reflink=never', '--', from, to);
    // ```
    let mut command: Command = Command::new("cp");
    command.arg("--reflink=never").arg("--").arg(from).arg(to);
    // What: `output_of_within_bound(...)` runs the copy and answers its status and two captured streams, or a
    //       `TimedOut` error when the ceiling was reached; `.expect(...)` fails this control on a start that refused
    //       and on that timeout, and `.status.success()` is the same answer `.status()` gave.
    // Why:  a copy that never returns must fail this control instead of holding the test, and the assertion below
    //       reads the copy's own status exactly as it read the bare wait's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copied = outputOfWithinBound(command, A_FIXTURE_COPY_IS_GIVEN_UP_AT).status.success;
    // ```
    let copied: bool = output_of_within_bound(&mut command, A_FIXTURE_COPY_IS_GIVEN_UP_AT)
        .expect("start fixture copy")
        .status
        .success();
    assert!(copied, "fixture copy failed: {from:?} to {to:?}");
}

/// What:
///  This run's shared fixture root,
///  with this run's statements handed to the library first.
/// Why:
///  The library names no part of this program,
///  so the six names of this program's statements are read by the test-support package's reader
///  and handed in here,
///  once,
///  before the library is asked anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runFixtureRoot(): string { theRunStatesThis(); return theLibrary.runFixtureRoot(); }
/// ```
pub fn run_fixture_root() -> std::path::PathBuf {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::run_fixture_root();
}

/// What:
///  This run's own fixture root,
///  the per-process folder every control's fixtures stand in,
///  with this run's statements handed to the library first.
/// Why:
///  Same reason as `run_fixture_root` above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixtureRoot(): string { theRunStatesThis(); return theLibrary.fixtureRoot(); }
/// ```
pub fn fixture_root() -> std::path::PathBuf {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_support_shared_by_both_test_targets::fixture_root();
}
