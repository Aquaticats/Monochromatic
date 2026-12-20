# UniFFI JNI Kotlin backend 0.33.0 ships no R8 or ProGuard keep rules with its bindings

Status:
unapproved and non-final.
Written on 2026-12-20 by the round that recorded the shared Search prototype's UniFFI JNI findings;
no reviewer has checked it and the owner has not accepted it.
The prototype observation came from a prototype outside this repository on 2026-12-20,
in a cloud sandbox with OpenJDK 21 on a host JVM and no Android device.
This round read UniFFI's source at tag `v0.33.0` (commit `39baae76c21fc47603f890d702072254592f7dd8`)
and at the head of `main` (commit `b413da26ec0966111c2634413b450719f5c2cf9b`).
This round ran no reproduction.
Open:
the prototype tested ProGuard 7.10.0 as a stand-in for R8;
R8 itself and the app's release build were not tested.

## Symptom

An Android release build with R8 (`isMinifyEnabled = true`) removes or renames the generated
Kotlin classes and methods that the JNI boundary calls by name.
With no keep rules,
the first generated call fails with `UnsatisfiedLinkError`.
With only the native methods kept,
Rust subsequently panics with `Class not found` for the generated `UniffiKt` class.

The prototype outside this repository observed both failures on 2026-12-20 in a cloud sandbox
with OpenJDK 21 on a host JVM and no Android device,
using ProGuard 7.10.0 as a stand-in for R8:

```text
== nokeep
paths: 20000, UTF-16 units: 845276, java 21.0.13.1
Exception in thread "main" java.lang.UnsatisfiedLinkError: 'void a.d.a()'
	at a.d.a(Native Method)
	at a.d.<clinit>(Unknown Source)
	at dev.monochromatic.a.a.a.a.<clinit>(Unknown Source)
	at dev.monochromatic.a.a.j.<init>(Unknown Source)
```

```text
== natives only
paths: 20000, UTF-16 units: 845276, java 21.0.13.1
== search over 20000 tracks, 200 calls per query after 200 warm-up calls ==

thread '<unnamed>' (22781) panicked at /root/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/uniffi-bindgen-kotlin-jni-runtime-0.33.0/src/caching.rs:343:21:
Class not found: dev/monochromatic/musicplayer/search/uniffi/UniffiKt
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

## Root cause

### The generator writes Kotlin source files only, with no rule file

At `v0.33.0` and at `main`,
`uniffi-bindgen-kotlin-jni` renders each package to `Uniffi.kt`
([`uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:69-77`][bindings-mod-tag-ref],
[`main` copy][bindings-mod-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:69-77
pub fn render<T: Template>(package_dir: &Utf8Path, template: T) -> Result<()> {
    if !package_dir.exists() {
        std::fs::create_dir_all(package_dir)?;
    }
    let output = template.render()?;
    let mut f = File::create(package_dir.join("Uniffi.kt"))?;
    write!(f, "{output}")?;
    Ok(())
}
```

The `bindings` command writes the generated Kotlin and exits;
there is no Android archive or consumer-rule output.
A search of the UniFFI tree at `v0.33.0` and at `main` for `proguard`,
`consumer-rules`,
`shrink` and `r8` returned no source file.
In this repository,
`package/music-player/android-app/app/build.gradle.kts:120-126` sets
`isMinifyEnabled = true` and passes `proguard-rules.pro` to `proguardFiles`,
and the current `package/music-player/android-app/app/proguard-rules.pro` holds rules for
`NativeBridge` and `HeadingMetrics` only.

### Native methods are bound by the exact JVM class and method name

The generated Kotlin declares an `object Scaffolding` with `@JvmStatic external fun` members
([`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Package.kt:33-48`][package-tag-ref],
[`main` copy][package-main-ref]):

```kotlin
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Package.kt:33-48
    {%- for (jni_method_name, _, callable) in package.jni_methods() %}
    @JvmName("{{ jni_method_name }}")
    @JvmStatic external fun {{ jni_method_name }}(
        {%- for ffi_arg in callable.ffi_arguments_including_receiver() %}
        {{ ffi_arg.name_kt() }}: {{ ffi_arg.ty.type_kt() }},
        {%- endfor %}
    )
    {%- if callable.is_async %} : kotlin.Long
    {%- else %}
    {%- match callable.return_ffi() %}
    {%- when ReturnFfi::Primitive { ffi_type, .. } %} : {{ ffi_type.type_kt() }}
    {%- when ReturnFfi::Deconstruct { type_node, .. } %} : {{ type_node.type_kt }}
    {%- when ReturnFfi::Void %}
    {%- endmatch %}
    {%- endif %}
    {%- endfor %}
```

The shared `uniffi.Scaffolding` object carries the same shape and its initializer loads the library
([`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt:22-37`][shared-tag-ref],
[`main` copy][shared-main-ref]):

```kotlin
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt:22-37
object Scaffolding {
    init {
        System.loadLibrary("{{ cdylib }}")
        Scaffolding.ffiBufferCheckSupport()
    }

    @JvmStatic external fun ffiBufferCheckSupport()
    @JvmStatic external fun ffiBufferAlloc(capacity: kotlin.Int): java.nio.ByteBuffer
    @JvmStatic external fun ffiBufferFree(buf: java.nio.ByteBuffer)
    @JvmStatic external fun ffiBufferReadString(buf: java.nio.ByteBuffer, offset: kotlin.Int): kotlin.String
    @JvmStatic external fun ffiBufferWriteString(buf: java.nio.ByteBuffer, offset: kotlin.Int, value: kotlin.String)
    @JvmStatic external fun ffiBufferReadBytes(buf: java.nio.ByteBuffer, offset: kotlin.Int): kotlin.ByteArray
    @JvmStatic external fun ffiBufferWriteBytes(buf: java.nio.ByteBuffer, offset: kotlin.Int, value: kotlin.ByteArray)
    @JvmStatic external fun ffiBufferReadBuffer(buf: java.nio.ByteBuffer, offset: kotlin.Int): java.nio.ByteBuffer
    @JvmStatic external fun ffiBufferWriteBuffer(buf: java.nio.ByteBuffer, offset: kotlin.Int, value: java.nio.ByteBuffer)
    @JvmStatic external fun uniffiKotlinFutureComplete(kotlinFuture: kotlin.Long, resultCode: kotlin.Int)
```

Rust exports each JNI entry under the symbol built from that package,
class and method name
([`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_method.rs:1-8`][jni-method-tag-ref],
[`main` copy][jni-method-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_method.rs:1-8
{%- if !callable.is_async %}
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_{{ package.jni_symbol_name() }}_uniffi_Scaffolding_{{ jni_method_name }}(
    uniffi_env: *mut uniffi_jni::JNIEnv,
    _: *mut uniffi_jni::jclass,
    {%- for ffi_arg in callable.ffi_arguments_including_receiver() %}
    {{ ffi_arg.name_rs() }}: {{ ffi_arg.ty.type_rs() }},
    {%- endfor %}
```

When R8 renames the class or method,
the JVM no longer finds the `Java_...` symbol,
which matches the prototype's `UnsatisfiedLinkError: 'void a.d.a()'`.

### Rust looks up generated lift functions by class name and descriptor

The generated Rust scaffolding records each Kotlin lift function with
`CachedStaticMethod::new` and the class path `<package>/uniffi/UniffiKt`
([`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/lift_lower.rs:1-6`][lift-lower-tag-ref],
[`main` copy][lift-lower-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/scaffolding/templates/lift_lower.rs:1-6
{%- for type_node in package.lift_kt_from_rust_types() %}
static {{ package.lift_kt_from_rust_var(type_node) }}: uniffi_jni::CachedStaticMethod = uniffi_jni::CachedStaticMethod::new(
    c"{{ package.jni_path() }}/uniffi/UniffiKt",
    c"{{ type_node.lift_fn_kt() }}",
    c"{{ type_node.lift_fn_jni_signature() }}",
);
```

At run time the cache resolves that class with JNI `FindClass` and panics when it is missing
([`uniffi-bindgen-kotlin-jni/runtime/src/caching.rs:337-344`][caching-tag-ref],
[`main` copy][caching-main-ref]):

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

Kotlin code never calls those top-level lift functions,
so a shrinker removes or renames the generated `UniffiKt` class or its static methods.
That matches the prototype's `natives only` arm:
keeping the `native` methods left the lift functions unkept,
and the first search panicked at `caching.rs:343`.

## Verification

- Version under test:
  `uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime` 0.33.0.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  with no keep rules the first call failed with `UnsatisfiedLinkError`;
  with only `native` methods kept,
  the first search panicked with `Class not found: dev/monochromatic/musicplayer/search/uniffi/UniffiKt`;
  with the keep rules in Verified workarounds it ran and answers matched hand JNI row for row.
  The prototype used ProGuard 7.10.0 because R8 could not be downloaded in its sandbox.
- What this round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`;
  not reproduced this round.
  No ProGuard,
  R8,
  Gradle or APK run was made.

### Working patterns

- The keep rules in Verified workarounds let the prototype's ProGuard-minified build run.
- Keeping the configured package's generated names through `proguard-rules.pro` is the
  project's settled answer for this repository.

### Failing patterns

- No keep rules at all:
  `UnsatisfiedLinkError` at the first native call.
- Only keeping `native` methods:
  Rust's `FindClass` lookup of `UniffiKt` fails and panics.
- A debug build does not show the problem because it does not apply R8.

## Verified workarounds

### Add keep rules to the app's `proguard-rules.pro`

The project's settled answer is that these rules go in the app's
`package/music-player/android-app/app/proguard-rules.pro`.
The prototype used this rule set on 2026-12-20 with ProGuard 7.10.0 standing in for R8
and not with R8:

```text
# UniFFI JNI backend: the JVM binds `external fun`s by their mangled names,
# and the Rust scaffolding calls the generated lift functions by class, name and descriptor.
-keepclasseswithmembernames,includedescriptorclasses class uniffi.**, dev.monochromatic.musicplayer.search.** { native <methods>; }
-keep class uniffi.UniffiKt { public static *; }
-keep class dev.monochromatic.musicplayer.search.uniffi.UniffiKt { public static *; }
-keepnames class dev.monochromatic.musicplayer.search.** { *; }
-keepnames class uniffi.** { *; }
```

With these rules the prototype's `keep` arm finished the append and search and reported
`UniFFI and hand answers match row for row (500 rows for "lind")`.
Tradeoff:
the rules retain generated classes and members and their names from shrinking or renaming
and prevent R8 from stripping them as unused,
which grows the release build compared with an unrestricted shrink;
the rules name `dev.monochromatic.musicplayer.search`,
so a generated package rename needs the rules updated.
R8 itself has not yet been tested;
the prototype used ProGuard 7.10.0 as a stand-in.

### Wait for upstream to ship consumer rules

UniFFI could ship consumer rules if it packaged an Android library,
but the JNI generator writes source files only at `v0.33.0` and at `main`.
A fork change is not needed for Search.
No upstream change is proposed.

## What does not work

- Keeping only the `native` methods:
  the Rust side still resolves `UniffiKt` and its lift functions by class name and descriptor,
  and the prototype's `natives only` arm panicked with `Class not found`.
- Relying on a debug build:
  `isMinifyEnabled = true` applies only to the release build,
  so a debug run cannot show the missing rules.
- Expecting the libraries to ship their own consumer rules:
  the JNI generator produces Kotlin source files,
  not an Android archive with consumer rules,
  and searches of the UniFFI tree at `v0.33.0` and `main` found no ProGuard or R8 rule file.
- Testing only with the app's existing `proguard-rules.pro` entries:
  those cover `NativeBridge` and `HeadingMetrics`,
  not the generated UniFFI classes.

## Upstream filing decision

No upstream filing is proposed.
The generator emits Kotlin source rather than a packaged Android library,
so the app's build owns its shrinker configuration;
this is an integration gap with a verified app-side workaround,
not a missing runtime feature of the generator.
No matching issue or pull request was found in the tracker searches for these terms;
the search results are in the round's `keep/` evidence.
The `.out-of-scope/` directory has no entry for UniFFI or binding generators.

- Is it really upstream's fault?
  Partly;
  the generator's naming scheme relies on class and method names that a shrinker changes,
  but it does not ship an Android artifact where consumer rules would belong.
- Can upstream fix it?
  It could emit a consumer-rules file or document the rules in its own output.
- Are they supporting this use case?
  The generator targets Kotlin on Android but its README describes source-file output only.
- Would the repository welcome our contribution?
  Not assessed;
  no contribution is proposed.
- Will they likely fix it?
  No signal found in the source or tracker;
  no rule file is present at `main`.
- Have we prototyped a minimal fix?
  The workaround is in the consuming app's rule file and was tested by the prototype with ProGuard 7.10.0,
  not with R8.

No draft issue is prepared;
nothing is fileable as-is.

[bindings-mod-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L69-L77
[bindings-mod-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L69-L77
[package-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Package.kt#L33-L48
[package-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Package.kt#L33-L48
[shared-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L37
[shared-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L37
[jni-method-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_method.rs#L1-L8
[jni-method-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/jni_method.rs#L1-L8
[lift-lower-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/lift_lower.rs#L1-L6
[lift-lower-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/lift_lower.rs#L1-L6
[caching-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L337-L344
[caching-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/runtime/src/caching.rs#L337-L344
