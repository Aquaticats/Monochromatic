//! What:
//!  Building typed unit plans from fixture plan objects.
//! Why:
//!  Launch and image rows carry planned units with fixed names,
//!  logs and tags.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plans.map((plan) => ({ file: plan.file, unit: plan.unit, ... }));
//! ```

/// Import the fixture text field reader.
use crate::fixture_basics::text_field;
/// Import the JSON string list reader.
use crate::string_reader::string_list;
/// Import the typed unit plan record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
/// Import JSON values for fixture parsing.
use serde_json::Value;

/// What:
///  Build one typed unit plan from a fixture object.
/// Why:
///  Launching and image preparation read the same plan record.
pub fn plan_of(value: &Value) -> UnitPlan {
    // What: Copy every plan field into its owned Rust field.
    // Why: The plan record owns its texts after parsing.
    return UnitPlan {
        file: String::from(text_field(value, "file")),
        unit: String::from(text_field(value, "unit")),
        log_base: String::from(text_field(value, "logBase")),
        tag: String::from(text_field(value, "tag")),
        systemd_run_arguments: string_list(
            value
                .get("systemdRunArguments")
                .expect("plan has systemdRunArguments"),
        ),
    };
}

/// What:
///  Build a list of plans from a fixture array.
/// Why:
///  Launch and image rows carry several planned units in order.
pub fn plans_of(value: &Value) -> Vec<UnitPlan> {
    // What: Walk the JSON array in order.
    // Why: Unit output order follows plan order.
    let items = value.as_array().expect("plans value is an array");
    let mut plans: Vec<UnitPlan> = Vec::<UnitPlan>::new();
    for item in items {
        plans.push(plan_of(item));
    }
    return plans;
}
