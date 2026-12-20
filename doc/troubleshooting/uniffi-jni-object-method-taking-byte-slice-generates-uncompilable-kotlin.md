# UniFFI JNI Kotlin backend 0.33.0 generates uncompilable Kotlin for an object method taking `&[u8]`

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
the fix is on `main` since 2026-12-17 and is in no released crate yet.

## Symptom

At `uniffi-bindgen-kotlin-jni` 0.33.0,
an object method taking `&[u8]` or `&mut [u8]` generates a Kotlin interface whose method takes
`java.nio.ByteBuffer` and a class override whose parameter is `kotlin.ByteArray`.
`kotlinc` rejects the generated file.

The prototype outside this repository observed the failure on 2026-12-20 in a cloud sandbox with
OpenJDK 21 on a host JVM and no Android device,
generating bindings for `appendUtf8Ref(expectedGeneration: ULong, bytes: &[u8], ends: &[u8])`:

```text
e: file:///home/claude/proto/kotlin-out/uniffi/search_core/Uniffi.kt:172:6 Class 'SharedSearchIndex' is not abstract and does not implement abstract member:
fun appendUtf8Ref(expectedGeneration: ULong, bytes: ByteBuffer, ends: ByteBuffer): Boolean
e: file:///home/claude/proto/kotlin-out/uniffi/search_core/Uniffi.kt:339:5 'appendUtf8Ref' overrides nothing. Potential signatures for overriding:
fun appendUtf8Ref(expectedGeneration: ULong, bytes: ByteBuffer, ends: ByteBuffer): Boolean
e: file:///home/claude/proto/kotlin-out/uniffi/search_core/Uniffi.kt:343:69 Argument type mismatch: actual type is 'ByteArray', but 'ByteBuffer' was expected.
e: file:///home/claude/proto/kotlin-out/uniffi/search_core/Uniffi.kt:344:69 Argument type mismatch: actual type is 'ByteArray', but 'ByteBuffer' was expected.
```

The minimal Rust surface reported by the prototype:

```rust
#[derive(uniffi::Object)]
pub struct Store;

#[uniffi::export]
impl Store {
    #[uniffi::constructor]
    pub fn new() -> std::sync::Arc<Self> {
        std::sync::Arc::new(Store)
    }

    pub fn put(&self, bytes: &[u8]) -> bool {
        !bytes.is_empty()
    }
}
```

The same failure shape applies to `&mut [u8]`:
both take the `Type::Bytes` reference branch described in Root cause.

## Root cause

### The reference-byte argument gets a custom `ByteBuffer` FFI form

At `v0.33.0`,
[`uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:240-262`][callables-tag-ref] sends
`Type::Bytes` with `PassBy::Ref` or `PassBy::MutRef` to `ArgumentFfi::Custom`:

```rust
// Verify: v0.33.0 uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:240-262
        (Type::Bytes, PassBy::Ref { .. }) | (Type::Bytes, PassBy::MutRef) => {
            // For this case we Lift java.nio.ByteBuffer directly into a `&[u8]` (or
            // `&mut [u8]` for `[ByMutRef]`) slice. Rust writes through the mutable
            // slice land directly in the direct buffer's backing store.
            //
            // This is only supported for Kotlin -> Rust calls.  For other calls use the normal
            // lift/lower functions, which will fail to compile if the user tries to use `&[u8]`
            // with them.
            let lift_fn_rs = if pass_by.is_mut_ref() {
                "uniffi_jni::lift_bytes_mut_ref"
            } else {
                "uniffi_jni::lift_bytes_ref"
            };
            ArgumentFfi::Custom {
                ffi_args: allocator.create_ffi_args(&[FfiType::ByteBuffer]),
                lower_fn_kt: "lowerBytesRef".into(),
                lift_fn_rs: lift_fn_rs.into(),
                lift_fn_kt: ty.lift_fn_kt(),
                lower_fn_rs: ty.lower_fn_rs(),
                // Unlike the non-ref case these input a `ByteBuffer` directly
                type_kt: "java.nio.ByteBuffer".into(),
            }
        }
```

The custom `type_kt` is `java.nio.ByteBuffer`,
while the plain type mapping keeps `Type::Bytes` as `kotlin.ByteArray`
([`uniffi-bindgen-kotlin-jni/src/pipeline/types.rs:158-161`][types-tag-ref]).

### The interface and the class use different helpers to spell the parameter

At `v0.33.0`,
`Interface.kt` declares each method through `arg_list_kt()`
([`uniffi-bindgen-kotlin-jni/src/bindings/templates/Interface.kt:1-4`][interface-tag-ref]):

```kotlin
// Verify: v0.33.0 uniffi-bindgen-kotlin-jni/src/bindings/templates/Interface.kt:1-4
public interface {{ int.name_kt() }} {
    {%- for meth in int.methods %}
    {% if meth.callable.is_async %}suspend {% endif %}fun {{ meth.callable.name_kt() }}({{ meth.callable.arg_list_kt() }}): {{ meth.callable.return_type_kt() }}
    {% endfor %}
```

`arg_list_kt()` asks `Argument::type_kt()`,
which returns the custom `ArgumentFfi::Custom { type_kt, .. }` value
([`uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:312-329`][callables-arg-tag-ref],
and `Argument::type_kt` at [`callables.rs:453-458`][callables-type-tag-ref]).
That is `java.nio.ByteBuffer`.

The class override at `v0.33.0` declares its parameter through `arg_list_no_defaults_kt()`
([`uniffi-bindgen-kotlin-jni/src/bindings/templates/Class.kt:205-210`][class-template-tag-ref]):

```kotlin
// Verify: v0.33.0 uniffi-bindgen-kotlin-jni/src/bindings/templates/Class.kt:205-210
    {% for meth in cls.methods -%}
    override public {% if meth.callable.is_async %}suspend {% endif %}fun {{ meth.callable.name_kt() }}({{ meth.callable.arg_list_no_defaults_kt() }}): {{ meth.callable.return_type_kt() }} {
        {%- let jni_method_name = meth.jni_method_name %}
        {%- let callable = meth.callable %}
        {% filter indent(4) %}{%- include "CallableBody.kt" %}{% endfilter %}
    }
```

At `v0.33.0`,
`arg_list_no_defaults_kt()` reads the plain `a.ty.type_kt` instead of `a.type_kt()`
([`uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:323-329`][callables-arg-tag-ref]):

```rust
// Verify: v0.33.0 uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:323-329
    pub fn arg_list_no_defaults_kt(&self) -> String {
        self.arguments
            .iter()
            .map(|a| format!("{}: {}", a.name_kt(), a.ty.type_kt))
            .collect::<Vec<_>>()
            .join(", ")
    }
```

For `&[u8]` and `&mut [u8]`,
`a.ty.type_kt` is `kotlin.ByteArray`,
so the interface says `ByteBuffer` and the override says `ByteArray`.
The class body passes that `ByteArray` parameter into `lowerBytesRef`,
which expects `ByteBuffer`,
producing the argument type mismatch lines in the prototype's log.

### `main` fixes the class parameter to use `Argument::type_kt()`

At `main`,
`arg_list_no_defaults_kt()` calls `a.type_kt()`
([`uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:392-398`][callables-arg-main-ref]):

```rust
// Verify: main uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs:392-398
    pub fn arg_list_no_defaults_kt(&self) -> String {
        self.arguments
            .iter()
            .map(|a| format!("{}: {}", a.name_kt(), a.type_kt()))
            .collect::<Vec<_>>()
            .join(", ")
    }
```

The change is commit [`9f5a6195`][fix-commit] on 2026-12-17,
merged as [PR #3119][pr-3119],
whose message says:
"`arg_list_no_defaults_kt`,
which declares a class's methods,
used the plain type of each argument,
while the interface they override uses `Argument::type_kt`."
The rest of the reference-byte branch is unchanged at `main`
([`callables.rs:305-327`][callables-main-ref]).

## Verification

- Version under test:
  `uniffi-bindgen-kotlin-jni` 0.33.0.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  generated Kotlin from 0.33.0 failed to compile with the `kotlinc` errors quoted in Symptom;
  generating from `main` compiled and ran `appendUtf8Ref(ByteBuffer, ByteBuffer)` over 1,000,000 paths.
  The prototype's host JVM output recorded:
  `UniFFI E: appendUtf8Ref(ByteBuffer, ByteBuffer) pack    278.5  call    848.7  total   1092.8 ms (median of 5; min total 1043.7)`.
- What this round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`;
  not reproduced this round.
  No build,
  generator run or `kotlinc` invocation was made.

### Working patterns

These are source-derived for this round and were not run here.

- A free function taking `&[u8]` uses `Function.kt`,
  which declares its parameters with `arg_list_kt()`
  ([`uniffi-bindgen-kotlin-jni/src/bindings/templates/Function.kt:1`][function-tag-ref]),
  so there is no class override to disagree with.
- An object method taking `Vec<u8>` by value takes the standard `ArgumentFfi` branch,
  where both `arg_list_kt()` and the class helper spell `kotlin.ByteArray`.

### Failing patterns

- Object method taking `&[u8]` at `v0.33.0`:
  interface `ByteBuffer`,
  class override `ByteArray`;
  the prototype observed the `kotlinc` failure.
- Object method taking `&mut [u8]` at `v0.33.0`:
  the same `PassBy::MutRef` branch produces the same mismatch;
  source-derived,
  not run by the prototype as a separate Kotlin compile.
- Both patterns compile at `main` after commit `9f5a6195`;
  the prototype's `main` run exercised `&[u8]` on an object method.

## Verified workarounds

### Use a release or revision that contains commit `9f5a6195`

Pin the three direct crates (`uniffi`,
`uniffi-bindgen-kotlin-jni` and `uniffi-bindgen-kotlin-jni-runtime`) to one revision at or after `9f5a6195`,
or to a fork branch carrying that commit,
until a release contains it.
The prototype verified the `main` revision `b413da26` on the host JVM.
Tradeoff:
the fix is not in any released 0.33.x crate yet,
so the catalog moves from exact crate pins to git revisions or a fork.

### Avoid `&[u8]` on object methods until the pinned revision has the fix

Use a free function,
or pass `Vec<u8>` by value as `kotlin.ByteArray`.
Tradeoff:
`Vec<u8>` copies into Rust and a free function changes the API shape;
the fix path for a later surface that still wants `&[u8]` on an object is the fork carrying `9f5a6195`.
The prototype measured zero-copy `&[u8]` as no faster end to end than `List<String>`,
so Search does not use `&[u8]`.

## What does not work

- Passing a `ByteArray` where the interface expects a `ByteBuffer` does not fix the generated Kotlin:
  the class method still does not override the abstract member.
- Passing `&mut [u8]` instead of `&[u8]` does not avoid the defect;
  both select the same custom `ByteBuffer` branch.
- A non-direct `ByteBuffer` is rejected by the generated helper even after the fix:
  `lowerBytesRef` throws `IllegalArgumentException("Non-direct byte buffer")`
  ([`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/LiftLower.kt:43-48`][liftlower-tag-ref]);
  callers must supply a direct buffer.
- Treating the defect as still present on `main` is wrong:
  the prototype's `main` run and the source at `main` show the class helper now uses `Argument::type_kt()`.

## Upstream filing decision

No upstream filing is needed.
The defect was fixed on `main` in commit [`9f5a6195`][fix-commit] through [PR #3119][pr-3119],
merged on 2026-12-17;
the fix is simply unreleased.

The `.out-of-scope/` directory was checked;
it has no entry for UniFFI or binding generators.
Open and closed issue and pull request searches for the affected signature found [PR #3119][pr-3119] itself.
The tree at `v0.33.0` and at `main` was read as quoted in Root cause.

- Is it really upstream's fault?
  Yes;
  the interface and class helpers disagree inside the generator.
- Can upstream fix it?
  Yes;
  it was fixed in `arg_list_no_defaults_kt`.
- Are they supporting this use case?
  Yes;
  the branch handles `&[u8]` and `&mut [u8]` and the fix added object-method byte tests.
- Would the repository welcome our contribution?
  Already contributed and merged as PR #3119.
- Will they likely fix it?
  Already fixed on `main`.
- Have we prototyped a minimal fix?
  The upstream fix is the minimal change in `arg_list_no_defaults_kt`.

There is nothing to file or add to the existing PR.

[fix-commit]: https://github.com/mozilla/uniffi-rs/commit/9f5a61950e65afa991eedd18abd79d0211876375
[pr-3119]: https://github.com/mozilla/uniffi-rs/pull/3119
[callables-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs#L240-L262
[callables-arg-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs#L312-L329
[callables-type-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs#L453-L458
[callables-arg-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs#L392-L398
[callables-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/callables.rs#L305-L327
[types-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L158-L161
[interface-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/Interface.kt#L1-L4
[class-template-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/Class.kt#L205-L210
[function-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/Function.kt#L1
[liftlower-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/LiftLower.kt#L43-L48
