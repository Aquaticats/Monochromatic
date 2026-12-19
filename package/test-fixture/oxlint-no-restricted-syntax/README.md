# test-fixture-oxlint-no-restricted-syntax

Test fixture corpus for the `@monochromatic-dev/oxlint-plugin-no-restricted-syntax` rules
and the semantic readonly-effect fixtures of `@monochromatic-dev/oxlint-plugin-prefer-readonly-parameter-type`.

## Who reads the fixtures

`package/oxlint-plugin/no-restricted-syntax` reads this package through its unit suites:

- `src/oxlint-no-restricted-syntax.unit.test.ts` lints `src/invalid/` and `src/valid/` with `.oxlintrc.fixture.json`,
  reads the `data/` calibration corpora,
  and checks the fixture config's scope.
- `src/spread-rules.unit.test.ts`,
  `src/spread-bridge-start.unit.test.ts`,
  and `src/spread-bridge-failure.unit.test.ts` read the spread fixtures with the isolated spread configs.
- `src/symbol-description-benchmark-page.unit.test.ts` reads the `data/` corpora and the benchmark page.

`package/oxlint-plugin/prefer-readonly-parameter-type` reads the `readonly-*` fixtures,
the helper modules,
and `tsconfig.json` under `src/` through its unit suites,
and resolves `type-fest` from this package's installed tree in its
`type-fest-reachability.unit.test.ts` and suggestion tests.
`type-fest` is declared in `package.json` for that reachability;
do not remove the dependency.

`@monochromatic-dev/oxlint-plugin-test-support` resolves package paths here by fixture package name.

## Layout

- `src/invalid/`:
  one TypeScript fixture per `no-restricted-syntax` rule,
  named for the rule it triggers.
  The `no-restricted-syntax` suite lints every file here and requires each to report only the rule its
  file name identifies;
  `no-system-tmpdir-dynamic.ts` reports `no-system-tmpdir`.
  Ban-disable fixtures carry the directive on each line the rule must report.
- `src/valid/`:
  TypeScript fixtures that every enabled `no-restricted-syntax` rule must accept with no diagnostics.
  `valid/readonly-parameter-slot-shapes.ts` and `valid/all-rules-passing.ts` are also read directly by the
  readonly plugin suites.
- `src/readonly-*.ts`:
  semantic readonly-effect fixtures,
  including `readonly-valid.ts` and `readonly-invalid.ts`,
  plus `readonly-origin-producer.ts`,
  `readonly-external.fixture.d.ts`,
  `semantic-effects-helper.ts`,
  and `typescript-sync-adapter.ts`.
  `.oxlintrc.fixture.json` ignores `**/readonly-*` because `.oxlintrc.readonly.fixture.json` owns them.
  `tsconfig.json` defines the project these files resolve against in the semantic bridge tests.
- `data/`:
  symbol-description calibration corpora and the browser benchmark page.
- `LICENSES/`:
  license texts shipped with the fixtures.

### `data/`

- `no-low-information-symbol-description.pass.txt`:
  one `Symbol` description per line expected to pass.
  The rule suite requires no finding for any row.
- `no-low-information-symbol-description.fail.txt`:
  one description per line expected to fail.
  The rule suite requires exactly one finding per row.
- `no-low-information-symbol-description.borderline.txt`:
  descriptions the classifier deliberately neither accepts nor rejects.
  The rule suite requires every row to stay out of the pass and fail corpora.
- `no-low-information-symbol-description.benchmark.html`:
  browser benchmark comparing the production
  classifier with threshold-only baselines over the labelled pass and fail rows.
  It embeds the same entries with derived fields and the page classifier.
  `symbol-description-benchmark-page.unit.test.ts` checks that the embedded entries match both text corpora,
  that every derived field matches its recomputation,
  and that the page classifier takes the production classifier branch on every row.

## Configurations and tasks

- `.oxlintrc.fixture.json` enables every `no-restricted-syntax` rule with native categories off,
  and ignores `**/dist`,
  `**/node_modules`,
  and `**/readonly-*`.
  `pants --no-pantsd export-codegen //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture`
  runs it over `src/invalid` and `src/valid`.
- `.oxlintrc.no-useless-spread.fixture.json` and `.oxlintrc.prefer-spread.fixture.json` each enable one
  spread rule with explicit `env` and `plugins` for the spread and bridge tests.
- `.oxlintrc.readonly.fixture.json` enables the four `prefer-readonly-parameter-type` rules.
  `pants --no-pantsd export-codegen //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture-readonly`
  checks `src/readonly-valid.ts`,
  and `lint-fixture-readonly-invalid` checks `src/readonly-invalid.ts`.
  `lint-fixture-readonly-provenance` and `lint-fixture-readonly-catalog-free` print the diagnostics of
  `src/readonly-result-provenance-invalid.ts` and `src/readonly-catalog-free-invalid.ts`,
  whose plugin tests assert by count alone.

This package has no build or lint task:
its `mise.toml` leaves `lint` and `lint:types` commented out because the invalid fixtures intentionally
break rules and types,
and the root Oxlint configuration ignores `package/test-fixture/`.

## Adding a fixture

- For a `no-restricted-syntax` rule case,
  add `src/invalid/<rule>.ts` named for the rule,
  and `src/valid/<case>.ts` where an accepted shape needs a case of its own.
  A new rule also needs its name in `SUBSTANTIVE_RULES` or `BAN_DISABLE_RULES` in
  `package/oxlint-plugin/no-restricted-syntax/src/oxlint-no-restricted-syntax.unit.test.ts`.
  Mark a line that a test follows with `// expect: <rule>`.
- For a semantic readonly-effect case,
  add `src/readonly-<case>-invalid.ts` or `src/readonly-<case>-valid.ts` and assertions in the owning
  `prefer-readonly-parameter-type` unit suite.
  Keep the file inside the fixture `tsconfig.json`.
- For a symbol-description calibration row,
  add one description per line to the appropriate pass or fail text file,
  or to the borderline file when neither verdict applies.
  Update the `entries` array in `data/no-low-information-symbol-description.benchmark.html` to mirror the
  corpora and their derived fields;
  the benchmark page suite fails on any mismatch.
- Validate with the Pants targets:
  `pants --no-pantsd export-codegen //package/test-fixture/oxlint-no-restricted-syntax:lint-fixture`,
  `pants --no-pantsd export-codegen //package/oxlint-plugin/no-restricted-syntax:test.unit`,
  and `pants --no-pantsd export-codegen //package/oxlint-plugin/prefer-readonly-parameter-type:test.unit`.
  Each plugin task builds its package first.
