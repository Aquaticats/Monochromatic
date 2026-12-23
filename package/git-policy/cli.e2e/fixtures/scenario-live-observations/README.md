# Scenario live observation reader reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust live observation reader port.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for the TypeScript read paths the live observation reader adapts:

- `package/git-policy/cli/e2e/git-read-fixture.ts`
- `package/git-policy/cli/e2e/observation-fixture.ts`
- `package/git-policy/cli/e2e/observation-fixture-the-observations.ts`
- `package/git-policy/cli/e2e/observation-attempt-fixture-the-attempt-parts.ts`
- `package/git-policy/cli/e2e/push-notice-fixture.ts`
- `package/git-policy/cli/e2e/push-rejection-fixture.ts`
- `package/git-policy/cli/e2e/process-fixture.ts`
- `package/git-policy/cli/e2e/leftover-fixture.ts`
- `package/git-policy/cli/e2e/worker-fixture.ts`
- `package/git-policy/cli/e2e/repository-fixture.ts`
- `package/git-policy/cli/e2e/repository-model-fixture.ts`
- `package/git-policy/cli/e2e/ledger-fixture.ts`

The capture covers read history,
tree bytes,
ancestry,
changed paths,
first-parent chains,
three-way merges,
checked Git text,
settled process outcomes,
checked command bytes,
worktree reads,
recursive common-directory listings,
leftover classification,
push rejection surfacing,
push notice display,
leftover read errors and complete run observation assembly.
Settlement waiting is captured by the scenario claim settlement group,
not here.
No live checkout,
service,
network or real user state is used.
Every Git command runs in a disposable fixture under the capture run's scratch tree with its own `HOME`,
isolated `XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C`,
`LC_ALL=C`,
no session bus address and plain real Git at `/usr/bin/git`.

## Captured revision

Captured from the checked-out tree at `b10f477d443beeb6f903828f4caeb265ba246aed`.
The last changes to the captured TypeScript files are:

- `git-read-fixture.ts`:
  `75e8c15fd5999d391e687bddd43bc32b76a2be4a`
- `observation-fixture.ts`:
  `c8a5c30d661342654e448deb87025d4fad25e0e2`
- `observation-fixture-the-observations.ts`:
  `c8a5c30d661342654e448deb87025d4fad25e0e2`
- `observation-attempt-fixture.ts`:
  `ab3f51a3d008cded5b1ab94725d0af7c22eb5ccc`
- `observation-attempt-fixture-the-attempt-parts.ts`:
  `915faf3b3d72341dcb5ea68da30afcb14b246108`
- `push-notice-fixture.ts`:
  `7aed53446452e9592b83068b1e09c466ff06881a`
- `push-rejection-fixture.ts`:
  `7aed53446452e9592b83068b1e09c466ff06881a`
- `process-fixture.ts`:
  `36564f0129771d874ce07fedfc3d0597320bad44`
- `leftover-fixture.ts`:
  `05ebeceef77c305fc473a743cab99ed153af6618`
- `worker-fixture.ts`:
  `cb72400c00836a76cfc8d3cf4cce97a66eb006c3`
- `repository-fixture.ts`:
  `36564f0129771d874ce07fedfc3d0597320bad44`
- `repository-model-fixture.ts`:
  `a201a397940556aa4f8e19920090805da67d00b2`
- `ledger-fixture.ts`:
  `a9f7c49881f7e80dad14731384b115034468e8ac`

The capture ran with Node v26.15.1 and Git 2.56.1.
The capture driver stayed in the run's scratch folder and is not committed.

## Files

- `live_reader_cases.json`:
  the deterministic repository recipe,
  the controlled directory tree and every captured read case.
  The recipe builds one main repository with a root commit,
  a feature branch commit,
  a main commit with a leading newline message,
  and a local bare remote holding both branches.
  Files cover text,
  binary bytes with NUL and invalid UTF-8,
  an empty file and a nested path.
  Cases cover accepted values and rejected reads for every reader path,
  including missing executables,
  unknown commits,
  non-repository worktrees,
  a directory read as a file,
  a path below a file,
  a missing or regular-file common directory,
  and a notice path that is a regular file.
  The `observeRun` case records staged,
  leftover and worktree evidence from one real repository,
  and its missing-Git rejection.

## Reproduction steps

At the recorded revision,
run Node v26.15.1 with an uncommitted scratch script outside the repository.
Import the captured TypeScript modules by absolute `file://` path.
Create a disposable repository with `/usr/bin/git` in a scratch root and an
isolated complete environment as described in "Boundary".
Build the three commits with `--cleanup=verbatim --file`,
waiting past the commit second before the second and third commits.
Create the empty repository and non-repository folder,
the bare remote,
the controlled common-listing tree and the notice setups.
Resolve symbolic commit names to object IDs in inputs and replace them back with tokens in output.
Call each TypeScript function and catch thrown errors to record their message.
Serialize the document with two-space JSON indentation and a final newline.
Run the capture twice into separate roots and compare the two files with `cmp`.
The two captures matched byte for byte.

## Normalization limits

Only the following fields are normalized:

- Repository and environment paths use `<root>` placeholders.
- Commit object IDs use `<commit:name>` tokens derived from the repository recipe.
- `ProcessOutcome.durationMs` is recorded as `0`,
  because reads compare only `exitCode`,
  `signal`,
  `stdout` and `stderr`.
- Recursive common-directory entries are sorted with `localeCompare`,
  because filesystem listing order is not stable.
- The `observeRun` observation carries no paths or timings.

No timing,
temporary path,
host name,
user name or machine identifier is retained.
