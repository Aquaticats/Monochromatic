//! The tests of the real Podman reader:
//! the id a reference names,
//! and the words that say it names none.
//! Why:
//! The reader behind `PodmanApi` was the one part the cleanup's controls never reached,
//! so its placement of `sha256:`,
//! its truncation to the twelve characters the listing holds and its list of "no such image" words were a guess
//! (Low 8 of the alpha.21 read).
//! Each control runs a stand-in `podman` program,
//! which is a stand-in and not a capture:
//! no claim about this machine's Podman rests on one.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
};

use crate::lean::podman_cleanup::PodmanApi;
use crate::lean::podman_real::RealPodman;
use crate::lean::test_support::scratch;

/// What:
/// `fn stand_in(directory: &Path, name: &str, stdout: &str, stderr: &str, status: i32) -> PathBuf` writes a program that answers as
/// the case needs and answers where it is.
/// Why:
/// The reader starts the program it is given,
/// so a control gives it this one instead of this machine's Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = (directory: string, name: string, stdout: string, stderr: string, status: number): string => { const path = join(directory, name); writeFileSync(path, `#!/bin/sh\nprintf '%s' '${stdout}'\nprintf '%s\\n' '${stderr}' >&2\nexit ${status}\n`); chmodSync(path, 0o755); return path; };
/// ```
fn stand_in(
    directory: &Path,
    name: &str,
    stdout: &str,
    stderr: &str,
    status: i32,
) -> PathBuf {
    let path: PathBuf = directory.join(name);
    let text: String = format!(
        "#!/bin/sh\nprintf '%s' '{stdout}'\nprintf '%s\\n' '{stderr}' >&2\nexit {status}\n"
    );
    fs::write(&path, text).expect("write the stand-in");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return path;
}

#[test]
fn the_id_a_reference_names_is_read_without_its_algorithm_and_short_enough_to_compare() {
    let root = scratch();
    // What: the inspect answer is a whole id with its algorithm, which the listing never carries.
    // Why: a comparison of the two as they come says every tag has moved, and the image is kept for a reason that is not one
    // (Low 8 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // const podman = RealPodman.running(standIn(root, 'podman', 'sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n', '', 0));
    // assert.equal(podman.imageIdOf('localhost/gate:s1'), 'aaaaaaaaaaaa');
    // ```
    let program: PathBuf = stand_in(
        root.path(),
        "podman",
        "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
        "",
        0,
    );
    let podman: RealPodman = RealPodman::running(&program);
    assert_eq!(
        podman.image_id_of("localhost/gate:s1"),
        Ok(Some(String::from("aaaaaaaaaaaa")))
    );
}

/// What:
/// `fn refusing(directory: &Path, name: &str, said: &str, exists_status: i32) -> PathBuf` writes a program that refuses
/// `image inspect` with the words given and ends `image exists` with the status given.
/// Why:
/// The reader asks both,
/// and each case sets the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusing = (directory: string, name: string, said: string, existsStatus: number): string
/// ```
fn refusing(
    directory: &Path,
    name: &str,
    said: &str,
    exists_status: i32,
) -> PathBuf {
    let path: PathBuf = directory.join(name);
    let text: String = format!(
        "#!/bin/sh\n[ \"$2\" = exists ] && exit {exists_status}\nprintf '%s\\n' '{said}' >&2\nexit 125\n"
    );
    fs::write(&path, text).expect("write the stand-in");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return path;
}

#[test]
fn whether_there_is_an_image_is_read_from_the_exit_status_and_never_from_the_words() {
    let root = scratch();
    // `Error: <id>: image not known` with status 125 is what `podman image inspect` 6.2.1 answered for a made-up id on
    // 2026-12-23, and `podman image exists` ended with status 1 for it. The other sentence is made up.
    let gone: PathBuf = refusing(
        root.path(),
        "gone",
        "Error: deadbeefdead: image not known",
        1,
    );
    let podman: RealPodman = RealPodman::running(&gone);
    assert_eq!(podman.image_exists("deadbeefdead"), Ok(false));
    assert_eq!(podman.image_id_of("deadbeefdead"), Ok(None));
    // The same words about an image that is there are a failure.
    for (name, status) in [("there", 0), ("storage", 125)] {
        let program: PathBuf = refusing(
            root.path(),
            name,
            "Error: deadbeefdead: image not known",
            status,
        );
        let answer: Result<Option<String>, String> =
            RealPodman::running(&program).image_id_of("deadbeefdead");
        assert_eq!(
            answer,
            Err(String::from("Error: deadbeefdead: image not known")),
            "{name}"
        );
    }
    let there: RealPodman = RealPodman::running(&root.path().join("there"));
    assert_eq!(there.image_exists("deadbeefdead"), Ok(true));
    let broken: Result<bool, String> =
        RealPodman::running(&root.path().join("storage")).image_exists("deadbeefdead");
    assert!(
        broken
            .as_ref()
            .is_err_and(|reason| return reason.contains("125")),
        "{broken:?}"
    );
}
