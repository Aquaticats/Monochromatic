# test-fixture-case-buildless

A pseudo-package with no `BUILD` and so no build target,
for the rule's exemption of packages that ship no artifact.

`pants --no-pantsd export-codegen //package/oxlint-plugin/test-import:test.unit` lints `src/exempt.test.ts`,
and `pants --no-pantsd export-codegen //package/test-fixture/oxlint-test-import:lint-fixture`
runs the rule over `case/`.
