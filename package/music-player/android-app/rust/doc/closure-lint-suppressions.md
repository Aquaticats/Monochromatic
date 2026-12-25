# Closure lint suppressions in the Android native crate

The Dylint lint `avoidable_closure` (`package/linter/monochromatic-lint-closure`) runs over this crate as the rule
`rust/avoidable-closure`.
The owner's decision `doc/decision/rust-closure-lint-dylint.md` reports a closure unless it captures state and is a
direct argument whose callee parameter requires `'static`.
The only suppression is rustc's own attribute on the statement that holds the closure:
`#[cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`.
`expect` makes rustc report `unfulfilled_lint_expectations` as soon as it suppresses nothing,
so a suppression cannot outlive its closure.
Configuration cannot do it instead:
the rule's settings give a severity and a library path per file pattern and no allow-list of callees
(`package/linter/monochromatic-lint/src/rust_rule_settings.rs`),
and lowering the severity would also let a replaceable closure in (`AGENTS.md` LN7).

This crate carries six `expect(avoidable_closure, ...)` attributes:
one for each section below,
except `service_keystore_jni.rs`,
which has one on its answer call and one on its seal call.
Every other closure that the rule found was replaced by a named function passed by path
(`PlayerError::no_audio_track`,
`OsStr::to_str`,
`CodecParameters::audio`,
`decode_failed`,
`install_subscriber`,
`text_of_path`,
`shared_turns`,
`missing_folder_key`,
`provider_thread_stopped`,
`thread_start_failed`,
`no_sign`,
`list_on_provider`),
a loop (`track_by_id`,
the walks over lists in `music_folder_library_requests.rs` and `music_folder_library_worker_views.rs`),
a `match`,
a value that implements `JniBody` (`ReadJavaString`,
`ArrayLength`,
`CopyArrayRegion`,
`PeakReplyBody`),
a value that implements `StoreCall` for the JNI store calls,
or another named value (`OpensFolders` for the two folders,
`OpenedPathOf` for a track's opened path,
`GiveUp` for a waiting claim,
and `ProviderJob` for a job on the provider thread).

## `EnvUnowned::with_env` in `jni_call.rs`

`run_with_env` hands the work it was given to the JNI crate's `EnvUnowned::with_env`.
The signature is
`pub fn with_env<F, T, E>(&mut self, f: F) -> EnvOutcome<'local, T, E> where F: FnOnce(&mut Env<'local>) -> Result<T, E>`
(`jni-0.22.4/src/env.rs`,
line 4793).
It is the only entry that lends the `Env` the JNI calls live on,
and it takes a callable.
`F` has no `'static` bound,
so the lint's exemption for a state-capturing closure that the callee keeps does not apply.
The callable must carry the `body` value into the call,
so the closure captures `body`.
A named function cannot take its place,
because a function item has no captured state,
and no loop or `match` can,
because the call to `with_env` is the thing that produces the `Env`.
The crate offers no entry that takes a value in place of a callable,
and `FnOnce` cannot be implemented for a struct on stable Rust.

The five call sites that used to pass their own closures to `run_with_env` now pass `JniBody` values,
so this one closure stands for all of them.
`run_with_env` also stays the single place that logs a JNI error and a caught panic.
A control run that removed the attribute made the rule report this closure
(`jni_call.rs`,
the `let outcome = env.with_env(...)` statement),
so the suppression is needed and used.

## `JavaVM::attach_current_thread` in `music_folder_cache_jni_store.rs`

`JniKotlinStore::with_env` enters the JVM for every Kotlin store call on its provider thread.
The callable it hands to `JavaVM::attach_current_thread` carries the `StoreCall` value that the method was given.
The signature has the same unconstrained callable as the section below,
so the lint's exemption for a closure the callee keeps does not apply.
A named function cannot carry the value,
and no loop or `match` produces the lent `Env`.
The attribute is on the `let outcome = self.vm.attach_current_thread(...)` statement.
The store calls themselves now pass `StoreCall` values (`TakeCaughtFailure`,
`TextOf`,
`ListCall`,
and the call types in `music_folder_cache_jni_file_calls.rs` and `music_folder_cache_jni_note_calls.rs`),
so this one closure stands for all of them.

## `JavaVM::attach_current_thread` in `service_view_jni.rs`

`JniFileOpener::open` asks Kotlin's `PeakCacheFileOpener.openFd` for one detached descriptor.
The actor thread calls `JavaVM::attach_current_thread` to enter the JVM,
whose signature is `pub fn attach_current_thread<F, T, E>(&self, callback: F) -> std::result::Result<T, E>`
where `F: FnOnce(&mut Env) -> std::result::Result<T, E>`
(`jni-0.22.5/src/vm/java_vm.rs`,
lines 488 to 496).
`F` has no `'static` bound,
so the lint's exemption for a state-capturing closure that the callee keeps does not apply.
The callable must carry the URI string and the Kotlin opener global reference into the call,
and the crate offers no entry that takes a value in place of a callable.
A named function cannot carry that state,
nor can a loop or a `match` produce the lent `Env`.

A control run that removed the attribute made the rule report the closure at `service_view_jni.rs`,
the `let outcome = self.vm.attach_current_thread(...)` statement,
so the suppression is needed and used.

## `JavaVM::attach_current_thread` in `service_keystore_jni.rs`

`JniKeystoreAsker::answer` asks Kotlin's `PeakKeystoreLoader.loadQuietly` for one quiet keystore answer
from the Rust worker thread.
The actor thread calls `JavaVM::attach_current_thread` to enter the JVM,
whose signature has the same unconstrained callable as above.
The callable must carry the Kotlin loader global reference into the call,
and a named function,
loop or `match` cannot provide that state or the lent `Env`.
The attribute is on the `let outcome = self.vm.attach_current_thread(...)` statement,
and the repository linter reports no closure there while it stays present.

## `Arc::new` in `service_run.rs`

The actor's answer sink is an `Arc`-held callable that queues each worker answer on the shared actor queue.
`Arc::new` takes its value by a generic parameter without a `'static` bound in the lint's view,
while the closure captures the shared queue owner the actor keeps for its whole lifetime.
A named function cannot carry that captured owner,
and no loop or `match` produces the closure value.
The attribute is on the `let sink: KeystoreAnswerSink = Arc::new(...)` statement,
and the repository linter reports no closure there while it stays present.

## Build configuration

`file-enforcer.config.jsonc` lists this crate in `onlyDirs` of the rule `cargo-dylint`
(and the rule's `manifests` now include `package/*/*/*/Cargo.toml`,
the depth of this crate),
so `Cargo.toml` declares the `dylint_lib` cfg name that the attribute uses.
