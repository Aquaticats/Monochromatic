# Shared mutation plan reference fixtures

## Status

Unapproved and non-final reference corpus for issue 6360.
These files freeze the behavior of the shared mutation engine planning,
passes,
keys,
definitions and in-sequence scheduling modules before the Rust port.
The Rust crate's `mutation_plan_*` modules replay this corpus in its own tests.
No mutation campaign,
container,
service or host change was run to capture it.
The campaign pass scenarios use the package's stand-in Podman,
cargo and systemd programs only.

## Source revision and boundary

The corpus was captured from the TypeScript sources at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1` under Node `v26.15.1`.
Each JSON file names the TypeScript modules it freezes and one case list.

- `plan.json`:
  `parseLauncherOptions` and `planUnits` from
  `package/mutation-test/cli-cargo-mutants/src/plan.ts`,
  `package/mutation-test/cli-cargo-mutants/src/options.ts`,
  `names.ts`,
  `shell-body.ts`,
  `unit-environment.ts`,
  `systemd-run-arguments.ts` and
  `task-arguments.ts`.
- `shell-body.json`:
  `buildShellBody` with its shell quoting,
  loop shape,
  custom retry marker and attempt-count refusals.
- `unit-environment.json`:
  `buildUnitEnvironment` over launcher options with extra entries,
  missing PATH,
  empty PATH and a custom tag variable.
- `campaign-key-parts.json`:
  the key-part directory and identity behavior of `openCampaign` and
  `prepareAttempt` in
  `package/mutation-test/cli-cargo-mutants/src/campaign-attempt.ts`,
  plus `campaignKey` from `campaign-ledger.ts`.
  The assignment names a `campaign-key-parts.ts`,
  which does not exist in the captured TypeScript:
  its tests in `campaign-key-parts.unit.test.ts` exercise these modules.
- `campaign-passes.json`:
  `selectTestsArguments` and `skipBaselineArguments` from `campaign-files.ts`,
  and two-pass fixture campaign outcomes that observe
  `runPassOne` in `campaign-pass-one.ts`,
  `runTwoPasses` in `campaign-passes.ts`,
  `composeReport` and `cumulativeStatus` in `campaign-report.ts`
  and the resume records in `campaign-attempt.ts`.
- `in-sequence.json`:
  `mapInSequence` from `in-sequence.ts`,
  including order of starts and ends and rejection stopping later items.

`campaign-definition.ts` holds types only;
the manifest facts passed to its `manifest` hook are exercised through the
fixture campaigns' evidence files,
and the Rust definition structs carry those fields.

## Case shape

Every case has an `id`,
an `operation`,
its `input` and its `expected` outcome.
A case may also have a `setup` whose `files` are written under `<root>` before the operation runs.
Inputs name the full argument vector,
environment,
home and package directory where launcher options are parsed.

`expected` holds either:

- `ok` with `value`:
  returned plans,
  shell body text,
  environment entries,
  campaign key,
  normalized evidence directory,
  `campaign.json` text,
  prepared attempt record,
  evidence files,
  scored log,
  recorded container create arguments,
  or ordered results and events.
- `ok` false with `error`:
  the thrown error `name`,
  its Node `code` when one applies,
  and its `message`.

Campaign pass scenarios also record selected evidence files verbatim,
the stand-in's `scored.log` lines in scoring order,
and the arguments of each `podman create` call per fixture run.

## Normalizations

Only these values were normalized:

- The disposable fixture root path is replaced by `<root>`.
- A prepared attempt protocol file records `<root>` in its path where one appears.
- In the fixture campaign scenario,
  the build-context directory suffix made by `mkdtemp` is replaced by
  `fixture-context-<random>`.
- A fixture campaign's container create arguments are recorded per run,
  not as the cumulative call log of the fixture folder.
- The capture driver fixes the working directory at `/` while parsing launcher
  options that resolve paths against the current directory.
- `openCampaign` claim files named `campaign.owner.<generation>` are not part
  of the corpus,
  and no process id,
  clock reading or host name is recorded.
- Console output and diagnostic lines are not part of the corpus.

No input value,
file content,
list order,
count,
returned field or application error sentence was rewritten.

## Floors and limitations

- The campaign lock,
  claim files and legacy kernel lock of `campaign-lock.ts`,
  `owner-claim.ts` and `legacy-flock.ts` are a shared helper that is not ported
  here.
  `campaign-key-parts.json` captures key and identity behavior with the lock
  released,
  and the concurrency refusal of two live openers stays with that helper.
  The Rust opener takes the lock through a typed integration point.
- The fixture campaign scenarios capture normal completion,
  missed mutants,
  a timeout survivor,
  a stopped pass 1 and reruns.
  A two-pass campaign without a baseline proof is refused in `campaign-runner.ts`,
  outside this group.
- The shell body's execution under a real `sh` with stand-in `node` and `rg`
  programs is not captured in this corpus;
  only the exact body text and its rejection paths are.
  The TypeScript test suite keeps the shell execution controls.
- One capture run hit the fixture harness's 45 second program ceiling on the
  stopped-pass-one scenario while another worktree compiled Rust.
  Two subsequent full capture runs into separate folders were byte-identical,
  and this corpus comes from one of those stable runs.
- No real container,
  Podman call,
  systemd unit,
  network request or mutation campaign was started.

## Reproduction

The capture driver ran outside the repository under
`$HOME/temp/agent` with a disposable `HOME` and `XDG_RUNTIME_DIR` and
`DBUS_SESSION_BUS_ADDRESS` unset.
It imported the named TypeScript sources with
`node --experimental-strip-types`,
evaluated each case against the named operation,
and wrote the JSON files with two-space indentation and one trailing newline.
Two output folders produced by separate runs were compared with `diff -r`
and had no byte difference.
The capture driver is disposable and is not committed.

To replay one case against the TypeScript at the recorded revision:

1. Create disposable roots described by the case input.
2. Substitute `<root>` with the disposable root and run the operation named by
   the case.
3. Compare the returned value or thrown error against `expected` after the
   normalizations above.
4. For `campaign-key-parts.json`,
   include the `campaign.json` text and ignore claim files.
5. For fixture campaign scenarios,
   drive `campaign-fixture.ts` with the stand-in programs from
   `fake-podman-fixture.ts` and the case environment list,
   then compare the selected evidence files,
   scored log and container create arguments.

The Rust tests replay every case from these files in the nextest suite.
