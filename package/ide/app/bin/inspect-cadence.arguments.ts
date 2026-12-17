/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// arguments for inspect-cadence.
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
export const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_120_000 value used by this script.
 */
export const VALUE_120_000 = 120_000;
/**
 The VALUE_300 value used by this script.
 */
export const VALUE_300 = 300;
/**
 The VALUE_500 value used by this script.
 */
export const VALUE_500 = 500;
/**
 The VALUE_3 value used by this script.
 */
export const VALUE_3 = 3;
/**
 The VALUE_55 value used by this script.
 */
export const VALUE_55 = 55;
/**
 The VALUE_700 value used by this script.
 */
export const VALUE_700 = 700;

/**
 region arguments
 The task passes its arguments as usage_* variables; optional tuning comes from IDE_CADENCE_* variables.
 */
const requestedScenario = process.env
  .usage_scenario;
if ((requestedScenario !== 'scroll') && (requestedScenario !== 'drag')) throw new Error(`scenario must be scroll or drag, not ${  String(requestedScenario)}`);
/**
 The validated scenario.
 */
export const scenario: 'scroll' | 'drag' = requestedScenario;
/**
 The profile value.
 */
export const profile: string = process.env
  .usage_profile
  ?? 'debug';
if ((profile !== 'debug') && (profile !== 'release')) throw new Error(`profile must be debug or release, not ${  profile}`);
/**
 The size value.
 */
export const size: string = process.env
  .usage_size
  ?? '1100x660';
if (!/^[1-9][0-9]*x[1-9][0-9]*$/u.test(size)) throw new Error('size must be WIDTHxHEIGHT');
/**
 The anonymous value.
 */
const [widthText = '', heightText = ''] = size.split('x');
/**
 The width value.
 */
export const width: number = Number(widthText);
/**
 The height value.
 */
export const height: number = Number(heightText);
/**
 The whole function.

 @returns The whole result.
 */
function whole({
  name,
  text,
  minimum = 1
}: {
  readonly name: string;
  readonly text: string;
  readonly minimum?: number
}): number {
  /**
   The value value.
   */
  const value = Number(text);
  if ((!Number.isInteger(value)) || (value < minimum)) throw new Error(`${name  } must be a whole number of at least ${
     String(minimum)
     }, not ${
     text}`);
  return value;
}
/**
 The steps value.
 */
export const steps: number = whole({
  name: 'steps',
  text: process.env
    .usage_steps
    ?? '120'
});
/**
 The step ms value.
 */
export const stepMs: number = whole({
  name: 'IDE_CADENCE_STEP_MS',
  text: process.env
    .IDE_CADENCE_STEP_MS
    ?? '16'
});
/**
 The settle ms value.
 */
export const settleMs: number = whole({
  name: 'IDE_CADENCE_SETTLE',
  text: process.env
    .IDE_CADENCE_SETTLE
    ?? '10000',
  minimum: 0
});
/**
 The pointer grabs the minimap viewport box 55 pixels from the right edge, inside the strip the minimap fills.
 */
export const grab: number = whole({
  name: 'IDE_CADENCE_GRAB',
  text: process.env
    .IDE_CADENCE_GRAB
    ?? '60',
  minimum: 0
});
/**
 The drag end value.
 */
export const dragEnd: number = Math.min(
  grab + whole({
    name: 'IDE_CADENCE_DISTANCE',
    text: process.env
      .IDE_CADENCE_DISTANCE
      ?? '400'
  }),
  height - 1
);
/**
 The scroll delta value.
 */
export const scrollDelta: number = whole({
  name: 'IDE_CADENCE_SCROLL',
  text: process.env
    .IDE_CADENCE_SCROLL
    ?? '3000'
});
if ((((process.env
  .usage_project
  === undefined) || (process.env
    .usage_project
    === ''))) || (((process.env
      .usage_file
      === undefined) || (process.env
        .usage_file
        === '')))) throw new Error('Name the project directory and the file in it');
// endregion
