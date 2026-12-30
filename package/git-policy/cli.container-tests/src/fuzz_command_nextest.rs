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
/// Import command execution and capture controls.
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import the real download of the pinned archive.
use crate::nextest_archive_over_https::HttpsNextestArchive;
/// Import the locked release reader and its checked download,
/// which the gate snapshot uses too.
use crate::source_snapshot_nextest::{
    NextestArchiveSource,
    NextestRelease,
    download_verified_archive,
    nextest_release_for_working_directory,
};
/// Import filesystem calls for the cache and extraction.
use std::fs;
/// Import path types for the context and cache.
use std::path::{
    Path,
    PathBuf,
};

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
///  The cache key includes the locked version and its musl target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const archiveName = `cargo-nextest-${release.version}-musl.tar.gz`;
/// ```
fn archive_file_name(release: &NextestRelease) -> String {
    return format!("cargo-nextest-{}-musl.tar.gz", release.version);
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
///  A cached archive is accepted only after its SHA-256 matches the pinned release.
///  Otherwise the archive is downloaded and checked the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyNextest({ context }): Promise<void> { ... }
/// ```
pub struct VerifiedNextestSnapshot<'source> {
    /// Asked only when the cache lacks a matching archive.
    pub source: &'source dyn NextestArchiveSource,
}

/// What:
///  `impl VerifiedNextestSnapshot` builds the production copier that downloads a missing archive over HTTPS.
/// Why:
///  a fresh checkout has no cached archive,
///  so the command must be able to fetch one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyNextest({ source: new HttpsNextestArchive() });
/// ```
impl VerifiedNextestSnapshot<'_> {
    /// What:
    ///  Build the snapshot copier that downloads over HTTPS.
    /// Why:
    ///  A fresh checkout has no cached archive,
    ///  so the command has to be able to fetch one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// copyNextest({ context });
    /// ```
    pub fn production() -> VerifiedNextestSnapshot<'static> {
        return VerifiedNextestSnapshot {
            source: &HttpsNextestArchive,
        };
    }
}

/// What:
///  `impl NextestSnapshot for VerifiedNextestSnapshot` checks the cache for an archive whose SHA-256 matches the pinned release,
///  downloads it through its source when none matches,
///  verifies it the same way and extracts it into the context.
/// Why:
///  a cached archive is accepted only after its digest matches,
///  so a truncated or swapped cache file never becomes the runner the command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cached = readMatching(cacheDir); const bytes = cached ?? await source.download(); verifySha256(bytes); extract(bytes, context);
/// ```
impl NextestSnapshot for VerifiedNextestSnapshot<'_> {
    /// Check the cache,
    /// download if needed and extract into the context.
    fn copy_nextest(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
        context: &Path,
    ) -> Result<(), FuzzCommandError> {
        let release: NextestRelease =
            nextest_release_for_working_directory(runtime.working_directory)?;
        let cache: PathBuf = runtime
            .working_directory
            .join("target/verification/nextest-cache");
        if let Err(error) = fs::create_dir_all(&cache) {
            return Err(FuzzCommandError::Named {
                name: String::from("Error"),
                message: error.to_string(),
            });
        }
        let archive_name: String = archive_file_name(&release);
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
            Some(bytes) => sha256_hex(bytes.as_slice()) == release.sha256,
            None => false,
        };
        if !cache_matches {
            download_verified_archive(archive.as_path(), self.source, &release)?;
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
