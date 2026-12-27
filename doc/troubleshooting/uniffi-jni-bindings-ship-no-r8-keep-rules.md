# UniFFI JNI Kotlin backend 0.33.0 ships no R8 or ProGuard keep rules with its bindings

Status:
unapproved and non-final.
Written on 2026-12-20 by the round that recorded the shared Search prototype's UniFFI JNI findings;
extended on 2026-12-20T17:48:46-05:00 by the Step 6 Android round;
no reviewer has checked it and the owner has not accepted it.
The prototype observation came from a prototype outside this repository on 2026-12-20,
in a cloud sandbox with OpenJDK 21 on a host JVM and no Android device.
The prototype round read UniFFI's source at tag `v0.33.0` (commit `39baae76c21fc47603f890d702072254592f7dd8`)
and at the head of `main` (commit `b413da26ec0966111c2634413b450719f5c2cf9b`).
The prototype round ran no reproduction.
The Step 6 Android round built the app's release APK twice with R8 9.5.29,
without and with the keep rules,
and read both dex files with `dexdump` from build-tools 37.0.0.
Codex exercised the minified app on a private Fold emulator on 2026-12-20T19:18:06-05:00.
Codex verified the arm64 release on the Pixel 6 on 2026-12-20T20:22:33-05:00.

Note 2026-12-27:
`rust-catalog.toml` now pins `uniffi`,
`uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime`
to `https://github.com/mozilla/uniffi-rs` at commit `3c41e07ccb2e576b955ef0a3b5db4e652844b51c`.
The 2026-12-20 release APK described below was built with the then-pinned fork commit `5e58bb004d0b8bf822142bc5d42d85568d8e268d`.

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
and before the UniFFI rules `package/music-player/android-app/app/proguard-rules.pro` held rules for `NativeBridge`,
`HeadingMetrics` and `PeakCacheFileOpener` only.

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
- What the prototype round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`;
  not reproduced in the prototype round.
  No ProGuard,
  R8,
  Gradle or APK run was made in the prototype round.
- What the Step 6 Android round confirmed:
  On 2026-12-20T17:48:46-05:00,
  the command `pants --no-pantsd export-codegen //package/music-player/android-app:build.release`
  built the minified release APK with R8 9.5.29 (Android Gradle plugin 9.5.3).
  UniFFI was pinned to Aquaticat's fork of 0.33.0 at commit `5e58bb004d0b8bf822142bc5d42d85568d8e268d`.
  The generated Kotlin under `package/music-player/android-app/app/build/generated/uniffi/kotlin`
  declares packages `uniffi`,
  `dev.monochromatic.musicplayer.search`,
  and `dev.monochromatic.musicplayer.search.uniffi`,
  with `Scaffolding` objects in `uniffi` and `dev.monochromatic.musicplayer.search.uniffi`,
  and `UniffiKt` classes in `uniffi`,
  `dev.monochromatic.musicplayer.search`,
  and `dev.monochromatic.musicplayer.search.uniffi`.
  Extracting `classes.dex` from `app-arm64-v8a-release.apk` and running `dexdump` from build-tools 37.0.0 showed:
  without the UniFFI rules the dex held none of the generated classes or `native` methods;
  with the rules in the Verified workarounds section,
  the dex held all 34 generated classes and all 22 generated `native` methods,
  with every `native` method name unchanged.
  The rules as written in the plan used `-keepclasseswithmembernames` and `-keepnames`
  and allowed R8 to shrink unused members:
  in the same release build with no app callers,
  they kept 29 generated classes and only 11 of the 22 `native` methods,
  and removed `dev.monochromatic.musicplayer.search.UniffiKt` and the search `Scaffolding`
  `native` methods other than `objectCloneHandle21` and `objectFree21`.
  Changing those two keep options to `-keepclasseswithmembers` and `-keep`
  kept every generated class and every `native` method in the dex.

### Step 8 device check

The [integration run][integration] used the release APK on an x86_64 Fold emulator.
Search opened,
indexed 12 generated WAV files and returned both Kestrel tracks for `kestrel` in light and dark mode.
It also returned Émilie for `emilie`.
The app logged `search service uses the shared index` and answers with `known=12`.
These calls exercise the generated code in the shrunk application.
Both APKs passed the 16 KB archive and ELF alignment checks.

[integration]: ../planning/music-player-shared-search-on-uniffis-jni-backend.md#9-documentation-and-verification-on-2026-12-20t191806-0500

The [Pixel 6 comparison](../planning/music-player-shared-search-on-uniffis-jni-backend.md#8-verify-on-the-device)
ran the R8 release under an isolated app ID.
The shared index opened,
accepted 4,561 tracks and answered each test input.
The test checked the visible result rows and the no-results screen against the logcat sequence.
The packaged arm64 library matched the normal release build byte for byte.
The phone used 4 KB pages and both the APK and its library passed 16 KB alignment checks.

### Working patterns

- The keep rules in Verified workarounds let the prototype's ProGuard-minified build run.
- The keep rules in Verified workarounds let the app's R8-minified release build keep the
  generated classes and `native` methods with their names unchanged before app code calls them.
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
The Step 6 Android round added them there on 2026-12-20,
adjusted to the generated packages on `main`
(no package rename was needed) and verified with R8 9.5.29 in the app's release build:

```text
# UniFFI JNI backend: the JVM binds `external fun`s by their mangled names,
# and the Rust scaffolding calls the generated lift functions by class, name and descriptor.
# Keep each generated `Scaffolding` object and its `native` methods, plus classes in
# their descriptors, so R8 neither removes nor renames the `Java_...` bindings.
-keepclasseswithmembers,includedescriptorclasses class uniffi.**, dev.monochromatic.musicplayer.search.** { native <methods>; }

# Keep the shared `uniffi.UniffiKt` class and its public static functions, because Rust
# resolves `uniffi/uniffiContinuationResume` by class, name and descriptor.
-keep class uniffi.UniffiKt { public static *; }

# Keep the search package's `UniffiKt` class and its public static lift functions, because Rust
# resolves `dev/monochromatic/musicplayer/search/uniffi/UniffiKt.liftType20` and the other
# generated lifts by class, name and descriptor.
-keep class dev.monochromatic.musicplayer.search.uniffi.UniffiKt { public static *; }

# Keep the generated search classes, members and names so the bindings survive shrinking even
# before app code calls them, and Kotlin callers and JNI descriptors keep agreeing.
-keep class dev.monochromatic.musicplayer.search.** { *; }

# Keep the generated shared runtime classes, members and names that every UniFFI package uses,
# including scaffolding initialization and handle cleanup.
-keep class uniffi.** { *; }
```

The prototype's rule set on 2026-12-20 used ProGuard 7.10.0 standing in for R8 and not R8:
it used `-keepclasseswithmembernames` and `-keepnames`,
while the app now uses `-keepclasseswithmembers` and `-keep`.
R8 9.5.29 with the `-names` options removed generated members that had no app caller,
including `dev.monochromatic.musicplayer.search.UniffiKt` and the search `Scaffolding`
`native` methods other than `objectCloneHandle21` and `objectFree21`.
With the rules above,
the prototype's `keep` arm finished the append and search and reported
`UniFFI and hand answers match row for row (500 rows for "lind")`,
and the app's release dex kept every generated class and every `native` method name unchanged.
Tradeoff:
the rules retain generated classes and members and their names from shrinking or renaming
and keep them when no app code calls them yet,
which grows the release build compared with an unrestricted shrink;
the rules name `dev.monochromatic.musicplayer.search` and `uniffi`,
so a generated package rename needs the rules updated.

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
  those cover `NativeBridge`,
  `HeadingMetrics` and `PeakCacheFileOpener`,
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
  The workaround is in the consuming app's rule file and was tested by the prototype with ProGuard 7.10.0
  and by the Step 6 Android round with R8 9.5.29 in the app's release build.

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
