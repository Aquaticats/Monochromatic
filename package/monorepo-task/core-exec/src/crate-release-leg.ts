/**
 The one job's facts a step program of `.github/workflows/cargo-publish.yml` works from: the matrix entry the `detect`
 job planned, which the workflow hands over as JSON in the `LEG` variable. Every field is read with a refusal that names
 it, so a plan and a program that disagree fail on the first step that notices.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  failWith,
  requiredEnvironment,
} from './github-actions-step-support.ts';

/**
 Environment variable that carries the job's matrix entry as JSON.
 */
export const LEG_VARIABLE = 'LEG';

/**
 The fields of one matrix entry.
 */
export type Leg = Readonly<Record<string, unknown>>;

/**
 Ends the step because the matrix entry lacks a field or holds another kind of value.

 @param key - Field name

 @param expectation - What the field must hold

 @throws {@link StepExitError} Always, with status 1

 @example
 ```ts
 refuseField({ key: 'crate', expectation: 'text', },);
 ```
 */
function refuseField(
  {
    key,
    expectation,
  }: {
    readonly key: string;
    readonly expectation: string;
  },
): never {
  return failWith({
    message: `::error::The matrix entry in ${LEG_VARIABLE} needs "${key}" as ${expectation}. The detect job plans it in package/crate-release/cli/src/publish-plan.ts; the workflow passes it as \`\${{ toJSON(matrix) }}\`.`,
    status: 1,
  },);
}

/**
 Parses a matrix entry.

 @param text - The JSON the workflow passed

 @returns The entry

 @throws {@link StepExitError} With status 1 when the text is not a JSON object

 @example
 ```ts
 const leg = parseLeg('{"crate":"a"}',);
 ```
 */
export function parseLeg(text: string,): Leg {
  /**
   The text as JSON, or nothing when it is none.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(text,);
  }
  catch (error) {
    return failWith({
      message: `::error::${LEG_VARIABLE} is not JSON (${String(error,)}). The workflow passes the matrix entry as \`\${{ toJSON(matrix) }}\`.`,
      status: 1,
    },);
  }
  if (((typeof parsed) !== 'object') || (parsed === null)
    || Array.isArray(parsed,))
    return failWith({
      message: `::error::${LEG_VARIABLE} is not a JSON object. The workflow passes the matrix entry as \`\${{ toJSON(matrix) }}\`.`,
      status: 1,
    },);
  return parsed as Leg;
}

/**
 Reads the matrix entry of this job.

 @returns The entry

 @throws {@link StepExitError} With status 1 when the variable is unset or holds no JSON object

 @example
 ```ts
 const leg = readLeg();
 ```
 */
export function readLeg(): Leg {
  return parseLeg(requiredEnvironment(LEG_VARIABLE,),);
}

/**
 A text field of the entry.

 @param leg - The entry

 @param key - Field name

 @returns The text, which may be empty

 @throws {@link StepExitError} With status 1 when the field is no text

 @example
 ```ts
 legText({ leg: { crate: 'a', }, key: 'crate', },);
 ```
 */
export function legText(
  {
    leg,
    key,
  }: {
    readonly leg: Leg;
    readonly key: string;
  },
): string {
  /**
   The field as planned.
   */
  const value = leg[key];
  if ((typeof value) !== 'string')
    return refuseField({
      key,
      expectation: 'text',
    },);
  return value as string;
}

/**
 A switch of the entry.

 @param leg - The entry

 @param key - Field name

 @returns The switch

 @throws {@link StepExitError} With status 1 when the field is neither true nor false

 @example
 ```ts
 legFlag({ leg: { locked: true, }, key: 'locked', },);
 ```
 */
export function legFlag(
  {
    leg,
    key,
  }: {
    readonly leg: Leg;
    readonly key: string;
  },
): boolean {
  /**
   The field as planned.
   */
  const value = leg[key];
  if ((typeof value) !== 'boolean')
    return refuseField({
      key,
      expectation: 'true or false',
    },);
  return value as boolean;
}

/**
 A list of texts of the entry.

 @param leg - The entry

 @param key - Field name

 @returns The texts

 @throws {@link StepExitError} With status 1 when the field is no list of texts

 @example
 ```ts
 legList({ leg: { waitsFor: [], }, key: 'waitsFor', },);
 ```
 */
export function legList(
  {
    leg,
    key,
  }: {
    readonly leg: Leg;
    readonly key: string;
  },
): readonly string[] {
  /**
   The field as planned.
   */
  const value = leg[key];
  if ((!Array.isArray(value,))
    || (!(value as readonly unknown[]).every(function isText(item,) {
      return (typeof item) === 'string';
    },)))
    return refuseField({
      key,
      expectation: 'a list of texts',
    },);
  return value as readonly string[];
}
