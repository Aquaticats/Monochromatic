//! What:
//!  The pinned `cargo-nextest` snapshot and its checksum-guarded extraction.
//! Why:
//!  The fuzz image has no network and needs the static musl runner,
//!  so the host verifies the pinned archive before extracting it into the build context.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copyNextest, nextestCopyLines, nextestVersion } from './native-nextest-snapshot.ts';
//! ```

/// What:
///  `SourceSnapshotError` carries the download,
///  checksum and extraction refusals with their captured names.
/// Why:
///  Fixture cases check the exact refusal sentence for each rejected download path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// What:
///  `run_command` runs tar without a shell through the shared supervisor.
/// Why:
///  Extraction arguments include paths and must reach tar unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCommand } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_command::run_command;
/// What:
///  `resolve_lexically` resolves the cache folder as Node's `path.resolve` does.
/// Why:
///  The cache path is computed relative to the process working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // resolve('target/verification', 'nextest-cache');
/// ```
use crate::fuzz_options_paths::resolve_lexically;
/// What:
///  `sha256` and `hexadecimal_of_bytes` are the wrapper library's digest and lowercase hex encoder.
/// Why:
///  Reusing the linked library avoids a second digest implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { createHash } from 'node:crypto';
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::{
    sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256,
    text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes,
};
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The context,
///  archive and cache paths are passed and joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `NEXTEST_VERSION` is the pinned `cargo-nextest` release.
/// Why:
///  Every gate image uses the same runner version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestVersion = '0.9.148';
/// ```
pub const NEXTEST_VERSION: &str = "0.9.148";
/// What:
///  `NEXTEST_SHA256` is the pinned SHA-256 of the static musl release archive.
/// Why:
///  The downloaded bytes must match this exact archive before anything is extracted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestSha256 = 'bf92cb81450872d960ffa13857a83084d557ec0cdc141663d263bb23ef756f97';
/// ```
pub const NEXTEST_SHA256: &str =
    "bf92cb81450872d960ffa13857a83084d557ec0cdc141663d263bb23ef756f97";

/// What:
///  The release archive URL for the pinned version.
/// Why:
///  Both the download and its refusal sentence name the same URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestUrl = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${nextestVersion}/cargo-nextest-${nextestVersion}-x86_64-unknown-linux-musl.tar.gz`;
/// ```
pub fn nextest_url() -> String {
    // Fill the version into the pinned release URL.
    return format!(
        "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-{NEXTEST_VERSION}/cargo-nextest-{NEXTEST_VERSION}-x86_64-unknown-linux-musl.tar.gz"
    );
}

/// What:
///  The Containerfile lines that place the runner on `PATH` and check it starts.
/// Why:
///  The images these lines enter carry no Rust toolchain,
///  so the check names `cargo-nextest` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestCopyLines(): string[] {
///   return ['COPY cargo-nextest /usr/local/bin/cargo-nextest', 'RUN ["cargo-nextest", "--version"]'];
/// }
/// ```
pub fn nextest_copy_lines() -> Vec<String> {
    // Return both Containerfile instructions in order.
    return vec![
        String::from("COPY cargo-nextest /usr/local/bin/cargo-nextest"),
        String::from("RUN [\"cargo-nextest\", \"--version\"]"),
    ];
}

/// What:
///  One answer from the archive source.
/// Why:
///  The TypeScript fetch response exposes `ok`,
///  `status` and body bytes,
///  which this record mirrors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FetchResponse = { ok: boolean; status: number; arrayBuffer(): Promise<ArrayBuffer> };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextestFetchResponse {
    /// Whether the request answered successfully.
    pub ok: bool,
    /// HTTP status code.
    pub status: u16,
    /// Response body bytes.
    pub bytes: Vec<u8>,
}

/// What:
///  The typed seam where the archive download happens.
/// Why:
///  Production fetches over HTTPS (`nextest_archive_over_https.rs`),
///  while tests answer with a stand-in and open no connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fetch(url: string): Promise<Response>;
/// ```
pub trait NextestArchiveSource {
    /// Fetch one URL and return its status and bytes.
    fn fetch(
        &self,
        url: &str,
    ) -> Result<NextestFetchResponse, String>;
}

/// What:
///  Digest bytes with the wrapper library's SHA-256 and lowercase hex encoder.
/// Why:
///  The checksum comparison uses the same digest the TypeScript computes with Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex');
/// ```
fn sha256_hex(bytes: &[u8]) -> String {
    // Hash the bytes and encode them as lowercase hexadecimal.
    return hexadecimal_of_bytes(&sha256(bytes));
}

/// What:
///  Extract the verified nextest archive into the build context with tar.
/// Why:
///  The runner is a static executable and only the one file is copied out of the archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommand({ command: 'tar', args: ['--extract', '--gzip', `--file=${archive}`, `--directory=${context}`, 'cargo-nextest'], capture: true });
/// ```
pub fn extract_nextest_archive(
    archive: &Path,
    context: &Path,
    working_directory: &Path,
    tar_program: &Path,
) -> Result<(), SourceSnapshotError> {
    // Build the exact tar argument array with one argument per option and path.
    let arguments: Vec<String> = vec![
        String::from("--extract"),
        String::from("--gzip"),
        format!("--file={}", crate::fuzz_options_paths::path_text(archive)),
        format!("--directory={}", crate::fuzz_options_paths::path_text(context)),
        String::from("cargo-nextest"),
    ];
    // Run tar without a shell and drop its captured streams on success.
    run_command(
        tar_program,
        "tar",
        arguments.as_slice(),
        working_directory,
    )?;
    return Ok(());
}

/// What:
///  Fetch the pinned archive and write it to its cache path once its digest matches.
/// Why:
///  The gate snapshot and the fuzz command keep their own caches,
///  and neither may keep or extract an archive whose bytes were not checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function downloadArchive(archive: string): Promise<void> { ... }
/// ```
pub fn download_verified_archive(
    archive: &Path,
    source: &dyn NextestArchiveSource,
) -> Result<(), SourceSnapshotError> {
    let url: String = nextest_url();
    let response: NextestFetchResponse = match source.fetch(url.as_str()) {
        Ok(response) => response,
        Err(message) => {
            return Err(SourceSnapshotError::DownloadRequestFailed {
                message,
            });
        }
    };
    if !response.ok {
        return Err(SourceSnapshotError::NextestDownloadFailed {
            url,
            status: response.status,
        });
    }
    let actual: String = sha256_hex(&response.bytes);
    if actual != NEXTEST_SHA256 {
        return Err(SourceSnapshotError::NextestChecksumMismatch {
            version: String::from(NEXTEST_VERSION),
            actual,
            expected: String::from(NEXTEST_SHA256),
        });
    }
    // Write the verified archive into the cache only after the digest matches.
    if let Err(error) = std::fs::write(archive, &response.bytes) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    return Ok(());
}

/// What:
///  Download the pinned runner once when the cache lacks a verified archive,
///  then extract the one executable into the context.
/// Why:
///  Every gate image must carry the same runner without network during the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyNextest({ context }): Promise<void> { ... }
/// ```
pub fn copy_nextest_with_tar(
    context: &Path,
    working_directory: &Path,
    source: &dyn NextestArchiveSource,
    tar_program: &Path,
) -> Result<(), SourceSnapshotError> {
    // Resolve the cache folder below the working directory.
    let cache: PathBuf = resolve_lexically(
        working_directory,
        Path::new("target/verification/nextest-cache"),
    );
    if let Err(error) = std::fs::create_dir_all(&cache) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    // Name the cached archive exactly as TypeScript does.
    let archive_name: String = format!("cargo-nextest-{NEXTEST_VERSION}-musl.tar.gz");
    let archive: PathBuf = cache.join(&archive_name);
    // Read the cached archive only when the folder names it.
    let mut cached: Option<Vec<u8>> = None;
    let listing = match std::fs::read_dir(&cache) {
        Ok(listing) => listing,
        Err(error) => {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
    };
    for listed in listing {
        let entry = match listed {
            Ok(value) => value,
            Err(error) => {
                return Err(SourceSnapshotError::Io {
                    message: error.to_string(),
                });
            }
        };
        if entry.file_name().to_string_lossy() == archive_name.as_str() {
            match std::fs::read(&archive) {
                Ok(bytes) => cached = Some(bytes),
                Err(error) => {
                    return Err(SourceSnapshotError::Io {
                        message: error.to_string(),
                    });
                }
            }
        }
    }
    // Download only when the cached archive is absent or has the wrong digest.
    let needs_download: bool = match &cached {
        Some(bytes) => sha256_hex(bytes) != NEXTEST_SHA256,
        None => true,
    };
    if needs_download {
        download_verified_archive(&archive, source)?;
    }
    // Extract the verified archive into the build context.
    return extract_nextest_archive(&archive, context, working_directory, tar_program);
}

/// What:
///  Run the nextest snapshot through the system tar.
/// Why:
///  This is the default face of the ported TypeScript function once a download source is supplied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await copyNextest({ context });
/// ```
pub fn copy_nextest(
    context: &Path,
    working_directory: &Path,
    source: &dyn NextestArchiveSource,
) -> Result<(), SourceSnapshotError> {
    // Use tar from PATH for extraction.
    return copy_nextest_with_tar(context, working_directory, source, Path::new("tar"));
}
