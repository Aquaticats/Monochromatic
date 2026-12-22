//! What:
//!  Renders one before-build hook context in the captured campaign runtime shape.
//! Why:
//!  The captured scenarios compare every hook context field and argument order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! { baseImage, containerArguments, contextPath, evidence, scoredMutants }
//! ```

use super::campaign_runtime_value_helpers::object;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::BeforeBuildContext;
use serde_json::Value;

/// What:
///  `context_value` renders one before-build context in the captured shape.
/// Why:
///  Hook context comparison checks every field and argument order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { baseImage, containerArguments, contextPath, evidence, scoredMutants }
/// ```
pub fn context_value(context: &BeforeBuildContext) -> Value {
    // What: Build the argument array from the recorded strings.
    // Why:  Each argument stays one JSON string.
    let arguments: Vec<Value> = context
        .container_arguments
        .iter()
        .map(|argument| return Value::String(argument.clone()))
        .collect();
    // What: Build the captured context object.
    // Why:  JSON field names match the accepted hook context.
    return object(vec![
        ("baseImage", Value::String(context.base_image.clone())),
        ("containerArguments", Value::Array(arguments)),
        ("contextPath", Value::String(context.context_path.clone())),
        ("evidence", Value::String(context.evidence.clone())),
        ("scoredMutants", Value::from(context.scored_mutants as u64)),
    ]);
}
