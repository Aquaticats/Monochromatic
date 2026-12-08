//! What:
//!  Call a function with its state and get the panic it raised as a value,
//! not as an unwind.
//! Why:
//!  `std::panic::catch_unwind` accepts only a callable with no arguments,
//! so a guarded call that needs the caller's borrows
//!  would have to be a closure at every place that guards one.
//! This is the one place that makes the callable,
//! so the guarded
//!  calls elsewhere are a function and the state it reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! try { return { ok: call(state) }; } catch (panic) { return { panic }; }
//! ```

std::thread_local! {
    /// How many calls on this thread are inside `while_panics_are_expected`.
    /// A panic hook runs on the thread that panics,
    ///  so this thread's count is the right one for its hook to read.
    static EXPECTED_PANIC_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether a thread's count of expected calls is above zero.
fn has_expected_call(calls: &std::cell::Cell<usize>) -> bool {
    return calls.get() > 0;
}

/// One more expected call on this thread.
fn enter_expected_call(calls: &std::cell::Cell<usize>) {
    calls.set(calls.get() + 1);
}

/// One expected call fewer on this thread.
fn leave_expected_call(calls: &std::cell::Cell<usize>) {
    calls.set(calls.get() - 1);
}

/// Whether the calling thread is inside a call whose panic its caller catches and reports itself.
pub fn panics_are_expected_here() -> bool {
    return EXPECTED_PANIC_CALLS.with(has_expected_call);
}

/// What:
///  Runs `call(state)` and returns what `std::panic::catch_unwind` returns,
/// with the notice of the hook silenced for a panic inside it.
/// Why:
///  tokio panics,
/// instead of returning an error,
/// when the system refuses a thread (`doc/planning/git-policy-cli-full-tokio.md`,
///  "A multi-thread runtime panics,
/// then hangs").
/// The caller turns that panic into a plain error value of its own,
/// so the
///  notice "run it again,
/// report this location" would tell the person of a defect on a command that went on to succeed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return Ok(call()); } catch (error) { return Err(error); } // with no uncaughtException message printed
/// ```
pub fn while_panics_are_expected<S, R>(
    state: S,
    call: fn(S) -> R,
) -> std::thread::Result<R> {
    EXPECTED_PANIC_CALLS.with(enter_expected_call);
    let outcome: std::thread::Result<R> = call_catching_panics(state, call);
    EXPECTED_PANIC_CALLS.with(leave_expected_call);
    return outcome;
}

/// What:
///  Run `call(state)` and return what it returned,
/// or the payload of the panic it raised.
/// Why:
///   The state is asserted to be safe to look at after a panic,
/// as the callers did when they wrapped a closure the same way:
///  each caller discards or reports the panicked work and never reads half-updated state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caught = callCatchingPanics(state, call); // { ok } or { panic }
/// ```
pub fn call_catching_panics<S, R>(
    state: S,
    call: fn(S) -> R,
) -> std::thread::Result<R> {
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "`std::panic::catch_unwind` accepts only a callable with no arguments, and it must carry the state and the function; see package/git-policy/cli/doc/closure-lint-suppressions.md"
        )
    )]
    let caught: std::thread::Result<R> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            return call(state);
        }));
    return caught;
}

/// Panic catching controls stay out of the release executable.
#[cfg(test)]
#[path = "call_catching_panics_tests.rs"]
mod tests;
