# Workload amend and switch reference corpus

Deterministic reference behavior of the TypeScript workload definitions in
`package/git-policy/cli/e2e/scenario-baseline-amend-fixture.ts` and
`package/git-policy/cli/e2e/scenario-amend-switch-fixture.ts`,
captured before the Rust port.

- Source revision:
  `63a2f3e1edf08e978d3cb8f015de90bc5863381d`.
- Last TypeScript change to either captured module:
  `ab3f51a3d008cded5b1ab94725d0af7c22eb5ccc`.
- Captured with Node `v26.15.1` and Git `2.56.1` on 2026-12-22.
- Each output file was generated twice in separate disposable roots,
  and the two output folders matched byte for byte.

## Files

- `repository_options.json`:
  complete `RepositoryOptions` for `baseline-amend`,
  `baseline-lint-staged`,
  `amend-during-commits` and `branch-switch-during-commit`
  for seeds `0`,
  `1` and `4294967295`,
  using the suite's per-scenario fork
  `createSeededRandom(deriveSeed({ seed, label: "<scenario>@2.56.1" }))`
  and its `repository` child fork.
  Seed file bytes use the Node `Buffer` JSON shape.
- `workload_cases.json`:
  actual `definition.run` results under sterile stand-ins,
  including returned expectations,
  rejection records,
  normalized ledger snapshots,
  wrapper invocations and real-Git invocations.
  Cases cover every assigned scenario on the recorded seeds,
  both moved and unmoved amend landings for `amend-during-commits`,
  and rejection paths for a failed setup commit,
  a refused amend attempt,
  a refused index attempt and a failed branch operation.

## Stand-ins

The capture used no live commit service and no host repository.
Each case ran in its own disposable root with isolated `HOME`,
`XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR`,
and the capture process unsets `DBUS_SESSION_BUS_ADDRESS`.

The wrapper program was a sterile stand-in outside the repository.
It recorded each invocation,
delegated commit work to real Git with hooks disabled and fixed dates,
serialized the concurrent amend case into a chosen deterministic order,
simulated the branch-switch refusal by declining the switch and the moved-branch commit,
and invoked the repository's scripted editor for the held commit.
Setup and observation Git commands also used a recording stand-in that delegated to
real Git with fixed dates and recorded the exact argument vectors and environments.
No worktree,
branch,
commit or service of the host or of this checkout was touched.

## Reproduction

1. Create the scratch capture folder with `fake_git.mjs` and `fake_real_git.mjs`.
2. Give every Node run its own disposable `HOME` and `XDG_RUNTIME_DIR`,
   and unset `DBUS_SESSION_BUS_ADDRESS`.
3. Import the TypeScript scenario modules with Node type stripping from the recorded source revision.
4. For each recorded seed,
   derive the scenario source,
   fork `repository`,
   call `definition.repository` and serialize `RepositoryOptions`
   with `JSON.stringify(value, null, 2)` plus one newline.
5. For each case,
   build the repository with the TypeScript fixture helpers,
   point `realGit` at the recording stand-in,
   point the wrapper environment at the sterile wrapper stand-in,
   run `definition.run`,
   and capture expectations,
   rejection,
   ledger snapshot and invocation logs.
6. Run the whole capture twice into separate output folders and compare with `diff -r`.

## Normalization limits

- Every disposable case root path is replaced by `<root>`.
- Every isolated forty-hexadigit object identifier is replaced by `<oid>`;
  distinct commits are therefore not distinguished in the fixture.
- `startedAt` and every `durationMs` are set to `0`.
- Ledger worktree entries,
  staged paths,
  attempts and auxiliaries are sorted;
  concurrent completion order is not part of the oracle.
- Wrapper and real-Git invocations are sorted,
  and their complete environments are sorted by variable name.
- Stand-in control variables are removed from recorded environments.
- The seed commit made during repository creation keeps its real timestamp,
  so later object identifiers vary between runs and are normalized as above.
- Rejection messages keep the captured Git refusal text for the named stand-in,
  not any live service wording.
