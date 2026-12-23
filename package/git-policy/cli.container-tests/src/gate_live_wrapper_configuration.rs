//! What:
//!  The paths,
//!  environment and program words one live gate run uses.
//! Why:
//!  The TypeScript resolves its package and repository paths from the script
//!  and reads its programs from the inherited environment;
//!  one record lets the binary derive those values and lets a control choose a
//!  disposable repository with the same layout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const locations = { packageDirectory: resolve(import.meta.dirname, '..'), repositoryRoot: resolve(import.meta.dirname, '../../../..') };
//! ```

/// Import the map that keeps its keys sorted:
/// the environment variables are stored in name order so rendering them as pairs gives the same sequence on every run.
use std::collections::BTreeMap;
/// Import the owned filesystem path type:
/// the working directory and the program paths outlive the call that computes them.
use std::path::PathBuf;

/// Import the record of the package directory and repository root that the shared test base commands and the evidence helpers resolve files under.
use crate::gate_checks_test_base_layers::TestBaseLocations;
/// Import this package's refusal type,
/// answered when the working directory lies too high for a package directory or cannot be read.
use crate::gate_live_wrapper_error::GateLiveWrapperError;

/// The typed configuration of one live gate wrapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveWrapperConfiguration {
    /// The package and repository paths the gate reads.
    pub locations: TestBaseLocations,
    /// The directory the gate task runs in,
    /// from which `target/verification` and the three parent root files resolve.
    pub working_directory: PathBuf,
    /// The environment container commands,
    /// podman queries and rustup run in.
    pub environment: BTreeMap<String, String>,
    /// The podman program word or stand-in path.
    pub podman_program: String,
    /// The Cargo program word or stand-in path.
    pub cargo_program: PathBuf,
}

/// Builds one configuration for the process or a stated working directory and lends the paths and environment pairs the gate seams read.
impl LiveWrapperConfiguration {
    /// Build the production configuration from the process's working directory and environment.
    ///
    /// What:
    ///  treats the working directory as the wrapper package directory
    ///  and takes the repository root three directories above it,
    ///  matching the task working directory of `test-native-container.ts`;
    ///  its sibling with explicit paths lets controls use a disposable repository.
    /// Why:
    ///  the gate task runs with `package/git-policy/cli` as its working directory.
    pub fn from_process(
        environment: BTreeMap<String, String>
    ) -> Result<Self, GateLiveWrapperError> {
        let working_directory: PathBuf = std::env::current_dir()?;
        return Self::from_working_directory(working_directory, environment);
    }

    /// Build one configuration for a stated package working directory and environment.
    pub fn from_working_directory(
        working_directory: PathBuf,
        environment: BTreeMap<String, String>,
    ) -> Result<Self, GateLiveWrapperError> {
        let repository_root: PathBuf = match working_directory.ancestors().nth(3) {
            Some(root) => root.to_path_buf(),
            None => {
                return Err(GateLiveWrapperError::io(format!(
                    "the working directory {} lies too high for a package directory",
                    working_directory.display()
                )));
            }
        };
        return Ok(Self {
            locations: TestBaseLocations {
                package_directory: working_directory.clone(),
                repository_root,
            },
            working_directory,
            environment,
            podman_program: String::from("podman"),
            cargo_program: PathBuf::from("cargo"),
        });
    }

    /// Lend the directory holding the run's `target/verification` evidence folder.
    pub fn evidence_parent(&self) -> PathBuf {
        return self.working_directory.join("target/verification");
    }

    /// Answer the shared scratch base under the package directory.
    pub fn context_base(&self) -> PathBuf {
        return self.locations.build_context_base();
    }

    /// Render the environment as ordered pairs for seams that take a slice.
    pub fn environment_pairs(&self) -> Vec<(String, String)> {
        let mut pairs: Vec<(String, String)> = Vec::new();
        for (name, value) in &self.environment {
            pairs.push((name.clone(), value.clone()));
        }
        return pairs;
    }
}
