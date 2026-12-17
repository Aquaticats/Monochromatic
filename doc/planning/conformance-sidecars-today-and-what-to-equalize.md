# What the three conformance sidecars do today

Status:
unapproved and non-final.
Written 2026-12-17 by the coding agent of this run;
no owner accepted or rejected it and no reviewer checked it.
It records the three arrangements as they stand after `package/toml-edit/core.conformance` was created for issue 398,
what they agree on,
and what I would make equal.
Only the sidecar placement itself is settled:
rule `SBS` places a sidecar beside its package as `<package>.conformance`,
and the TOML editor's adapters and boundary test moved there on 2026-12-17.
The open choices issue 398 lists are recorded as open below.

## CSS: `package/css/core-edit.conformance`

- Corpus:
  curated TypeScript arrays inside `src/css.conformance.unit.test.ts`:
  valid cases carry source and expected top-level kinds,
  and invalid cases carry source and a message fragment.
- External model:
  category-modeled on tabatkins css-parsing-tests,
  not imported wholesale;
  the README explains that css-edit is stricter
  than spec error recovery and throws rather than recovering.
- Divergence record:
  README prose only.
- Amplification:
  fast-check embeds every valid case in generated structural contexts and trivia,
  default 150 runs,
  `CSS_EDIT_FUZZ_RUNS` overrides.
- Tests and tasks:
  `test:unit` runs both unit files;
  `src/css-conformance-suite-names.unit.test.ts` guards suite names.
  The package has no `test:conformance`,
  no `task.ts`,
  no fixture file,
  and no drift task.
- Updating the corpus:
  edit the TypeScript arrays by hand.

## JSONC: `package/jsonc-edit/core-ts.conformance`

- Corpus:
  local TypeScript arrays plus shared cases in `fixtures/jsonc-conformance.json`.
- External model:
  VS Code JSONC semantics (JSON plus comments and trailing commas,
  not JSON5).
- Divergence record:
  the fixture's `contract` object states shared rules,
  including `exactIdentityOnly` for the TypeScript package's IEEE 754 values;
  the Rust crate at `package/jsonc-edit/core-rust` reads the same fixture.
- Amplification:
  none in the conformance package;
  fast-check lives in the fuzz sidecar.
- Tests and tasks:
  `test:unit` discovers `src/jsonc.conformance.unit.test.ts`;
  `test:conformance` runs that file again directly;
  `test:shared-fixtures` compares SHA-256 digests of the canonical fixture and
  its byte-identical copy in `package/jsonc-edit/core-rust/fixtures/`.
  The package has no `task.ts`.
- Updating the corpus:
  edit the canonical fixture in the sidecar,
  copy it to the Rust crate,
  and let `test:shared-fixtures` reject drift.

## TOML: `package/toml-edit/core.conformance`

- Corpus:
  no in-repo corpus;
  the upstream `toml-test` release embeds the corpus and the task follows its latest GitHub release at run time.
  `src/decode.ts` and `src/encode.ts` are the runner adapters;
  `src/encode.unit.test.ts` guards malformed encoder input.
- External model:
  upstream `toml-test` for TOML 1.0 and 1.1,
  with no case skipped or allow-listed.
- Divergence record:
  none,
  because every upstream case must pass.
- Amplification:
  none in the conformance package;
  fast-check lives in the fuzz sidecar.
- Tests and tasks:
  `test:unit` runs `src/encode.unit.test.ts`;
  `test:conformance` resolves the latest runner release,
  verifies the published SHA-256 digest,
  logs its version,
  builds the runtime package,
  and runs both adapters for TOML 1.0 and 1.1.
  The package carries `task.ts` mirroring `mise.toml` because the push check calls it through `task-run` without mise.
- Updating the corpus:
  a new upstream release is picked up at the next run;
  no corpus edit is committed here.

## Where the three agree

- Each sidecar is a private,
  version `0.0.0` workspace package at `<package>.conformance`,
  with `README.md`,
  both licence texts,
  `tsconfig.json`,
  and the same lint,
  format and unit-test tasks.
- Each has valid and invalid cases,
  asserts them in a `*.unit.test.ts` file,
  and relies on a separate fuzz sidecar for property testing.
- None gates package completeness on a corpus-size floor or a category floor;
  each simply requires its chosen cases to pass.
- None records deliberate divergences in a machine-checked ledger except
  JSONC's `exactIdentityOnly` flag in the shared fixture JSON.

## What I would make equal

- **Placement**:
  already equal under `SBS`;
  keep every future conformance package a private `<package>.conformance` sidecar.
- **Task names**:
  give every sidecar a `test:conformance` task that runs its corpus,
  whether that is a local unit file,
  a shared-fixture suite,
  or an external runner.
  Keep `test:unit` as the file-discovery suite,
  and keep `test:shared-fixtures` only where two maintained implementations share a fixture copy.
  Today CSS has no `test:conformance`,
  JSONC's duplicates its unit file,
  and TOML's runs the external runner.
- **CI entry**:
  give every sidecar named by a push check a `task.ts` that mirrors its `mise.toml`,
  as the TOML sidecar has,
  so `task-run` works without mise.
- **Corpus files**:
  name an in-repo corpus test `<format>.conformance.unit.test.ts`
  and keep its cases in one canonical file;
  CSS and JSONC already follow the test-file name,
  while CSS keeps cases inline and JSONC keeps a JSON file.
  An external-runner package has no local corpus file and names its adapters
  for their runner roles,
  as TOML does.
- **Divergence records**:
  put deliberate divergences in one place beside the corpus,
  either a `divergences` list in the fixture JSON or a section in the sidecar README,
  with each entry naming the case and the reason.
  TOML's list stays empty because upstream failures are never skipped.
- **Updating a corpus**:
  keep a written update step in each README.
  For an in-repo corpus edited by hand,
  add a copy or drift check only when the same corpus is shared (as JSONC does).
  For an external runner,
  keep the resolved version logged and keep following the latest release.
- **Amplification**:
  keep fast-check amplification optional and owned by the fuzz sidecar,
  or at most an opt-in arm of a sidecar's corpus as CSS already has;
  do not make it required for a conformance package.
- **Coverage floor**:
  keep no corpus-size or category-coverage gate for package completeness;
  require every discovered case to pass instead.
