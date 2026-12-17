# test-fixture-css-imported

Test fixture package that exports CSS via `package.json` `exports` field.

The package is exports-only and declares no `main` entry.
The `exports` field declares these subpaths:
`@monochromatic-dev/test-fixture-css-imported/index.css` resolves to `src/index.css`,
which imports `src/mixin.css` and declares the `--primary`,
`--text` and `--border` custom properties,
so it provides the mixins and tokens;
`@monochromatic-dev/test-fixture-css-imported/mixin.css` resolves to `src/mixin.css`,
which provides only the mixins (`--flex-center`,
`--bold-text`,
`--card`) and reads the index tokens.
The package is consumed by `test-fixture-css-importing` to verify
cross-package CSS `@import` resolution through workspace package exports.
