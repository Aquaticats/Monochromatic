# Remote verdict reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port.

## Boundary and revision

These fixtures capture the rented gate evidence,
verdict,
step,
program,
run and entry behavior of issue 6360.
The captured source revision is `2d62fe86f14607f7458401a242d814985ab8f450`.
The captured sources are the six modules recorded in `cases.json`:

- `package/git-policy/cli/bin/native-rented-gate-the-gate-evidence.ts`
- `package/git-policy/cli/bin/native-rented-gate-verdict.ts`
- `package/git-policy/cli/bin/native-rented-gate-step.ts`
- `package/git-policy/cli/bin/native-rented-gate-program.ts`
- `package/git-policy/cli/bin/native-rented-gate-run.ts`
- `package/git-policy/cli/bin/native-rented-gate.ts`

The corpus also records constants from the sibling script,
snapshot,
machine-step and bounds modules that those six modules read.

## Fixture groups

- `constants`:
  exported values,
  paths,
  timeouts and check task names.
- `evidence`:
  `evidenceLinesOf` file sizes,
  including JavaScript UTF-16 string lengths.
- `verdict`:
  `checksAnswerLinesOf` marks,
  status words,
  deadline formatting and `gateVerdictOf` truth table.
- `step`:
  `stageLineOf` and `secondsRounded`.
  The captured `stepOf` cases were removed with `step_of` on 2026-12-24,
  when the gate's stages began to run beside each other and each came to measure its own length.
- `program`:
  `scratchFolderOf` folder shape and base refusals,
  plus the source guard that no quoted `node_modules` path appears in the program module.
- `run`:
  `readMachineFile` copy and cleanup,
  `runTheGate`,
  `runTheChecks` and `prepareTheGate` against a disposable fake `mvm` first on `PATH`.
- `main`:
  entry refusals decided before any machine folder or provider is reached.

## Normalization

Every case ran twice into separate disposable directories,
and `diff` on the two `cases.json` files reported no difference.
The only replacements applied to captured values are:

- the disposable output directory is written as `<out>`;
- the repository checkout root is written as `<root>`;
- a machine log directory inside the output directory is written as `<logDir>`;
- the random UUID in a pulled host copy name is written as `<uuid>`.

`scratchFolderOf` records only path shape and directory status,
never the random suffix or operating-system error text.

Since 2026-12-22 the gate and checks lifecycle tests expect the call to destroy its machine
once its logs are on the host,
because a rented machine bills until it is destroyed,
while the recorded pure cases stay as captured.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`cases.json` was edited over its parsed JSON,
not recaptured:
`rentedGateCheckTasks` lost its third task,
and every check-mark case lists the two remaining tasks in its `checksText` input and expected lines.
The case `reads a mark that follows other text on a stamped line` kept its meaning by moving its mark
from `lint.oxlint` to `lint.types`.

## Limitations and gaps

- Run cases use a disposable fake `mvm` program in scratch.
  No provider,
  machine,
  network or container is reached.
- Main cases end at a refusal decided before the machine log folder or provider is created.
  The full provider lifecycle is covered by the Rust tests with an inert injected backend
  and by the existing TypeScript unit suite,
  never by a live machine.
- The private preparation timeout is not an exported value of the TypeScript module.
  The Rust tests assert it through the injected machine operation.
- The TypeScript capture generator and fake `mvm` stay in scratch and are not committed.

## Reproduction

See `REPRODUCE.md`.

## The checks as one Pants command each

On 2026-12-25 the check marks and check lines of `cases.json` were edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``cases.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.

## Without the environment launcher

On 2026-12-27 the expected `--flavor` refusal sentence in `cases.json` was edited as text,
not recaptured:
the command it tells a person to type is `mvm --backend <kind> sizes ...`,
without `launcher exec --`.
