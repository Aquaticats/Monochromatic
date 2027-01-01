# Campaign runtime reference fixtures

## Status

Unapproved and non-final reference corpus for issue 6360.
These files freeze the behavior of the shared campaign runtime in
`package/mutation-test/cli-cargo-mutants` before the Rust port.
The Rust implementation and its nextest controls are checked against this corpus.
No mutation campaign,
real Podman or host change was run to capture it.

## Source revision and boundary

The corpus was captured from the TypeScript sources at commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3` under Node `v26.15.1`.

The captured modules are:

- `package/mutation-test/cli-cargo-mutants/src/campaign-runner.ts`:
  `runCampaign`,
  baseline proof selection,
  two-pass dispatch,
  attempt cleanup,
  report composition,
  exit record and after-report hook.
- `package/mutation-test/cli-cargo-mutants/src/campaign-container.ts`:
  `installedToolPath`,
  tool copy and digest,
  Containerfile,
  image build and inspection,
  orphan and created container removal,
  command verification,
  manifest and start marker.
- `package/mutation-test/cli-cargo-mutants/src/campaign-signals.ts`:
  `startAttached`,
  `SIGTERM`,
  `SIGINT` and `SIGHUP` stop handling,
  stderr notices and nonzero stop result allowance.

The covering TypeScript tests are:
`campaign-baseline.unit.test.ts`,
`campaign-resume.unit.test.ts`,
`campaign-passes.unit.test.ts` and the campaign scenarios of `golden.unit.test.ts`.
They exercise these modules through `campaign-fixture.ts` and the inert stand-in programs.

## Fixture groups

- `runtime.json`:
  `installedToolPath` over set,
  absent and empty `CARGO_HOME` and a trailing home slash;
  `runCampaign` one-pass fresh,
  missed,
  killed and resumed,
  finished and rerun,
  baseline proof skip,
  baseline proof only on rerun,
  two-pass with proof and two-pass refusal without proof,
  after-report hook,
  and the inspect,
  short image id,
  build,
  short campaign id,
  orphan removal,
  short container id,
  wrong command,
  start failure and missing installed tool paths;
  `startAttached` direct success and nonzero exit.
- `signals.json`:
  `startAttached` under `SIGTERM`,
  `SIGINT` and `SIGHUP`,
  plus a signal whose stop command exits nonzero.
  Each case records the stop call,
  the stderr notice and the attached result after the stand-in start exited.

## Case shape

Every case has an `id`,
an `operation`,
its `input` and its `expected` outcome.
A `runCampaignScenario` case carries input runs with their environment
and expected per-run results:

- `outcome`:
  `ok`,
  or the error `name`,
  optional Node `code` and `message`.
- `calls`:
  the new inert `podman` argument vectors in that run.
- `containerfiles`:
  new copied Containerfile texts in that run.
- `scoredLog`:
  new lines the stand-in cargo-mutants appended in that run.
- `evidenceFiles`:
  the evidence under `target` after that run.
- `scratchFiles`:
  the throwaway build-context directory under `scratch` after that run.
- `beforeBuild`:
  the hook contexts that run received.
- `afterReport`:
  the evidence paths the hook received.

`startAttachedCancellation` records the child result,
captured stderr and the recorded `start` and `stop` calls.

## Normalizations

Only these values were normalized:

- The disposable fixture root becomes `<root>` in paths,
  calls and hook contexts.
- The `mkdtemp` suffix after `fixture-context-` becomes `<random>`.
- Claim files named `campaign.owner.*` and private claim temporary files are omitted from the evidence tree.
- A non-application operating-system error message is recorded as `<system error message>`,
  while its JavaScript `name` and Node `code` stay captured.
- Console output from the runner is not part of the corpus.

No input value,
file content,
list order,
count,
returned field or application error sentence was rewritten.

## Floors and limitations

- The captured `beforeBuild` container arguments include the disk-weight options the capture host supported.
  A replay host whose cgroup tree proves `io.weight` absent drops those two options.
- Claim file contents carry process identity and are outside this corpus;
  the campaign file lifecycle corpus covers them separately.
- The stand-in programs record calls and simulate cargo-mutants output;
  no real image,
  container or mutation is started.
- The cancellation capture uses a disposable inert `podman` stand-in that waits for a stop file,
  and the driver signals only its own child process.
- A stop command that exits nonzero is allowed by the runner and produces no error line;
  a stop command that cannot start is covered by the Rust adapter controls.

## Reproduction

The capture ran twice into two separate output folders with a disposable `HOME`
and `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` unset.
It imported the TypeScript sources with `node --experimental-strip-types`,
created disposable stand-in program directories under the isolated home,
drove `runCampaign`,
`installedToolPath` and `startAttached`,
and wrote the JSON files with two-space indentation and one trailing newline.
The two output folders were compared with `diff -r` and had no byte difference.
The capture driver is disposable and is not committed.

To replay one case against the TypeScript at the recorded revision:

1. Create the stand-in `podman` and `cargo-mutants` fixture described by the case environment.
2. Run `runCampaign` through the same product definition and manifest hook for each input run.
3. Compare the error name,
   code and message,
   calls,
   Containerfiles,
   scored log,
   evidence tree,
   hook contexts and after-report paths after the normalizations above.
4. For `installedToolPath`,
   set the listed `CARGO_HOME` and `HOME` variables and compare the returned path.
5. For cancellation,
   start `startAttached` in a child process with the inert waiting `podman`,
   signal the child with the listed signal,
   and compare the result,
   stderr and call list.

The Rust nextest suite replays every case from these files.
