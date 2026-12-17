# test-fixture-case-standard

A normally built pseudo-package for the `require-eventual-artifact` rule:
its `exports` map names a built `dist/final/node` entry,
a `./ts` source subpath and a `./ts/*` wildcard.

`task-run //package/oxlint-plugin/test-import:test:unit` lints `src/allowed.test.ts` and `src/rejected.test.ts`,
and `task-run //package/test-fixture/oxlint-test-import:lint-fixture` runs the rule over `case/`.
