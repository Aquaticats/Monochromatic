# test-fixture-oxlint-stylistic

Test fixture for validating the `@monochromatic-dev/oxlint-plugin-stylistic` rule set.

The fixture has valid and invalid TypeScript source trees.

- `src/valid/`:
   correctly formatted TypeScript covering star-less TSDoc,
   literal-leading asterisks,
   already-per-line layouts,
   empty constructs,
   single-item collections,
   semicolon-terminated statements,
   block-body layouts,
   indentation layouts,
   trailing commas,
   chain layouts,
   invocation-depth layouts,
   and conforming operator grouping
- `src/invalid/`:
   intentionally broken formatting with focused files for TSDoc asterisk prefixes,
   per-line rules,
   block-body-newline,
   one-var-declaration-per-line,
   max-statements-per-line,
   semi,
   comma-dangle,
   no-mixed-operators,
   indentation,
   chain-per-line,
   invocation-depth-per-line,
   and autofix convergence cases

The default fixture config `.oxlintrc.fixture.json` enables all stylistic rules;
it selects `never` TSDoc asterisk-prefix mode.
`pants --no-pantsd export-codegen //package/test-fixture/oxlint-stylistic:lint-fixture` lints `src/` with it.
The dedicated configs are loaded by `package/oxlint-plugin/stylistic/src/oxlint-stylistic.unit.test.ts`:
`.oxlintrc.asterisk-prefix-always.fixture.json`,
`.oxlintrc.asterisk-prefix-missing.fixture.json`,
`.oxlintrc.asterisk-prefix-invalid.fixture.json`,
`.oxlintrc.semi-configured.fixture.json`,
and `.oxlintrc.comma-dangle-configured.fixture.json`.
The always config selects `always` mode;
the missing and invalid configs verify that omitted and unsupported modes are rejected;
and the semi and comma-dangle configs verify that eslint.style-style options are rejected.
