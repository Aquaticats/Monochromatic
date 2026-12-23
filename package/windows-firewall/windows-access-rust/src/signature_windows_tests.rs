//! Controls for reading the signing company of embedded and catalog signatures.

/// What:
///     `use super::*;` pulls every name of `signature_windows.rs` into this test module,
///     including `signature_company` and any private helper.
/// Why:
///     The controls below check real signed,
///     unsigned and tampered files through that reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as signatureWindows from './signature_windows.ts';
/// ```
use super::*;

/// `test_scratch_root` is the build-directory folder tests may write in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = join(manifestDir, 'target', 'test-scratch');
/// ```
fn test_scratch_root() -> std::path::PathBuf {
    // What:     `env!("CARGO_MANIFEST_DIR")` reads the crate folder at compile time;
    //           `.join("...")` appends path parts into an owned `PathBuf`.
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
    // `.expect("...")` panics with that message on failure.
    std::fs::create_dir_all(&root).expect("creating the test scratch directory");
    return root;
}

/// A missing file returns a Windows error carrying the operation name and message.
#[test]
fn missing_file_keeps_windows_message() {
    // `.join("...")` builds the full path of a file this test never creates;
    // `&missing` lends the path to the reader and `.expect_err("...")` unwraps the `Err` value.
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
    // What:     `Path::new(r"...")` wraps a raw path literal without copying it;
    //           two `.expect(...)` calls unwrap two layers: the check must succeed
    //           and `cmd.exe` must be signed.
    // Why:      `cmd.exe` is catalog-signed, which exercises that lookup path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const company = signatureCompany('C:\\Windows\\System32\\cmd.exe')!;
    // assert.equal(company, 'Microsoft Corporation');
    // ```
    let company = signature_company(std::path::Path::new(r"C:\Windows\System32\cmd.exe"))
        .expect("checking cmd.exe's signature")
        .expect("cmd.exe is signed");
    assert_eq!(company, "Microsoft Corporation");
}

/// An embedded-signed Windows program reports Microsoft Corporation as its company.
#[test]
fn embedded_signed_program_reports_company() {
    // `MpSigStub.exe` carries an embedded signature, the other lookup path.
    let company = signature_company(std::path::Path::new(r"C:\Windows\System32\MpSigStub.exe"))
        .expect("checking MpSigStub.exe's signature")
        .expect("MpSigStub.exe is signed");
    assert_eq!(company, "Microsoft Corporation");
}

/// An unsigned file and a tampered signed copy both report no signature.
#[test]
fn unsigned_and_tampered_files_report_no_company() {
    // `format!("...{}", std::process::id())` puts this test process's number into the file name;
    // `b"..."` is a byte-string literal written as the file content.
    let plain =
        test_scratch_root().join(format!("wfwc-build4-unsigned-{}.bin", std::process::id()));
    std::fs::write(&plain, b"not signed at all").expect("writing the unsigned file");
    let unsigned_company = signature_company(&plain).expect("checking the unsigned file");
    // `None` is the absent `Option` variant: an unsigned file has no company.
    assert_eq!(unsigned_company, None);
    std::fs::remove_file(&plain).expect("removing the unsigned file");
    let tampered =
        test_scratch_root().join(format!("wfwc-build4-tampered-{}.exe", std::process::id()));
    // `std::fs::read(...)` returns the whole file as a growable `Vec<u8>`;
    // `.expect("...")` unwraps the read result.
    let mut bytes =
        std::fs::read(r"C:\Windows\System32\cmd.exe").expect("reading cmd.exe for a tampered copy");
    let last = bytes.len() - 1;
    // `^=` is bitwise exclusive-or assignment: this flips every bit of the last byte,
    // so the signature no longer matches the file.
    bytes[last] ^= 0xFF;
    std::fs::write(&tampered, &bytes).expect("writing the tampered copy");
    let tampered_company = signature_company(&tampered).expect("checking the tampered copy");
    assert_eq!(tampered_company, None);
    std::fs::remove_file(&tampered).expect("removing the tampered copy");
}

/// Runs one PowerShell script and returns its standard output when it succeeds.
#[cfg(windows)]
fn run_powershell(script: &str) -> String {
    // What:     `Command::new("powershell")` starts a process;
    //           `.args([...])` passes the flags and script text, and `.output()` waits
    //           and captures stdout and stderr.
    // Why:      The test certificate and its signing exist only through the Windows PowerShell module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', script]);
    // ```
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .expect("PowerShell starts");
    // `output.status.success()` is true when the script exited with code zero;
    // `String::from_utf8_lossy(&output.stdout)` renders bytes as text with bad bytes replaced.
    assert!(
        output.status.success(),
        "PowerShell failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // `.into_owned()` turns the borrowed lossy text into an owned `String` the caller keeps.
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
        // What:     `format!("...")` builds one PowerShell cleanup script with named placeholders
        //           `{subject}` and `{path}` filled from the fields below;
        //           `.display()` renders the path for the script.
        // Why:      The test certificate lives in the machine and current-user stores,
        //           so it must be removed together with the copied file when the test ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const script = `$ErrorActionPreference='Stop'; ...`;
        // ```
        let script = format!(
            "$ErrorActionPreference='Stop'; $subject='{subject}'; foreach($location in 'LocalMachine','CurrentUser'){{ foreach($name in 'My','Root'){{ $store=New-Object System.Security.Cryptography.X509Certificates.X509Store($name,$location); $store.Open('ReadWrite'); $found=@($store.Certificates | Where-Object {{ $_.Subject -eq $subject }}); foreach($cert in $found){{ $store.Remove($cert) }}; $store.Close() }} }}; Remove-Item -LiteralPath '{path}' -Force -ErrorAction SilentlyContinue",
            subject = self.subject,
            path = self.path.display(),
        );
        // `let _ = ...output()` runs the cleanup and discards both the result and its captured output;
        // a destructor cannot report a failure.
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script.as_str()])
            .output();
    }
}

/// Creates a copied executable signed by a freshly made certificate whose subject has only a common name.
#[cfg(windows)]
fn sign_copy_with_common_name_only(label: &str) -> CommonNameSignedFile {
    // `format!` with a multi-line placeholder list builds the scratch file path;
    // `crate::com::next_counter()` keeps it unique in this process.
    let path = test_scratch_root().join(format!(
        "wfwc-build4-{label}-{}.exe",
        crate::com::next_counter()
    ));
    let subject = format!("CN=Wfwc Build4 Only {label} {}", crate::com::next_counter());
    let source = std::env::current_exe().expect("the test executable path");
    // The PowerShell script copies this test executable,
    // makes a self-signed code-signing certificate with a common name only,
    // trusts it in the machine root store and signs the copy.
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
    // `.as_path()` borrows the stored `PathBuf` as a path slice for the reader.
    let company = signature_company(signed.path.as_path()).expect("the signed file is readable");
    // `Some(signed.subject.trim_start_matches("CN=").to_string())` wraps the subject
    // with its `CN=` prefix removed, copied into owned text.
    assert_eq!(
        company,
        Some(signed.subject.trim_start_matches("CN=").to_string())
    );
}

/// A signed file held open for writing and deleting still passes the signature check.
#[cfg(windows)]
#[test]
fn signature_check_shares_file_with_writer_and_deleter() {
    // What:     `GENERIC_WRITE` is the write-access right a file handle asks for;
    //           it is imported here, inside the test, because only this test opens a handle.
    // Why:      The check must open a file the updater already holds open for writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Native FFI access right constant.
    // ```
    use windows::Win32::Foundation::GENERIC_WRITE;
    // What:     `CreateFileW` opens a file handle with shared access;
    //           `DELETE` is the delete-access right,
    //           `FILE_SHARE_READ` lets other readers keep the file open,
    //           `FILE_ATTRIBUTE_NORMAL` is the plain attribute
    //           and `OPEN_EXISTING` requires the file to already exist.
    // Why:      This reproduces the updater's handle that the signature check must open beside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Native FFI file-open flags.
    // ```
    use windows::Win32::Storage::FileSystem::{
        CreateFileW,
        DELETE,
        FILE_ATTRIBUTE_NORMAL,
        FILE_SHARE_READ,
        OPEN_EXISTING,
    };
    let signed = sign_copy_with_common_name_only("share");
    // `encode_utf16().chain(once(0)).collect()` builds the null-terminated wide path as in other tests.
    let wide: Vec<u16> = signed
        .path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // `.0` reads the number inside each Win32 constant tuple struct;
    // `|` combines the two access rights into one bit mask.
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
    // `let _closed: windows::core::Result<()>` holds the close result, which cannot be returned here.
    let _closed: windows::core::Result<()> =
        unsafe { windows::Win32::Foundation::CloseHandle(handle) };
}
