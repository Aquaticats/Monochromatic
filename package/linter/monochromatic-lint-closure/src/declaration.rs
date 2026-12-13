//! What:
//!  Declare the lint and register its late pass with the compiler that Dylint loads.
//! Why:
//!  The pinned compiler's `declare_lint!` requires a comma after the description.
//!  Dylint's combined macro omits that token, so call the documented parts separately.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const AVOIDABLE_CLOSURE = declareLint('avoidable_closure', 'warn');
//! export class AvoidableClosure {}
//! ```

extern crate rustc_session;

/// Dylint's version entry calls `Result::unwrap` inside the macro.
/// This is the only expansion that needs the exemption documented in the README.
mod version {
    #![allow(clippy::disallowed_methods)]

    dylint_linting::dylint_library!();
}

dylint_linting::declare_lint! {
    /// ### What it does
    ///
    /// Reports a closure expression unless (1) rustc's capture analysis says it captures something and (2) it is a direct call or method-call argument whose declared parameter requires `'static` (also through `Box::new(closure)`,
    /// `impl Trait` arguments,
    /// supertrait bounds,
    /// trait methods and async closures).
    ///
    /// ### Why is this bad?
    ///
    /// A closure with no captures can be a named function.
    /// A closure that is only borrowed for the duration of a call can be a loop or a named function.
    /// A callee requiring `'static` keeps the state,
    /// so only there is a closure the only way to write the callable.
    ///
    /// ### Known problems
    ///
    /// Wrappers between the closure and the bound (`Arc::new(closure)`,
    /// `Some(closure)`,
    /// struct fields,
    /// `Option<F>`) and callees that are values of fn-trait type are not recognised and stay reported.
    ///
    /// ### Example
    ///
    /// A closure passed to an iterator adaptor such as `map` is reported:
    /// a loop or a named function replaces it.
    /// A closure that captures a variable and is passed to `std::thread::spawn` is not reported:
    /// the spawned thread keeps the variable.
    ///
    pub AVOIDABLE_CLOSURE,
    Warn,
    "closure that a named function, a loop or a match could replace",
}

dylint_linting::declare_lint_pass!(AvoidableClosure => [AVOIDABLE_CLOSURE]);

/// What:
///  Construct the pass for one compiler context.
/// Why:
///  The store keeps a factory whose result can borrow from that context for its entire lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePass(context: TypeContext): LateLintPass { return new AvoidableClosure(); }
/// ```
fn make_pass<'tcx>(
    _context: rustc_middle::ty::TyCtxt<'tcx>,
) -> Box<dyn rustc_lint::LateLintPass<'tcx> + 'tcx> {
    return Box::new(AvoidableClosure);
}

/// What:
///  Attach the existing lint and its late pass to Dylint's compiler session.
/// Why:
///  Dylint looks up the symbol `register_lints` and calls it with the Rust ABI of this compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function register(session: Session, store: LintStore): void {
///   initConfig(session);
///   store.registerLints([AVOIDABLE_CLOSURE]);
///   store.registerLateLintPass(makePass);
/// }
/// ```
#[unsafe(export_name = "register_lints")]
pub fn register_avoidable_closure(
    session: &rustc_session::Session,
    store: &mut rustc_lint::LintStore,
) {
    dylint_linting::init_config(session);
    store.register_lints(&[AVOIDABLE_CLOSURE]);
    store.register_late_lint_pass(Box::new(make_pass));
}
