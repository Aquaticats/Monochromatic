//! What:
//!      The immutable edit state:
//!  one parsed document plus the operations that derive a new one.
//! Why:
//!       Every edit returns a fresh state and leaves the previous state usable,
//!  which is the contract the maintained TypeScript package documents and the port must keep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // module editState: type JsoncEditState = { root: JsoncValue };
//! ```

/// What:
///      Import the canonical emitter.
/// Why:
///       Serializing a state is the same operation as serializing its root value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { emitJsoncValue } from './emit';
/// ```
use crate::emit::emit_jsonc_value;
/// What:
///      Import the source-positioned parse failure.
/// Why:
///       Parsing a document into a state can fail exactly where parsing a value can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncParseError } from './error';
/// ```
use crate::error::JsoncParseError;
/// What:
///      Import the depth-bounded parser.
/// Why:
///       A state is built from one document and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsonc } from './parse';
/// ```
use crate::parse::parse_jsonc;
/// What:
///      Import the document value type and its kind payload enum.
/// Why:
///       The state holds one root value,
///  and the constructor checks its kind before accepting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncKind, JsoncValue } from './value';
/// ```
use crate::value::{
    JsoncKind,
    JsoncValue,
};

/// What:
///      One parsed JSONC document held for reading and editing.
/// Why:
///       Naming the state separately from its root keeps the door open for cached or derived data
///           without changing call sites,
///  and it is the unit every edit returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncEditState = { root: JsoncValue };
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct JsoncEditState {
    /// The document's root value,
    ///  which is always a record or an array.
    pub root: JsoncValue,
}

/// What:
///      Parse one JSONC document into an editable state.
/// Why:
///       Callers edit documents rather than bare values,
///  and the state is what every edit returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJsoncEdit(source: string): JsoncEditState;
/// ```
///
/// # Errors
/// Returns the parser's failure for malformed input,
///  a scalar root,
///  or a 513th container.
pub fn parse_jsonc_edit(source: &str) -> Result<JsoncEditState, JsoncParseError> {
    let root = parse_jsonc(source)?;
    return Ok(JsoncEditState {
        root,
    });
}

/// What:
///      Build a state around an already-parsed root value.
/// Why:
///       A caller that parsed a value directly,
///  or built one from constructors,
///  can still use the edit surface without reparsing text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsoncStateFromValue(root: JsoncValue): JsoncEditState;
/// ```
///
/// # Errors
/// Returns the parser's root-shape failure when the value is not a record or an array.
pub fn jsonc_state_from_value(root: JsoncValue) -> Result<JsoncEditState, JsoncParseError> {
    // What: `!matches!(root.kind, Record | Array)` is true for every scalar payload kind.
    // Why: The state contract is a container root. Accepting a scalar here would return a state
    //      whose canonical emission the parser rejects, so this second public constructor must
    //      enforce the same invariant jsonc_set enforces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (root.kind !== 'record' && root.kind !== 'array') throw new JsoncParseError(...);
    // ```
    if !matches!(
        root.kind,
        JsoncKind::Record { .. } | JsoncKind::Array { .. }
    ) {
        // What: `Err(JsoncParseError { offset: 0, .. })` constructs the failure variant with the
        //       same message a scalar parsed from source reports; `.to_string()` allocates the
        //       owned `String` field from the literal.
        // Why: Callers handle one root-shape error type from both state constructors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ok: false, error: { offset: 0, message: 'JSONC document root must be an object or array' } };
        // ```
        return Err(JsoncParseError {
            offset: 0,
            message: "JSONC document root must be an object or array".to_string(),
        });
    }
    // What: `Ok(JsoncEditState { root })` wraps the accepted container state in the success variant.
    // Why: The caller receives a state whose documented root invariant holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ok: true, value: { root } };
    // ```
    return Ok(JsoncEditState {
        root,
    });
}

/// What:
///      Serialize one state to canonical JSONC text.
/// Why:
///       Output is normalized rather than byte-preserving,
///  so an unedited document round-trips to the house style while comments stay attached to the same key or value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsoncStringify(state: JsoncEditState): string;
/// ```
pub fn jsonc_stringify(state: &JsoncEditState) -> String {
    return emit_jsonc_value(&state.root);
}
