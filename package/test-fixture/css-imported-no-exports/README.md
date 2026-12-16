# test-fixture-css-imported-no-exports

Test fixture package that exposes CSS without an `exports` field in `package.json`.

Identical content to `test-fixture-css-imported`,
but consumers must resolve files through direct `src/` paths instead of named exports:
`src/index.css` imports `src/mixin.css` and declares `--primary`,
and `src/mixin.css` provides the mixins (`--flex-center`,
`--bold-text`,
`--card`).
Paired with `test-fixture-css-importing-filepath` to verify that CSS `@import` resolution works
for a dependency without an `exports` map when the consumer imports direct `src/` paths
(namely `@monochromatic-dev/test-fixture-css-imported-no-exports/src/index.css` and
`@monochromatic-dev/test-fixture-css-imported-no-exports/src/mixin.css`).
The package declares no `main` either,
because its consumer never imports it by its bare name.
