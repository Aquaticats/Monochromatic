//! Renders Slint code blocks,
//! statements,
//! branches,
//! returns and value blocks as Kotlin text.
//!
//! What:
//! `render_code_block` and `render_statement` spell locals,
//! assignments,
//! conditions and returns,
//! `render_branch` and `render_return` handle one branch and a labeled return,
//! and `block_value` renders a code block used as an expression.
//! Why:
//! functions and callbacks need the same Kotlin statement spelling and return labels.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // methods on Writer rendering Kotlin statements
//! ```

/// What:
/// `use super::super::writer_state::Writer;` imports the writer state whose expression renderer builds statement values.
/// Why:
/// a statement's expression,
/// assignment and condition are rendered through the writer's expression method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writer } from '../mod';
/// ```
use super::super::writer_state::Writer;

/// What:
/// `use super::super::element::ComponentCtx;` imports the component scope table.
/// Why:
/// statements resolve properties and locals through the component being written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentCtx } from '../element';
/// ```
use super::super::element::ComponentCtx;

/// What:
/// `use super::super::literals::binary_operator;` maps Slint operator characters to Kotlin operators.
/// Why:
/// compound assignments spell their operator in Kotlin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { binaryOperator } from '../literals';
/// ```
use super::super::literals::binary_operator;

/// What:
/// `use super::support::{expression_contains_return, local_variable_name};` imports the shared body helpers.
/// Why:
/// locals drop Slint's `local_` prefix and value blocks detect explicit returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expressionContainsReturn, localVariableName } from './support';
/// ```
use super::support::{
    expression_contains_return,
    local_variable_name,
};

/// What:
/// `use i_slint_compiler::langtype::Type;` imports Slint's resolved type enum.
/// Why:
/// a body's return type decides whether its last expression is returned and whether return is `Void`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Type } from 'i-slint-compiler/langtype';
/// ```
use i_slint_compiler::langtype::Type;

/// What:
/// `use i_slint_compiler::expression_tree::Expression;` imports Slint's expression record.
/// Why:
/// statements are matched against expression variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expression } from 'i-slint-compiler/expression_tree';
/// ```
use i_slint_compiler::expression_tree::Expression;

/// What:
/// `impl Writer` here renders statements,
/// branches,
/// returns and code-block values into Kotlin statement text.
/// Why:
/// function bodies and callbacks share the same statement forms and return handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Writer rendering Kotlin statements
/// ```
impl Writer {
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
    pub(crate) fn render_code_block(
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
    pub(crate) fn render_expression_statement(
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
    pub(crate) fn block_value(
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
}
