//! What:
//!     Fixture folders and refusal reading shared by the crate's tests.
//! Why:
//!     Each test writes a small recipe under the build directory and checks the answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/support.ts
//! export function scratch(): TempDir { return tempfile.tempdirIn() }
//! ```

use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// What:
///     A manifest naming Ubuntu and CachyOS on one script and Windows on another.
/// Why:
///     It has the shape the repository's generator writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MULTI_MANIFEST = '{"cachyos":...,"ubuntu":...,"windows":...}';
/// ```
pub const MULTI_MANIFEST: &str = "{\n  \"cachyos\": { \"base\": \"cachyos\", \"script\": \"linux.sh\" },\n  \"ubuntu\": { \"base\": \"ubuntu\", \"script\": \"linux.sh\" },\n  \"windows\": { \"base\": \"windows\", \"script\": \"windows.ps1\" }\n}\n";

/// The Linux script of the shared fixture.
pub const LINUX_SCRIPT: &[u8] = b"#!/bin/sh\necho linux\n";

/// The Windows script of the shared fixture.
pub const WINDOWS_SCRIPT: &[u8] = b"Write-Output 'windows'\n";

/// What:
///     A scratch folder below the build directory.
/// Why:
///     The repository's lint refuses a scratch folder under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = () => tempfile.tempdirIn(process.env.CARGO_TARGET_TMPDIR!);
/// ```
pub fn scratch() -> TempDir {
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("a scratch folder under the build directory");
}

/// What:
///     Sets a file's mode on Unix and does nothing elsewhere.
/// Why:
///     The tests state each fixture's mode rather than rely on the process mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, mode);
/// ```
#[cfg(unix)]
pub fn set_mode(
    path: &Path,
    mode: u32,
) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("set fixture mode");
}

/// What:
///     Sets a file's mode on a system without Unix modes.
/// Why:
///     The same fixture code compiles on Windows,
///     where it changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Windows has no chmod here.
/// ```
#[cfg(not(unix))]
pub fn set_mode(
    _path: &Path,
    _mode: u32,
) {
}

/// What:
///     Writes one file with its parent folders and a stated mode.
/// Why:
///     A fixture's execute bit and bytes must be the same on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, bytes, { mode: 0o644 });
/// ```
pub fn write_file(
    path: &Path,
    bytes: &[u8],
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make fixture folders");
    }
    fs::write(path, bytes).expect("write fixture file");
    set_mode(path, 0o644);
}

/// What:
///     Writes a recipe folder with its manifest and files.
/// Why:
///     Most tests start from this one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderRecipe(folder, manifest, files) { ... }
/// ```
pub fn folder_recipe(
    folder: &Path,
    manifest: &str,
    files: &[(&str, &[u8])],
) {
    fs::create_dir_all(folder).expect("make recipe folder");
    write_file(folder.join("recipe.json").as_path(), manifest.as_bytes());
    for (relative, bytes) in files {
        write_file(folder.join(relative).as_path(), bytes);
    }
}

/// What:
///     Writes the shared multi-system recipe folder.
/// Why:
///     Several tests compare the digest of this folder across locations and changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMultiFolder(folder);
/// ```
pub fn write_multi_folder(folder: &Path) {
    folder_recipe(
        folder,
        MULTI_MANIFEST,
        &[
            ("linux.sh", LINUX_SCRIPT),
            ("windows.ps1", WINDOWS_SCRIPT),
            ("assets/tool.txt", b"tool\n"),
        ],
    );
}

/// What:
///     The sentence of a refusal a test expected.
/// Why:
///     A test that gets a recipe instead says so with the digest it got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalText(result) { if (result.ok) throw new Error('expected a refusal'); return result.message; }
/// ```
pub fn refusal_text(
    result: Result<
        monochromatic_machine_image_recipe::Recipe,
        monochromatic_machine_image_recipe::RecipeRefusal,
    >
) -> String {
    return match result {
        Ok(recipe) => panic!("expected a refusal, got recipe digest {}", recipe.digest),
        Err(refusal) => refusal.to_string(),
    };
}
