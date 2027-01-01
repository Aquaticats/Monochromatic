//! What:
//! Process-level tests of the `du` total shortcut:
//! a folder that is the root of its own file system answers from the file system without starting the real tool,
//! an option the shortcut does not reproduce reaches the real tool unchanged,
//! and a plain folder's summarized total matches the real `du` exactly.
//! Why:
//! Only a real process shows that the built shadow answers before the real tool's lookup result is started,
//! that its standard error says where the size came from,
//! and that the other `du` commands keep their old output.
//! The mount-based nested-root case and the small-file-system measurement run in a container
//! (`pants --no-pantsd export-codegen //package/search-shadow/cli:test.container`),
//! because a test on this host cannot mount its own file system without privilege.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // du-total.integration.test.ts
//! const result = spawnSync(path.join(shadowDirectory, 'du'), ['-s', '-B1', '/'], { env });
//! expect(result.stdout).toMatch(/^\d+\t\/\n$/);
//! ```

use monochromatic_empty_home as _;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// Imports the file-system module to make the fixture folder and the shadow link.
use std::fs;

/// Imports the borrowed and owned path types.
use std::path::PathBuf;

/// Imports `Command` (start the shadow or the real tool) and `Output` (its collected result).
use std::process::{
    Command,
    Output,
};

/// What:
/// `const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");` is the freshly built binary under test.
/// Why:
/// The test must run the real shadow,
/// not a copy from another tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_EXECUTABLE = path.resolve('target/release/search-shadow');
/// ```
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// What:
/// `struct World` holds one test's scratch folder,
/// the shadow link folder and the stand-in real tool folder.
/// Why:
/// Every test needs its own folders and a `PATH` that puts the shadow first and nothing of this machine's own shadows
/// in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { scratch: TempDir; shadow: string; real: string; home: string };
/// ```
struct World {
    /// The temporary folder removed when the test ends.
    scratch: tempfile::TempDir,
    /// The folder holding the `du` symbol link to the built shadow.
    shadow_directory: PathBuf,
    /// The folder holding the stand-in real `du` script.
    real_directory: PathBuf,
    /// A home folder of the test's own,
    /// so no account folder is read.
    home: PathBuf,
}

/// What:
/// `fn make_world() -> World` makes the scratch folders,
/// the `du` shadow link and a stand-in real `du` that prints `WALKED` and exits 99 if the shadow ever starts it.
/// Why:
/// A marker on standard output proves at a glance whether the real tool ran,
/// and its quick exit means a bug finds the failure instead of walking this machine's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): World { ...; writeProgram(join(real, 'du'), '#!/bin/sh\necho WALKED\nexit 99\n'); }
/// ```
fn make_world() -> World {
    let scratch: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let shadow_directory: PathBuf = scratch.path().join("shadow");
    let real_directory: PathBuf = scratch.path().join("real");
    let home: PathBuf = scratch.path().join("home");
    fs::create_dir(&shadow_directory).expect("make the shadow folder");
    fs::create_dir(&real_directory).expect("make the real-tool folder");
    fs::create_dir(&home).expect("make the home folder");
    std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join("du"))
        .expect("make the shadow du link");
    through_a_child_process::write_program(
        &real_directory.join("du"),
        b"#!/bin/sh\necho WALKED\nexit 99\n",
    );
    return World {
        scratch,
        shadow_directory,
        real_directory,
        home,
    };
}

/// What:
/// `fn run(world, arguments, include_stand_in) -> Output` starts the shadow's `du` link in the scratch folder.
/// `include_stand_in` puts the stand-in real `du` before `/usr/bin` on PATH when true,
/// and leaves the real `/usr/bin/du` in place when false.
/// Why:
/// A test that expects the shortcut to answer must see the stand-in stay unrun,
/// while a test comparing against the real tool needs it reachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(world: World, args: string[], includeStandIn: boolean): Output { ... }
/// ```
fn run(
    world: &World,
    arguments: &[&str],
    include_stand_in: bool,
) -> Output {
    let mut path: String = world.shadow_directory.display().to_string();
    if include_stand_in {
        path.push(':');
        path.push_str(&world.real_directory.display().to_string());
    }
    path.push_str(":/usr/bin:/bin");
    let output: Output = Command::new(world.shadow_directory.join("du"))
        .args(arguments)
        .current_dir(world.scratch.path())
        .env_clear()
        .env("PATH", path)
        .env("HOME", &world.home)
        .output()
        .expect("start the shadowed du");
    return output;
}

/// The total of a file-system root comes from the file system and the stand-in real `du` never runs.
/// `/dev/shm` is a tmpfs of its own on Linux machines and in containers,
/// so this test does not depend on whether `/` is ext4,
/// ZFS or a container's overlay.
#[test]
fn a_filesystem_root_total_comes_from_the_file_system() {
    let world: World = make_world();
    let output: Output = run(&world, &["-s", "-B1", "/dev/shm"], true);
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        !stdout.contains("WALKED"),
        "the real du must not run for a file-system root: {stdout}"
    );
    let size_field: &str = stdout.split('\t').next().expect("a size before the tab");
    assert!(
        !size_field.is_empty() && size_field.chars().all(|c| return c.is_ascii_digit()),
        "the size on the line must be whole bytes for -B1: {stdout:?}"
    );
    assert!(
        stdout.ends_with("\t/dev/shm\n"),
        "the line must name the operand after a tab: {stdout:?}"
    );
    assert!(
        stderr.contains("came from the file system")
            && stderr.contains("statvfs")
            && stderr.contains("not from a walk"),
        "the sentence must say where the size came from: {stderr}"
    );
}

/// A container's mount layout (overlay on `/` with single files of the host mounted below it) is left to the real
/// `du`,
/// decided from a written mount list without mounting anything.
#[test]
fn a_container_root_with_an_overlay_and_host_file_mounts_is_left_to_the_real_du() {
    let mount_list: &str = concat!(
        "29 1 0:24 / / rw,relatime - overlay overlay rw,lowerdir=/lower,upperdir=/upper,workdir=/work\n",
        "30 29 0:27 / /proc rw - proc proc rw\n",
        "31 29 0:28 / /sys rw - sysfs sysfs rw\n",
        "32 29 0:55 /etc/hostname /etc/hostname rw - ext4 /dev/sda1 rw\n",
        "33 29 0:56 /etc/resolv.conf /etc/resolv.conf rw - ext4 /dev/sda1 rw\n"
    );
    assert!(
        search_shadow::du_total::shortcut_leaves_operand_to_real_du(
            std::path::Path::new("/"),
            mount_list,
            false,
        ),
        "the shortcut must leave a container's overlay root to the real du"
    );
}

/// A root with a foreign mount below it is still answered,
/// and under `-x` that mount does not stop the answer either.
#[test]
fn a_root_with_a_foreign_mount_below_still_answers() {
    let mount_list: &str = concat!(
        "36 1 0:32 / / rw - zfs zpool/root rw\n",
        "38 36 0:33 / /dev/shm rw - overlay overlay rw\n"
    );
    assert!(
        !search_shadow::du_total::shortcut_leaves_operand_to_real_du(
            std::path::Path::new("/"),
            mount_list,
            false,
        ),
        "a root with a foreign mount below it must still answer"
    );
    assert!(
        !search_shadow::du_total::shortcut_leaves_operand_to_real_du(
            std::path::Path::new("/"),
            mount_list,
            true,
        ),
        "under -x a foreign mount below the root must not stop the answer"
    );
}

/// One root operand and one plain folder operand are both answered by the shadow;
/// the stand-in real `du` must not run.
#[test]
fn a_root_and_a_plain_operand_are_both_answered_without_the_real_du() {
    let world: World = make_world();
    let folder: PathBuf = world.scratch.path().join("plain");
    fs::create_dir(&folder).expect("make the plain folder");
    fs::write(folder.join("file.txt"), "some content\n").expect("write a file");

    let output: Output = run(&world, &["-s", "-B1", "/dev/shm", "plain"], true);
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        !stdout.contains("WALKED"),
        "the real du must not run when one operand holds a root and another is plain: {stdout}"
    );
    assert!(
        stdout.ends_with("\tplain\n"),
        "the plain operand must have its own answer line: {stdout:?}"
    );
    assert!(
        stdout.contains("\t/dev/shm\n"),
        "the root operand must have its own answer line: {stdout:?}"
    );
    assert!(
        stderr.contains("came from the file system"),
        "the root's answer must still say it came from the file system: {stderr}"
    );
}

/// An option the shortcut does not reproduce leaves the real `du` to run.
#[test]
fn an_unsupported_option_reaches_the_real_du() {
    let world: World = make_world();
    let output: Output = run(&world, &["-sh", "--apparent-size", "/"], true);
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    assert_eq!(
        output.status.code(),
        Some(99),
        "the stand-in real du must run"
    );
    assert_eq!(stdout.trim(), "WALKED");
    assert!(
        output.stderr.is_empty(),
        "a declined run prints no shadow sentence: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A plain folder is not intercepted and the real `du`'s line is byte for byte the same through the shadow.
#[test]
fn a_plain_folder_keeps_the_real_du_output() {
    let world: World = make_world();
    let folder: PathBuf = world.scratch.path().join("plain");
    fs::create_dir(&folder).expect("make the plain folder");
    fs::write(folder.join("file.txt"), "some content\n").expect("write a file");

    let shadow_run: Output = run(&world, &["-sh", "plain"], false);
    let direct_run: Output = Command::new("/usr/bin/du")
        .args(["-sh", "plain"])
        .current_dir(world.scratch.path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", &world.home)
        .output()
        .expect("start the real du");
    assert_eq!(shadow_run.stdout, direct_run.stdout);
    assert_eq!(shadow_run.stderr, direct_run.stderr);
    assert_eq!(shadow_run.status.code(), direct_run.status.code());
    assert!(
        shadow_run.stderr.is_empty(),
        "a walked plain folder prints no shadow sentence"
    );
}

/// A plain folder's run still reaches the stand-in real `du`,
/// proving the shortcut declined before starting anything.
#[test]
fn a_plain_folder_reaches_the_real_du() {
    let world: World = make_world();
    let folder: PathBuf = world.scratch.path().join("plain");
    fs::create_dir(&folder).expect("make the plain folder");
    let output: Output = run(&world, &["-s", "plain"], true);
    assert_eq!(output.status.code(), Some(99));
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "WALKED");
}
