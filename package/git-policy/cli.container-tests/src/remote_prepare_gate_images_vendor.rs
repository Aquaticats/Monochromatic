//! What:
//!  Vendor the locked Cargo dependencies into a build context and write the offline mapping.
//! Why:
//!  The gate image has no network and reads registry sources from `/work/vendor` through `.cargo/config.toml`.
//!  Captured from `package/git-policy/cli/bin/native-scanner-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // vendorLockedDependencies({ context, manifest, vendorName, configName })
//! ```

/// What:
/// imports crate::fuzz_options_paths::path_text.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports GateCommandRequest,
/// GateCommandRunner.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandRequest,
    GateCommandRunner,
};
/// What:
/// imports crate::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
/// What:
/// imports crate::remote_prepare_verification_command::run_verification_command_or_throw.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_command::run_verification_command_or_throw;
/// What:
/// imports crate::remote_prepare_verification_error::NativeVerificationError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `IMAGE_VENDOR_DIRECTORY` is the vendor folder path inside the image.
/// Why:
///  Cargo's printed mapping names the host folder and is rewritten to this image path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const imageVendorDirectory = '/work/vendor';
/// ```
const IMAGE_VENDOR_DIRECTORY: &str = "/work/vendor";

/// What:
///  `json_string_of` renders one string as a JSON literal.
/// Why:
///  The mapping replacement uses JSON.stringify on both the host vendor path and image path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value);
/// ```
fn json_string_of(value: &str) -> Result<String, NativeVerificationError> {
    return match serde_json::to_string(value) {
        Ok(text) => Ok(text),
        Err(error) => Err(NativeVerificationError::new(error.to_string())),
    };
}

/// What:
///  `vendor_locked_dependencies_with` vendors one manifest's lock and writes its config.
/// Why:
///  Every archive the lock names must come from the host cache and be mapped to /work/vendor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function vendorLockedDependencies({ context, manifest = 'package/git-policy/cli/Cargo.toml', vendorName = 'vendor', configName = 'cargo-config' }): Promise<void>
/// ```
pub fn vendor_locked_dependencies_with(
    runner: &mut dyn GateCommandRunner,
    context: &Path,
    manifest: &str,
    vendor_name: &str,
    config_name: &str,
) -> Result<(), NativeVerificationError> {
    let vendor: PathBuf = context.join(vendor_name);
    let manifest_path: PathBuf = context.join(manifest);
    let args: Vec<String> = vec![
        String::from("vendor"),
        String::from("--manifest-path"),
        path_text(manifest_path.as_path()),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--versioned-dirs"),
        path_text(vendor.as_path()),
    ];
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program: "cargo",
        args: args.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    let vendored = run_verification_command_or_throw(runner, &request)?;
    let host_json: String = json_string_of(path_text(vendor.as_path()).as_str())?;
    let image_json: String = json_string_of(IMAGE_VENDOR_DIRECTORY)?;
    let mapping: String = vendored
        .stdout
        .replace(host_json.as_str(), image_json.as_str());
    let expected: String = format!("directory = {image_json}");
    if !mapping.contains(expected.as_str()) {
        return Err(NativeVerificationError::new(
            "Cargo vendor did not provide the expected offline source mapping.",
        ));
    }
    let configuration: PathBuf = context.join(config_name);
    if let Err(error) = std::fs::create_dir_all(configuration.as_path()) {
        return Err(NativeVerificationError::new(error.to_string()));
    }
    let config_path: PathBuf = configuration.join("config.toml");
    if let Err(error) = std::fs::write(config_path.as_path(), mapping.as_bytes()) {
        return Err(NativeVerificationError::new(error.to_string()));
    }
    return Ok(());
}
