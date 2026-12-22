# Split round five reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360 before the Rust port.

This corpus freezes round five of the crate split and its controls:
the declaration order,
the placement facts,
the dependency uses and the verdict sentence.

## Boundary and revision

The captured source revision is `d2cc40ed30093e6bcac3a66870dc0ccec9da41ae`.
The capture ran at that same commit with Node `v26.15.1`.
`index.json` records the assigned and supporting TypeScript source files,
their byte counts and SHA-256 digests,
the capture revision,
the case count and each fixture data file's digest and size.
Living Markdown files are not hashed.

The assigned TypeScript files are:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five.ts`;
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-the-reading.ts`;
- `package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts`;
- `package/git-policy/cli/bin/` +
  `the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`;
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`;
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`;
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`;
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`.

## Existing sibling coverage

The merged tree already covers these assigned TypeScript cases and helpers:

- `fixtures/split-placement-tree` and its direct TypeScript controls cover the
  placement data and tree producers,
  the five cases of `the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts`
  at the tree and module chain level,
  and the broken lifted libraries list case at the placement data level.
- `fixtures/split-file-placement` and `fixtures/split-placement-destinations`
  cover the placement and fault cases of
  `the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`.
- `fixtures/split-dependency-uses` covers the manifest dependency use reader
  behind the manifest cases and the lifted crate holdings reader.
- `fixtures/split-library-code-uses` covers the counted path readers and use categories.
- `fixtures/split-rust-path-tokens` covers the comment,
  literal and brace list scanners behind path beginnings and comment cases.
- `fixtures/split-library-source-rounds` covers the lifted library source reader
  and rounds one,
  six and twelve.

This corpus does not copy those frozen fixtures or helpers.
It captures the end-to-end round five reading that joins them.

## Captured operations and cases

Every case lives under `trees/<case-name>/` with a `case.json`.
The materializer copies the tree into a disposable folder,
strips `.fixture` from each stored file name,
creates the recorded symbolic link and applies recorded modes.
It then reads the crate sources and calls `roundFive`.

All fifty-six round five cases of the assigned TypeScript tests are captured:

- `the-crate-split-rounds-left-round-five-lists-inside-block-comments.unit.test.ts`:
  `round-five-comment-block-unclosed`,
  `round-five-comment-block-margin`,
  `round-five-comment-block-holds-another`,
  `round-five-comment-guard-glob`,
  `round-five-comment-guard-line`.
- `the-crate-split-rounds-left-round-five-path-beginnings.unit.test.ts`:
  `round-five-paths-own-crate`,
  `round-five-paths-super-program`,
  `round-five-paths-super-brace`,
  `round-five-paths-crate-brace`,
  `round-five-paths-glob-entry`,
  `round-five-paths-self-program`,
  `round-five-paths-sidecar`,
  `round-five-paths-macro`,
  `round-five-paths-below`,
  `round-five-paths-above`,
  `round-five-paths-unplaced`,
  `round-five-paths-unplaced-module`,
  `round-five-paths-nested-list`,
  `round-five-paths-no-list`,
  `round-five-paths-three-deep`,
  `round-five-paths-trailing-commas`,
  `round-five-paths-inner-trailing`,
  `round-five-paths-super-two-deep`,
  `round-five-paths-self-lines`,
  `round-five-paths-two-nests`,
  `round-five-paths-entry-self`,
  `round-five-paths-glob-in-list`,
  `round-five-paths-comment-list`,
  `round-five-paths-comment-unclosed`.
- `the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
  `round-five-manifest-own-name`,
  `round-five-manifest-renamed`,
  `round-five-manifest-workspace`,
  `round-five-manifest-dev`,
  `round-five-manifest-below`,
  `round-five-manifest-above`,
  `round-five-manifest-fuzz`,
  `round-five-manifest-absent`,
  `round-five-manifest-extern`,
  `round-five-manifest-alias`,
  `round-five-manifest-bare-use`,
  `round-five-manifest-renamed-file`,
  `round-five-manifest-spans-lines`,
  `round-five-manifest-shared-spans-lines`,
  `round-five-manifest-closes-on-its-line`.
- `the-crate-split-rounds-left-round-five-where-a-library-stands.unit.test.ts`:
  `round-five-standing-every-library`,
  `round-five-standing-program`,
  `round-five-standing-below`,
  `round-five-standing-folded`,
  `round-five-standing-own-and-above`,
  `round-five-standing-uses`,
  `round-five-standing-no-manifest`,
  `round-five-standing-none`,
  `round-five-standing-in-the-crate`.
- `the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts`:
  `round-five-path-declared-child-sibling`,
  `round-five-path-declared-child-bare`.
- `the-crate-split-rounds-left-placements-of-a-moved-file-a-split-file-and-a-sidecar.unit.test.ts`:
  `round-five-placement-lifts-broken`.

Six extra controls cover branches and rejection paths:

- `round-five-extra-manifest-only-no-source`:
  no library file but a manifest entry names the program.
- `round-five-extra-first-few-ellipsis`:
  four forbidden entries make the printed first few end in an ellipsis.
- `round-five-extra-rejection-missing-placement-data`:
  the placement data reader refusal is propagated.
- `round-five-extra-rejection-invalid-placement-json`:
  the JSON parse refusal is propagated.
- `round-five-extra-rejection-unreadable-manifest`:
  the manifest read refusal is propagated.
- `round-five-extra-rejection-unreadable-source`:
  the lifted source read refusal is propagated.

Each `case.json` records `sourceTest` for the cases derived from a named
TypeScript test and the normalized expected `RoundReading` or refusal.
The `round-five-standing-every-library` TypeScript test read the host
`the-libraries-the-split-lifts.json`;
its fixture freezes that decision file so the Rust test needs no host checkout.

## Rust implementation and public exports

The Rust implementation lives in these files under `src/`:

- `split_round_five_error.rs`:
  `RoundFiveError` with `name`,
  `message`,
  `code` and `path`,
  wrapping the placement data,
  placement and input
  refusals;
- `split_round_five_known.rs`:
  `KnownFile`,
  `KnownFiles` and `known_files_of`;
- `split_round_five_files.rs`:
  `NamedPaths`,
  `files_of_the_crate`,
  `program_roots_of` and `files_of_the_packages`;
- `split_round_five_found.rs`:
  `RoundFiveFound` with `new`,
  `add_manifest_use`,
  `add_file` and `forbidden`;
- `split_round_five_reason.rs`:
  `SOURCE_PLACES`,
  `UNREAD_STAND_ALONE`,
  `reason_of` and `done_of`;
- `split_round_five_reading.rs`:
  `round_five`;
- `split_round_five.rs`:
  the facade re-exporting `round_five`,
  `RoundFiveError`,
  `NamedPaths`,
  `RoundFiveFound`,
  `KnownFile`,
  `KnownFiles`,
  `SOURCE_PLACES`,
  `UNREAD_STAND_ALONE`,
  `done_of` and `reason_of`.

The binding signature is
`round_five(context: &ReadingContext, sources: &CrateSources)`
returning `Result<RoundReading, RoundFiveError>` from the shared reading
and placement records.

The Rust tests live in these files under `tests/`:

- `split_round_five_reference_corpus.rs`:
  the integration test binary;
- `split_round_five_support/split_round_five_fixture_tree.rs`:
  disposable fixture materialization,
  links and modes;
- `split_round_five_support/split_round_five_normalization.rs`:
  success and refusal envelopes and their normalizations;
- `split_round_five_support/split_round_five_runner.rs`:
  the round five replay and comparison;
- `split_round_five_support/split_round_five_index_cases.rs`:
  index digest,
  byte count,
  case list and case record checks;
- `split_round_five_support/split_round_five_manifest_cases.rs`:
  the fifteen manifest cases;
- `split_round_five_support/split_round_five_path_cases.rs`:
  the twenty-four path beginning cases;
- `split_round_five_support/split_round_five_comment_and_placement_cases.rs`:
  the five comment cases,
  the two path-declared child cases and the broken
  lifted list placement case;
- `split_round_five_support/split_round_five_standing_cases.rs`:
  the nine library standing cases;
- `split_round_five_support/split_round_five_extra_controls.rs`:
  the six extra branch and rejection controls.

Every committed case has one Rust test whose name is the case name with
hyphens replaced by underscores,
and whose doc comment quotes the TypeScript test it covers.

## Normalizations and limits

- A disposable fixture root in a string is recorded as `<root>`.
- The JSON parser detail after `is not valid JSON: ` is recorded as `<json-error>`.
- A JSON parse refusal keeps the `SyntaxError` name and records
  `<json-parse-error>` as its message.
- An operating-system refusal keeps its name,
  code and normalized path and records `<os-error>` as its message.
- Stored sample Rust sources,
  manifests and data files carry the `.fixture` suffix so ignored component
  names never hide an input in a fresh checkout.
- Arrays keep the TypeScript order.
- No timings,
  process identifiers,
  host names or machine addresses appear.
- Each capture ran twice into separate output and fixture-root directories.
  `diff --recursive` reported no difference between the two corpora.
- The repository formatter trims trailing blank lines in fixture manifests
  and adds a final newline to fixture JSON files after the capture;
  the committed `index.json` records the committed bytes and no value changed.
- The capture generator is kept only in the run scratch and is not committed.
- The Rust tests read only committed fixtures and never this checkout,
  Node or the host checkout.

Existing coverage stays in its own groups and is not duplicated here.
No network call,
container run,
host change or benchmark was performed.

## Reproduction

See `REPRODUCE.md`.
