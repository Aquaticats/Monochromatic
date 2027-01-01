# Scenario expectation reference fixtures

These files are the TypeScript oracle for the scenario expectation helper `amendLandedSafely` in
`package/git-policy/cli/e2e/scenario-expectation-fixture.ts`.

## Boundary and revision

The corpus was captured from TypeScript at revision `19c8ea515295aff8a610a5db84657ed54e8e2b7f`,
the checkout from which the capture ran.
The captured files are:

- `package/git-policy/cli/e2e/scenario-expectation-fixture.ts`
- `package/git-policy/cli/e2e/scenario-outcome-fixture.ts`
- `package/git-policy/cli/e2e/git-read-fixture.ts`
- `package/git-policy/cli/e2e/repository-fixture.ts`

The capture ran with Node `v26.15.1` and Git `2.56.1`.

The fixture file is `scenario-expectations.json`.
It holds 23 captured `amendLandedSafely` calls:

- non-zero amend exit returning the accepted expectation without reads,
- zero commits and two commits carrying the amend token,
- in-place replacement with a kept-by-base path that changes against the parent,
- wrong landed bytes,
  an absent landed path,
  a change of no selected path,
  a captured deletion that matches,
  and a captured deletion whose landed bytes are present,
- a moved branch landing that holds,
  changes an unselected path,
  has wrong bytes,
  and sits on a parent not reached from the requested base,
- a child of the requested base,
  a root landing where the base had a parent,
  an unselected path against the requested base,
  and a different invocation base,
- a selected path without a captured entry,
- a root-commit replacement,
- merge-parent landings against a root base and a merge requested base,
- rejections from a repository without Git and an invalid requested base.

## Reproduction steps

Run Node with type stripping from the repository root and import
`amendLandedSafely` from the captured TypeScript module.
Build one disposable Git repository per case under the run's scratch folder with isolated `HOME`,
`XDG_CONFIG_HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C`,
`LC_ALL=C`,
an explicit `PATH`,
and no session bus address.
Run every Git command through `/usr/bin/git` with arguments,
never a shell.
The capture made the recipe commits with the host clock and never set `GIT_AUTHOR_DATE`,
`GIT_COMMITTER_DATE` or `--date`.
Run the capture twice into separate folders and compare each output file with `cmp`.
The two captures matched byte for byte.
The capture script is not committed because this file and its JSON are the durable oracle.

## Normalization limits

Only the following values are normalized:

- every recipe commit object ID in expected detail and error text is replaced
  with `commit:<recipe name>` from the recipe operation that created the commit;
- the disposable case root is replaced with `<caseRoot>` where it appears in error text,
  though no captured expected text holds one.

The fixture keeps no timing,
temporary path,
host name,
user identifier or commit timestamp.
Commit object IDs do not appear in inputs or expected outputs,
so the recipe rebuilds the same symbolic repository on another run.

## Covered behavior

The corpus covers the read path of `amendLandedSafely`:

- the early return on a non-zero amend exit;
- the token lookup flags and parsing of commit and parent lines;
- requested base parent reading through `rev-list --parents --max-count=1`;
- ancestry and changed-path reads against the observed parent and requested base;
- captured and landed byte comparison,
  including deletions and absent trees;
- the delegated `amendLandingVerdict` checks for replacement,
  moved landings,
  scope,
  bytes,
  parent shape and invocation base;
- rejection text from failed Git text reads.

The verdict itself and the outcome predicates are captured separately in
`fixtures/concurrent-catalog/behavior-cases.json` and `expectation-cases.json`.

## Limitations

- No concurrent amend race,
  service or wrapper invocation is captured here.
- The repository recipe covers one main worktree and no linked worktree,
  signing or hooks.
- Rejection cases cover failed `git log` and `git rev-list` text reads;
  other read methods are not reached by those failures.
