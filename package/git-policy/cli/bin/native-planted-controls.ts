/**
 Phase 1 of the native wrapper's mutation campaign: plant known guard removals and require the named control to fail.

 A campaign whose harness cannot observe a missing guard proves nothing, so these controls run before cargo-mutants
 and any unnoticed removal stops the campaign.
 */
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { plantedCommitControls } from './native-planted-controls-commit.ts';
import { plantedEntryControls } from './native-planted-controls-entry.ts';
import { plantedLandingControls } from './native-planted-controls-landing.ts';
import { judgePlantedRun, } from './native-planted-controls-outcome.ts';
import {
  createContainer,
  NativeVerificationError,
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 Source directory inside the tested image, which is the package this campaign's suite runs in.
 */
const containerSource = '/work/package/git-policy/cli';

/**
 Guard removal paired with the test that must notice it.
 */
export type PlantedControl = {
  readonly name: string;
  /**
   Path of the file the control edits, under this package's folder.

   The campaign copies the file out of and back into the image at
   {@link containerSource}, and runs `cargo nextest run` with that folder as its working directory, so a control's file
   must be one this crate compiles: a guard another package holds is reachable by no control of this campaign.
   */
  readonly file: string;
  readonly from: string;
  readonly to: string;
  readonly failing: string;
};

/**
 Planted control plus what its container observed; `status` is absent when a signal ended the container's run, and
 `buildFailure` holds the compiler's errors when the planted source did not compile, so no test ran.
 */
export type PlantedControlResult = PlantedControl & {
  readonly status?: number;
  readonly noticed: boolean;
  readonly buildFailure?: string;
};

/**
 Inputs every planted control shares.
 */
export type PlantedControlSetting = {
  readonly base: string;
  readonly limits: readonly string[];
  readonly context: string;
  readonly evidence: string;
};

/**
 Guard removals with the control that must notice each one, in the order the campaign runs them.
 The tables sit in sibling modules by area.
 */
export const plantedControls: readonly PlantedControl[] = [
  ...plantedEntryControls,
  ...plantedCommitControls,
  ...plantedLandingControls,
];

/**
 Plant one guard removal in its own container and record whether the named control failed.

 @param base - tested image ID

 @param limits - container bounds

 @param context - scratch directory that receives the planted source

 @param evidence - directory that receives the container's log

 @param control - guard removal to plant

 @param index - position of the control, which names its planted source and log files

 @returns control with its container's exit status and whether the named test failed

 @example
 ```ts
 const result = await runPlantedControl({ base, limits, context, evidence, control, index: 0 });
 ```
 */
export async function runPlantedControl({
  base,
  limits,
  context,
  evidence,
  control,
  index,
}: PlantedControlSetting & {
  readonly control: PlantedControl;
  readonly index: number;
}): Promise<PlantedControlResult> {
  // Unit tests notice these removals first; `--no-fail-fast` keeps Cargo going so the named control also runs.
  /**
   The container that runs the suite against the planted source, removed when this function returns.
   */
  await using container = await createContainer({
    args: [
      'create',
      ...limits,
      base,
      'cargo',
      'nextest',
      'run',
      '--offline',
      '--locked',
      // The same build the gate's CMD runs, so a planted control's suite is the one the gate ran: without this feature
      // no control could arm its own test-only variable, and the run would fail for a reason the control is not about
      // (doc/decision/cli-git-test-only-switches-compiled-out-of-release.md).
      '--features',
      'test-only-switches',
      '--all-targets',
      '--no-fail-fast',
    ],
  });
  /**
   Host path that receives the image's own copy of the file the control edits.
   */
  const imageCopy = join(
    context,
    `image-${String(index)}.rs`,
  );
  // The edit starts from the image's copy, never the host's: the planted file must fit the sibling files baked into
  // the image, or a host that moved on makes the crate fail to compile and no test can notice anything.
  await runCommand({
    command: 'podman',
    args: [
      'cp',
      `${container.id}:${containerSource}/${control.file}`,
      imageCopy,
    ],
    capture: true,
  });
  /**
   Text of the file in the tested image, so a control cannot silently stop applying.
   */
  const original = await readFile(
    imageCopy,
    'utf8',
  );
  /**
   How many times the control's text occurs, which must be exactly once.
   */
  const occurrences = original.split(control.from)
    .length
    - 1;
  if (occurrences !== 1)
    throw new NativeVerificationError(
      `Planted control "${control.name}" matches ${String(occurrences)} times in ${control.file} of the tested image; it must match exactly once.`,
    );
  /**
   Host path of the edited copy that is copied into the container.
   */
  const planted = join(
    context,
    `planted-${String(index)}.rs`,
  );
  await writeFile(
    planted,
    original.replace(
      control.from,
      control.to,
    ),
  );
  await runCommand({
    command: 'podman',
    args: [
      'cp',
      planted,
      `${container.id}:${containerSource}/${control.file}`,
    ],
    capture: true,
  });
  /**
   The suite's run, whose failure is the expected outcome.
   */
  const run = await runCommand({
    command: 'podman',
    args: [
      'start',
      '--attach',
      container.id,
    ],
    capture: true,
    allowFailure: true,
  });
  /**
   Both streams of the run, kept as the control's evidence.
   */
  const output = `${run.stdout}\n${run.stderr}`;
  /**
   What the run showed: the named test failed, no test failed it, or the planted source did not compile.
   */
  const verdict = judgePlantedRun({
    output,
    ...(run.status === undefined ? {} : { status: run.status, }),
    failing: control.failing,
  });
  await writeFile(
    join(
      evidence,
      `planted-${String(index)}.log`,
    ),
    output,
  );
  console.log(
    verdict.kind === 'build-failed'
      ? `Planted control "${control.name}": the planted source did not compile, so no test ran:\n${verdict.detail}`
      : `Planted control "${control.name}": ${verdict.kind === 'noticed' ? 'noticed' : 'NOT noticed'} by ${control.failing}`,
  );
  /**
   The control with what its container observed.
   */
  const result = {
    ...control,
    ...(run.status === undefined ? {} : { status: run.status, }),
    noticed: verdict.kind === 'noticed',
    ...(verdict.kind === 'build-failed' ? { buildFailure: verdict.detail, } : {}),
  };
  return result;
}

/**
 Planted-control results in table order. Each control starts only after the previous one returned and removed its
 container, so at most one bounded container runs at a time.

 @param setting - inputs every planted control shares
 
 @returns one result per planted control
 */
async function* plantedControlResults(setting: PlantedControlSetting): AsyncGenerator<PlantedControlResult> {
  for (const [
    index,
    control,
  ] of plantedControls.entries()) {
    yield runPlantedControl({
      ...setting,
      control,
      index,
    });
  }
}

/**
 Plant each guard removal in its own container and require the named control to fail.
 The results file is written before any unnoticed removal throws, so a failing campaign keeps its evidence.

 @param setting - tested image ID, container bounds, scratch and evidence directories

 @example
 ```ts
 await runPlantedControls({ base, limits, context, evidence });
 ```
 */
export async function runPlantedControls(setting: PlantedControlSetting): Promise<void> {
  /**
   Every control's result, collected before any unnoticed removal throws.
   */
  const results: PlantedControlResult[] = [];
  for await (const result of plantedControlResults(setting))
    results.push(result);
  await writeFile(
    join(
      setting.evidence,
      'planted-controls.json',
    ),
    `${JSON.stringify(
      results,
      null,
      2,
    )}\n`,
  );
  /**
   Controls whose planted source did not compile, which says nothing about their guard.
   */
  const unbuilt = results.filter(function didNotBuild(result) {
    return result.buildFailure !== undefined;
  });
  if (unbuilt.length > 0)
    throw new NativeVerificationError(
      `Planted guard removals did not compile, so no test could notice them: ${unbuilt.map(function controlName(result) {
        return result.name;
      })
        .join('; ')}. The edit applies to the tested image's source; inspect ${setting.evidence}.`,
    );
  /**
   Controls whose removal no test noticed.
   */
  const unnoticed = results.filter(function isUnnoticed(result) {
    return !result.noticed;
  });
  if (unnoticed.length > 0)
    throw new NativeVerificationError(
      `Planted guard removals were not noticed: ${unnoticed.map(function controlName(result) {
        return result.name;
      })
        .join('; ')}. Mutation results cannot be trusted; inspect ${setting.evidence}.`,
    );
}
