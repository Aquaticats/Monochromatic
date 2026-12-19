# test-fixture-case-asset-dist

A pseudo-package whose only shipping export is an asset at `./dist/Face-Regular.otf`,
for the rule's bare `dist` root check:
that entry must not make every path under `dist` eventual.

`pants --no-pantsd export-codegen //package/oxlint-plugin/test-import:test.unit` lints `src/bare-dist-root.test.ts`,
and `pants --no-pantsd export-codegen //package/test-fixture/oxlint-test-import:lint-fixture`
runs the rule over `case/`.
