//! What:
//! What an `android-sdk` copy a package step did not finish is read as,
//! by `list` and by the install that follows it,
//! when the step had already placed every program the row declares before it ended.
//! Why:
//! `observe_android_sdk` judges a copy from the command-line tools' directory and the programs the row declares,
//! and the programs come from the packages the row names:
//! the last package a row names can hold the last program it declares,
//! so a step that failed after that program landed left a copy every declared program is in,
//! and nothing in that copy showed the step did not end (the second limit issue 6695 left).
//! The SDK keeps one record of its own per package:
//! a `package.xml` written into that package's directory beside the files it placed,
//! and the newest file in every package directory of the copy `sdkmanager` left on a machine of this project
//! (`platform-tools`,
//! `platforms/android-37.0`,
//! `build-tools/37.0.0`,
//! `ndk/30.0.16248370`,
//! `cmdline-tools/latest`
//! and `emulator`,
//! probed 2026-12-01).
//! So a package the step did not finish has its directory and no `package.xml`,
//! and that is what these controls read.
//!
//! Nothing here reads the completion marker,
//! which the decision of 2026-11-30T20:54:38-05:00 keeps for `prune --toolchain` alone,
//! and that decision is the coordinating session's taking with the owner's veto open,
//! never an answer of the owner's
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "The shadow tools' later questions:
//! what the session takes,
//! with the owner's veto open").
//! The copy these controls plant is the state such a step leaves:
//! the command-line tools unpacked,
//! the packages that landed,
//! and no marker.
//!
//! Every control runs against the recording fake runner and a disposable scope,
//! so nothing reached a real program,
//! the real network or the real home.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::archive_staging::has_complete_marker;
use super::fakes::{
    Rig,
    write_executable,
};
use super::hash::sha256_hex;
use super::install::install_tool;
use super::layout::tool_install_dir;
use super::model::{
    Artifact,
    LockedTool,
};
use super::observe::observe_tool;
use super::runner::RunRequest;
use super::sync::sync_tools;

/// The file the SDK writes into a package's directory when it has installed that package.
///
/// The text of a real one begins as the constant below and goes on with the license and archive elements;
/// only the file's presence is read here.
/// Captured 2026-12-01 from `platform-tools/package.xml` of the copy `sdkmanager` left on this project's machine.
const SDK_PACKAGE_RECORD: &str = "package.xml";

/// The first lines of the record a real package's installation leaves.
/// Copied from that same capture,
/// because a stand-in that stood for this file with a made-up text would not be the form the SDK writes;
/// only presence is read,
/// so the copy stops where the captured file's license elements begin.
const A_RECORD_THE_SDK_WROTE: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
    "<ns2:repository xmlns:ns2=\"http://schemas.android.com/repository/android/common/02\" ",
    "xmlns:ns3=\"http://schemas.android.com/repository/android/common/01\">\n",
    "  <localPackage path=\"platform-tools\" obsolete=\"false\">\n",
    "  </localPackage>\n",
    "</ns2:repository>\n"
);

/// The version directory the rig's `android-sdk` row installs into,
/// which the sample lock pins at `23.0`.
fn version_dir(rig: &Rig) -> PathBuf {
    let tool: LockedTool = rig.tool("android-sdk");
    return tool_install_dir(&rig.scope.toolchain_root, "android-sdk", &tool.version)
        .expect("a plain directory name");
}

/// Serves `body` as the locked command-line tools archive of the rig's `android-sdk` row.
///
/// The route verifies the download against the lock before it unpacks anything,
/// so a control that served bytes under the sample lock's made-up digest would stop at the download and never reach the
/// package step.
fn serve_the_command_line_tools_archive(
    rig: &mut Rig,
    body: &[u8],
) {
    let url: String = "https://example.invalid/android-sdk/download.tar.gz".to_string();
    rig.http.serve(&url, body);
    let tool = rig
        .lock
        .tools
        .iter_mut()
        .find(|candidate| return candidate.declaration.id == "android-sdk")
        .expect("the sample lock holds the row");
    tool.artifacts = vec![(
        rig.host.platform.clone(),
        Artifact {
            url: url.clone(),
            sha256: sha256_hex(body),
        },
    )];
}

/// The unpacking this route runs,
/// as the stand-in that writes the `cmdline-tools` directory the route renames into the version directory.
///
/// The real archive holds a top-level `cmdline-tools` directory with the `android` command in it.
fn unpacking_the_tools() -> Box<dyn Fn(&RunRequest)> {
    return Box::new(|request| {
        let position: usize = request
            .args
            .iter()
            .position(|argument| return argument == "--directory")
            .expect("a directory");
        let tools_bin: PathBuf = PathBuf::from(&request.args[position + 1])
            .join("cmdline-tools")
            .join("bin");
        fs::create_dir_all(&tools_bin).expect("unpack the command-line tools");
        write_executable(&tools_bin.join("android"));
        // What: the tools command line the archive also holds, which the row declares.
        // Why: `sdkmanager` is a program the sample lock names, so a copy without it is short of a declared program
        //  for a reason that is not this file's subject.
        write_executable(&tools_bin.join("sdkmanager"));
    });
}

/// What:
/// The state the package step leaves in the version directory once it has placed both packages the sample lock names:
/// the platform's files and `adb`,
/// which is the last program the row declares.
/// Why:
/// Both packages land before the step ends,
/// so a step that ends badly after them leaves every declared program in place,
/// which is the state no reader can tell from a finished one unless it asks for the SDK's own record of a package.
/// `recorded` decides whether the SDK's record of each package is written,
/// which is what the SDK does at the end of installing that package.
fn the_step_places_both_packages(
    sdk_root: &Path,
    recorded: bool,
) {
    let platform: PathBuf = sdk_root.join("platforms").join("android-37.0");
    fs::create_dir_all(&platform).expect("make the platform's directory");
    fs::write(platform.join("android.jar"), b"").expect("write the platform's jar");
    let tools: PathBuf = sdk_root.join("platform-tools");
    fs::create_dir_all(&tools).expect("make the platform tools' directory");
    write_executable(&tools.join("adb"));
    if !recorded {
        return;
    }
    for directory in [&platform, &tools] {
        fs::write(directory.join(SDK_PACKAGE_RECORD), A_RECORD_THE_SDK_WROTE)
            .expect("write the SDK's record of the package");
    }
}

/// A `rig` whose `android-sdk` row installs from bytes the fake network serves,
/// with the tools' unpacking stood in.
fn a_rig_whose_archive_is_served() -> Rig {
    let mut rig: Rig = Rig::new();
    serve_the_command_line_tools_archive(
        &mut rig,
        b"the bytes the command-line tools' archive holds",
    );
    rig.runner.on("tar", unpacking_the_tools());
    return rig;
}

/// What:
/// The command-line tools the row's unpacking leaves:
/// `cmdline-tools/<version>/bin`,
/// with the programs the row declares beside the tools' own command.
/// Why:
/// `sdkmanager` is the row's own declaration and lives in that directory in every copy,
/// so a control that is about the packages has to have it there or the copy is short of a declared program for a reason
/// of its own.
fn the_tools_are_unpacked(directory: &Path) {
    let tools: PathBuf = directory.join("cmdline-tools").join("23.0").join("bin");
    fs::create_dir_all(&tools).expect("make the command-line tools' directory");
    write_executable(&tools.join("android"));
    write_executable(&tools.join("sdkmanager"));
}

/// What:
/// A package step that ends badly after both packages landed ends the install with a failure,
/// and no marker is written.
/// Why:
/// This is the invariant the copy below is read against:
/// the step's own failure is the install's failure,
/// and the record `prune --toolchain` reads is written only by a step that ended well.
/// The control starts green:
/// the route returned the step's failure and wrote no marker before this branch,
/// and it is here so a later change cannot lose that.
#[test]
fn a_package_step_that_failed_after_its_last_program_landed_ends_the_install_with_a_failure() {
    let rig: Rig = a_rig_whose_archive_is_served();
    let directory: PathBuf = version_dir(&rig);
    let sdk_root: PathBuf = directory.clone();
    rig.runner.on(
        "android sdk install",
        Box::new(move |_| {
            the_step_places_both_packages(&sdk_root, false);
        }),
    );
    // What: the failure a stand-in reports when the package step does not end.
    // Why: this text stands for no real program's output, so it says nothing about what the SDK manager prints.
    rig.runner.answer_streams(
        "android sdk install",
        "",
        "the package step ended before its packages were fetched",
        1,
    );
    let tool: LockedTool = rig.tool("android-sdk");

    let error = install_tool(&rig.context(), &tool).expect_err("the package step failed");

    assert!(
        error
            .text()
            .contains("android sdk install failed for android-sdk"),
        "the install's failure is the package step's own: {error}"
    );
    assert!(
        directory.join("platform-tools").join("adb").is_file(),
        "the packages that landed before the step failed are a copy a person can see"
    );
    assert!(
        !has_complete_marker(&directory),
        "a package step that did not end writes no marker, so the prune keeps the copy"
    );
}

/// What:
/// The copy that step left is not an installed tool:
/// `list` reads it as drift,
/// not as `ok`.
/// Why:
/// Every declared program is in it,
/// so the programs alone say installed;
/// the SDK's record of the `platform-tools` package is what a step that ended writes and this one did not.
/// The rule lives in the observer `list` and the install's own result share,
/// so one control covers both.
#[test]
fn the_copy_that_step_left_is_not_an_installed_tool() {
    let rig: Rig = a_rig_whose_archive_is_served();
    let directory: PathBuf = version_dir(&rig);
    let sdk_root: PathBuf = directory.clone();
    rig.runner.on(
        "android sdk install",
        Box::new(move |_| {
            the_step_places_both_packages(&sdk_root, false);
        }),
    );
    rig.runner.answer_streams(
        "android sdk install",
        "",
        "the package step ended before its packages were fetched",
        1,
    );
    let tool: LockedTool = rig.tool("android-sdk");
    install_tool(&rig.context(), &tool).expect_err("the package step failed");

    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the copy holds every declared program and no record of its `platform-tools` package, so the step that left \
         it did not end"
    );
}

/// What:
/// The install that follows that copy runs the package step again rather than counting the copy as unchanged,
/// and its result carries no failure of its own.
/// Why:
/// This is the second thing a person reads:
/// an install that counts a copy a failed step left as unchanged ends 0 and reports a broken SDK as healthy,
/// which is the shape issue 6682 fixed for the `cargo-git` route.
#[test]
fn the_install_over_that_copy_runs_the_package_step_again() {
    let mut rig: Rig = a_rig_whose_archive_is_served();
    // What: the one row this control is about, so the sync installs nothing else.
    // Why: a sync walks every row of the lock, and the sample lock holds the other routes as well.
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "android-sdk");
    let directory: PathBuf = version_dir(&rig);
    // What: the copy a killed or failed package step leaves, planted as the files it wrote.
    // Why: the install that follows it is what reads the copy, and no package step has to run before that read.
    the_tools_are_unpacked(&directory);
    the_step_places_both_packages(&directory, false);
    let sdk_root: PathBuf = directory.clone();
    rig.runner.on(
        "android sdk install",
        Box::new(move |_| {
            the_step_places_both_packages(&sdk_root, true);
        }),
    );

    let report = sync_tools(&rig.context(), None);

    assert!(
        report.unchanged.is_empty(),
        "a copy no package record vouches for is not an unchanged install: {:?}",
        report.unchanged
    );
    assert_eq!(
        report.installed,
        vec!["android-sdk".to_string()],
        "the package step ran again and the install ended well"
    );
    assert!(
        report.failed.is_empty(),
        "a step that ended well leaves no failure: {:?}",
        report.failed
    );
    assert!(
        has_complete_marker(&directory),
        "the install that ran the step again wrote the marker that step's end carries"
    );
}

/// What:
/// The positive control the two controls above are read against:
/// a copy whose every package the SDK recorded is an installed tool.
/// Why:
/// Without it,
/// a rule that read every Android copy as absent would pass both of them.
/// It is also what a copy an install finished holds,
/// and what the copy `sdkmanager` left outside this route holds,
/// so a machine whose SDK is there keeps reading `ok` after this change.
#[test]
fn a_copy_whose_every_package_the_sdk_recorded_is_an_installed_tool() {
    let rig: Rig = a_rig_whose_archive_is_served();
    let directory: PathBuf = version_dir(&rig);
    the_tools_are_unpacked(&directory);
    the_step_places_both_packages(&directory, true);
    let tool: LockedTool = rig.tool("android-sdk");

    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("23.0".to_string()),
        "the SDK recorded both packages the row names, so the copy is an install"
    );
    assert!(
        !has_complete_marker(&directory),
        "this control plants no marker, so the reader that says installed asked the packages and not the marker"
    );
}
