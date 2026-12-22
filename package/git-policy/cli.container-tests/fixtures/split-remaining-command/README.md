# Split remaining command reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360.

This corpus freezes the thirteen-round command of the crate split,
its `readEveryRound` reading,
its `lineOf` line printer and its command-line refusals before the Rust port.

## Boundary and revision

The capture ran at repository commit
`73aaa824c7045586738cd5319d9ea6e426156007`
with Node `v26.15.1`.

The assigned TypeScript files under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-predicates.ts`
- `the-crate-split-rounds-left-read-from-the-tree.ts`
- `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`

`index.json` records the source revision,
the captured operations,
the case names,
the assigned and supporting TypeScript source digests,
and each fixture file's digest and size.
Living Markdown files are not hashed.

## Captured operations and cases

Every case lives under `cases/<case-name>/case.json`.
A case names the shared tree `bases/end-state/`,
optional overlay files under `cases/<case-name>/files/`,
and removed paths applied at materialization time.
Every stored sample file carries the `.fixture` suffix,
which the materializer strips into a disposable folder.
Each case records the compact set of TypeScript `it` names it covers in `tsCases`.

A case records:

- the normalized linter program and response its round two reads,
  either the default `monochromatic-lint` answer or the recorded stand-in answer;
- the thirteen normalized round readings;
- the numbers of rounds not done;
- the thirteen printed round lines and their summary;
- the command exit status;
- for default-linter cases,
  the actual TypeScript command output captured against the same tree.

`pure-cases.json` freezes the two direct `lineOf` controls:
a done reading with zero count,
and a reading whose tool failed.

`cli-cases.json` freezes live command-line behavior:
the `--help` and `-h` refusals,
an unknown option,
a positional word,
a missing option value,
an ambiguous value,
repeated options in both spellings,
a positional after `--`,
fixture paths for a tree with the linter absent,
a planted broken lifted-library list,
and a relative `--repository` path.

## TypeScript test coverage

The capture covers the tested `it` cases of
`the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`:

- the untouched fixture,
  the empty ledger,
  the unread-part endings,
  the round seven sidecar and group-file counts,
  and the command exit zero case share `cases/unplanted`;
- the index-item file-rule control is `cases/round-3-index-item-file-rule`;
- both stand-in linter controls are
  `cases/round-2-linter-answers-processing-failure` and
  `cases/round-2-linter-silent`;
- the two-ledger round twelve control is `cases/round-12-two-ledgers`;
- every planted fault and every closed gap is its own `cases/planted-*` or
  `cases/closed-gap-*` case;
- the lifted-library byte-test site is `cases/round-8-library-site`;
- the two round four spellings are
  `cases/round-4-trait-renamed` and
  `cases/round-4-parameter-renamed`;
- the planned command refusals and fixture paths are in `cli-cases.json`.

The two TypeScript controls that read this checkout rather than a fixture
are not frozen as trees here:
the absence of the four dead `uses/` links and allow-list lines,
and round nine's count difference with those four lines written back.
Their live probe results belong in the port report,
while the Rust tests keep fixture-based controls for round nine's count relation.

## Relative position and existing coverage

The merged tree already covers the shared reading types,
constants and guard in `split_placement_inputs`,
all thirteen concrete round readers in their split groups,
the library and file placement readers,
the round five reader,
and the command-line refusal helpers in `gate_verdict_arguments`.
This corpus adds the integrated command behavior that those groups did not freeze.

## Normalizations and limits

- A disposable fixture root in a string or path is recorded as `<root>`.
- A JavaScript or Rust JSON parser detail after `is not valid JSON: `,
  up to the following `;`,
  `)` or line end,
  is recorded as `<json-error>`.
- Stored sample files carry the `.fixture` suffix
  so ignored component names and source extensions keep the corpus tracked
  in a fresh checkout.
- The TypeScript capture generator stays in the run scratch and is not committed.
- Stand-in linter shell scripts are not stored in the corpus;
  their captured status and streams are in `case.json`,
  and the Rust tests inject the recorded answer through the linter runner seam.
- No timings,
  process identifiers,
  host names or machine addresses appear.
- The capture ran twice into separate output directories,
  and `diff --recursive` reported no difference.
- The Rust tests read only committed fixtures and never Node or this checkout.
- One existing-reader difference is mapped by name in the Rust tests:
  `round-thirteen-program-file-count-drops-old-index-and-test-target-sidecar`.
  The merged round thirteen reader calls `files_of_the_two_sides`,
  which passes no folder file map to the placement reading,
  so it reports two fewer program files on the end-state fixture (13 instead of 15)
  and fewer on this checkout (4136 instead of 4805).
  Every other reading field and printed line matches the TypeScript oracle exactly.
- The current-checkout TypeScript probe found the four dead `uses/` links absent,
  the folder allow list with no entry,
  and round nine's count rising by four with the four dead lines written back.
  The Rust fixture control reproduces the count relation.

## Reproduction

See `REPRODUCE.md`.
