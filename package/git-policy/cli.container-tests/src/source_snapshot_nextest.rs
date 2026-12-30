//! What:
//!  The locked `cargo-nextest` snapshot and its checksum-guarded extraction.
//! Why:
//!  The fuzz image has no network and needs the static musl runner,
//!  so the host verifies the archive the lock names before extracting it into the build context.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copyNextest, nextestCopyLines, nextestRelease } from './native-nextest-snapshot.ts';
//! ```

/// What:
///  `path_text` renders a path as UTF-8 text and `resolve_lexically` resolves a relative path without the filesystem.
/// Why:
///  The lock path and cache folder are spelled the same way every message and Node-compatible cache lookup expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.resolve('target/verification', 'nextest-cache').toString();
/// ```
use crate::fuzz_options_paths::{
    path_text,
    resolve_lexically,
};
/// What:
///  `LOCK_FILE_NAME` is the repository toolchain lock file's name.
/// Why:
///  the image reads its cargo-nextest release from the checkout's own lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCK_FILE_NAME = 'chromapm.lock.json';
/// ```
use crate::container_image_base_image_constants::LOCK_FILE_NAME;
/// What:
///  `tool_artifact_in_lock_text` reads one tool's release and platform archive from lock text.
/// Why:
///  the crate's existing lock reader already walks the lock's JSON shape for other tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { toolArtifactInLockText } from './remote-machine-pins.ts';
/// ```
use crate::remote_machine_pins::tool_artifact_in_lock_text;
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
///  `NEXTEST_LOCK_ROW` is the lock row's tool id for cargo-nextest.
/// Why:
///  the images read the release,
///  address and checksum from this row rather than typing them here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_LOCK_ROW = 'cargo:cargo-nextest';
/// ```
const NEXTEST_LOCK_ROW: &str = "cargo:cargo-nextest";
/// What:
///  `NEXTEST_LOCK_PLATFORM` is the lock artifact platform of the static musl runner.
/// Why:
///  the fuzz build image needs the statically linked x86-64 musl executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXTEST_LOCK_PLATFORM = 'linux-x64-musl';
/// ```
const NEXTEST_LOCK_PLATFORM: &str = "linux-x64-musl";

/// What:
///  `NextestRelease` holds the version,
///  archive address and SHA-256 a lock names for cargo-nextest.
/// Why:
///  every download,
///  cache check and extraction uses the values read together from the checkout's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NextestRelease = { readonly version: string; readonly url: string; readonly sha256: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextestRelease {
    /// The release version string from the lock row.
    pub version: String,
    /// The archive download address from the lock artifact row.
    pub url: String,
    /// The lowercase hexadecimal SHA-256 digest from the lock artifact row.
    pub sha256: String,
}

/// What:
///  `nextest_release_from_lock_text` reads the locked cargo-nextest release,
///  address and checksum from lock text.
/// Why:
///  the image build takes the runner the lock names and refuses a lock missing the row with a repair sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestReleaseFromLockText({ lockText, lockPath }): NextestRelease { ... }
/// ```
pub fn nextest_release_from_lock_text(
    lock_text: &str,
    lock_path: &str,
) -> Result<NextestRelease, SourceSnapshotError> {
    // Build the sentence a lock without the complete row refuses with.
    let absent_sentence: String = format!(
        "{lock_path} names no complete tools.{NEXTEST_LOCK_ROW} row with a {NEXTEST_LOCK_PLATFORM} url and sha256; run `pants --no-pantsd run //:chromapm.update` to record the cargo-nextest release and commit the lock"
    );
    // Read the row with the crate's existing lock reader.
    let artifact = match tool_artifact_in_lock_text(
        lock_text,
        lock_path,
        NEXTEST_LOCK_ROW,
        NEXTEST_LOCK_PLATFORM,
        absent_sentence.as_str(),
    ) {
        Ok(value) => value,
        Err(failure) => {
            return Err(SourceSnapshotError::NextestLockRefused {
                message: failure.message().to_owned(),
            });
        }
    };
    return Ok(NextestRelease {
        version: artifact.release,
        url: artifact.tarball_url,
        sha256: artifact.tarball_sha256,
    });
}

/// What:
///  `nextest_release_for_working_directory` finds the checkout lock above a working directory and reads its nextest release.
/// Why:
///  the images are built from a checkout's package folder,
///  so the lock is the nearest chromapm.lock.json above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestReleaseForWorkingDirectory({ workingDirectory }): NextestRelease { ... }
/// ```
pub fn nextest_release_for_working_directory(
    working_directory: &Path,
) -> Result<NextestRelease, SourceSnapshotError> {
    // Start from an absolute spelling of the working directory.
    let start: PathBuf = if working_directory.is_absolute() {
        resolve_lexically(working_directory, Path::new("."))
    } else {
        let current = match std::env::current_dir() {
            Ok(path) => path,
            Err(error) => {
                return Err(SourceSnapshotError::Io {
                    message: error.to_string(),
                });
            }
        };
        resolve_lexically(current.as_path(), working_directory)
    };
    // Walk upward from the package folder to the checkout root's lock.
    let mut directory: Option<&Path> = Some(start.as_path());
    while let Some(current) = directory {
        let candidate: PathBuf = current.join(LOCK_FILE_NAME);
        match std::fs::read_to_string(candidate.as_path()) {
            Ok(text) => {
                let lock_path: String = path_text(candidate.as_path());
                return nextest_release_from_lock_text(text.as_str(), lock_path.as_str());
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                directory = current.parent();
            }
            Err(error) => {
                return Err(SourceSnapshotError::NextestLockRefused {
                    message: format!("{}: {error}", path_text(candidate.as_path())),
                });
            }
        }
    }
    return Err(SourceSnapshotError::NextestLockRefused {
        message: format!(
            "no {LOCK_FILE_NAME} in {} or any directory above it, so the images cannot read the locked cargo-nextest; run from inside the repository that holds the lock",
            path_text(start.as_path())
        ),
    });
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
        format!(
            "--directory={}",
            crate::fuzz_options_paths::path_text(context)
        ),
        String::from("cargo-nextest"),
    ];
    // Run tar without a shell and drop its captured streams on success.
    run_command(tar_program, "tar", arguments.as_slice(), working_directory)?;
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
    release: &NextestRelease,
) -> Result<(), SourceSnapshotError> {
    let response: NextestFetchResponse = match source.fetch(release.url.as_str()) {
        Ok(response) => response,
        Err(message) => {
            return Err(SourceSnapshotError::DownloadRequestFailed {
                message,
            });
        }
    };
    if !response.ok {
        return Err(SourceSnapshotError::NextestDownloadFailed {
            url: release.url.clone(),
            status: response.status,
        });
    }
    let actual: String = sha256_hex(&response.bytes);
    if actual != release.sha256 {
        return Err(SourceSnapshotError::NextestChecksumMismatch {
            version: release.version.clone(),
            actual,
            expected: release.sha256.clone(),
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
    // Read the release from the checkout lock above the working directory.
    let release: NextestRelease = nextest_release_for_working_directory(working_directory)?;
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
    // Name the cached archive after the locked release version.
    let archive_name: String = format!("cargo-nextest-{}-musl.tar.gz", release.version);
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
        Some(bytes) => sha256_hex(bytes) != release.sha256,
        None => true,
    };
    if needs_download {
        download_verified_archive(&archive, source, &release)?;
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
