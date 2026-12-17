# test-fixture-case-electron

A pseudo-package whose `main` entry is `dist/app/main.mjs`,
for the rule's directory granularity:
the whole `dist/app` directory counts as eventual.

`task-run //package/oxlint-plugin/test-import:test:unit` lints `src/entry-directory.test.ts`,
and `task-run //package/test-fixture/oxlint-test-import:lint-fixture` runs the rule over `case/`.
