# Split library source rounds reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360.

This corpus freezes the lifted library source reader and rounds one,
six and twelve of the crate split before the Rust port.

## Boundary and revision

The assigned source state is `9c793d149739949f0625f0e2066e4bed260034a3`.
The capture ran at repository commit
`86929d2c810ddc67e06ae1cf30f467a7d29a8f37` with Node `v26.15.1`.

The assigned TypeScript files are:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-code-readings.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-six-over-the-lifted-packages.unit.test.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-twelve.ts`

`index.json` records the assigned and supporting TypeScript source files,
their byte counts and SHA-256 digests,
the capture revision,
the case count and each fixture data file's digest and size.
Living Markdown files are not hashed.

## Captured operations and cases

Every case lives under `trees/<case-name>/` with a `case.json`.
The materializer copies the tree into a disposable folder,
strips `.fixture` from each stored file name,
creates recorded symbolic links and applies recorded modes.
It then runs one operation:

- `roundSix`:
  reads crate sources,
  then runs `roundSix` over the crate and the standing lifted packages.
- `roundOne`:
  reads crate sources,
  then runs `roundOne` over the declarations.
- `roundTwelve`:
  reads crate sources,
  then runs `roundTwelve` over the ledger folder and lifted packages.
- `liftedReading`:
  runs `readLiftedLibrarySources` and `liftedLibraryFilesOf`.

The seven named TypeScript tests of
`the-crate-split-rounds-left-round-six-over-the-lifted-packages.unit.test.ts`
are captured as:

- `round-six-lifted-module-re-export`
- `round-six-lifted-clean`
- `round-six-lifted-root`
- `round-six-crate-root`
- `round-six-folder-index`
- `round-six-no-package`
- `round-six-no-declared-package`

Additional cases cover the branches the assigned TypeScript tests and the
called rounds use:

- round six over a package folder with no manifest,
  a crate finding with no lifted package,
  invalid decision JSON,
  direct `uses/` filtering,
  a nested `uses/` file,
  a symlink not followed,
  multiple packages and files with ellipsis order,
  inline bodies and literals ignored,
  and unreadable crate or package sources.
- round one over all step 2 declarations,
  declarations split across files,
  a renamed copy-file change,
  a copy-file signature without `io::Error`,
  a name only in a comment,
  four absent changes,
  names only in comments and literals,
  and a crate with no sources.
- round twelve over an empty ledger with its guard,
  two ledger files with entries,
  a missing ledger folder,
  an empty ledger without a guard,
  a lifted package's own ledger,
  an empty package ledger,
  a nested ledger subfolder ignored,
  a missing program ledger folder with a package ledger,
  and unreadable ledger or package files.
- lifted source readings over two libraries in lift order,
  a missing package folder,
  a manifest that declares no package,
  a missing decision,
  invalid decision JSON,
  a `uses` symlink,
  and unreadable manifests or sources.

The `round-six-over-the-lifted-packages` named TypeScript tests map to Rust
tests of the same coverage in
`tests/split_library_source_rounds_reference_corpus.rs`.
The captured round one and round twelve readings preserve the exact printed
reason sentences and rejection evidence.

## Normalizations and limits

- A disposable fixture root in a path or message is recorded as `<root>`.
- Operating system error detail is recorded as `<os-error>`,
  while the Node error code and path remain.
- Stored sample files carry the `.fixture` suffix so ignored component names
  and source extensions keep the corpus tracked in a fresh checkout.
- No timings,
  process identifiers,
  host names or machine addresses appear.
- The TypeScript capture generator is kept only in the run scratch and is not
  committed.
- The capture ran twice into two separate output and fixture-root directories.
  `diff --recursive` reported no difference between the two corpora.
- The Rust tests read only committed fixtures and never this checkout's
  TypeScript or a Node runtime.

Existing coverage stays in its own groups:
`fixtures/split-placement-inputs` covers `split_placement_inputs` readers and
`fixtures/split-module-exports` covers inline module shapes and re-export
helpers,
including its recorded round six readings.
This group does not duplicate those frozen fixtures or helpers.

## Reproduction

See `REPRODUCE.md`.
