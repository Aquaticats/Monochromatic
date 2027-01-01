//! Writes a Path's child geometry commands as one elements Prop binding.
//!
//! What:
//! `emit_path_elements_binding` walks MoveTo,
//! LineTo,
//! ArcTo,
//! CubicTo and Close children and renders each as its support path constructor.
//! Why:
//! these commands are geometry children of Path and bind into its elements Prop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method on Writer emitting a Path elements binding
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer renders command properties.
/// Why:
/// each path command's coordinates are Slint expressions rendered in the component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// command coordinate expressions resolve through the component being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// each path command property becomes a named Kotlin constructor argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use crate::checking_what_can_be_written::location_of_binding;` formats a binding's written line.
/// Why:
/// a refused or rendered command property names its binding line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfBinding } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_binding;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// only builtin child command elements become path constructors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building the elements binding line in a String.
/// Why:
/// the Path elements binding is appended to the state class init text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here writes a Path's child command elements as its elements Prop binding.
/// Why:
/// the support Path view reads the same command list Slint authored as Path children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method on Writer emitting a Path elements binding
/// ```
impl Writer {
    /// What:
    /// `emit_path_elements_binding(element, target, ctx, out, indent)` writes a Path's child commands as a list.
    /// Why:
    /// MoveTo,
    /// LineTo,
    /// ArcTo,
    /// CubicTo and Close are geometry children of Path and bind into its elements Prop.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitPathElementsBinding(element, target, ctx, out, indent): void {
    ///   const commands = element.children.filter(isPathCommand).map(child => `Path${childType}(${args})`);
    ///   if (commands.length) out += `${indent}${target}.elements.bind { listOf(${commands.join(', ')}) }\n`;
    /// }
    /// ```
    pub(crate) fn emit_path_elements_binding(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        target: &str,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // Walk each child command element in declaration order.
        let children = element.borrow().children.clone();
        // One rendered Kotlin constructor per supported child command.
        let mut rendered_commands: Vec<String> = Vec::new();
        for child in children {
            // Read the child's builtin name and bound properties before releasing its borrow.
            let builtin_name = {
                let borrowed = child.borrow();
                match &borrowed.base_type {
                    ElementType::Builtin(builtin) => builtin.name.to_string(),
                    _ => continue,
                }
            };
            // Map each supported command element to its support constructor and property order.
            let (constructor, property_order): (&str, &[&str]) = match builtin_name.as_str() {
                "MoveTo" => ("PathMoveTo", &["x", "y"]),
                "LineTo" => ("PathLineTo", &["x", "y"]),
                "ArcTo" => (
                    "PathArcTo",
                    &[
                        "x",
                        "y",
                        "radius-x",
                        "radius-y",
                        "sweep",
                        "large-arc",
                        "x-rotation",
                    ],
                ),
                "CubicTo" => (
                    "PathCubicTo",
                    &[
                        "x",
                        "y",
                        "control-1-x",
                        "control-1-y",
                        "control-2-x",
                        "control-2-y",
                    ],
                ),
                "Close" => ("PathClose", &[]),
                // QuadraticTo was refused by the checker; leave it out of the listing writer's output.
                _ => continue,
            };
            // Collect the child's source-bound properties by name.
            let child_bindings: Vec<(
                String,
                i_slint_compiler::expression_tree::BindingExpression,
            )> = {
                let borrowed = child.borrow();
                let mut collected = Vec::new();
                for (name, cell) in borrowed.real_bindings() {
                    let binding = cell.borrow().clone();
                    if binding.from_source {
                        collected.push((name.to_string(), binding));
                    }
                }
                collected
            };
            // Render each property in constructor order, drawing it from the child's binding when written.
            let mut arguments: Vec<String> = Vec::new();
            for property_name in property_order {
                let mut found_binding: Option<
                    &i_slint_compiler::expression_tree::BindingExpression,
                > = None;
                for (name, binding) in &child_bindings {
                    if name.as_str() == *property_name {
                        found_binding = Some(binding);
                        break;
                    }
                }
                let Some(binding) = found_binding else {
                    continue;
                };
                // Refusal locations name the child binding's own line.
                self.current_location = location_of_binding(binding, &child.borrow());
                let value = self.ex(&binding.expression, ctx);
                arguments.push(format!("{} = {value}", names::camel(property_name)));
            }
            if arguments.is_empty() {
                rendered_commands.push(format!("{constructor}()"));
            } else {
                rendered_commands.push(format!("{constructor}({})", arguments.join(", ")));
            }
        }
        // Emit one elements binding only when the Path has child command elements.
        if rendered_commands.is_empty() {
            return;
        }
        writeln!(
            out,
            "{indent}{target}.bind {{ listOf({}) }}",
            rendered_commands.join(", ")
        )
        .expect("writing into a String cannot fail");
    }
}
