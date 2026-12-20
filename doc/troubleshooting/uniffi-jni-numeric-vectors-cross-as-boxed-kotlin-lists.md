# UniFFI JNI Kotlin backend 0.33.0 crosses numeric vectors as boxed Kotlin lists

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
`main` has the same mapping;
the music player's Search uses `List<String>` and does not need a fork for this.

## Symptom

In `uniffi-bindgen-kotlin-jni` 0.33.0,
`Vec<u16>`,
`Vec<u32>`,
`Vec<i32>` and the other primitive numeric vectors appear in generated
Kotlin as boxed `kotlin.collections.List<...>` types such as `List<UShort>`,
`List<UInt>` and `List<Int>`.
The generated Kotlin helper converts the list to a primitive array before the JNI call,
and converts a returned array back to a list.
`Vec<u8>` is the exception through `Type::Bytes`,
which maps to `kotlin.ByteArray`.

The prototype outside this repository measured a UTF-16 append whose Rust signature took `Vec<u16>` and `Vec<u32>`,
which generated `appendUtf16(List<UShort>, List<UInt>)`.
At 100,000 paths on the host JVM it recorded:

```text
UniFFI C: appendUtf16(List<UShort>, List<UInt>) 100k pack     71.8  call     82.7  total    152.5 ms (median of 5; min total 152.0)
UniFFI D: appendUtf8Packed 100k              pack     20.8  call     65.2  total     86.1 ms (median of 5; min total 85.4)
```

The prototype's results record states:
"77% slower than D at 100,000 paths;
not run at a million."
It also states that a million paths means 49 million boxed values for that variant.
The prototype ran on 2026-12-20 in a cloud sandbox with OpenJDK 21 on a host JVM and no Android device.

## Root cause

### Every sequence maps to `List<...>` in the Kotlin surface

At `v0.33.0` and at `main`,
the Kotlin type mapper sends every `Type::Sequence` to `kotlin.collections.List<...>`
and maps unsigned and signed integer element types to boxed Kotlin wrapper types
([`uniffi-bindgen-kotlin-jni/src/pipeline/types.rs:105-124`][types-tag-ref],
[`main` copy][types-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/pipeline/types.rs:105-124
pub fn type_kt(ty: &Type, context: &Context) -> Result<String> {
    Ok(match ty {
        Type::UInt8 => "kotlin.UByte".into(),
        Type::Int8 => "kotlin.Byte".into(),
        Type::UInt16 => "kotlin.UShort".into(),
        Type::Int16 => "kotlin.Short".into(),
        Type::UInt32 => "kotlin.UInt".into(),
        Type::Int32 => "kotlin.Int".into(),
        Type::UInt64 => "kotlin.ULong".into(),
        Type::Int64 => "kotlin.Long".into(),
        Type::Float32 => "kotlin.Float".into(),
        Type::Float64 => "kotlin.Double".into(),
        Type::Boolean => "kotlin.Boolean".into(),
        Type::String => "kotlin.String".into(),
        Type::Optional { inner_type } => {
            format!("{}?", type_kt(inner_type, context)?)
        }
        Type::Sequence { inner_type } => {
            format!("kotlin.collections.List<{}>", type_kt(inner_type, context)?)
        }
```

`Type::Bytes` is the separate non-sequence type that maps to `kotlin.ByteArray`
([`types.rs:158-161`][types-bytes-tag-ref],
[`main` copy][types-bytes-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/pipeline/types.rs:158-161
        Type::Duration => "java.time.Duration".into(),
        Type::Timestamp => "java.time.Instant".into(),
        Type::Bytes => "kotlin.ByteArray".into(),
    })
```

### The FFI form is a primitive array, and the generated Kotlin converts to it

The FFI type table maps primitive numeric sequences to JNI primitive arrays
([`uniffi-bindgen-kotlin-jni/src/pipeline/ffi_types.rs:29-38`][ffi-types-tag-ref],
[`main` copy][ffi-types-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/pipeline/ffi_types.rs:29-38
        Type::Bytes => Some(vec![FfiType::ByteArray]),
        Type::Sequence { inner_type } => match &**inner_type {
            Type::Int8 | Type::UInt8 => Some(vec![FfiType::ByteArray]),
            Type::Int16 | Type::UInt16 => Some(vec![FfiType::ShortArray]),
            Type::Int32 | Type::UInt32 => Some(vec![FfiType::IntArray]),
            Type::Int64 | Type::UInt64 => Some(vec![FfiType::LongArray]),
            Type::Float32 => Some(vec![FfiType::FloatArray]),
            Type::Float64 => Some(vec![FfiType::DoubleArray]),
            _ => Some(vec![FfiType::ByteBuffer]),
        },
```

`Type::lower_fn_kt` picks the generated helper name for each element type
([`uniffi-bindgen-kotlin-jni/src/pipeline/types.rs:448-460`][types-lower-tag-ref],
[`main` copy][types-lower-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/pipeline/types.rs:448-460
            Type::Sequence { inner_type } => match &**inner_type {
                Type::Int8 => "lowerVecByte".into(),
                Type::UInt8 => "lowerVecUByte".into(),
                Type::Int16 => "lowerVecShort".into(),
                Type::UInt16 => "lowerVecUShort".into(),
                Type::Int32 => "lowerVecInt".into(),
                Type::UInt32 => "lowerVecUInt".into(),
                Type::Int64 => "lowerVecLong".into(),
                Type::UInt64 => "lowerVecULong".into(),
                Type::Float32 => "lowerVecFloat".into(),
                Type::Float64 => "lowerVecDouble".into(),
                _ => format!("lowerType{id}"),
            },
```

The generated Kotlin helper itself takes the boxed `List` and builds a primitive array
([`uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/LiftLower.kt:53-66`][liftlower-tag-ref],
[`main` copy][liftlower-main-ref]):

```kotlin
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/LiftLower.kt:53-66
fun liftVecUByte(value: kotlin.ByteArray?): kotlin.collections.List<kotlin.UByte> = value!!.asUByteArray().toList()
fun lowerVecUByte(value: kotlin.collections.List<kotlin.UByte>): kotlin.ByteArray = value.toUByteArray().asByteArray()

fun liftVecShort(value: kotlin.ShortArray?): kotlin.collections.List<kotlin.Short> = value!!.toList()
fun lowerVecShort(value: kotlin.collections.List<kotlin.Short>): kotlin.ShortArray? = value.toShortArray()

fun liftVecUShort(value: kotlin.ShortArray?): kotlin.collections.List<kotlin.UShort> = value!!.asUShortArray().toList()
fun lowerVecUShort(value: kotlin.collections.List<kotlin.UShort>): kotlin.ShortArray = value.toUShortArray().asShortArray()

fun liftVecInt(value: kotlin.IntArray?): kotlin.collections.List<kotlin.Int> = value!!.toList()
fun lowerVecInt(value: kotlin.collections.List<kotlin.Int>): kotlin.IntArray? = value.toIntArray()

fun liftVecUInt(value: kotlin.IntArray?): kotlin.collections.List<kotlin.UInt> = value!!.asUIntArray().toList()
fun lowerVecUInt(value: kotlin.collections.List<kotlin.UInt>): kotlin.IntArray = value.toUIntArray().asIntArray()
```

The Rust runtime receives a JNI primitive array,
for example `NewShortArray` for `Vec<u16>`
([`uniffi-bindgen-kotlin-jni/runtime/src/lift_lower.rs:289-298`][runtime-lower-tag-ref],
[`main` copy][runtime-lower-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/runtime/src/lift_lower.rs:289-298
pub unsafe fn lower_vec_u16(env: *mut JNIEnv, value: Vec<u16>) -> Result<jbyteArray> {
    let array = ((**env).v1_2.NewShortArray)(env, value.len() as i32);
    ((**env).v1_2.SetShortArrayRegion)(
        env,
        array,
        0,
        value.len() as i32,
        value.as_ptr().cast::<i16>(),
    );
    Ok(array)
```

The call costs two Kotlin allocations for each non-byte numeric vector:
the boxed `List` the caller builds and the primitive array the helper builds from it.

## Verification

- Version under test:
  `uniffi-bindgen-kotlin-jni` 0.33.0.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  `appendUtf16(List<UShort>, List<UInt>)` took 152.5 ms total at 100,000 paths
  against 86.1 ms for the packed byte variant,
  and was culled after that measurement;
  the million-path run was not made for the numeric-list variant.
- What this round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`;
  not reproduced this round.
  No Kotlin or Rust build was made.

### Working patterns

- `Vec<u8>` maps to `Type::Bytes` and crosses as `kotlin.ByteArray`,
  not as a boxed list;
  the prototype exercised it as the `ByteArray` argument of its byte variants.
- A sequence of strings such as `Vec<String>` maps to `List<String>`;
  strings are already Kotlin objects and no primitive boxing converter runs.
  The prototype kept Search's `List<String>` API.

### Failing patterns

- `Vec<u16>` and `Vec<u32>` at `v0.33.0` and at `main`:
  `List<UShort>` and `List<UInt>`,
  converted with `lowerVecUShort` and `lowerVecUInt`.
  The prototype measured this shape as variant C.
- `Vec<i32>` and the other primitive numeric sequences:
  the same `Type::Sequence` mapping produces `List<Int>` and the corresponding array conversion;
  source-derived for this round beyond the measured `u16` and `u32` shape.

## Verified workarounds

### Send strings or packed bytes

Search sends `List<String>` through the generated `append(generation, List<String>)` API.
The prototype measured that path at 1086 ms total for a million paths in one call,
and kept it because it is the simplest API and the speed difference from the packed byte variant
was within the sandbox's noise for the append work.
A later surface that needs a large numeric array can send it as `Vec<u8>` packed by Kotlin,
as the prototype did for its UTF-8 append variants.
Tradeoff:
`List<String>` still crosses one Kotlin `String` object per path and needs no manual encoding;
a packed `Vec<u8>` needs Kotlin packing and Rust unpacking code and no longer exposes a numeric vector type.
The prototype's result record says `List<String>` was 12% behind hand JNI at a million paths in one call.

### Change the generated mapping in a fork

Mapping numeric sequences to a primitive Kotlin array would change the generated public API and
needs a design discussion upstream before a fork change.
The project has not chosen this for Search.

## What does not work

- Treating `List<UShort>` as an unboxed Kotlin array:
  the generated signature is `kotlin.collections.List<kotlin.UShort>` and the boxed values exist
  before the helper converts them.
- Expecting the conversion to be free because the FFI takes a primitive array:
  `lowerVecUShort` and the other helpers build a second array on every call.
- Assuming `&[u8]` is a workaround for numeric vectors:
  `&[u8]` is the bytes-reference shape that fails to compile on object methods at 0.33.0,
  described in the record for that defect.
- Running the numeric-list variant at a million paths:
  the prototype culled it after 100,000 paths and did not run it at a million.

## Upstream filing decision

No upstream filing is proposed.
The mapped `List` surface is a generator design choice,
not a crash or incorrect result,
and changing the public generated API needs an upstream design discussion first.
The prototype kept a different API instead of asking upstream to change this one.
No matching issue or pull request was found in the tracker searches for these terms;
the search results are in the round's `keep/` evidence.
The `.out-of-scope/` directory has no entry for UniFFI or binding generators.

- Is it really upstream's fault?
  The behavior is in upstream's generator,
  but it is a documented design choice rather than a correctness defect.
- Can upstream fix it?
  It could,
  by changing the Kotlin mapping for numeric sequences.
- Are they supporting this use case?
  The generator supports primitive sequences through its array FFI,
  and the prototype exercised the shape;
  no doc promises an unboxed Kotlin surface.
- Would the repository welcome our contribution?
  Not assessed;
  no contribution is proposed.
- Will they likely fix it?
  No signal found;
  the mapping is unchanged at `main`.
- Have we prototyped a minimal fix?
  No;
  the prototype measured the existing behavior and chose another API,
  and this record makes no filing recommendation.

No draft issue is prepared;
nothing is fileable as-is.

[types-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L105-L124
[types-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L105-L124
[types-bytes-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L158-L161
[types-bytes-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L158-L161
[ffi-types-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/ffi_types.rs#L29-L38
[ffi-types-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/ffi_types.rs#L29-L38
[types-lower-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L448-L460
[types-lower-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/pipeline/types.rs#L448-L460
[liftlower-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/LiftLower.kt#L53-L66
[liftlower-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/bindings/templates/ffi/LiftLower.kt#L53-L66
[runtime-lower-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/runtime/src/lift_lower.rs#L289-L298
[runtime-lower-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/runtime/src/lift_lower.rs#L289-L298
