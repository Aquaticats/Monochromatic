# No root Cargo workspace

## Status

**Written by Claude** on 2026-12-26,
promoted from `.out-of-scope/cargo-workspace.md`.
No owner acceptance is quoted for this promotion.

## Context

The repository has no root `Cargo.toml` and no Cargo workspace spans the Rust crates under `package/`.
Every crate is its own workspace root,
and several declare an explicit empty `[workspace]` table,
such as `package/music-player/truepeak-core/Cargo.toml`,
and `package/music-player/android-app/rust/Cargo.toml`.

Cargo recognizes `[profile.*]` sections only in the workspace root manifest and ignores them in member manifests,
so a shared workspace would centralize profile ownership that stays package-local here.
The [Cargo workspace reference][] documents that constraint.

The Rust packages do not share one build policy:

- `package/forbidden-strings/core/Cargo.toml` and `package/forbidden-strings/cli/Cargo.toml` carry
  `panic = "unwind"` and `overflow-checks = true` in `[profile.release]`,
  keeping the forbidden-strings scanner fail-closed around engine panics and arithmetic overflow.
- `package/forbidden-strings/core.fuzz/Cargo.toml` and `package/forbidden-strings/cli.fuzz/Cargo.toml`
  declare their own `[workspace]` with `members = ["."]`,
  and pin `panic = "unwind"` in their release and dev profiles,
  so libFuzzer can capture and minimize crashes.
- `package/music-player/desktop-app` builds its Cargo tasks inside Podman,
  because it depends on system development libraries such as PipeWire,
  Opus,
  Clang,
  Slint and GUI runtime pieces
  that should not be installed on the host.

A root Cargo workspace would add root-level coupling without removing the per-package container boundary.

## Decision

Keep every Rust package standalone,
unless a specific package-local sub-workspace is useful as with the fuzz harnesses.

Put Cargo tasks in each package's `BUILD` file,
beside the package that owns the profile and environment constraints.
Use Podman in the package task when that package has system dependencies that should not touch the host.

Revisit this only with a concrete cross-package Rust workflow that measurably benefits from a shared lockfile,
target directory or workspace command,
and only after accounting for profile ownership and containerized builds.

## Guard

The `cargo-base` rule in `file-enforcer.config.jsonc` appends the `[workspace]` block from
`.config/file-enforcer/cargo-workspace.toml` to every manifest matching `package/*/*/Cargo.toml` or
`package/*/*/*/Cargo.toml`,
so each crate stays its own workspace root and an ancestor manifest cannot absorb it.
The manifest globs never include a repository-root `Cargo.toml`,
and no separate lint task is added.
The repository document claims test checks this decision and the documents that link to it.

[Cargo workspace reference]: https://doc.rust-lang.org/cargo/reference/workspaces.html
