# UniFFI JNI Kotlin bindings call freed memory after close and free it during a running call

Status:
unapproved and non-final.
**Written by Claude** on 2026-12-27.
No reviewer has checked it and the owner has not accepted it.
It reads UniFFI's source at `mozilla/uniffi-rs` main,
at the revision `rust-catalog.toml` pins
(`3c41e07ccb2e576b955ef0a3b5db4e652844b51c` when read on 2026-12-27).
The owner read no upstream text and nothing was filed or commented upstream.

## Symptom

A Kotlin method call on a closed object does not throw.
`close()` marks the wrapper destroyed and calls its cleaner,
which drops the Rust value through the generated free function.
A method or a function taking the object by reference then lowers
`value.uniffiHandle` and calls Rust with the freed pointer;
Rust does `&*raw_ptr` on that pointer.
A `close()` on one thread frees the pointer under a method running on another thread.
The same happens for an object argument lowered by clone
when the wrapper is closed first,
and no `IllegalStateException` names the class.

## Root cause

### The receiver and borrowed arguments read `uniffiHandle` without checking `wasDestroyed`

`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Class.kt:17-20` at the revision read on 2026-12-27:

```kotlin
@JvmName("{{ lower_object_ref }}")
fun {{ lower_object_ref }}(value: {{ type_name }}): kotlin.Long {
    return value.uniffiHandle
}
```

`uniffi-bindgen-kotlin-jni/src/bindings/templates/CallableBody.kt:9` lowers every non-buffer argument,
including the receiver,
through that function:

```kotlin
val uniffiArgLowered{{ arg.index }} = {{ package.name }}.uniffi.{{ arg.lower_fn_kt() }}({{ arg.name_kt() }})
```

`uniffi-bindgen-kotlin-jni/src/bindings/templates/Class.kt:134-156` holds only a `wasDestroyed` flag;
its `destroy()` calls `uniffiCleanable?.clean()` at once:

```kotlin
private val wasDestroyed = java.util.concurrent.atomic.AtomicBoolean(false)
...
if (this.wasDestroyed.compareAndSet(false, true)) {
    uniffiCleanable?.clean()
}
```

`uniffi-bindgen-kotlin-jni/src/bindings/templates/Class.kt:176-188` also clones a handle without consulting that flag:

```kotlin
fun uniffiCloneHandle(): kotlin.Long {
    if (uniffiHandle == 0.toLong()) {
        throw uniffi.InternalException("uniffiCloneHandle() called on NoHandle object");
    }
    return {{ package.name }}.uniffi.Scaffolding.{{ cls.jni_clone_name() }}(uniffiHandle).also {
        this.uniffiReachabilityFence()
    }
}
```

### Rust dereferences the freed pointer

`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/class.rs:27-34` at the same commit:

```rust
unsafe fn {{ lift_object_ref }}<'a>(
    uniffi_env: *mut uniffi_jni::JNIEnv,
    value: ::std::primitive::i64,
) -> uniffi::Result<&'a {{ cls.inner_type_name() }}> {
    let raw_ptr = ::std::ptr::with_exposed_provenance_mut::<{{ cls.inner_type_name() }}>(value as usize);
    uniffi::trace!("lift ref: {raw_ptr:?}");
    uniffi::Result::Ok(&*raw_ptr)
}
```

The older Kotlin/JNA generator keeps an `AtomicLong` call counter:
`uniffi_bindgen/src/bindings/kotlin/templates/ObjectTemplate.kt:153-200` checks and increments it in `callWithHandle`,
and `destroy()` drops only when the count reaches zero.
Upstream commit `482095c1ba1b` removed the JNI generator's unused counter
(`callCounter`) while adding reachability fences;
`ffi/Class.kt` was left reading the handle directly.

### Upstream tracker

Upstream issue [#3034][issue-3034] is open for the older JNA Kotlin generator.
Its comment [7102890682][issue-3034-comment] notes that `482095c1b` removed `callCounter` from JNI.
It says `cloneInterface(closed)` crashes the JVM on main.
[PR #3083][pr-3083] is open for the JNA generator and implements the issue's option 3.
No open or closed issue found for the JNI receiver call or for `close()` racing a running call.

### Why commit `482095c1b` removed the JNI call counter

Commit `482095c1ba1b` is the merge of [PR #3033][pr-3033].
Its message says it added `Reference.ReachabilityFence` so a handle is not freed while lowered,
and "removed the completely unneeded `callCounter` on `uniffi-bindgen-kotlin-jni`".
A PR comment by bendk says the same and calls it "not really being used".
The parent JNI `Class.kt` had `callCounter` set to 1 and decremented only in `destroy()`;
no JNI method call incremented it.
So it was dead code:
the count could never be above 1 and it never waited for a running call.
This reason does not argue against the patch.
The reachability fence keeps the Kotlin wrapper from garbage collection while its handle is lowered
or borrowed,
but it cannot stop an explicit `close()` from running the cleaner.
PR #3033 review comments [6241403200][pr-3033-review] and [6698973816][pr-3033-review-2] show
that by-reference lowering was first uncovered and later fenced;
fences still do not cover `close()`.
In [PR #3083][pr-3083],
bendk prefers option 2 from issue #3034
(wire Kotlin `close()` to a Rust `close(&self)` and release handles by reference count) as the long-term design,
and notes that atomic counters cost more than `@Synchronized`.
The patch extends the existing Kotlin `close()` semantics to JNI without changing Rust APIs.

### Would a smaller change suffice?

Checking `wasDestroyed` in `lowerObjectRef*` and `uniffiCloneHandle()` and throwing
covers a call after `close()` and a closed object passed as an argument,
without the counter.
It does not cover a `close()` that runs while another thread is inside a call:
`destroy()` would still free the Rust value at once,
and the running call would keep using it.
So the smaller check is enough only for the refusal cases,
not for the running-call case in this page.
The counter is needed to defer `uniffiCleanable?.clean()` until the last retained call releases.

## Verification

- Version under test:
  the `mozilla/uniffi-rs` main revision `rust-catalog.toml` pins for `uniffi`,
  `uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime`
  (`3c41e07ccb2e576b955ef0a3b5db4e652844b51c` on 2026-12-23 when measured on 2026-12-27).
- Source trace:
  the templates and `class.rs` lines in Root cause.
- Patch and tests:
  [the patch](uniffi-jni-closed-object-refuses-calls.patch) applies to that commit.
  It adds `callCounter` to the generated JNI class,
  makes `destroy()` drop only when the count reaches zero,
  makes `uniffiCloneHandle()` and `lowerObjectRef*` check the count and throw
  `IllegalStateException("<Class> object has already been destroyed")`,
  and wraps borrowed handles in `CallableBody.kt` with a `try/finally` release.
  The tests are in `uniffi-bindgen-kotlin-jni/tests/tests/interfaces.kts`
  and `references.kts`;
  they cover use after close,
  two closes,
  an object argument by reference and by clone,
  and a close while another thread's call is held open by a Rust condition variable.
- Status of the run:
  on a rented machine on 2026-12-27 (OpenJDK 21.0.13.1,
  kotlinc 2.5.0,
  cargo 1.103.0-nightly) against the revision `rust-catalog.toml` pins:
  the baseline suite passed 23 tests (142.34 s);
  with only the five new `closed_object_*` scripts and their `#[test]` entries applied,
  all five failed (`test result: FAILED. 0 passed; 5 failed; 23 filtered out`);
  with the source patch,
  all five passed;
  the full suite passed 28 tests (131.70 s).
  The patch was formatted with the pinned Rust formatter.
  The calls-per-second before and after were not measured in this round on the JVM or on the Android emulator.

## Verified workarounds

None in the app.
The Android app does not take this patch.
File details keeps itself from calling a closed object.
A caller can use the object before `close()`.
The patch is the proposed generator fix for upstream.

## What does not work

- Checking only `wasDestroyed` without a call counter:
  a `close()` that runs between the check and the Rust call still frees the pointer.
- Taking the older generator's `callWithHandle` unchanged:
  it clones the handle for every call;
  the JNI generator's borrowed-handle lowering does not need that clone
  and a borrowed argument still needs its own retain and release.
- Relying on the reachability fence:
  it keeps the Kotlin wrapper from garbage collection,
  not from an explicit `close()`.

## Upstream filing decision

The owner reads any upstream text first.
Nothing was filed or commented.

Walking the six constraints:

1.  **Is it really upstream's fault?**
    Yes.
    The generated JNI Kotlin reads the handle without checking destruction
    and frees on `destroy()` without waiting for running calls.
2.  **Can upstream fix it?**
    Yes.
    [The patch](uniffi-jni-closed-object-refuses-calls.patch) is a small generator change.
3.  **Are they supporting this use case?**
    The generator emits `close()` and documents concurrent calls in `Class.kt`'s header comments.
4.  **Would the repository welcome our contribution?**
    Issue #3034 and PR #3083 discuss the same family of faults.
The contribution guide welcomes help.
    The draft discloses AI help.
5.  **Will they likely fix it?**
    #3083 is open for the JNA generator;
    no JNI issue was found.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes.
The patch above is the prototype.
Its Kotlin tests were not run here.

### Draft text for upstream

~~~md
# kotlin-jni: refuse closed objects and keep them alive until calls end

The JNI Kotlin generator lowers a method receiver and a borrowed object argument
with `value.uniffiHandle` without checking `wasDestroyed`,
and `destroy()` frees the Rust value at once even while another thread is in a call.
The result is a use-after-free for a method after `close()`,
for a closed object argument,
and for a `close()` racing a running call.
The older Kotlin/JNA generator's `callWithHandle` counter avoids the receiver case;
#3034 and #3083 cover its argument case.

This patch adds that counter to the generated JNI class:
`destroy()` drops the Rust value only after the last retained call releases,
`uniffiCloneHandle()` and `lowerObjectRef*` throw
`IllegalStateException` naming the class when the object is closed,
and `CallableBody.kt` retains borrowed object handles for the whole call.
The Kotlin tests cover use after close,
two closes,
reference and clone arguments,
and a close during a call held open on another thread.

I used an AI coding assistant to prepare this change.
~~~

[issue-3034]: https://github.com/mozilla/uniffi-rs/issues/3034
[issue-3034-comment]: https://github.com/mozilla/uniffi-rs/issues/3034#issuecomment-7102890682
[pr-3033]: https://github.com/mozilla/uniffi-rs/pull/3033
[pr-3033-review]: https://github.com/mozilla/uniffi-rs/pull/3033#issuecomment-6241403200
[pr-3033-review-2]: https://github.com/mozilla/uniffi-rs/pull/3033#issuecomment-6698973816
[pr-3083]: https://github.com/mozilla/uniffi-rs/pull/3083
