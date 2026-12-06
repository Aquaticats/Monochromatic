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
//! no claim about this machine's Podman rests on
//! one.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
};

use crate::lean_podman_cleanup::PodmanApi;
use crate::lean_podman_real::RealPodman;
use crate::test_scratch::scratch;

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

#[test]
fn a_reference_that_names_no_image_is_an_answer_and_any_other_refusal_is_not() {
    let root = scratch();
    let cases: [(&str, &str, Result<Option<String>, ()>); 3] = [
        // `podman image inspect` prints this for a name it cannot look up (`cmd/podman/inspect/inspect.go:240` of podman v5.5.0,
        // `fmt.Errorf("no such object: %q", name)`).
        (
            "no-such-object",
            "Error: no such object: \"localhost/gate:s1\"",
            Ok(None),
        ),
        // The storage error's own words, which are in the installed `podman` 6.2.1 binary.
        (
            "no-such-image",
            "Error: no such image: localhost/gate:s1",
            Ok(None),
        ),
        // The word `podman rmi` uses when it does not know an id, which `image inspect` does not print: it is a refusal the reader
        // must not read as "gone", so the image is kept.
        ("image-not-known", "Error: image not known", Err(())),
    ];
    for (name, said, expected) in cases {
        let program: PathBuf = stand_in(root.path(), name, "", said, 125);
        let podman: RealPodman = RealPodman::running(&program);
        let answer: Result<Option<String>, String> = podman.image_id_of("localhost/gate:s1");
        match expected {
            Ok(nothing) => assert_eq!(answer, Ok(nothing), "{name}"),
            Err(()) => {
                let refusal: String =
                    answer.expect_err("a refusal the reader does not understand is not an answer");
                assert!(refusal.contains("image not known"), "{name}: {refusal}");
            }
        }
    }
}

#[test]
fn the_words_that_say_a_reference_names_no_image_are_the_producers_own() {
    // What: the list holds the two forms a producer writes and no third.
    // Why: `unable to find image` was in the list, nothing `podman image inspect` prints says it, and it is not in the installed
    // podman 6.2.1 binary; a form nothing prints makes a real refusal read as "kept" and hides the fact that the reader is guessing
    // (Low 8 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // assert.deepEqual([...NOT_AN_IMAGE], ['no such image', 'no such object']);
    // ```
    assert_eq!(
        Vec::from(crate::lean_podman_real::NOT_AN_IMAGE),
        vec!["no such image", "no such object"]
    );
}
