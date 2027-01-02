//! What:
//!     Tests for wrong manifest shapes,
//!     unknown systems and bases,
//!     and wrong system words.
//! Why:
//!     A manifest that names nothing a machine can prepare must be refused naming its file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manifest-refusals.unit.test.ts
//! describe('recipe.json checks', () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::read_recipe;
use support::{
    LINUX_SCRIPT,
    WINDOWS_SCRIPT,
    folder_recipe,
    refusal_text,
    scratch,
    write_file,
};

/// What:
///     Makes a folder holding one manifest and a Linux script.
/// Why:
///     Each manifest case only needs its own `recipe.json` text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderWithManifest(folder: Path, manifest: string) { ... }
/// ```
fn folder_with_manifest(
    folder: &std::path::Path,
    manifest: &str,
) {
    folder_recipe(
        folder,
        manifest,
        &[("linux.sh", LINUX_SCRIPT), ("windows.ps1", WINDOWS_SCRIPT)],
    );
}

/// What:
///     Reads one manifest and answers its refusal sentence.
/// Why:
///     The manifest cases differ only in what `recipe.json` holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalOf = (folder: Path, system?: string) => refusalText(readRecipe(folder, 'good', system));
/// ```
fn refusal_of(
    folder: &std::path::Path,
    system: Option<&str>,
) -> String {
    return refusal_text(read_recipe(folder, "good", system));
}

/// What:
///     Invalid JSON,
///     a non-object and an empty object are refused naming `recipe.json`.
/// Why:
///     The manifest must be an object with at least one target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a manifest that is not a system object', () => { ... });
/// ```
#[test]
fn refuses_a_manifest_that_is_not_a_system_object() {
    let scratch = scratch();
    let cases = [
        ("not json", "JSON"),
        ("[]", "object"),
        ("{}", "no system"),
        ("{\"ubuntu\": []}", "object"),
        ("{\"ubuntu\": {\"base\": \"ubuntu\"}}", "script"),
        ("{\"ubuntu\": {\"script\": \"linux.sh\"}}", "base"),
        (
            "{\"ubuntu\": {\"base\": 7, \"script\": \"linux.sh\"}}",
            "base",
        ),
        (
            "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": false}}",
            "script",
        ),
    ];
    for (at, (manifest, expected)) in cases.iter().enumerate() {
        let folder = scratch.path().join(format!("case-{at}"));
        folder_with_manifest(folder.as_path(), manifest);
        let text = refusal_of(folder.as_path(), None);
        assert!(
            text.contains("recipe.json"),
            "case {at} did not name recipe.json: {text}"
        );
        assert!(
            text.contains(expected),
            "case {at} did not mention {expected}: {text}"
        );
    }
}

/// What:
///     An unknown system key or system word is refused naming it.
/// Why:
///     Only Ubuntu,
///     CachyOS and Windows have recipes in the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an unknown system', () => { ... });
/// ```
#[test]
fn refuses_an_unknown_system() {
    let scratch = scratch();
    let folder = scratch.path().join("unknown-key");
    let manifest = "{\"debian\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}";
    folder_with_manifest(folder.as_path(), manifest);
    let text = refusal_of(folder.as_path(), None);
    assert!(
        text.contains("recipe.json"),
        "sentence did not name recipe.json: {text}"
    );
    assert!(
        text.contains("debian"),
        "sentence did not name the system: {text}"
    );
    let multi = scratch.path().join("multi");
    folder_with_manifest(
        multi.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}",
    );
    let text = refusal_of(multi.as_path(), Some("debian"));
    assert!(
        text.contains("recipe.json"),
        "sentence did not name recipe.json: {text}"
    );
    assert!(
        text.contains("debian"),
        "sentence did not name the system: {text}"
    );
    let script = scratch.path().join("valid.sh");
    write_file(script.as_path(), LINUX_SCRIPT);
    let text = refusal_text(read_recipe(script.as_path(), "good", Some("debian")));
    assert!(
        text.contains("valid.sh"),
        "sentence did not name the script: {text}"
    );
    assert!(
        text.contains("debian"),
        "sentence did not name the system: {text}"
    );
}

/// What:
///     A chosen system the folder does not name is refused naming the manifest.
/// Why:
///     A target that does not exist cannot be prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a chosen system the folder does not name', () => { ... });
/// ```
#[test]
fn refuses_a_chosen_system_the_folder_does_not_name() {
    let scratch = scratch();
    let folder = scratch.path().join("one-only");
    folder_with_manifest(
        folder.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}",
    );
    let text = refusal_of(folder.as_path(), Some("windows"));
    assert!(
        text.contains("recipe.json"),
        "sentence did not name recipe.json: {text}"
    );
    assert!(
        text.contains("windows"),
        "sentence did not name the system: {text}"
    );
}

/// What:
///     A folder naming several systems and no choice is refused naming them.
/// Why:
///     One bake prepares one system,
///     so the caller must choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a multi-target folder without a choice', () => { ... });
/// ```
#[test]
fn refuses_a_multi_target_folder_without_a_choice() {
    let scratch = scratch();
    let folder = scratch.path().join("several");
    folder_with_manifest(folder.as_path(), support::MULTI_MANIFEST);
    let text = refusal_of(folder.as_path(), None);
    assert!(
        text.contains("recipe.json"),
        "sentence did not name recipe.json: {text}"
    );
    assert!(
        text.contains("ubuntu"),
        "sentence did not name ubuntu: {text}"
    );
    assert!(
        text.contains("windows"),
        "sentence did not name windows: {text}"
    );
}

/// What:
///     An unknown base,
///     or one of another system,
///     is refused naming the base.
/// Why:
///     A base mvm does not boot would leave the recipe without a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses an unknown base', () => { ... });
/// ```
#[test]
fn refuses_an_unknown_base() {
    let scratch = scratch();
    let cases = [
        ("debian", "ubuntu", "debian"),
        ("windows", "ubuntu", "windows"),
        ("ubuntu", "windows", "ubuntu"),
    ];
    for (at, (base, system, expected)) in cases.iter().enumerate() {
        let folder = scratch.path().join(format!("base-{at}"));
        let manifest =
            format!("{{\"{system}\": {{\"base\": \"{base}\", \"script\": \"linux.sh\"}}}}");
        folder_with_manifest(folder.as_path(), manifest.as_str());
        let text = refusal_of(folder.as_path(), None);
        assert!(
            text.contains("recipe.json"),
            "case {at} did not name recipe.json: {text}"
        );
        assert!(
            text.contains(expected),
            "case {at} did not name {expected}: {text}"
        );
    }
}

/// What:
///     A script whose extension does not fit the chosen system is refused naming both.
/// Why:
///     A shell script runs only on the two Linux systems and PowerShell only on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a system the script extension cannot run', () => { ... });
/// ```
#[test]
fn refuses_a_system_the_script_extension_cannot_run() {
    let scratch = scratch();
    let shell = scratch.path().join("linux.sh");
    write_file(shell.as_path(), LINUX_SCRIPT);
    let text = refusal_text(read_recipe(shell.as_path(), "good", Some("windows")));
    assert!(
        text.contains("linux.sh"),
        "sentence did not name the script: {text}"
    );
    assert!(
        text.contains("windows"),
        "sentence did not name the system: {text}"
    );
    let powershell = scratch.path().join("setup.ps1");
    write_file(powershell.as_path(), WINDOWS_SCRIPT);
    let text = refusal_text(read_recipe(powershell.as_path(), "good", Some("ubuntu")));
    assert!(
        text.contains("setup.ps1"),
        "sentence did not name the script: {text}"
    );
    assert!(
        text.contains("ubuntu"),
        "sentence did not name the system: {text}"
    );
}
