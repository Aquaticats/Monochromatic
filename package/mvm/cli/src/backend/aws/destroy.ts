/**
 Ending AWS machines: a destroy answers only once Amazon says `terminated`, and
 then removes the schedule that would have ended the machine, a launch template a
 stopped create left, and what this computer keeps of the name.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { removeCloudMachineFolder, } from '../cloud-machine-folder.ts';
import { createProviderRecordStore, } from '../provider-records.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyTarget, } from '../types.ts';
import {
  awsLaunchTemplates,
  deleteLaunchTemplate,
} from './fleet-request.ts';
import {
  awsRecordNames,
  NO_AWS_RECORD,
  readAwsRecord,
  removeAwsRecord,
} from './kept-on-this-computer.ts';
import type { AwsInstance, } from './machine-answers.ts';
import {
  awsSchedules,
  deleteEndSchedule,
  machineOfSchedule,
} from './machine-end.ts';
import { validateAwsName, } from './machine-name.ts';
import {
  searchAwsRegions,
  terminateAwsMachines,
  type AwsUnreadRegion,
} from './machines-found.ts';
import { readRegions, } from './reads.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Parts

/**
 Terminates machines region by region, all regions at once.

 @param machines - machines to end
 */
async function terminate(machines: readonly AwsInstance[],): Promise<void> {
  /**
   Ids of each region.
   */
  const byRegion = Map.groupBy(
    machines,
    function regionOf(machine,) {
      return machine.region;
    },
  );
  /**
   How each region's ending went.
   */
  const settled = await Promise.allSettled(Array.from(
    byRegion,
    async function endRegion([
      region,
      there,
    ]: readonly [
      string,
      readonly AwsInstance[]
    ],) {
      for (const machine of there)
        l.info(`terminating ${VM_PREFIX}${machine.name} in ${region}`,);
      await terminateAwsMachines({
        ids: there.map(function idOf(machine,) {
          return machine.id;
        },),
        region,
      },);
    },
  ),);
  /**
   Why regions did not confirm.
   */
  const failures = settled.flatMap(function failureOf(outcome,) {
    return (outcome.status === 'rejected')
      ? [caughtValueText(outcome.reason,),]
      : [];
  },);
  if (failures.length > 0) {
    throw new Error(
      `Amazon did not confirm every machine terminated, so one may still stand and bill; run the same destroy again, and if it still does not confirm end it in the AWS console: ${failures.join('; ',)}`,
    );
  }
}

/**
 Removes the schedules made for one name in one region.

 @param name - machine name

 @param region - region

 @param schedule - the one schedule this computer knows of there, or omitted to
 list them

 @returns how many stood
 */
async function removeSchedules({
  name,
  region,
  schedule,
}: {
  readonly name: string;
  readonly region: string;
  readonly schedule?: string;
},): Promise<number> {
  /**
   Schedules of the name.
   */
  const schedules = (schedule === undefined)
    ? (await awsSchedules(region,)).filter(function ofName(candidate,) {
      return machineOfSchedule(candidate,) === name;
    },)
    : [schedule,];
  /**
   Which of them stood.
   */
  const stood = await Promise.all(schedules.map(function remove(candidate,) {
    return deleteEndSchedule({
      region,
      schedule: candidate,
    },);
  },),);
  return stood.filter(Boolean,)
    .length;
}

/**
 Removes the launch templates a stopped create of one name left in a region.

 @param name - machine name

 @param region - region

 @returns how many there were
 */
async function removeLeftTemplates({
  name,
  region,
}: {
  readonly name: string;
  readonly region: string;
},): Promise<number> {
  /**
   Templates made for the name: its full name, a hyphen and a create's word.
   */
  const left = (await awsLaunchTemplates(region,)).filter(function ofName(template,) {
    return template.name
      .slice(
      0,
      template.name
        .lastIndexOf('-',),
      )
      === `${VM_PREFIX}${name}`;
  },);
  await Promise.all(left.map(function remove(template,) {
    return deleteLaunchTemplate({
      region,
      templateId: template.id,
    },);
  },),);
  return left.length;
}

/**
 Words naming regions that did not answer.

 @param unread - the regions

 @returns the words
 */
function unreadWords(unread: readonly AwsUnreadRegion[],): string {
  return unread.map(function one(entry,) {
    return `${entry.region} (${entry.reason})`;
  },)
    .join('; ',);
}

//endregion Parts

//region Destroy

/**
 Destroys every AWS machine of one name.

 With a record of the name, the record's region is asked first; a machine that
 is not there, and a name with no record, have every enabled region asked.

 @param by - which reading of the word; only the name is one here

 @param word - machine name without the mvm- prefix

 @throws Error when the identifier reading was asked for, Amazon does not confirm
 the machine terminated, a region that could hold it did not answer, or nothing
 stands under the name

 @example
 ```ts
 await awsDestroy({ word: 'dev-01' });
 ```
 */
export async function awsDestroy({
  by,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'id') {
    throw new Error(
      'the aws backend ends a machine by the name mvm gave it: name it, as mvm --backend aws destroy <name>',
    );
  }
  if (by === 'run-name')
    refuseRunNameReading({ kind: 'aws', },);
  validateAwsName(word,);
  /**
   What this computer keeps of the name.
   */
  const record = await readAwsRecord(word,);
  /**
   Region the record names, or empty text.
   */
  const recorded = (record === NO_AWS_RECORD) ? '' : record.region;
  /**
   What the record's region holds of the name.
   */
  const near = await searchAwsRegions({
    name: word,
    regions: (recorded === '') ? [] : [recorded,],
  },);
  /**
   What every region holds, asked only when the record's did not answer the
   question.
   */
  const searched = ((near.found
    .length
    > 0) && (near.unread
      .length
      === 0))
    ? near
    : await searchAwsRegions({
      name: word,
      regions: await readRegions(),
    },);
  await terminate(searched.found,);
  /**
   Regions whose schedules and templates may name this machine.
   */
  const regions = new Set([
    ...searched.found
      .map(function regionOf(machine,) {
        return machine.region;
      },),
    ...((recorded === '') ? [] : [recorded,]),
  ],);
  /**
   How many schedules and left templates were removed, region by region.
   */
  const removed = await Promise.all(Array.from(
    regions,
    async function clean(region,) {
      /**
       Schedule the record names in this region.
       */
      const known = ((record !== NO_AWS_RECORD) && (region === recorded))
        ? record.scheduleName
        : undefined;
      /**
       Both removals at once. A record with a schedule is a create that got past
       its template, so none is looked for then.
       */
      const [
        schedules,
        templates,
      ] = await Promise.all([
        removeSchedules({
          name: word,
          region,
          ...((known === undefined) ? {} : { schedule: known, }),
        },),
        (known === undefined)
          ? removeLeftTemplates({
            name: word,
            region,
          },)
          : 0,
      ],);
      return schedules + templates;
    },
  ),);
  if (searched.unread
    .length
    > 0) {
    throw new Error(
      `a machine named ${word} may still stand and bill in a region that did not answer: ${unreadWords(searched.unread,)}; run the same destroy again when the region answers`,
    );
  }
  await removeAwsRecord(word,);
  await createProviderRecordStore()
    .remove(word,);
  /**
   Whether this computer kept a folder under the name.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'aws',
    name: word,
    rl: l,
  },);
  if ((searched.found
    .length
    === 0) && (record === NO_AWS_RECORD)
    && (!hadFolder)
    && removed.every(function none(count,) {
      return count === 0;
    },)) {
    throw new Error(`no mvm-managed AWS machine named ${word} stands in any enabled region: run mvm --backend aws list to see the machines that stand, or mvm --backend aws create ${word} to make one`,);
  }
  l.info(
    (searched.found
      .length
      === 0)
      ? `no AWS machine named ${VM_PREFIX}${word} stands any more; what was kept for it is removed`
      : `VM ${word} destroyed: Amazon says terminated`,
  );
}

/**
 Destroys every AWS machine mvm made, in every enabled region.

 @throws Error when a machine is not confirmed terminated or a region did not
 answer

 @example
 ```ts
 await awsDestroyAll();
 ```
 */
export async function awsDestroyAll(): Promise<void> {
  /**
   Every standing machine.
   */
  const {
    found,
    unread,
  } = await searchAwsRegions({ regions: await readRegions(), },);
  l.info(
    (found.length === 0) ? 'no VMs to destroy' : `destroying all ${String(found.length,)} VMs`,
  );
  await terminate(found,);
  await Promise.all(found.map(function clean(machine,) {
    return removeSchedules({
      name: machine.name,
      region: machine.region,
    },);
  },),);
  if (unread.length > 0)
    throw new Error(`machines may still stand and bill in regions that did not answer: ${unreadWords(unread,)}; run the same destroy again when they answer`,);
  // Every region answered, so no record names a machine that still stands.
  await Promise.all((await awsRecordNames()).map(function forget(name,) {
    return removeAwsRecord(name,);
  },),);
  /**
   Provider records of AWS machines this computer kept.
   */
  const store = createProviderRecordStore();
  await Promise.all((await store.list()).filter(function isAws(record,) {
    return record.provider === 'aws';
  },)
    .map(function forgetProviderRecord(record,) {
      return store.remove(record.name,);
    },),);
}

//endregion Destroy
