//! Refuses the two-way binding shapes the writer cannot link.
//!
//! What:
//! plain property links between elements,
//! components and globals are written,
//! while links through struct fields,
//! into repeated-row model data and between callbacks are refused by name.
//! Why:
//! Slint allows those other two-way binding targets,
//! and a one-way writer would silently lose writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function checkTwoWayBindings(binding, location, refusals): void
//! ```

/// What:
/// `use i_slint_compiler::expression_tree::{BindingExpression, TwoWayBinding};` imports the binding and link types.
/// Why:
/// the checker reads the right-hand side of each written `<=>` binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingExpression, TwoWayBinding } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::{
    BindingExpression,
    TwoWayBinding,
};

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's type enum.
/// Why:
/// a callback alias has no property link the writer can make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `check_two_way_bindings(binding, location, refusals)` refuses unsupported written `<=>` targets.
/// Why:
/// each refusal names the feature at the binding's own line before the writer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTwoWayBindings(binding: BindingExpression, location: string, refusals: string[]): void { ... }
/// ```
pub(crate) fn check_two_way_bindings(
    binding: &BindingExpression,
    location: &str,
    refusals: &mut Vec<String>,
) {
    // Inspect each property this binding is two-way linked with.
    for two_way in &binding.two_way_bindings {
        match two_way {
            // A plain property link is written as one `linkTwoWay` call in the state init.
            TwoWayBinding::Property {
                property,
                field_access,
            } => {
                if !field_access.is_empty() {
                    // A struct field on the right has no field-level Prop to link.
                    let path = field_access
                        .iter()
                        .map(|name| return name.as_str())
                        .collect::<Vec<&str>>()
                        .join(".");
                    refusals.push(format!(
                        "{location}: two-way binding through struct field `{path}` can't be written as Compose yet"
                    ));
                    continue;
                }
                // A callback alias links handlers, which have no property value.
                if matches!(property.ty(), Type::Callback(_)) {
                    refusals.push(format!(
                        "{location}: two-way binding between callbacks can't be written as Compose yet"
                    ));
                }
            }
            // A link into a repeated row's model data writes the model itself.
            TwoWayBinding::ModelData {
                ..
            } => {
                refusals.push(format!(
                    "{location}: two-way binding into a repeated row's model data can't be written as Compose yet"
                ));
            }
        }
    }
}
