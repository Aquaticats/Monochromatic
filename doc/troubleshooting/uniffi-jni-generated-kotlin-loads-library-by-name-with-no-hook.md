# UniFFI JNI Kotlin backend 0.33.0 loads the native library by name in generated code and offers no loader hook

Status:
unapproved and non-final.
Written on 2026-12-20 by the round that recorded the shared Search prototype's UniFFI JNI findings,
and updated on 2026-12-20T14:54:23-05:00 by the step 5 round that built the Gradle generator task
and confirmed the break in a Robolectric host test.
No reviewer has checked it and the owner has not accepted it.
The prototype observation came from a prototype outside this repository on 2026-12-20,
in a cloud sandbox with OpenJDK 21 on a host JVM and no Android device.
The opening round read UniFFI's source at tag `v0.33.0` (commit `39baae76c21fc47603f890d702072254592f7dd8`)
and at the head of `main` (commit `b413da26ec0966111c2634413b450719f5c2cf9b`),
and searched the project's open and closed issues and pull requests.
The step 5 round re-read the same template and config on `main` at `b413da26ec0966111c2634413b450719f5c2cf9b`
and the installed 0.33.0 source,
and reran the issue and pull-request searches.
Open:
which GitHub account holds the chosen fork is an owner question;
the fork commit and any upstream filing wait for the owner's answer.

## Symptom

The generated shared Kotlin file `uniffi/Uniffi.kt` contains an object `Scaffolding` whose
initializer calls `System.loadLibrary("<cdylib>")`.
The generator offers no way to name a loader function,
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
java.lang.UnsatisfiedLinkError: no musicplayer_native in java.library.path: /usr/java/packages/lib:/usr/lib64:/lib64:/lib:/usr/lib:/home/user/Monochromatic/.claude/worktrees/pi-music-player-android-app-generates-the-shared-search-kotlin-in-gradle/package/music-player/android-app/app/src/testDebug/jniLibs:/home/user/Monochromatic/.claude/worktrees/pi-music-player-android-app-generates-the-shared-search-kotlin-in-gradle/package/music-player/android-app/app/src/test/jniLibs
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

## Root cause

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

### The tracker has no JNI loader hook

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

No open or closed issue or pull request offers a loader function for the JNI backend.

## Verification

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
- What the step 5 round ran and observed:
  the Gradle task `:app:generateUniffiKotlin` generated three Kotlin files from
  `src:musicplayer-native` with `search-core/uniffi.toml`'s settings,
  and `:app:compileDebugKotlin` and `:app:assembleDebug` compiled them.
  The generated shared file `uniffi/Uniffi.kt` contains one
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
  The test stays enabled so the suite names that failure until the fork setting exists.

### Working patterns

- On Android,
  the app's `NativeBridge` initializer calls `loadPlayerLibrary()`
  ([`package/music-player/android-app/app/src/debug/kotlin/dev/monochromatic/musicplayer/LoadPlayerLibrary.kt:10-24`][load-player-library-debug])
  before the generated `Scaffolding` initializer runs in the app;
  the by-name load then names the same packaged library `musicplayer_native`.
  The prototype's reading is that this is a no-op after the app's own load;
  this round did not run it on a device.
- On a host JVM,
  the debug `loadPlayerLibrary()` loads a private copy with `System.load(copy.absolutePath)`
  when the `musicplayer.test.headingLibrary` property is set;
  the generated by-name load does not see that copy and searches `java.library.path` instead.
- On the host JVM test classpath,
  `java.library.path` lists the JDK library directories and the app's `src/testDebug/jniLibs`
  and `src/test/jniLibs` directories,
  not `app/build/heading-host/debug` where the Gradle task writes the host library.

### Failing patterns

- A Robolectric sandbox loading the debug private copy through `loadPlayerLibrary()` and then
  running generated Kotlin whose `Scaffolding` initializer calls `System.loadLibrary("musicplayer_native")`:
  confirmed by `SharedSearchBindingsHostTest` on 2026-12-20 with the `UnsatisfiedLinkError`,
  quoted under Symptom.
- Naming `cdylib_name` differently does not provide a hook;
  it changes only the string passed to `System.loadLibrary`.

## Verified workarounds

### No upstream way to name the loader or suppress the load

`cdylib_name` changes the library name string only.
Classic Kotlin/JNA's `libraryOverride` property does not exist in the JNI generator.
At `v0.33.0` and at `main`,
the shared template always calls `System.loadLibrary`.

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
a Robolectric run of the unmodified generated Kotlin comes first,
and only a confirmed break leads to the fork fix.
The step 5 test confirmed the break on 2026-12-20.
The fork does not exist yet and no generated-code rewrite is proposed;
which GitHub account holds the fork is an owner question.

A minimal fork commit on `main` would change four files in `uniffi-bindgen-kotlin-jni`:

- `src/config.rs` adds a `#[serde(default)] loader_function: Option<String>` field to `Config`,
  beside `cdylib_name`
  ([`uniffi-bindgen-kotlin-jni/src/config.rs:12-34`][config-main-ref]).
- `src/pipeline/root.rs` adds a method that resolves the setting from the packages' configs
  and refuses conflicting names,
  beside `cdylib_name` ([`uniffi-bindgen-kotlin-jni/src/pipeline/root.rs:52-66`][root-main-ref]).
- `src/bindings/mod.rs` carries the setting in `UniffiShared`
  ([`uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:101-106`][bindings-mod-shared-main-ref])
  and fills it in `render_uniffi_package`
  ([`uniffi-bindgen-kotlin-jni/src/bindings/mod.rs:59-67`][bindings-mod-main-ref]).
- `src/bindings/templates/ffi/Shared.kt` calls that named loader instead of
  `System.loadLibrary("{{ cdylib }}")` when the setting is present
  ([`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt:22-26`][shared-main-ref]).

The fork commit was not written this round.
After a fork exists,
the catalog's `uniffi`,
`uniffi-bindgen-kotlin-jni` and
`uniffi-bindgen-kotlin-jni-runtime` entries in `rust-catalog.toml` move to one `git` and `rev`,
and `file-enforcer` regenerates their dependency tables.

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

No upstream filing is recommended at this time.
The project's owner chose a fork fix that is offered upstream,
and posting waits on the owner's answers about the fork account and the pull-request text.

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
    Not assessed;
    the owner's open question says the text of any pull request is seen before it is opened.
5.  **Will they likely fix it?**
    No signal found;
    the existing library-name threads were closed as status quo for the classic backend,
    and no JNI loader thread exists.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    No;
    the fork commit has not been written;
    the owner's fork-account question and this round's stop-at-break instruction leave it unbuilt.
    The four-file change it needs is described in the section on fixing the load in a UniFFI fork.

Readiness not run at this time:
the fork prototype and a filing workflow are open or unrun.
The Robolectric reproduction ran and failed as quoted under Symptom.
No upstream issue,
pull request or comment was posted.
The draft under the heading "Draft issue (do not file as-is)" is kept only for a future session and is not fileable as-is.

### Draft issue (do not file as-is)

~~~md
# kotlin-jni: generated Kotlin loads the native library by name with no loader hook

The `uniffi-bindgen-kotlin-jni` 0.33.0 `ffi/Shared.kt` template calls
`System.loadLibrary("{{ cdylib }}")` in `Scaffolding`'s initializer.
The configuration has `cdylib_name` for the library name but no key naming a loader
function or suppressing the load, and the JNI backend has no counterpart to classic
Kotlin/JNA's `uniffi.component.<name>.libraryOverride` property.

A host JVM test that loads a private copy with `System.load(path)` cannot intercept this
by-name load. This breaks class-loader-isolated test runners such as Robolectric when
the generated code is used unchanged. The local Robolectric reproduction is
`SharedSearchBindingsHostTest`, which fails at `uniffi.Scaffolding.<clinit>` with
`UnsatisfiedLinkError: no musicplayer_native in java.library.path`;
the source trace is `Shared.kt:22-26`, `config.rs:12-34`,
`root.rs:52-66` and classic `NamespaceLibraryTemplate.kt:1-8`.

Suggested fix: add a `uniffi.toml` setting that names a loader function (or a
Kotlin callback) the generated `Scaffolding` initializer calls instead of
`System.loadLibrary`. This was selected for the local fork and is offered upstream.
~~~

[owner-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[shared-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L26
[shared-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/Shared.kt#L22-L26
[bindings-mod-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L59-L67
[bindings-mod-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L59-L67
[bindings-mod-shared-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/mod.rs#L101-L106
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
