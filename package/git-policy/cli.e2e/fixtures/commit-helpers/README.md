# Commit helper reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the concurrent suite's
hook and editor helper programs.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These fixtures are the durable oracle for
`package/git-policy/cli/e2e/hook-program-fixture.ts`,
`package/git-policy/cli/e2e/hooks-ignored-fixture.ts` and
`package/git-policy/cli/e2e/editor-attempt-fixture.ts`.
They capture the current TypeScript answers on fixed inputs.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
All fixture input paths and paths cited in this file are repository-relative.
No host service,
live hook,
or real user state is part of the capture;
every Git command runs in a disposable fixture under the capture root with
its own `HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1` and no session bus address.

## Captured revision

Captured at the checked-out revision `ce365d5d720bc7de3d96568c809fa2a108bbd734`,
whose last change to the three named TypeScript files is
`cb72400c00836a76cfc8d3cf4cce97a66eb006c3`.
The capture ran with Node v26.15.1 and Git 2.56.1.

## Files

- `configuration.json`:
  the pure answers of
  `configHookName`,
  `hookDisableArguments`,
  `configHookArguments`
  and `editorOptions`.
  Invalid runtime words of `configHookName` are recorded as
  `runtimePassthrough`.
- `installation.json`:
  `installPrograms`
  for one tools directory,
  with relative return paths,
  installed names,
  file modes and file kinds.
- `program-behavior.json`:
  real invocations of the three installed Node programs.
  `hookProgram.cases` holds hook runs,
  `hookProgram.lintStagedCases` holds real Git repositories with
  `E2E_HOOK_MODE=lint-staged`,
  `holdingEditorProgram.cases` holds the holding editor,
  and `scriptedEditorProgram.cases` holds the scripted editor.
  Each case records its arguments,
  the extra environment variables it sets or removes,
  exit status,
  standard output and standard error,
  marker directory contents,
  message file contents,
  and the hook log lines.
  Lint-staged cases also record the repository worktree,
  staged and unstaged diffs,
  stash list and patch text.
- `hooks-ignored.json`:
  `hooksIgnored`
  for 10 canary log and stderr combinations,
  including rejected input,
  with exact expectation names,
  holds flags and detail strings.

## Reproduction steps

Run from the repository root in a disposable directory with an isolated `HOME`.
The full capture script stayed in the run's scratch folder and is not committed,
as the port protocol forbids committing the generator.
Its steps were:

1. Build the pure vectors by importing
   `hook-program-fixture.ts`,
   `editor-attempt-fixture.ts` and `hooks-ignored-fixture.ts` with
   `node --input-type=module-typescript`.
2. Call `installPrograms` on a fresh tools directory and record its returned
   paths and installed file modes.
3. Run each installed program with `env -i`-style environments built from
   `HOME`,
   `XDG_RUNTIME_DIR`,
   `PATH=/usr/bin:/bin`,
   `LANG=C`,
   `LC_ALL=C`,
   `GIT_CONFIG_NOSYSTEM=1`,
   the marker and log directories,
   and the case's token and mode variables.
   Rejected invocations remove the named variable.
4. For the lint-staged cases,
   initialise a disposable Git repository with a seed commit,
   stage or partially stage `file.txt`,
   run the installed hook with `E2E_HOOK_MODE=lint-staged`,
   then record the repository's diffs and stash list.
5. For barrier waits,
   start the program without a release,
   read its state while it is held,
   write the release file and wait for its exit.
6. For timed-out barriers,
   preload a clock whose `Date.now()` advances by one million milliseconds
   per call so the 120 second deadline is reached at once.
7. Run the whole capture twice into separate roots and compare the output with
   `diff -r`.
   The two runs matched byte for byte for every file.

The installed program paths in a new capture differ by the capture root,
the child process ID and the lint-staged patch file name.
Those fields are normalized as described below.
No TypeScript or JavaScript generator is committed beside these fixtures.

## Normalization limits

- Every occurrence of the capture root in paths,
  standard output and standard error is replaced by `<root>`.
  The checked-in fixtures are compared after the same replacement in Rust tests.
- The hook log's `pid` number is replaced by the string `"<pid>"`.
  The key order and every other byte of each JSONL line are kept.
- A lint-staged patch file name `lint-staged-<pid>.patch` is recorded as
  `lint-staged-<pid>.patch`.
  The patch file's text does not contain the process ID and is kept exact.
- Stack frames and Node's version banner are excluded from rejected program
  runs.
  A rejected run records only the thrown JavaScript error name and message,
  with the capture root and the checkout path replaced by placeholders.
  Rust helper executables print their own plain diagnostic on the same rejected
  inputs;
  the exit status and side effects before the failure are preserved,
  the diagnostic wording is not.
- The `canary-log-is-a-directory-is-rejected` case records the Node `EISDIR`
  error name and message.
  Its Rust equivalent is compared as a rejected result with the same read
  failure kind.
- No timing,
  duration,
  runtime version,
  user,
  host,
  or machine identifier appears in a fixture.
  The hook log's `cwd` is an absolute path under `<root>`.
  It is normalized through `<root>` and not timestamps.
- The 120 second barrier deadline is exercised in TypeScript through an
  injected clock.
  The Rust tests exercise the same branch through an injected monotonic clock,
  not a real 120 second wait;
  no workload measurement for that deadline is recorded in either source.

## Covered behavior

- `configHookName` for the four hook events and for invalid runtime words
  including empty text,
  uppercase and a space.
- `hookDisableArguments` for no events,
  one event and all four events,
  including argument order.
- `configHookArguments` for one event,
  all four events and a hook program path containing a space.
- `editorOptions` for a scripted editor with and without the trailer flag.
- `installPrograms` for directory creation,
  file names,
  returned paths and executable mode 0755.
- The hook program for each hook event,
  default event and token,
  an empty token falling back to `untokened`,
  JSON escaping of tokens with a quote,
  backslash and non-ASCII text,
  `commit-msg` appending its trailer and creating a missing message file,
  ignored extra arguments,
  a hold with a release already present,
  a hold that waits until release,
  a hold that times out,
  and rejected invocations with missing log directory,
  missing marker directory,
  missing message argument and a message file the append creates.
- The lint-staged hook mode for no changes,
  a staged change,
  a partially staged file whose unstaged diff is reapplied,
  and a Git start failure when PATH has no `git`.
- The holding editor for a present release,
  zero and negative and invalid maximum wait spellings,
  default token,
  writing a missing message file,
  a wait until release,
  and rejected invocations with missing message argument or marker directory.
- The scripted editor for trimming JavaScript whitespace including a byte order
  mark and no-break space,
  removing comment lines and preserving a CRLF line,
  keeping an indented hash line,
  an all-comment message,
  trailer enabled and the spellings that do not enable it,
  default token,
  missing message argument,
  missing marker directory,
  nonexistent message file,
  barrier timeouts at `editor-open` and `editor-written`,
  and holding and releasing at both points.
- `hooksIgnored` for an empty,
  missing and whitespace-only canary log,
  a canary log that ran,
  a trust warning,
  a wrong schema version,
  malformed and missing fields,
  no attempts,
  a directory in place of the canary log,
  and a sequence gap.
  It records the exact detail strings,
  including the 400 unit excerpts.

## Limitations

- The fixtures cover the three named modules and their helper programs,
  not the whole concurrent suite and not the wrapper.
- The Rust helpers replace the Node programs as real executables.
  Installed names therefore need not use the `.cjs` suffix of the capture;
  the Rust test compares the installed modes and relative layout through its
  own installation fixture and names the suffix difference.
- The TypeScript excerpt function slices 400 UTF-16 code units.
  A slice that cuts an astral character in the middle keeps a lone surrogate in
  JavaScript,
  which Rust `String` cannot hold.
  The Rust implementation keeps whole scalar values at that boundary and is
  tested on the recorded ASCII excerpts;
  this boundary is open.
- The TypeScript holding editor compares `Date.now()` with a number produced
  by `Number(text)`.
  The Rust helper implements the recorded spellings and common ECMAScript
  number forms;
  spellings beyond the recorded rows are not claimed byte for byte.
- The lint-staged Git commands have no timeout in TypeScript.
  The Rust helper gives each Git query a named ceiling and reports a timeout as
  a rejected hook;
  no workload measurement for that ceiling is recorded.
- This capture adds nothing about branch-suffixed push work IDs,
  claims or placement checks.
  Those findings belong to the wrapper and commit service,
  outside these helper
  programs and their fixture topic.
