# test-fixture-case-src-entry

A pseudo-package whose `main` and `bin` entries point into `src`,
for the rule's discarding of manifest entries that name source.

`pants --no-pantsd export-codegen //package/oxlint-plugin/test-import:test.unit`
lints `src/discarded-src-entry.test.ts`,
and `pants --no-pantsd export-codegen //package/test-fixture/oxlint-test-import:lint-fixture`
runs the rule over `case/`.
