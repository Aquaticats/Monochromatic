# test-fixture-css-importing

Test fixture whose `src/main.css` entry imports CSS from `test-fixture-css-imported` using
the `exports` field of `test-fixture-css-imported`'s `package.json` (`index.css`,
`mixin.css`):
`@monochromatic-dev/test-fixture-css-imported/index.css`,
and `@monochromatic-dev/test-fixture-css-imported/mixin.css`.

Exercises `@import` and `@apply` resolution across workspace package boundaries
to verify that the build toolchain correctly resolves export-mapped CSS paths;
`package/css/cli/src/build.unit.test.ts` holds the `exports field` arm that consumes `src/main.css`.
