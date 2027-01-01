//! What:
//!  A Dylint late lint that reports a closure unless it captures something and is handed to a callee
//!  that keeps it or accepts only a closure with that state.
//! Why:
//!  A closure that captures nothing can be a named function,
//!  and a closure that only lends its captures for the duration of a call can be a loop or a named function with parameters;
//!  a closure that owns state for a callee requiring `'static`,
//!  or a closure passed to a callee that takes no state argument,
//!  has no named replacement (rustc refuses a named function there with E0434).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const closure of allClosures(crate)) {
//!   const kept = isDirectArgumentOfStaticParameter(closure) || isClosureOnlyCallee(closure);
//!   if (!(capturesSomething(closure) && kept)) report(closure);
//! }
//! ```
#![feature(rustc_private)]
// What:
//  `#![feature(default_field_values)]` turns on the nightly compiler feature that lets a struct
//  literal leave a field out when the struct declares a default value for it, spelled `..` at the
//  end of the literal with no base expression after it.
// Why:
//  The declaration in `src/declaration.rs` calls rustc's own `declare_lint!`,
//  which builds the compiler's `Lint` record exactly that way,
//  and that macro carries no permission to use the feature on the crate that expands it,
//  so this crate must enable the feature itself
//  (rustc's error lists the same attribute under "help").
// Gotcha:
//  This is a compiler feature gate and not a dependency feature:
//  it compiles only on a nightly toolchain, which is what every Dylint library needs anyway.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: TypeScript object literals always allow omitted optional members, so
// // `{ name: 'avoidable_closure', defaultLevel: 'warn', desc: '...' }` needs no opt-in.
// ```
#![feature(default_field_values)]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Link the compiler's diagnostic-building crate.
extern crate rustc_errors;
/// Link the compiler's high-level IR crate.
extern crate rustc_hir;
/// Link the compiler's lint-pass crate,
/// which the declaration module's macro also needs at the crate root.
extern crate rustc_lint;
/// Link the compiler's type and query crate.
extern crate rustc_middle;
/// Link the compiler's source-span and symbol crate.
extern crate rustc_span;

/// The resolved callee's identity and the replacement the help names for it.
mod callee;
/// Captured-variable analysis.
mod capture;
/// The lint declaration and Dylint registration.
mod declaration;
/// The diagnostic value.
mod diagnostic;
/// Message and help wording.
mod message;
/// Unit tests for the wording.
#[cfg(test)]
mod message_tests;
/// Whether a source file belongs to the package under lint.
mod own_source;
/// Where the closure sits relative to its call.
mod placement;
/// The callee's `'static` requirement.
mod static_bound;
/// UI fixture runner.
#[cfg(test)]
mod ui_tests;
/// Independent check of the fixtures' golden output.
#[cfg(test)]
mod verdict_tests;

/// Import the callee identity test and the fast replacement lookup.
use crate::callee::{
    Replacement,
    is_closure_only,
    replacement_for,
};
/// Import the capture-name list builder.
use crate::capture::captured_names;
/// Import the lint declaration and the pass struct that the macro generated.
use crate::declaration::{
    AVOIDABLE_CLOSURE,
    AvoidableClosure,
};
/// Import the diagnostic value.
use crate::diagnostic::ClosureFound;
/// Import the ownership test that skips generated and foreign files.
use crate::own_source::OwnSource;
/// Import the placement classifier and its result type.
use crate::placement::{
    Classification,
    Placement,
    classify,
};
/// Import the compiler's high-level IR node types:
/// expressions and closure kinds.
use rustc_hir::{
    ClosureKind,
    Expr,
    ExprKind,
};
/// Import the lint traits and the context passed to every check.
use rustc_lint::{
    LateContext,
    LateLintPass,
    LintContext,
};
/// Import the path of a source file as the compiler's source map records it.
use rustc_span::FileName;

/// What:
///  True for a plain closure and an async closure;
///  false for coroutines such as `async {}` blocks.
/// Why:
///  An `async` block is a closure node in the compiler's IR but not a closure expression the author wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isClosureExpression(kind: ClosureKind): boolean { return kind === 'closure' || kind === 'async-closure'; }
/// ```
fn is_closure_expression(kind: ClosureKind) -> bool {
    return matches!(
        kind,
        ClosureKind::Closure | ClosureKind::CoroutineClosure(_)
    );
}

/// What:
///  True when the expression's span lies in a file that the package's author did not write:
///  build-script output such as Slint's generated window code,
///  or a file outside the package directory.
/// Why:
///  A file pasted into the crate by `include!` looks like ordinary source to the compiler,
///  but it is overwritten on every build,
///  so a report there cannot be acted on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spanIsGeneratedOrForeign(expr: Expr): boolean { return ownSource.excludes(fileOf(expr.span)); }
/// ```
fn span_is_generated_or_foreign(
    cx: &LateContext<'_>,
    expr: &Expr<'_>,
) -> bool {
    let name: FileName = cx.sess().source_map().span_to_filename(expr.span);
    let Some(path) = name.into_local_path() else {
        return false;
    };
    return OwnSource::from_environment().excludes(&path);
}

/// Hook the lint into rustc's late lint pass,
/// where types and captures are known.
impl<'tcx> LateLintPass<'tcx> for AvoidableClosure {
    /// What:
    ///  Check one expression;
    ///  act only on closure expressions written in the author's own code.
    /// Why:
    ///  A closure that comes from an external macro (a dependency's macro,
    ///  a derive,
    ///  a proc macro such as Slint's) is not something the author can rewrite,
    ///  so it is skipped;
    ///  closures written by the author inside a macro call,
    ///  and closures in the author's own `macro_rules!`,
    ///  are checked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function checkExpr(expr: Expr) {
    ///   if (!isClosureExpression(expr) || fromExternalMacro(expr)) return;
    ///   const captures = capturedNames(expr);
    ///   const placement = classifyPlacement(expr);
    ///   if (captures.length > 0 && placement === 'kept-by-callee') return;
    ///   report(expr, captures, placement);
    /// }
    /// ```
    fn check_expr(
        &mut self,
        cx: &LateContext<'tcx>,
        expr: &'tcx Expr<'tcx>,
    ) {
        let ExprKind::Closure(closure) = expr.kind else {
            return;
        };
        if !is_closure_expression(closure.kind) {
            return;
        }
        if expr.span.in_external_macro(cx.sess().source_map()) {
            return;
        }
        if span_is_generated_or_foreign(cx, expr) {
            return;
        }
        let captures: Vec<String> = captured_names(cx, closure.def_id);
        let classification: Classification = classify(cx, expr);
        let closure_only: bool = classification
            .callee
            .is_some_and(|callee| return is_closure_only(cx, callee));
        if !captures.is_empty()
            && (classification.placement == Placement::KeptByCallee || closure_only)
        {
            return;
        }
        let replacement: Replacement = match classification.callee {
            Some(callee) => replacement_for(cx, callee, expr),
            None => Replacement::Unknown,
        };
        cx.emit_span_lint(
            AVOIDABLE_CLOSURE,
            expr.span,
            ClosureFound {
                captures,
                placement: classification.placement,
                replacement,
            },
        );
    }
}

/// Registers the unit-test scratch root,
/// placed in the build directory instead of `/tmp`.
#[cfg(test)]
mod test_scratch;
