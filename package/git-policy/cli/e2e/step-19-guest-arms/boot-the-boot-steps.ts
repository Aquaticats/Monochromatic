/**
 The boot steps, their environment and their markers.
 */

import { guestBackend, } from '../../bin/mvm-guest-backend.ts';
import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import {
  answerOfTheBoot,
  aManagedCloneStands,
} from './boot-answer.ts';
import {
  checkoutPath,
  containerDataset,
  checkoutDataset,
  directChildDataset,
  directChildMountpoint,
  directChildSlug,
  expectedFailedBootMarkers,
  expectedHealthyBootMarkers,
  keyUnit,
  nestedDataset,
  nestedMountpoint,
  nestedSlug,
  openZfsSbin,
  rebootTest,
  slot,
  underlayEntryFolder,
} from './fixture.ts';
import { runOneGuestTest, } from './guest-test-run.ts';
import { requireMarkers, } from '../../bin/mvm-guest-arm-log.ts';

/**
 The backend this run drives, read from the one place every guest step reads it from.
 */
const backend = guestBackend();

/**
 The environment the boot arm's phases read, which every phase of it shares.

 @param chosen - the run's guest, whose name the arm's gate reads

 @param namesTheSlot - whether a managed clone is expected to stand mounted, which only the phases that read a boot
 after the clone's own name

 @returns the `export` lines every phase starts with

 @example
 ```ts
 bootEnvironment({ chosen, namesTheSlot: false }); // ['export CLI_GIT_ZFS_STEP19_CHECKOUT=/home/…', …]
 ```
 */
function bootEnvironment({
  chosen,
  namesTheSlot,
}: {
  readonly chosen: GuestFacts;
  readonly namesTheSlot: boolean;
}): readonly string[] {
  /**
   The `export` lines every phase of the boot arm reads.
   */
  return [
    `export CLI_GIT_ZFS_STEP19_CHECKOUT=${checkoutPath}`,
    `export CLI_GIT_ZFS_STEP19_NESTED=${nestedDataset}`,
    `export CLI_GIT_ZFS_STEP19_NESTED_MOUNTPOINT=${nestedMountpoint}`,
    `export CLI_GIT_ZFS_STEP19_NESTED_SLUG=${nestedSlug}`,
    // The second nested dataset, whose mountpoint is one name under the checkout: the state the mode refused until this
    // round, and the one a real boot has to hold beside the design's own path.
    `export CLI_GIT_ZFS_STEP19_NESTED_DIRECT=${directChildDataset}`,
    `export CLI_GIT_ZFS_STEP19_NESTED_DIRECT_MOUNTPOINT=${directChildMountpoint}`,
    `export CLI_GIT_ZFS_STEP19_NESTED_DIRECT_SLUG=${directChildSlug}`,
    `export CLI_GIT_ZFS_STEP19_KEY_UNIT=${keyUnit}`,
    `export CLI_GIT_ZFS_STEP19_UNDERLAY=${underlayEntryFolder}`,
    // The arm asserts the clone's mount only where this variable names its slot, and its own doc calls it the slot
    // "while a clone is expected to stand": a boot read before the clone is made expects none, and a variable named
    // there would fail the reading on a mount no clone exists to be behind.
    ...(namesTheSlot ? [`export CLI_GIT_ZFS_STEP19_SLOT=${slot}`,] : []),
    `export CLI_GIT_ZFS_STEP19_SBIN=${openZfsSbin}`,
    `export CLI_GIT_ZFS_STEP19_CHECKOUT_DATASET=${checkoutDataset}`,
    `export CLI_GIT_ZFS_STEP19_CONTAINER=${containerDataset}`,
    `export CLI_GIT_ZFS_STEP19_GUEST=${backend.hostnameOf(chosen.name)}`,
  ];
}

/**
 Write every file of the plan where systemd reads it and enable the gate and the nested dataset's unit.

 The files stay: the guest is rebooted with them in place, and the phase after the reboot reads what the manager did.

 @param chosen - the run's guest and log folder

 @returns the phase's own log

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await installThePlan({ chosen });
 ```
 */
export async function installThePlan({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  return await runOneGuestTest({
    chosen,
    test: rebootTest,
    environment: [
      ...bootEnvironment({
        chosen,
        namesTheSlot: false,
      },),
      'export CLI_GIT_ZFS_STEP19_PHASE=install',
    ],
    log: 'guest-step19-boot-install.log',
  },);
}

/**
 Make one managed clone of the checkout dataset's snapshot, with the durable intent the add route writes and the slot
 registration Git writes, so the next boot has a clone to attach again.

 @param chosen - the run's guest and log folder

 @returns the phase's own log

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await makeTheClone({ chosen });
 ```
 */
export async function makeTheClone({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  return await runOneGuestTest({
    chosen,
    test: rebootTest,
    environment: [
      ...bootEnvironment({
        chosen,
        namesTheSlot: true,
      },),
      'export CLI_GIT_ZFS_STEP19_PHASE=clone',
    ],
    log: 'guest-step19-boot-clone.log',
  },);
}

/**
 The marker the arm prints when the gate attached the idle clone at the slot the driver named.
 */
const cloneAttachedMarker = 'STEP19-BOOT clone-attached=';

/**
 The lines a healthy boot's log must carry, which name the clone's own mount only where a clone was expected.

 @param cloneStands - whether a managed clone was expected to stand mounted after the boot

 @returns the markers the reading is judged by

 @example
 ```ts
 healthyBootMarkers({ cloneStands: false }); // ['STEP19-BOOT healthy-boot read']
 ```
 */
function healthyBootMarkers({
  cloneStands,
}: {
  readonly cloneStands: boolean;
}): readonly string[] {
  return cloneStands
    ? expectedHealthyBootMarkers
    : expectedHealthyBootMarkers.filter(function withoutTheClonesMount(marker: string,): boolean {
      return marker !== cloneAttachedMarker;
    },);
}

/**
 Ask the guest to reboot, prove it answered from a different boot, and print the two boot ids and the loaded modules.

 The words, the wait and the proof live in `boot-answer.ts`, which a control reads without a backend being resolved.

 @param chosen - the run's guest and log folder

 @throws GuestDriverError when the guest answers again on the boot the request was sent in, naming both boots

 @example
 ```ts
 await rebootTheGuest({ chosen });
 ```
 */
export async function rebootTheGuest({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<void> {
  await answerOfTheBoot({
    chosen,
    backend,
    logDirectory: chosen.logDir,
  },);
}

/**
 Read what the boot did with the plan and judge it against what the driver said the boot was.

 @param chosen - the run's guest and log folder

 @param expect - `healthy` for a boot that had its checkout, `failed` for one that did not

 @returns the phase's own log

 @throws GuestDriverError naming the marker the log lacks, or the step that refused

 @example
 ```ts
 await readTheBoot({ chosen, expect: 'healthy' });
 ```
 */
export async function readTheBoot({
  chosen,
  expect,
}: {
  readonly chosen: GuestFacts;
  readonly expect: 'healthy' | 'failed';
},): Promise<string> {
  /**
   The reading's own log, whose name says which boot it read.
   */
  const log = `guest-step19-boot-read-${expect}.log`;
  /**
   Whether a managed clone is expected to stand mounted, which only a healthy boot can be asked and which the guest
   itself answers: the driver's own `boot` step reads one boot before any clone is made and one after it.
   */
  const cloneStands: boolean = (expect === 'healthy') && await aManagedCloneStands({
    chosen,
    backend,
  },);
  /**
   The phase's own log, which the markers are read from.
   */
  const pulled = await runOneGuestTest({
    chosen,
    test: rebootTest,
    environment: [
      ...bootEnvironment({
        chosen,
        namesTheSlot: cloneStands,
      },),
      'export CLI_GIT_ZFS_STEP19_PHASE=read',
      `export CLI_GIT_ZFS_STEP19_BOOT_EXPECT=${expect}`,
    ],
    log,
    timeoutMilliseconds: 600_000,
  },);
  requireMarkers({
    text: pulled,
    markers: expect === 'healthy' ? healthyBootMarkers({ cloneStands, },) : expectedFailedBootMarkers,
    subject: `the pulled ${expect} boot log`,
    because: 'the reading after the reboot did not reach the state it is named for',
  },);
  return pulled;
}

/**
 Leave the plan's files and take the units out of the boot.

 @param chosen - the run's guest and log folder

 @returns the phase's own log

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await removeThePlan({ chosen });
 ```
 */
export async function removeThePlan({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  return await runOneGuestTest({
    chosen,
    test: rebootTest,
    environment: [
      ...bootEnvironment({
        chosen,
        namesTheSlot: false,
      },),
      'export CLI_GIT_ZFS_STEP19_PHASE=remove',
    ],
    log: 'guest-step19-boot-remove.log',
  },);
}
