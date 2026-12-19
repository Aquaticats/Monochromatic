//! What:
//!     Controls for accepting and refusing function paths.
//! Why:
//!     Only identifier segments separated by `::` may enter generated Rust source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as functionPath from './function_path.ts';
//! ```

/// What:
///     Every item in `function_path.rs`.
/// Why:
///     The controls call `validate_function_path` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as functionPath from './function_path.ts';
/// ```
use super::*;

/// What:
///     Checks that plain and module-qualified identifier paths are accepted.
/// Why:
///     Functions can live in modules and their names may start with underscores or Unicode letters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(validateFunctionPath('resolve_fs_id')).not.toThrow();
/// expect(validateFunctionPath('module::inner::_helper')).not.toThrow();
/// ```
#[test]
fn identifier_segments_joined_by_double_colons_are_accepted() {
    for valid in [
        "resolve_fs_id",
        "_helper",
        "module::inner",
        "a::b::c",
        "éclair",
    ] {
        validate_function_path(valid).expect("a valid function path is accepted");
    }
}

/// What:
///     Checks that empty,
///     malformed and punctuation-bearing paths are refused with a message.
/// Why:
///     A stray character must not become Rust source in the generated program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => validateFunctionPath('a;b')).toThrow();
/// ```
#[test]
fn invalid_function_paths_are_refused() {
    for invalid in [
        "", "::", "a::", "::a", "a::::b", "1abc", "a-b", "a b", "a;b",
    ] {
        let error = validate_function_path(invalid).expect_err("an invalid path is refused");
        assert!(
            error.to_string().contains("function path"),
            "the refusal names the function path: {error}"
        );
    }
}
