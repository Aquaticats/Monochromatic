/**
 Reading the machine records an `instances list` answer carries, separating
 readable owned machines from failures of owned or unidentifiable records while
 excluding known foreign names before their other fields are required.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { isRecord, } from './record-fields.ts';
import { parseGcloudJson, } from './gcloud-answer-json.ts';
import {
  machineOfRecord,
} from './records.ts';
import type { GcloudAnswer, } from './runner.ts';
import type { GcloudMachine, } from './types.ts';
import { gcloudZoneFailuresOf, } from './zone-failures.ts';

//region Machine listing

/**
 Instances one `instances list` answer carries: the owned machines whose fields
 could be read and the failures of owned or unidentifiable records.
 */
export type GcloudMachineListRead = {
  /**
   Owned machines whose records were readable, in gcloud listing order.
   */
  readonly machines: readonly GcloudMachine[];
  /**
   Zones that did not answer, and failures of owned or unidentifiable records; a foreign record without a name
   prefix is excluded before its other fields are read.
   */
  readonly problems: readonly Error[];
  /**
   Whether something went unread and all of it is zones that did not answer, so
   every machine shown is as readable as ever.
   */
  readonly onlyZonesUnread: boolean;
};

/**
 Reads the machine records an `instances list` answer carries, keeping good owned
 machines beside broken records and excluding known foreign names before their
 other fields are required.

 @param answer - what the `gcloud compute instances list --format=json` run answered

 @param project - project id to mask in an error, or omitted

 @returns the readable mvm-owned machines and the row failures

 @throws Error when the answer is not a JSON array

 @example
 ```ts
 const read = readMachinesFromListAnswer({ answer, project });
 ```
 */
export function readMachinesFromListAnswer({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
},): GcloudMachineListRead {
  /**
   Parsed JSON value of the listing.
   */
  const parsed = parseGcloudJson({
    answer,
    ...(project === undefined ? {} : { project, }),
    what: 'instances list',
  },);
  if (!Array.isArray(parsed,)) {
    throw new Error('the gcloud command for instances list answered JSON that is not a list',);
  }
  /**
   Owned machines whose records could be read.
   */
  const machines: GcloudMachine[] = [];
  /**
   Zones that did not answer, then failures of owned or unidentifiable records.
   */
  const problems: Error[] = [];
  /**
   Zones that did not answer.
   */
  const zoneFailures = gcloudZoneFailuresOf({
    answer,
    ...(project === undefined ? {} : { project, }),
    what: 'instances list',
  },);
  problems.push(...zoneFailures,);
  for (const value of parsed) {
    if (isRecord(value,)) {
      /**
       Name field of the record, when it carries one.
       */
      const { name, } = value;
      if (((typeof name) === 'string') && (!name.startsWith(VM_PREFIX,)))
        continue;
    }
    try {
      /**
       Machine facts read from one owned record.
       */
      const machine = machineOfRecord({
        value,
        what: 'instances list',
      },);
      machines.push(machine,);
    }
    catch (error: unknown) {
      problems.push(Error.isError(error,) ? error : new Error(String(error,),),);
    }
  }
  return {
    machines,
    onlyZonesUnread: (problems.length > 0) && (problems.length === zoneFailures.length),
    problems,
  };
}

/**
 Reads the machine records an `instances list` answer carries, keeping only names
 carrying mvm's prefix.

 @param answer - what the `gcloud compute instances list --format=json` run answered

 @param project - project id to mask in an error, or omitted

 @returns every readable mvm-owned machine, in the order gcloud listed them

 @throws Error when the answer is not a JSON array, or no owned machine could be
 read and a record in it lacks the fields mvm reads

 @example
 ```ts
 const machines = machinesFromListAnswer({ answer, project });
 ```
 */
export function machinesFromListAnswer({
  answer,
  project,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
},): readonly GcloudMachine[] {
  /**
   Readable machines and row failures of the listing.
   */
  const {
    machines,
    problems,
  } = readMachinesFromListAnswer({
    answer,
    ...(project === undefined ? {} : { project, }),
  },);
  if ((machines.length === 0) && (problems.length > 0)) {
    /**
     First failing record when no owned machine was readable.
     */
    const [firstProblem,] = problems;
    if (firstProblem !== undefined)
      throw firstProblem;
  }
  return machines;
}

//endregion Machine listing
