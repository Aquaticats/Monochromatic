//! What:
//! Unit tests of the farm link that makes the running `chromapm` reachable under its own name.
//! Why:
//! Every sentence `chromapm` prints names `chromapm` as the program to run,
//! and a shell outside a checkout reaches only the scope's exposure farm,
//! so the farm must hold that name or the printed command cannot run as printed.

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::os::unix::fs`.
use std::os::unix::fs::symlink;
/// Imports what this module uses from `std::path`.
use std::path::PathBuf;

/// Imports `current_link` from `super::cargo_installs`.
use super::cargo_installs::current_link;
/// Imports `rebuild_exposure`,
/// `expose_running_shadow` from `super::exposure`.
use super::exposure::{
    expose_running_shadow,
    rebuild_exposure,
};
/// Imports what this module uses from `super::fakes`.
use super::fakes::{
    Rig,
    write_executable,
};
/// Imports `parse_record`,
/// `record_path` from `super::launcher`.
use super::launcher::{
    parse_record,
    record_path,
};

/// The id the sample plan gives `chromapm`.
const SHADOW_TOOL_ID: &str = "cargo:monochromatic-chromapm";

/// The crate the sample plan locks for `chromapm`.
const SHADOW_CRATE: &str = "monochromatic-chromapm";

/// The version the fixture has installed,
/// which no lock in the fixture pins.
const INSTALLED: &str = "0.2.0";

/// The name every sentence `chromapm` prints gives the program,
/// and the name the farm must carry.
const SHADOW_PROGRAM: &str = "chromapm";

/// What:
/// Puts a finished `cargo-binstall` install of `chromapm` at `INSTALLED` in the rig's own toolchain root,
/// and hands back the program inside it,
/// the path a run of that install has as its own.
/// Why:
/// The farm link names an installed program,
/// so the fixture must be one:
/// a version directory with cargo's record,
/// the program below `bin`,
/// and the tool's `current` link naming the version.
fn installed_shadow(rig: &Rig) -> PathBuf {
    let version_dir: PathBuf = rig
        .scope
        .toolchain_root
        .join("cargo")
        .join(SHADOW_CRATE)
        .join(INSTALLED);
    let program: PathBuf = version_dir.join("bin").join(SHADOW_PROGRAM);
    write_executable(&program);
    fs::write(
        version_dir.join(".crates.toml"),
        format!("[v1]\n\"{SHADOW_CRATE} {INSTALLED} (registry+https://example.invalid/index)\" = [\"{SHADOW_PROGRAM}\"]\n"),
    )
    .expect("write cargo's record");
    symlink(
        INSTALLED,
        current_link(&rig.scope.toolchain_root, SHADOW_CRATE),
    )
    .expect("link current");
    return program;
}

/// A program of the same name that belongs to no install:
/// a build folder has no `current` link above it.
fn uninstalled_shadow(rig: &Rig) -> PathBuf {
    let program: PathBuf = rig.scope.root.join("build").join(SHADOW_PROGRAM);
    write_executable(&program);
    return program;
}

#[test]
fn the_farm_links_the_running_shadow_under_its_own_name() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id != SHADOW_TOOL_ID);
    let program: PathBuf = installed_shadow(&rig);

    let linked: Option<String> =
        expose_running_shadow(&rig.context(), &program).expect("the farm is writable");

    assert_eq!(linked, Some(SHADOW_PROGRAM.to_string()));
    let link: PathBuf = rig.scope.exposure_dir.join(SHADOW_PROGRAM);
    assert_eq!(
        fs::read_link(&link).expect("a symlink"),
        current_link(&rig.scope.toolchain_root, SHADOW_CRATE)
            .join("bin")
            .join(SHADOW_PROGRAM),
        "the link names the program through the tool's `current` link, so a later version move never leaves it dangling"
    );
    assert_eq!(
        fs::canonicalize(&link).expect("the link resolves"),
        fs::canonicalize(&program).expect("the installed program exists"),
        "a shell that types `chromapm` runs the installed program"
    );
}

#[test]
fn a_shadow_that_belongs_to_no_install_links_nothing() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id != SHADOW_TOOL_ID);

    let linked: Option<String> =
        expose_running_shadow(&rig.context(), &uninstalled_shadow(&rig)).expect("nothing to do");

    assert_eq!(
        linked, None,
        "a build folder is not an install, so it never goes on the machine's PATH"
    );
    assert!(
        !rig.scope.exposure_dir.join(SHADOW_PROGRAM).exists(),
        "the farm holds no link for it"
    );
}

#[test]
fn a_plan_that_declares_the_name_keeps_its_own_link() {
    let rig = Rig::new();
    let program: PathBuf = installed_shadow(&rig);

    let linked: Option<String> =
        expose_running_shadow(&rig.context(), &program).expect("nothing to do");

    assert_eq!(
        linked, None,
        "the plan's own row owns the farm link for the bin it declares"
    );
    let tool = rig.tool(SHADOW_TOOL_ID);
    let outcome = rebuild_exposure(&rig.context(), &[&tool]);
    assert!(outcome.error.is_none(), "the farm is writable");
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join(SHADOW_PROGRAM)).expect("a symlink"),
        rig.scope.launcher_dir.join(SHADOW_PROGRAM),
        "a declared bin goes through this tree's launcher, so its record warns about that row"
    );
    let record = parse_record(
        &fs::read_to_string(record_path(&rig.scope.launcher_dir.join(SHADOW_PROGRAM)))
            .expect("a record"),
    )
    .expect("it parses");
    assert_eq!(
        record.tool_id, SHADOW_TOOL_ID,
        "the record names the row the farm link belongs to"
    );
}

// What:
// `const THE_LINK_A_ROW_NO_LONGER_DECLARES: &str = "cargo-miri"` is the name of a program rustup's
// `miri` component installs,
// which no row of the sample plan declares.
// Its string sibling `String` is an owned buffer,
// which a constant never needs.
// Why:
// The farm keeps a name an earlier row declared,
// and the state to build is one link for a name no row of the lock declares.
// Gotcha:
// A name handed to a test this way stands for rustup's own spelling of that program;
// the fixture's program is written here and is not rustup's.
//
// In TS you'd write (pseudocode):
// ```ts
// const theLinkARowNoLongerDeclares = 'cargo-miri';
// ```
const THE_LINK_A_ROW_NO_LONGER_DECLARES: &str = "cargo-miri";

// What:
// `const THE_LINK_THAT_RESOLVES_NOWHERE: &str = "miri"` is a second name no row of the sample plan
// declares,
// whose link points at a program that is not on the disk.
// Its string sibling `String` is an owned buffer,
// which a constant never needs.
// Why:
// A name whose target went away is the state issue 6634's Low point 3 describes:
// the link dangles once the program behind it does,
// and a removal that only follows resolving links would leave it.
//
// In TS you'd write (pseudocode):
// ```ts
// const theLinkThatResolvesNowhere = 'miri';
// ```
const THE_LINK_THAT_RESOLVES_NOWHERE: &str = "miri";

// What:
// `const A_FILE_A_PERSON_PUT_IN_THE_FARM: &str = "my-rust"` is a regular file in the exposure
// directory whose name no row declares.
// Its string sibling `String` is an owned buffer,
// which a constant never needs.
// Why:
// The farm is a directory on a person's machine,
// so the removal is about the links the tool made and never about a file somebody put there.
//
// In TS you'd write (pseudocode):
// ```ts
// const aFileAPersonPutInTheFarm = 'my-rust';
// ```
const A_FILE_A_PERSON_PUT_IN_THE_FARM: &str = "my-rust";

// What:
// `fn whether_a_row_declares(rig: &Rig, name: &str) -> bool` says whether any row of the rig's lock
// declares `name` as a bin.
// Why:
// The three entries below are about names no row declares,
// and a name the sample plan declares would make the control pass for another reason.
//
// In TS you'd write (pseudocode):
// ```ts
// function whetherARowDeclares(rig: Rig, name: string): boolean
// ```
fn whether_a_row_declares(
    rig: &Rig,
    name: &str,
) -> bool {
    // What:
    // `.iter().any(...)` walks the lock's rows and answers whether one holds the name.
    // Why:
    // One pass over a small list, and no allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rig.lock.tools.some((tool) => tool.declaration.bins.includes(name));
    // ```
    return rig
        .lock
        .tools
        .iter()
        .any(|tool| return tool.declaration.bins.iter().any(|bin| return bin == name));
}

// What:
// `#[test] fn a_rebuild_removes_the_links_no_row_declares_and_leaves_a_persons_file()`
// builds a farm holding a link for a name no row declares whose program is there,
// a second such link whose program is gone,
// and a regular file of such a name,
// then rebuilds the farm and reads what is left.
// Why:
// Issue 6634's Low point 3:
// a machine that installed with `0.2.7-alpha.16`'s row keeps a `rustup` link in the farm,
// which dangles once rustup's proxies go,
// and `rebuild_exposure` only made links.
// The farm holds what the lock declares:
// a symbolic link for a name no row declares is removed,
// and a file is a person's.
//
// In TS you'd write (pseudocode):
// ```ts
// test('a rebuild removes the links no row declares and leaves a persons file', () => { ... });
// ```
#[test]
fn a_rebuild_removes_the_links_no_row_declares_and_leaves_a_persons_file() {
    let rig: Rig = Rig::new();
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    // What:
    // the program the first link points at: a stand-in written beside the farm, not a real tool.
    // Why:
    // A link whose target is there is the ordinary state of a name an earlier row declared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = pathJoin(rig.scope.root, 'build', theLinkARowNoLongerDeclares);
    // writeExecutable(program);
    // ```
    let program: PathBuf = rig
        .scope
        .root
        .join("build")
        .join(THE_LINK_A_ROW_NO_LONGER_DECLARES);
    write_executable(&program);
    assert!(
        !whether_a_row_declares(&rig, THE_LINK_A_ROW_NO_LONGER_DECLARES),
        "no row of the sample lock declares {THE_LINK_A_ROW_NO_LONGER_DECLARES}"
    );
    assert!(
        !whether_a_row_declares(&rig, THE_LINK_THAT_RESOLVES_NOWHERE),
        "no row of the sample lock declares {THE_LINK_THAT_RESOLVES_NOWHERE}"
    );
    assert!(
        !whether_a_row_declares(&rig, A_FILE_A_PERSON_PUT_IN_THE_FARM),
        "no row of the sample lock declares {A_FILE_A_PERSON_PUT_IN_THE_FARM}"
    );
    symlink(
        &program,
        rig.scope
            .exposure_dir
            .join(THE_LINK_A_ROW_NO_LONGER_DECLARES),
    )
    .expect("link the program under a name no row declares");
    // What:
    // the second link, pointing at a program that is not on the disk.
    // Why:
    // That is the dangling state the finding is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(pathJoin(rig.scope.root, 'gone', theLinkThatResolvesNowhere), pathJoin(rig.scope.exposureDir, theLinkThatResolvesNowhere));
    // ```
    symlink(
        rig.scope
            .root
            .join("gone")
            .join(THE_LINK_THAT_RESOLVES_NOWHERE),
        rig.scope.exposure_dir.join(THE_LINK_THAT_RESOLVES_NOWHERE),
    )
    .expect("link a name whose program is gone");
    // What:
    // a regular file of a name no row declares, holding text.
    // Why:
    // The rebuild has to leave what a person put there,
    // and the text read back proves it was neither removed nor rewritten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(pathJoin(rig.scope.exposureDir, aFileAPersonPutInTheFarm), "a person's file\n");
    // ```
    let the_file: PathBuf = rig.scope.exposure_dir.join(A_FILE_A_PERSON_PUT_IN_THE_FARM);
    fs::write(&the_file, "a person's file\n").expect("write a person's file into the farm");
    let outcome = rebuild_exposure(&rig.context(), &[]);
    assert!(outcome.error.is_none(), "the farm is writable");
    // What:
    // the two links, which must be gone: `symlink_metadata` reads the entry itself and never follows
    // the link, so a dangling link still answers whether it is there.
    // Why:
    // `Path::exists` follows the link and is false for a dangling one,
    // so it cannot tell a removed link from a dangling one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(lstatSync(pathJoin(rig.scope.exposureDir, theLinkARowNoLongerDeclares), { throwIfNoEntry: false })).toBeUndefined();
    // ```
    for name in [
        THE_LINK_A_ROW_NO_LONGER_DECLARES,
        THE_LINK_THAT_RESOLVES_NOWHERE,
    ] {
        assert!(
            fs::symlink_metadata(rig.scope.exposure_dir.join(name)).is_err(),
            "the farm holds no {name}, because no row of the lock declares it"
        );
    }
    // What:
    // the regular file's own content, read back.
    // Why:
    // A file of a name no row declares belongs to a person, and the rebuild leaves it untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readFileSync(theFile, 'utf8')).toBe("a person's file\n");
    // ```
    assert_eq!(
        fs::read_to_string(&the_file).expect("a person's file stays where it is"),
        "a person's file\n",
        "the rebuild leaves a regular file of a name no row declares"
    );
}

#[test]
fn the_farm_keeps_a_command_the_on_disk_lock_added_after_this_run_started() {
    let mut rig = Rig::new();
    // Only the earlier installer is missing fd. The published lock still declares it.
    rig.lock.tools.clear();
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let path = rig.scope.exposure_dir.join("fd");
    let target = rig.scope.root.join("new-fd");
    write_executable(&target);
    symlink(&target, &path).expect("the later run exposes fd");

    let outcome = rebuild_exposure(&rig.context(), &[]);
    assert_eq!(fs::read_link(&path).expect("the new link stays"), target);
    assert!(outcome.report.links_removed.is_empty());
    assert!(outcome.error.is_none());
}

#[test]
fn an_unreadable_lock_stops_the_farm_from_removing_its_first_candidate() {
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let path = rig
        .scope
        .exposure_dir
        .join(THE_LINK_A_ROW_NO_LONGER_DECLARES);
    symlink("old-version", &path).expect("make a link the earlier lock did not declare");
    fs::write(&rig.scope.lock_file, b"{").expect("leave an incomplete lock");

    let outcome = rebuild_exposure(&rig.context(), &[]);
    assert!(
        path.is_symlink(),
        "no readable lock proves the link is stale"
    );
    assert!(outcome.report.links_removed.is_empty());
    assert!(outcome.error.is_some(), "report why the sweep stopped");
}

/// The row still installs uvx.
/// Its package name does not expose a command called uv.
#[test]
fn a_tool_id_alone_does_not_keep_a_dropped_command_in_the_farm() {
    let mut rig = Rig::new();
    let mut tool = rig.tool("uv");
    tool.declaration.bins = vec!["uvx".to_string()];
    rig.lock.tools = vec![tool];
    fs::write(&rig.scope.lock_file, super::lock::render_lock(&rig.lock))
        .expect("publish the lock that dropped the command");
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let path = rig.scope.exposure_dir.join("uv");
    symlink("old-uv", &path).expect("leave a link under the old name");

    let result = rebuild_exposure(&rig.context(), &[]);
    assert!(
        !path.is_symlink(),
        "the package id must not keep a stale link"
    );
    assert_eq!(result.report.links_removed.len(), 1);
    assert!(result.error.is_none());
}

/// What:
/// A rebuild whose first declared name holds a directory leaves that directory and still links the next row.
/// Why:
/// Issue 7181:
/// a directory at the first destination stopped the whole pass,
/// so every independent link after it stayed missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a directory at one declared destination does not stop the next rows link', () => { ... });
/// ```
#[test]
fn a_directory_at_one_declared_destination_does_not_stop_the_next_rows_link() {
    let rig: Rig = Rig::new();
    let mut first = rig.tool("node");
    first.declaration.bins = vec!["first".to_string()];
    let mut second = rig.tool("uv");
    second.declaration.bins = vec!["second".to_string()];
    let first_program: PathBuf = rig.install_binary("node", "first");
    let second_program: PathBuf = rig.install_binary("uv", "second");
    // What: a directory a person put at the first declared name, with one file inside it.
    // Why: the link write must leave it where it is, and the next row must still be linked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(exposureDir, 'first')); writeFileSync(join(exposureDir, 'first', 'a-persons-file'), 'keep\n');
    // ```
    let first_link: PathBuf = rig.scope.exposure_dir.join("first");
    fs::create_dir_all(&first_link).expect("a directory at the first destination");
    let foreign_file: PathBuf = first_link.join("a-persons-file");
    fs::write(&foreign_file, "keep\n").expect("a person's file in the collision directory");

    let outcome = rebuild_exposure(&rig.context(), &[&first, &second]);
    let error = outcome.error.expect("the link over a directory failed");
    assert_eq!(
        outcome.report.linked,
        vec!["second".to_string()],
        "the next row's link is still made"
    );
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join("second")).expect("a symlink"),
        second_program,
        "the next row points at its own installed program"
    );
    assert!(first_link.is_dir(), "the directory at the first name stays");
    assert!(!first_link.is_symlink(), "no link replaces the directory");
    assert_eq!(
        fs::read_to_string(&foreign_file).expect("the foreign file stays"),
        "keep\n",
        "nothing inside the directory is touched"
    );
    let message: String = error.text();
    assert!(
        message.contains(&format!(
            "the exposure link `first` for tool `node` was not made at {} pointing at {}: ",
            first_link.display(),
            first_program.display()
        )),
        "the failure names the bin, tool, destination and target: {message}"
    );
    assert!(
        message.contains("Is a directory"),
        "the failure carries the kernel's reason: {message}"
    );
}

/// What:
/// A rebuild reports every declared name it could not link and still links the ones after them.
/// Why:
/// The pass stops no independent link for another one's failure,
/// and one message a person reads must name each destination and target that stayed missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every link a rebuild cannot make is reported and the rest still link', () => { ... });
/// ```
#[test]
fn every_link_a_rebuild_cannot_make_is_reported_and_the_rest_still_link() {
    let rig: Rig = Rig::new();
    let mut tool = rig.tool("node");
    tool.declaration.bins = vec![
        "first".to_string(),
        "second".to_string(),
        "third".to_string(),
    ];
    let first_program: PathBuf = rig.install_binary("node", "first");
    let second_program: PathBuf = rig.install_binary("node", "second");
    let third_program: PathBuf = rig.install_binary("node", "third");
    let first_link: PathBuf = rig.scope.exposure_dir.join("first");
    let second_link: PathBuf = rig.scope.exposure_dir.join("second");
    fs::create_dir_all(&first_link).expect("a directory at the first destination");
    fs::create_dir_all(&second_link).expect("a directory at the second destination");

    let outcome = rebuild_exposure(&rig.context(), &[&tool]);
    let error = outcome.error.expect("both links over directories failed");
    assert_eq!(
        outcome.report.linked,
        vec!["third".to_string()],
        "the link after both failures is still made"
    );
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join("third")).expect("a symlink"),
        third_program,
        "the third name points at its own installed program"
    );
    assert!(
        first_link.is_dir() && second_link.is_dir(),
        "both directories stay"
    );
    let message: String = error.text();
    for (name, link, program) in [
        ("first", &first_link, &first_program),
        ("second", &second_link, &second_program),
    ] {
        assert!(
            message.contains(&format!(
                "the exposure link `{name}` for tool `node` was not made at {} pointing at {}: ",
                link.display(),
                program.display()
            )),
            "the failure names {name}'s destination and target: {message}"
        );
        assert!(
            message.contains("Is a directory"),
            "the failure carries the kernel's reason: {message}"
        );
    }
}
