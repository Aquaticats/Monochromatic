/**
 Reading what one successful `gcloud compute instances create` answer names: a
 Compute Engine instance record carrying a name, zone, status and machine type,
 or why the answer was unreadable or reported an error state.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  machineOfRecord,
} from './records.ts';
import type {
  GcloudAnswer,
  GcloudProject,
} from './runner.ts';
import type { GcloudMachine, } from './types.ts';

//region Types

/**
 What reading one successful create answer found: the machine, or why the answer
 was unreadable or reported an error state.

 @example
 ```ts
 const read = readCreateAnswer({ answer, project });
 ```
 */
export type CreateAnswerRead =
  | {
    readonly machine: GcloudMachine;
    readonly problem?: undefined
  }
    | {
      readonly machine?: undefined;
      readonly problem: string
    };

//endregion Types

//region Reading

/**
 Reads the machine one successful create answer names, treating a JSON object,
 a one-element JSON array or an unreadable answer as the shapes gcloud prints.

 @param answer - what the create command answered

 @param project - project record whose id is masked in errors

 @returns the machine, or why the answer could not be used

 @example
 ```ts
 const read = readCreateAnswer({ answer, project });
 ```
 */
export function readCreateAnswer({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project: GcloudProject;
},): CreateAnswerRead {
  try {
    /**
     Parsed JSON value of the create answer.
     */
    const parsed = parseGcloudJson({
      answer,
      project: project.id,
      what: 'instances create',
    },);
    if ((Array.isArray(parsed,)) && (parsed.length !== 1)) {
      return { problem: `the create answer held ${String(parsed.length,)} records instead of one`, };
    }
    /**
     Record the answer carried, whether bare or as the one element of a list.
     */
    const record: unknown = Array.isArray(parsed,)
      ? (parsed as readonly unknown[])[0]
      : parsed;
    /**
     Machine facts read from the record.
     */
    const machine = machineOfRecord({
      value: record,
      what: 'instances create',
    },);
    if (machine.status === 'error') {
      return { problem: 'Google Cloud answered with a machine in state error', };
    }
    return { machine, };
  }
  catch (error: unknown) {
    return { problem: caughtValueText(error,), };
  }
}

//endregion Reading
