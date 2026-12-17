# test-fixture-toml-edit

Reusable TOML fixture data for `@monochromatic-dev/toml-edit-core` tests.

The `src/valid/` directory contains TOML inputs expected to parse and round-trip
byte-for-byte in splice mode with the current `toml-edit` parser stack.
The prefixed files use the `toml10-invalid-toml11-valid-` token because they preserve
upstream invalid IDs 24 through 28 for syntax that TOML 1.0 rejected and TOML 1.1 accepts;
the invalid numbering is expected to skip those IDs.
The `src/invalid/` directory contains TOML inputs expected to throw `TomlEditError` during parse.

This private package declares no `exports` map; consumers read `src/valid/` and `src/invalid/` by relative path.
Valid fixture names are lowercase hyphenated words that name the concept and case;
the date-time family spells the concept `date-time` with a hyphen.

Tests read only files whose names end with `-input.toml`,
so a fixture named another way is ignored.
Each directory's fixture count is checked in `package/toml-edit/core/src/fixtures.unit.test.ts`,
by `EXPECTED_VALID_FIXTURE_COUNT` and `EXPECTED_INVALID_FIXTURE_COUNT`;
update the matching constant when adding or removing a fixture.

Fixture inputs have no single final-newline convention:
some end with a newline and some do not.
Trailing bytes are part of the tested input,
preserved by `-text` in `.gitattributes`;
keep each fixture's final byte as written and choose it deliberately for a new fixture.
