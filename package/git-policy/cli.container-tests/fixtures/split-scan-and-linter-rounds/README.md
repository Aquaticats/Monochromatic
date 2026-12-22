# Split scan and linter rounds reference fixtures

Status:
unapproved and non-final.
This corpus freezes the TypeScript behavior of round four's call-shape
reading and round two's linter reading before any Rust port edit.

## Boundary and revision

The capture ran at repository commit
`66113721af6f77512e14ffd87a215a8da8c31e95`.
`index.json` records each captured TypeScript source with its byte count,
SHA-256 digest and last changed commit,
and each fixture data file with its byte count and digest.
Markdown pages are not hashed because their line wrapping is formatter-owned.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-call-and-byte-readings.ts`;
- `the-crate-split-rounds-left-linter-reading.ts`;
- `the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts`;
- the round two and round four named cases of
  `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`.

The behavior also reaches these dependencies under `package/git-policy/cli/bin/`:

- `the-crate-split-rounds-left-code-scans.ts`;
- `the-crate-split-rounds-left-declarations-in-a-text.ts`;
- `the-crate-split-rounds-left-lines.ts`;
- `the-crate-split-rounds-left-reading.ts`;
- `the-crate-split-rounds-left-sources.ts`;
- `the-crate-split-rounds-left-lifted-libraries.ts`;
- `the-crate-split-rounds-left-names-of-a-lifted-package.ts`;
- `native-verification-process.ts`;
- `source-tree-files.ts`.

Existing Rust modules already cover the shared reader types and the
scanning helpers:
`split_placement_inputs`,
`split_syntax_in_code_scans`,
`split_syntax_in_code_declarations`,
`split_syntax_in_code_lines`,
`split_lifted_crate_names_lifted_libraries`,
`split_lifted_crate_names_library_names`,
`split_lifted_crate_names_standing_packages` and
`base_image_command_process`.
This corpus records only the round four and round two contracts that bind them,
and does not repeat their frozen helper fixtures.

## Fixture groups

- `pure-cases.json`:
  cases whose input is a `CrateSources` record and whose expected value is the
  exact `RoundReading` from `roundFour`.
- `bases/<base>/`:
  shared disposable fixture trees.
  Every sample file carries the `.fixture` suffix,
  which the Rust materializer strips into a disposable folder.
- `cases/<case>/case.json`:
  one request and its normalized expected outcome.
  A case names its `base`,
  optional overlay files under `files/`,
  paths to `remove`,
  `directories` to make,
  paths to make `unreadable`,
  and symbolic `links` to create.
  A `roundTwo` case also records the linter `program` kind,
  the captured `arguments` and the captured linter `response`.
  Success outcomes carry `ok` and `value`;
  rejections carry `ok`,
  `error.name`,
  `error.message`,
  and `error.code` or `error.path` when Node supplies them.

The corpus covers:

- round four with all five call shapes,
  each shape absent on its own,
  shapes only in comments or literals,
  the after-stop trait and parameter spellings,
  the count taken from `sources` rather than `texts`,
  and the tree walk over nested and non-Rust files;
- `foldersHandedToTheLinter` with no decision file,
  a manifest that declares no package,
  a missing manifest,
  lift order,
  nested sources,
  a symbolic link,
  a manifest that is a directory,
  and an unreadable manifest;
- `roundTwo` with real `monochromatic-lint` answers captured from the three
  lifted-package cases,
  the four named linter controls,
  processing failures,
  over-budget listings,
  other-rule findings,
  invalid JSON,
  non-object JSON,
  missing or non-string finding fields,
  mixed valid and invalid lines,
  a signalled linter,
  missing configuration,
  no Rust sources,
  no lifted decision,
  a missing linter program,
  and an unreadable lifted manifest.

The captured TypeScript named tests are preserved as Rust test names:

- `does not read done when a lifted package holds a file over the code-line
  budget, and names that file`;
- `reads done with a count over both folders when the lifted package holds no
  file over the budget`;
- `reads a package whose manifest declares no package as not there, and counts
  the crate alone`;
- `keeps the tool failure of a linter that exited 2 writing nothing, and names
  the folders it was handed`;
- `round 2 reads the linter answering with a processing failure, which is the
  shape this repository has`;
- `round 2 does not read done when the linter exits 2 with nothing on its
  output`;
- `round 2 says the count is unknown when the linter itself failed, and never
  that no file is over the budget`;
- `round 4 reads done when only the trait is renamed and the parameter the
  action is handed by stands`;
- `round 4 reads done when only the parameter is renamed and the trait the
  action is built as stands`;
- the after-stop action rename that reads round four not done;
- the round four unread-clause ending.

## Normalizations and stability

- A disposable fixture root in a path,
  argument or message is recorded as
  `<root>`.
- Operating system error detail is recorded as `<os-error>`;
  the Node error code and path remain.
- A stand-in linter response uses the placeholder `<ROOT>`,
  recorded as `<root>` in the fixture.
- No timings,
  process identifiers,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate disposable fixture roots and separate
  output directories.
  `diff -r` reported no difference between the two corpora.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The committed JSON corpus and `index.json` are the durable oracle.
- For `roundTwo` cases with a stand-in linter,
  the capture script ran a disposable Node stand-in and recorded its argv and
  response;
  the stand-in script itself is not committed.
  The Rust tests inject the same captured response through the public
  `LinterRunner` seam and check the requested argv.
- The real linter cases recorded the captured response from
  `monochromatic-lint` on the fixture tree.
  The Rust tests replay that captured response and do not start the host
  linter,
  Node or any checkout path.
- The linter start-failure case uses the default shared supervisor runner with
  a missing program path in the Rust tests.
  The thirty-minute deadline branch and a real linter success run are not
  started by the Rust tests;
  the deadline mapping belongs to the already ported shared command runner.
- The TypeScript helper scanners and lifted-library readers have their own
  committed corpora;
  this corpus exercises them through the two round readings instead of
  freezing a second copy of their cases.
