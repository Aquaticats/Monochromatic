//! What:
//!  Guards that the committed precompiled builtin rules and their name sidecar
//!  are exactly what compiling `data/builtin-rules.txt` produces,
//!  and that the library embeds those same bytes.
//! Why:
//!  The compiled baseline no longer comes from a root build script,
//!  so a rule or engine edit that leaves the committed bytes stale must fail
//!  one named test whose message says the one command that regenerates them.
//!  This is the one place that compiles the whole baseline set during tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // builtin-precompiled.test.ts: compile rules, compare every byte with committed files
//! ```

use monochromatic_empty_home as _;

use forbidden_strings::{
    BUILTIN_NAMES,
    BUILTIN_PRECOMPILED,
    BUILTIN_RULES,
    compile_rules,
};

/// The one command that regenerates both committed files from the rules.
const REGENERATE_COMMAND: &str =
    "pants --no-pantsd export-codegen //package/forbidden-strings/cli:generate.precompiled";

/// Finds the first byte at which two byte slices differ,
/// or `None` when every shared byte matches and both lengths are equal.
fn first_different_byte(
    left: &[u8],
    right: &[u8],
) -> Option<usize> {
    let shortest = left.len().min(right.len());
    let mut index = 0;
    while index < shortest {
        if left[index] != right[index] {
            return Some(index);
        }
        index += 1;
    }
    if left.len() == right.len() {
        return None;
    }
    return Some(shortest);
}

#[test]
fn committed_builtin_precompiled_matches_compiling_the_rules() {
    let compiled = compile_rules(BUILTIN_RULES).expect("compile builtin rules");
    let compiled_bytes = compiled.set.to_bytes().expect("serialize builtin rules");
    let committed_bytes: &[u8] = include_bytes!("../data/builtin-rules-precompiled.bin");
    if let Some(offset) = first_different_byte(compiled_bytes.as_slice(), committed_bytes) {
        panic!(
            "data/builtin-rules-precompiled.bin differs from compiling data/builtin-rules.txt first at byte {offset} (compiled {} bytes, committed {} bytes); regenerate it with: {REGENERATE_COMMAND}",
            compiled_bytes.len(),
            committed_bytes.len(),
        );
    }

    let mut expected_names = String::new();
    for name in &compiled.names {
        expected_names.push_str(name.as_deref().unwrap_or(""));
        expected_names.push('\n');
    }
    let committed_names: &str = include_str!("../data/builtin-rules-names.txt");
    if let Some(offset) =
        first_different_byte(expected_names.as_bytes(), committed_names.as_bytes())
    {
        panic!(
            "data/builtin-rules-names.txt differs from compiling data/builtin-rules.txt first at byte {offset} (compiled {} bytes, committed {} bytes); regenerate it with: {REGENERATE_COMMAND}",
            expected_names.len(),
            committed_names.len(),
        );
    }

    if let Some(offset) = first_different_byte(compiled_bytes.as_slice(), BUILTIN_PRECOMPILED) {
        panic!(
            "the embedded BUILTIN_PRECOMPILED differs from compiling data/builtin-rules.txt first at byte {offset}; rebuild after regenerating with: {REGENERATE_COMMAND}",
        );
    }
    if let Some(offset) = first_different_byte(expected_names.as_bytes(), BUILTIN_NAMES.as_bytes())
    {
        panic!(
            "the embedded BUILTIN_NAMES differs from compiling data/builtin-rules.txt first at byte {offset}; rebuild after regenerating with: {REGENERATE_COMMAND}",
        );
    }
}
