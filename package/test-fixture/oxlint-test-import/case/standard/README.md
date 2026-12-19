# test-fixture-case-standard

A normally built pseudo-package for the `require-eventual-artifact` rule:
its `exports` map names a built `dist/final/node` entry,
a `./ts` source subpath and a `./ts/*` wildcard.

`pants --no-pantsd export-codegen //package/oxlint-plugin/test-import:test.unit`
lints `src/allowed.test.ts` and `src/rejected.test.ts`,
and `pants --no-pantsd export-codegen //package/test-fixture/oxlint-test-import:lint-fixture`
runs the rule over `case/`.
