# test-fixture-oxlint-test-import

Test fixture for validating the `@monochromatic-dev/oxlint-plugin-test-import` rule set:
package manifest shapes and test-file import forms that exercise `require-eventual-artifact`.

Each folder under `case/` is a pseudo-package with one manifest shape.
`pants --no-pantsd export-codegen //package/oxlint-plugin/test-import:test.unit` lints every case,
and `pants --no-pantsd export-codegen //package/test-fixture/oxlint-test-import:lint-fixture` runs the rule over `case/`
with the test-import rule enabled.

- [`case/standard`](case/standard/README.md):
  a normally built package exporting a built artifact,
  a `./ts` source subpath and a `./ts/*` wildcard.
- [`case/asset-dist`](case/asset-dist/README.md):
  a package whose single export is an asset directly under `dist`,
  which must not bless all of `dist`.
- [`case/buildless`](case/buildless/README.md):
  a package whose committed `BUILD` declares no `build` target,
  so the rule is exempt.
- [`case/electron`](case/electron/README.md):
  a package whose `main` entry sits under `dist/app`,
  making that whole directory eventual.
- [`case/src-entry`](case/src-entry/README.md):
  a package whose `main` and `bin` entries point into `src`,
  which the rule discards.
