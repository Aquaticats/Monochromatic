/**
 What `mvm destroy --all` does when a backend's listing carries a name that
 `validateName` refuses, such as `..`: it leaves that machine and the folder
 beside the vms directory alone, names the refused name and why, and still ends
 the valid machines.

 The libvirt case drives the built `mvm` against the stand-in `virsh`; the
 OVHcloud case drives it against the cloud stand-in. No domain, instance or
 provider request exists anywhere in this file.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  entriesUnder,
  ovhEnv,
  prepareCloud,
} from './fixture.cloud-cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Text of the file this file keeps beside the vms folder, which a folder removal
 for the name `..` would delete with the whole mvm data folder.
 */
const BESIDE_THE_VMS_FOLDER_TEXT = 'a file mvm keeps beside its vms folder\n';

/**
 Writes a file beside the vms folder, so a case can show the parent of every
 machine's folder was left where it stood.

 @param sandbox - sandbox whose mvm data folder receives the file

 @returns the file's path

 @example
 ```ts
 const path = await writeFileBesideVms({ sandbox });
 ```
 */
async function writeFileBesideVms({ sandbox }: { readonly sandbox: Sandbox; },): Promise<string> {
  /**
   Folder holding the vms folder and this file beside it.
   */
  const path = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'beside-the-vms-folder.txt',
  );
  await writeFile(
    path,
    BESIDE_THE_VMS_FOLDER_TEXT,
  );
  return path;
}

//endregion Fixtures

await describe({
  name: 'destroy --all refuses a listed machine name validateName refuses',
  concurrency: 1,
  children: [
    it({
      name: 'on libvirt it leaves mvm-.. and its parent untouched, names the refusal and why, and destroys the valid machines',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-one',
              state: 'shut off',
            },
            {
              name: 'mvm-..',
              state: 'shut off',
            },
            {
              name: 'mvm-two',
              state: 'shut off',
            },
          ],
        },);
        for (const name of [
          'one',
          'two',
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- two short folders, each named
          await mkdir(
            join(
              sandbox.vms,
              name,
              'shared',
            ),
            { recursive: true, },
          );
        }
        const beside = await writeFileBesideVms({ sandbox, },);

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('mvm-..',);
        expect(destroyed.stderr,).toContain('invalid VM name: ..',);
        expect(destroyed.stdout,).toContain('leaving the machine libvirt lists as mvm-.. alone',);
        // The file beside the vms folder is the whole mvm data folder's sentinel:
        // removing the parent of every machine's folder takes it with the rest.
        expect(await entriesUnder({ path: join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
        ), },),).toContain('beside-the-vms-folder.txt',);
        expect(beside,).toContain('beside-the-vms-folder.txt',);
        for (const name of [
          'one',
          'two',
        ]) {
          // oxlint-disable-next-line no-await-in-loop -- two answers, each named
          expect(await entriesUnder({ path: join(
            sandbox.vms,
            name,
          ), },),).toStrictEqual([],);
        }
        /**
         Every stand-in virsh invocation, which must name no refused domain.
         */
        const calls = await sandbox.calls();
        expect(
          calls.filter(function namesRefusedDomain(call,) {
            return call.includes('mvm-..',);
          },),
        ).toStrictEqual([],);
      },
    },),

    it({
      name: 'on the OVHcloud sweep it leaves the folder beside the vms directory untouched and names the refused name',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareCloud({
          machines: { instances: [
            {
              id: 'i-bad',
              name: 'mvm-..',
            },
            {
              id: 'i-one',
              name: 'mvm-one',
            },
          ], },
          sandbox,
        },);
        await mkdir(
          join(
            sandbox.vms,
            'one',
            'shared',
          ),
          { recursive: true, },
        );
        await writeFileBesideVms({ sandbox, },);

        const destroyed = await runCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          backendWords: ['--backend', 'ovh',],
          env: {
            ...fakeVirshEnv(sandbox,),
            ...ovhEnv({ state, },),
          },
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('invalid VM name: ..',);
        expect(await entriesUnder({ path: join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
        ), },),).toContain('beside-the-vms-folder.txt',);
      },
    },),
  ],
},);
