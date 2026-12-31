//! What:
//!  A disposable test probe that calls the fresh-build step in its own process.
//! Why:
//!  the fixture replay must compare the stand-in's streamed standard output and error,
//!  which the step inherits from the probe process,
//!  without changing the test process's own streams.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const built = await buildFresh(request); writeResult(built);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the typed request and result records and the build step.
///
/// What:
///     `NativeBuildRequest`,
///     `NativeBuildResult`,
///     `Profile` and `build_fresh` are the step's public surface;
///     their siblings are the workspace readers the step uses.
/// Why:
///     the probe passes one request and writes one typed result or refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildFresh } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_error::FreshBuildError;
/// Import the build step and its request and result records.
///
/// What:
///     `NativeBuildRequest` is one build request,
///     `NativeBuildResult` what the step built,
///     `Profile` chooses debug or release,
///     and `build_fresh` runs the step.
/// Why:
///     the probe deserializes one request file,
///     calls `build_fresh` and writes the result record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildFresh, type NativeBuildRequest, type NativeBuildResult, type Profile } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_steps::{
    NativeBuildRequest,
    NativeBuildResult,
    Profile,
    build_fresh,
};

/// Import serde's typed request reader and JSON value builder.
///
/// What:
///     `Deserialize` reads the probe request,
///     and `Value`/`Map` build the result record without a macro that would unwrap;
///     their sibling `json!` macro panics on bad construction.
/// Why:
///     the test writes a request file and reads a result file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFileSync(requestPath, 'utf8'))
/// ```
use serde::Deserialize;
/// Import the JSON value and ordered object types.
///
/// What:
///     `Value` is one JSON value and `Map` a JSON object whose keys keep insertion order;
///     their sibling `BTreeMap` sorts its keys and would change the document's field order.
/// Why:
///     `result_value` and `failure_value` build the result record by inserting its fields in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const record: Record<string, unknown> = { ok: true };
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import `BTreeMap` for the request's explicit environment.
///
/// What:
///     `BTreeMap` owns the request environment in stable key order;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the step passes this whole environment to every child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // request.environment
/// ```
use std::collections::BTreeMap;

/// Import `PathBuf` for the request and result file paths.
///
/// What:
///     `PathBuf` owns a command-line file path;
///     its sibling `&Path` borrows one.
/// Why:
///     the probe reads two paths from its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv.slice(2)
/// ```
use std::path::PathBuf;

/// Import `ExitCode` for the probe status.
///
/// What:
///     `ExitCode` is Rust's typed process status;
///     its sibling `std::process::exit` skips drops.
/// Why:
///     the probe returns zero after writing a result and one when it cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///  `ProbeRequest` is the serialized request one probe process receives.
///  `String` owns each path and word,
///  and `BTreeMap` owns the environment map.
/// Why:
///  the replay test writes this request from a fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeRequest = {
///   packageDirectory: string;
///   cargoProgram: string;
///   binName: string;
///   profile: 'dev' | 'release';
///   environment: Record<string, string>;
/// };
/// ```
#[derive(Debug, Deserialize)]
struct ProbeRequest {
    /// The package directory to build in.
    #[serde(rename = "packageDirectory")]
    package_directory: String,
    /// The Cargo program path or name to run.
    #[serde(rename = "cargoProgram")]
    cargo_program: String,
    /// The executable name to build.
    #[serde(rename = "binName")]
    bin_name: String,
    /// The profile word,
    /// `dev` or `release`.
    profile: String,
    /// The complete environment the children receive.
    environment: BTreeMap<String, String>,
}

/// What:
///  `result_value` converts one successful build record to the fixture JSON shape.
/// Why:
///  the captured corpus records camelCase keys and omits an absent build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { artifactPath, targetDirectory, ...(buildDirectory ? { buildDirectory } : {}), member }
/// ```
fn result_value(built: &NativeBuildResult) -> Value {
    // `object` is the ordered JSON object for the result record.
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        String::from("artifactPath"),
        Value::String(built.artifact_path.clone()),
    );
    object.insert(
        String::from("targetDirectory"),
        Value::String(built.target_directory.clone()),
    );
    if let Some(directory) = built.build_directory.as_ref() {
        object.insert(
            String::from("buildDirectory"),
            Value::String(directory.clone()),
        );
    }
    object.insert(String::from("member"), Value::String(built.member.clone()));
    return Value::Object(object);
}

/// What:
///  `failure_value` converts one refusal to the fixture JSON shape.
/// Why:
///  the captured corpus records the class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { ok: false, error: { name: error.name, message: error.message } }
/// ```
fn failure_value(error: &FreshBuildError) -> Value {
    // `error_object` holds the class name and sentence.
    let mut error_object: Map<String, Value> = Map::new();
    error_object.insert(
        String::from("name"),
        Value::String(error.class_name().to_owned()),
    );
    error_object.insert(String::from("message"), Value::String(error.message()));
    // `object` holds the ok flag and the error record.
    let mut object: Map<String, Value> = Map::new();
    object.insert(String::from("ok"), Value::Bool(false));
    object.insert(String::from("error"), Value::Object(error_object));
    return Value::Object(object);
}

/// What:
///  `main` reads one request file,
///  runs the step and writes one result file.
/// Why:
///  the replay test runs the probe as a child so inherited streams stay its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const [requestPath, resultPath] = process.argv.slice(2);
/// ```
fn main() -> ExitCode {
    // `arguments` are the request and result paths after the program name.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.len() != 2 {
        return ExitCode::from(1);
    }
    // `request_path` and `result_path` are the two file paths.
    let request_path: PathBuf = PathBuf::from(arguments[0].as_str());
    let result_path: PathBuf = PathBuf::from(arguments[1].as_str());
    // `request_text` is the request document's bytes.
    let request_text: String = match std::fs::read_to_string(request_path) {
        Ok(text) => text,
        Err(_error) => return ExitCode::from(1),
    };
    // `request` is the parsed request document.
    let request: ProbeRequest = match serde_json::from_str(request_text.as_str()) {
        Ok(value) => value,
        Err(_error) => return ExitCode::from(1),
    };
    // `profile` maps the fixture word to the typed profile.
    let profile: Profile = if request.profile == "release" {
        Profile::Release
    } else {
        Profile::Dev
    };
    // `native_request` is the step's request record.
    let native_request = NativeBuildRequest {
        package_directory: PathBuf::from(request.package_directory),
        cargo_program: request.cargo_program,
        bin_name: request.bin_name,
        profile,
        environment: Some(request.environment),
    };
    // `document` is the result record written for the test.
    let document: Value = match build_fresh(&native_request) {
        Ok(built) => {
            // `object` wraps the successful result under `ok` and `value`.
            let mut object: Map<String, Value> = Map::new();
            object.insert(String::from("ok"), Value::Bool(true));
            object.insert(String::from("value"), result_value(&built));
            Value::Object(object)
        }
        Err(error) => failure_value(&error),
    };
    // `written` serializes the result document.
    let written: String = match serde_json::to_string_pretty(&document) {
        Ok(text) => text + "\n",
        Err(_error) => return ExitCode::from(1),
    };
    if std::fs::write(result_path, written).is_err() {
        return ExitCode::from(1);
    }
    return ExitCode::SUCCESS;
}
