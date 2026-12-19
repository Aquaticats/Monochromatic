# Vendored `jni` 0.22.5 with explicit lifetime bounds

Unapproved and non-final:
this note records a workaround for a compiler regression,
and it stands open until a published `jni` release carries the bounds.

`jni-0.22.5/` is the published `jni` 0.22.5 crate from crates.io (upstream `jni-rs/jni-rs`,
tag `v0.22.5`),
with three explicit lifetime bounds added so it compiles on
`rustc 1.102.0-nightly (781473635 2026-12-17)`,
which is the repository toolchain `nightly-2026-12-18`.

`jni-0.22.5-lifetime-bounds.patch` holds the complete difference from the published crate:

- `src/refs/reference.rs`: `impl<T> Reference for &T` becomes `impl<'a, T> Reference for &'a T`
  with `T: Reference + 'a`.
- `src/refs/auto.rs`: `Auto<'local, T>` adds `+ 'local` to `T`.
- `src/refs/cast.rs`: `Cast<'any, 'from, To>` adds the `'any: 'from` bound its `PhantomData`
  already requires.

The bounds are already required by the well-formedness of those reference types,
so the patch changes no runtime behavior.
The compiler regression behind the failure is
[`rust-nightly-2026-12-18-higher-ranked-lifetime-error.md`](../../../../../doc/troubleshooting/rust-nightly-2026-12-18-higher-ranked-lifetime-error.md).

`package/music-player/android-app/rust/Cargo.toml` maps crates.io `jni` to `jni-0.22.5/`
through `[patch.crates-io]`.
Remove that table and this folder once a published `jni` release compiles on the current nightly
without the three bounds.

Checked on 2026-12-18:
`pants --no-pantsd export-codegen //package/music-player/android-app:lint.clippy` passed with the patch,
after failing with E0478, E0311 and E0309 in `jni-0.22.5/src/refs/` without it.
