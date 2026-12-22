//! What:
//!  Mutant kinds that no campaign in this repository tries.
//! Why:
//!  Two arithmetic mutants leave a counter unchanged and end only at the test timeout,
//!  so one such mutant fails a whole campaign.
//!  The owner accepted on 2026-10-05 that these two kinds are never tried and on 2026-10-29
//!  that the list stays one repository-wide constant.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/excluded-mutants.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { excludedMutantKinds, exclusionArguments } from './excluded-mutants.ts';
//! ```

/// Repository-wide excluded mutant kinds,
/// as regular expressions over `cargo mutants --list` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const excludedMutantKinds = [String.raw`replace \+= with \*=`, 'replace -= with /='];
/// ```
pub const EXCLUDED_MUTANT_KINDS: [&str; 2] = [r"replace \+= with \*=", "replace -= with /="];

/// Build the `--exclude-re` arguments of a campaign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exclusionArguments(additional: string[]): string[] {
///   return [...excludedMutantKinds, ...additional].flatMap((pattern) => ['--exclude-re', pattern]);
/// }
/// ```
pub fn exclusion_arguments(additional: &[String]) -> Vec<String> {
    // Argument list pairs in repository-wide then product order.
    let mut arguments: Vec<String> = Vec::new();
    for pattern in EXCLUDED_MUTANT_KINDS {
        arguments.push(String::from("--exclude-re"));
        arguments.push(String::from(pattern));
    }
    for pattern in additional {
        arguments.push(String::from("--exclude-re"));
        arguments.push(pattern.clone());
    }
    return arguments;
}

/// Captured excluded-mutant fixture cases.
#[cfg(test)]
#[path = "rust_module_excluded_mutants_cases_tests.rs"]
mod tests;
