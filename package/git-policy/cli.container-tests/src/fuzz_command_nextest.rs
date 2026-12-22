//! What:
//!  The cargo-nextest release cache,
//!  checksum check and extraction into the fuzz build context.
//! Why:
//!  The CachyOS fuzz build image has no network,
//!  so the pinned musl cargo-nextest is copied into the context and installed by the Containerfile.
//!  Captured from `package/git-policy/cli/bin/native-nextest-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copyNextest, nextestCopyLines } from '../../cli/bin/native-nextest-snapshot.ts';
//! ```

/// Import the existing content digest helper for the pinned archive check.
use crate::container_image_sha256::sha256_hex;
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import command execution and capture controls.
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};
/// Import filesystem calls for the cache and extraction.
use std::fs;
/// Import path types for the context and cache.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Pinned cargo-nextest release version.
/// Why:
///  Every image receives the same statically linked runner release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestVersion = '0.9.148';
/// ```
pub const NEXTEST_VERSION: &str = "0.9.148";
/// What:
///  SHA-256 of the pinned musl cargo-nextest archive.
/// Why:
///  The cache accepts only the exact release asset before extracting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestSha256 = 'bf92cb81450872d960ffa13857a83084d557ec0cdc141663d263bb23ef756f97';
/// ```
pub const NEXTEST_ARCHIVE_SHA256: &str =
    "bf92cb81450872d960ffa13857a83084d557ec0cdc141663d263bb23ef756f97";
/// What:
///  Release asset URL the pinned archive comes from.
/// Why:
///  A missing or mismatched cache names this URL in its download refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestUrl = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${nextestVersion}/cargo-nextest-${nextestVersion}-x86_64-unknown-linux-musl.tar.gz`;
/// ```
pub const NEXTEST_ARCHIVE_URL: &str = "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-0.9.148/cargo-nextest-0.9.148-x86_64-unknown-linux-musl.tar.gz";
/// What:
///  File name of the executable copied into the build context and image.
/// Why:
///  The Containerfile copies this name to `/usr/local/bin/cargo-nextest`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contextFileName = 'cargo-nextest';
/// ```
const CONTEXT_FILE_NAME: &str = "cargo-nextest";
/// What:
///  File name of the cached archive below `target/verification/nextest-cache`.
/// Why:
///  The cache key includes the pinned version and its musl target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const archiveName = `cargo-nextest-${nextestVersion}-musl.tar.gz`;
/// ```
fn archive_file_name() -> String {
    return format!("cargo-nextest-{NEXTEST_VERSION}-musl.tar.gz");
}

/// What:
///  Return the two Containerfile lines that install and check cargo-nextest.
/// Why:
///  The build Containerfile checks the runner itself because the image carries no Rust toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestCopyLines(): string[] {
///   return [`COPY ${contextFileName} /usr/local/bin/cargo-nextest`, 'RUN ["cargo-nextest", "--version"]'];
/// }
/// ```
pub fn nextest_copy_lines() -> Vec<String> {
    return vec![
        format!("COPY {CONTEXT_FILE_NAME} /usr/local/bin/cargo-nextest"),
        String::from("RUN [\"cargo-nextest\", \"--version\"]"),
    ];
}

/// What:
///  `NextestArchiveDownloader` is the typed integration point for fetching the pinned archive.
/// Why:
///  No HTTPS client dependency is declared in this crate,
///  so production reports the missing helper while a later shared client can fill the same seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DownloadArchive = (url: string, archive: string) => Promise<void>;
/// ```
pub trait NextestArchiveDownloader {
    /// Download and verify the pinned archive into its cache path.
    fn download(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
        url: &str,
        archive_path: &Path,
    ) -> Result<(), FuzzCommandError>;
}

/// What:
///  `MissingNextestDownloader` reports that no linked HTTPS helper can fetch the archive.
/// Why:
///  Returning a typed refusal preserves the missing dependency as a failure instead of a fake success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError('...');
/// ```
pub struct MissingNextestDownloader;

impl NextestArchiveDownloader for MissingNextestDownloader {
    /// Return the typed missing-downloader refusal.
    fn download(
        &self,
        _runtime: &mut FuzzCommandRuntime<'_>,
        url: &str,
        _archive_path: &Path,
    ) -> Result<(), FuzzCommandError> {
        return Err(FuzzCommandError::MissingNextestDownloader {
            url: String::from(url),
            version: String::from(NEXTEST_VERSION),
        });
    }
}

/// What:
///  `NextestSnapshot` ensures one build context holds the pinned cargo-nextest executable.
/// Why:
///  Tests inject a stand-in that performs the same extraction without downloading the real archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyNextest({ context });
/// ```
pub trait NextestSnapshot {
    /// Copy the extracted runner into the build context.
    fn copy_nextest(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
        context: &Path,
    ) -> Result<(), FuzzCommandError>;
}

/// What:
///  `VerifiedNextestSnapshot` checks the cache digest and extracts the pinned runner.
/// Why:
///  A cached archive accepted only after its SHA-256 matches the pinned release;
///  otherwise the typed downloader seam is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyNextest({ context }): Promise<void> { ... }
/// ```
pub struct VerifiedNextestSnapshot<'downloader> {
    /// Downloader used only when the cache lacks a matching archive.
    pub downloader: &'downloader dyn NextestArchiveDownloader,
}

impl VerifiedNextestSnapshot<'_> {
    /// What:
    ///  Build the default production snapshot copier with the missing downloader seam.
    /// Why:
    ///  The CLI can still use a cache that already holds the pinned archive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// copyNextest({ context });
    /// ```
    pub fn production() -> VerifiedNextestSnapshot<'static> {
        return VerifiedNextestSnapshot {
            downloader: &MissingNextestDownloader,
        };
    }
}

impl NextestSnapshot for VerifiedNextestSnapshot<'_> {
    /// Check the cache,
    /// download through the seam if needed and extract into the context.
    fn copy_nextest(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
        context: &Path,
    ) -> Result<(), FuzzCommandError> {
        let cache: PathBuf = runtime
            .working_directory
            .join("target/verification/nextest-cache");
        if let Err(error) = fs::create_dir_all(&cache) {
            return Err(FuzzCommandError::Named {
                name: String::from("Error"),
                message: error.to_string(),
            });
        }
        let archive_name: String = archive_file_name();
        let archive: PathBuf = cache.join(archive_name.as_str());
        let mut cached: Option<Vec<u8>> = None;
        if let Ok(entries) = fs::read_dir(&cache) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy() == archive_name
                    && let Ok(bytes) = fs::read(entry.path())
                {
                    cached = Some(bytes);
                }
            }
        }
        let cache_matches: bool = match cached.as_ref() {
            Some(bytes) => sha256_hex(bytes.as_slice()) == NEXTEST_ARCHIVE_SHA256,
            None => false,
        };
        if !cache_matches {
            self.downloader.download(
                runtime,
                NEXTEST_ARCHIVE_URL,
                archive.as_path(),
            )?;
        }
        let arguments: Vec<String> = vec![
            String::from("--extract"),
            String::from("--gzip"),
            format!("--file={}", archive.to_string_lossy()),
            format!("--directory={}", context.to_string_lossy()),
            String::from(CONTEXT_FILE_NAME),
        ];
        let _extracted = run_command(
            runtime,
            "tar",
            arguments.as_slice(),
            CaptureMode::Capture,
            false,
            NO_DEADLINE,
        )?;
        return Ok(());
    }
}
