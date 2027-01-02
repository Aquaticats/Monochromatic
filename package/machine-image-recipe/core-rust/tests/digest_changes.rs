//! What:
//!     Tests that the digest changes exactly with what a machine would run.
//! Why:
//!     File bytes,
//!     names,
//!     execute bits,
//!     system and base are inside it,
//!     while times,
//!     folder order and location stay outside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // digest-changes.unit.test.ts
//! describe('recipe digest', () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::{
    Recipe,
    read_recipe,
};
use std::fs;
use std::time::{
    Duration,
    SystemTime,
};
use support::{
    LINUX_SCRIPT,
    folder_recipe,
    scratch,
    set_mode,
    write_file,
    write_multi_folder,
};

/// What:
///     Reads the shared multi-system folder for one system.
/// Why:
///     Each digest test starts from the same valid recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digestOf = (folder: Path, system: string) => readRecipe(folder, 'good', system).digest;
/// ```
fn digest_of(
    folder: &std::path::Path,
    system: &str,
) -> String {
    return read_recipe(folder, "good", Some(system))
        .expect("the fixture is a valid recipe")
        .digest;
}

/// What:
///     The same folder at another place and with other file times has the same digest.
/// Why:
///     Where a recipe lies and when its files were written are not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves out where the folder lies and its file times', () => { ... });
/// ```
#[test]
fn leaves_out_where_the_folder_lies_and_its_file_times() {
    let scratch = scratch();
    let first = scratch.path().join("first-place");
    let second = scratch.path().join("other").join("second-place");
    write_multi_folder(first.as_path());
    write_multi_folder(second.as_path());
    let earlier = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000);
    for relative in ["recipe.json", "linux.sh", "assets/tool.txt"] {
        let path = second.join(relative);
        let file = fs::File::options()
            .write(true)
            .open(path.as_path())
            .expect("open a fixture file");
        file.set_modified(earlier).expect("set an older file time");
    }
    assert_eq!(
        digest_of(first.as_path(), "ubuntu"),
        digest_of(second.as_path(), "ubuntu")
    );
}

/// What:
///     Writing the files in another order leaves the digest unchanged.
/// Why:
///     The order a folder lists its entries is not what a machine runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves out the order files are made in', () => { ... });
/// ```
#[test]
fn leaves_out_the_order_files_are_made_in() {
    let scratch = scratch();
    let forward = scratch.path().join("forward");
    write_multi_folder(forward.as_path());
    let backward = scratch.path().join("backward");
    folder_recipe(
        backward.as_path(),
        support::MULTI_MANIFEST,
        &[
            ("assets/tool.txt", b"tool\n"),
            ("windows.ps1", support::WINDOWS_SCRIPT),
            ("linux.sh", LINUX_SCRIPT),
        ],
    );
    assert_eq!(
        digest_of(forward.as_path(), "ubuntu"),
        digest_of(backward.as_path(), "ubuntu")
    );
}

/// What:
///     Changing a byte of a script or of an extra file changes the digest.
/// Why:
///     Every byte of every file is what a machine would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('changes when any file byte changes', () => { ... });
/// ```
#[test]
fn changes_when_any_file_byte_changes() {
    let scratch = scratch();
    let base_folder = scratch.path().join("base");
    write_multi_folder(base_folder.as_path());
    let base_digest = digest_of(base_folder.as_path(), "ubuntu");
    let changed_script = scratch.path().join("changed-script");
    write_multi_folder(changed_script.as_path());
    write_file(
        changed_script.join("linux.sh").as_path(),
        b"#!/bin/sh\necho linux!\n",
    );
    assert_ne!(base_digest, digest_of(changed_script.as_path(), "ubuntu"));
    let changed_extra = scratch.path().join("changed-extra");
    write_multi_folder(changed_extra.as_path());
    write_file(changed_extra.join("assets/tool.txt").as_path(), b"tool?\n");
    assert_ne!(base_digest, digest_of(changed_extra.as_path(), "ubuntu"));
}

/// What:
///     Changing a file's name or the manifest text changes the digest.
/// Why:
///     A file's name and every byte of `recipe.json` are part of what runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('changes when a file name or the manifest text changes', () => { ... });
/// ```
#[test]
fn changes_when_a_file_name_or_manifest_text_changes() {
    let scratch = scratch();
    let base_folder = scratch.path().join("base");
    write_multi_folder(base_folder.as_path());
    let base_digest = digest_of(base_folder.as_path(), "ubuntu");
    let renamed = scratch.path().join("renamed");
    write_multi_folder(renamed.as_path());
    fs::rename(
        renamed.join("assets/tool.txt").as_path(),
        renamed.join("assets/tool2.txt").as_path(),
    )
    .expect("rename a fixture file");
    assert_ne!(base_digest, digest_of(renamed.as_path(), "ubuntu"));
    let manifest_changed = scratch.path().join("manifest");
    folder_recipe(
        manifest_changed.as_path(),
        &format!("{}\n", support::MULTI_MANIFEST),
        &[
            ("linux.sh", LINUX_SCRIPT),
            ("windows.ps1", support::WINDOWS_SCRIPT),
            ("assets/tool.txt", b"tool\n"),
        ],
    );
    assert_ne!(base_digest, digest_of(manifest_changed.as_path(), "ubuntu"));
}

/// What:
///     Changing the chosen system or the base changes the digest.
/// Why:
///     The system and the base are inside the digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('changes with the system and the base', () => { ... });
/// ```
#[test]
fn changes_with_the_system_and_the_base() {
    let scratch = scratch();
    let folder = scratch.path().join("multi");
    write_multi_folder(folder.as_path());
    assert_ne!(
        digest_of(folder.as_path(), "ubuntu"),
        digest_of(folder.as_path(), "windows")
    );
    let plain = scratch.path().join("plain");
    folder_recipe(
        plain.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu-plain\", \"script\": \"linux.sh\"}}\n",
        &[("linux.sh", LINUX_SCRIPT)],
    );
    let named = scratch.path().join("named");
    folder_recipe(
        named.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}\n",
        &[("linux.sh", LINUX_SCRIPT)],
    );
    assert_ne!(
        digest_of(plain.as_path(), "ubuntu"),
        digest_of(named.as_path(), "ubuntu")
    );
}

/// What:
///     Changing whether a file may be executed changes the digest,
///     and other mode bits do not.
/// Why:
///     Execute permission is what a machine runs and the rest of a mode is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('covers execute bits only', () => { ... });
/// ```
#[cfg(unix)]
#[test]
fn covers_execute_bits_and_no_other_mode_bit() {
    let scratch = scratch();
    let folder = scratch.path().join("modes");
    write_multi_folder(folder.as_path());
    let base_digest = digest_of(folder.as_path(), "ubuntu");
    set_mode(folder.join("assets/tool.txt").as_path(), 0o600);
    assert_eq!(base_digest, digest_of(folder.as_path(), "ubuntu"));
    set_mode(folder.join("assets/tool.txt").as_path(), 0o700);
    assert_ne!(base_digest, digest_of(folder.as_path(), "ubuntu"));
    let executable = read_recipe(folder.as_path(), "good", Some("ubuntu"))
        .expect("the fixture is valid after the mode change");
    assert!(executable.files[0].executable);
}

/// What:
///     A single script's digest leaves out its folder and changes with its system.
/// Why:
///     The shorthand recipe carries its name,
///     bytes and system the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('digests a single script without its place', () => { ... });
/// ```
#[test]
fn digests_a_single_script_without_its_place() {
    let scratch = scratch();
    let first = scratch.path().join("one").join("fix.sh");
    let second = scratch.path().join("two").join("fix.sh");
    write_file(first.as_path(), LINUX_SCRIPT);
    write_file(second.as_path(), LINUX_SCRIPT);
    let ubuntu: Recipe =
        read_recipe(first.as_path(), "good", None).expect("the script is a valid recipe");
    let moved = read_recipe(second.as_path(), "other-name", None)
        .expect("the moved script is a valid recipe");
    assert_eq!(ubuntu.digest, moved.digest);
    let cachyos =
        read_recipe(first.as_path(), "good", Some("cachyos")).expect("the script can name CachyOS");
    assert_ne!(ubuntu.digest, cachyos.digest);
}
