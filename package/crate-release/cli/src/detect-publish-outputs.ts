import { CrateReleaseError } from './error.ts';
import {
  detectionErrorSeparator,
  detectionOutputFields,
  publishStateFields,
} from './constants.ts';
import {
  type CratePublishState,
  outputName,
  type PublishStateDetection,
} from './detect-publish-state.ts';

//region What the job writes and logs

/**
 Everything the detect job appends to its output file, one entry per declared output.

 @param detection - what the detection decided

 @returns the output name and value pairs, in the order the outputs are declared

 @example
 ```ts
 publishStateOutputs(detection);
 ```
 */
export function publishStateOutputs(detection: PublishStateDetection): readonly (readonly [
  string,
  string,
])[] {
  /**
   One pair per fact of every crate, then the two that report a failed crate.
   */
  const pairs: [
    string,
    string,
  ][] = [];
  for (const [crate, state] of detection.crates) {
    pairs.push(
      [
        outputName({
          crate,
          field: publishStateFields.shouldPublish,
        }),
        String(state.shouldPublish),
      ],
      [
        outputName({
          crate,
          field: publishStateFields.version,
        }),
        state.version,
      ],
      [
        outputName({
          crate,
          field: publishStateFields.goesToCratesIo,
        }),
        String(state.goesToCratesIo),
      ],
      [
        outputName({
          crate,
          field: publishStateFields.detected,
        }),
        String(state.error === undefined),
      ],
    );
  }
  /**
   Both failure outputs describe the same crates in registry order.
   */
  const { failedCrates } = detection;
  pairs.push(
    [
      detectionOutputFields.failed,
      String(failedCrates.length > 0),
    ],
    [
      detectionOutputFields.errors,
      failedCrates.join(detectionErrorSeparator),
    ],
  );
  return pairs;
}

/**
 The text the detect job appends to its output file.

 @param pairs - the output names and values

 @returns one `name=value` line per output

 @throws CrateReleaseError when a name or a value holds a line break or an equals sign where it would split the line,
 because the step would then write an output the workflow cannot read

 @example
 ```ts
 outputFileText(publishStateOutputs(detection));
 ```
 */
export function outputFileText(pairs: readonly (readonly [
  string,
  string,
])[]): string {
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
 One logged line that says what the detection decided for a crate, naming every fact the outputs carry.

 @param crate - crate name

 @param state - what the detection decided

 @returns the line, for the job's log, naming every fact the outputs carry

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
  return `${crate}: before=${state.beforeVersion} after=${state.version} ${publishStateFields.goesToCratesIo}=${String(state.goesToCratesIo)} ${publishStateFields.shouldPublish}=${String(state.shouldPublish)}${state.note === undefined ? '' : ` (${state.note})`}`;
}

//endregion What the job writes and logs
