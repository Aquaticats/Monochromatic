# UniFFI JNI Kotlin backend 0.33.0 scaffolding trips `unsafe_op_in_unsafe_fn` in an edition 2024 crate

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
`main` still has the same scaffolding templates;
the project's settled answer is the allowed module described in Verified workarounds.

## Symptom

An edition 2024 crate that `include!`s the generated `uniffi_bindgen_kotlin_jni.uniffi.rs`
at its root receives `warning[E0133]` for unsafe calls inside `unsafe fn` bodies that have no `unsafe {}` block.
The prototype outside this repository observed 37 such warnings on 2026-12-20 in a cloud sandbox
with OpenJDK 21 on a host JVM and no Android device,
using the Search API alone.
The repository's `package/music-player/android-app/rust/Cargo.toml:4` declares `edition = "2024"`,
and its clippy task at `package/music-player/android-app/BUILD:276` runs
`clippy --release --all-targets -- --deny warnings`,
so the warnings fail that task.

The prototype's Android target logs ended with the compiler hint for that code:

```text
For more information about this error, try `rustc --explain E0133`.
```

## Root cause

### The generated module allows clippy lints but not `unsafe_op_in_unsafe_fn`

The scaffolding template opens its generated module with a list of `#[allow(...)]` attributes
for selected clippy lints.
At `v0.33.0` and at `main` the list reads the same
([`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/scaffolding.rs:1-12`][scaffolding-tag-ref],
[`main` copy][scaffolding-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/scaffolding/templates/scaffolding.rs:1-12
// Skip clippy checks for the generate bindings
#[allow(clippy::unused_unit)]
#[allow(clippy::let_unit_value)]
#[allow(clippy::type_complexity)]
#[allow(clippy::identity_op)]
#[allow(clippy::needless_question_mark)]
#[allow(clippy::unit_arg)]
#[allow(clippy::too_many_arguments)]
#[allow(unused)]
mod uniffi_bindgen_kotlin_jni_scaffolding {
    use ::uniffi_bindgen_kotlin_jni_runtime as uniffi_jni;
    use ::uniffi_bindgen_kotlin_jni_runtime::uniffi;
```

`#[allow(unused)]` does not include the `unsafe_op_in_unsafe_fn` rustc lint.
A search for `unsafe_op_in_unsafe_fn` in the UniFFI tree at `v0.33.0` and at `main` returned no match.

### The templates put unsafe operations directly in `unsafe fn` bodies

The scaffolding templates declare many `unsafe fn` functions and put unsafe operations inside
their bodies without an inner `unsafe {}` block.
At `v0.33.0` and at `main`,
the class template writes `Arc::from_raw` inside `unsafe fn` without a block
([`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/class.rs:17-34`][class-tag-ref],
[`main` copy][class-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/scaffolding/templates/class.rs:17-34
unsafe fn {{ handle_into_arc }}(
    value: ::std::primitive::i64,
) -> {{ type_name }} {
    let raw_ptr = ::std::ptr::with_exposed_provenance_mut::<{{ cls.inner_type_name() }}>(value as usize);
    uniffi::trace!("lift object: {raw_ptr:?}");
    ::std::sync::Arc::from_raw(raw_ptr)
}

/// Optimized lift function for references.
/// In this case, the Kotlin code doesn't clone a handle and we don't consume one.
unsafe fn {{ lift_object_ref }}<'a>(
    uniffi_env: *mut uniffi_jni::JNIEnv,
    value: ::std::primitive::i64,
) -> uniffi::Result<&'a {{ cls.inner_type_name() }}> {
    let raw_ptr = ::std::ptr::with_exposed_provenance_mut::<{{ cls.inner_type_name() }}>(value as usize);
    uniffi::trace!("lift ref: {raw_ptr:?}");
    uniffi::Result::Ok(&*raw_ptr)
}
```

The optional template likewise calls another generated `unsafe fn` from an `unsafe fn` body without an inner block
([`uniffi-bindgen-kotlin-jni/src/scaffolding/templates/optional.rs:7-30`][optional-tag-ref],
[`main` copy][optional-main-ref]):

```rust
// Verify: v0.33.0+main uniffi-bindgen-kotlin-jni/src/scaffolding/templates/optional.rs:7-30
unsafe fn {{ opt.self_type.lower_fn_rs() }}(
    uniffi_env: *mut uniffi_jni::JNIEnv,
    value: {{ type_name }},
) -> uniffi::Result<{{ opt.self_type.lowered_type_rs() }}> {
    uniffi::Result::Ok(match value {
        ::std::option::Option::Some(v) => {
            let inner_lowered = {{ opt.inner.lower_fn_rs() }}(uniffi_env, v)?;
            (
                true,
                {%- for (var, _) in opt.inner.ffi_values_rs("inner_lowered") %}
                {{ var }},
                {%- endfor %}
            )
        }
        ::std::option::Option::None => {
            (
                false,
                {%- for ffi_type in inner_ffi_types %}
                <{{ ffi_type.type_rs() }} as ::std::default::Default>::default(),
                {%- endfor %}
            )
        }
    })
}
```

The Rust 2024 edition makes `unsafe_op_in_unsafe_fn` warn by default
([Rust edition guide][unsafe-op-guide]);
the crate's edition turns the warning into the observed `E0133` diagnostic.

## Verification

- Version under test:
  `uniffi-bindgen-kotlin-jni` 0.33.0.
  Tag `v0.33.0` is commit `39baae76c21fc47603f890d702072254592f7dd8`
  (committed 2026-11-25T15:57:24-05:00),
  whose `uniffi-bindgen-kotlin-jni/Cargo.toml:3` declares `version = "0.33.0"`.
  `main` read for this record is commit `b413da26ec0966111c2634413b450719f5c2cf9b`
  (committed 2026-12-18T10:44:50-05:00).
- What the prototype observed:
  the bare `include!` in an edition 2024 crate produced 37 `warning[E0133]` messages for the Search API;
  wrapping the `include!` in the module described in Verified workarounds produced 0 rustc warnings
  and 0 clippy findings in generated code with the repository's `implicit_return`,
  `shadow_*` and `disallowed_methods` set to deny.
  The prototype did not run the repository's dylint lints.
- What this round confirmed:
  confirmed from UniFFI's source at tag `v0.33.0` and at `main`;
  not reproduced this round.
  No build or clippy invocation was made.

### Working patterns

- The module allow in Verified workarounds was tested by the prototype.
- Compiling the same generated code in an edition 2021 crate does not enable the lint by default;
  this is source-derived from the Rust edition rule and was not run here.
- Configuring the crate to allow `unsafe_op_in_unsafe_fn` only at the include site works,
  as the prototype tested.

### Failing patterns

- An edition 2024 crate that includes the generated file at its root without an allow at `v0.33.0` and at `main`.
- The same crate under clippy with `--deny warnings`,
  as `package/music-player/android-app/BUILD:276` runs.
- Generated code containing any of the affected `unsafe fn` templates,
  including class and optional templates quoted in Root cause.

## Verified workarounds

### Allow the generated module

The owner chose "Allow on the generated module (Recommended)" on 2026-12-20
in the [owner answers for the shared Search work][owner-answers].
The approved form is:

```rust
#[allow(unsafe_op_in_unsafe_fn, clippy::all, clippy::pedantic, clippy::restriction, clippy::nursery)]
mod uniffi_scaffolding {
    include!(concat!(env!("OUT_DIR"), "/uniffi_bindgen_kotlin_jni.uniffi.rs"));
}
```

The prototype tested this form and reported 0 rustc warnings and 0 clippy findings in generated code
with the repository's `implicit_return`,
`shadow_*` and `disallowed_methods` set to deny.
Tradeoff:
the allow covers one module that holds only `include!`d generated code and hides lint findings
inside that generated code;
the prototype did not run the repository's dylint lints,
which may need the same kind of allow.

### Wait for a release with `unsafe {}` blocks in the templates

UniFFI could emit `unsafe {}` blocks in its scaffolding templates.
That fix is neither in 0.33.0 nor on `main` at the commit read,
and this round built no fork patch for it.
The project's settled answer for the Android crate is the allow approved under "Allow the generated module".

## What does not work

- Expecting the template's existing `#[allow(unused)]` to cover the lint:
  `unused` is a different lint and the generated warning remains `E0133`.
- Treating the defect as fixed on `main`:
  the template files and the generated module attributes are unchanged at the `main` commit read.
- Relying on a crate with edition 2021 to match this repository's `android-app/rust`:
  `package/music-player/android-app/rust/Cargo.toml:4` is edition 2024,
  and the clippy task denies warnings.

## Upstream filing decision

No upstream issue was found by the prototype,
and this round's tracker search was repeated for `unsafe_op_in_unsafe_fn` and `E0133` in open and
closed issues and pull requests;
the results are in the round's `keep/` evidence.
No matching report was identified.
The `.out-of-scope/` directory has no entry for UniFFI or binding generators.

Walking the six constraints:

1.  **Is it really upstream's fault?**
    Yes;
    the generated scaffolding emits unsafe operations inside `unsafe fn` bodies and its own
    allow list does not include `unsafe_op_in_unsafe_fn`.
2.  **Can upstream fix it?**
    Yes;
    the scaffolding templates can emit `unsafe {}` blocks around the operations.
3.  **Are they supporting this use case?**
    The JNI generator's Rust top-level crate is compiled by users,
    and edition 2024 is the current Rust edition;
    the generator README describes the scaffolding `include!` pattern.
4.  **Would the repository welcome our contribution?**
    Not assessed for a new filing;
    the project has not asked to contribute this change.
    No contribution policy was found in the checked materials.
5.  **Will they likely fix it?**
    No signal was found in the tracker or source;
    the template files still have the same bodies at `main`.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    No;
    the project's settled answer is the approved module allow,
    which solves this repository's build without an upstream change.
    This record keeps a draft issue for a future session,
    not a filing recommendation.

No filing was made,
and the draft under the heading "Draft issue (do not file as-is)" is not fileable as-is.

### Draft issue (do not file as-is)

~~~md
# kotlin-jni: generated scaffolding trips unsafe_op_in_unsafe_fn in an edition 2024 crate

The `uniffi-bindgen-kotlin-jni` scaffolding generated by 0.33.0 and on `main`
emits unsafe operations inside `unsafe fn` bodies without `unsafe {}` blocks.
The generated module allows selected clippy lints but not `unsafe_op_in_unsafe_fn`,
which warns by default in Rust 2024. An edition 2024 crate that includes the generated
file at its root sees `warning[E0133]`, and a clippy task with `--deny warnings` fails.

Source trace: `scaffolding.rs:1-12` lists the module allows without
`unsafe_op_in_unsafe_fn`; `class.rs:17-34` calls `Arc::from_raw` and dereferences a raw
pointer in `unsafe fn` bodies without blocks; `optional.rs:7-30` calls generated unsafe
functions without a block.

Suggested fix: emit `unsafe {}` blocks around the unsafe operations in the scaffolding
templates, or add `unsafe_op_in_unsafe_fn` to the generated module's allow list with a
reason. The local project uses the allow on its generated module.
~~~

[owner-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[unsafe-op-guide]: https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html#:~:text=unsafe_op_in_unsafe_fn
[scaffolding-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/scaffolding.rs#L1-L12
[scaffolding-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/scaffolding.rs#L1-L12
[class-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/class.rs#L17-L34
[class-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/class.rs#L17-L34
[optional-tag-ref]: https://github.com/mozilla/uniffi-rs/blob/39baae76c21fc47603f890d702072254592f7dd8/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/optional.rs#L7-L30
[optional-main-ref]: https://github.com/mozilla/uniffi-rs/blob/b413da26ec0966111c2634413b450719f5c2cf9b/uniffi-bindgen-kotlin-jni/src/scaffolding/templates/optional.rs#L7-L30
