# Rust module scanner reference fixtures

Captured behavior of the shared mutation package's Rust source scanner and excluded-mutant kinds.
The source commit that holds the last TypeScript state is
`ce365d5d720bc7de3d96568c809fa2a108bbd734`.

## Boundary

The fixtures freeze these TypeScript modules at that commit:

- `src/rust-tokens.ts`:
  `tokenizeRust` and token shapes.
- `src/rust-module-declarations.ts`:
  `moduleDeclarations`.
- `src/rust-module-scan.ts`:
  `referencedNames` and `rootReexports`,
  including `everyModule`.
- `src/rust-crate-modules.ts`:
  `parseCargoTargets` and `scanTargetModules`.
- `src/rust-test-scope.ts`:
  `reachingModules`,
  `scopeFilterset` and `testScope`.
- `src/excluded-mutants.ts`:
  `excludedMutantKinds` and `exclusionArguments`.

Each JSON file records `captureCommit`,
the case inputs,
and either `ok` with the value or
`rejected` with the `CargoMutantsToolingError` name and message.

## Fixture files

- `tokenize-rust-cases.json`:
  token sequences rendered as `{kind, text}` pairs.
- `module-declarations-cases.json`:
  declarations,
  including path attributes,
  `cfg_attr` conditional paths and inline-module nesting.
- `module-scan-cases.json`:
  `referencedNames` sets and root re-export maps.
- `cargo-targets-cases.json`:
  Cargo target parsing and rejection messages.
- `scan-target-modules-cases.json`:
  module trees,
  file references and re-exports,
  including missing files,
  `cfg_attr` files,
  inline directories,
  duplicate files and the depth limit.
- `test-scope-cases.json`:
  importer closure,
  nextest filterset and test scopes.
- `excluded-mutants-cases.json`:
  repository-wide excluded kinds and argument pairs.
- `crates/`:
  minimal fixture crate trees.
  Each manifest is named `Cargo.toml.fixture`
  so release discovery does not mistake it for a real manifest.
  The capture copies a crate to a disposable directory and renames its manifest to `Cargo.toml`.

The `scope-crate` fixture also covers nested module files,
path attributes,
comments and strings that hide paths,
cycles,
glob imports,
root re-exports and `include!`.

## Reproduction

The capture ran from the repository root against commit
`ce365d5d720bc7de3d96568c809fa2a108bbd734` with Node's TypeScript type stripping:

1. Create two separate disposable work directories under `$HOME/temp/agent`.
2. Copy each fixture crate into its work directory,
   rename `Cargo.toml.fixture` to `Cargo.toml`,
   and call the live TypeScript functions on every JSON case input.
3. Write one JSON file per suite into each output directory with two-space indentation and a
   trailing newline.
4. Compare the two output trees byte for byte with `diff -r`;
   both runs were identical.

No TypeScript generator is committed.
The JSON files and fixture crates are the durable oracle.

## Normalized fields

- Absolute disposable crate paths become `<crate>` in rejection messages and in scanned-file paths.
  Scanned module and reference files are recorded relative to the crate directory.
- The OS error text after the module-scan read prefix becomes `<io error>`.
- `referencedNames` arrays and `rootReexports` maps are recorded sorted by name,
  while `rootReexports` source lists and `scanTargetModules` module order keep encounter order.
- `scanTargetModules` reference name lists are recorded sorted;
  module order follows the scan.
- The remaining fields are unchanged;
  no timestamps or durations are recorded.

## Limitations

- The fixtures cover the pure scanner functions and file-backed scans of statically provided
  fixture trees.
  They do not call Cargo or run a build.
- Permission-denied and other non-`ENOENT` access failures are not represented;
  the TypeScript `exists` helper would log a diagnostic there and the Rust port has no
  logger dependency in this package.
- `parseCargoTargets` reads only the single-line `name` and `path` forms of
  `[package]`,
  `[lib]` and `[[test]]`.
  Cargo's automatic `tests/*.rs` discovery is not captured.
