//! What:
//! Unit tests of the link creation in `link.rs`.
//! Why:
//! The links are what switch the binary into shadow mode,
//! so each present tool must get a link that points at the executable,
//! and an absent tool must get none (and lose a stale one).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // link.unit.test.ts
//! describe('linkShadows', () => { ... });
//! ```

/// Imports the function under test,
/// and the one that answers which path of the program a link should name.
use crate::link::{
    RepairedLink,
    link_shadows,
    surviving_target,
};

/// Imports the file-system module (read links / write files).
use std::fs;

/// Imports the trait that adds `from_mode` to permissions (marks a fixture tool executable).
use std::os::unix::fs::PermissionsExt;

/// Imports the borrowed path type.
use std::path::Path;

/// What:
/// `fn write_tool(directory: &Path, name: &str)` declares a helper that writes an executable one-line script.
/// Why:
/// The links are made only for names that have a real runnable tool on PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTool(directory: string, name: string): void { fs.writeFileSync(...); fs.chmodSync(..., 0o755); }
/// ```
fn write_tool(
    directory: &Path,
    name: &str,
) {
    // `.expect("...")` unwraps a `Result` and, on error, stops the test with that message (tests may panic on purpose).
    fs::write(directory.join(name), "#!/bin/sh\n").expect("write the fixture tool");
    fs::set_permissions(directory.join(name), fs::Permissions::from_mode(0o755))
        .expect("make the fixture tool executable");
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('links only the names that have a real tool', () => { ... });
/// ```
#[test]
fn links_only_the_names_that_have_a_real_tool() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    write_tool(&tools, "grep");
    write_tool(&tools, "find");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    let path_variable = tools.to_string_lossy().to_string();

    let report =
        link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    // `assert_eq!(a, b)` stops the test with a message when `a != b` (a macro, hence `!`).
    assert_eq!(report.linked.len(), 3);
    assert!(report.removed.is_empty());
    for name in ["rg", "grep", "find"] {
        // `fs::read_link` gives the path a symlink points at.
        assert_eq!(
            fs::read_link(links_directory.join(name)).expect("read the link"),
            executable
        );
    }
    // Absent tools get no link and are reported as skipped.
    assert!(report.skipped.iter().any(|item| return item == "ag"));
    assert!(report.skipped.iter().any(|item| return item == "fdfind"));
    assert!(links_directory.join("ag").symlink_metadata().is_err());
}

/// A link whose real tool has gone must be removed,
/// so `command -v` stops reporting it.
#[test]
fn removes_a_stale_link_when_the_real_tool_is_gone() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    let path_variable = tools.to_string_lossy().to_string();
    link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    // The tool disappears; linking again removes its link.
    fs::remove_file(tools.join("rg")).expect("remove the real tool");
    let report = link_shadows(&links_directory, &executable, &path_variable).expect("link again");

    assert_eq!(report.removed, vec![links_directory.join("rg")]);
    assert!(links_directory.join("rg").symlink_metadata().is_err());
}

/// Linking again is idempotent and never takes a shadow link for the real tool.
#[test]
fn linking_again_keeps_its_own_links_and_skips_them_as_candidates() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    // The links directory comes first on PATH, as in real use; its links must not count as real tools.
    let path_variable = format!("{}:{}", links_directory.display(), tools.display());

    link_shadows(&links_directory, &executable, &path_variable).expect("create the links");
    let second = link_shadows(&links_directory, &executable, &path_variable)
        .expect("create the links again");

    assert_eq!(
        fs::read_link(links_directory.join("rg")).expect("read the link"),
        executable
    );
    assert_eq!(second.linked, vec![links_directory.join("rg")]);
    assert!(second.removed.is_empty());
}

/// A regular file of a shadowed name is somebody's own file,
/// so it stays where it is and the run reports it instead of replacing it.
#[test]
fn leaves_a_regular_file_in_the_way_alone() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    fs::create_dir(&links_directory).expect("make the links directory");
    fs::write(links_directory.join("rg"), "old regular file")
        .expect("write an old file in the way");
    let path_variable = format!("{}:{}", links_directory.display(), tools.display());

    let report =
        link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    // `fs::read_to_string` reads the file back; the content proves nothing wrote over it.
    assert_eq!(
        fs::read_to_string(links_directory.join("rg")).expect("read the file"),
        "old regular file"
    );
    assert_eq!(report.left_alone, vec![links_directory.join("rg")]);
    assert!(report.linked.is_empty());
}

/// A directory of a shadowed name is left alone too,
/// and it does not stop the other names from being linked.
#[test]
fn leaves_a_directory_in_the_way_alone_and_links_the_rest() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    write_tool(&tools, "grep");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    fs::create_dir_all(links_directory.join("rg")).expect("make a directory named like the tool");
    let path_variable = format!("{}:{}", links_directory.display(), tools.display());

    let report =
        link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    assert!(links_directory.join("rg").is_dir());
    assert_eq!(report.left_alone, vec![links_directory.join("rg")]);
    assert_eq!(report.linked, vec![links_directory.join("grep")]);
}

/// A symbolic link that points at something other than a shadow is somebody else's link,
/// so it stays where it is.
#[test]
fn leaves_a_link_to_another_program_alone() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "find");
    let elsewhere = world.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("make the other directory");
    write_tool(&elsewhere, "my-own-find");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    fs::create_dir(&links_directory).expect("make the links directory");
    std::os::unix::fs::symlink(elsewhere.join("my-own-find"), links_directory.join("find"))
        .expect("write the foreign link");
    let path_variable = format!("{}:{}", links_directory.display(), tools.display());

    let report =
        link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    assert_eq!(
        fs::read_link(links_directory.join("find")).expect("read the link"),
        elsewhere.join("my-own-find")
    );
    assert_eq!(report.left_alone, vec![links_directory.join("find")]);
    assert!(report.linked.is_empty());
}

/// A link to an older release whose own file a prune removed still points at `search-shadow`,
/// so it is a shadow link by its target's name and the upgrade takes it over.
#[test]
fn takes_over_a_dangling_link_that_points_at_a_search_shadow_program() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    fs::create_dir(&links_directory).expect("make the links directory");
    // The version directory the older link named is gone, as a prune leaves it.
    let gone = world.path().join("gone/search-shadow");
    std::os::unix::fs::symlink(&gone, links_directory.join("rg"))
        .expect("write the dangling link");
    let path_variable = format!("{}:{}", links_directory.display(), tools.display());

    let report =
        link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    assert_eq!(
        fs::read_link(links_directory.join("rg")).expect("read the link"),
        executable
    );
    // A rewritten link whose target was gone is a repair, and the record names the path it used to name.
    assert_eq!(
        report.repaired,
        vec![RepairedLink {
            path: links_directory.join("rg"),
            target_it_named: gone,
        }]
    );
    assert!(report.linked.is_empty());
    assert!(report.left_alone.is_empty());
}

/// A link to another program whose own file is gone is somebody else's dangling link,
/// so it stays where it is and the run names it.
#[test]
fn leaves_a_dangling_link_to_another_program_alone() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "find");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    fs::create_dir(&links_directory).expect("make the links directory");
    let elsewhere = world.path().join("gone/my-own-find");
    std::os::unix::fs::symlink(&elsewhere, links_directory.join("find"))
        .expect("write the foreign dangling link");
    let path_variable = format!("{}:{}", links_directory.display(), tools.display());

    let report =
        link_shadows(&links_directory, &executable, &path_variable).expect("create the links");

    assert_eq!(
        fs::read_link(links_directory.join("find")).expect("read the link"),
        elsewhere
    );
    assert_eq!(report.left_alone, vec![links_directory.join("find")]);
    assert!(report.linked.is_empty());
    assert!(report.repaired.is_empty());
}

/// What:
/// `fn write_one_version(...) -> PathBuf` declares a helper that builds one install of this crate's release archive:
/// the program in the folder the archive unpacks into,
/// the version folder's version-independent link to it,
/// and the `current` link beside the version folders naming it.
/// Why:
/// The path a link should name is decided by where the program sits,
/// so the test must build the layout the toolchain's install leaves
/// (`package/mpm-shadow/cli/src/toolchain/install_archive.rs`,
/// `link_stable_programs`),
/// and it hands back the program's own path,
/// the one `env::current_exe()` would answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeOneVersion(toolDirectory: string, version: string): string
/// ```
fn write_one_version(
    tool_directory: &Path,
    version: &str,
) -> std::path::PathBuf {
    let version_directory = tool_directory.join(version);
    fs::create_dir_all(version_directory.join("unpacked")).expect("make the version directory");
    write_tool(&version_directory.join("unpacked"), "search-shadow");
    std::os::unix::fs::symlink(
        Path::new("unpacked").join("search-shadow"),
        version_directory.join("search-shadow"),
    )
    .expect("write the version folder's version-independent link");
    let current = tool_directory.join("current");
    // A run of this fixture points `current` at one version and never replaces it, so the link is written once.
    std::os::unix::fs::symlink(version, &current).expect("point current at the version");
    return version_directory.join("unpacked").join("search-shadow");
}

/// A program installed by the toolchain is named through the `current` link beside its version folder,
/// because that is the one path of it that survives the next install.
#[test]
fn a_links_target_is_the_current_path_of_the_program_when_one_leads_to_it() {
    let world = crate::test_scratch::scratch();
    let tool_directory = world
        .path()
        .join("toolchain")
        .join("cargo-monochromatic-search-shadow");
    let program = write_one_version(&tool_directory, "0.2.3-alpha.2");

    let target = surviving_target(&program);

    assert_eq!(target, tool_directory.join("current").join("search-shadow"));
    // The stable path resolves to the very file the program is, so a search through it runs this program.
    assert_eq!(
        fs::canonicalize(&target).expect("resolve the stable path"),
        fs::canonicalize(&program).expect("resolve the program")
    );
}

/// A program no toolchain installed has no `current` link above it,
/// so its own path is the only path a link can name.
#[test]
fn a_programs_own_path_is_named_when_no_current_link_leads_to_it() {
    let world = crate::test_scratch::scratch();
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    let links_directory = world.path().join("bin");
    let path_variable = tools.to_string_lossy().to_string();

    let target = surviving_target(&executable);
    let report = link_shadows(&links_directory, &target, &path_variable).expect("create the links");

    assert_eq!(target, executable);
    assert_eq!(report.linked, vec![links_directory.join("rg")]);
    assert_eq!(
        fs::read_link(links_directory.join("rg")).expect("read the link"),
        executable
    );
}

/// A `current` link that leads to another program is not this program's stable name,
/// so its own path is named instead.
#[test]
fn a_current_link_that_leads_to_another_program_is_not_named() {
    let world = crate::test_scratch::scratch();
    let elsewhere = world.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("make the other version directory");
    write_tool(&elsewhere, "search-shadow");
    std::os::unix::fs::symlink("elsewhere", world.path().join("current"))
        .expect("point current at the other program");
    let unpacked = world.path().join("unpacked");
    fs::create_dir(&unpacked).expect("make the unpacked directory");
    write_tool(&unpacked, "search-shadow");
    let program = unpacked.join("search-shadow");

    let target = surviving_target(&program);

    assert_eq!(target, program);
}
