# @monochromatic-dev/jsonc-edit-core-ts.conformance

Curated JSONC conformance corpus for `@monochromatic-dev/jsonc-edit-core-ts`,
kept as a sidecar
so the runtime package's `src/` stays pure production code (and a whole-package mutation run
stays scoped to real runtime files).

The corpus targets VS Code JSONC semantics:
JSON plus `//` and block comments and trailing commas,
but not JSON5 (no single quotes,
unquoted keys,
or hex).
Valid cases parse to an expected value;
invalid or JSON5-only cases throw.

## Run

```sh
pants --no-pantsd export-codegen //package/jsonc-edit/core-ts.conformance:test.conformance
```

The corpus file is also a `*.unit.test.ts`,
so `test:unit` runs it as well.

The package declares `@monochromatic-dev/jsonc-edit-core-rust` as a workspace dependency
so Pants carries the Rust crate's copy of the shared fixture into its sandbox
for `test:shared-fixtures`,
which compares the two copies.
