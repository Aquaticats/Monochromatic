/**
 Everything that stands at AWS for mvm beside its machines, and what this
 computer keeps of machines that are gone. Nothing is removed here.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  awsKeptLeftover,
  awsLeftByCreateLeftover,
  machineFolderLeftover,
  storedImageLeftover,
} from '../../leftover-removal.ts';
import {
  isStoredCloudImageExpired,
  storedImageAgeWords,
  storedImagesAt,
} from '../stored-cloud-images/index.ts';
import { listAwsStoredImages, } from './stored-image-store.ts';
import { cloudLeftoverNames, } from '../cloud-machine-folder.ts';
import type { Leftover, } from '../types.ts';
import { AWS_ACCOUNT_REGION, } from './config.ts';
import { awsLaunchTemplates, } from './fleet-request.ts';
import {
  awsRecordNames,
  defaultNetworksMade,
  makerRuns,
  NO_AWS_RECORD,
  readAwsRecord,
} from './kept-on-this-computer.ts';
import {
  awsSchedules,
  machineOfSchedule,
  scheduleNameOf,
} from './machine-end.ts';
import {
  AWS_MACHINE_ROLE,
  AWS_SCHEDULER_ROLE,
  AWS_SECURITY_GROUP,
} from './machine-settings.ts';
import { awsMachinesIn, } from './machines-found.ts';
import { readRegions, } from './reads.ts';
import { readAws, } from './read-aws.ts';
import { isRefusedWith, } from './aws-call-refusals.ts';
import { awsSecurityGroupIds, } from './standing-in-region.ts';

//region Parts

/**
 Whether a thing of IAM is there.

 @param args - the read that names it

 @returns whether Amazon has it
 */
async function inIam(args: readonly string[],): Promise<boolean> {
  try {
    await readAws({
      args,
      region: AWS_ACCOUNT_REGION,
    },);
    return true;
  }
  catch (error: unknown) {
    if (!isRefusedWith({
      code: 'NoSuchEntity',
      error,
    },))
      throw error;
    return false;
  }
}

/**
 The roles and the instance profile that stand.

 @returns their entries
 */
async function standingRoles(): Promise<readonly Leftover[]> {
  /**
   Which of the three are there.
   */
  const [
    profile,
    machineRole,
    schedulerRole,
  ] = await Promise.all([
    inIam([
      'iam',
      'get-instance-profile',
      '--instance-profile-name',
      AWS_MACHINE_ROLE,
    ],),
    inIam([
      'iam',
      'get-role',
      '--role-name',
      AWS_MACHINE_ROLE,
    ],),
    inIam([
      'iam',
      'get-role',
      '--role-name',
      AWS_SCHEDULER_ROLE,
    ],),
  ],);
  return [
    ...(profile ? [awsKeptLeftover(`IAM instance profile ${AWS_MACHINE_ROLE}`,),] : []),
    ...(machineRole ? [awsKeptLeftover(`IAM role ${AWS_MACHINE_ROLE}, which a machine runs under`,),] : []),
    ...(schedulerRole ? [awsKeptLeftover(`IAM role ${AWS_SCHEDULER_ROLE}, under which machines are deleted at their time`,),] : []),
  ];
}

/**
 What one region holds. A region without mvm's group of network rules has had
 no machine, since every create makes the group first, so it is asked nothing
 more unless this computer's records name it.

 @param atWork - names a create on this computer is still making, whose
 templates are in use

 @param named - whether a record of this computer names the region

 @param region - region

 @returns its entries
 */
async function standingInRegion({
  atWork,
  named,
  region,
}: {
  readonly atWork: ReadonlySet<string>;
  readonly named: boolean;
  readonly region: string;
},): Promise<readonly Leftover[]> {
  /**
   Groups of mvm's name there and images mvm stored there.
   */
  const [
    groups,
    images,
  ] = await Promise.all([
    awsSecurityGroupIds(region,),
    listAwsStoredImages(region,),
  ],);
  if ((groups.length === 0) && (!named)
    && (images.length === 0))
    return [];
  /**
   Templates, schedules and machines of the region.
   */
  const [
    templates,
    schedules,
    machines,
  ] = await Promise.all([
    awsLaunchTemplates(region,),
    awsSchedules(region,),
    awsMachinesIn({ region, },),
  ],);
  /**
   Dev-tools images mvm stored in the region, aged at this listing.
   */
  const nowMs = Date.now();
  /**
   Stored images split by age, all left in place.
   */
  const storedImages = storedImagesAt({
    images,
    nowMs,
  },);
  /**
   Names of the schedules whose machine stands.
   */
  const live: ReadonlySet<string> = new Set(machines.map(function scheduleOf(machine,) {
    return scheduleNameOf({
      instanceId: machine.id,
      name: machine.name,
    },);
  },),);
  return [
    ...((groups.length === 0)
      ? []
      : [awsKeptLeftover(`security group ${AWS_SECURITY_GROUP} (no port open inward) in ${region}`,),]),
    ...templates.map(function nameAndMachine(template,): {
      readonly machine: string;
      readonly template: string;
    } {
      return {
        machine: template.name
          .slice(
          VM_PREFIX.length,
          template.name
            .lastIndexOf('-',),
          ),
        template: template.name,
      };
    },)
      .filter(function leftBehind(entry,) {
        return !atWork.has(entry.machine,);
      },)
      .map(function templateEntry(entry,) {
        return awsLeftByCreateLeftover({
          display: `launch template ${entry.template} in ${region}, left by a create that did not finish`,
          name: entry.machine,
        },);
      },),
    ...schedules.filter(function machineGone(schedule,) {
      return !live.has(schedule,);
    },)
      .map(function scheduleEntry(schedule,) {
        return awsLeftByCreateLeftover({
          display: `schedule ${schedule} in ${region}, whose machine is gone (it deletes itself at its time)`,
          name: machineOfSchedule(schedule,),
        },);
      },),
    ...[
      ...storedImages.fresh,
      ...storedImages.expired
    ]
      .map(function storedImageEntry(image,) {
        return storedImageLeftover({
          backend: 'aws',
          display: `stored dev-tools image ${image.name} in ${region} (digest ${image.digest}, ${storedImageAgeWords({
            image,
            nowMs,
          },)}${
            isStoredCloudImageExpired({
              image,
              nowMs,
            },)
              ? ', expired: the next run-commit in the region removes it'
              : ''
          })`,
          name: image.name,
        },);
      },),
  ];
}

//endregion Parts

/**
 Names what stands for mvm at AWS and on this computer without a machine.

 @returns the entries

 @example
 ```ts
 const leftovers = await awsLeftovers();
 ```
 */
export async function awsLeftovers(): Promise<readonly Leftover[]> {
  /**
   Regions enabled for the account, this computer's record names and the
   regions whose default network it made.
   */
  const [
    regions,
    recordNames,
    networks,
  ] = await Promise.all([
    readRegions(),
    awsRecordNames(),
    defaultNetworksMade(),
  ],);
  /**
   The records.
   */
  const records = (await Promise.all(recordNames.map(function readNamed(name,) {
    return readAwsRecord(name,);
  },),))
    .flatMap(function kept(record,) {
      return (record === NO_AWS_RECORD) ? [] : [record,];
    },);
  /**
   Names a create is making at this moment.
   */
  const atWork: ReadonlySet<string> = new Set(records.filter(function isMaking(record,) {
    return makerRuns(record,);
  },)
    .map(function nameOf(record,) {
      return record.name;
    },),);
  /**
   Roles, and what each region holds.
   */
  const [
    roles,
    ...byRegion
  ] = await Promise.all([
    standingRoles(),
    ...regions.map(function oneRegion(region,) {
      return standingInRegion({
        atWork,
        named: records.some(function there(record,) {
          return record.region === region;
        },),
        region,
      },);
    },),
  ],);
  /**
   Names standing machines carry in the regions of this computer's records.
   */
  const standing = (await Promise.all(Array.from(
    new Set(records.flatMap(function regionOf(record,) {
      return (record.region === '') ? [] : [record.region,];
    },),),
    function machinesThere(region,) {
      return awsMachinesIn({ region, },);
    },
  ),)).flat()
    .map(function nameOf(machine,) {
      return machine.name;
    },);
  /**
   Folders under the vms directory that may name a machine that is gone.
   */
  const candidates = await cloudLeftoverNames({ machines: standing, },);
  /**
   Those no region holds a machine of.
   */
  const folders = (candidates.length === 0)
    ? []
    : await cloudLeftoverNames({
      machines: (await Promise.all(regions.map(function machinesThere(region,) {
        return awsMachinesIn({ region, },);
      },),)).flat()
        .map(function nameOf(machine,) {
          return machine.name;
        },),
    },);
  return [
    ...records.filter(function gone(record,) {
      // A create still at work has its record before it has its machine.
      return (!standing.includes(record.name,)) && (!atWork.has(record.name,));
    },)
      .map(function recordEntry(record,) {
        return awsLeftByCreateLeftover({
          display: `this computer's record of ${VM_PREFIX}${record.name}, which no longer stands`,
          name: record.name,
        },);
      },),
    ...byRegion.flat(),
    ...networks.map(function networkEntry(region,) {
      return awsKeptLeftover(`Amazon's default network in ${region}, which mvm made`,);
    },),
    ...roles,
    ...folders.map(function folderEntry(name,) {
      return machineFolderLeftover({
        backend: 'aws',
        name,
      },);
    },),
  ];
}
