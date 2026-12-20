# UniFFI 0.33.0 JNI Kotlin bindings generated from Rust source carry no API checksum check

Status:
unapproved and non-final.
Written on 2026-12-20 by the round that recorded the shared Search prototype's UniFFI JNI findings,
and updated on 2026-12-20T14:54:23-05:00 by the step 5 round that generated the Kotlin in Gradle.
No reviewer has checked it and the owner has not accepted it.
The prototype outside this repository did not hit this item;
it came from the prototype's note about upstream issue #2932 and is recorded because later
stages of the music player's shared core may ship generated Kotlin separately from the library.
The opening round read UniFFI's source at tag `v0.33.0` (commit `39baae76c21fc47603f890d702072254592f7dd8`)
and at the head of `main` (commit `b413da26ec0966111c2634413b450719f5c2cf9b`).
No round has run a mismatched binding against a newer library.
Open:
upstream issue #2932 remains open;
the step 5 Gradle task `:app:generateUniffiKotlin` now generates Kotlin and the host library
from the same sources in the same build,
so it does not expect a stale pair.

## Symptom

A Kotlin binding generated from older Rust sources than the native library is not rejected at load by a checksum check.
The JNI backend generates from Rust source parsing and emits no API checksum check or interface
contract check at 0.33.0 or at `main`.
The music player's plan generates both the Kotlin and the library in the same Gradle build from the same sources,
so it does not expect a mismatch;
the gap matters if a stale generated file or library is ever paired by hand or by a split build.

## Root cause

### The source parser disables checksums

The parser README says at `v0.33.0`
([`uniffi_parse_rs/README.md:51`][parse-readme-tag-ref]):

```text
// Verify: v0.33.0 uniffi_parse_rs/README.md:51-51
* Checksum checks are currently disabled (https://github.com/mozilla/uniffi-rs/issues/2932)
```

At `main` the same line reads
([`uniffi_parse_rs/README.md:83`][parse-readme-main-ref]):

```text
// Verify: main uniffi_parse_rs/README.md:83-83
* Checksum checks are currently disabled (https://github.com/mozilla/uniffi-rs/issues/2932)
```

The parser builds function metadata with `checksum: None`
([`uniffi_parse_rs/src/functions.rs:70`][parse-functions-tag-ref],
[`main` copy][parse-functions-main-ref]):

```rust
// Verify: v0.33.0+main uniffi_parse_rs/src/functions.rs:70-70
            checksum: None,
```

It does the same for object methods
([`uniffi_parse_rs/src/objects.rs:132-134`][parse-objects-tag-ref],
[`main` copy][parse-objects-main-ref]):

```rust
// Verify: v0.33.0+main uniffi_parse_rs/src/objects.rs:132-134
            // Method checksums are not supported, we can implement an improved system by
            // checksumming the entire interface and having a single checksum
            checksum: None,
```

The second object-method site at [`objects.rs:196-198`][parse-objects2-tag-ref] and the trait method site at
[`traits.rs:181-183`][parse-traits-tag-ref] use the same comment and `checksum: None`.
[Issue #2932][issue-2932] is the open tracker item for supporting scaffolding generation from
`uniffi_parse_rs` and introducing a single interface checksum.

### The JNI generator reads no checksum key and emits no check

The JNI generator's config has an `omit_checksums` field
([`uniffi-bindgen-kotlin-jni/src/config.rs:18-19`][config-tag-ref],
[`main` copy][config-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/config.rs:18-19
    #[serde(default)]
    pub omit_checksums: bool,
```

A search of `uniffi-bindgen-kotlin-jni` at `v0.33.0` and at `main` for `checksum` and `contract`
finds only that config declaration.
No template or runtime reads `omit_checksums`,
and the generated Kotlin has no contract-version or checksum check to run at initialization.
The classic Kotlin/JNA generator does emit checksum checks
([`uniffi_bindgen/src/bindings/kotlin/templates/NamespaceLibraryTemplate.kt:123-132`][classic-tag-ref]);
the JNI generator does not share that template.

## Verification

- Version under test:
  `uniffi-bindgen-kotlin-jni` 0.33.0 and `uniffi_parse_rs` at the same revision.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  the prototype outside this repository did not hit this item;
  its notes point to the parser README and issue #2932.
- What the opening round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`;
  not reproduced in that round.
  No generated binding was loaded against a mismatched library.
- What the step 5 round ran and observed:
  the Gradle task `:app:generateUniffiKotlin` generated `uniffi/Uniffi.kt`,
  `dev/monochromatic/musicplayer/search/Uniffi.kt` and
  `dev/monochromatic/musicplayer/search/uniffi/Uniffi.kt` from `src:musicplayer-native`,
  and `:app:compileDebugKotlin` and `:app:assembleDebug` compiled them.
  An `rg --ignore-case 'checksum|contract'` search over the generated directory matched nothing.
  The host test failed at library load before any call could compare a binding with a library,
  so no stale-pair runtime check was run.

### Working patterns

- Generating the Kotlin and building the native library in the same Gradle build from the same sources,
  as the step 5 task `:app:generateUniffiKotlin` and `:app:buildHeadingHost` now do:
  the task's inputs are the Android Rust crate's `src`,
  `Cargo.toml`,
  `Cargo.lock` and `build.rs`
  and `search-core`'s `src`,
  `Cargo.toml` and `uniffi.toml`.
- Keeping the three UniFFI crates on one version or one fork revision,
  so the parser and generator do not disagree about metadata;
  source-derived from the package README and catalog plan.

### Failing patterns

- A Kotlin file generated from older Rust sources loaded with a newer native library:
  no checksum or contract check runs in the JNI bindings,
  so the mismatch is not rejected at load;
  source-derived and not run.
- Setting `omit_checksums = false` expecting a check:
  the config field is never read,
  so the setting changes no generated code.

## Verified workarounds

### Keep generation and the library build together

Generate the Kotlin in the same build that compiles the native library from the same sources,
and pin `uniffi`,
`uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime` to one revision.
Tradeoff:
this is a build-process guarantee,
not a runtime check;
a stale generated file or library copied in outside the build is not caught.

### Wait for upstream issue #2932

[Issue #2932][issue-2932] proposes a single interface checksum once scaffolding is generated from `uniffi_parse_rs`.
That change is neither in 0.33.0 nor on `main` at the commit read,
and no fork change was built for it.

## What does not work

- Setting `omit_checksums = false`:
  the JNI generator does not read the key and emits no checksum check.
- Expecting the classic Kotlin/JNA checksum check to apply:
  it lives in `uniffi_bindgen`'s JNA Kotlin templates,
  not in the JNI generator's templates or runtime.
- Relying on a host JVM smoke test to catch stale bindings:
  no check compares the binding and library interfaces at load,
  so the same build passes with or without a mismatch.

## Upstream filing decision

No new issue is proposed.
[Issue #2932][issue-2932] is open and already covers checksum support for source-parsed scaffolding.
The `.out-of-scope/` directory has no entry for UniFFI or binding generators.
A search of issue #2932's comments found none;
the JNI-specific observation that this backend already uses source-parsed scaffolding and has
no contract check either could be added as a comment in a future session.
No filing was made,
and the draft comment under the heading "Additive-comment draft (do not post as-is)" is not fileable as-is.

### Additive-comment draft (do not post as-is)

~~~md
A JNI-backend data point for this checksum work: `uniffi-bindgen-kotlin-jni` 0.33.0 already
generates its scaffolding from `uniffi_parse_rs`, and its generated Kotlin emits neither an API
checksum check nor an interface contract check. The generator has an unused
`bindings.kotlin.omit_checksums` config field (`config.rs:18-19`); a search of the crate at
v0.33.0 and main finds no other `checksum` or `contract` reference. The parser sets
`checksum: None` for functions and methods and its README points here. A single interface
checksum in the source-parsed metadata would let the JNI templates check both the binding and
library interfaces at initialization. No runtime reproduction was run for this comment.
~~~

[issue-2932]: https://github.com/mozilla/uniffi-rs/issues/2932
[parse-readme-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_parse_rs/README.md?plain=1#L51-L51
[parse-readme-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi_parse_rs/README.md?plain=1#L83-L83
[parse-functions-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_parse_rs/src/functions.rs#L70-L70
[parse-functions-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi_parse_rs/src/functions.rs#L70-L70
[parse-objects-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_parse_rs/src/objects.rs#L132-L134
[parse-objects-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi_parse_rs/src/objects.rs#L132-L134
[parse-objects2-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_parse_rs/src/objects.rs#L196-L198
[parse-traits-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_parse_rs/src/traits.rs#L181-L183
[config-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/config.rs#L18-L19
[config-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/config.rs#L18-L19
[classic-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi_bindgen/src/bindings/kotlin/templates/NamespaceLibraryTemplate.kt#L123-L132
