//! Writes function methods,
//! callback handlers,
//! init callbacks and changed callbacks as Kotlin bodies.
//!
//! What:
//! one statement writer turns Slint code blocks,
//! locals,
//! assignments,
//! early returns and value blocks
//! into Kotlin under the current function's parameters and return type,
//! while function declarations,
//! handler lambdas and changed callbacks register on the right state.
//! Why:
//! every one of these pieces goes through how a body is written,
//! and a callback's result,
//! a handler's early return and Slint's later changed callbacks need one owner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer emitting functions and bodies
//! ```

/// What:
/// `use super::{Writer, names};` imports the writer state and Kotlin name helpers.
/// Why:
/// bodies spell written names as Kotlin identifiers and collect refusals on the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer, names } from './mod';
/// ```
use super::{
    Writer,
    element::ComponentCtx,
    element::is_popup_window,
    literals::binary_operator,
    names,
};

/// What:
/// `use crate::checking_what_can_be_written::{location_of_element, location_of_property_declaration};`
/// imports the source location formatters.
/// Why:
/// a refusal inside a function or changed callback names the written line it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locationOfElement, locationOfPropertyDeclaration } from '../checking_what_can_be_written';
/// ```
use crate::checking_what_can_be_written::{
    location_of_element,
    location_of_property_declaration,
};

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports resolved expressions.
/// Why:
/// a body walks statements and value expressions from the early document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `use i_slint_compiler::langtype::{Function, Type};` imports callback signatures and Slint types.
/// Why:
/// a method's parameter and return types and a callback lambda's result type come from the declaration.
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
    pub(super) fn emit_function_methods(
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
    pub(super) fn render_handler_lambda(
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
    pub(super) fn render_changed_lambda(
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
    pub(super) fn render_init_body(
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
    pub(super) fn render_body(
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

    /// What:
    /// `render_code_block(statements, ctx, return_type, return_label, function_body)` renders a Slint block.
    /// Why:
    /// the last statement is a value in a function or result callback,
    /// while earlier statements execute in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderCodeBlock(statements: Expression[], ctx: ComponentCtx, returnType: Type, returnLabel?: string, functionBody: boolean): string
    /// ```
    fn render_code_block(
        &mut self,
        statements: &[Expression],
        ctx: &ComponentCtx,
        return_type: &Type,
        return_label: Option<&str>,
        function_body: bool,
    ) -> String {
        // Render each statement, treating the last one by the body's tail rule.
        let mut rendered: Vec<String> = Vec::new();
        let count = statements.len();
        for (index, statement) in statements.iter().enumerate() {
            let is_last = index + 1 == count;
            let text = if is_last && return_type != &Type::Void {
                if let Expression::ReturnStatement(value) = statement {
                    self.render_return(value.as_deref(), ctx, return_label)
                } else if function_body {
                    let value = self.ex(statement, ctx);
                    format!("return {value}")
                } else {
                    self.ex(statement, ctx)
                }
            } else {
                self.render_statement(statement, ctx, return_label)
            };
            if !text.is_empty() {
                rendered.push(text);
            }
        }
        return rendered.join("; ");
    }

    /// What:
    /// `render_statement(statement, ctx, return_label)` renders one statement or a nested statement block.
    /// Why:
    /// locals,
    /// assignments,
    /// conditions and returns each have one Kotlin form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderStatement(statement: Expression, ctx: ComponentCtx, returnLabel?: string): string
    /// ```
    fn render_statement(
        &mut self,
        statement: &Expression,
        ctx: &ComponentCtx,
        return_label: Option<&str>,
    ) -> String {
        // Match each statement shape the writer can spell.
        match statement {
            // A `let` statement declares one Kotlin val.
            Expression::StoreLocalVariable {
                name,
                value,
            } => {
                let local_name = local_variable_name(name);
                let value_text = self.ex(value, ctx);
                return format!("val {local_name} = {value_text}");
            }
            // A property assignment writes through the property's setter.
            Expression::SelfAssignment {
                lhs,
                rhs,
                op,
                ..
            } => {
                if let Expression::PropertyReference(reference) = lhs.as_ref() {
                    let path = self.property_path(reference, ctx);
                    let value = self.ex(rhs, ctx);
                    if *op == '=' {
                        return format!("{path}.set({value})");
                    }
                    let current = format!("{path}.value");
                    let kotlin_op = binary_operator(*op);
                    return format!("{path}.set({current} {kotlin_op} {value})");
                }
                self.refuse(
                    "an assignment to a non-property can't be written as Compose yet".to_string(),
                );
                return "Unit".to_string();
            }
            // A conditional runs one branch as statements.
            Expression::Condition {
                condition,
                true_expr,
                false_expr,
                ..
            } => {
                let test = self.ex(condition, ctx);
                let on_true = self.render_branch(true_expr, ctx, return_label);
                let on_false = self.render_branch(false_expr, ctx, return_label);
                if on_false.is_empty() {
                    return format!("if ({test}) {{ {on_true} }}");
                }
                return format!("if ({test}) {{ {on_true} }} else {{ {on_false} }}");
            }
            // A return statement carries its optional value.
            Expression::ReturnStatement(value) => {
                return self.render_return(value.as_deref(), ctx, return_label);
            }
            // A nested block runs its statements in order.
            Expression::CodeBlock(statements) => {
                let mut rendered: Vec<String> = Vec::new();
                for inner in statements {
                    let text = self.render_statement(inner, ctx, return_label);
                    if !text.is_empty() {
                        rendered.push(text);
                    }
                }
                return rendered.join("; ");
            }
            // Any other expression is a statement by its value.
            _ => {
                return self.render_expression_statement(statement, ctx);
            }
        }
    }

    /// What:
    /// `render_branch(branch, ctx, return_label)` renders one branch of a conditional as statements.
    /// Why:
    /// a branch is normally a code block,
    /// but may be a single expression.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderBranch(branch: Expression, ctx: ComponentCtx, returnLabel?: string): string
    /// ```
    fn render_branch(
        &mut self,
        branch: &Expression,
        ctx: &ComponentCtx,
        return_label: Option<&str>,
    ) -> String {
        // A condition branch is usually a code block of statements.
        if let Expression::CodeBlock(statements) = branch {
            let mut rendered: Vec<String> = Vec::new();
            for statement in statements {
                let text = self.render_statement(statement, ctx, return_label);
                if !text.is_empty() {
                    rendered.push(text);
                }
            }
            return rendered.join("; ");
        }
        // A single-expression branch runs as one statement.
        return self.render_statement(branch, ctx, return_label);
    }

    /// What:
    /// `render_expression_statement(expression, ctx)` renders an expression used as a statement.
    /// Why:
    /// a Kotlin statement needs no trailing `Unit`,
    /// and a trailing `Unit` in a branch warns as an unused expression.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderExpressionStatement(expression: Expression, ctx: ComponentCtx): string { return ex(expression); }
    /// ```
    fn render_expression_statement(
        &mut self,
        expression: &Expression,
        ctx: &ComponentCtx,
    ) -> String {
        return self.ex(expression, ctx);
    }

    /// What:
    /// `render_return(value, ctx, return_label)` renders a return with its label when inside a lambda.
    /// Why:
    /// a bare Kotlin return cannot leave a callback lambda;
    /// a labeled return can.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renderReturn(value: Expression | undefined, ctx: ComponentCtx, returnLabel?: string): string
    /// ```
    fn render_return(
        &mut self,
        value: Option<&Expression>,
        ctx: &ComponentCtx,
        return_label: Option<&str>,
    ) -> String {
        // A returned value is rendered with the current parameters in scope.
        let returned = value.map(|expression| return self.ex(expression, ctx));
        // A labeled return leaves the callback lambda; an unlabeled one leaves the function.
        match (return_label, returned) {
            (Some(label), Some(value_text)) => return format!("return@{label} {value_text}"),
            (Some(label), None) => return format!("return@{label}"),
            (None, Some(value_text)) => return format!("return {value_text}"),
            (None, None) => return "return".to_string(),
        }
    }

    /// What:
    /// `block_value(statements, ctx)` renders a Slint code block used as a Kotlin expression.
    /// Why:
    /// a binding or local may use a block with locals and returns as its value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// blockValue(statements: Expression[], ctx: ComponentCtx): string { return `run { ... }`; }
    /// ```
    pub(super) fn block_value(
        &mut self,
        statements: &[Expression],
        ctx: &ComponentCtx,
    ) -> String {
        // A block with a return needs a label and returns its value from the run block.
        let has_return = statements.iter().any(expression_contains_return);
        let label = if has_return {
            Some("block".to_string())
        } else {
            None
        };
        // The last expression is the block's value.
        let mut rendered: Vec<String> = Vec::new();
        let count = statements.len();
        for (index, statement) in statements.iter().enumerate() {
            let is_last = index + 1 == count;
            let text = if is_last {
                if let Expression::ReturnStatement(value) = statement {
                    self.render_return(value.as_deref(), ctx, label.as_deref())
                } else if has_return {
                    self.render_statement(statement, ctx, label.as_deref())
                } else {
                    self.ex(statement, ctx)
                }
            } else {
                self.render_statement(statement, ctx, label.as_deref())
            };
            if !text.is_empty() {
                rendered.push(text);
            }
        }
        let body_text = rendered.join("; ");
        if let Some(label_text) = label {
            return format!("run {label_text}@{{ {body_text} }}");
        }
        return format!("run {{ {body_text} }}");
    }

    /// What:
    /// `emit_init_callbacks_for_scope(ctx, scope_index, out, indent)` writes every init body of one scope.
    /// Why:
    /// Slint runs a component's own init after the init of the elements it contains.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitInitCallbacksForScope(ctx: ComponentCtx, scopeIndex: number, out: string, indent: string): void
    /// ```
    pub(super) fn emit_init_callbacks_for_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Order fields by depth descending, then declaration order, so children run before their parents.
        let mut ordered: Vec<(usize, usize)> = ctx.scopes[scope_index]
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| return (index, field.depth))
            .collect();
        ordered.sort_by(|(left_index, left_depth), (right_index, right_depth)| {
            return right_depth
                .cmp(left_depth)
                .then(left_index.cmp(right_index));
        });
        for (field_index, _depth) in ordered {
            let Some(field) = ctx.scopes[scope_index].fields.get(field_index).cloned() else {
                continue;
            };
            // A PopupWindow's init runs in its content scope when it opens, not in the enclosing scope.
            if is_popup_window(&field.element) {
                continue;
            }
            // Find the written init binding on this element.
            let init_expression = {
                let borrowed = field.element.borrow();
                borrowed.real_bindings().find_map(|(name, cell)| {
                    if name != "init" {
                        return None;
                    }
                    let binding = cell.borrow();
                    if !binding.from_source {
                        return None;
                    }
                    return Some(binding.expression.clone());
                })
            };
            let Some(expression) = init_expression else {
                continue;
            };
            // The refusal location is the element's written line.
            self.current_location = location_of_element(&field.element.borrow());
            // Init bodies run in the state class, not during composition.
            let old_in_composable = self.in_composable;
            self.in_composable = false;
            let body_text = self.render_init_body(&expression, ctx);
            self.in_composable = old_in_composable;
            if !body_text.is_empty() {
                writeln!(out, "{indent}{body_text}").expect("writing into a String cannot fail");
            }
        }
    }

    /// What:
    /// `emit_change_callbacks_for_scope(ctx, scope_index, out, indent)` registers every changed callback.
    /// Why:
    /// a changed callback runs later when the property differs from its last run value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitChangeCallbacksForScope(ctx, scopeIndex, out, indent): void
    /// ```
    pub(super) fn emit_change_callbacks_for_scope(
        &mut self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Walk each element field in declaration order.
        let fields = ctx.scopes[scope_index].fields.clone();
        for field in fields {
            // A PopupWindow's changed callbacks belong to its content scope; a changed callback on it is refused there.
            if is_popup_window(&field.element) {
                continue;
            }
            // Collect each changed callback expression before writer calls borrow the element again.
            let callbacks: Vec<(String, Expression)> = {
                let borrowed = field.element.borrow();
                let mut collected = Vec::new();
                for (property_name, expressions) in &borrowed.change_callbacks {
                    for expression in expressions.borrow().iter() {
                        collected.push((property_name.to_string(), expression.clone()));
                    }
                }
                collected
            };
            for (property_name, expression) in callbacks {
                // The refusal location is the element's written line.
                self.current_location = location_of_element(&field.element.borrow());
                // The state path of this element's property.
                let prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                let target = format!(
                    "{prefix}{}.onChanged",
                    names::property_field(&property_name)
                );
                // A changed handler with an early return needs a labeled lambda.
                let has_return = expression_contains_return(&expression);
                let return_label = if has_return {
                    Some("changed".to_string())
                } else {
                    None
                };
                let body_text =
                    self.render_changed_lambda(&expression, ctx, return_label.as_deref());
                if let Some(label_text) = return_label {
                    writeln!(out, "{indent}{target} {label_text}@{{ {body_text} }}")
                        .expect("writing into a String cannot fail");
                } else {
                    writeln!(out, "{indent}{target} {{ {body_text} }}")
                        .expect("writing into a String cannot fail");
                }
            }
        }
    }

    /// What:
    /// `emit_changed_observes(ctx, scope_index, out, indent)` reads changed properties in composition.
    /// Why:
    /// reading the bound property makes Compose re-evaluate it and report a changed value to the queue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitChangedObserves(ctx, scopeIndex, out, indent): void
    /// ```
    pub(super) fn emit_changed_observes(
        &self,
        ctx: &ComponentCtx,
        scope_index: usize,
        out: &mut String,
        indent: &str,
    ) {
        // Walk each element field and read each property that has a changed callback.
        for field in &ctx.scopes[scope_index].fields {
            // A PopupWindow's properties are read in its content scope, not the enclosing one.
            if is_popup_window(&field.element) {
                continue;
            }
            let property_names: Vec<String> = field
                .element
                .borrow()
                .change_callbacks
                .keys()
                .map(|name| return name.to_string())
                .collect();
            for property_name in property_names {
                let prefix = if field.is_root {
                    String::new()
                } else {
                    format!("{}.", field.field)
                };
                let path = format!("state.{prefix}{}", names::property_field(&property_name));
                writeln!(out, "{indent}{path}.observe()")
                    .expect("writing into a String cannot fail");
            }
        }
    }
}

/// What:
/// `local_variable_name(raw)` turns Slint's internal `local_x-y` name into a Kotlin local name.
/// Why:
/// the resolver prefixes lets with `local_`,
/// which is not part of the written name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localVariableName(raw: string): string { return camel(raw.replace(/^local_/, '')); }
/// ```
pub(super) fn local_variable_name(raw: &str) -> String {
    // Strip the compiler's prefix and camel-case the written name.
    let without_prefix = raw.strip_prefix("local_").unwrap_or(raw);
    return names::property_field(without_prefix);
}

/// What:
/// `expression_contains_return(expression)` says whether a body has a return statement anywhere.
/// Why:
/// a handler or value block with a return needs a labeled Kotlin lambda or run block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expressionContainsReturn(expression: Expression): boolean { let found = false; expression.visitRecursive(n => { if (n.type === 'ReturnStatement') found = true; }); return found; }
/// ```
fn expression_contains_return(expression: &Expression) -> bool {
    // Visit every node of the expression tree.
    let mut found = false;
    expression.visit_recursive(&mut |node| {
        if matches!(node, Expression::ReturnStatement(_)) {
            found = true;
        }
    });
    return found;
}
