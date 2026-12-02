//! What:
//! The completion marker the `android-sdk` route writes,
//! and the rule that it is the last thing the install writes:
//! a copy whose package step ended carries it,
//! and a copy whose install was ended before it carries none.
//! Why:
//! `prune --toolchain` deletes an Android version directory only when it carries this marker
//! (`the_version_directories_under_the_toolchain_root_tests`),
//! so a marker written before the last write would make that prune take a half-written copy for a finished one.
//! The controls here end the install at each of the two points that matter:
//! before the package step writes anything,
//! and after a copy was marked by an earlier install of the same version.
//! Every control runs against the recording fake runner and a disposable scope,
//! so nothing reaches a real program,
//! the real network or the real home.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::archive_staging::{
    COMPLETE_MARKER,
    has_complete_marker,
};
use super::fakes::Rig;
use super::hash::sha256_hex;
use super::install::install_tool;
use super::layout::tool_install_dir;
use super::model::{
    Artifact,
    LockedTool,
};

/// What:
/// The version directory the rig's `android-sdk` row installs into,
/// which the rig's lock pins at `23.0`.
/// Why:
/// The controls state the path themselves rather than reading it back from the install,
/// so a control proves the layout instead of agreeing with the code that builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionDir(rig: Rig): string { return join(rig.scope.toolchainRoot, 'android-sdk', '23.0'); }
/// ```
fn version_dir(rig: &Rig) -> PathBuf {
    let tool: LockedTool = rig.tool("android-sdk");
    return tool_install_dir(&rig.scope.toolchain_root, "android-sdk", &tool.version)
        .expect("a plain directory name");
}

/// What:
/// Serves `body` as the locked command-line tools archive of the rig's `android-sdk` row,
/// with the SHA-256 of exactly those bytes in the row's artifact.
/// Why:
/// The route verifies the download against the lock before it unpacks anything,
/// so a control that served bytes under the sample lock's made-up digest would stop at the download
/// and never reach the package step it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveTheArchive(rig: Rig, body: Uint8Array): void {
///   rig.http.serve('https://example.invalid/android-sdk/download.tar.gz', body);
///   rig.lock.tools.find((t) => t.id === 'android-sdk').artifacts = { 'linux-x64': { url, sha256: sha256Hex(body) } };
/// }
/// ```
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

/// What:
/// The unpacking this route runs,
/// as the stand-in that writes the `cmdline-tools` directory the route renames into the version directory.
/// Why:
/// The real archive holds a top-level `cmdline-tools` directory with the `android` command in it;
/// a stand-in that unpacked nothing would send the route to its own failure before the package step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unpackingTheTools(): (request: RunRequest) => void { ... write join(--directory, 'cmdline-tools', 'bin', 'android') ... }
/// ```
fn unpacking_the_tools() -> Box<dyn Fn(&super::runner::RunRequest)> {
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
        fs::write(tools_bin.join("android"), b"#!/bin/sh\n").expect("write the android command");
    });
}

/// What:
/// The path of the marker inside `directory`.
/// Why:
/// Three controls read it or plant it,
/// and one spelling keeps them from disagreeing with each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markerOf(directory: string): string { return join(directory, '.mpm-shadow-installed'); }
/// ```
fn marker_of(directory: &Path) -> PathBuf {
    return directory.join(COMPLETE_MARKER);
}

/// A `rig` whose `android-sdk` row installs from bytes the fake network serves.
fn rig_with_the_archive(body: &[u8]) -> Rig {
    let mut rig: Rig = Rig::new();
    serve_the_command_line_tools_archive(&mut rig, body);
    return rig;
}

/// What:
/// A finished package step writes the marker,
/// and it is written after that step rather than before it.
/// Why:
/// The effect below runs when the package step is received,
/// which is the last thing the route writes before the marker:
/// a marker already on disk there would be one a process killed during the step would leave behind,
/// and `prune --toolchain` would take that half copy for a finished one.
#[test]
fn a_finished_android_install_writes_the_marker_after_its_package_step() {
    let rig: Rig = rig_with_the_archive(b"the bytes the command-line tools' archive holds");
    rig.runner.on("tar", unpacking_the_tools());
    let directory: PathBuf = version_dir(&rig);
    // What: the check the package step makes, run at the instant that step starts.
    // Why: the marker this install writes comes after the step, so nothing may be on disk at that instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.runner.on('android sdk install', () => { assert(!existsSync(markerOf(directory))); assert(existsSync(join(directory, 'cmdline-tools', '23.0'))); });
    // ```
    let at_the_step: PathBuf = directory.clone();
    rig.runner.on(
        "android sdk install",
        Box::new(move |_| {
            assert!(
                !has_complete_marker(&at_the_step),
                "no marker stands while the package step runs, because the step is the last thing the install writes"
            );
            assert!(
                at_the_step.join("cmdline-tools").join("23.0").is_dir(),
                "the command-line tools were published before the package step ran"
            );
        }),
    );
    rig.runner.answer("android sdk install", "", 0);
    let tool: LockedTool = rig.tool("android-sdk");

    install_tool(&rig.context(), &tool).expect("the install finished");

    assert!(
        has_complete_marker(&directory),
        "a package step that ended leaves the marker at {}",
        marker_of(&directory).display()
    );
    let text: String = fs::read_to_string(marker_of(&directory)).expect("the marker is readable");
    assert_eq!(
        text,
        format!("android-sdk {}\n", tool.version),
        "the marker names the tool and the version whose package step ended"
    );
    assert_eq!(
        rig.runner
            .lines()
            .last()
            .map(|line| return line.starts_with("android sdk install")),
        Some(true),
        "the package step is the last program this install starts, so the marker can only follow it"
    );
}

/// What:
/// An install whose package step fails leaves the copy unmarked.
/// Why:
/// This is the state a process killed at any instruction of the step leaves,
/// and it is the state `prune --toolchain` keeps:
/// the marker is the only record the route leaves that the step ended,
/// so an unmarked copy is one no run may call finished.
#[test]
fn an_android_install_that_ends_before_the_marker_leaves_the_copy_unmarked() {
    let rig: Rig = rig_with_the_archive(b"the bytes the command-line tools' archive holds");
    rig.runner.on("tar", unpacking_the_tools());
    // What: the failure a stand-in reports when the package step does not end.
    // Why: this text stands for no real program's output, so it says nothing about what the SDK manager prints.
    rig.runner.answer_streams(
        "android sdk install",
        "",
        "the package step ended before its packages were fetched",
        1,
    );
    let tool: LockedTool = rig.tool("android-sdk");
    let directory: PathBuf = version_dir(&rig);

    install_tool(&rig.context(), &tool).expect_err("the package step failed");

    assert!(
        directory.join("cmdline-tools").join("23.0").is_dir(),
        "the tools the install published before the step are a copy a person can see"
    );
    assert!(
        !has_complete_marker(&directory),
        "a package step that did not end writes no marker, so the copy stays unjudged by the prune"
    );
}

/// What:
/// A re-install of a marked version takes the marker away before it changes anything in the version directory,
/// so a re-install ended before its own marker leaves the copy unmarked rather than marked and half rewritten.
/// Why:
/// The version directory keeps the packages an earlier install fetched,
/// and this route renames a fresh `cmdline-tools/<version>` over the old one:
/// a marker left standing from the earlier install would say the step ended
/// while the copy is exactly the one an install is writing.
#[test]
fn a_reinstall_that_ends_before_the_marker_leaves_no_marker_behind() {
    let rig: Rig = rig_with_the_archive(b"the bytes the command-line tools' archive holds");
    rig.runner.on("tar", unpacking_the_tools());
    // What: the failure a stand-in reports when the package step does not end.
    // Why: this text stands for no real program's output, so it says nothing about what the SDK manager prints.
    rig.runner.answer_streams(
        "android sdk install",
        "",
        "the package step ended before its packages were fetched",
        1,
    );
    let tool: LockedTool = rig.tool("android-sdk");
    let directory: PathBuf = version_dir(&rig);
    fs::create_dir_all(&directory).expect("make the version directory");
    fs::write(
        marker_of(&directory),
        format!("android-sdk {}\n", tool.version),
    )
    .expect("plant the marker of the earlier install");
    assert!(has_complete_marker(&directory), "the copy starts marked");

    install_tool(&rig.context(), &tool).expect_err("the package step failed");

    assert!(
        !has_complete_marker(&directory),
        "the marker of the earlier install is gone once this install starts writing, so the half-rewritten copy is unjudged"
    );
}
