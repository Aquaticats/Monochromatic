//! What:
//!  Vendoring the wrapper's locked registry dependencies through one Cargo command.
//! Why:
//!  The offline image needs the mapping Cargo prints rewritten from the host vendor folder to the image folder,
//!  and a missing mapping is refused before any configuration file is written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { vendorLockedDependencies } from './native-scanner-snapshot.ts';
//! ```

/// What:
///  `path_text` spells paths with forward slashes for JSON and message text.
/// Why:
///  The mapping rewrite compares the JSON spelling of the host vendor path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(vendor)
/// ```
use crate::fuzz_options_paths::path_text;
/// What:
///  `run_command` runs Cargo without a shell through the shared supervisor.
/// Why:
///  The captured invocation records the complete argument array and working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCommand } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_command::{
    CommandOutput,
    run_command_in_environment,
};
/// What:
///  `SourceSnapshotError` carries the Cargo refusal and the missing mapping refusal.
/// Why:
///  Fixtures compare the exact error name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// Import ordered maps for an explicit child environment.
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The context and working directory are read without taking ownership.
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
///  `IMAGE_VENDOR_DIRECTORY` is the fixed image path the mapping points at.
/// Why:
///  The Containerfile copies the vendored sources to this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const imageVendorDirectory = '/work/vendor';
/// ```
pub const IMAGE_VENDOR_DIRECTORY: &str = "/work/vendor";

/// What:
///  `VendorOptions` holds the manifest and output folder names of one vendoring call.
/// Why:
///  A different stage can vendor its own manifest and use its own output folder names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VendorOptions = { manifest: string; vendorName: string; configName: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VendorOptions {
    /// Manifest path under the build context.
    pub manifest: String,
    /// Folder name receiving vendored sources.
    pub vendor_name: String,
    /// Folder name receiving `config.toml`.
    pub config_name: String,
}

/// Supplies the wrapper's own manifest and default folder names when a caller names none.
impl Default for VendorOptions {
    /// What:
    ///  Supply the wrapper's own manifest and default folder names.
    /// Why:
    ///  TypeScript's default parameters use the wrapper manifest,
    ///  `vendor` and `cargo-config`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { manifest = 'package/git-policy/cli/Cargo.toml', vendorName = 'vendor', configName = 'cargo-config' }
    /// ```
    fn default() -> Self {
        return Self {
            manifest: String::from("package/git-policy/cli/Cargo.toml"),
            vendor_name: String::from("vendor"),
            config_name: String::from("cargo-config"),
        };
    }
}

/// What:
///  Run `cargo vendor` for one context and write the rewritten Cargo mapping.
/// Why:
///  The image has no network and reads only the vendored sources through this config.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function vendorLockedDependencies({ context, manifest = 'package/git-policy/cli/Cargo.toml', vendorName = 'vendor', configName = 'cargo-config' }): Promise<void> { ... }
/// ```
pub fn vendor_locked_dependencies_with_program(
    context: &Path,
    options: &VendorOptions,
    working_directory: &Path,
    cargo_program: &Path,
) -> Result<(), SourceSnapshotError> {
    return vendor_locked_dependencies_with_program_and_environment(
        context,
        options,
        working_directory,
        cargo_program,
        None,
    );
}

/// Run `cargo vendor` in an explicit child environment.
///
/// What:
///  passes the given environment to the Cargo vendor command and writes the
///  rewritten offline configuration through the same checks as the inherited face.
/// Why:
///  the workflow's vendor stand-in must be found through its local closed PATH.
///
pub fn vendor_locked_dependencies_with_program_and_environment(
    context: &Path,
    options: &VendorOptions,
    working_directory: &Path,
    cargo_program: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), SourceSnapshotError> {
    return vendor_locked_dependencies_for_manifests(
        context,
        options,
        working_directory,
        cargo_program,
        None,
        environment,
    );
}

/// Cargo must collect both locked workspaces for the offline build.
/// The extra manifest resolves inside the isolated snapshot.
pub(crate) fn vendor_locked_dependencies_for_manifests(
    context: &Path,
    options: &VendorOptions,
    working_directory: &Path,
    cargo_program: &Path,
    extra_manifest: Option<&str>,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), SourceSnapshotError> {
    // Join the context with the vendor folder name.
    let vendor: PathBuf = context.join(&options.vendor_name);
    // Build the complete argument array, with the manifest and vendor path spelled as text.
    let mut arguments: Vec<String> = vec![
        String::from("vendor"),
        String::from("--manifest-path"),
        path_text(&context.join(&options.manifest)),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--versioned-dirs"),
    ];
    if let Some(extra) = extra_manifest {
        arguments.push(String::from("--sync"));
        arguments.push(path_text(&context.join(extra)));
    }
    arguments.push(path_text(&vendor));
    // Run Cargo and keep its captured standard output.
    let vendored: CommandOutput = run_command_in_environment(
        cargo_program,
        "cargo",
        arguments.as_slice(),
        working_directory,
        environment,
    )?;
    // Rewrite every JSON spelling of the host vendor path to the image vendor path.
    let host_json: String = json_path_string(&vendor);
    let image_json: String = json_path_string(Path::new(IMAGE_VENDOR_DIRECTORY));
    let mapping: String = vendored
        .stdout
        .replace(host_json.as_str(), image_json.as_str());
    // Refuse output that lacks the expected image directory line.
    let expected_directory: String = format!("directory = {image_json}");
    if !mapping.contains(expected_directory.as_str()) {
        return Err(SourceSnapshotError::VendorMissingMapping);
    }
    // Create the configuration folder and write its config.toml.
    let configuration: PathBuf = context.join(&options.config_name);
    if let Err(error) = std::fs::create_dir_all(&configuration) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    if let Err(error) = std::fs::write(configuration.join("config.toml"), mapping) {
        return Err(SourceSnapshotError::Io {
            message: error.to_string(),
        });
    }
    return Ok(());
}

/// What:
///  Run `cargo vendor` with the inherited Cargo program and working directory.
/// Why:
///  This is the default face of the ported TypeScript function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await vendorLockedDependencies({ context });
/// ```
pub fn vendor_locked_dependencies(
    context: &Path,
    options: &VendorOptions,
) -> Result<(), SourceSnapshotError> {
    // Resolve the process working directory only for this call.
    let working_directory: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            return Err(SourceSnapshotError::Io {
                message: error.to_string(),
            });
        }
    };
    return vendor_locked_dependencies_with_program(
        context,
        options,
        &working_directory,
        Path::new("cargo"),
    );
}

/// What:
///  Spell one path as a JSON string literal the way `JSON.stringify` does.
/// Why:
///  Cargo prints its source mapping with JSON-quoted directory values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(path);
/// ```
fn json_path_string(path: &Path) -> String {
    // Convert the path text to a JSON string value.
    return serde_json::to_string(path_text(path).as_str())
        .expect("a path string always serializes as JSON");
}
