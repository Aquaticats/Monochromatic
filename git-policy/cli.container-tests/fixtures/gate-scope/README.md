# Gate launch, main tip, unit, paths and retention fixtures

These files freeze the TypeScript behavior of the native gate launch group for issue 6360.
They were captured from commit `2d62fe86f14607f7458401a242d814985ab8f450`.
The group covers the gate unit definition,
the main tip relaunch and the checks beside it,
the launch CLI,
path and environment answers,
option and cap refusal paths,
image retention and replaced image removal,
and the bounded command runner.

## Sources

- `package/git-policy/cli/bin/native-gate-launch.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-main-tip.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-unit.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-unit-name.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-paths.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-start.ts`.
- `package/git-policy/cli/bin/native-gate-replaced-image.ts`.
- `package/git-policy/cli/bin/native-image-retention.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-arguments.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-caps.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-run.ts` and its unit test.
- `package/git-policy/cli/bin/native-gate-checks-start.ts`.
- `package/git-policy/cli/bin/native-capped-scope-command.ts`.
- `package/git-policy/cli/bin/native-check-answers.ts` and its reader.

## Fixture groups

- `unit.json`:
  the gate task and exit-status marker,
  the gate shell command and full `systemd-run` start arguments,
  labels,
  unit names,
  local timestamps under fixed time zones,
  and their refusals.
- `paths.json`:
  the git deadline and promptless settings,
  the default log folder under home,
  worktree and log paths,
  file kinds over disposable folders,
  the checkout search skipping a worktree marker file,
  and repository,
  log folder and worktree environment answers.
- `options.json`:
  option parsing,
  repeated flags,
  whole numbers,
  deadlines,
  gate caps and their refusal sentences,
  and check scope caps.
- `retention.json`:
  local image listing parsing,
  unnamed image checks,
  images to remove,
  and the printed result of replacing one gate image over a fake podman.
- `checks-start.json`:
  the checks unit constants and arguments,
  the written start record bytes,
  the printed lines and the refused start result.
- `start.json`:
  starting one gate unit over a disposable worktree and a fake `systemd-run`,
  including print filtering and the label,
  missing package and refused start branches.
- `run.json`:
  bounded command outcomes,
  timeout,
  start failure,
  refusal text and step names over a native stand-in argument shape.
- `launch.json`:
  the launch CLI over disposable repositories and a fake `systemd-run`.
- `main-tip.json`:
  the main tip CLI over disposable Git repositories and a fake `systemd-run`,
  covering the clean move,
  dirty worktree refusal,
  refused gate start,
  refused checks start,
  positional refusal and an unreadable main commit.

## Parsed versus accepted as evidence

The fixtures are reference behavior for the Rust port and are not proof records of a real gate.
No fixture starts a real unit,
container,
machine or remote action.
The fake `systemd-run` and fake `podman` exist only in the disposable capture scratch.
The fake outputs are stand-in sentences,
not claims about real systemd or podman behavior.

## Normalization

Two complete captures into separate directories were compared with `diff -r` and were byte identical.

- Every disposable scratch root is recorded as `<root>`.
- Dynamic unit stamps matching an ISO 8601 basic second timestamp are recorded as `<stamp>`.
- In `main-tip.json`,
  the captured main commit is recorded as `<main-sha>` and the prior gate commit as `<gate-sha>`.
- In `paths.json`,
  unreadable parent diagnostics keep the sentence before the colon and end with `<runtime-error>`.
- In `run.json`,
  a refused start keeps the sentence before the colon and ends with `<start-error>`.
  The timeout case compares no elapsed time.
- In `checks-start.json`,
  `start.json`,
  `launch.json` and `main-tip.json`,
  the fake program records each argument array unchanged except for the placeholders above.
- The timeout case uses a 300 ms bound and checks only the outcome shape.

No host name,
machine identifier,
address,
random identifier or capture time appears in a fixture.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`checks-start.json` and `main-tip.json` were edited over their parsed JSON,
not recaptured:
`recordedCheckTasks` and every `startedRecordText` lost the third check,
and the checked answers lists in `checks-start.json` lost the third entry.
The remaining `test.unit` and `lint.types` entries are unchanged.

## Limitations and gaps

- The capture used a fake `systemd-run` and a fake `podman`.
  Real unit queuing and real container image removal are outside this corpus.
- The capture runs plain `git` in a disposable repository under the scratch root.
  It sets isolated `HOME`,
  `XDG_RUNTIME_DIR`,
  `TMPDIR`,
  `GIT_CONFIG_NOSYSTEM` and `GIT_CONFIG_GLOBAL`,
  and unsets `DBUS_SESSION_BUS_ADDRESS`.
- The local stamp cases pin a time zone for each captured call.
  The Rust port computes the stamp for the host's own local zone in production;
  pure formatting is checked against the captured offsets.
- The output past the command runner's capture limit is not a stored case.
  The reference error sentence for a start failure is normalized.
- No TypeScript generator is committed.

## The checks as one Pants command each

On 2026-12-25 the check list and start records of `checks-start.json` and `main-tip.json` were edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``checks-start.json` and `main-tip.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.
