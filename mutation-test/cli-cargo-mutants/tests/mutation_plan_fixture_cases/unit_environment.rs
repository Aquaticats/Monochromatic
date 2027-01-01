//! Replay of the captured unit environment cases.

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::{
    Environment,
    LauncherOptions,
    LauncherParseInput,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_unit_environment::{
    UnitEnvironmentInput,
    build_unit_environment,
};
use serde_json::Value;

use super::replay_support::{
    assert_error,
    assert_value,
    cases_of,
    string_map,
    strings,
    text,
};

pub fn replay() {
    let cases: Vec<Value> = cases_of(include_str!(
        "../../fixtures/mutation-plan/unit-environment.json"
    ));
    for case in &cases {
        let id: &str = text(case, "id");
        assert_eq!(
            text(case, "operation"),
            "buildUnitEnvironment",
            "operation in {id}"
        );
        let input: &Value = &case["input"];
        let argv: Vec<String> = strings(&input["argv"]);
        let mut environment: Environment = Environment::new();
        for (name, value) in string_map(&input["environment"]) {
            environment.insert(name, value);
        }
        let parse_input: LauncherParseInput<'_> = LauncherParseInput {
            argv: &argv,
            environment: &environment,
            home: text(input, "home"),
            package_directory: text(input, "packageDirectory"),
            working_directory: text(input, "workingDirectory"),
        };
        let options: LauncherOptions = match parse_launcher_options(&parse_input) {
            Ok(parsed) => parsed,
            Err(error) => {
                assert_error(
                    id,
                    error.name(),
                    None,
                    error.message(),
                    &case["expected"],
                    None,
                );
                continue;
            }
        };
        let entries: Vec<String> = build_unit_environment(&UnitEnvironmentInput {
            options: &options,
            tag: text(input, "tag"),
        });
        assert_value(
            id,
            serde_json::to_value(entries).expect("entries serialize"),
            &case["expected"],
        );
    }
}
