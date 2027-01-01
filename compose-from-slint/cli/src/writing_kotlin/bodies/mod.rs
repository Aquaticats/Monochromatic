//! Writes functions,
//! handlers,
//! init callbacks and changed callbacks into Kotlin body text.
//!
//! What:
//! this top file emits function declarations and callback lambdas,
//! `support.rs` strips Slint's local prefix and detects returns,
//! `statements.rs` renders code blocks,
//! statements and branches,
//! and `callbacks.rs` registers init bodies,
//! changed callbacks and their composition-time observes.
//! Why:
//! every body shape shares one statement writer and one set of local and parameter names.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `support.rs`
//! - `statements.rs`
//! - `callbacks.rs`
//! - `mod.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './support';
//! export * from './statements';
//! export * from './callbacks';
//! ```

/// What:
/// `mod support;` declares the sibling file with the local-name and return-detection helpers.
/// Why:
/// statements and callbacks both need the same local name spelling and return label rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './support';
/// ```
mod support;

/// What:
/// `mod statements;` declares the sibling file that renders statements,
/// branches,
/// returns and value blocks.
/// Why:
/// functions and callbacks share the same Kotlin statement spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './statements';
/// ```
mod statements;

/// What:
/// `mod callbacks;` declares the sibling file that emits init and changed callbacks for a scope.
/// Why:
/// callback registration runs after bindings in one state class init.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './callbacks';
/// ```
mod callbacks;

/// What:
/// `use self::support::expression_contains_return;` imports the body return check.
/// Why:
/// handler lambdas need a label when their body returns early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expressionContainsReturn } from './support';
/// ```
use self::support::expression_contains_return;

/// What:
/// `use super::writer_state::Writer;` imports the writer state whose refusal and expression helpers bodies use.
/// Why:
/// body methods render expressions and record refusals from the current `.slint` location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from './mod';
/// ```
use super::writer_state::Writer;

/// What:
/// `use super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// function bodies resolve element fields and parameters through their component context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from './element';
/// ```
use super::element::ComponentCtx;

/// What:
/// `use super::names;` imports Kotlin name helpers.
/// Why:
/// function names and parameters are spelled as Kotlin identifiers from written Slint names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as names from './names';
/// ```
use super::names;

/// What:
/// `use crate::checking_what_can_be_written::location_of_property_declaration;` formats a declaration's line.
/// Why:
/// a function declaration's own line is the refusal location for its method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfPropertyDeclaration } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::location_of_property_declaration;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// a function body and return check inspect written expression trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::{Function, Type};` imports callback signatures and resolved types.
/// Why:
/// a function method spells its parameter and return Kotlin types from its Slint declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function, Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::{
    Function,
    Type,
};

/// What:
/// `use std::fmt::Write;` brings `writeln!` for building Kotlin text.
/// Why:
/// the writer builds function and registration lines in String buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // template literals
/// ```
use std::fmt::Write;

/// What:
/// `pub(crate) use self::support::local_variable_name;` exposes the local-name helper to sibling writer modules.
/// Why:
/// expression rendering reads the same Kotlin local name that statements declare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { localVariableName } from './support';
/// ```
pub(crate) use self::support::local_variable_name;

/// What:
/// `impl Writer` here writes function methods and callback lambdas,
/// and chooses the body form for each callback kind.
/// Why:
/// a function body,
/// handler lambda and init callback differ in parameters,
/// return labels and return statements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer emitting function and callback bodies
/// ```
impl Writer {
    /// What:
    /// `emit_function_methods(element, ctx, out, indent)` writes every function declaration as a Kotlin method.
    /// Why:
    /// a function's body is stored as a binding on the declaring element under the function's name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitFunctionMethods(element: Element, ctx: ComponentCtx, out: string, indent: string): void
    /// ```
    pub(crate) fn emit_function_methods(
        &mut self,
        element: &i_slint_compiler::object_tree::ElementRc,
        ctx: &ComponentCtx,
        out: &mut String,
        indent: &str,
    ) {
        // Read the declarations and bindings before any writer call borrows the element again.
        let declarations = element.borrow().property_declarations.clone();
        let bindings: Vec<(String, Expression)> = element
            .borrow()
            .real_bindings()
            .filter(|(name, cell)| {
                let binding = cell.borrow();
                // Slint's forward-focus pass writes a generated focus or clear-focus body on a component root without
                // marking it from source; that body becomes the state class's own override method.
                return binding.from_source || matches!(name.as_str(), "focus" | "clear-focus");
            })
            .map(|(name, cell)| return (name.to_string(), cell.borrow().expression.clone()))
            .collect();
        for (name, declaration) in declarations {
            // Only function declarations become methods here.
            let Type::Function(signature) = &declaration.property_type else {
                continue;
            };
            // The declaration's own line is the refusal location for the method.
            self.current_location =
                location_of_property_declaration(&declaration, &element.borrow());
            // The body binding lives under the declaration's internal key.
            let body = bindings
                .iter()
                .find(|(binding_name, _expression)| return binding_name.as_str() == name.as_str())
                .map(|(_binding_name, expression)| return expression.clone());
            let Some(body_expression) = body else {
                // Slint's built-in member functions (focus, clear-focus, ensure-visible) appear as declarations on an
                // accepting element without a written body; the item state's own Kotlin methods carry them.
                if matches!(name.as_str(), "focus" | "clear-focus" | "ensure-visible") {
                    continue;
                }
                self.refuse(format!(
                    "function `{name}` has no body to write as Compose yet"
                ));
                continue;
            };
            // The Kotlin method keeps the written function name in camelCase.
            let method_name = names::property_field(&name);
            // Parameter names and types come from the declaration in order.
            let mut parameter_names: Vec<String> = Vec::new();
            let mut parameters: Vec<String> = Vec::new();
            for (index, argument_type) in signature.args.iter().enumerate() {
                let written_name = signature
                    .arg_names
                    .get(index)
                    .map(|argument_name| return argument_name.to_string())
                    .unwrap_or_default();
                let parameter_name = if written_name.is_empty() {
                    format!("a{index}")
                } else {
                    names::property_field(&written_name)
                };
                let kotlin_type = self.ty(argument_type);
                parameter_names.push(parameter_name.clone());
                parameters.push(format!("{parameter_name}: {kotlin_type}"));
            }
            // The return type is spelled in Kotlin types.
            let return_type_text = self.ty(&signature.return_type);
            // Render the body with its parameters in scope and no surrounding composable.
            let old_parameters = std::mem::replace(&mut self.current_parameters, parameter_names);
            let old_in_composable = self.in_composable;
            self.in_composable = false;
            let body_text =
                self.render_body(&body_expression, ctx, &signature.return_type, None, true);
            self.current_parameters = old_parameters;
            self.in_composable = old_in_composable;
            // A generated focus or clear-focus body overrides the item state's own method.
            let override_keyword = if matches!(method_name.as_str(), "focus" | "clearFocus") {
                "override "
            } else {
                ""
            };
            // One Kotlin method holds the whole body.
            writeln!(
                out,
                "{indent}{override_keyword}fun {method_name}({}): {return_type_text} {{ {body_text} }}",
                parameters.join(", ")
            )
            .expect("writing into a String cannot fail");
        }
    }

    /// What:
    /// `render_handler_lambda(expression, signature, ctx)` renders one callback handler as a Kotlin lambda.
    /// Why:
    /// a handler with an early return needs a labeled lambda,
    /// and a handler with a result must return its last value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderHandlerLambda(expression: Expression, signature: Function, ctx: ComponentCtx): string
    /// ```
    pub(crate) fn render_handler_lambda(
        &mut self,
        expression: &Expression,
        signature: &Function,
        ctx: &ComponentCtx,
    ) -> String {
        // Callback parameters are named a0, a1 and so on, as the declaration's names carry no meaning.
        let mut parameter_names: Vec<String> = Vec::new();
        for index in 0..signature.args.len() {
            parameter_names.push(format!("a{index}"));
        }
        // The Kotlin lambda declares those parameters before its body.
        let parameter_text = if parameter_names.is_empty() {
            String::new()
        } else {
            format!("{} -> ", parameter_names.join(", "))
        };
        // Set the parameters while the body renders.
        let old_parameters = std::mem::replace(&mut self.current_parameters, parameter_names);
        // A handler body with an explicit return is wrapped in a labeled lambda.
        let has_return = expression_contains_return(expression);
        let return_label = if has_return {
            Some("handler".to_string())
        } else {
            None
        };
        // Render the body with the callback's result type, so its last expression is the lambda's value.
        let body_text = self.render_body(
            expression,
            ctx,
            &signature.return_type,
            return_label.as_deref(),
            false,
        );
        // Restore the enclosing function's parameters.
        self.current_parameters = old_parameters;
        // A handler with an explicit return names its label; other handlers keep a plain block.
        if has_return {
            return format!("handler@{{ {parameter_text}{body_text} }}");
        }
        return format!("{{ {parameter_text}{body_text} }}");
    }

    /// What:
    /// `render_changed_lambda(expression, ctx)` renders a changed callback body as a Kotlin lambda body.
    /// Why:
    /// a changed callback always returns no value and runs queued by the property.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderChangedLambda(expression: Expression, ctx: ComponentCtx): string
    /// ```
    pub(crate) fn render_changed_lambda(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
        return_label: Option<&str>,
    ) -> String {
        // A changed callback has no parameters.
        let old_parameters = std::mem::take(&mut self.current_parameters);
        let body_text = self.render_body(expression, ctx, &Type::Void, return_label, false);
        self.current_parameters = old_parameters;
        return body_text;
    }

    /// What:
    /// `render_init_body(expression, ctx)` renders an init callback body as Kotlin statements.
    /// Why:
    /// a state class init block runs init bodies without a surrounding lambda.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderInitBody(expression: Expression, ctx: ComponentCtx): string
    /// ```
    pub(crate) fn render_init_body(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
    ) -> String {
        // An init callback has no parameters.
        let old_parameters = std::mem::take(&mut self.current_parameters);
        let body_text = self.render_body(expression, ctx, &Type::Void, None, true);
        self.current_parameters = old_parameters;
        return body_text;
    }

    /// What:
    /// `render_body(expression, ctx, return_type, return_label, function_body)` renders one body.
    /// Why:
    /// a function body,
    /// handler lambda,
    /// init callback and changed callback share statements but differ in returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderBody(expression: Expression, ctx: ComponentCtx, returnType: Type, returnLabel?: string, functionBody: boolean): string
    /// ```
    pub(crate) fn render_body(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
        return_type: &Type,
        return_label: Option<&str>,
        function_body: bool,
    ) -> String {
        // A code block runs its statements in order.
        if let Expression::CodeBlock(statements) = expression {
            return self.render_code_block(
                statements,
                ctx,
                return_type,
                return_label,
                function_body,
            );
        }
        // A single expression is a statement, or the body's returned value.
        if return_type != &Type::Void && function_body {
            let value = self.ex(expression, ctx);
            return format!("return {value}");
        }
        if return_type != &Type::Void {
            return self.ex(expression, ctx);
        }
        return self.render_expression_statement(expression, ctx);
    }
}
