# @monochromatic-dev/third-party-notices-core

Writes the third-party license notice file of a program from cargo-about's JSON output,
the program's own license texts,
extra sections such as bundled assets or a runtime,
and a vendored Slint license text.
The music player desktop and Android apps and the system monitor all call it.

Status:
written by Claude,
unapproved and non-final.
The package tests and both programs' `notices` tasks are checked;
the system monitor's release workflow is not built yet.

## What it takes

`writeThirdPartyNotices` takes:

- `programName`,
  `programVersion` and `platforms`,
  which form the title;
- `intro` paragraphs;
- `projectLicenses`,
  the program's own license texts and their headings;
- `extraNotices`,
  sections printed before Slint by default,
  or after the Rust standard library when a section sets `afterRustStandardLibrary`;
- `slintLicense`,
  the vendored Slint license text and the words around its section,
  when the program uses Slint;
- `androidLibraries`,
  the licensee artifact report and collected NOTICE text,
  when the product is an APK;
- `crateDirectory`,
  `outputPath`,
  optional `features` and `skipFetch`.

The generator runs `cargo-about generate --format json --frozen --fail`,
checks every target in `about.toml` with `cargo tree --edges normal,no-proc-macro`,
adds the Rust standard library notice from the active `rustc`,
groups crates by license text,
and writes the file atomically.

Slint crates accepted under `LicenseRef-Slint-Royalty-free-2.0` are missing from cargo-about's texts,
so the generator verifies each crate's own license file against the pinned SHA-256 of the vendored copy
and writes the Slint section itself.

## Tests

```sh
pants --no-pantsd export-codegen //package/third-party-notices/core:test.unit
```

The tests cover the accepted-license and target parsers,
Cargo.toml version parsing,
text helpers,
section rendering,
the Slint checks,
and a full notice write against a fixture whose cargo-about,
cargo and rustc stand-ins are scripts.


## Lint suppressions

- `eslint/no-magic-numbers` in `src/commands.ts`,
  around `MAX_OUTPUT_BYTES = 256 * 1_024 * 1_024`:
  the rule at `package/config/oxlint/src/rule/style.ts:140` has no ignore entry for 1,024,
  and the value is one output cap sized for cargo-about's JSON (larger than the measured desktop notices file)
  rather than an arithmetic constant that a named variable would explain better.
  A named `MEBIBYTE_BYTES` constant still writes 1,048,576 and hits the same rule.
- `no-restricted-syntax/no-regex` in `src/format.ts`,
  inside `htmlToText`:
  the rule at `package/oxlint-plugin/no-restricted-syntax/src/rule/no-regex.ts` bans every regex literal;
  these patterns parse the Rust toolchain's fixed local `COPYRIGHT-library.html` notice,
  each is a single pass over that file with no nested quantifier,
  and no string-API equivalent keeps the tag vocabulary readable.
