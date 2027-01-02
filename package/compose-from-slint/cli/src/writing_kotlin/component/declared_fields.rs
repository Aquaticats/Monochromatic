//! Declares one Kotlin field for each written property and callback of an element.
//!
//! What:
//! `emit_declared_fields` writes a `Prop` or a `Cb` under each declared name.
//! Why:
//! the state class of a component holds its members as fields,
//! and the sibling `fields_and_bindings.rs` installs the bindings on them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a method on Writer that declares fields
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression and binding writers render values.
/// Why:
/// each binding's expression and property target become Kotlin through the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::names;` imports Kotlin name helpers.
/// Why:
/// declared fields and test tags spell written names as Kotlin identifiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from '../names';
/// ```
use super::super::names;

/// What:
/// `use i_slint_compiler::native_class::PropertyVisibility;` imports which declarations are private.
/// Why:
/// an app-drawn state exposes only the component's public properties,
/// callbacks and functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PropertyVisibility } from 'i-slint-compiler/native_class';
/// ```
use i_slint_compiler::native_class::PropertyVisibility;

/// What:
/// `use super::super::values_that_never_change::property_is_assigned_in_component;` imports the assignment scan.
/// Why:
/// a private or output property written at runtime needs a live state cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { propertyIsAssignedInComponent } from '../values_that_never_change';
/// ```
use super::super::values_that_never_change::property_is_assigned_in_component;

/// What:
/// `use crate::checking_what_can_be_written::location_of_property_declaration;` imports the place of a declaration as text.
/// Why:
/// a refused declaration names its written `.slint` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfPropertyDeclaration } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_property_declaration;

/// What:
/// `use i_slint_compiler::element_type::ElementType;` imports the base-kind enum.
/// Why:
/// the window icon,
/// Path elements and layout cells depend on whether an element is a builtin,
/// a component or a global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ElementType } from 'i-slint-compiler/element_type';
/// ```
use i_slint_compiler::element_type::ElementType;

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// declared callbacks,
/// functions and properties are typed by their Slint type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building field and binding lines in a String.
/// Why:
/// declarations and bindings are appended to the state class text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `impl Writer` here declares an element's fields.
/// Why:
/// properties become `Prop` fields and callbacks become `Cb` fields before any binding is installed on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a method on Writer that declares fields
/// ```
impl Writer {
    /// What:
    /// `emit_declared_fields(component, out, indent)` writes one `Prop` or `Cb` field per written member.
    /// Why:
    /// properties and callbacks declared in the `.slint` file become fields under their written names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitDeclaredFields(component: Component, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_declared_fields(
        &mut self,
        element: &i_slint_compiler::object_tree::Element,
        out: &mut String,
        indent: &str,
        include_private: bool,
    ) {
        // Read declarations from the element.
        let declarations = element.property_declarations.clone();
        for (name, declaration) in declarations {
            // Skip compiler-internal layout-info properties.
            if name.contains("layoutinfo") || name.contains("layout-info") {
                continue;
            }
            // `plain-keyboard` on a TextInput is supplied by the support state, so its declaration creates no field here.
            if name == "plain-keyboard"
                && matches!(&element.base_type, ElementType::Builtin(builtin) if builtin.name == "TextInput")
            {
                continue;
            }
            // An app-drawn state exposes only the component's public members.
            if !include_private && declaration.visibility == PropertyVisibility::Private {
                continue;
            }
            // Set the refusal location to the declared member's written line.
            self.current_location = location_of_property_declaration(&declaration, element);
            // Kotlin field name of this written member.
            let field = names::property_field(&name);
            match &declaration.property_type {
                // A callback becomes a `Cb` handler field with its function type.
                Type::Callback(signature) => {
                    let callback_type = self.callback_type(signature);
                    writeln!(out, "{indent}val {field} = Cb<{callback_type}>()")
                        .expect("writing into a String cannot fail");
                }
                // A user function is written as a method on its state class or global object.
                Type::Function(_) => {}
                // A property becomes a `Prop` field; only an input or assigned property owns a state cell.
                property_type => {
                    let kotlin_type = self.ty(property_type);
                    let default = self.default_value(property_type);
                    let is_global = matches!(&element.base_type, ElementType::Global);
                    let live = match declaration.visibility {
                        PropertyVisibility::Input
                        | PropertyVisibility::InOut
                        | PropertyVisibility::Public => true,
                        PropertyVisibility::Private if is_global => true,
                        _ => property_is_assigned_in_component(element, &name),
                    };
                    if live {
                        writeln!(
                            out,
                            "{indent}val {field} = Prop<{kotlin_type}>({default}, true)"
                        )
                        .expect("writing into a String cannot fail");
                    } else {
                        writeln!(out, "{indent}val {field} = Prop<{kotlin_type}>({default})")
                            .expect("writing into a String cannot fail");
                    }
                }
            }
        }
    }
}
