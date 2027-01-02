//! What:
//!     Tests for the recipes the reader accepts and the shape it answers.
//! Why:
//!     A folder and one script are both recipes and each field reaches a bake.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading.unit.test.ts
//! describe('readRecipe', () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::{
    Recipe,
    System,
    read_recipe,
};
use support::{
    LINUX_SCRIPT,
    MULTI_MANIFEST,
    WINDOWS_SCRIPT,
    folder_recipe,
    scratch,
    write_file,
    write_multi_folder,
};

/// What:
///     A digest is 32 lower-case hexadecimal characters.
/// Why:
///     The digest names an image and this is the length the plan keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDigest = (text: string) => /^[0-9a-f]{32}$/.test(text);
/// ```
fn assert_digest(digest: &str) {
    assert_eq!(digest.len(), 32);
    for character in digest.chars() {
        assert!(
            character.is_ascii_hexdigit() && !character.is_ascii_uppercase(),
            "digest {digest} holds a character that is not lower-case hex"
        );
    }
}

/// What:
///     Reads a multi-system folder for Ubuntu and checks every answered field.
/// Why:
///     The folder holds every file it copies,
///     sorted by path,
///     with its script chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads a folder recipe for one chosen system', () => { ... });
/// ```
#[test]
fn reads_a_folder_recipe_for_one_chosen_system() {
    let scratch = scratch();
    let folder = scratch.path().join("my-recipe");
    write_multi_folder(folder.as_path());
    let recipe: Recipe = read_recipe(folder.as_path(), "my-recipe-2", Some("ubuntu"))
        .expect("the multi-system folder is a valid recipe");
    assert_eq!(recipe.name, "my-recipe-2");
    assert_eq!(recipe.system, System::Ubuntu);
    assert_eq!(recipe.base, "ubuntu");
    assert_eq!(recipe.script, "linux.sh");
    assert_digest(recipe.digest.as_str());
    let mut paths: Vec<&str> = Vec::new();
    for file in &recipe.files {
        paths.push(file.path.as_str());
    }
    assert_eq!(
        paths,
        vec!["assets/tool.txt", "linux.sh", "recipe.json", "windows.ps1"]
    );
    let linux = &recipe.files[1];
    assert_eq!(linux.bytes, LINUX_SCRIPT);
    assert!(!linux.executable);
    assert_eq!(linux.sha256.len(), 64);
    let windows = &recipe.files[3];
    assert_eq!(windows.bytes, WINDOWS_SCRIPT);
}

/// What:
///     A folder with one target is read without naming a system.
/// Why:
///     The plan picks the only target when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads a one-target folder without a chosen system', () => { ... });
/// ```
#[test]
fn reads_a_one_target_folder_without_a_system_choice() {
    let scratch = scratch();
    let folder = scratch.path().join("one");
    let manifest = "{\"ubuntu\": {\"base\": \"ubuntu-plain\", \"script\": \"linux.sh\"}}\n";
    folder_recipe(folder.as_path(), manifest, &[("linux.sh", LINUX_SCRIPT)]);
    let recipe = read_recipe(folder.as_path(), "one", None).expect("one target needs no choice");
    assert_eq!(recipe.system, System::Ubuntu);
    assert_eq!(recipe.base, "ubuntu-plain");
    assert_eq!(recipe.script, "linux.sh");
}

/// What:
///     A folder can be read for its Windows target.
/// Why:
///     The chosen script and base change with the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('chooses the Windows target of a folder', () => { ... });
/// ```
#[test]
fn chooses_the_windows_target_of_a_folder() {
    let scratch = scratch();
    let folder = scratch.path().join("multi");
    write_multi_folder(folder.as_path());
    let recipe = read_recipe(folder.as_path(), "multi", Some("windows"))
        .expect("the folder names a windows target");
    assert_eq!(recipe.system, System::Windows);
    assert_eq!(recipe.base, "windows");
    assert_eq!(recipe.script, "windows.ps1");
    assert_eq!(recipe.files.len(), 4);
}

/// What:
///     A `.sh` file is an Ubuntu recipe by default and can name CachyOS.
/// Why:
///     The plan's shorthand gives a single script the system its extension starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads a single shell script with its default and named system', () => { ... });
/// ```
#[test]
fn reads_a_single_shell_script_with_default_and_named_system() {
    let scratch = scratch();
    let script_path = scratch.path().join("fix.sh");
    write_file(script_path.as_path(), LINUX_SCRIPT);
    let ubuntu = read_recipe(script_path.as_path(), "fix", None)
        .expect("a shell script is an Ubuntu recipe");
    assert_eq!(ubuntu.system, System::Ubuntu);
    assert_eq!(ubuntu.base, "ubuntu");
    assert_eq!(ubuntu.script, "fix.sh");
    assert_eq!(ubuntu.files.len(), 1);
    assert_eq!(ubuntu.files[0].path, "fix.sh");
    assert_eq!(ubuntu.files[0].bytes, LINUX_SCRIPT);
    assert_digest(ubuntu.digest.as_str());
    let cachyos = read_recipe(script_path.as_path(), "fix", Some("cachyos"))
        .expect("a shell script can name CachyOS");
    assert_eq!(cachyos.system, System::Cachyos);
    assert_eq!(cachyos.base, "cachyos");
    assert_eq!(cachyos.script, "fix.sh");
}

/// What:
///     A `.ps1` file is a Windows recipe by default.
/// Why:
///     PowerShell scripts prepare Windows machines in the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads a single PowerShell script as a Windows recipe', () => { ... });
/// ```
#[test]
fn reads_a_single_powershell_script_as_windows() {
    let scratch = scratch();
    let script_path = scratch.path().join("setup.ps1");
    write_file(script_path.as_path(), WINDOWS_SCRIPT);
    let recipe = read_recipe(script_path.as_path(), "setup", None)
        .expect("a PowerShell script is a Windows recipe");
    assert_eq!(recipe.system, System::Windows);
    assert_eq!(recipe.base, "windows");
    assert_eq!(recipe.script, "setup.ps1");
    assert_eq!(recipe.files.len(), 1);
}

/// What:
///     A manifest with several targets can hold one repeated script.
/// Why:
///     Both Linux systems use the same script in the repository's generated folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads the CachyOS target of a folder that repeats a script', () => { ... });
/// ```
#[test]
fn reads_the_cachyos_target_of_a_folder_that_repeats_a_script() {
    let scratch = scratch();
    let folder = scratch.path().join("repeat");
    folder_recipe(
        folder.as_path(),
        MULTI_MANIFEST,
        &[("linux.sh", LINUX_SCRIPT), ("windows.ps1", WINDOWS_SCRIPT)],
    );
    let recipe = read_recipe(folder.as_path(), "repeat", Some("cachyos"))
        .expect("the folder names a cachyos target");
    assert_eq!(recipe.system, System::Cachyos);
    assert_eq!(recipe.base, "cachyos");
    assert_eq!(recipe.script, "linux.sh");
}
