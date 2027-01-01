//! What:
//!  Building parsed launcher options from one fixture options input object.
//! Why:
//!  Environment and image rows replay the shared parser with fixed working directory,
//!  home and package path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! parseLauncherOptions({ argv, environment, home, packageDirectory });
//! ```

/// Import the fixture text field reader.
use crate::fixture_basics::text_field;
/// Import the parsed launcher options and input record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::{
    Environment,
    LauncherOptions,
    LauncherParseInput,
};
/// Import the shared launcher option parser.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
/// Import JSON values for fixture parsing.
use serde_json::Value;

/// What:
///  Parse one fixture options input through the shared launcher parser.
/// Why:
///  Environment and image tests read the exact validated record production builds.
pub fn options_of(input: &Value) -> LauncherOptions {
    // What: Read the command-line strings from the fixture object.
    // Why: The parser borrows them for the call.
    let argv_items = input
        .get("argv")
        .and_then(Value::as_array)
        .expect("options input has argv");
    let mut argv: Vec<String> = Vec::<String>::new();
    for item in argv_items {
        argv.push(String::from(
            item.as_str().expect("option argv item is text"),
        ));
    }
    // What: Build the replacement environment map.
    // Why: The parser reads PATH and other variables only from this map.
    let mut environment: Environment = Environment::new();
    let entries = input
        .get("environment")
        .and_then(Value::as_object)
        .expect("options input has an environment object");
    for (name, value) in entries {
        environment.insert(
            String::from(name.as_str()),
            String::from(value.as_str().expect("environment value is text")),
        );
    }
    // What: Build the typed parser input with the fixed working directory.
    // Why: No test changes the process working directory.
    let parse_input: LauncherParseInput<'_> = LauncherParseInput {
        argv: argv.as_slice(),
        environment: &environment,
        home: text_field(input, "home"),
        package_directory: text_field(input, "packageDirectory"),
        working_directory: text_field(input, "workingDirectory"),
    };
    return parse_launcher_options(&parse_input).expect("fixture launcher options are accepted");
}
