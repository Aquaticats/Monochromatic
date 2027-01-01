# Rented gate options, sizing, logs, timeline and summary reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its test binding.

## Boundary and revision

`cases.json` freezes the pure exported behavior of these TypeScript modules at commit
`4f99689a7756fec443314b6917628f6f9f565143`:

- `package/git-policy/cli/bin/native-rented-gate-options.ts`:
  constants,
  `gateNameVerdict`,
  `gatePrefixVerdict`,
  and `rentedGateOptionsOf` including every rejection sentence.
- `package/git-policy/cli/bin/native-rented-gate-machine-size.ts`:
  sizing constants,
  `gateMachineVcpusOf`,
  `gateMachineSizeWords`,
  `ovhFlavorInEffect`,
  `gateFlavorVerdict`,
  and `gateMachineSizeLineOf`.
- `package/git-policy/cli/bin/native-rented-gate-machine-image.ts`:
  image constants,
  `gateMachineCreateWords`,
  `gateMachineImageLineOf`,
  and `gateMachineKernelLineOf`.
- `package/git-policy/cli/bin/native-rented-gate-log-lines.ts`:
  `timedLinesOf` and `machineSamplesOf`.
- `package/git-policy/cli/bin/native-rented-gate-timeline.ts`:
  `gateStagesOf` and `highestMemoryMibOf`.
- `package/git-policy/cli/bin/native-rented-gate-summary.ts`:
  constants,
  `gateStatusLineOf`,
  `stageLinesOf`,
  `pidNamespaceControlLinesOf`,
  `pidNamespaceControlsRan`,
  `notRunControlLinesFromLinesOf`,
  `notRunControlLinesOf`,
  and `gateTailOf`.
- `package/git-policy/cli/bin/native-rented-gate-step.ts`:
  only `secondsRounded`,
  which the timeline and summary read.
- `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls-the-control-words.ts`:
  `controlsRanCountOf` and the four-control count that summary reads.

The source files are byte-identical at branch HEAD `3af15d15c180d57222bb899de1a05b70365f0930`
and at the recorded capture commit.

One expected value no longer matches that capture:
`machine-image/gateMachineCreateWords/create-words-gcloud` now holds the `--delete-after <duration>` words issue 7258's second point adds for a Google Cloud gate or checks call.
All other cases stay as captured.

The cases cover the terms of these TypeScript test files:

- `package/git-policy/cli/bin/native-rented-gate-options.unit.test.ts`.
- `package/git-policy/cli/bin/native-rented-gate-timeline.unit.test.ts`.
- The `gateStatusLineOf`,
  `notRunControlLinesOf` and `notRunControlLinesFromLinesOf` terms of
  `package/git-policy/cli/bin/native-rented-gate-verdict.unit.test.ts`.
- The `pidNamespaceControlLinesOf`,
  `pidNamespaceControlsRan` and `controlsRanCountOf` terms of
  `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls.unit.test.ts`.
- The pure sizing,
  image,
  flavor and option terms of `package/git-policy/cli/bin/native-rented-gate.unit.test.ts`.
- The `gateMachineSizeWords` term of `package/git-policy/cli/bin/native-rented-machine.unit.test.ts`.

## Fixture shape

`cases.json` holds one document with:

- `schemaVersion` and `about`;
- `captureCommit`;
- `sourceFiles` and `sourceTestFiles`,
  each repository-relative;
- `normalizedFields`,
  which is empty;
- `cases`,
  each with `id`,
  `group`,
  `sourceTest`,
  `operation`,
  `input` and `expected`.

A successful operation records `{"kind":"ok","value":...}` for an option command line,
or `{"value":...}` for the other operations.
A refusal records `{"kind":"error","name":"RentedMachineError","message":"..."}`.
No fixture holds a clock reading,
random value,
temporary path,
host name or machine identifier.
All inputs are explicit inert text,
numbers and words.

## Reproduction

These two steps ran on Node `v26.15.1` from the repository top level:

```sh
# repository top level
node --no-warnings <disposable-generator.ts> <first-output-directory>
node --no-warnings <disposable-generator.ts> <second-output-directory>
diff -r <first-output-directory> <second-output-directory>
```

The disposable generator imported the TypeScript modules with Node's built-in type stripping,
called each operation on the recorded inert inputs,
and wrote the results with `JSON.stringify(document, null, 2)` plus one newline.
The generator is not committed.
Both runs wrote `219` cases and `diff -r` reported no difference.
Rejection paths were captured in the same comparison.

## Normalization and limits

No field was rewritten or injected.
`normalizedFields` is empty.
JavaScript's JSON serialization writes a negative zero as `0`;
the `secondsRounded` negative-half cases record that standard JSON number spelling.
Operations outside the pure boundary were not captured:
`readTheMachinesKernelRelease` starts `mvm`,
the whole-call and stand-in-`mvm` cases start child programs,
the page-sample check reads TypeScript documentation files that the port owner removes,
and the machine-image and readiness checks that need a real machine or provider were not run.
`native-rented-gate-step.ts` has no captured `stageLineOf` or deadline constant here because
only its `secondsRounded` helper is read by the named modules.
The stored count parser accepts JavaScript number spellings such as `4.0`,
`4e0` and `0x4`;
the corpus locks that current behavior rather than narrowing it.

## The default deadline of a check

On 2026-12-22 the default went from 900 to 2,700 seconds,
because the checks compile Rust on the rented machine now.
A script changed the default in every case that names none.
The case `deadline-900` names 900 itself and keeps it.

## The line about the process controls

On 2026-12-24 one expected summary line was edited as text,
not recaptured:
it no longer ends by saying that the controls passed before the suite's container started,
because they came to run beside the build and the suite.

## Without the environment launcher

On 2026-12-27 the expected `--flavor` refusal sentences were edited as text,
not recaptured:
the command they tell a person to type is `mvm --backend <kind> sizes ...`,
without `launcher exec --`.
