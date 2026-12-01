//! Controls for the line a program that is not the installed wrapper says:
//! its words,
//! the two comparisons that keep it quiet,
//! and the characters a folder's name may hold,
//! from a space and a line break through a letter outside ASCII to one that moves the text after it.
//! The paths here are the control's own,
//! under a fixture of this test thread.

use super::*;
use crate::test_support::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// The link the sentence names,
/// which no control writes:
/// only its path is read.
fn the_link(root: &Path) -> PathBuf {
    return root.join("runtime/monochromatic-git-policy-cli-bin");
}

/// The line names the link,
/// the file the link named,
/// this program,
/// and the install,
/// and says that nothing is asked of the person.
#[test]
fn the_line_names_what_moved_and_that_nothing_is_asked() {
    let root: PathBuf = fixture("not-the-install-line-lib");
    let link: PathBuf = the_link(root.as_path());
    let program: PathBuf = root.join("builds/topic/target/release/monochromatic-git-policy-cli");
    let before: PathBuf = root.join("toolchain/0.6.1-alpha.57/monochromatic-git-policy-cli");
    let install: PathBuf = root.join("toolchain/current/monochromatic-git-policy-cli");
    let line: String = the_line(
        link.as_path(),
        Some(before.as_path()),
        program.as_path(),
        install.as_path(),
    );
    for named in [&link, &program, &before, &install] {
        assert!(
            line.contains(named.to_string_lossy().as_ref()),
            "the line names {}: {line}",
            named.display()
        );
    }
    assert!(
        line.contains("which is not the installed wrapper"),
        "the line says what the program is not: {line}"
    );
    assert!(
        line.contains("nothing is asked of you"),
        "the line says nothing is asked: {line}"
    );
    assert!(!line.contains('\n'), "the line is one line: {line:?}");
    remove(root.as_path());
}

/// A link that named no program says so,
/// rather than naming the file it names now as the one it replaced.
#[test]
fn the_line_says_the_link_named_no_program() {
    let root: PathBuf = fixture("not-the-install-line-no-before-lib");
    let line: String = the_line(
        the_link(root.as_path()).as_path(),
        None,
        root.join("builds/monochromatic-git-policy-cli").as_path(),
        root.join("toolchain/current/monochromatic-git-policy-cli")
            .as_path(),
    );
    assert!(
        line.contains("from no program to that program"),
        "the line says the link named nothing: {line}"
    );
    remove(root.as_path());
}

/// A folder with a space and a line break in it reaches the line whole and escaped,
/// so the line stays one line and a reader can still tell where the path ends
/// (`\040` and `\012`,
/// the escape the kernel's own mount table uses,
/// `clone_holder_scan/holder_scan_text.rs`).
#[test]
fn a_path_with_a_space_and_a_line_break_lands_whole_and_escaped() {
    let root: PathBuf = fixture("not-the-install-line-odd-path-lib");
    let program: PathBuf = root.join("builds/a topic\nhere/monochromatic-git-policy-cli");
    let line: String = the_line(
        the_link(root.as_path()).as_path(),
        None,
        program.as_path(),
        root.join("toolchain/current/monochromatic-git-policy-cli")
            .as_path(),
    );
    assert!(
        line.contains("builds/a\\040topic\\012here/monochromatic-git-policy-cli"),
        "the path lands whole with its space and line break escaped: {line}"
    );
    assert!(
        !line.contains('\n'),
        "no byte of the path ends the line: {line:?}"
    );
    remove(root.as_path());
}

/// A folder named with a character outside ASCII reaches the line as that character,
/// so a reader reads the name the folder has rather than the two Latin-1 characters
/// a reading of the text one byte at a time gives
/// (`é` is the two bytes `C3` and `A9`,
/// which are the characters `Ã` and `©`).
#[test]
fn a_path_with_a_character_outside_ascii_lands_as_that_character() {
    let root: PathBuf = fixture("not-the-install-line-outside-ascii-lib");
    // The letter the folder is named with, which is one character of two bytes.
    let folder: &str = "café";
    let program: PathBuf = root.join(format!("builds/{folder}/monochromatic-git-policy-cli"));
    let line: String = the_line(
        the_link(root.as_path()).as_path(),
        None,
        program.as_path(),
        root.join("toolchain/current/monochromatic-git-policy-cli")
            .as_path(),
    );
    assert!(
        line.contains(format!("builds/{folder}/monochromatic-git-policy-cli").as_str()),
        "the path lands with the character the folder is named with: {line}"
    );
    assert!(
        !line.contains('\n'),
        "no byte of the path ends the line: {line:?}"
    );
    remove(root.as_path());
}

/// A folder whose name holds a character that moves the text after it reaches the line escaped,
/// so neither the rest of the sentence nor a second line is the path's to write:
/// a direction override and a line separator are printed as the octal escapes of their own bytes
/// (`\342\200\256` and `\342\200\250`),
/// which is the escape the module uses for every character a line cannot carry.
#[test]
fn a_path_with_a_character_that_moves_the_line_lands_escaped() {
    let root: PathBuf = fixture("not-the-install-line-moves-lib");
    let program: PathBuf = root.join("builds/\u{202e}nam\u{2028}e/monochromatic-git-policy-cli");
    let line: String = the_line(
        the_link(root.as_path()).as_path(),
        None,
        program.as_path(),
        root.join("toolchain/current/monochromatic-git-policy-cli")
            .as_path(),
    );
    assert!(
        line.contains("builds/\\342\\200\\256nam\\342\\200\\250e/monochromatic-git-policy-cli"),
        "the two characters land as the octal escapes of their bytes: {line}"
    );
    for moving in ['\u{202e}', '\u{2028}'] {
        assert!(
            !line.contains(moving),
            "no character moves or splits the line: {line:?}"
        );
    }
    remove(root.as_path());
}

/// A folder with a backslash in its name reaches the line with the backslash escaped,
/// because a backslash would otherwise read as the start of one of the escapes above
/// (`\134`).
#[test]
fn a_path_with_a_backslash_lands_escaped() {
    let root: PathBuf = fixture("not-the-install-line-backslash-lib");
    let program: PathBuf = root.join("builds/a\\b/monochromatic-git-policy-cli");
    let line: String = the_line(
        the_link(root.as_path()).as_path(),
        None,
        program.as_path(),
        root.join("toolchain/current/monochromatic-git-policy-cli")
            .as_path(),
    );
    assert!(
        line.contains("builds/a\\134b/monochromatic-git-policy-cli"),
        "the backslash lands as its own escape: {line}"
    );
    remove(root.as_path());
}

/// A control character outside ASCII reaches the line escaped too:
/// the control that begins a terminal's escape sequence is written as the octal escapes of its own two bytes
/// (`\302\233`),
/// so a name cannot drive the terminal the line is printed on.
#[test]
fn a_control_character_outside_ascii_lands_escaped() {
    let root: PathBuf = fixture("not-the-install-line-c1-lib");
    // A control that takes no room of its own and begins a terminal's escape sequence.
    let program: PathBuf = root.join("builds/a\u{009b}2Kb/monochromatic-git-policy-cli");
    let line: String = the_line(
        the_link(root.as_path()).as_path(),
        None,
        program.as_path(),
        root.join("toolchain/current/monochromatic-git-policy-cli")
            .as_path(),
    );
    assert!(
        line.contains("builds/a\\302\\2332Kb/monochromatic-git-policy-cli"),
        "the control lands as the octal escapes of its bytes: {line}"
    );
    assert!(
        !line.contains('\u{009b}'),
        "no control character of the path reaches the terminal: {line:?}"
    );
    remove(root.as_path());
}

/// The install is named only while this program is not it,
/// and the file is what decides:
/// the installed wrapper started through the toolchain's `current` link runs the versioned file,
/// so two spellings of one file are one program.
#[test]
fn the_line_is_due_only_where_the_program_is_not_the_install() {
    let root: PathBuf = fixture("not-the-install-due-lib");
    let admin: PathBuf = root.join("repository/.git/worktrees/topic");
    let checkout: PathBuf = root.join("checkout");
    std::fs::create_dir_all(admin.as_path()).expect("the administrative directory");
    std::fs::create_dir_all(checkout.join(".cache/toolchain-launchers").as_path())
        .expect("the launcher folder");
    std::fs::write(
        admin.join("gitdir").as_path(),
        format!("{}/.git\n", checkout.display()),
    )
    .expect("the pointer back");
    let versioned: PathBuf = root.join(
        "toolchain/cargo-monochromatic-git-policy-cli/0.6.1-alpha.57/monochromatic-git-policy-cli",
    );
    std::fs::create_dir_all(versioned.parent().expect("the install's folder"))
        .expect("the install's folder");
    std::fs::write(versioned.as_path(), b"#!/bin/sh\n").expect("the installed wrapper");
    let current: PathBuf = root
        .join("toolchain/cargo-monochromatic-git-policy-cli/current/monochromatic-git-policy-cli");
    std::fs::create_dir_all(current.parent().expect("the current link's folder"))
        .expect("the current link's folder");
    std::os::unix::fs::symlink(versioned.as_path(), current.as_path()).expect("the current link");
    std::fs::write(
        checkout
            .join(".cache/toolchain-launchers/monochromatic-git-policy-cli.launch")
            .as_path(),
        format!(
            "{{\"toolId\":\"cargo:monochromatic-git-policy-cli\",\"lockFile\":\"{}/toolchain.lock.json\",\"real\":\"{}\",\"scope\":\"repo\"}}",
            checkout.display(),
            current.display()
        )
        .as_bytes(),
    )
    .expect("the record");
    let build: PathBuf = root.join("builds/topic/target/release/monochromatic-git-policy-cli");
    std::fs::create_dir_all(build.parent().expect("the build's folder"))
        .expect("the build's folder");
    std::fs::write(build.as_path(), b"#!/bin/sh\n").expect("the build");
    assert_eq!(
        the_line_is_due(Some(versioned.as_path()), build.as_path(), admin.as_path()),
        Some(current.clone()),
        "a build beside the install is a program that is not it"
    );
    assert_eq!(
        the_line_is_due(None, current.as_path(), admin.as_path()),
        None,
        "the installed wrapper through its current link is the install"
    );
    assert_eq!(
        the_line_is_due(None, versioned.as_path(), admin.as_path()),
        None,
        "the versioned file of the install is the install too"
    );
    assert_eq!(
        the_line_is_due(Some(build.as_path()), build.as_path(), admin.as_path()),
        None,
        "a spelling of this very program is no other program"
    );
    remove(root.as_path());
}

/// With no record of this tool in the checkout,
/// no install is known and the line is not due,
/// which is the state a fresh clone and the container gate's tree have:
/// the checkout is there and the launcher folder an install fills is not.
#[test]
fn no_line_is_due_where_no_install_is_known() {
    let root: PathBuf = fixture("not-the-install-due-unknown-lib");
    let admin: PathBuf = root.join("repository/.git/worktrees/topic");
    let checkout: PathBuf = root.join("checkout");
    std::fs::create_dir_all(admin.as_path()).expect("the administrative directory");
    std::fs::create_dir_all(checkout.as_path()).expect("the checkout");
    std::fs::write(
        admin.join("gitdir").as_path(),
        format!("{}/.git\n", checkout.display()),
    )
    .expect("the pointer back");
    assert_eq!(
        crate::service_provision_which_program_the_install_is::install_the_record_names(
            admin.as_path()
        ),
        None,
        "a checkout with no record names no install"
    );
    let build: PathBuf = root.join("builds/topic/target/release/monochromatic-git-policy-cli");
    assert_eq!(
        the_line_is_due(None, build.as_path(), admin.as_path()),
        None,
        "so nothing is said there"
    );
    remove(root.as_path());
}
