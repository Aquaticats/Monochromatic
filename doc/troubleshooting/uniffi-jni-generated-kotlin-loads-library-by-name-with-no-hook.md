# UniFFI JNI Kotlin backend 0.33.0 loads the native library by name in generated code and offers no loader hook

Status:
unapproved and non-final.
Written on 2026-12-20 by the round that recorded the shared Search prototype's UniFFI JNI findings,
updated on 2026-12-20T14:54:23-05:00 by the step 5 round that built the Gradle generator task
and confirmed the break in a Robolectric host test,
and updated on 2026-12-20T16:49:24-05:00 by the resumed step 5 round that made the fork commit
and pinned the catalog to it.
No reviewer has checked it and the owner has not accepted it.
The prototype observation came from a prototype outside this repository on 2026-12-20,
in a cloud sandbox with OpenJDK 21 on a host JVM and no Android device.
The opening round read UniFFI's source at tag `v0.33.0` (commit `39baae76c21fc47603f890d702072254592f7dd8`)
and at the head of `main` (commit `b413da26ec0966111c2634413b450719f5c2cf9b`),
and searched the project's open and closed issues and pull requests.
The step 5 round re-read the same template and config on `main` at `b413da26ec0966111c2634413b450719f5c2cf9b`
and the installed 0.33.0 source,
and reran the issue and pull-request searches.
Codex checked the failure independently with the [standalone reproduction][repro] on 2026-12-20.
The owner approved [pull request 3130][upstream-pr],
which Codex opened on 2026-12-20T19:31:33-05:00.
[The maintainer merged it][loader-merge] into `mozilla:main` on 2026-12-21T12:37:46-05:00.
The [development manual][next-manual] now documents the option.
The [published generator][published-jni] was still at 0.33.0 on 2026-12-21.

## What holds on 2026-12-27

The fork's only commit was the `loader_function` setting,
merged upstream as `2e66b4d8e031` in [pull request 3130][loader-merge] on 2026-12-21.
The repository no longer uses a fork.
`rust-catalog.toml` pins these three UniFFI entries:
`uniffi`,
`uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime`.
They point at `https://github.com/mozilla/uniffi-rs`,
at the newest main revision recorded in `rust-catalog.toml`.
`package/music-player/search-core/uniffi.toml` keeps its `loader_function` setting unchanged,
because the setting has the same name upstream.
No release contains the setting yet,
so the three catalog entries stay on one git revision until 0.34 or a later release has it.
How that revision is kept current was checked on 2026-12-27:
`branch = "main"` is refused by the catalog parser (`package/dependency-catalog/core-native/src/catalog_entry.rs`
has a `branch` remedy and accepts only `git`,
`package`,
`rev` and `version`),
so the catalog carries a revision.
Cargo itself accepts `branch` and `cargo update` moves a branch lock entry to the new head,
and `cargo-shadow update` runs `cargo generate-lockfile`,
which resolves a branch entry to the newest head;
the release-age and trust checks read only `registry+` lock entries,
so a Git source is not judged by them.
Moving the revision therefore needs a small daily-update step that reads the newest `mozilla/uniffi-rs` main commit
and rewrites the three catalog revisions before the update runs.
The daily update commits and pushes before any build or test runs,
so GitHub push checks fail after a breaking commit already reached main;
nothing gates the Android tests before the push or reverts the commit.
`package/music-player/android-app/bin/uniffi-lock-agreement.unit.test.ts` fails when a lock file names a UniFFI crate
at a commit other than the one `rust-catalog.toml` pins.
On a phone `System.loadLibrary` loads the packaged library once,
so the app itself was never affected by the host test's multiple copies.
The Robolectric-only `loadPlayerLibrary()` now loads one copy per class loader too,
because the JVM links each native method into whichever loaded copy comes first by path,
and from 2026-12-23 each copy holds its own `UNIFFI_SCAFFOLDING` state set by `initialize()`.
On 2026-12-27 a rented machine ran `:app:testDebugUnitTest` at the revision `rust-catalog.toml` pins
with the one-copy loader:
2734 tests (including the new `PlayerLibraryLoadsOneCopyTest` and a temporary proof case) completed with 14 skipped,
and the only failure was the temporary proof case's own reflection helper;
every app test,
including the permanent copy guard,
passed.
A direct old-loader run that prints `Scaffolding not initialized` was not captured before the time limit;
the proof helper's reflection on the Robolectric class loader failed to find the native library map.
The history below records the fork and the checks made on 2026-12-20 and 2026-12-21.

## Symptom

The generated shared Kotlin file `uniffi/Uniffi.kt` contains an object `Scaffolding` whose
initializer calls `System.loadLibrary("<cdylib>")`.
The 0.33.0 generator offers no way to name a loader function,
skip the call,
or override it at run time.
On Android the app's `NativeBridge` has already loaded `musicplayer_native` through `loadPlayerLibrary()`;
in Robolectric tests each sandbox has its own class loader and the debug
`LoadPlayerLibrary.kt` loads a private copy with `System.load(...)`,
so a by-name load from the generated code would bypass that copy.
The prototype outside this repository saw the template and reasoned this would break the Robolectric tests;
it did not run the app's Gradle build because Google's Maven was unreachable in its sandbox.

The step 5 host test confirmed the break under Robolectric:

```text
java.lang.UnsatisfiedLinkError: no musicplayer_native in java.library.path: <host search path omitted>
	at java.base/java.lang.ClassLoader.loadLibrary(ClassLoader.java:2458)
	at java.base/java.lang.Runtime.loadLibrary0(Runtime.java:916)
	at java.base/java.lang.System.loadLibrary(System.java:2064)
	at uniffi.Scaffolding.<clinit>(Uniffi.kt:431)
	at dev.monochromatic.musicplayer.search.uniffi.Scaffolding.<clinit>(Uniffi.kt:848)
	at dev.monochromatic.musicplayer.search.SharedSearchIndex.<init>(Uniffi.kt:188)
```

The test calls `loadPlayerLibrary()` first,
so the host library's private copy is already loaded;
the generated `uniffi.Scaffolding` initializer then tries its own by-name load and fails.

With the [fork commit][fork-commit] and the `loader_function` setting described in "Verified workarounds",
the generated Kotlin calls `dev.monochromatic.musicplayer.loadPlayerLibrary()` instead,
and `SharedSearchBindingsHostTest` passes.

## Root cause

This section describes 0.33.0 and the `main` snapshot at `b413da26` checked on 2026-12-20.
[The merged initializer][merged-initializer] now calls the configured loader when present.

### The sandbox and the private copy

[Robolectric 4.18.1's sandbox][sandbox-code] loads test classes through its own loader.
The application chooses to load a private copy in each sandbox.
The [test][app-test] loads that copy before constructing the index.
The [application loader][app-loader] calls `System.load(copy.absolutePath)`.

```java
// sandbox/src/main/java/org/robolectric/internal/bytecode/Sandbox.java:46
return (Class<T>) sandboxClassLoader.loadClass(clazz.getName());
```

### The shared Kotlin template hard-codes `System.loadLibrary`

At `v0.33.0` and at `main`,
the `ffi/Shared.kt` template writes the library name into `System.loadLibrary` inside the `Scaffolding` initializer
([`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt:22-26`][shared-tag-ref],
[`main` copy][shared-main-ref]):

```kotlin
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt:22-26
object Scaffolding {
    init {
        System.loadLibrary("{{ cdylib }}")
        Scaffolding.ffiBufferCheckSupport()
    }
```

The `cdylib` template value is `root.cdylib_name()?` passed by `render_uniffi_package`
([`uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:59-67`][bindings-mod-tag-ref],
[`main` copy][bindings-mod-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:59-67
pub fn render_uniffi_package(root: &Root, out_dir: &Utf8Path) -> Result<()> {
    render(
        &out_dir.join("uniffi"),
        UniffiShared {
            cdylib: root.cdylib_name()?,
            root,
        },
    )
}
```

`Root::cdylib_name` resolves that string from per-package `config.cdylib_name` values,
or from the input cdylib name when the config leaves it unset
([`uniffi-bindgen-kotlin-jni/src/pipeline/root.rs:52-66`][root-tag-ref],
[`main` copy][root-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/pipeline/root.rs:52-66
    pub fn cdylib_name(&self) -> Result<String> {
        let config_names: IndexSet<_> = self
            .packages
            .iter()
            .filter_map(|p| p.config.cdylib_name.as_deref())
            .collect();
        Ok(match config_names.len() {
            0 => match &self.cdylib {
                Some(name) => name.to_string(),
                None => bail!("Unknown cdylib name.  Use `src:[crate_name]` to generate bindings or set it in a `uniffi.toml` config"),
            }
            1 => config_names.into_iter().next().unwrap().to_string(),
            _ => bail!("Conflicting cdylib names in `uniffi.toml` files: {:?}", Vec::from_iter(config_names)),
        })
    }
```

### The configuration keys name no loader function

The generator's `Config` has `cdylib_name` and the other keys listed at `v0.33.0` and `main`
([`uniffi-bindgen-kotlin-jni/src/config.rs:12-34`][config-tag-ref],
[`main` copy][config-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/config.rs:12-34
pub struct Config {
    pub(super) package_name: Option<String>,
    pub(super) cdylib_name: Option<String>,
    pub generate_immutable_records: Option<bool>,
    #[serde(default)]
    pub mutable_records: IndexSet<String>,
    #[serde(default)]
    pub omit_checksums: bool,
    #[serde(default)]
    pub custom_types: IndexMap<String, CustomTypeConfig>,
    #[serde(default)]
    pub android: bool,
    #[serde(default)]
    pub android_cleaner: Option<bool>,
    #[serde(default)]
    pub kotlin_target_version: Option<String>,
    #[serde(default)]
    pub java_8_compatible: bool,
    #[serde(default)]
    pub(super) exclude: Vec<String>,
    // Note: we ignore `external_packages`.  We don't need it since we process all packages at once
    // and know all the names.
}
```

`cdylib_name` can only change the string passed to `System.loadLibrary`;
it does not name a loader function or suppress the call.
The template reads no other key for loading.

### The classic Kotlin backend's override has no JNI counterpart

The classic Kotlin/JNA generator has a `findLibraryName` function that reads the runtime property
`uniffi.component.<name>.libraryOverride`
([`uniffi_bindgen/src/bindings/kotlin/templates/NamespaceLibraryTemplate.kt:1-8`][classic-tag-ref],
[`main` copy][classic-main-ref]):

```kotlin
// Verify: v0.33.0+main uniffi_bindgen/src/bindings/kotlin/templates/NamespaceLibraryTemplate.kt:1-8
@Synchronized
private fun findLibraryName(componentName: String): String {
    val libOverride = System.getProperty("uniffi.component.$componentName.libraryOverride")
    if (libOverride != null) {
        return libOverride
    }
    return "{{ config.cdylib_name() }}"
}
```

The JNI backend's `Shared.kt` has no such property and no `System.getProperty` lookup.
A search of `uniffi-bindgen-kotlin-jni` at `v0.33.0` and at `main` finds `loadLibrary`
only in the `Shared.kt` template line quoted in Root cause.

### Tracker search before filing

The prototype outside this repository named the template,
the opening round searched `mozilla/uniffi-rs` issues and pull requests open and closed,
and the step 5 round reran those searches.
The queries covered `loadLibrary`,
`load library`,
`loader`,
`cdylib_name`,
`System.load`,
`library name`,
`loader function`,
`loadLibrary override`,
`jni loadLibrary` and `uniffi-bindgen-kotlin-jni`.
The search results are in the round's `keep/` evidence.

Existing answers concern the classic Kotlin/JNA backend or the static library name:

- [Issue #1412, comment 1326599081][issue-1412] says `cdylib_name` controls the library name
  and `libOverride` overrides the name at run time.
- [Issue #1533, comment 1537568930][issue-1533] says to set `cdylib_name` in `uniffi.toml`
  to change the generated library name.
- [Issue #343, comment 851820350][issue-343] says PR #389 added `cdylib_name`,
  "This doesn't help with using a dynamically-loaded library name,
  but it's a start in that direction."
  [Its later comment][issue-343-status] says the maintainers were "relatively happy with the status-quo".
- [PR #222][pr-222] added the classic Kotlin/JNA `libraryOverride` property.

The pre-filing search found no JNI loader hook.
[Pull request 3130][upstream-pr] added one.

## Verification

### Plain JVM reproduction on 2026-12-20T19:06:16-05:00

The owner asked,
"We don't really have enough evidence yet,
right?
Where is the re-pro repo and so on?"
The original draft gave maintainers no standalone example.
Codex created [the reproduction][repro] privately on 2026-12-20,
then made it public that day after reviewing the files,
commit message and noreply identity and checking both runs.
The [standing permission][repro-permission] covers reproduction repositories.
Filing a pull request remains a separate decision.

Run the README's Linux commands in a disposable checkout.
The example builds a Rust greeting and generates Kotlin from the published 0.33.0 crates.
It calls the same function in separate JVMs.
The workflow checks the Kotlin compiler archive against its SHA-256 digest,
builds with Cargo's locked checksums and compares the private copy byte for byte.
The fork check regenerates Kotlin with the loader setting.
The Kotlin driver and native library stay the same.
This isolates the loading behavior without recreating Robolectric's multiple class loaders.

Codex checked the local run on OpenJDK 27.0.1.1 and the jobs and logs of
[the push][push-run] and [the manual run][manual-run] on Temurin 25.0.5.1 with Kotlin 2.5.0.
Both clean runners used Rust 1.100.1.
In each run the compiler check,
build,
ordinary load and fork loader passed.
Only the final call with the original generated bindings failed.
The normal and fork calls printed `hello from Rust`.
The final call printed the following lines in order,
with intermediate JVM frames omitted.

```text
# Main.kt and target/generated/uniffi/Uniffi.kt in the reproduction
System.load succeeded
Exception in thread "main" java.lang.UnsatisfiedLinkError: no greeting_native in java.library.path: target/empty
at uniffi.Scaffolding.<clinit>(Uniffi.kt:375)
```

The loader may be called after an application preload.
The reproduction uses the same absolute path for both calls.

### Android application and generator tests

- Version under test:
  `uniffi-bindgen-kotlin-jni` 0.33.0 and the head of `main`.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  the generated `Shared.kt` calls `System.loadLibrary` by name and the generator has no configuration key for a loader;
  the prototype did not test the app's Gradle build or Robolectric.
- What the opening round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`
  and from the tracker searches described in Root cause;
  not reproduced in that round.
  No Kotlin compilation,
  Robolectric run or Android build was made.
- What the step 5 round observed before the fork fix:
  the Gradle task `:app:generateUniffiKotlin` generated three Kotlin files from
  `src:musicplayer-native` with `search-core/uniffi.toml`'s settings,
  and `:app:compileDebugKotlin` and `:app:assembleDebug` compiled them.
  The generated shared file `uniffi/Uniffi.kt` contained one
  `System.loadLibrary("musicplayer_native")` call at line 431.
  The host test
  `package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/search/SharedSearchBindingsHostTest.kt`
  runs under `RobolectricTestRunner`,
  calls `loadPlayerLibrary()`,
  constructs `SharedSearchIndex`,
  appends generated display paths and searches a generated name.
  Running it with
  `./gradlew :app:testDebugUnitTest --tests "dev.monochromatic.musicplayer.search.SharedSearchBindingsHostTest" --no-daemon --console=plain`
  from `package/music-player/android-app` failed at line 136 with the `UnsatisfiedLinkError` quoted under Symptom.
- What the resumed step 5 round ran and observed after the fork fix:
  on branch `feat/kotlin-jni-loader-function` in `Aquaticat/uniffi-rs`,
  the fork commit [`5e58bb004`][fork-commit] passed its four unit tests with
  `/home/user/Monochromatic/.cache/chromapm-bin/cargo test --locked -p uniffi-bindgen-kotlin-jni --lib`.
  `search-core/uniffi.toml` sets `loader_function = "dev.monochromatic.musicplayer.loadPlayerLibrary"`,
  so the generated `uniffi/Uniffi.kt:431` calls `dev.monochromatic.musicplayer.loadPlayerLibrary()`,
  and `SharedSearchBindingsHostTest` passes.
  The catalog's three UniFFI entries then pinned
  `https://github.com/Aquaticat/uniffi-rs` at rev `5e58bb004d0b8bf822142bc5d42d85568d8e268d`.
  Note 2026-12-27:
  they now point at `https://github.com/mozilla/uniffi-rs`,
  at the revision `rust-catalog.toml` records.
  `file-enforcer` wrote their `[workspace.dependencies]` tables and `cargo-shadow install`
  regenerated `Cargo.lock` in `search-core`,
  `android-app/rust` and `uniffi-bindgen`.
  The install reported no trust-policy refusal and no `trustPolicyExclude` entry was added.

### Working patterns

- With `loader_function = "dev.monochromatic.musicplayer.loadPlayerLibrary"` in
  `package/music-player/search-core/uniffi.toml`,
  the generated `Scaffolding` initializer calls `dev.monochromatic.musicplayer.loadPlayerLibrary()`.
  That function is in the app's debug and release source sets
  ([`package/music-player/android-app/app/src/debug/kotlin/dev/monochromatic/musicplayer/LoadPlayerLibrary.kt:10-24`][load-player-library-debug]):
  on Android and release it calls `System.loadLibrary("musicplayer_native")`,
  and in debug host tests it loads the sandbox's private copy with `System.load(copy.absolutePath)`.
- On a host JVM,
  the debug `loadPlayerLibrary()` loads a private copy with `System.load(copy.absolutePath)`
  when the `musicplayer.test.headingLibrary` property is set;
  without `loader_function`,
  the generated by-name load did not see that copy;
  it searched `java.library.path` instead.
  With the setting,
  `SharedSearchBindingsHostTest` passes under Robolectric.
- On a device,
  `uniffi.toml`'s setting makes the generated code use the app's loader,
  whose Android branch is `System.loadLibrary("musicplayer_native")`;
  this round did not run it on a device.
- On the host JVM test classpath,
  `java.library.path` lists the JDK library directories and the app's `src/testDebug/jniLibs`
  and `src/test/jniLibs` directories,
  not `app/build/heading-host/debug` where the Gradle task writes the host library.

### Failing patterns

- Without `loader_function`,
  a Robolectric sandbox loading the debug private copy through
  `loadPlayerLibrary()` and then running generated Kotlin whose `Scaffolding` initializer calls
  `System.loadLibrary("musicplayer_native")`:
  confirmed by `SharedSearchBindingsHostTest` on 2026-12-20 with the `UnsatisfiedLinkError`,
  quoted under Symptom.
- Naming `cdylib_name` differently does not provide a hook;
  it changes only the string passed to `System.loadLibrary`.

## Verified workarounds

### Library loading in the published generator

In 0.33.0,
`cdylib_name` changes only the name passed to `System.loadLibrary`.
The JNI generator does not use classic Kotlin/JNA's `libraryOverride` property.
[The merged option][next-manual] lets the application supply the loader itself.

### The project's settled answer: fix it in the UniFFI fork if a test confirms the break

The owner chose "Fix it in your UniFFI fork (Recommended)" on 2026-12-20
in the [owner answers for the shared Search work][owner-answers],
under "How the generated Kotlin loads the native library".
The chosen option says:

> one commit on a fork of `mozilla/uniffi-rs` under your account
> adds a `uniffi.toml` setting that names the loader function,
> also offered upstream;
> the catalog's three UniFFI entries become `git` plus `rev` pins until a release has it.

The decision was conditional on the break being confirmed at step 5:
a Robolectric run of the unmodified generated Kotlin came first,
and the confirmed break led to the fork fix.
The owner chose `Aquaticat` as the account that holds the fork on 2026-12-20
([the owner answers on the UniFFI fork][fork-answer]);
the fork is public and the owner reads any pull-request text before it is opened.

The fork commit [`5e58bb004`][fork-commit] was originally on `feat/kotlin-jni-loader-function`.
The [archive tag][loader-archive] preserves that history after the squash on 2026-12-21.
The pinned version changes these files in `uniffi-bindgen-kotlin-jni` at `v0.33.0`.

- [`src/config.rs`][fork-config] adds `loader_function: Option<String>` beside `cdylib_name`.
- [`src/pipeline/root.rs`][fork-root] resolves the loader across packages and refuses conflicting names.
- [`src/bindings/mod.rs`][udl-early] passes the loader to `UniffiShared` in `render_uniffi_package`.
- [`src/bindings/templates/ffi/Shared.kt`][fork-template] calls the loader when configured.
  Otherwise it calls `System.loadLibrary`.

The `config.rs` and `bindings/mod.rs` changes also add four unit tests covering the parsed setting,
its absent default,
the rendered call with the setting,
and the unchanged `System.loadLibrary` call without it.

The catalog's `uniffi`,
`uniffi-bindgen-kotlin-jni` and
`uniffi-bindgen-kotlin-jni-runtime` entries in `rust-catalog.toml` then carried one `git` and `rev`
pin to `https://github.com/Aquaticat/uniffi-rs` at commit `5e58bb004d0b8bf822142bc5d42d85568d8e268d`
(updated on 2026-12-27 to `https://github.com/mozilla/uniffi-rs`,
at the revision `rust-catalog.toml` records).
`file-enforcer` regenerated their `[workspace.dependencies]` tables,
and `cargo-shadow install` regenerated `Cargo.lock` in `search-core`,
`android-app/rust` and `uniffi-bindgen`.
The app's `uniffi.toml` sets `loader_function = "dev.monochromatic.musicplayer.loadPlayerLibrary"`,
and the generated Kotlin is not rewritten.

### The prototype's Gradle rewrite is not the project's path

The prototype outside this repository described a Gradle task that replaced the
`System.loadLibrary` line with a call to `loadPlayerLibrary()`,
failing the build if the line is not found once.
It never tested that task because the sandbox could not reach Google's Maven.
The project's owner rejected rewriting the generated line and chose the fork setting instead;
no record here proposes editing generated Kotlin.

## What does not work

- Setting `cdylib_name` to `musicplayer_native`:
  it makes the by-name load name the app's library,
  but it still calls `System.loadLibrary` and cannot choose the Robolectric private copy.
- Setting the classic `uniffi.component.<name>.libraryOverride` property:
  the JNI backend's `Shared.kt` does not read that property.
- Rewriting generated Kotlin in a Gradle task:
  the prototype's task was not tested,
  the owner chose the fork's `uniffi.toml` loader setting instead,
  and the step 5 task registers the generated Kotlin unchanged.
- Assuming the break on Robolectric still needed confirmation:
  the step 5 host test confirmed it on 2026-12-20 with the `UnsatisfiedLinkError` quoted under Symptom.

## Upstream filing decision

The owner selected "A.
Open this PR (Recommended)."
Codex opened [pull request 3130][upstream-pr] from `Aquaticat:feat/kotlin-jni-loader-function`.
The published title and body matched the approved text.
The comparison contained one commit and only the intended generator files.
Codex checked all 15 rendered links on the published page.
No separate issue or comment was posted.

The `.out-of-scope/` directory was checked;
it has no entry for UniFFI or binding generators.
The tracker searches for `loadLibrary`,
`load library`,
`loader`,
`cdylib_name`,
`System.load`,
`library name`,
`loader function`,
`loadLibrary override`,
`jni loadLibrary` and `uniffi-bindgen-kotlin-jni` found existing classic-backend library-name issues
([#1412][issue-1412],
[#1533][issue-1533],
[#343][issue-343]) and [PR #222][pr-222] for the classic JNA override,
but no JNI loader hook.
The issue and PR searches covered open and closed state;
their output is in the round's `keep/` evidence.

Walking the six constraints:

1.  **Is it really upstream's fault?**
    The JNI generator hard-codes `System.loadLibrary` and offers no hook;
    the step 5 host test confirmed that it breaks this app's Robolectric tests.
2.  **Can upstream fix it?**
    Yes;
    a configuration key that names a loader function is a small generator change,
    and the owner's fork plan is exactly that change.
3.  **Are they supporting this use case?**
    The generator targets Android and emits Kotlin source;
    a loader hook for host JVM tests is not documented.
4.  **Would the repository welcome our contribution?**
    The contribution guide welcomes outside help.
    The intake check found no ban on AI assistance.
    The draft discloses it.
5.  **Will they likely fix it?**
    No signal found;
    the existing library-name threads were closed as status quo for the classic backend,
    and no JNI loader thread exists.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    Yes;
    [`5e58bb004`][fork-commit] in `Aquaticat/uniffi-rs` changes the files listed in "Verified workarounds"
    and passes its four crate unit tests.
    Codex verified that the [patch](uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook.patch) applies
    with `git apply --check` at the recorded upstream head.

### Filing checks on 2026-12-20T19:19:39-05:00

Codex checked upstream at `b413da26ec0966111c2634413b450719f5c2cf9b`.
GitHub's release list was empty.
The tags and changelog identify 0.33.0 as the latest tag and the first with this experimental backend.
The reproduction tests that release.
The upstream head was checked by source and patch application.
The full multilingual upstream suite has not run.

The search of open and closed issues and pull requests used `loadLibrary`,
`loader_function`,
`cdylib_name`,
`UnsatisfiedLinkError`,
`jni loader`,
`Shared.kt` and `AI-generated`.
[Issue 343][issue-343-status] discussed redirecting a lookup and closed with the classic backend's existing behavior.
This request concerns a second load in the JNI backend.
[Issue 3116](uniffi-jni-findclass-from-rust-thread-misses-android-app-classes.md) concerns class lookup on native threads.
The open pull requests,
upstream branches and branch names in recently active forks sampled on the same day showed no competing loader change.
The search cannot see private work.

The checks of `README.md`,
`docs/contributing.md`,
`docs/policies`,
`.github` and `.circleci/config.yml` found CircleCI test jobs and a code owners file,
no contribution template,
no issue-first requirement,
no auto-close or trust-list workflow and no blocklist.
Recheck the live policies and tracker on the filing date.
The reproduction and fork tests support offering the change.
Filing is the account holder's decision.
A maintainer can judge the AI-assisted contribution as low effort,
with a public effect on the poster's reputation.

The owner requested a revision,
"You should follow the guidelines better.
For example,
Robolectric sandbox should be a link."
Codex added direct links and checked their targets in `agent-browser`.
The owner then approved the revised text for publication.

### Interface file without a library name on 2026-12-20T19:49:25-05:00

[The automated review][udl-comment] identified another input path.
The app uses Rust source input.
For a UniFFI Definition Language file,
[the loader][udl-source] supplies no library name.

```rust
// uniffi_bindgen/src/loader.rs:316-317 at v0.33.0
if self.is_udl(source_path) {
    None // We can't do this for UDL sources
```

The [initial fork change][udl-early] required a name before reaching the template.

```rust
// uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:63-64 in the first fork commit
cdylib: root.cdylib_name()?,
loader_function: root.loader_function()?,
```

Codex reproduced the error in a disposable Rust crate with `src/lib.rs`,
`src/greeting.udl` containing `namespace greeting { string hello(); };`
and a `uniffi.toml` containing only `loader_function = "demo.loadPrivateCopy"` under `[bindings.kotlin]`.
Running the project's generator with `bindings src/greeting.udl before` failed with `Unknown cdylib name`.
Adding `cdylib_name = "greeting"` beside the loader made the original fork emit `demo.loadPrivateCopy()`.
That workaround requires naming a library the custom loader does not use.

The [follow-up patch](uniffi-jni-generated-kotlin-loads-library-by-name-with-no-hook-udl.patch) moves name resolution
inside the template's default loading branch.
The new `custom_loader_works_without_a_cdylib_name` test failed before the change.
Afterwards `cargo nextest run --locked --package uniffi-bindgen-kotlin-jni --lib` passed all five tests.
The actual generator emitted the same shared Kotlin with and without a library name for the custom loader.
With only a name it emitted `System.loadLibrary("greeting")`.
With neither setting it still refused the missing name.
For `bindings src:musicplayer-native`,
a recursive file comparison against the pinned generator found identical output.
Formatting and Clippy passed for `uniffi-bindgen-kotlin-jni` with the upstream Rust 1.99.0 toolchain.
The local nightly Clippy had reported `clippy::large_unopt_stack_frames` in the unchanged Kotlin and Swift
template derives of `uniffi_bindgen`.
The successful check used matching Cargo,
rustc and Clippy binaries and a separate build directory.

The owner chose "A.
Push the follow-up (Recommended)."
Codex pushed the [loader change][udl-fix] and [regression test][udl-test] to the fork.
At 2026-12-20T19:52:32-05:00 GitHub reported the new commit as the head of [pull request 3130][upstream-pr].
CircleCI had started fresh checks and maintainer review remained open.
The music player still pins the original loader commit.
No review reply was posted.

[udl-fix]: https://github.com/Aquaticat/uniffi-rs/blob/1e1d1dcd681a10fb3a4cdc6e40e0166b571a20d1/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L30
[udl-test]: https://github.com/Aquaticat/uniffi-rs/blob/1e1d1dcd681a10fb3a4cdc6e40e0166b571a20d1/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L147-L155
[udl-comment]: https://github.com/mozilla/uniffi-rs/pull/3130#discussion_r4995864286
[udl-source]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_bindgen/src/loader.rs#L315-L323
[udl-early]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L59-L68

### Maintainer review and JVM checks on 2026-12-21T11:48:15-05:00

The owner asked,
"Maintainer responded to uniffi.
Do what we need."
[The review][loader-review] asked for [JNI-specific documentation][manual-request]
and [questioned the value of the template tests][test-question].
Codex pushed [the revision][loader-revision] to the existing pull request.
It adds [the Kotlin manual example][loader-manual] and [an unreleased entry][loader-changelog].
It removes the [template tests][template-removal] that constructed internal nodes and matched indentation,
as well as [the tests of parsing an optional field][config-removal].
The generator itself is unchanged from the interface file fix.
The standalone program exercises the loader outside UniFFI's test suite.
The pull request no longer adds an automated regression test to that suite.

Codex adapted the [Linux reproduction][linux-repro] with Kotlin 2.5.0,
OpenJDK 27.0.1.1 and Rust 1.99.0.
The 0.33.0 control returned `hello from Rust` by name.
With the private copy it printed `System.load succeeded`,
then failed with `UnsatisfiedLinkError: no greeting_native in java.library.path: target/empty`.

For the revised generator,
build the fork with `cargo build --locked --package uniffi-bindgen-kotlin-jni`.
From the reproduction root,
use that executable for `bindings src:greeting_native target/pr-default`.
Append `loader_function = "demo.loadPrivateCopy"` to the existing `[bindings.kotlin]` in `api/uniffi.toml`.
Repeat generation into `target/pr-crate`.
Compile each output with [the same Kotlin driver][loader-driver] and run the corresponding JVM command.
Codex used the Kotlin compiler from the Gradle cache and supplied the standard library on the classpath.
The native library and its private copy passed `cmp`.
The default output matched the release bindings byte for byte.
The only difference with the custom loader was the call in `uniffi/Uniffi.kt`.
Both returned `hello from Rust`.
The private run printed `System.load succeeded` twice,
once for the application and once for the generated initializer.

With the interface file fixture,
`bindings src/greeting.udl custom` emitted `demo.loadPrivateCopy()` with the manual's example alone.
Adding a library name gave identical output.
The name alone emitted `System.loadLibrary("greeting")` and omitting both settings failed with `Unknown cdylib name`.
The example belongs in a crate's `uniffi.toml`.
Passing that file as `--config` produced the generator's warning about an old-style override and ignored the setting.
Using `[defaults.bindings.kotlin]` in [a global configuration][global-config] reproduced the custom output.

Pi added a second exported crate to a disposable copy of the reproduction.
Codex checked the generated files and diagnostics.
Either crate could specify the loader alone.
Matching names generated one shared call,
and distinct names failed with `Conflicting loader functions`.
These checks cover generation for both crates together.
The JVM run used the original single API crate.
The [workspace configuration suggestion][workspace-note] was a side note.
This revision introduces no new configuration format.

Codex checked the rendered manual and changelog,
`cargo fmt --all --check` and `cargo clippy --locked --package uniffi-bindgen-kotlin-jni --all-targets -- -D warnings`.
The music player still pins the first fork commit.
The owner chose "A.
Post the reply (Recommended)."
and "A.
Request another review (Recommended)."
Codex posted [the approved reply][loader-reply] on 2026-12-21T11:53:13-05:00
and verified the published text and links on GitHub.
The owner authorized requesting another review after CI passes if the reviewer has not already reviewed this revision.

[loader-review]: https://github.com/mozilla/uniffi-rs/pull/3130#pullrequestreview-6443528445
[manual-request]: https://github.com/mozilla/uniffi-rs/pull/3130#discussion_r5003906309
[test-question]: https://github.com/mozilla/uniffi-rs/pull/3130#discussion_r5003885606
[workspace-note]: https://github.com/mozilla/uniffi-rs/pull/3130#discussion_r5003844772
[loader-revision]: https://github.com/Aquaticat/uniffi-rs/commit/03a54977cc38edf46f846d2f679588fb4e79d24a
[loader-manual]: https://github.com/Aquaticat/uniffi-rs/blob/03a54977cc38edf46f846d2f679588fb4e79d24a/docs/manual/src/kotlin/configuration.md#custom-library-loader
[loader-changelog]: https://github.com/Aquaticat/uniffi-rs/blob/03a54977cc38edf46f846d2f679588fb4e79d24a/CHANGELOG.md#unreleaseduniffiversion-backend-crates-unreleasedbackendversion---releasedate
[template-removal]: https://github.com/Aquaticat/uniffi-rs/commit/03a54977cc38edf46f846d2f679588fb4e79d24a#diff-feaa108298425563b5cecbc5593ace53fa1a044f8fd8a80e7fe1484319d2c6de
[config-removal]: https://github.com/Aquaticat/uniffi-rs/commit/03a54977cc38edf46f846d2f679588fb4e79d24a#diff-a54dec1766274b3f7f1fce2bac2fa2ab70503b82f36106de186344e7f521dce5
[linux-repro]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/blob/57b6208044ddf414ceefb8346876490c461f99d5/README.md#reproduce-on-linux
[loader-driver]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/blob/57b6208044ddf414ceefb8346876490c461f99d5/Main.kt#L6-L16
[global-config]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/docs/manual/src/configuration.md#global-configuration
[loader-reply]: https://github.com/mozilla/uniffi-rs/pull/3130#discussion_r5004801186

### Approval and squash on 2026-12-21T12:22:13-05:00

[The maintainer approved the revision][approved-review] and asked,
"Can you squash this all together into 1 commit?
I can merge after that."
The review arrived before CI finished,
so Codex did not send a second review request.
[Copilot suggested an in-tree test][loader-coverage] for the private copy.
Codex kept the end-to-end check in the reproduction given the maintainer's concern about the cost of adding it.

The owner chose "A.
Squash and preserve the old tip (Recommended)."
Codex replaced the pull request commits with [one commit][squashed-loader]
and saved the approved tip under [an archive tag on the fork][loader-archive] in the same atomic push.
The push required the branch to still point at the reviewed commit and the new tag to be absent.
`git diff --exit-code` found identical trees.
The patch from GitHub and the reviewed patch had the same `git patch-id --stable`.
GitHub reported one commit and kept the approval.

The [Music Player release][loader-app-pin] and [reproduction workflow][loader-repro-pin]
both depend on the first fork commit.
Codex checked its ancestry with `git merge-base --is-ancestor`.
After the push,
`cargo metadata --locked --format-version=1` in a copy of `package/music-player/android-app/uniffi-bindgen`
with an empty `CARGO_HOME` fetched that exact revision.
`cmp` confirmed the lockfile was unchanged.

Codex also built the result of `git merge-tree --write-tree` against UniFFI main at `62216d1e`.
Both the JVM cases returned `hello from Rust` and the interface file generated the custom call without a library name.
The squashed commit produced the same merge tree.
The [manual on that commit][squashed-manual] documents the setting.

[approved-review]: https://github.com/mozilla/uniffi-rs/pull/3130#pullrequestreview-6445163313
[loader-coverage]: https://github.com/mozilla/uniffi-rs/pull/3130#discussion_r5004798742
[squashed-loader]: https://github.com/mozilla/uniffi-rs/commit/bf933b7a10e601a8af4977f215d209c1916e12a4
[loader-archive]: https://github.com/Aquaticat/uniffi-rs/tree/archive/uniffi-pr-3130-before-squash
[loader-app-pin]: https://github.com/Aquaticats/Monochromatic/blob/c8bbdfd0d7e4bd229399701ceba62e8a0ff70706/rust-catalog.toml#L211-L213
[loader-repro-pin]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/blob/57b6208044ddf414ceefb8346876490c461f99d5/.github/workflows/reproduce.yml#L35-L41
[squashed-manual]: https://github.com/mozilla/uniffi-rs/blob/bf933b7a10e601a8af4977f215d209c1916e12a4/docs/manual/src/kotlin/configuration.md#custom-library-loader

### Upstream merge on 2026-12-21T12:37:46-05:00

`bendk` [merged the change][loader-merge] as [`2e66b4d8`][merged-loader] on top of `62216d1e`.
Codex checked that the entire upstream Git tree matched the tree built and tested with the JVM reproduction.
The [upstream manual][next-manual] shows the example under **Custom library loader**.
The [JNI initializer][merged-initializer] implements both paths.

```kotlin
// uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt:24-28
{%- if let Some(loader_function) = root.loader_function()? %}
{{ loader_function }}()
{%- else %}
System.loadLibrary("{{ root.cdylib_name()? }}")
{%- endif %}
```

At 2026-12-21T12:51:39-05:00,
Codex checked the registry for [`uniffi`][published-uniffi],
[the Kotlin JNI generator][published-jni] and [its runtime][published-jni-runtime].
All still listed 0.33.0 as their latest version.
`git tag --contains 2e66b4d8` found no tagged release with the change.
Keep the catalog entries together on the fork until a published release includes the setting.
Note 2026-12-27:
the catalog entries are now together on mozilla/uniffi-rs main at the revision `rust-catalog.toml` records;
keep them together on one git revision until 0.34 or a later published release includes the setting.

### Final checks on 2026-12-21T13:19:13-05:00

Codex checked the commit statuses with `gh api` and in the browser.
All [five checks on the squashed commit][squash-ci] and [six on the merged commit][merged-ci] passed.
Both ran Rust formatting,
documentation lint,
Clippy and the Rust and foreign language suites on the standard and minimum supported Rust versions.
The merged commit also deployed the website.
The merge event showed only the checks that had passed at merge time.

After verifying that `refs/pull/3130/head` still held the squashed commit
and the [archive tag][loader-archive] preserved the app's pin,
Codex removed the merged `feat/kotlin-jni-loader-function` branch from the fork.
With a fresh Cargo Git cache after deletion,
`cargo metadata --locked --format-version=1` again resolved `5e58bb004` for the music player's generator.
The lockfile still matched byte for byte.

[squash-ci]: https://api.github.com/repos/mozilla/uniffi-rs/commits/bf933b7a10e601a8af4977f215d209c1916e12a4/status
[merged-ci]: https://api.github.com/repos/mozilla/uniffi-rs/commits/2e66b4d8e031838acb67b9b3f0c60dab97d9055f/status
[loader-merge]: https://github.com/mozilla/uniffi-rs/pull/3130#event-40151262931
[merged-loader]: https://github.com/mozilla/uniffi-rs/commit/2e66b4d8e031838acb67b9b3f0c60dab97d9055f
[merged-initializer]: https://github.com/mozilla/uniffi-rs/blob/2e66b4d8e031838acb67b9b3f0c60dab97d9055f/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L30
[next-manual]: https://mozilla.github.io/uniffi-rs/next/kotlin/configuration.html#custom-library-loader
[published-uniffi]: https://crates.io/crates/uniffi/versions
[published-jni]: https://crates.io/crates/uniffi-bindgen-kotlin-jni/versions
[published-jni-runtime]: https://crates.io/crates/uniffi-bindgen-kotlin-jni-runtime/versions
[fork-config]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/config.rs#L12-L16
[fork-root]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/pipeline/root.rs#L68-L82
[fork-template]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L30

### Approved pull request text

~~~md
# kotlin-jni: allow a configured function to load the native library

Our [Robolectric test][test] runs in a [Robolectric sandbox][sandbox] with its own class loader. [Our application loader][app] gives it a private copy of the native library using `System.load(path)`. The [0.33.0 Kotlin JNI initializer][original] then calls `System.loadLibrary` by name. That second lookup fails when the copy is outside `java.library.path`.

[The discussion in #343][classic] concerned the classic Kotlin bindings. Here the application needs to control how the library is loaded. Set `bindings.kotlin.loader_function` in `uniffi.toml` to a fully qualified Kotlin function such as [`demo.loadPrivateCopy`][example]. The [JNI initializer][change] then calls it without arguments. Without the setting it keeps the existing by-name load.

The [standalone reproduction][repo] uses [a plain JVM][example]. Its [workflow][workflow] checks that the private copy is byte-identical. In [the first run][first] and [the second run][second], the ordinary load and the proposed loader both returned `hello from Rust`. Each run ends with the unmodified 0.33.0 bindings throwing `UnsatisfiedLinkError` after `System.load` succeeds.

The [configuration tests][settings], [template tests][render] and [Robolectric binding test][test] passed. I used AI coding assistants to prepare the change and reproduction.

[sandbox]: https://github.com/robolectric/robolectric/blob/5e21663ebd93d360805c8007d18242166efa525a/sandbox/src/main/java/org/robolectric/internal/bytecode/Sandbox.java#L21-L46
[app]: https://github.com/Aquaticats/Monochromatic/blob/b02e4010296199749bb0380624ca7dff8c66aad8/package/music-player/android-app/app/src/debug/kotlin/dev/monochromatic/musicplayer/LoadPlayerLibrary.kt#L10-L24
[test]: https://github.com/Aquaticats/Monochromatic/blob/ea36bc2183ec0e6f0261778b45b162e26b291acc/package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/search/SharedSearchBindingsHostTest.kt#L119-L136
[example]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/blob/57b6208044ddf414ceefb8346876490c461f99d5/Main.kt#L6-L16
[change]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L30
[classic]: https://github.com/mozilla/uniffi-rs/issues/343#issuecomment-2709230971
[original]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L26
[settings]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/config.rs#L145-L167
[render]: https://github.com/Aquaticat/uniffi-rs/blob/5e58bb004d0b8bf822142bc5d42d85568d8e268d/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L152-L168
[workflow]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/blob/57b6208044ddf414ceefb8346876490c461f99d5/.github/workflows/reproduce.yml#L20-L41
[repo]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction
[first]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/actions/runs/50698156824
[second]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/actions/runs/50698189944
~~~

[upstream-pr]: https://github.com/mozilla/uniffi-rs/pull/3130
[repro]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction
[push-run]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/actions/runs/50698156824
[manual-run]: https://github.com/Aquaticat/uniffi-jni-private-library-reproduction/actions/runs/50698189944
[repro-permission]: ../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md#public-reproduction-repositories
[sandbox-code]: https://github.com/robolectric/robolectric/blob/5e21663ebd93d360805c8007d18242166efa525a/sandbox/src/main/java/org/robolectric/internal/bytecode/Sandbox.java#L21-L46
[app-loader]: https://github.com/Aquaticats/Monochromatic/blob/b02e4010296199749bb0380624ca7dff8c66aad8/package/music-player/android-app/app/src/debug/kotlin/dev/monochromatic/musicplayer/LoadPlayerLibrary.kt#L10-L24
[app-test]: https://github.com/Aquaticats/Monochromatic/blob/ea36bc2183ec0e6f0261778b45b162e26b291acc/package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/search/SharedSearchBindingsHostTest.kt#L119-L136
[owner-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[fork-answer]: ../decision/owner-answers-of-2026-12-20-the-order-of-names-the-rail-matching-text-and-the-uniffi-fork.md#the-account-that-holds-the-uniffi-fork
[fork-commit]: https://github.com/Aquaticat/uniffi-rs/commit/5e58bb004d0b8bf822142bc5d42d85568d8e268d
[shared-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L26
[shared-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L26
[bindings-mod-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L59-L67
[bindings-mod-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L59-L67
[root-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/root.rs#L52-L66
[root-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/root.rs#L52-L66
[config-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/config.rs#L12-L34
[config-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/config.rs#L12-L34
[classic-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_bindgen/src/bindings/kotlin/templates/NamespaceLibraryTemplate.kt#L1-L8
[classic-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi_bindgen/src/bindings/kotlin/templates/NamespaceLibraryTemplate.kt#L1-L8
[load-player-library-debug]: ../../package/music-player/android-app/app/src/debug/kotlin/dev/monochromatic/musicplayer/LoadPlayerLibrary.kt#L10-L24
[issue-1412]: https://github.com/mozilla/uniffi-rs/issues/1412#issuecomment-1326599081
[issue-1533]: https://github.com/mozilla/uniffi-rs/issues/1533#issuecomment-1537568930
[issue-343]: https://github.com/mozilla/uniffi-rs/issues/343#issuecomment-851820350
[issue-343-status]: https://github.com/mozilla/uniffi-rs/issues/343#issuecomment-2709230971
[pr-222]: https://github.com/mozilla/uniffi-rs/pull/222
