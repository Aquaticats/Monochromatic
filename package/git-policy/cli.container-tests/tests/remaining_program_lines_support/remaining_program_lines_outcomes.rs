//! What:
//!  Outcome envelopes for round thirteen and round eleven over one fixture
//!  tree.
//! Why:
//!  Each reader's answer is wrapped the same way the captured corpus records
//!  it,
//!  including typed refusals and JSON parse detail.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answer = await roundThirteen({ root });
//! // return { ok: true, value: answer };
//! ```

/// Import the outcome object builder from the normalization helpers.
use super::split_program_dependencies_normalization::object_of;
/// Import round eleven and its typed refusal.
use git_policy_cli_container_tests::split_file_and_library_readings::{
    SplitFileAndLibraryReadingsError,
    round_eleven,
};
/// Import round thirteen.
use git_policy_cli_container_tests::split_program_dependencies::round_thirteen;
/// Import the reading context,
/// source record and source walk.
use git_policy_cli_container_tests::split_placement_inputs::{
    CrateSources,
    ReadingContext,
    read_crate_sources,
};
/// Import JSON values for captured outcome envelopes.
use serde_json::Value;
/// Import the borrowed path type for the disposable root.
use std::path::Path;

// The outcome envelope for one successful reading value.
fn success_outcome(value: Value) -> Value {
    // What: `object_of` builds a JSON object from `(key, value)` pairs, and
    // `Value::Bool` is serde_json's boolean variant.
    // Why: The captured envelope wraps each successful reading under `value`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ok: true, value };
    // ```
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}

// The outcome envelope for one typed refusal's fields.
fn refused_outcome(
    name: &str,
    message: String,
    code: Option<&str>,
    path: Option<&Path>,
) -> Value {
    // What: `Value::String` builds a JSON string inside serde_json's tree.
    // Why: The refusal record keeps the captured error class name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = [['name', error.name]];
    // ```
    let mut record: Vec<(&str, Value)> = vec![("name", Value::String(name.to_string()))];
    if name == "SyntaxError" {
        // A JSON parse failure's message varies between runtimes, so the
        // captured envelope keeps only the documented marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record.push(['message', '<json-parse-error>']);
        // ```
        record.push(("message", Value::String("<json-parse-error>".to_string())));
    } else {
        record.push(("message", Value::String(message)));
        if let Some(found_code) = code {
            record.push(("code", Value::String(found_code.to_string())));
        }
        if let Some(found_path) = path {
            record.push((
                "path",
                Value::String(found_path.to_string_lossy().into_owned()),
            ));
        }
    }
    return object_of(vec![
        ("ok", Value::Bool(false)),
        ("error", object_of(record)),
    ]);
}

// Read round thirteen over the materialized root.
pub fn thirteen_outcome(root: &Path) -> Value {
    // What: `ReadingContext::new` stores the root path the reader resolves
    // every planning and manifest path against.
    // Why: Round thirteen takes a context and reads its own sources when none
    // are handed to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = { root };
    // ```
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    return match round_thirteen(&context, None) {
        Ok(reading) => match serde_json::to_value(reading) {
            Ok(value) => success_outcome(value),
            Err(error) => panic!("round thirteen reading serializes as JSON: {error}"),
        },
        Err(error) => refused_outcome(
            error.name(),
            error.message(),
            error.code(),
            error.path(),
        ),
    };
}

// Read round eleven over the materialized root with one source walk.
pub fn eleven_outcome(root: &Path) -> Value {
    // What: `ReadingContext` is the root record the source walk reads from.
    // Why: The TypeScript helper reads the sources once and hands them to
    // round eleven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = await readCrateSources({ root });
    // ```
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    // What: `read_crate_sources` returns the crate's files, Rust source list
    // and text map in one walk.
    // Why: Round eleven needs the crate sources to judge each library's lift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = await readCrateSources(context);
    // ```
    let sources: CrateSources = match read_crate_sources(&context) {
        Ok(found) => found,
        Err(error) => {
            // What: `SplitFileAndLibraryReadingsError` is the error channel
            // round eleven returns, and `from` wraps the shared source refusal
            // into its inputs arm.
            // Why: A refused source walk answers the same normalized envelope
            // as a refused round.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return errorOutcome(error);
            // ```
            let wrapped: SplitFileAndLibraryReadingsError = error.into();
            return refused_outcome(
                wrapped.name(),
                wrapped.message(),
                wrapped.code(),
                wrapped.path(),
            );
        }
    };
    return match round_eleven(root, &sources) {
        Ok(reading) => match serde_json::to_value(reading) {
            Ok(value) => success_outcome(value),
            Err(error) => panic!("round eleven reading serializes as JSON: {error}"),
        },
        Err(error) => refused_outcome(
            error.name(),
            error.message(),
            error.code(),
            error.path(),
        ),
    };
}
