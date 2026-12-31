// edition:2024
// Closures that capture locals and are handed to a callee that accepts only a closure:
// a named function cannot read those locals (E0434), so the closure is allowed.
// Capture-free closures to the same callees stay reported, because a named function can replace them.
// Local functions that share a name with a standard callee do not change the verdict.

use std::panic::AssertUnwindSafe;
use std::thread;

fn allowed_catch_unwind() {
    let v = vec![1];
    // verdict: allowed
    let _ = std::panic::catch_unwind(|| v.len());
}

fn allowed_catch_unwind_through_assert_unwind_safe() {
    let v = vec![1];
    // verdict: allowed
    let _ = std::panic::catch_unwind(AssertUnwindSafe(|| v.len()));
}

fn allowed_thread_scope_and_scope_spawn() {
    let v = vec![1];
    // verdict: allowed
    thread::scope(|scope| {
        // verdict: allowed
        scope.spawn(|| v.len());
    });
}

fn allowed_builder_spawn_scoped() {
    let v = vec![1];
    // verdict: allowed
    thread::scope(|scope| {
        // verdict: allowed
        let _ = thread::Builder::new().spawn_scoped(scope, || v.len());
    });
}

fn allowed_inner_spawn_with_capture_while_outer_scope_captures_nothing() {
    // The outer closure captures nothing, so a named function can replace it.
    // verdict: reported
    thread::scope(|scope| {
        let v = vec![1];
        // verdict: allowed
        scope.spawn(move || v.len());
    });
}

fn reported_capture_free_catch_unwind() {
    // A named function takes no state, so it can replace this closure.
    // verdict: reported
    let _ = std::panic::catch_unwind(|| 1 + 1);
}

fn reported_capture_free_scope_and_spawn() {
    // Both closures capture nothing, so named functions can replace them.
    // verdict: reported
    thread::scope(|scope| {
        // verdict: reported
        scope.spawn(|| 1 + 1);
    });
}

fn scope<F: FnOnce() -> usize>(f: F) -> usize {
    return f();
}

fn catch_unwind<F: FnOnce() -> usize>(f: F) -> usize {
    return f();
}

fn reported_local_scope() {
    let v = vec![1];
    // verdict: reported
    let _ = scope(|| v.len());
}

fn reported_local_catch_unwind() {
    let v = vec![1];
    // verdict: reported
    let _ = catch_unwind(|| v.len());
}

fn try_io<F: FnOnce(&u32) -> usize>(handle: &u32, f: F) -> usize {
    return f(handle);
}

fn reported_local_try_io() {
    let v = vec![1];
    let handle = 1u32;
    // verdict: reported
    let _ = try_io(&handle, |_| v.len());
}

fn main() {}
