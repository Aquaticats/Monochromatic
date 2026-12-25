/**
 Listing mvm's machines at AWS, region by region. A region that does not answer
 makes the listing incomplete and is named; the machines of the others are shown.

 @module
 */

import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import {
  NO_AWS_RECORD,
  readAwsRecord,
} from './kept-on-this-computer.ts';
import type { AwsInstance, } from './machine-answers.ts';
import { searchAwsRegions, } from './machines-found.ts';
import { readRegions, } from './reads.ts';
import { tellAws, } from './runner.ts';

/**
 One row of the listing. Amazon's listing names no memory, so it is read from
 this computer's record when the record is of this machine.

 @param machine - machine Amazon listed

 @returns the row
 */
async function rowOf(machine: AwsInstance,): Promise<VmInfo> {
  /**
   What this computer keeps of the name.
   */
  const record = await readAwsRecord(machine.name,);
  /**
   Memory the record holds for this very machine.
   */
  const memoryGiB = ((record !== NO_AWS_RECORD) && (record.instanceId === machine.id))
    ? record.memoryGiB
    : undefined;
  return {
    identifier: machine.id,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    name: machine.name,
    region: (machine.zone === '') ? machine.region : machine.zone,
    state: machine.state,
    ...((machine.endsAt === undefined) ? {} : { terminatesAt: machine.endsAt, }),
    ...((machine.vcpus === undefined) ? {} : { vcpus: machine.vcpus, }),
  };
}

/**
 Lists the standing machines mvm made in every enabled region.

 @returns the rows

 @throws {@link IncompleteListingError} when a region did not answer, carrying
 the rows of those that did

 @example
 ```ts
 const machines = await awsList();
 ```
 */
export async function awsList(): Promise<readonly VmInfo[]> {
  await tellAws({ args: ['ec2', 'describe-regions',], region: AWS_ACCOUNT_REGION, },);
  /**
   What the regions answered.
   */
  const {
    found,
    unread,
  } = await searchAwsRegions({ regions: await readRegions(), },);
  /**
   One row a machine.
   */
  const rows = await Promise.all(found.map(rowOf,),);
  if (unread.length > 0) {
    throw new IncompleteListingError({
      detail: unread.map(function why(entry,) {
        return entry.reason;
      },)
        .join('; ',),
      machines: rows,
      unavailable: `AWS regions ${unread.map(function regionOf(entry,) {
        return entry.region;
      },)
        .join(', ',)}`,
    },);
  }
  return rows;
}
