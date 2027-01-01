/**
 Stand-in child for the cases of a full provider: the built virtual provider with
 its own Beam and Google Cloud `run-commit` ports, whose `beam` and `gcloud`
 commands are the stand-ins, so no case reaches a real provider.

 This workstation is left out with a toolchain answer, the price lists are the
 fixture ones and the Google Cloud offers are the case's own. A case starts it as
 `node <this file> <json>` in its fixture checkout, the json holding the offers,
 the words `run-commit` was given and, to have the owner's notifications written
 down instead of posted, a file for them.

 This file is a fixture, not a test.

 @module
 */

import { appendFile, } from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { DesktopNotification, } from '@monochromatic-dev/desktop-notification-core/ts';

import {
  createAsksEachPlaceInTurnBackend,
  notifyOwnerAllFull,
  RUN_COMMIT_NO_MACHINE_EXIT_STATUS,
  RunCommitNoMachineError,
  type GcloudPricedOffer,
  type OwnerNotice,
  type OwnerNotificationOutcome,
} from '../../../dist/final/node/index.mjs';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
} from '../price-lists/fixture.price-lists.ts';

/**
 What a case hands this child.
 */
export type FullProviderCase = {
  /**
   Google Cloud offers the run is offered; a text makes the listing fail with it.
   */
  readonly gcloudOffers: readonly GcloudPricedOffer[] | string;
  /**
   Whether Amazon's offer listing fails.
   */
  readonly awsListingFails?: boolean;
  /**
   Disk size the command asks for, absent when it asks for none.
   */
  readonly diskGiB?: number;
  /**
   Region or zone the command names, absent when it names none.
   */
  readonly location?: string;
  /**
   Needs the job declares, absent for the default nested-podman need.
   */
  readonly needs?: readonly ('kvm' | 'nested-podman')[];
  /**
   Longest quota wait the command was given, absent when it was given none.
   */
  readonly quotaWaitSeconds?: number;
  /**
   File that gets one JSON line for each notification the owner would be shown.
   Absent leaves the real notification library, and the session bus the case
   named for it.
   */
  readonly notificationsFile?: string;
};

/**
 Whether the parsed command line word is a case.

 @param value - parsed JSON value

 @returns whether it holds the offers a case hands over

 @example
 ```ts
 isFullProviderCase({ gcloudOffers: [] }); // true
 ```
 */
function isFullProviderCase(value: unknown,): value is FullProviderCase {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('gcloudOffers' in value);
}

/**
 The case named on the command line.
 */
const given: unknown = JSON.parse(process.argv[2] ?? '{}',);
if (!isFullProviderCase(given,))
  throw new Error('the child was started without a case',);

/**
 File the case collects notifications in, or empty text for the real library.
 */
const notificationsFile = given.notificationsFile ?? '';

/**
 Writes one notification down where the case reads it.

 @param notification - what would have been posted
 */
async function writeDown(notification: DesktopNotification,): Promise<void> {
  await appendFile(
    notificationsFile,
    `${JSON.stringify(notification,)}\n`,
  );
}

/**
 Tells the owner into the case's file.

 @param notice - machine name and refusals

 @returns what the notifier under test answers

 @example
 ```ts
 await tellIntoTheFile({ name: 'dev-01', refusals: [] });
 ```
 */
function tellIntoTheFile(notice: OwnerNotice,): Promise<OwnerNotificationOutcome> {
  return notifyOwnerAllFull({
    ...notice,
    post: writeDown,
  },);
}

/**
 The virtual provider under test.
 */
const backend = createAsksEachPlaceInTurnBackend({
  ...(notificationsFile === '' ? {} : { notifyOwner: tellIntoTheFile, }),
  listAwsOffers: function noAmazonOffers() {
    if (given.awsListingFails === true)
      return Promise.reject(new Error('the stand-in AWS listing is down',),);
    return Promise.resolve({ offers: [], },);
  },
  listGcloudOffers: function offersOfTheCase() {
    if ((typeof given.gcloudOffers) === 'string')
      return Promise.reject(new Error(given.gcloudOffers,),);
    return Promise.resolve(given.gcloudOffers,);
  },
  readBeamPriceList: function beamPrices() {
    return Promise.resolve(fixtureBeamPriceListRead(),);
  },
  readCloudRunPriceList: function cloudRunPrices() {
    return Promise.resolve(fixtureCloudRunPriceListRead(),);
  },
  readGcloudPriceList: function gcloudPrices() {
    return Promise.resolve(fixtureGcloudPriceListRead(),);
  },
  spotProviderVerdicts: function noNaughtySpotProviders() {
    return Promise.resolve(new Map(),);
  },
  toolchain: function noLocalMachine() {
    return Promise.resolve({
      kvm: false,
      platform: 'linux',
      qemuImg: false,
      reason: 'virsh is not installed here',
      usable: false,
      virsh: false,
    },);
  },
},);

try {
  /**
   What the run answered.
   */
  const outcome = await backend.runCommit?.({
    needs: given.needs ?? ['nested-podman',],
    prefix: 'lk',
    ...(given.diskGiB === undefined ? {} : { diskGiB: given.diskGiB, }),
    ...(given.location === undefined ? {} : { location: given.location, }),
    ...(given.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: given.quotaWaitSeconds, }),
    vcpus: 8,
    words: ['true',],
  },);
  process.exitCode = outcome?.exitCode ?? 1;
}
catch (error: unknown) {
  process.stderr
    .write(`\nrefused: ${caughtValueText(error,)}\n`,);
  process.exitCode = (error instanceof RunCommitNoMachineError)
    ? RUN_COMMIT_NO_MACHINE_EXIT_STATUS
    : 1;
}
