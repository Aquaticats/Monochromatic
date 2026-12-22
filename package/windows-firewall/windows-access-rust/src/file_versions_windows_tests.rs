//! Controls for reading a program file's product name from its version resource.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// `test_scratch_root` is the build-directory folder tests may write in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = join(manifestDir, 'target', 'test-scratch');
/// ```
fn test_scratch_root() -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
    std::fs::create_dir_all(&root).expect("creating the test scratch directory");
    return root;
}

/// A missing file returns a Windows error carrying the operation name and message.
#[test]
fn missing_file_keeps_windows_message() {
    let missing = test_scratch_root().join("wfwc-build4-missing-product.exe");
    let error = product_name(&missing).expect_err("a missing file has no product name");
    assert_eq!(error.operation(), "reading file metadata for product name");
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
    let path = test_scratch_root().join(format!("wfwc-build4-plain-{}.bin", std::process::id()));
    std::fs::write(&path, b"not a versioned executable").expect("writing the plain file");
    let name = product_name(&path).expect("reading a plain file's product name");
    assert_eq!(name, None);
    std::fs::remove_file(&path).expect("removing the plain file");
}

/// The Windows command shell reports its product name from its version resource.
#[test]
fn windows_command_shell_has_a_product_name() {
    let name = product_name(std::path::Path::new(r"C:\Windows\System32\cmd.exe"))
        .expect("reading cmd.exe's product name")
        .expect("cmd.exe has a version resource");
    assert!(name.contains("Windows"));
    assert!(name.contains("Operating System"));
}
