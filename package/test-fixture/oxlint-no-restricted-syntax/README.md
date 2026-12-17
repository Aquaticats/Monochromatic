# test-fixture-oxlint-no-restricted-syntax

Test fixture for validating the `@monochromatic-dev/oxlint-plugin-no-restricted-syntax` rule set
and the semantic readonly-effect plugin's fixtures.

`type-fest` is declared here because `package/oxlint-plugin/prefer-readonly-parameter-type`
resolves it from this fixture package's installed tree in its
`type-fest-reachability.unit.test.ts` and suggestion tests; do not remove the dependency.
