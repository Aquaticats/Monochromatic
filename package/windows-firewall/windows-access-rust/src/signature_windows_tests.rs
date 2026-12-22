//! Controls for reading the signing company of embedded and catalog signatures.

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
    let missing = test_scratch_root().join("wfwc-build4-missing-signature.exe");
    let error = signature_company(&missing).expect_err("a missing file has no signature");
    assert_eq!(error.operation(), "CreateFileW (signature check)");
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

/// A catalog-signed Windows program reports Microsoft Corporation as its company.
#[test]
fn catalog_signed_program_reports_company() {
    let company = signature_company(std::path::Path::new(r"C:\Windows\System32\cmd.exe"))
        .expect("checking cmd.exe's signature")
        .expect("cmd.exe is signed");
    assert_eq!(company, "Microsoft Corporation");
}

/// An embedded-signed Windows program reports Microsoft Corporation as its company.
#[test]
fn embedded_signed_program_reports_company() {
    let company = signature_company(std::path::Path::new(r"C:\Windows\System32\MpSigStub.exe"))
        .expect("checking MpSigStub.exe's signature")
        .expect("MpSigStub.exe is signed");
    assert_eq!(company, "Microsoft Corporation");
}

/// An unsigned file and a tampered signed copy both report no signature.
#[test]
fn unsigned_and_tampered_files_report_no_company() {
    let plain =
        test_scratch_root().join(format!("wfwc-build4-unsigned-{}.bin", std::process::id()));
    std::fs::write(&plain, b"not signed at all").expect("writing the unsigned file");
    let unsigned_company = signature_company(&plain).expect("checking the unsigned file");
    assert_eq!(unsigned_company, None);
    std::fs::remove_file(&plain).expect("removing the unsigned file");
    let tampered =
        test_scratch_root().join(format!("wfwc-build4-tampered-{}.exe", std::process::id()));
    let mut bytes =
        std::fs::read(r"C:\Windows\System32\cmd.exe").expect("reading cmd.exe for a tampered copy");
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    std::fs::write(&tampered, &bytes).expect("writing the tampered copy");
    let tampered_company = signature_company(&tampered).expect("checking the tampered copy");
    assert_eq!(tampered_company, None);
    std::fs::remove_file(&tampered).expect("removing the tampered copy");
}
