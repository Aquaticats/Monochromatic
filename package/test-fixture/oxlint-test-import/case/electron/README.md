# test-fixture-case-electron

A pseudo-package whose `main` entry is `dist/app/main.mjs`,
for the rule's directory granularity:
the whole `dist/app` directory counts as eventual.

`pants --no-pantsd export-codegen //package/oxlint-plugin/test-import:test.unit` lints `src/entry-directory.test.ts`,
and `pants --no-pantsd export-codegen //package/test-fixture/oxlint-test-import:lint-fixture`
runs the rule over `case/`.
