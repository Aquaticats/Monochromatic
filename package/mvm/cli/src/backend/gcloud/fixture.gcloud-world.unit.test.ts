/**
 The Google Cloud stand-in's world file under parallel invocations: many
 changes sent at once must all stand afterwards.

 The stand-in is `fixture.gcloud-cli-stand-in.ts`, written by hand; no provider
 is contacted.

 @module
 */

import {
  access,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';


import { createSandbox, } from '../../fixture.cli-harness.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import {
  GCLOUD_STAND_IN_PATH,
  prepareGcloudWorld,
  readGcloudWorld,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';
import { untilTheChildHasDone, } from '../../fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Writes this many disks at once: each invocation reads the world and writes it
 back, so without one locked change the later writer drops the earlier ones.
 */
const WRITES_AT_ONCE = 12;

/**
 Zone every disk create uses.
 */
const ZONE = 'us-central1-a';

/**
 One disk name out of the number made at once.

 @param index - position in the batch

 @returns disk name
 */
function diskName(index: number,): string {
  return `disk-at-once-${String(index,)}`;
}

await describe({
  name: 'the Google Cloud stand-in world file',
  children: [
    it({
      name: 'keeps the change of one call that wrote after another held after it read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of the stand-in.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              name: 'mvm-held',
              status: 'RUNNING',
              zone: ZONE,
            },],
            sshCommandHeldContains: 'systemctl halt',
            zones: [{
              name: ZONE,
              region: 'us-central1',
            },],
          },
        },);
        /**
         Stand-in call that reads the world and then waits before its change.
         */
        const held = spawn(
          STAND_IN_RUNTIME,
          [
            GCLOUD_STAND_IN_PATH,
            'compute',
            'ssh',
            'ubuntu@mvm-held',
            '--command=systemctl halt',
          ],
          {
            env: {
              MVM_FAKE_GCLOUD_DIR: state,
            },
          },
        );
        await untilTheChildHasDone({
          child: await held.nodeChildProcess,
          seen: async function heldNow(): Promise<boolean> {
            try {
              await access(join(
                state,
                'held-ssh-command',
              ),);
              return true;
            }
            catch (error: unknown) {
              if (Error.isError(error,) && ('code' in error)
                && (error.code === 'ENOENT'))
                return false;
              throw error;
            }
          },
        },);
        await spawn(
          STAND_IN_RUNTIME,
          [
            GCLOUD_STAND_IN_PATH,
            'compute',
            'disks',
            'create',
            'disk-made-while-held',
            `--zone=${ZONE}`,
            '--type=pd-balanced',
          ],
          {
            env: {
              MVM_FAKE_GCLOUD_DIR: state,
            },
          },
        );
        await releaseStandIns(state,);
        await held;
        /**
         World both calls left.
         */
        const world = await readGcloudWorld({ state, },);
        expect((world.instances ?? [])[0]?.halted,).toBe(true,);
        expect((world.disks ?? [])
          .map(function nameOf(disk,) {
            return disk.name;
          },),).toEqual(['disk-made-while-held',],);
      },
    },),
    it({
      name: `keeps every one of ${String(WRITES_AT_ONCE,)} disk creates sent at once`,
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of the stand-in.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            zones: [{
              name: ZONE,
              region: 'us-central1',
            },],
          },
        },);
        /**
         Disk names this batch creates.
         */
        const names = Array.from(
          { length: WRITES_AT_ONCE, },
          function nameAt(_, index,) {
            return diskName(index,);
          },
        );
        await Promise.all(names.map(async function createOne(name,) {
          await spawn(
            STAND_IN_RUNTIME,
            [
              GCLOUD_STAND_IN_PATH,
              'compute',
              'disks',
              'create',
              name,
              `--zone=${ZONE}`,
              '--type=pd-balanced',
            ],
            {
              env: {
                MVM_FAKE_GCLOUD_DIR: state,
              },
            },
          );
        },),);
        /**
         World once every create answered.
         */
        const world = await readGcloudWorld({ state, },);
        expect((world.disks ?? [])
          .map(function nameOf(disk,) {
            return disk.name;
          },)
          .toSorted(),).toEqual(names.toSorted(),);
      },
    },),
  ],
},);
