# Bevy 0.20.1 derives `ShaderType` and `AsBindGroup` into code that Clippy's `shadow_reuse` and `disallowed_methods` blame on our own lines

## Symptom

With `shadow_reuse = "deny"` and `disallowed_methods = "deny"`,
Clippy reports a field of a record as shadowed by itself,
from the second field of the record on:

```text
error: `col` is shadowed
  --> src/render/numbers_that_tell_the_shaders_what_this_frame_looks_like.rs:85:9
   |
85 |     pub col: Vec4,
   |         ^^^
   |
note: previous binding is here
  --> src/render/numbers_that_tell_the_shaders_what_this_frame_looks_like.rs:85:9
```

A record with `#[derive(AsBindGroup)]` and a `#[uniform(...)]` field gets
`use of a disallowed method \`std::result::Result::unwrap\`` at the line of the derive.

## Root cause

### `ShaderType` generates the same name once per field

The derive ends the function `create_from` with the macro `build_struct!` of `encase` 0.12.1,
which writes each field through the same helper (`encase-0.12.1/src/utils.rs:15` and `:21-24`):

```rust
$( $crate::build_struct!(__write_to_field; ptr, $field_idents, $field_idents); )*
// ...
(__write_to_field; $ptr:ident, $field_name:ident, $data:expr) => {
    let field_ptr = unsafe { ::core::ptr::addr_of_mut!((*$ptr).$field_name) };
```

So the generated function holds one `let field_ptr` per field,
and every one after the first shadows the one before it.
The compiler prints it for `LightU { pos, col, way }` (`cargo rustc --lib --profile=check -- -Zunpretty=expanded`):

```rust
let field_ptr = unsafe { &raw mut (*ptr).pos };
unsafe { field_ptr.write(pos) };
let field_ptr = unsafe { &raw mut (*ptr).col };
unsafe { field_ptr.write(col) };
```

Clippy shows the finding at the field and under the field's name,
because that is where the tokens of the line come from.

### `AsBindGroup` generates an `unwrap`

The derive generates `buffer.write(&self.scene).unwrap();`
(`bevy_render_macros-0.20.1/src/as_bind_group.rs:842`),
and `disallowed_methods` checks generated calls too.
The same rule meets another derive in
[`schemars-derive-trips-disallowed-methods.md`](schemars-derive-trips-disallowed-methods.md),
the other rule another macro in
[`windows-core-implement-clippy-shadow-reuse.md`](windows-core-implement-clippy-shadow-reuse.md).

## Verification

Measured on 2027-01-02 in `package/game/gold-inside-out` with Bevy 0.20.1,
`cargo clippy --locked --workspace --all-targets --keep-going --message-format=short -- --cap-lints warn`.

Patterns that fail:

- `#[derive(ShaderType)]` on a record with two fields or more:
  one finding per field after the first.
- `#[derive(AsBindGroup)]` on a record with a `#[uniform(...)]` field:
  one finding per record.

Patterns that stay clean:

- a record with `AsBindGroup` and only `#[texture(...)]` fields (`LandMaterial`),
- both derives in a file with the exception described in "Verified workarounds":
  no finding in `src/render/`,
  where 37 stood before.

## Verified workarounds

Records with these derives stand in files that hold nothing but such records and their constants,
and such a file begins with the exception:

```rust
#![expect(clippy::shadow_reuse, reason = "ShaderType generates one `let` of the same name for each field and gives it the field's place")]
#![expect(clippy::disallowed_methods, reason = "AsBindGroup generates `buffer.write(...).unwrap()` and gives it the place of the derive")]
```

`expect` reports itself when a library release makes it needless.
Tradeoff:
code written by hand into such a file is not checked by the named rule,
so functions go elsewhere.

## What does not work

- Renaming a field:
  the finding moves to the new name (measured with `misc`,
  renamed to `loose`).
- The attribute on the record itself:
  the derive's code stands beside the record and not inside it,
  as the two linked records measured for their macros.
- A setting in `clippy.toml`:
  neither rule has one for generated code.

## Upstream filing decision

Nothing is filed.
The exception here solves it,
nobody asked for a report,
and the six constraints were not walked.
Searches of 2027-01-02 with `gh search issues` found no report of it:
`shadow` and `clippy` in `teoxoy/encase` (one unrelated closed issue for the second),
`AsBindGroup unwrap clippy` and `ShaderType shadow_reuse` in `bevyengine/bevy`,
`shadow_reuse macro` and `shadow_unrelated proc macro` in `rust-lang/rust-clippy`.
