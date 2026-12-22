//! What:
//!  The native wrapper's own mutation option defaults over the shared campaign option parsers.
//! Why:
//!  The wrapper owns its source prefix,
//!  Rust suffix,
//!  timeout bounds and baseline-skip variable,
//!  while the shared engine owns the grammar and rejection sentences.
//!  Captured from `package/git-policy/cli/bin/native-mutation-options.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { parseTimeout, parseScopes, baselineSkipArguments } from './native-mutation-options.ts';
//! ```

/// Import the shared campaign option parser and its typed inputs.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_campaign_options::{
    ScopeRules,
    TimeoutAndExamine,
    TimeoutRules,
    baseline_skip_arguments as shared_baseline_skip_arguments,
    parse_file_scopes,
    parse_timeout_and_examine,
};
/// Import the shared tooling error returned by every rejection.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the environment map helper,
/// a sorted map used because the TypeScript wrapper reads variables by name.
use std::collections::BTreeMap;

/// Directory every native mutation scope must name.
pub const NATIVE_SOURCE_PREFIX: &str = "src/";
/// Extension every native mutation scope must name.
pub const RUST_SOURCE_SUFFIX: &str = ".rs";
/// Test timeout in seconds when `--timeout` is absent.
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 300;
/// Largest test timeout a `--timeout` option may request.
pub const MAXIMUM_TIMEOUT_SECONDS: u64 = 3_600;
/// Environment variable that names one test path to skip in the baseline and mutants.
pub const BASELINE_SKIP_VARIABLE: &str = "NATIVE_MUTATION_BASELINE_SKIP";

/// What:
///  The timeout rules the native wrapper gives the shared parser.
/// Why:
///  The wrapper accepts two passes and keeps the shared build-timeout bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rules = { defaultTimeoutSeconds: 300, maximumTimeoutSeconds: 3600, acceptPasses: true };
/// ```
const TIMEOUT_RULES: TimeoutRules = TimeoutRules {
    default_timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
    maximum_timeout_seconds: MAXIMUM_TIMEOUT_SECONDS,
    default_build_timeout_seconds: None,
    maximum_build_timeout_seconds: None,
    accept_passes: true,
};

/// What:
///  Build the scope rules for native Rust source files.
/// Why:
///  The shared parser owns the glob grammar,
///  and the wrapper supplies only its prefix and suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rules = { prefix: 'src/', suffix: '.rs' };
/// ```
fn native_scope_rules() -> ScopeRules {
    return ScopeRules {
        prefix: String::from(NATIVE_SOURCE_PREFIX),
        suffix: String::from(RUST_SOURCE_SUFFIX),
    };
}

/// What:
///  Parse the native wrapper's timeout,
///  build-timeout,
///  examine and pass options.
/// Why:
///  The wrapper reads its options through the shared rules without reimplementing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseTimeout(['--timeout', '60']);
/// ```
pub fn parse_timeout(options: &[String]) -> Result<TimeoutAndExamine, CargoMutantsToolingError> {
    return parse_timeout_and_examine(options, &TIMEOUT_RULES);
}

/// What:
///  Accept only repeated `--file <glob>` scopes under `src/` with a `.rs` suffix.
/// Why:
///  Every other option is a usage error before cargo-mutants sees the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseScopes(['--file', 'src/a.rs']);
/// ```
pub fn parse_scopes(options: &[String]) -> Result<Vec<String>, CargoMutantsToolingError> {
    let rules: ScopeRules = native_scope_rules();
    return parse_file_scopes(options, &rules);
}

/// What:
///  Build the baseline skip arguments from an environment value.
/// Why:
///  Tests and callers inject the environment value,
///  while an unset or empty value yields no arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// baselineSkipArguments(); // process.env.NATIVE_MUTATION_BASELINE_SKIP
/// ```
pub fn baseline_skip_arguments(
    value: Option<&str>
) -> Result<Vec<String>, CargoMutantsToolingError> {
    return shared_baseline_skip_arguments(BASELINE_SKIP_VARIABLE, value);
}

/// What:
///  Read the baseline skip variable from an injected environment map.
/// Why:
///  The TypeScript function reads `process.env` directly,
///  and the Rust port keeps the environment an explicit input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// baselineSkipArguments({ environment: { NATIVE_MUTATION_BASELINE_SKIP: 'module::test' } });
/// ```
pub fn baseline_skip_arguments_from_environment(
    environment: &BTreeMap<String, String>
) -> Result<Vec<String>, CargoMutantsToolingError> {
    let value: Option<&str> = environment.get(BASELINE_SKIP_VARIABLE).map(String::as_str);
    return baseline_skip_arguments(value);
}
