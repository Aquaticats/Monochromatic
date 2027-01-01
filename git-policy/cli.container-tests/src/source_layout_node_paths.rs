//! What:
//!  The Node path calculations the layout readers use:
//!  `dirname` and `relative`.
//! Why:
//!  Refusal sentences name a module's file relative to the crate's folder,
//!  and the manifest's paths are read with Node's spelling rules.
//!  The existing mutation crate already ports `resolve`,
//!  so only `relative` is new.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { dirname, relative } from 'node:path';
//! ```

/// Import the already shared Node path helpers.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_paths::resolve_posix;
/// Import the shared `dirname` implementation.
pub use monochromatic_mutation_test_cli_cargo_mutants::rust_module_paths::dirname;

/// What:
///  `segments_of` splits one normalised absolute POSIX path into its non-empty segments.
/// Why:
///  the relative path calculation compares two paths segment by segment,
///  and a leading slash would otherwise count as an empty segment the two paths both hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.split('/').filter((part) => part !== '');
/// ```
fn segments_of(path: &str) -> Vec<&str> {
    return path
        .split('/')
        .filter(|part| return !part.is_empty())
        .collect();
}

/// What:
///  Node's `path.relative(from, to)` for POSIX paths.
/// Why:
///  Error sentences and source keys use paths relative to the crate folder,
///  and the relative answer is empty for identical paths,
///  not `.`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(from, to);
/// ```
pub fn relative_posix(
    from: &str,
    to: &str,
) -> String {
    // Both paths resolved against one synthetic root, which keeps their relation.
    let from_path: String = resolve_posix("/", from);
    let to_path: String = resolve_posix("/", to);
    // Their non-empty path segments.
    let from_parts: Vec<&str> = segments_of(&from_path);
    let to_parts: Vec<&str> = segments_of(&to_path);
    // The length of the shared leading run.
    let mut common: usize = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    // One parent step for each remaining segment of `from`, then the rest of `to`.
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        parts.push("..".to_string());
    }
    for part in &to_parts[common..] {
        parts.push((*part).to_string());
    }
    return parts.join("/");
}
