#![cfg(unix)]

//! What:
//! Tests the folder scan,
//! the bounded file read,
//! the program lookup,
//! the cancellation switch,
//! the child command runner,
//! the ordered command tries,
//! the C compiler reader and the Gradle wrapper reader.
//! Why:
//! Each reader's branches must be exercised with fixture folders and stand-in commands,
//! never with this machine's real toolchains or home.

use monochromatic_empty_home as _;

mod c_gradle_terraform_package_fixtures;

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use std::process::Command;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::finding_a_program_on_the_search_path::find_program_on_the_search_path;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::read_a_file;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::read_a_file_with_starships_bounds;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_c_compiler_version::CCompilerName;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_c_compiler_version::read_the_c_compiler_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_c_compiler_version::parse_c_compiler_output;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_gradle_version::parse_gradle_version_from_properties;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::reading_the_gradle_version::read_the_gradle_version;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::running_a_child_command::run_a_child_command;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::trying_tool_commands_in_order::try_tool_commands_in_order;
use async_prompt::reading_the_versions_of_c_gradle_terraform_and_package::what_the_working_folder_holds::read_what_the_working_folder_holds;

use crate::c_gradle_terraform_package_fixtures::ScratchFolder;
use crate::c_gradle_terraform_package_fixtures::fresh_cancellation;
use crate::c_gradle_terraform_package_fixtures::machine_with_variables;
use crate::c_gradle_terraform_package_fixtures::write_bytes;
use crate::c_gradle_terraform_package_fixtures::write_file;

/// One byte past Starship's 100 MiB file read bound,
/// from Starship v1.28.0 `src/utils/mod.rs:46`.
const ONE_BYTE_PAST_STARSHIPS_FILE_BOUND: u64 = 100 * 1024 * 1024 + 1;
/// A wait far shorter than any test's command limit.
const SHORT_WAIT: Duration = Duration::from_millis(100);
/// A command limit for a stand-in that must be ended by cancellation.
const CANCELLABLE_LIMIT: Duration = Duration::from_secs(3);

/// The folder scan lists files,
/// folders and both extensions of a compound name,
/// while hidden files contribute no extension.
#[test]
fn folder_scan_classifies_files_folders_and_extensions() {
    let scratch = ScratchFolder::new();
    let folder: std::path::PathBuf = scratch.dir("scan");
    write_file(&folder.join("build.gradle.kts"), "text");
    write_file(&folder.join(".hidden.c"), "text");
    write_file(&folder.join("noextension"), "text");
    fs::create_dir(folder.join("gradle")).expect("make folder");
    fs::create_dir(folder.join(".hidden-dir")).expect("make hidden folder");
    let real_folder: std::path::PathBuf = scratch.dir("real-folder");
    symlink(&real_folder, folder.join("linked-folder")).expect("link folder");

    let contents = read_what_the_working_folder_holds(&folder).expect("folder scan");
    assert!(contents.has_file_named("build.gradle.kts"));
    assert!(contents.has_file_named(".hidden.c"));
    assert!(contents.has_file_named("noextension"));
    assert!(!contents.has_folder_named("build.gradle.kts"));
    assert!(contents.has_folder_named("gradle"));
    assert!(contents.has_folder_named(".hidden-dir"));
    assert!(contents.has_folder_named("linked-folder"));
    assert!(contents.has_extension("kts"));
    assert!(contents.has_extension("gradle.kts"));
    assert!(!contents.has_extension("c"));
    assert_eq!(
        read_what_the_working_folder_holds(&folder.join("missing")),
        None
    );
}

/// Reading a direct file requires the scan to have seen its name and gives no text otherwise.
#[test]
fn current_folder_file_read_requires_the_scanned_name() {
    let scratch = ScratchFolder::new();
    let folder: std::path::PathBuf = scratch.dir("current");
    write_file(&folder.join("package.json"), "{\"version\":\"1.2.3\"}");
    fs::create_dir(folder.join("a-folder")).expect("make folder");
    assert_eq!(
        read_a_current_folder_file(&folder, "package.json").as_deref(),
        Some("{\"version\":\"1.2.3\"}")
    );
    assert_eq!(read_a_current_folder_file(&folder, "a-folder"), None);
    assert_eq!(read_a_current_folder_file(&folder, "missing"), None);
    assert_eq!(
        read_a_current_folder_file(&folder.join("absent"), "x"),
        None
    );
}

/// The bounded file reader returns text,
/// refuses a folder,
/// reports a missing file and refuses a huge file.
#[test]
fn bounded_file_reader_handles_each_file_shape() {
    let scratch = ScratchFolder::new();
    let folder: std::path::PathBuf = scratch.dir("files");
    let normal: std::path::PathBuf = folder.join("normal.txt");
    write_file(&normal, "hello\n");
    assert_eq!(
        read_a_file_with_starships_bounds(&normal).expect("read normal file"),
        "hello\n"
    );
    assert_eq!(read_a_file(&normal).as_deref(), Some("hello\n"));

    let invalid: std::path::PathBuf = folder.join("invalid-utf8.txt");
    write_bytes(&invalid, &[0xff, 0xfe]);
    assert!(read_a_file_with_starships_bounds(&invalid).is_err());
    assert_eq!(read_a_file(&invalid), None);

    let missing_error = read_a_file_with_starships_bounds(&folder.join("missing.txt"))
        .expect_err("missing file must error");
    assert_eq!(missing_error.kind(), ErrorKind::NotFound);

    let directory_error =
        read_a_file_with_starships_bounds(&folder).expect_err("a directory is not a file");
    assert_eq!(directory_error.kind(), ErrorKind::InvalidData);

    let huge: std::path::PathBuf = folder.join("huge.txt");
    let huge_file: fs::File = fs::File::create(&huge).expect("create sparse huge file");
    huge_file
        .set_len(ONE_BYTE_PAST_STARSHIPS_FILE_BOUND)
        .expect("size huge file");
    let huge_error = read_a_file_with_starships_bounds(&huge)
        .expect_err("a file past the bound must be refused");
    assert_eq!(huge_error.kind(), ErrorKind::InvalidData);

    let fifo: std::path::PathBuf = folder.join("a-fifo");
    let status = Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo failed");
    let fifo_error =
        read_a_file_with_starships_bounds(&fifo).expect_err("a named pipe is not a file");
    assert_eq!(fifo_error.kind(), ErrorKind::InvalidData);
}

/// Program lookup finds the first executable file on the snapshot's PATH and skips the rest.
#[test]
fn program_lookup_walks_the_snapshot_search_path() {
    let scratch = ScratchFolder::new();
    let first: std::path::PathBuf = scratch.dir("bin-first");
    let second: std::path::PathBuf = scratch.dir("bin-second");
    write_file(&first.join("tool"), "not executable");
    fs::create_dir(first.join("a-directory")).expect("make directory named tool2");
    write_file(&second.join("tool"), "text");
    let expected: std::path::PathBuf = second.join("tool");
    fs::set_permissions(&expected, fs::Permissions::from_mode(0o755)).expect("make executable");
    let path_text: String = format!("{}::{}", first.to_string_lossy(), second.to_string_lossy());
    let machine = machine_with_variables(&[("PATH", path_text.as_str())]);
    assert_eq!(
        find_program_on_the_search_path(&machine, "tool"),
        Some(expected)
    );
    assert_eq!(find_program_on_the_search_path(&machine, "absent"), None);
    assert_eq!(
        find_program_on_the_search_path(&machine, "a-directory"),
        None
    );

    let without_path = machine_with_variables(&[]);
    assert_eq!(find_program_on_the_search_path(&without_path, "tool"), None);
}

/// The cancellation switch starts unended and stays ended once set.
#[test]
fn cancellation_switch_reports_its_state() {
    let cancellation = ChildCancellation::new();
    assert!(!cancellation.is_ended());
    assert!(!ChildCancellation::default().is_ended());
    cancellation.end_children();
    assert!(cancellation.is_ended());
    cancellation.end_children();
    assert!(cancellation.is_ended());
}

/// The child runner returns both streams of a successful command and gives no result for failures.
#[test]
fn child_runner_keeps_only_successful_utf8_output() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);
    let folder: std::path::PathBuf = scratch.dir("work");

    scratch.write_stand_in(
        "ok",
        "printf '%s\\n' 'out line'\nprintf '%s\\n' 'err line' >&2\n",
    );
    let ok_output = run_a_child_command("ok", &[], &folder, &machine, timeout, &cancellation)
        .expect("successful command output");
    assert_eq!(ok_output.stdout, "out line\n");
    assert_eq!(ok_output.stderr, "err line\n");

    scratch.write_stand_in(
        "closed-stdin",
        "if read line; then echo got; else echo closed; fi\n",
    );
    let closed_stdin_output = run_a_child_command(
        "closed-stdin",
        &[],
        &folder,
        &machine,
        timeout,
        &cancellation,
    )
    .expect("command whose stdin is null");
    assert_eq!(closed_stdin_output.stdout, "closed\n");

    scratch.write_stand_in("fixture-var", "printf '%s\\n' \"$FIXTURE_VALUE\"\n");
    let with_var = scratch.machine_with_bin_and(&[("FIXTURE_VALUE", "from-snapshot")]);
    let fixture_output = run_a_child_command(
        "fixture-var",
        &[],
        &folder,
        &with_var,
        timeout,
        &cancellation,
    )
    .expect("command with snapshot variable");
    assert_eq!(fixture_output.stdout, "from-snapshot\n");

    scratch.write_stand_in("failing", "echo failing >&2\nexit 1\n");
    assert_eq!(
        run_a_child_command("failing", &[], &folder, &machine, timeout, &cancellation),
        None
    );

    let bad_out: std::path::PathBuf = scratch.write_file("bad-out.bin", "");
    write_bytes(&bad_out, &[0xff, 0xfe]);
    scratch.write_stand_in(
        "bad-stdout",
        &format!("exec /bin/cat '{}'\n", bad_out.display()),
    );
    assert_eq!(
        run_a_child_command("bad-stdout", &[], &folder, &machine, timeout, &cancellation),
        None
    );

    let bad_err: std::path::PathBuf = scratch.write_file("bad-err.bin", "");
    write_bytes(&bad_err, &[0xff, 0xfe]);
    scratch.write_stand_in(
        "bad-stderr",
        &format!("exec /bin/cat '{}' >&2\n", bad_err.display()),
    );
    assert_eq!(
        run_a_child_command("bad-stderr", &[], &folder, &machine, timeout, &cancellation),
        None
    );

    assert_eq!(
        run_a_child_command(
            "no-such-program",
            &[],
            &folder,
            &machine,
            timeout,
            &cancellation
        ),
        None
    );
}

/// A command past its time limit or one whose cancellation is set returns no result and leaves no child running.
#[test]
fn child_runner_ends_on_timeout_and_cancellation() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let folder: std::path::PathBuf = scratch.dir("work");
    scratch.write_stand_in("slow", "exec /bin/sleep 30\n");

    let timeout_cancellation = ChildCancellation::new();
    let timeout_started: Instant = Instant::now();
    assert_eq!(
        run_a_child_command(
            "slow",
            &[],
            &folder,
            &machine,
            Duration::from_millis(150),
            &timeout_cancellation,
        ),
        None
    );
    assert!(timeout_started.elapsed() < CANCELLABLE_LIMIT);

    let cancellation = ChildCancellation::new();
    let ender = cancellation.clone();
    let ender_thread = thread::spawn(move || {
        thread::sleep(SHORT_WAIT);
        ender.end_children();
    });
    let cancel_started: Instant = Instant::now();
    assert_eq!(
        run_a_child_command(
            "slow",
            &[],
            &folder,
            &machine,
            CANCELLABLE_LIMIT,
            &cancellation
        ),
        None
    );
    assert!(cancel_started.elapsed() < CANCELLABLE_LIMIT);
    ender_thread.join().expect("ender thread ends");

    let marker: std::path::PathBuf = scratch.path().join("cancelled-ran");
    scratch.write_stand_in(
        "never-runs",
        &format!("echo ran > '{}'\n", marker.display()),
    );
    let already_cancelled = ChildCancellation::new();
    already_cancelled.end_children();
    assert_eq!(
        run_a_child_command(
            "never-runs",
            &[],
            &folder,
            &machine,
            Duration::from_secs(2),
            &already_cancelled,
        ),
        None
    );
    assert!(!marker.exists());
}

/// The ordered runner tries each command in list order and stops at the first success.
#[test]
fn ordered_commands_try_each_fallback_in_turn() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let folder: std::path::PathBuf = scratch.dir("work");
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);
    let first_marker: std::path::PathBuf = scratch.path().join("first-ran");
    let second_marker: std::path::PathBuf = scratch.path().join("second-ran");
    let third_marker: std::path::PathBuf = scratch.path().join("third-ran");
    scratch.write_stand_in(
        "first",
        &format!(
            "echo ran > '{}'\necho first-failed >&2\nexit 1\n",
            first_marker.display()
        ),
    );
    scratch.write_stand_in(
        "second",
        &format!("echo ran > '{}'\necho second-ok\n", second_marker.display()),
    );
    scratch.write_stand_in(
        "third",
        &format!("echo ran > '{}'\necho third-ok\n", third_marker.display()),
    );

    let commands: [&[&str]; 4] = [&[""], &["first"], &["second"], &["third"]];
    let output = try_tool_commands_in_order(&commands, &folder, &machine, timeout, &cancellation)
        .expect("second command answers");
    assert_eq!(output.stdout, "second-ok\n");
    assert!(first_marker.exists());
    assert!(second_marker.exists());
    assert!(!third_marker.exists());

    assert_eq!(
        try_tool_commands_in_order(
            &[&["first"], &["missing"]],
            &folder,
            &machine,
            timeout,
            &cancellation,
        ),
        None
    );
    assert_eq!(
        try_tool_commands_in_order(&[], &folder, &machine, timeout, &cancellation),
        None
    );

    let ended = ChildCancellation::new();
    ended.end_children();
    let fresh_marker: std::path::PathBuf = scratch.path().join("ended-ran");
    scratch.write_stand_in(
        "ended-check",
        &format!("echo ran > '{}'\n", fresh_marker.display()),
    );
    assert_eq!(
        try_tool_commands_in_order(&[&["ended-check"]], &folder, &machine, timeout, &ended,),
        None
    );
    assert!(!fresh_marker.exists());
}

/// The C output parser picks the first semantic version word and the compiler hint Starship checks first.
#[test]
fn c_compiler_output_parser_handles_each_hint_shape() {
    let gcc = parse_c_compiler_output(
        "cc (GCC) 16.2.1 20250101\nCopyright (C) Free Software Foundation, Inc.\n",
    )
    .expect("gcc output has a version");
    assert_eq!(gcc.version, "16.2.1");
    assert_eq!(gcc.compiler, Some(CCompilerName::Gcc));
    assert_eq!(gcc.starship_text(), "v16.2.1-gcc");
    assert_eq!(CCompilerName::Gcc.starship_text(), "gcc");

    let clang = parse_c_compiler_output("clang version 18.1.8\nTarget: x86_64\n")
        .expect("clang output has a version");
    assert_eq!(clang.version, "18.1.8");
    assert_eq!(clang.compiler, Some(CCompilerName::Clang));
    assert_eq!(clang.starship_text(), "v18.1.8-clang");
    assert_eq!(CCompilerName::Clang.starship_text(), "clang");

    let both = parse_c_compiler_output("clang 1.2.3 Free Software Foundation")
        .expect("both hints present");
    assert_eq!(both.compiler, Some(CCompilerName::Clang));

    let no_hint = parse_c_compiler_output("some-compiler 2.0.0\n").expect("version present");
    assert_eq!(no_hint.compiler, None);
    assert_eq!(no_hint.starship_text(), "v2.0.0");

    assert_eq!(parse_c_compiler_output("some-compiler unknown\n"), None);
    assert_eq!(parse_c_compiler_output("version 1.2 only\n"), None);
}

/// The C reader tries cc,
/// then gcc,
/// then clang,
/// and stops at the first successful command.
#[test]
fn c_compiler_reader_tries_each_command_in_turn() {
    let scratch = ScratchFolder::new();
    let machine = scratch.machine_with_bin();
    let folder: std::path::PathBuf = scratch.dir("c-project");
    let (cancellation, timeout): (ChildCancellation, Duration) = fresh_cancellation(2000);
    let clang_marker: std::path::PathBuf = scratch.path().join("clang-ran");
    scratch.write_stand_in("cc", "echo cc is broken >&2\nexit 1\n");
    scratch.write_stand_in(
        "gcc",
        "echo 'gcc (GCC) 16.2.1'\necho 'Free Software Foundation' >&2\n",
    );
    scratch.write_stand_in(
        "clang",
        &format!(
            "echo ran > '{}'\necho 'clang version 18.1.8'\n",
            clang_marker.display()
        ),
    );

    let gcc = read_the_c_compiler_version(&folder, &machine, timeout, &cancellation)
        .expect("gcc answers");
    assert_eq!(gcc.version, "16.2.1");
    assert_eq!(gcc.compiler, None);
    assert_eq!(gcc.starship_text(), "v16.2.1");
    assert!(!clang_marker.exists());

    // A cc that succeeds stops before gcc and clang.
    scratch.write_stand_in("cc", "echo 'cc (GCC) 1.0.0 Free Software Foundation'\n");
    let cc =
        read_the_c_compiler_version(&folder, &machine, timeout, &cancellation).expect("cc answers");
    assert_eq!(cc.version, "1.0.0");
    assert_eq!(cc.compiler, Some(CCompilerName::Gcc));
    assert_eq!(cc.starship_text(), "v1.0.0-gcc");

    scratch.write_stand_in("cc", "exit 1\n");
    scratch.write_stand_in("gcc", "exit 1\n");
    scratch.write_stand_in("clang", "echo 'clang version 19.0.0'\n");
    let clang = read_the_c_compiler_version(&folder, &machine, timeout, &cancellation)
        .expect("clang answers");
    assert_eq!(clang.version, "19.0.0");
    assert_eq!(clang.compiler, Some(CCompilerName::Clang));

    scratch.write_stand_in("clang", "exit 1\n");
    assert_eq!(
        read_the_c_compiler_version(&folder, &machine, timeout, &cancellation),
        None
    );
}

/// The Gradle properties parser takes the distribution file name after the last slash and the part before the last hyphen.
#[test]
fn gradle_properties_parser_handles_each_shape() {
    let example = "distributionBase=GRADLE_USER_HOME\ndistributionPath=wrapper/dists\ndistributionUrl=https\\://services.gradle.org/distributions/gradle-7.5.1-bin.zip\nzipStoreBase=GRADLE_USER_HOME\n";
    assert_eq!(
        parse_gradle_version_from_properties(example).as_deref(),
        Some("7.5.1")
    );
    assert_eq!(parse_gradle_version_from_properties("other=1\n"), None);
    assert_eq!(
        parse_gradle_version_from_properties("distributionUrl=gradle-7.5.1-bin.zip\n"),
        None
    );
    assert_eq!(
        parse_gradle_version_from_properties("distributionUrl=https://host/not-gradle-7.5.1.zip\n"),
        None
    );
    assert_eq!(
        parse_gradle_version_from_properties("distributionUrl=https://host/gradle-7.5.1.zip\n"),
        None
    );
}

/// The Gradle reader reads a wrapper only when the working folder has a gradle child,
/// and walks ancestors when asked.
#[test]
fn gradle_reader_honors_gradle_folder_and_recursion() {
    let scratch = ScratchFolder::new();
    let wrapper_text =
        "distributionUrl=https\\://services.gradle.org/distributions/gradle-9.8.1-bin.zip\n";

    let with_gradle: std::path::PathBuf = scratch.dir("with-gradle");
    fs::create_dir(with_gradle.join("gradle")).expect("make gradle folder");
    write_file(
        &with_gradle.join("gradle/wrapper/gradle-wrapper.properties"),
        wrapper_text,
    );
    assert_eq!(
        read_the_gradle_version(&with_gradle, false).as_deref(),
        Some("v9.8.1")
    );

    let without_wrapper: std::path::PathBuf = scratch.dir("without-wrapper");
    write_file(&without_wrapper.join("build.gradle"), "version = '1.0.0'\n");
    assert_eq!(read_the_gradle_version(&without_wrapper, false), None);

    let wrapper_store: std::path::PathBuf = scratch.dir("wrapper-store");
    write_file(
        &wrapper_store.join("wrapper/gradle-wrapper.properties"),
        wrapper_text,
    );
    let linked: std::path::PathBuf = scratch.dir("linked-gradle");
    symlink(&wrapper_store, linked.join("gradle")).expect("link gradle folder");
    assert_eq!(
        read_the_gradle_version(&linked, false).as_deref(),
        Some("v9.8.1")
    );

    let ancestor: std::path::PathBuf = scratch.dir("ancestor");
    write_file(
        &ancestor.join("gradle/wrapper/gradle-wrapper.properties"),
        wrapper_text,
    );
    let child: std::path::PathBuf = scratch.dir("ancestor/child");
    assert_eq!(read_the_gradle_version(&child, false), None);
    assert_eq!(
        read_the_gradle_version(&child, true).as_deref(),
        Some("v9.8.1")
    );

    let malformed: std::path::PathBuf = scratch.dir("malformed-wrapper");
    fs::create_dir(malformed.join("gradle")).expect("make gradle folder");
    write_file(
        &malformed.join("gradle/wrapper/gradle-wrapper.properties"),
        "other=1\n",
    );
    assert_eq!(read_the_gradle_version(&malformed, false), None);

    let unreadable: std::path::PathBuf = scratch.dir("unreadable-folder");
    assert_eq!(
        read_the_gradle_version(&unreadable.join("missing"), false),
        None
    );
}
