//! What:
//!     Tests for missing files,
//!     paths leaving the folder,
//!     links,
//!     empty scripts and unusable names.
//! Why:
//!     Each refusal must name the file and what is wrong in one sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refusals.unit.test.ts
//! describe('readRecipe refusals', () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::read_recipe;
use support::{
    LINUX_SCRIPT,
    MULTI_MANIFEST,
    WINDOWS_SCRIPT,
    folder_recipe,
    refusal_text,
    scratch,
    write_file,
};

/// What:
///     A missing recipe path is refused with the path in the sentence.
/// Why:
///     A wrong path is the first mistake a person makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a missing recipe path', () => { ... });
/// ```
#[test]
fn refuses_a_missing_recipe_path() {
    let scratch = scratch();
    let missing = scratch.path().join("gone");
    let text = refusal_text(read_recipe(missing.as_path(), "good", None));
    assert!(
        text.contains("gone"),
        "sentence did not name the path: {text}"
    );
    assert!(
        text.contains("missing"),
        "sentence did not say missing: {text}"
    );
}

/// What:
///     A folder without `recipe.json` is refused naming that file.
/// Why:
///     A folder recipe needs its manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a folder without recipe.json', () => { ... });
/// ```
#[test]
fn refuses_a_folder_without_recipe_json() {
    let scratch = scratch();
    let folder = scratch.path().join("empty-folder");
    std::fs::create_dir_all(folder.as_path()).expect("make empty folder");
    let text = refusal_text(read_recipe(folder.as_path(), "good", None));
    assert!(
        text.contains("recipe.json"),
        "sentence did not name the manifest: {text}"
    );
    assert!(
        text.contains("missing"),
        "sentence did not say missing: {text}"
    );
}

/// What:
///     A manifest naming a script that is not in the folder is refused naming both.
/// Why:
///     A missing script cannot run in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a script the folder does not hold', () => { ... });
/// ```
#[test]
fn refuses_a_script_the_folder_does_not_hold() {
    let scratch = scratch();
    let folder = scratch.path().join("no-script");
    folder_recipe(
        folder.as_path(),
        MULTI_MANIFEST,
        &[("windows.ps1", WINDOWS_SCRIPT)],
    );
    let text = refusal_text(read_recipe(folder.as_path(), "good", Some("ubuntu")));
    assert!(
        text.contains("linux.sh"),
        "sentence did not name the missing script: {text}"
    );
    assert!(
        text.contains("recipe.json"),
        "sentence did not name the manifest: {text}"
    );
}

/// What:
///     A script path leaving the folder is refused and repeated in the sentence.
/// Why:
///     A script outside the folder is not part of the recipe handed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a script path holding ..', () => { ... });
/// ```
#[test]
fn refuses_a_script_path_leaving_the_folder() {
    let scratch = scratch();
    let cases = [
        "../outside.sh",
        "sub/../../outside.sh",
        "/etc/passwd",
        "..\\outside.sh",
        "sub//linux.sh",
        "./linux.sh",
        "C:outside.sh",
    ];
    for at in 0..cases.len() {
        let script: &str = cases[at];
        let folder = scratch.path().join(format!("escape-{at}"));
        let escaped: String = script.replace('\\', "\\\\");
        let manifest =
            format!("{{\"ubuntu\": {{\"base\": \"ubuntu\", \"script\": \"{escaped}\"}}}}");
        folder_recipe(
            folder.as_path(),
            manifest.as_str(),
            &[("linux.sh", LINUX_SCRIPT), ("Windows", b"x")],
        );
        let text = refusal_text(read_recipe(folder.as_path(), "good", None));
        assert!(
            text.contains("recipe.json"),
            "sentence did not name the manifest: {text}"
        );
        assert!(
            text.contains(script),
            "sentence did not repeat {script}: {text}"
        );
    }
}

/// What:
///     A link in a recipe folder is refused naming the link.
/// Why:
///     A link can lead outside the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a symlink in a recipe folder', () => { ... });
/// ```
#[cfg(unix)]
#[test]
fn refuses_a_link_in_a_recipe_folder() {
    use std::os::unix::fs::symlink;
    let scratch = scratch();
    let outside = scratch.path().join("outside.sh");
    write_file(outside.as_path(), LINUX_SCRIPT);
    let folder = scratch.path().join("linked");
    folder_recipe(
        folder.as_path(),
        MULTI_MANIFEST,
        &[("windows.ps1", WINDOWS_SCRIPT)],
    );
    symlink(outside.as_path(), folder.join("linux.sh")).expect("make a symlink");
    let text = refusal_text(read_recipe(folder.as_path(), "good", Some("ubuntu")));
    assert!(
        text.contains("linux.sh"),
        "sentence did not name the link: {text}"
    );
    assert!(text.contains("link"), "sentence did not say link: {text}");
}

/// What:
///     A recipe path that is a link is refused naming the link.
/// Why:
///     The handed path itself must be a regular file or a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a symlink as the recipe path', () => { ... });
/// ```
#[cfg(unix)]
#[test]
fn refuses_a_link_as_the_recipe_path() {
    use std::os::unix::fs::symlink;
    let scratch = scratch();
    let folder = scratch.path().join("real");
    folder_recipe(
        folder.as_path(),
        MULTI_MANIFEST,
        &[("linux.sh", LINUX_SCRIPT)],
    );
    let link = scratch.path().join("link-to-recipe");
    symlink(folder.as_path(), link.as_path()).expect("make a symlink");
    let text = refusal_text(read_recipe(link.as_path(), "good", Some("ubuntu")));
    assert!(
        text.contains("link-to-recipe"),
        "sentence did not name the link: {text}"
    );
    assert!(text.contains("link"), "sentence did not say link: {text}");
}

/// What:
///     An empty script in the chosen target is refused naming the script.
/// Why:
///     An empty script prepares nothing and names no failing step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an empty script', () => { ... });
/// ```
#[test]
fn refuses_an_empty_script_in_a_folder() {
    let scratch = scratch();
    let folder = scratch.path().join("empty-script");
    folder_recipe(
        folder.as_path(),
        MULTI_MANIFEST,
        &[("linux.sh", b""), ("windows.ps1", WINDOWS_SCRIPT)],
    );
    let text = refusal_text(read_recipe(folder.as_path(), "good", Some("ubuntu")));
    assert!(
        text.contains("linux.sh"),
        "sentence did not name the script: {text}"
    );
    assert!(text.contains("empty"), "sentence did not say empty: {text}");
}

/// What:
///     An empty script file is refused naming that file.
/// Why:
///     Single script recipes are checked the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an empty single script', () => { ... });
/// ```
#[test]
fn refuses_an_empty_single_script() {
    let scratch = scratch();
    let script = scratch.path().join("empty.sh");
    write_file(script.as_path(), b"");
    let text = refusal_text(read_recipe(script.as_path(), "good", None));
    assert!(
        text.contains("empty.sh"),
        "sentence did not name the script: {text}"
    );
    assert!(text.contains("empty"), "sentence did not say empty: {text}");
}

/// What:
///     A wrong script for a target is refused naming the script.
/// Why:
///     Another system's target must not be empty either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an empty script of another target', () => { ... });
/// ```
#[test]
fn refuses_an_empty_script_of_another_target() {
    let scratch = scratch();
    let folder = scratch.path().join("other-empty");
    folder_recipe(
        folder.as_path(),
        MULTI_MANIFEST,
        &[("linux.sh", LINUX_SCRIPT), ("windows.ps1", b"")],
    );
    let text = refusal_text(read_recipe(folder.as_path(), "good", Some("ubuntu")));
    assert!(
        text.contains("windows.ps1"),
        "sentence did not name the script: {text}"
    );
    assert!(text.contains("empty"), "sentence did not say empty: {text}");
}

/// What:
///     Names mvm cannot use are refused naming the recipe path and the name.
/// Why:
///     The name becomes the account's recipe and image name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a name mvm cannot use', () => { ... });
/// ```
#[test]
fn refuses_names_mvm_cannot_use() {
    let scratch = scratch();
    let script = scratch.path().join("valid.sh");
    write_file(script.as_path(), LINUX_SCRIPT);
    let bad_names = [
        "",
        "bad name",
        "bad_name",
        "bad/name",
        "ubuntu",
        "windows-plain",
        "cachyos",
    ];
    for name in bad_names {
        let text = refusal_text(read_recipe(script.as_path(), name, None));
        assert!(
            text.contains("valid.sh"),
            "sentence did not name the recipe path for {name:?}: {text}"
        );
        assert!(
            text.contains(name) || name.is_empty(),
            "sentence did not name the name {name:?}: {text}"
        );
    }
}

/// What:
///     A script with an unknown extension is refused naming the file.
/// Why:
///     Only `.sh` and `.ps1` recipes are described by the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a script with another extension', () => { ... });
/// ```
#[test]
fn refuses_a_script_with_another_extension() {
    let scratch = scratch();
    let script = scratch.path().join("notes.txt");
    write_file(script.as_path(), LINUX_SCRIPT);
    let text = refusal_text(read_recipe(script.as_path(), "good", None));
    assert!(
        text.contains("notes.txt"),
        "sentence did not name the script: {text}"
    );
    assert!(
        text.contains(".sh"),
        "sentence did not name accepted extensions: {text}"
    );
}
