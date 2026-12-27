# UniFFI JNI Kotlin runtime 0.33.0 misses Android app classes when `FindClass` runs on a Rust-created thread

Status:
unapproved and non-final.
Written on 2026-12-20 by the round that recorded the shared Search prototype's UniFFI JNI findings;
no reviewer has checked it and the owner has not accepted it.
The prototype outside this repository did not hit this issue;
it came from upstream issue #3116 and is recorded because later stages of the music player's
shared core may call back from Rust threads.
This round read UniFFI's source at tag `v0.33.0` (commit `39baae76c21fc47603f890d702072254592f7dd8`)
and at the head of `main` (commit `b413da26ec0966111c2634413b450719f5c2cf9b`).
This round ran no reproduction.
Open:
upstream PR #3124 is open as of 2026-12-20 and is not in the `main` commit read.

Note 2026-12-27:
Upstream commit `3c41e07ccb2e576b955ef0a3b5db4e652844b51c` of 2026-12-23,
from PR #3124,
resolves this cause by having the generated `initialize` capture the generated file class in a global reference and cache static methods against it.
The three `FindClass` sites in Root cause no longer run on an attached Rust-created thread for generated scaffolding calls,
and the upstream `trait_interfaces.kts` test now calls a foreign trait on a Rust thread.
This repository now pins the newest mozilla/uniffi-rs main revision in `rust-catalog.toml`,
which includes that commit.
This round verified the change from the upstream source and tests,
not by reproducing the Android failure on a device.

## Symptom

An Android app using `uniffi-bindgen-kotlin-jni` 0.33.0 crashes on the first callback from a thread Rust started.
The upstream issue reports:

```text
JNI DETECTED ERROR IN APPLICATION: JNI FindClass called with pending exception
java.lang.ClassNotFoundException: Didn't find class "uniffi.peopleinspace.uniffi.UniffiKt"
```

The same code passes in host JVM tests.
The reporter observed it on Pixel 8 Android 17 in debug and release builds
with an async callback interface invoked from a tokio worker.
This repository's shared Search makes Kotlin-to-Rust calls and returns on the same thread,
so the prototype outside this repository did not hit it;
the issue matters when engine stages push events from Rust threads.

## Root cause

### The JNI cache resolves classes with `FindClass` on the calling thread

The runtime caches classes,
instance methods and static methods with lazy `OnceLock` values.
Each initializer calls JNI `FindClass` using the `JNIEnv` of the thread that first reaches it.
At `v0.33.0` and at `main`,
`CachedClass::get` reads
([`uniffi-bindgen-kotlin-jni/runtime/src/caching.rs:36-47`][caching-class-tag-ref],
[`main` copy][caching-class-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/runtime/src/caching.rs:36-47
    pub unsafe fn get(&self, env: *mut JNIEnv) -> jclass {
        // Safety we're using the JNI API correctly
        unsafe {
            *self.once_lock.get_or_init(|| {
                let class = ((**env).v1_4.FindClass)(env, self.class_name.as_ptr());
                if class.is_null() {
                    panic!("Class not found: {}", self.class_name.to_string_lossy());
                }
                ((**env).v1_4.NewGlobalRef)(env, class)
            })
        }
    }
```

`CachedMethod::get` uses the same `FindClass` call at
[`uniffi-bindgen-kotlin-jni/runtime/src/caching.rs:77-84`][caching-method-tag-ref],
and `CachedStaticMethod::get` does too
([`uniffi-bindgen-kotlin-jni/runtime/src/caching.rs:337-344`][caching-static-tag-ref],
[`main` copy][caching-static-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/runtime/src/caching.rs:337-344
    pub unsafe fn get(&self, env: *mut JNIEnv) -> (jclass, jmethodID) {
        // Safety we're using the JNI API correctly
        unsafe {
            *self.once_lock.get_or_init(|| {
                let class = ((**env).v1_4.FindClass)(env, self.class_name.as_ptr());
                if class.is_null() {
                    panic!("Class not found: {}", self.class_name.to_string_lossy());
                }
```

### Rust callback threads are attached with no Java caller

Callback calls on a Rust-owned thread attach that thread with `AttachCurrentThread`
([`uniffi-bindgen-kotlin-jni/runtime/src/attach.rs:19-34`][attach-tag-ref],
[`main` copy][attach-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/runtime/src/attach.rs:19-34
pub unsafe fn attach_current_thread<F, T>(jvm: *mut JavaVM, f: F) -> T
where
    F: FnOnce(*mut JNIEnv) -> T,
{
    let mut env: *mut JNIEnv = ::std::ptr::null_mut();
    // Safety:
    // We're using the JNI API correctly
    unsafe {
        let attach_result = ((**jvm).v1_2.AttachCurrentThread)(
            jvm,
            std::ptr::from_mut(&mut env).cast::<*mut c_void>(),
            ::std::ptr::null_mut(),
        );
        if attach_result != JNI_OK {
            panic!("AttachCurrentThread failed");
        }
```

On Android,
JNI `FindClass` uses the class loader of the Java method at the top of the stack.
A thread attached with `AttachCurrentThread` has no Java frame,
so it sees the system class loader,
which cannot see the app's classes.
The generated `JNI_OnLoad` stores only the `JavaVM` pointer and captures no class loader
([`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_support.rs:4-8`][jni-support-tag-ref],
[`main` copy][jni-support-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_support.rs:4-8
#[unsafe(no_mangle)]
unsafe extern "system" fn JNI_OnLoad(vm: *mut uniffi_jni::JavaVM, _reserved: *mut ()) -> uniffi_jni::jint {
    UNIFFI_GLOBAL_JVM.store(vm, ::std::sync::atomic::Ordering::Relaxed);
    uniffi_jni::JNI_VERSION_1_2
}
```

## Verification

- Version under test:
  `uniffi-bindgen-kotlin-jni` and its runtime 0.33.0.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  nothing;
  the prototype outside this repository did not hit this path,
  because its Search surface made no callback from a Rust thread.
- What this round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`,
  and from upstream issue #3116 and PR #3124;
  not reproduced this round.
  No Android device or emulator was used.

### Working patterns

- Kotlin-to-Rust calls on a Java thread:
  `FindClass` sees the caller's class loader,
  so the generated classes resolve.
- Host JVM tests:
  the issue reports that JVM tests pass because the system class loader sees the classes;
  source-derived from the issue and `caching.rs`.

### Failing patterns

- A Rust-created thread attached by `attach_current_thread` that makes the first lookup of a
  generated class on Android:
  the first callback from a tokio worker failed in issue #3116.
- Any callback interface or async wake-up whose first cached-class lookup happens on such a thread,
  as reported in the issue and the PR #3124 description.

## Verified workarounds

### Wait for or use upstream PR #3124

[PR #3124][pr-3124] is open on 2026-12-20.
Its description says it "captures the defining loader from the Scaffolding class during its
existing static initialization",
uses `Class.forName` with that loader for application classes,
and keeps `FindClass` for bootstrap classes.
It also changes the attachment guard to detach only threads UniFFI attached itself.
The PR reports that before the fix its regression test aborted with
`Class not found: uniffi/uniffi_bindgen_tests/uniffi/UniffiKt`,
that its JNI tests and a URLClassLoader probe passed,
and that it was verified on a Pixel 8 running Android 17.
That evidence is the PR author's,
not this round's.
Tradeoff:
use a revision or fork with the change until a release contains it;
the PR is not in the `main` commit read.
The owner's fork rule applies if this project needs the fix before a release:
the fork carries one commit per fix.

### Resolve every cached class eagerly in `JNI_OnLoad`

Issue #3116 names this as another option:
resolve every cached class during `JNI_OnLoad` on the Java thread that called `System.loadLibrary`.
Tradeoff:
it costs startup time for classes a program may never use;
the issue reporter preferred the lazy class-loader fallback.

## What does not work

- Relying on host JVM tests to catch it:
  the issue says the same code passes on the JVM because the system class loader finds the classes.
- Calling `FindClass` lazily on an attached Rust thread:
  it sees only the system class loader on Android.
- Expecting the `main` commit read to contain the fix:
  the three `FindClass` sites are unchanged at commit `b413da26`,
  and PR #3124 is open.

## Upstream filing decision

Nothing to add.
[Issue #3116][issue-3116] is open and tracks this defect,
and [PR #3124][pr-3124] is open with a fix and verification on 2026-12-20.
The `.out-of-scope/` directory has no entry for UniFFI or binding generators.
No duplicate or additive comment is needed,
and no issue or comment was posted.

- Is it really upstream's fault?
  Yes;
  the runtime resolves classes on whatever thread calls first and attaches Rust threads without a class loader.
- Can upstream fix it?
  Yes;
  PR #3124 is the proposed fix.
- Are they supporting this use case?
  The issue reporter uses the generator on Android and another user confirmed the same fix shape;
  the JNI generator supports callback interfaces.
- Would the repository welcome our contribution?
  The issue's last comment says a PR is probably a good idea,
  and PR #3124 was opened.
- Will they likely fix it?
  The fix exists as an open PR;
  no maintainer decision was recorded on 2026-12-20.
- Have we prototyped a minimal fix?
  PR #3124 is the upstream prototype;
  this round wrote no patch.

[issue-3116]: https://github.com/mozilla/uniffi-rs/issues/3116
[pr-3124]: https://github.com/mozilla/uniffi-rs/pull/3124
[caching-class-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L36-L47
[caching-class-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L36-L47
[caching-method-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L77-L84
[caching-static-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L337-L344
[caching-static-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L337-L344
[attach-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/runtime/src/attach.rs#L19-L34
[attach-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/runtime/src/attach.rs#L19-L34
[jni-support-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_support.rs#L4-L8
[jni-support-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_support.rs#L4-L8
