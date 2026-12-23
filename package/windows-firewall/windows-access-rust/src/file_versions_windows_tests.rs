//! Controls for reading a program file's product name from its version resource.

/// What:
///     `use super::*;` pulls every name of `file_versions_windows.rs` into this test module,
///     including the function `product_name` and any private helper.
/// Why:
///     The controls below read real files' product names through that one reader on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fileVersionsWindows from './file_versions_windows.ts';
/// ```
use super::*;

/// `test_scratch_root` is the build-directory folder tests may write in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = join(manifestDir, 'target', 'test-scratch');
/// ```
fn test_scratch_root() -> std::path::PathBuf {
    // What:     `env!("CARGO_MANIFEST_DIR")` reads the crate folder at compile time into a `&str`;
    //           `.join("...")` appends path parts and returns an owned `PathBuf`.
    // Why:      The repository keeps scratch under the build directory, never `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = path.join(import.meta.dirname, 'target', 'test-scratch');
    // ```
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
    // `create_dir_all(&root)` creates the folder with any missing parents;
    // `.expect("...")` panics with the message if the file system refuses.
    std::fs::create_dir_all(&root).expect("creating the test scratch directory");
    return root;
}

/// A missing file returns a Windows error carrying the operation name and message.
#[test]
fn missing_file_keeps_windows_message() {
    // `.join("...")` builds the full path of a file this test never creates.
    let missing = test_scratch_root().join("wfwc-build4-missing-product.exe");
    // `&missing` lends the path to the reader;
    // `.expect_err("...")` unwraps the `Err` value and panics on a success.
    let error = product_name(&missing).expect_err("a missing file has no product name");
    assert_eq!(error.operation(), "reading file metadata for product name");
    // `.to_lowercase()` lower-cases the message so the check holds on any Windows display language casing.
    assert!(
        error
            .message()
            .to_lowercase()
            .contains("cannot find the file")
            || error.message().to_lowercase().contains("file not found"),
        "unexpected message: {}",
        error.message()
    );
}

/// A file with no version resource has no product name rather than an error.
#[test]
fn file_without_version_resource_has_no_product_name() {
    // `format!("...{}", std::process::id())` puts this test process's number into the file name,
    // so parallel runs cannot collide on one file.
    let path = test_scratch_root().join(format!("wfwc-build4-plain-{}.bin", std::process::id()));
    // `b"..."` is a byte-string literal; `&path` lends the path and `.expect(...)` unwraps the write result.
    std::fs::write(&path, b"not a versioned executable").expect("writing the plain file");
    let name = product_name(&path).expect("reading a plain file's product name");
    // `None` is the absent `Option` variant: no product name, no error.
    assert_eq!(name, None);
    std::fs::remove_file(&path).expect("removing the plain file");
}

/// The Windows command shell reports its product name from its version resource.
#[test]
fn windows_command_shell_has_a_product_name() {
    // Two `.expect(...)` calls unwrap two layers of `Result`: the read must succeed
    // and `cmd.exe` must have a version resource.
    let name = product_name(std::path::Path::new(r"C:\Windows\System32\cmd.exe"))
        .expect("reading cmd.exe's product name")
        .expect("cmd.exe has a version resource");
    // `.contains(&str)` checks a substring is present in the owned product name.
    assert!(name.contains("Windows"));
    assert!(name.contains("Operating System"));
}
