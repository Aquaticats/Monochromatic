# Planted units fixtures

## What this corpus fixes

These files hold reference inputs and expected outputs for the planted controls units,
the unit state check and the planted controls decision of a parallel launch.
They were captured from the TypeScript implementation at source commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
The named captured modules did not change between base commit
`73aaa824c7045586738cd5319d9ea6e426156007` and that capture commit.
Each file names its captured source list,
its operations and the normalizations applied.
The corpus fixes behavior for the Rust port without systemd,
Podman,
a container or a mutation campaign.
No expected value holds a wall clock reading,
process identifier,
random token or disposable root path.

## Files

- `unit-state.json`:
  `isInvocationRunning` over running,
  inactive,
  unknown,
  empty and mismatched states and invocations.
- `control-units.json`:
  the coordination variable name,
  `plantedUnitsText` serialization and `plantedUnitFor` reading,
  including empty,
  torn,
  non-list,
  incomplete and duplicate entries and the non-throwing refusal line.
- `parallel-helpers.json`:
  the planted task target,
  the skip entry,
  `authoritativeVariables`,
  `imageOptionOf`,
  `planControlsUnit` and the shared inspection environment.
  Rejections cover short,
  oversized,
  uppercase and hostile image options,
  duplicate and overlong unit names,
  NUL shell arguments and malformed limit values.
- `parallel-launch.json`:
  `startPlantedControls` with inert image,
  unit start and unit state stand-ins,
  covering proved images,
  one started unit,
  refusal to start,
  skip entry,
  unresolved tags,
  authoritative variable overrides,
  malformed limits,
  running,
  gone and inactive unit states,
  proofs in pass-one and name order,
  several images and generated launch tokens.
  It carries the fixed small controls table,
  harness identity and container arguments used as the proof key.
  No valid record comes from the real control tables.

## Terms covered by the TypeScript tests

From `package/git-policy/cli/bin/native-planted-parallel.unit.test.ts`:

- Starts no controls unit when a record proves the image:
  `parallel-launch.json` case "a record proves the image and no controls unit starts"
  and the pass-one and name-order record cases.
- Starts one controls unit beside the campaign units:
  `parallel-launch.json` case
  "starts one controls unit beside the campaign units when no record proves the image".
- Does not wait for the controls unit:
  `parallel-launch.json` case
  "returns while the controls unit has only been started".
- Leaves the campaign units without a skip when the controls unit does not start:
  `parallel-launch.json` case
  "leaves campaign units without a skip when the controls unit does not start".
- Gives the controls unit a name unique to the launch:
  the two token plan cases in `parallel-helpers.json`
  and the generated-token case in `parallel-launch.json`.
- Does not offer a controls unit that ended at once:
  `parallel-launch.json` cases
  "does not offer a controls unit that ended at once",
  "does not offer an active state with no invocation"
  and "does not offer an inactive state with a matching invocation".
- Starts one controls unit per distinct image:
  `parallel-launch.json` case
  "starts one controls unit per distinct image and names each image in the campaign environment"
  and the unproved distinct image case.
- Treats a record made at larger limits as no proof:
  `parallel-launch.json` case
  "treats a record made at larger limits than the campaign as no proof".
- Leaves an unresolved tag to plant the controls itself:
  `parallel-launch.json` cases
  "leaves a unit whose image did not resolve to plant the controls itself"
  and "starts nothing when every tag is unresolved".
- Starts nothing when the skip entry is given:
  `parallel-launch.json` cases
  "starts nothing and says so when the person passed the skip entry"
  and "does not skip for another value of the skip variable".
- Refuses a controls unit name a campaign unit already has,
  runs the inspected image ID with the launcher environment and caps:
  `parallel-helpers.json` plan cases.
- Reads a full image ID and refuses other shapes:
  `parallel-helpers.json` image option cases.
- Reads back a unit for an image and sets aside junk:
  `control-units.json` reading cases.
- Refuses a `--setenv` of the image tag variable or the coordination variable:
  `parallel-launch.json` authoritative variable cases.
- Inspection environment:
  `parallel-helpers.json` inspection cases,
  replayed through the shared mutation environment helper.

The unit state terms come from `native-planted-controls-unit.ts`
and are covered by `unit-state.json`.
The coordination variable terms come from `native-planted-controls-units.ts`
and are covered by `control-units.json`.

## Adjacent cases left to their owners

- The planted control tables and their source guard in
  `native-planted-controls.unit.test.ts` belong to the planted guards port
  and are not duplicated here.
- The record writer and sync cases of `native-planted-controls-sync.unit.test.ts`
  are already captured in `../planted-evidence/record.json`
  and replayed by `planted_evidence_record_cases.rs`,
  so this corpus does not duplicate them.
- The `ensurePlantedControls` beside-unit cases in
  `native-planted-parallel.unit.test.ts` are already captured in
  `../planted-evidence/ensure.json` and replayed by
  `planted_evidence_ensure_cases.rs`.

## Normalization limits

Only these replacements were applied while capturing:

- The disposable work root in paths and messages became `<root>`.
- A Node filesystem error detail after its code became `<runtime-error>`.
- The JSON parser runtime detail after
  `is not JSON, so no controls unit is used: ` became `<runtime-error>`.
- Each generated 32 hex launch token became `<launch-token-1>` or `<launch-token-2>`.
  The fixture records only that the token is 32 lowercase hex digits and distinct.

No timing,
process identifier or machine-dependent value is part of an expected result.

## Limitations and shared gaps

- The capture replaces only the default proof lookup key and harness of
  `startPlantedControls` through a disposable loader hook,
  so the capture uses the small fixture controls table and harness identity.
  The Rust entry point takes that controls table and harness explicitly pending
  the separate port of the real planted control tables and harness identity.
- `inspectUnit` is not exercised against real systemd.
  The Rust module binds to the shared unit state inspection,
  and the parallel launch tests inject inert unit state answers.
  The shared `unit state` reader has its own captured controls.
- The proof records in the corpus are valid JSON objects.
  Torn or unreadable record files are covered by the planted-evidence proof fixtures.
- No mutation campaign,
  container run,
  Podman call or systemd unit ran for this capture.
- Generators are not committed.
  Regeneration needs a disposable Node script under `$HOME/temp/agent` that
  imports the captured source commit and runs twice into separate directories.
