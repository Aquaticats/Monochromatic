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

/// What:
/// `use std::ffi::OsStr;` imports the borrowed operating-system text type,
/// which names a directory whose bytes need not be valid UTF-8
/// (its sibling `&str` can only hold valid UTF-8).
/// Why:
/// One test hands the link function a directory name the file system may refuse,
/// byte by byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Buffer is the closest sibling of a UTF-8 string here.
/// ```
use std::ffi::OsStr;

/// What:
/// `use std::os::unix::ffi::OsStrExt;` imports the trait that adds `from_bytes` to `OsStr`.
/// Why:
/// The test builds a directory name from a list of bytes,
/// and no string literal can hold the byte `0xFF`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from([0x6c, 0xff]) needs no import.
/// ```
use std::os::unix::ffi::OsStrExt;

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
    std::os::unix::fs::symlink(&gone, links_directory.join("rg")).expect("write the dangling link");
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

/// A directory argument whose last byte is `0xFF` is acted on as those bytes,
/// or not acted on at all:
/// the function never builds a name from a text form that replaced the byte,
/// so no directory of a name the person did not write can appear.
/// On a file system that refuses such a name (this development machine's stores the home folder on ZFS,
/// which answers `EILSEQ`),
/// the function reports the file system's own refusal of those exact bytes.
#[test]
fn a_directory_name_the_file_system_may_refuse_is_never_replaced_by_a_different_name() {
    let world = crate::test_scratch::scratch();
    let executable = world.path().join("search-shadow");
    write_tool(world.path(), "search-shadow");
    // What:     `OsStr::from_bytes(b"linkdir\xff")` builds the directory name from its bytes; `world.path().join(...)`
    // then puts it under the scratch directory.
    // Why:      The byte `0xFF` is not valid UTF-8, so no `&str` can hold this name and it reaches the file system as a
    // list of bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argument = path.join(world.path(), Buffer.from([0x6c, 0x69, 0x6e, 0x6b, 0x64, 0x69, 0x72, 0xff]));
    // ```
    let argument = world.path().join(OsStr::from_bytes(b"linkdir\xff"));

    // What:     `.err()` turns the probe's `io::Result` into `Option<io::Error>`: `Some` when the file system refused
    // to make the directory, `None` when it made it.
    // Why:      Whether a file system holds such a name is the file system's answer, so the test asks it once and
    // checks what the link function does against that answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = (() => { try { fs.mkdirSync(argument); return undefined; } catch (error) { return error; } })();
    // ```
    let refusal = fs::create_dir(&argument).err();
    // A file system that made the directory holds the name, so the directory is removed again and the argument is
    // free for the link run below.
    if refusal.is_none() {
        fs::remove_dir(&argument).expect("remove the probe directory");
    }

    // What:     `if let Some(probe_refusal) = refusal` runs the first block when the file system refused the name and
    // the second one otherwise; the pattern names the error value on the way in.
    // Why:      Each file system gets the assertion its own answer allows: a refusal is reported as the same refusal,
    // and a name the file system holds is linked into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (refusal !== undefined) { ... } else { ... }
    // ```
    if let Some(probe_refusal) = refusal {
        // `.expect_err(...)` asks for the error case and stops the test with that message when the call succeeded.
        let error = link_shadows(&argument, &executable, "").expect_err(
            "the file system refused the name, so the link run cannot make the directory",
        );
        // The link run must fail for the very same reason the file system gave the probe: the bytes reached it.
        assert_eq!(error.raw_os_error(), probe_refusal.raw_os_error());
        assert!(
            argument.symlink_metadata().is_err(),
            "no directory is left where the file system refused the name"
        );
    } else {
        let report = link_shadows(&argument, &executable, "").expect("link into the directory");
        assert!(report.linked.is_empty());
        assert!(argument.is_dir(), "the directory the bytes name was made");
    }

    // What:     `OsStr::from_bytes(b"linkdir\xef\xbf\xbd")` is the same name with the byte `0xFF` replaced by the
    // replacement character `U+FFFD`, whose UTF-8 form is those three bytes.
    // Why:      That is the name a text conversion invents, and it must never appear: a person who typed one byte must
    // not receive a folder named after three others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inventedName = world.path() + '/linkdir\uFFFD';
    // ```
    let invented_name = world.path().join(OsStr::from_bytes(b"linkdir\xef\xbf\xbd"));
    assert!(
        invented_name.symlink_metadata().is_err(),
        "no directory named with the replacement character is made"
    );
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

/// What:
///     A link this crate's writer makes from a program an install placed under a `current` link names the `current`
///     path,
///     and names no version folder.
/// Why:
///     The version folder a link names is the folder the next install of any checkout removes,
///     so a link that names it resolves to the next tool on PATH instead,
///     unshadowed,
///     with none of this shadow's refusals (issue 6772).
///     The check hands `link_shadows` what `surviving_target` answered and reads the link that was written,
///     so it holds those two functions together.
///     It does not see which path `cli.rs` hands the writer:
///     the fixture control in `tests/shim.rs`,
///     `every_link_of_two_installs_resolves_after_the_older_folder_goes`,
///     holds that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names current instead of the version folder', () => { const program = writeOneVersion(toolDirectory, '0.2.3-alpha.2'); linkShadows(links, survivingTarget(program), path); expect(readlinkSync(links + '/rg')).toBe(toolDirectory + '/current/search-shadow'); expect(readlinkSync(links + '/rg')).not.toBe(program); });
/// ```
#[test]
fn a_link_written_from_an_installed_program_names_the_current_path_not_the_version_folder() {
    let world = crate::test_scratch::scratch();
    // What:     The tool's own folder is the one the toolchain keeps this crate under, and `write_one_version` builds
    //           the version folder, the version folder's version-independent link and the `current` link inside it.
    // Why:      A test proves nothing about an install unless it leaves the layout an install leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolDirectory = path.join(world.path(), 'toolchain', 'cargo-monochromatic-search-shadow');
    // ```
    let tool_directory = world
        .path()
        .join("toolchain")
        .join("cargo-monochromatic-search-shadow");
    // What:     `write_one_version` answers the program's own path below the unpacked folder, which is the path
    //           `env::current_exe()` answers for a run of the installed program.
    // Why:      That path, not the `current` one, is what the program used to hand the link function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = writeOneVersion(toolDirectory, '0.2.3-alpha.2');
    // ```
    let program = write_one_version(&tool_directory, "0.2.3-alpha.2");
    let tools = world.path().join("tools");
    fs::create_dir(&tools).expect("make the tools directory");
    write_tool(&tools, "rg");
    let links_directory = world.path().join("bin");
    let path_variable = tools.to_string_lossy().to_string();

    // What:     `surviving_target(&program)` is the argument the writer hands the link function,
    //           and `link_shadows` is the function that writes the links.
    // Why:      The pair is the writer, so a link read back after the call is the link a person meets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkShadows(linksDirectory, survivingTarget(program), pathVariable);
    // ```
    let target = surviving_target(&program);
    link_shadows(&links_directory, &target, &path_variable).expect("create the links");

    // `fs::read_link` gives the target as it is spelled in the link, which is the whole claim here.
    let written = fs::read_link(links_directory.join("rg")).expect("read the link");
    assert_eq!(
        written,
        tool_directory.join("current").join("search-shadow"),
        "a link must name the path an upgrade leaves in place"
    );
    assert_ne!(
        written, program,
        "a link naming the version folder dangles at the next install"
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
