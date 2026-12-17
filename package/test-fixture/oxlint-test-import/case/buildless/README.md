# test-fixture-case-buildless

A pseudo-package with no `mise.toml` and so no build task,
for the rule's exemption of packages that ship no artifact.

`task-run //package/oxlint-plugin/test-import:test:unit` lints `src/exempt.test.ts`,
and `task-run //package/test-fixture/oxlint-test-import:lint-fixture` runs the rule over `case/`.
