//! What:
//!  The typed refusals of the snapshot and layered build ports.
//! Why:
//!  The captured TypeScript errors carry a stable name and an exact sentence,
//!  and callers need to tell a refusal from an underlying operating system error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error {}
//! ```

/// What:
///  `SourceSnapshotError` holds every refusal the snapshot modules report,
///  their message text and the JavaScript error class name they mirror.
///  The sibling `std::io::Error` is wrapped only by the `Io` variant.
/// Why:
///  Fixture comparisons check both `name` and `message`,
///  so each variant carries the operands of its captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotError = Error & { name: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceSnapshotError {
    /// One or more snapshot entries failed to copy.
    CopyFailed {
        /// Number of entries that failed.
        count: usize,
        /// Build context named in the sentence.
        context: std::path::PathBuf,
        /// Failure sentences in entry order.
        failures: Vec<String>,
    },
    /// A command could not start or its output could not be read.
    CommandStartFailed {
        /// Command word and first argument.
        step: String,
    },
    /// A command exited with a nonzero status or a signal.
    CommandFailed {
        /// Command word and first argument.
        step: String,
        /// Exit code when the command exited by itself.
        status: Option<i32>,
        /// Signal name when a signal ended the command.
        signal: Option<String>,
        /// Captured standard error text.
        stderr: String,
    },
    /// The metadata document was not an object.
    CargoMetadataInvalidObject,
    /// The metadata document lacked a package array.
    CargoMetadataMissingPackages,
    /// One package entry was not an object.
    CargoMetadataPackageNotObject,
    /// One package entry had no targets array.
    CargoMetadataPackageWithoutTargets,
    /// One target lacked a string kind list or a string source path.
    CargoMetadataTargetInvalid,
    /// A target source path lay outside its crate directory.
    TargetOutsideCrate {
        /// Source path Cargo reported.
        source_path: std::path::PathBuf,
        /// Crate directory below `package`.
        crate_folder: String,
    },
    /// A target had no kind with a stand-in file.
    TargetKindWithoutStandIn {
        /// Target source path relative to its crate.
        inside: String,
        /// Crate directory below `package`.
        crate_folder: String,
        /// Comma-separated target kinds Cargo reported.
        kinds: String,
    },
    /// The vendor output lacked the expected image source mapping.
    VendorMissingMapping,
    /// The nextest download answered a non-success status.
    NextestDownloadFailed {
        /// URL requested.
        url: String,
        /// HTTP status code.
        status: u16,
    },
    /// The downloaded nextest archive differed from the pinned digest.
    NextestChecksumMismatch {
        /// Pinned release version.
        version: String,
        /// Actual lowercase hexadecimal digest.
        actual: String,
        /// Pinned lowercase hexadecimal digest.
        expected: String,
    },
    /// A download request rejected with its own error message.
    DownloadRequestFailed {
        /// Message from the archive source.
        message: String,
    },
    /// The lock could not supply the pinned nextest release.
    NextestLockRefused {
        /// Sentence naming the lock,
        /// row or command that repairs it.
        message: String,
    },
    /// An operating system call failed.
    Io {
        /// Operating system error text.
        message: String,
    },
    /// Cargo metadata output was not valid JSON.
    InvalidMetadataJson {
        /// Parser error text.
        message: String,
    },
}

/// The inherent method that reports the JavaScript error class name of each variant.
impl SourceSnapshotError {
    /// What:
    ///  Return the JavaScript error class name the captured refusal recorded.
    /// Why:
    ///  Fixtures compare `error.name` alongside the exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        // Match the variants whose wrapped errors are not NativeVerificationError.
        match self {
            SourceSnapshotError::DownloadRequestFailed {
                ..
            }
            | SourceSnapshotError::Io {
                ..
            } => return "Error",
            SourceSnapshotError::InvalidMetadataJson {
                ..
            } => return "SyntaxError",
            _ => return "NativeVerificationError",
        }
    }
}

/// Renders the captured TypeScript sentence of each variant for `Display`.
impl std::fmt::Display for SourceSnapshotError {
    /// What:
    ///  Render the exact TypeScript error sentence with its operands.
    /// Why:
    ///  The fixture oracle compares this text byte for byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // Match each refusal to the sentence that TypeScript throws.
        match self {
            SourceSnapshotError::CopyFailed {
                count,
                context,
                failures: _,
            } => {
                return write!(
                    formatter,
                    "Copying {count} snapshot entries into {} failed.",
                    crate::fuzz_options_paths::path_text(context)
                );
            }
            SourceSnapshotError::CommandStartFailed {
                step,
            } => {
                return write!(
                    formatter,
                    "{step} could not start or its output could not be read."
                );
            }
            SourceSnapshotError::CommandFailed {
                step,
                status,
                signal,
                stderr,
            } => {
                // Render an absent exit code the way `String(status ?? 'none')` does.
                let status_text: String = match status {
                    Some(code) => code.to_string(),
                    None => String::from("none"),
                };
                return write!(
                    formatter,
                    "{step} failed (status {status_text}, signal {}). {stderr}",
                    signal.as_deref().unwrap_or("none")
                );
            }
            SourceSnapshotError::CargoMetadataInvalidObject => {
                return write!(formatter, "Cargo metadata did not return an object.");
            }
            SourceSnapshotError::CargoMetadataMissingPackages => {
                return write!(formatter, "Cargo metadata did not return a package list.");
            }
            SourceSnapshotError::CargoMetadataPackageNotObject => {
                return write!(
                    formatter,
                    "Cargo metadata returned a package that is not an object."
                );
            }
            SourceSnapshotError::CargoMetadataPackageWithoutTargets => {
                return write!(
                    formatter,
                    "Cargo metadata returned a package without targets."
                );
            }
            SourceSnapshotError::CargoMetadataTargetInvalid => {
                return write!(
                    formatter,
                    "Cargo metadata returned a target without kind and source path."
                );
            }
            SourceSnapshotError::TargetOutsideCrate {
                source_path,
                crate_folder,
            } => {
                return write!(
                    formatter,
                    "Target {} of {crate_folder} lies outside the crate.",
                    crate::fuzz_options_paths::path_text(source_path)
                );
            }
            SourceSnapshotError::TargetKindWithoutStandIn {
                inside,
                crate_folder,
                kinds,
            } => {
                return write!(
                    formatter,
                    "Target {inside} of {crate_folder} has kinds {kinds}, none with a stand-in."
                );
            }
            SourceSnapshotError::VendorMissingMapping => {
                return write!(
                    formatter,
                    "Cargo vendor did not provide the expected offline source mapping."
                );
            }
            SourceSnapshotError::NextestDownloadFailed {
                url,
                status,
            } => {
                return write!(formatter, "Downloading {url} failed with status {status}.");
            }
            SourceSnapshotError::NextestChecksumMismatch {
                version,
                actual,
                expected,
            } => {
                return write!(
                    formatter,
                    "The cargo-nextest {version} archive has SHA-256 {actual}, not the pinned {expected}; nothing was extracted."
                );
            }
            SourceSnapshotError::DownloadRequestFailed {
                message,
            } => {
                return write!(formatter, "{message}");
            }
            SourceSnapshotError::NextestLockRefused {
                message,
            } => {
                return write!(formatter, "{message}");
            }
            SourceSnapshotError::Io {
                message,
            } => {
                return write!(formatter, "{message}");
            }
            SourceSnapshotError::InvalidMetadataJson {
                message,
            } => {
                return write!(formatter, "{message}");
            }
        }
    }
}

/// Marks the refusal as a standard error,
/// so `?` and `Box<dyn Error>` accept it.
impl std::error::Error for SourceSnapshotError {}
