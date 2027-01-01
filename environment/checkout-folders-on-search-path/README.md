# @monochromatic-dev/environment-checkout-folders-on-search-path

Reads the folder list `chromapm install` writes for a checkout,
`<checkout>/.chromapm/environment.list`,
and builds a search path with the checkout's folders before an inherited one.

The list comes from `environment.folders` in the checkout's `chromapm.plan.jsonc`:
`chromapm install` resolves the patterns and writes one checkout-relative folder to a line in PATH order
(`package/chromapm/cli/README.md`,
"Folders a checkout adds to PATH").
No copy of that folder list stands in this package or in the programs that call it.

## What it does

`searchPathWithCheckoutFolders` reads the list,
passes over a line that is empty,
starts with `#`,
is absolute,
leaves the checkout or holds a colon,
as the shell hooks do,
keeps each folder that exists once in the list's order,
and keeps each inherited entry once behind them.

A checkout without the list was not installed with a chromapm that writes it,
so the call throws an error naming the list and the command that writes it:
`pants --no-pantsd run //:chromapm.install`.

## Verification

`pants --no-pantsd export-codegen //package/environment/checkout-folders-on-search-path:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/environment/checkout-folders-on-search-path:lint.types` type-checks them.
`pants --no-pantsd export-codegen //package/environment/checkout-folders-on-search-path:lint.oxlint` lints them.

Status:
unapproved and non-final,
written by Claude on 2026-12-27,
citing no owner acceptance and no review by another vendor.
How fast the search path is built is tested in `src/how-fast-the-search-path-is-built.unit.test.ts`.
