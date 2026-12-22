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

/// Runs one PowerShell script and returns its standard output when it succeeds.
#[cfg(windows)]
fn run_powershell(script: &str) -> String {
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .expect("PowerShell starts");
    assert!(
        output.status.success(),
        "PowerShell failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

/// A certificate with only a common name signs a copied executable and is cleaned up on drop.
struct CommonNameSignedFile {
    /// The signed file path.
    path: std::path::PathBuf,
    /// The certificate subject that identifies the test certificate.
    subject: String,
}

impl Drop for CommonNameSignedFile {
    fn drop(&mut self) {
        let script = format!(
            "$ErrorActionPreference='Stop'; $subject='{subject}'; foreach($location in 'LocalMachine','CurrentUser'){{ foreach($name in 'My','Root'){{ $store=New-Object System.Security.Cryptography.X509Certificates.X509Store($name,$location); $store.Open('ReadWrite'); $found=@($store.Certificates | Where-Object {{ $_.Subject -eq $subject }}); foreach($cert in $found){{ $store.Remove($cert) }}; $store.Close() }} }}; Remove-Item -LiteralPath '{path}' -Force -ErrorAction SilentlyContinue",
            subject = self.subject,
            path = self.path.display(),
        );
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script.as_str()])
            .output();
    }
}

/// Creates a copied executable signed by a freshly made certificate whose subject has only a common name.
#[cfg(windows)]
fn sign_copy_with_common_name_only(label: &str) -> CommonNameSignedFile {
    let path = test_scratch_root().join(format!(
        "wfwc-build4-{label}-{}.exe",
        crate::com::next_counter()
    ));
    let subject = format!("CN=Wfwc Build4 Only {label} {}", crate::com::next_counter());
    let source = std::env::current_exe().expect("the test executable path");
    let script = format!(
        "$ErrorActionPreference='Stop'; $subject='{subject}'; Copy-Item -LiteralPath '{source}' -Destination '{path}' -Force; $cert=New-SelfSignedCertificate -Subject $subject -Type CodeSigningCert -KeyUsage DigitalSignature -CertStoreLocation Cert:\\LocalMachine\\My -NotAfter (Get-Date).AddYears(1); $store=New-Object System.Security.Cryptography.X509Certificates.X509Store('Root','LocalMachine'); $store.Open('ReadWrite'); $store.Add($cert); $store.Close(); Set-AuthenticodeSignature -FilePath '{path}' -Certificate $cert | Out-Null; $signature=Get-AuthenticodeSignature -FilePath '{path}'; if($signature.Status -ne 'Valid'){{ throw \"signature status is $($signature.Status): $($signature.StatusMessage)\" }}",
        subject = subject,
        source = source.display(),
        path = path.display(),
    );
    let _ = run_powershell(script.as_str());
    return CommonNameSignedFile {
        path,
        subject,
    };
}

/// A valid certificate with no organization reports its common name as the company.
#[cfg(windows)]
#[test]
fn certificate_without_organization_uses_common_name() {
    let signed = sign_copy_with_common_name_only("cn");
    let company = signature_company(signed.path.as_path()).expect("the signed file is readable");
    assert_eq!(
        company,
        Some(signed.subject.trim_start_matches("CN=").to_string())
    );
}

/// A signed file held open for writing and deleting still passes the signature check.
#[cfg(windows)]
#[test]
fn signature_check_shares_file_with_writer_and_deleter() {
    use windows::Win32::Foundation::GENERIC_WRITE;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW,
        DELETE,
        FILE_ATTRIBUTE_NORMAL,
        FILE_SHARE_READ,
        OPEN_EXISTING,
    };
    let signed = sign_copy_with_common_name_only("share");
    let wide: Vec<u16> = signed
        .path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let access = GENERIC_WRITE.0 | DELETE.0;
    // SAFETY: the wide path is null-terminated and the handle is closed below.
    let handle = unsafe {
        CreateFileW(
            windows::core::PCWSTR(wide.as_ptr()),
            access,
            FILE_SHARE_READ,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    }
    .expect("the signed file opens for the updater-style handle");
    let company = signature_company(signed.path.as_path()).expect("the signature check opens");
    assert_eq!(
        company,
        Some(signed.subject.trim_start_matches("CN=").to_string())
    );
    // SAFETY: the handle came from CreateFileW above and is closed once here.
    let _closed: windows::core::Result<()> =
        unsafe { windows::Win32::Foundation::CloseHandle(handle) };
}
