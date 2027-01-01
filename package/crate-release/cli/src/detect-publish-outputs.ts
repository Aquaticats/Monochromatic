import { CrateReleaseError } from './error.ts';
import {
  detectionErrorSeparator,
  detectionOutputFields,
  planOutputFields,
  publishStageCount,
} from './constants.ts';
import type {
  CratePublishState,
  PublishStateDetection,
} from './detect-publish-state.ts';
import type { PublishPlan, } from './publish-plan.ts';

//region What the job writes and logs

/**
 One output of the detect job: its name and its value, which holds no line break.
 */
export type OutputPair = readonly [
  string,
  string,
];

/**
 Everything the detect job appends to its output file: one job matrix per kind of job, as JSON, and the two outputs that
 report what could not be computed.

 @param detection - what the detection decided

 @param plan - the jobs the run does

 @returns the output name and value pairs, in the order the outputs are declared

 @example
 ```ts
 planOutputs({ detection, plan });
 ```
 */
export function planOutputs({
  detection,
  plan,
}: {
  readonly detection: PublishStateDetection;
  readonly plan: PublishPlan;
}): readonly OutputPair[] {
  /**
   Every crate something could not be told about, a crate with an unreadable release tag saying so.
   */
  const errors = [
    ...detection.failedCrates,
    ...plan.failedTagLookups
      .map(function unreadTag({ crate }) {
        return `${crate} (release tag)`;
      }),
  ];
  return [
    [
      planOutputFields.tests,
      JSON.stringify(plan.tests),
    ],
    [
      planOutputFields.speedTests,
      JSON.stringify(plan.speedTests),
    ],
    ...plan.publishStages
      .map(function stageOutput(
        legs,
        index,
      ): OutputPair {
        return [
          `${planOutputFields.publishStagePrefix}${String(index + 1)}`,
          JSON.stringify(legs),
        ];
      }),
    [
      planOutputFields.alphaPublishes,
      JSON.stringify(plan.alphaPublishes),
    ],
    [
      planOutputFields.builds,
      JSON.stringify(plan.builds),
    ],
    [
      planOutputFields.releases,
      JSON.stringify(plan.releases),
    ],
    [
      planOutputFields.alphaReleases,
      JSON.stringify(plan.alphaReleases),
    ],
    [
      planOutputFields.testedAlphaReleases,
      JSON.stringify(plan.testedAlphaReleases),
    ],
    [
      planOutputFields.speedChecks,
      JSON.stringify(plan.speedChecks),
    ],
    [
      detectionOutputFields.failed,
      String(errors.length > 0),
    ],
    [
      detectionOutputFields.errors,
      errors.join(detectionErrorSeparator),
    ],
  ];
}

/**
 The outputs of a run that could compute nothing: no job has anything to do, and the run fails naming why.

 @param errors - what could not be computed

 @returns every declared output, with empty job lists

 @example
 ```ts
 emptyPlanOutputs({ errors: ['releasable-crates.json could not be read'] });
 ```
 */
export function emptyPlanOutputs({ errors }: { readonly errors: readonly string[]; }): readonly OutputPair[] {
  return [
    [
      planOutputFields.tests,
      '[]',
    ],
    [
      planOutputFields.speedTests,
      '[]',
    ],
    ...Array.from(
      { length: publishStageCount },
      function emptyStage(
        _unused,
        index,
      ): OutputPair {
        return [
          `${planOutputFields.publishStagePrefix}${String(index + 1)}`,
          '[]',
        ];
      },
    ),
    [
      planOutputFields.alphaPublishes,
      '[]',
    ],
    [
      planOutputFields.builds,
      '[]',
    ],
    [
      planOutputFields.releases,
      '[]',
    ],
    [
      planOutputFields.alphaReleases,
      '[]',
    ],
    [
      planOutputFields.testedAlphaReleases,
      '[]',
    ],
    [
      planOutputFields.speedChecks,
      '[]',
    ],
    [
      detectionOutputFields.failed,
      'true',
    ],
    [
      detectionOutputFields.errors,
      errors.join(detectionErrorSeparator),
    ],
  ];
}

/**
 The text the detect job appends to its output file.

 @param pairs - the output names and values

 @returns one `name=value` line per output

 @throws CrateReleaseError when a name or a value holds a line break or an equals sign where it would split the line,
 because the step would then write an output the workflow cannot read

 @example
 ```ts
 outputFileText(planOutputs({ detection, plan }));
 ```
 */
export function outputFileText(pairs: readonly OutputPair[]): string {
  return pairs
    .map(function line([name, value]) {
      /**
       An equals sign separates the value and a line feed starts another output.
       */
      const hasDelimiter = name.includes('=') || name.includes('\n');
      if ((name === '') || hasDelimiter)
        throw new CrateReleaseError(`The output name ${JSON.stringify(name)} cannot be written to an output file.`);
      if (value.includes('\n'))
        throw new CrateReleaseError(`The output ${name} holds a line break in its value, which an output file cannot carry.`);
      return `${name}=${value}\n`;
    })
    .join('');
}

/**
 One logged line that says what the detection decided for a crate.

 @param crate - crate name

 @param state - what the detection decided

 @returns the line, for the job's log, naming every fact

 @example
 ```ts
 describeCrateState({ crate: 'forbidden-strings', state });
 ```
 */
export function describeCrateState({
  crate,
  state,
}: {
  readonly crate: string;
  readonly state: CratePublishState;
}): string {
  if (state.error !== undefined)
    return `${crate}: FAILED: ${state.error}`;
  return `${crate}: before=${state.beforeVersion} after=${state.version} goes_to_crates_io=${String(state.goesToCratesIo)} should_publish=${String(state.shouldPublish)}${state.note === undefined ? '' : ` (${state.note})`}`;
}

//endregion What the job writes and logs
