//! What:
//!  Declare the lint and register its late pass with the compiler that Dylint loads.
//! Why:
//!  The pinned compiler's `declare_lint!` requires a comma after the description.
//!  Dylint's combined macro omits that token,
//!  so call the documented parts separately.
//!  `dylint_library!` expands to a call to `Result::unwrap`,
//!  which the repository root `clippy.toml` bans through `disallowed-methods`;
//!  an allow attribute cannot sit on a macro call,
//!  so this module carries the one suppression.
//!  `README.md` section "Clippy suppression" has the evidence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const AVOIDABLE_CLOSURE = declareLint('avoidable_closure', 'warn');
//! export class AvoidableClosure {}
//! ```
#![allow(clippy::disallowed_methods)]

/// What:
///  `extern crate rustc_session;` links the compiler's session crate,
///  which holds the `Session` type that Dylint passes to `register_lints`.
/// Why:
///  The registration function names `rustc_session::Session` in its signature,
///  so the crate must be in scope at this module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Session } from 'rustc_session';
/// ```
extern crate rustc_session;

// What:
//  `dylint_linting::dylint_library!()` expands to the `dylint_version` symbol
//  and the `rustc_driver` link that Dylint loads a lint library through.
// Why:
//  Dylint checks the version symbol before it calls `register_lints`,
//  so the library must export the symbol without relying on the combined macro.
//
// In TS you'd write (pseudocode):
// ```ts
// export function dylintVersion(): string { return '0.1.0'; }
// ```
dylint_linting::dylint_library!();

dylint_linting::declare_lint! {
    /// ### What it does
    ///
    /// Reports a closure expression unless (1) rustc's capture analysis says it captures something and (2) it is a direct call or method-call argument whose declared parameter requires `'static` (also through `Box::new(closure)`,
    /// `impl Trait` arguments,
    /// supertrait bounds,
    /// trait methods and async closures),
    /// or it is handed to a callee that accepts only a closure carrying that state (`std::thread::scope`,
    /// `Scope::spawn`,
    /// `Builder::spawn_scoped`,
    /// `std::panic::catch_unwind`,
    /// and Tokio's `try_io`,
    /// recognized by the compiler's resolved definition path).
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
///  `make_pass` builds one `AvoidableClosure` lint pass for one compiler context.
/// Why:
///  The lint store keeps a factory,
///  because the pass result may borrow from the compiler context for its whole lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePass(context: TyCtxt): LateLintPass { return new AvoidableClosure(); }
/// ```
fn make_pass<'tcx>(
    _context: rustc_middle::ty::TyCtxt<'tcx>
) -> Box<dyn rustc_lint::LateLintPass<'tcx> + 'tcx> {
    return Box::new(AvoidableClosure);
}

/// What:
///  `register_lints` attaches the lint and its late pass to Dylint's compiler session.
/// Why:
///  Dylint looks up the exported symbol `register_lints` and calls it when it loads this library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerLints(session: Session, store: LintStore): void {
///   dylintLinting.initConfig(session);
///   store.registerLints([AVOIDABLE_CLOSURE]);
///   store.registerLateLintPass(makePass);
/// }
/// ```
#[allow(clippy::no_mangle_with_rust_abi)]
#[unsafe(no_mangle)]
pub fn register_lints(
    session: &rustc_session::Session,
    store: &mut rustc_lint::LintStore,
) {
    dylint_linting::init_config(session);
    store.register_lints(&[AVOIDABLE_CLOSURE]);
    store.register_late_lint_pass(Box::new(make_pass));
}
