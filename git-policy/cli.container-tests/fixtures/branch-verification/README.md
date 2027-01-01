# Branch verification reference fixtures

Status:
unapproved and non-final.
This corpus freezes the TypeScript behavior of the rented branch check before any Rust port edit.
The captured source revision is `9f34c2218c4869e9604c78d8e259c06ed90975a5`.

## Boundary

`cases.json` records 148 cases across these TypeScript modules:

- `package/git-policy/cli/bin/native-rented-branch.ts`
- `package/git-policy/cli/bin/native-rented-branch-branching.ts`
- `package/git-policy/cli/bin/native-rented-branch-cleanup.ts`
- `package/git-policy/cli/bin/native-rented-branch-landing.ts`
- `package/git-policy/cli/bin/native-rented-branch-lines.ts`
- `package/git-policy/cli/bin/native-rented-branch-mask.ts`
- `package/git-policy/cli/bin/native-rented-branch-settings.ts`
- `package/git-policy/cli/bin/native-rented-branch-step.ts`
- `package/git-policy/cli/bin/native-rented-branch-task.ts`
- `package/git-policy/cli/bin/native-rented-branch-worktree.ts`

The cases cover the terms of these TypeScript test files:

- `package/git-policy/cli/bin/native-rented-branch.unit.test.ts`
- `package/git-policy/cli/bin/native-rented-branch-lines.unit.test.ts`
- `package/git-policy/cli/bin/native-rented-branch-mask.unit.test.ts`
- `package/git-policy/cli/bin/native-rented-branch-settings.unit.test.ts`

Groups:

- `lines` and `mask`:
  printed lines,
  Python representations,
  masking,
  failure names,
  summaries and step judgement.
- `settings`:
  the settings file shape,
  defaults,
  compiled patterns and every rejection sentence.
- `task`:
  action spelling,
  log names,
  create-log tail and account-full answers.
- `worktree` and `branching`:
  worktree listing,
  add,
  remove,
  clean check,
  merge,
  head,
  push and publication wait.
- `landing`:
  landing command words,
  log path,
  ordering,
  masking and empty-program refusal.
- `step`:
  one rented step with green,
  red,
  account-full wait,
  create log and deadline paths.
- `cleanup`:
  prefix listing and machine cleanup through the resolved backend.
- `main`:
  end-to-end branch checks with injected step and landing runners against a disposable real Git repository and a stand-in `mvm`.

## Normalizations and limits

- Disposable fixture root paths are replaced with `<root>`.
- The running Node executable path in landing command words is replaced with `<node>`.
- Printed timestamps come from fake clocks with `TZ=UTC`.
- The two-machine main case records sorted action-to-slot mapping instead of concurrent line order.
- Settings JSON parse and regular-expression compile error details after their fixed sentence prefix are recorded as `<runtime-error>`.
- No real rented machine,
  provider,
  network,
  credential or system unit was used.
- The TypeScript generator is not committed.
- The fake `git` and `mvm` programs exist only in the disposable capture folder.
- The main cases use a disposable local Git repository and bare origin under the capture scratch folder.
- Unsupported JavaScript regular-expression syntax beyond the captured known patterns is a port limitation because the `regex` crate is not declared in this package.

## Reproduction

See `REPRODUCE.md`.
