//! What:
//!  The typed refusals of the image retention,
//!  scratch and ID file helpers.
//! Why:
//!  The TypeScript source throws `NativeVerificationError` for an unreadable ID file
//!  and for a Podman listing that cannot run,
//!  while the port also makes the added listing deadline a typed branch.
//!  Captured from `package/git-policy/cli/bin/native-gate-container-id-file.ts`
//!  and `package/git-policy/cli/bin/native-verification-process.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! class CommandStoppedAtItsDeadlineError extends NativeVerificationError {}
//! ```

/// Import formatting to print one refusal sentence.
///
/// What:
///     `std::fmt` is Rust's formatting module;
///     its sibling `std::string::String` holds the stored sentence.
/// Why:
///     callers print or compare the refusal text through `Display`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
use std::fmt;
/// Import the operating-system error type carried by a failed Podman start.
///
/// What:
///     `std::io::Error` is the error a process start or wait returns;
///     its sibling a `String` would discard the error kind and source.
/// Why:
///     the deadline branch is told apart from a failed start by error kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (error) { String(error) }
/// ```
use std::io;

/// One refusal from the ported image-retention family.
///
/// What:
///     `ImageRetentionRefusal` is an enum with one variant per failure branch:
///     an unreadable ID file,
///     a Podman listing that could not start or have its output read,
///     and a Podman listing stopped at its deadline.
///     Its sibling a struct with a message string would lose the branch.
/// Why:
///     tests and callers distinguish the TypeScript refusal class names without parsing messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusal =
///   | { kind: 'id-file-unreadable'; cidFile: string; detail: string }
///   | { kind: 'podman-listing-failed'; step: string; source: Error }
///   | { kind: 'podman-listing-stopped'; step: string; deadlineMilliseconds: number };
/// ```
#[derive(Debug)]
pub enum ImageRetentionRefusal {
    /// The ID file exists but its bytes cannot be read.
    IdFileUnreadable {
        /// The ID file path as the caller spelled it.
        cid_file: String,
        /// The operating-system error text after the stable prefix.
        detail: String,
    },
    /// The Podman listing command could not start or its output could not be read.
    PodmanListingFailed {
        /// The command and first argument,
        /// such as `podman images`.
        step: String,
        /// The start or read error.
        source: io::Error,
    },
    /// The Podman listing command ran past the added bound and was stopped.
    PodmanListingStoppedAtDeadline {
        /// The command and first argument,
        /// such as `podman images`.
        step: String,
        /// The bound in whole milliseconds.
        deadline_milliseconds: u64,
    },
}

/// Answers the refusal's class name and its sentence,
/// telling the added deadline branch from a failed start.
impl ImageRetentionRefusal {
    /// Answer the stable TypeScript-style class name of this refusal.
    ///
    /// What:
    ///     returns `NativeVerificationError` for the two TypeScript branches
    ///     and `CommandStoppedAtItsDeadlineError` for the added deadline branch.
    /// Why:
    ///     captured rejection cases compare `error.name` as well as the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Match on the variant to choose its TypeScript class name.
        // Why:  only the added deadline has a subclass name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'podman-listing-stopped') return 'CommandStoppedAtItsDeadlineError';
        // return 'NativeVerificationError';
        // ```
        match self {
            ImageRetentionRefusal::IdFileUnreadable {
                cid_file: _,
                detail: _,
            }
            | ImageRetentionRefusal::PodmanListingFailed {
                step: _,
                source: _,
            } => {
                return "NativeVerificationError";
            }
            ImageRetentionRefusal::PodmanListingStoppedAtDeadline {
                step: _,
                deadline_milliseconds: _,
            } => {
                return "CommandStoppedAtItsDeadlineError";
            }
        }
    }
}

/// Prints the refusal sentence a person reads.
impl fmt::Display for ImageRetentionRefusal {
    /// Write the refusal sentence a person reads.
    ///
    /// What:
    ///     renders the exact captured ID-file refusal,
    ///     the TypeScript start-refusal sentence,
    ///     or the package's deadline-stop sentence.
    /// Why:
    ///     fixtures compare the printed sentence with the TypeScript message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match the branch to render its one sentence.
        // Why:  each branch keeps one stable wording captured or documented.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (kind) { ... return message; }
        // ```
        match self {
            ImageRetentionRefusal::IdFileUnreadable {
                cid_file,
                detail,
            } => {
                return write!(
                    formatter,
                    "The ID file {} of this gate's container is there and could not be read, so the container cannot be named by its ID: {}",
                    cid_file, detail
                );
            }
            ImageRetentionRefusal::PodmanListingFailed {
                step,
                source: _,
            } => {
                return write!(
                    formatter,
                    "{} could not start or its output could not be read.",
                    step
                );
            }
            ImageRetentionRefusal::PodmanListingStoppedAtDeadline {
                step,
                deadline_milliseconds,
            } => {
                return write!(
                    formatter,
                    "{} was still running after {} ms, the bound it is given, so it and everything it started were stopped.",
                    step, deadline_milliseconds
                );
            }
        }
    }
}

/// Marks the refusal as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for ImageRetentionRefusal {}
