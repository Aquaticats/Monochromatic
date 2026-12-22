# Scenario preparation reference corpus

Captured behavior of `package/git-policy/cli/e2e/scenario-setup-fixture.ts` and
`package/git-policy/cli/e2e/staging-one-at-a-time-fixture.ts` before their Rust port.

- Source checkout:
  `19c8ea515295aff8a610a5db84657ed54e8e2b7f`.
- Last TypeScript change to either captured module:
  `ad195bf39a3f2e870775a90c86a2a88e3bcdce5a`.
- Captured with Node v26.15.1 and `/usr/bin/git` 2.56.1 on 2026-12-22.
- Every case was generated twice in separate disposable roots and the two JSON files were byte-equal.

## Cases

- `scenario_setup_cases.json`:
  - `constants`:
    `ALL_HOOK_EVENTS`,
    `TRACE_MAX_CHANGES`,
    and the TypeScript
    `hookDisableArguments(ALL_HOOK_EVENTS)` vector used to confirm hook event selection.
  - `seedTracePaths`:
    empty seeds,
    two synthesized seed texts with exact committed and
    worktree bytes plus a bare-remote push,
    and a not-a-git-repository rejection that
    records the worktree write before Git fails.
  - `commitAmendBase`:
    a tracked path with the returned commit ID,
    parent,
    remote head,
    message and committed bytes,
    and a missing tracked path rejection with unchanged head.
  - `stagePartially`:
    a tracked path with exact staged index bytes,
    tail worktree bytes,
    and the auxiliary wrapper record,
    plus a failing wrapper `git add` that still marks
    the path staged and writes the tail.
- `staging_order_cases.json`:
  - a first staging command that throws and releases the second,
  - a held first command that blocks later queued commands until release,
  - a middle command that throws and still releases the third.

## Reproduction

1. Create a disposable root under the agent scratch folder with isolated `HOME` and
   `XDG_RUNTIME_DIR`,
   and unset `DBUS_SESSION_BUS_ADDRESS`.
2. Give the repository `realGit` path and the wrapper `PATH` entry an executable
   `git` stand-in that appends `{args, cwd, env}` to `E2E_CAPTURE_LOG` and then delegates
   to `/usr/bin/git`.
3. Build the repository with `git init --bare`,
   `git init --initial-branch=main`,
   `user.name=e2e`,
   `user.email=e2e@example.invalid`,
   `core.autocrlf=false`,
   an `origin` remote,
   a seed commit,
   and `push --set-upstream origin main`.
   Run every Git
   command with `GIT_AUTHOR_DATE` and `GIT_COMMITTER_DATE` set to
   `2020-01-01T00:00:00+00:00`,
   `GIT_CONFIG_NOSYSTEM=1`,
   `LANG=C`,
   and `LC_ALL=C`.
4. Call the TypeScript functions with `createSeededRandom(42)`,
   a fresh `createLedger()`,
   and the captured seeds or paths.
   Read the ledger snapshot,
   repository files,
   the staged index blob with `git show :<path>`,
   `git ls-files -z`,
   commit IDs,
   messages,
   and the invocation log.
5. Run the three `runInStagingOrder` cases with plain deferred promises and no timers.

## Normalization limits

- Every occurrence of the disposable root path is replaced by `<root>`.
- `ProcessOutcome.durationMs` is normalized to `0`;
  no other outcome field is changed.
- Ledger worktree entries are sorted by path because TypeScript `Promise.all` writes
  seed files concurrently and can insert their ledger entries in completion order.
  Single-path updates keep one entry,
  as the TypeScript `Map` does.
- Git commit IDs are deterministic through the fixed author and committer dates;
  no commit ID is normalized.
- `commitMessage` is the exact output of `git log -1 --format=%B`.
- Rejection messages include the captured Git stderr for the host Git release named
  above;
  the Rust controls replay the captured outcome through a recording stand-in
  where host wording could vary.
