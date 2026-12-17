# Golden fixture adapters

Frozen copies of the product adapter scripts and task text that `src/golden.unit.test.ts` runs.
They were copied on 2026-12-16 from these product packages,
keeping each file's relative path below the package's `bin` folder:

- `git-policy/cli/bin/` from `package/git-policy/cli/bin/`
- `linter/monochromatic-lint/bin/` from `package/linter/monochromatic-lint/bin/`
- `forbidden-strings/core/` from `package/forbidden-strings/core/` (with a minimal snapshot crate and its `test.Containerfile`)
- `forbidden-strings/cli/bin/` from `package/forbidden-strings/cli/bin/`

The linter `mise.toml` here is frozen from the linter package's two processor task bodies,
with the product's run-record sweep and mise variables left out,
because they belong to the product package and not to the adapter calls the golden outcomes pin.
The golden outcomes in `src/golden` therefore fail only for a change of this package,
never for a change in another product package.
Update a fixture only when this package's own behavior is meant to change,
then recapture the golden files with the harness (`runScenario` and `normalizeRun`).
