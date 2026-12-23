//! What:
//!  The command line and environment options of the concurrent end-to-end image runner.
//! Why:
//!  The TypeScript entry selects `base`,
//!  `image` or `run` and reads container limits from `--memory`,
//!  `--cpus`,
//!  `usage_memory` and `usage_cpus`,
//!  refusing every leftover argument with one usage sentence.
//!  Captured from `package/git-policy/cli/bin/e2e-native-container.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const [subcommand, ...subcommandOptions] = process.argv.slice(2);
//! // parseContainerLimitOptions({ options: [...environmentOptions, ...subcommandOptions], acceptPidsLimit: false });
//! ```

/// Import the ordered environment map.
///
/// What:
///     `BTreeMap` stores environment names and values in key order;
///     its sibling `HashMap` has no deterministic iteration order.
/// Why:
///     the runner reads `usage_memory` and `usage_cpus` from an injected map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;

/// Import clap's parser,
/// subcommand and args derives.
///
/// What:
///     `Parser` builds the command grammar from the struct,
///     `Subcommand` enumerates the three actions and `ArgAction::Append` keeps repeated options;
///     their siblings raw argument scanners would miss clap's typed description.
/// Why:
///     the repository's port decision names clap for command line parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseArgs } from 'node:util';
/// ```
use clap::{
    ArgAction,
    Args,
    Parser,
    Subcommand,
};

/// Import shared container limits and their exact parser.
///
/// What:
///     `ContainerLimits`,
///     `ParseContainerLimitOptionsInput` and `parse_container_limit_options` are the shared engine's limit types;
///     their siblings a local parser would drift from the other runners' diagnostics.
/// Why:
///     the TypeScript imports these options from the shared mutation package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseContainerLimitOptions } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};
/// Import the shared container limit record.
///
/// What:
///     `ContainerLimits` is the parsed CPU,
///     memory,
///     process and disk bounds one container runs under;
///     its sibling `ParseContainerLimitOptionsInput` is the input the shared parser reads.
/// Why:
///     the parsed options of every concurrent image subcommand carry these limits into the actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerLimits } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

/// Import the runner's typed refusal.
///
/// What:
///     `ConcurrentImageError` keeps a shared tooling refusal apart from the usage refusal;
///     its sibling a bare `String` would lose the error class name.
/// Why:
///     rejected options and leftover words carry different TypeScript class names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError | CargoMutantsToolingError
/// ```
use crate::concurrent_image_error::ConcurrentImageError;

/// Exact usage sentence thrown for an unknown action or leftover argument.
///
/// What:
///  the usage sentence of every refused command line.
/// Why:
///  the recorded rejection cases compare it,
///  with the program's name put where the TypeScript printed its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'Usage: node bin/e2e-native-container.ts base|image|run [--memory <size>] [--cpus <count>]'
/// ```
pub const USAGE_MESSAGE: &str =
    "Usage: run_concurrent_suite base|image|run [--memory <size>] [--cpus <count>]";

/// Program name clap expects as the first argument.
///
/// What:
///  the executable's own name.
/// Why:
///  parses share one program word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv[1]
/// ```
const PROGRAM_NAME: &str = "run_concurrent_suite";

/// Environment variable carrying the `--memory` option from mise.
///
/// What:
///  names the variable the runner reads when its value is non-empty.
/// Why:
///  the mise task forwards `run` flags through environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usage_memory
/// ```
pub const USAGE_MEMORY_VARIABLE: &str = "usage_memory";
/// Environment variable carrying the `--cpus` option from mise.
///
/// What:
///  names the variable the runner reads when its value is non-empty.
/// Why:
///  the mise task forwards `run` flags through environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usage_cpus
/// ```
pub const USAGE_CPUS_VARIABLE: &str = "usage_cpus";

/// The three actions the command line selects.
///
/// What:
///  `Base` builds the derived end-to-end base,
///  `Image` builds the native suite image and `Run` starts the suite container;
///  its sibling a free string would accept unknown action names until dispatch.
/// Why:
///  dispatch on a closed enum cannot silently accept a misspelled subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Action = 'base' | 'image' | 'run';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcurrentImageActionKind {
    /// Build or find the end-to-end base image.
    Base,
    /// Build the two-stage native suite image.
    Image,
    /// Run the concurrent suite in the native image.
    Run,
}

/// Options collected after one subcommand.
///
/// What:
///  keeps repeated `--memory`,
///  `--cpus` and `--pids-limit` values plus trailing words;
///  its sibling separate function arguments would repeat the clap attributes for each action.
/// Why:
///  all three actions accept the same limit options and refuse the same leftovers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SubcommandOptions = { memory: string[]; cpus: string[]; pidsLimit: string[]; extra: string[] };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Args)]
pub struct ConcurrentImageSubcommandOptions {
    /// Repeated `--memory` values with a missing value read as empty text.
    #[arg(long = "memory", value_name = "SIZE", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub memory: Vec<String>,
    /// Repeated `--cpus` values with a missing value read as empty text.
    #[arg(long = "cpus", value_name = "COUNT", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub cpus: Vec<String>,
    /// Repeated `--pids-limit` values,
    /// kept typed so the shared parser reports this task has no process cap.
    #[arg(long = "pids-limit", value_name = "COUNT", action = ArgAction::Append, num_args = 0..=1, default_missing_value = "", allow_hyphen_values = true)]
    pub pids_limit: Vec<String>,
    /// Words outside the accepted option grammar.
    #[arg(value_name = "extra", num_args = 0.., trailing_var_arg = true, allow_hyphen_values = true)]
    pub extra: Vec<String>,
}

/// Clap's description of one selected subcommand.
///
/// What:
///  conveys each subcommand's own options and keeps repeated flags;
///  its sibling a flat enum of strings would lose clap's typed option map.
/// Why:
///  clap generates the subcommand and option grammar from this enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // subcommand and options
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ConcurrentImageClapCommand {
    /// Build or find the derived end-to-end base image.
    Base(
        /// The options read for the `base` subcommand:
        /// the shared limits and the leftover words.
        ConcurrentImageSubcommandOptions,
    ),
    /// Compile the wrapper and link it into the native suite image.
    Image(
        /// The options read for the `image` subcommand:
        /// the shared limits and the leftover words.
        ConcurrentImageSubcommandOptions,
    ),
    /// Run the suite in the native image.
    Run(
        /// The options read for the `run` subcommand:
        /// the shared limits and the leftover words.
        ConcurrentImageSubcommandOptions,
    ),
}

/// One parsed command line of the concurrent image runner.
///
/// What:
///  wraps the selected subcommand's clap grammar;
///  its sibling raw words would let dispatch read unknown actions.
/// Why:
///  clap owns the typed command description and option parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgs({ args, options, allowPositionals: true })
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "run_concurrent_suite",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct ConcurrentImageCli {
    /// The selected subcommand and its options.
    #[command(subcommand)]
    pub command: ConcurrentImageClapCommand,
}

/// The validated action and limits one invocation runs with.
///
/// What:
///  `ConcurrentImageInvocation` owns the closed action and shared container limits;
///  its sibling the raw clap record would still carry unvalidated limit text.
/// Why:
///  the action code only needs the chosen action and validated bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { action: Action; limits: ContainerLimits };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ConcurrentImageInvocation {
    /// Validated action to run.
    pub action: ConcurrentImageActionKind,
    /// Validated container limits.
    pub limits: ContainerLimits,
}

/// Build the usage refusal.
fn usage_refusal() -> ConcurrentImageError {
    return ConcurrentImageError::native(USAGE_MESSAGE);
}

/// Append one environment variable as a limit option when it is non-empty.
///
/// What:
///  pushes `flag` and `value` when the variable is present and non-empty;
///  its sibling empty value would shift every following option.
/// Why:
///  mise forwards option values through `usage_memory` and `usage_cpus`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (value === undefined || value === '') return [];
/// return [flag, value];
/// ```
fn append_environment_option(
    options: &mut Vec<String>,
    environment: &BTreeMap<String, String>,
    variable: &str,
    flag: &str,
) {
    let value_option: Option<&String> = environment.get(variable);
    let value: &String = match value_option {
        Some(given) if !given.is_empty() => given,
        _ => {
            return;
        }
    };
    options.push(String::from(flag));
    options.push(value.clone());
}

/// Parse arguments and environment into one validated invocation.
///
/// What:
///  reproduces the TypeScript option order,
///  lets the shared limit parser validate every repeat in order,
///  parses the subcommand with clap and refuses any leftover word with the usage sentence.
/// Why:
///  accepted forms and diagnostics stay byte-compatible with the captured TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseInvocation(argv, env): Invocation {
///   const [subcommand, ...subcommandOptions] = argv;
///   const { limits, rest } = parseContainerLimitOptions({
///     options: [...environmentOptions(env), ...subcommandOptions],
///     acceptPidsLimit: false,
///   });
///   if (rest.length > 0 || !(subcommand in actions)) throw new NativeVerificationError(USAGE);
///   return { action: subcommand, limits };
/// }
/// ```
pub fn parse_concurrent_image_invocation(
    arguments: &[String],
    environment: &BTreeMap<String, String>,
) -> Result<ConcurrentImageInvocation, ConcurrentImageError> {
    let mut options: Vec<String> = Vec::<String>::new();
    append_environment_option(
        &mut options,
        environment,
        USAGE_MEMORY_VARIABLE,
        "--memory",
    );
    append_environment_option(&mut options, environment, USAGE_CPUS_VARIABLE, "--cpus");
    if arguments.len() > 1 {
        options.extend(arguments[1..].iter().cloned());
    }
    let valueless_flags: Vec<String> = Vec::<String>::new();
    let input = ParseContainerLimitOptionsInput {
        options: options.as_slice(),
        accept_pids_limit: false,
        valueless_flags: valueless_flags.as_slice(),
    };
    let parsed = parse_container_limit_options(&input)?;
    let mut with_program: Vec<String> = Vec::<String>::with_capacity(arguments.len() + 1);
    with_program.push(String::from(PROGRAM_NAME));
    with_program.extend(arguments.iter().cloned());
    let cli: ConcurrentImageCli = match ConcurrentImageCli::try_parse_from(with_program) {
        Ok(parsed_cli) => parsed_cli,
        Err(_) => {
            return Err(usage_refusal());
        }
    };
    if !parsed.rest.is_empty() {
        return Err(usage_refusal());
    }
    let action: ConcurrentImageActionKind = action_kind_of(&cli.command);
    return Ok(ConcurrentImageInvocation {
        action,
        limits: parsed.limits,
    });
}

/// The action path to run after one parsed invocation.
///
/// What:
///  converts a clap command record into the closed action kind;
///  its sibling matching only at dispatch would duplicate the conversion.
/// Why:
///  tests and callers can inspect the selected action through one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionOf(command: Command): Action
/// ```
pub fn action_kind_of(command: &ConcurrentImageClapCommand) -> ConcurrentImageActionKind {
    return match command {
        ConcurrentImageClapCommand::Base(..) => ConcurrentImageActionKind::Base,
        ConcurrentImageClapCommand::Image(..) => ConcurrentImageActionKind::Image,
        ConcurrentImageClapCommand::Run(..) => ConcurrentImageActionKind::Run,
    };
}
