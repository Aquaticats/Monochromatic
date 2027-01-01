//! What:
//!  The typed refusals of the fresh-build command and step.
//! Why:
//!  The TypeScript step refuses with plain `Error`,
//!  `SyntaxError`,
//!  `NativeBuildFreshError`,
//!  `NativeVerificationError` and deadline errors,
//!  and each captured case records the class name and exact sentence.
//!  This module keeps the branch fields typed and builds those sentences in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class NativeBuildFreshError extends Error {}
//! // throw new Error('this step knows no word ...');
//! ```

/// Import `fmt` to write the sentence a person reads.
///
/// What:
///     `fmt` is Rust's formatting module;
///     `Display` is its trait for the text a value shows in `{}`.
/// Why:
///     the command prints the refusal sentence without an intermediate name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.message
/// ```
use std::fmt;

/// What:
///  `MissingProgramRefusal` holds the fields of a build that ended successfully without a program at its path.
///  Its siblings are the enum's smaller refusal fields,
///  and boxing this record keeps every `Result` returned by the step small.
/// Why:
///  clippy refuses a large `Err` variant,
///  and this branch carries six pieces of text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MissingProgramRefusal = {
///   artifactPath: string;
///   readingAnswer: string;
///   targetDirectory: string;
///   buildDirectory?: string;
///   member: string;
///   packageDirectory: string;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MissingProgramRefusal {
    /// The path the step expected the program at.
    pub artifact_path: String,
    /// What reading that path answered.
    pub reading_answer: String,
    /// The target directory Cargo named.
    pub target_directory: String,
    /// The build directory Cargo named,
    /// when it named one.
    pub build_directory: Option<String>,
    /// The workspace member the clean removed.
    pub member: String,
    /// The package directory the build ran in.
    pub package_directory: String,
}

/// What:
///  `FreshBuildError` is one refusal of the fresh-build step,
///  carrying the fields of the branch that refused.
///  Its siblings would be separate error structs per module,
///  which would lose the single class-name and message surface the TypeScript exposes.
/// Why:
///  the fixtures pin both the TypeScript error class name and the sentence,
///  and the command prints only the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FreshBuildError =
///   | { kind: 'unknown-profile-word'; word: string }
///   | { kind: 'json-syntax'; detail: string }
///   | { kind: 'foreign-target-directory'; targetDirectory: string; ownTargetDirectory: string }
///   | { kind: 'command-failed'; step: string; status?: number; signal?: string; stderr: string }
///   | { kind: 'missing-program'; artifactPath: string; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FreshBuildError {
    /// A command-line word other than `--release`.
    UnknownProfileWord {
        /// The refused word.
        word: String,
    },
    /// A metadata answer whose JSON text could not be parsed.
    JsonSyntax {
        /// The parser's detail text.
        detail: String,
    },
    /// A parsed metadata answer that is not an object or array.
    WorkspaceAnswerNotJsonObject,
    /// A metadata answer whose `packages` field is not a list.
    WorkspaceAnswerNoPackages,
    /// A metadata answer without a required text field.
    WorkspaceMissingTextField {
        /// The missing field's name.
        field: &'static str,
    },
    /// A workspace whose members hold no manifest for the package directory.
    WorkspaceMissingMember {
        /// The workspace root Cargo named.
        workspace_root: String,
        /// The manifest path the step looked for.
        wanted_manifest: String,
    },
    /// A target directory other than `<packageDirectory>/target`.
    ForeignTargetDirectory {
        /// The directory Cargo named.
        target_directory: String,
        /// The directory the package's tasks read.
        own_target_directory: String,
    },
    /// A command that could not start or whose wait could not be read.
    CommandCouldNotStart {
        /// The command and its first argument.
        step: String,
    },
    /// A command that exited nonzero or was ended by a signal.
    CommandFailed {
        /// The command and its first argument.
        step: String,
        /// The exit code,
        /// absent when a signal ended it.
        status: Option<i32>,
        /// The signal name,
        /// absent when it exited by itself.
        signal: Option<String>,
        /// The captured standard error,
        /// empty for a streamed command.
        stderr: String,
    },
    /// A command stopped by its deadline.
    CommandStoppedAtDeadline {
        /// The command and its first argument.
        step: String,
        /// The deadline in milliseconds.
        bound_milliseconds: u64,
    },
    /// A build that ended successfully without a program at its path.
    MissingProgram(
        /// The path and the build output the refusal names,
        /// boxed so this enum stays small.
        Box<MissingProgramRefusal>,
    ),
    /// A local file system operation that could not complete.
    FileSystem {
        /// The operation name,
        /// such as `realpath` or `rm`.
        operation: &'static str,
        /// The path the operation read.
        path: String,
        /// The operating system's detail text.
        detail: String,
    },
}

/// What:
///  `impl FreshBuildError` names and explains each refusal:
///  `class_name` gives the TypeScript error class name and `message` the sentence without it.
/// Why:
///  the captured rejections record both,
///  and the CLI prints the class name before the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl FreshBuildError {
    /// What:
    ///  `class_name` returns the TypeScript error class name for this refusal.
    /// Why:
    ///  a captured rejection records both the class name and the sentence,
    ///  and tests compare both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeBuildFreshError'
    /// ```
    pub fn class_name(&self) -> &'static str {
        // `match` selects the class from the refusal variant.
        return match self {
            // Unknown words are plain `Error`s in `profileOfWords`.
            FreshBuildError::UnknownProfileWord {
                ..
            } => "Error",
            // `JSON.parse` throws a `SyntaxError`.
            FreshBuildError::JsonSyntax {
                ..
            } => "SyntaxError",
            // Workspace and member refusals are plain `Error`s.
            FreshBuildError::WorkspaceAnswerNotJsonObject
            | FreshBuildError::WorkspaceAnswerNoPackages
            | FreshBuildError::WorkspaceMissingTextField {
                ..
            }
            | FreshBuildError::WorkspaceMissingMember {
                ..
            }
            | FreshBuildError::FileSystem {
                ..
            } => "Error",
            // The step's own target and missing-program refusals use its class.
            FreshBuildError::ForeignTargetDirectory {
                ..
            }
            | FreshBuildError::MissingProgram(_) => "NativeBuildFreshError",
            // Command failures use the verification runner's class.
            FreshBuildError::CommandCouldNotStart {
                ..
            }
            | FreshBuildError::CommandFailed {
                ..
            } => "NativeVerificationError",
            // A deadline has its own subclass name.
            FreshBuildError::CommandStoppedAtDeadline {
                ..
            } => "CommandStoppedAtItsDeadlineError",
        };
    }

    /// What:
    ///  `message` builds the exact sentence the TypeScript refusal carries.
    /// Why:
    ///  the command prints only this sentence and the fixtures compare it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// caughtValueText(caught); // caught.message
    /// ```
    pub fn message(&self) -> String {
        // `match` formats each refusal branch with its captured fields.
        return match self {
            // Unknown word sentence names the word and the one accepted word.
            FreshBuildError::UnknownProfileWord {
                word,
            } => {
                format!("this step knows no word {word}; it takes --release and nothing else")
            }
            // A parse failure keeps the parser's own detail.
            FreshBuildError::JsonSyntax {
                detail,
            } => detail.clone(),
            // A metadata answer that is not an object or array.
            FreshBuildError::WorkspaceAnswerNotJsonObject => String::from(
                "cargo metadata wrote an answer that is not one JSON object, so this build cannot say where its program belongs",
            ),
            // A metadata answer without a packages list.
            FreshBuildError::WorkspaceAnswerNoPackages => String::from(
                "cargo metadata named no packages, so this build cannot tell this crate from its siblings",
            ),
            // A metadata answer missing one required text field.
            FreshBuildError::WorkspaceMissingTextField {
                field,
            } => {
                format!(
                    "cargo metadata named no {field}, so this build cannot say where its program belongs"
                )
            }
            // A workspace with no member for the package's manifest.
            FreshBuildError::WorkspaceMissingMember {
                workspace_root,
                wanted_manifest,
            } => {
                format!(
                    "no member of the workspace at {workspace_root} holds the manifest {wanted_manifest}, so this build cannot say which crate to clean and build"
                )
            }
            // A target directory other than the package's own.
            FreshBuildError::ForeignTargetDirectory {
                target_directory,
                own_target_directory,
            } => {
                format!(
                    "Cargo puts final artifacts in {target_directory}, which is not this package's own {own_target_directory}, so a build here would leave a program at the path this package's tasks name untouched; unset CARGO_TARGET_DIR, and any build target directory a Cargo configuration sets, and build again"
                )
            }
            // A command that could not start or whose wait failed.
            FreshBuildError::CommandCouldNotStart {
                step,
            } => {
                format!("{step} could not start or its output could not be read.")
            }
            // A command that ended nonzero or by a signal.
            FreshBuildError::CommandFailed {
                step,
                status,
                signal,
                stderr,
            } => {
                // `status_text` shows the exit code or the word `none`.
                let status_text: String = match status {
                    Some(code) => code.to_string(),
                    None => String::from("none"),
                };
                // `signal_text` shows the signal or the word `none`.
                let signal_text: String = match signal {
                    Some(name) => name.clone(),
                    None => String::from("none"),
                };
                format!("{step} failed (status {status_text}, signal {signal_text}). {stderr}")
            }
            // A command stopped by the step's own deadline.
            FreshBuildError::CommandStoppedAtDeadline {
                step,
                bound_milliseconds,
            } => {
                format!(
                    "{step} was still running after {bound_milliseconds} ms, the bound it is given, so it and everything it started were stopped."
                )
            }
            // A successful build that left no program at its path.
            FreshBuildError::MissingProgram(details) => {
                // `build_directory_text` names Cargo's intermediate directory or its absence.
                let build_directory_text: String = match details.build_directory.as_ref() {
                    Some(directory) => {
                        format!("Cargo's build directory is {directory}")
                    }
                    None => String::from("Cargo named no build directory"),
                };
                format!(
                    "the build ended successfully and {} holds no program (reading it answered: {}); Cargo puts this profile in the target directory {}, {build_directory_text}, so `CARGO_TARGET_DIR` or a Cargo configuration may have moved the program a task names. Run `cargo clean --package {}` in {} and build again, and report this if the program is still absent",
                    details.artifact_path,
                    details.reading_answer,
                    details.target_directory,
                    details.member,
                    details.package_directory
                )
            }
            // A local file system call that failed.
            FreshBuildError::FileSystem {
                operation,
                path,
                detail,
            } => {
                format!("{operation} {path}: {detail}")
            }
        };
    }
}

/// What:
///  `impl Display for FreshBuildError` prints the refusal sentence without the class prefix.
/// Why:
///  `write!` and tests can print the error with `{}` and compare the sentence alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for FreshBuildError {
    /// What:
    ///  Writes the refusal sentence through `Display`.
    /// Why:
    ///  `write!` and tests can print the error directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(error);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `write!` forwards the built sentence to the formatter.
        return write!(formatter, "{}", self.message());
    }
}

/// What:
///  `impl Error for FreshBuildError` makes the refusal a standard Rust error so `?` and boxed errors accept it.
/// Why:
///  the step answers `Result<_, FreshBuildError>` and callers may propagate it as an `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeBuildFreshError extends Error {}
/// ```
impl std::error::Error for FreshBuildError {}
