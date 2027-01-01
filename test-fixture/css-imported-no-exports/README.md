# test-fixture-css-imported-no-exports

Test fixture package that exposes CSS without an `exports` field in `package.json`.

Paired with `test-fixture-css-importing-filepath` to verify that CSS `@import` resolution works
for a dependency without an `exports` map when the consumer imports direct `src/` paths
(namely `@monochromatic-dev/test-fixture-css-imported-no-exports/src/index.css` and
`@monochromatic-dev/test-fixture-css-imported-no-exports/src/mixin.css`).
`src/index.css` declares `--primary`,
`--text` and `--border`,
and `src/mixin.css` provides the mixins (`--flex-center`,
`--bold-text`,
`--card`) and reads the index tokens,
with no import between them so the consumer's second direct path is the only way the mixins
enter its build and its contribution is observable.
The package declares no `main` either,
because its consumer never imports it by its bare name.
