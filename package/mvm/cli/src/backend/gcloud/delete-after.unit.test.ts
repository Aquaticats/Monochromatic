/**
 Controls for `--delete-after` on Google Cloud: the two create flags with the
 time asked for on spot and on standard machines, what a create without the
 option passed before, the deletion time the listing prints, and the refusal on
 another backend.

 Every CLI case runs the built `mvm` against the package's stand-in `gcloud`
 command in a disposable home, so no provider is asked anything.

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
  gcloudCreateArgs,
  gcloudMachinesFromListAnswer,
  gcloudProvisioningArgs,
  type GcloudCreateAttempt,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 The backend words every Google Cloud CLI case names.
 */
const GCLOUD_WORDS: readonly string[] = [
  '--backend',
  'gcloud',
];

/**
 A stand-in public key line, shaped like `ssh-keygen`'s output and marked as a
 stand-in: no `ssh` or `ssh-keygen` reads it in these cases.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 The zones the stand-in worlds offer.

 @returns the zone records
 */
function standardZones() {
  return [
    { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
    { name: 'northamerica-northeast1-b', region: 'northamerica-northeast1', status: 'UP', },
  ] as const;
}

/**
 The machine types the stand-in worlds offer.

 @returns the machine type records
 */
function standardMachineTypes() {
  return [
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-b', },
  ] as const;
}

/**
 One create attempt for the pure argument controls.

 @returns the attempt
 */
function createAttempt(): GcloudCreateAttempt {
  return {
    bootDiskType: 'hyperdisk-balanced',
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    priceList: {
      readOn: '2026-12-19',
      status: 'current',
    },
    region: 'northamerica-northeast1',
    vcpus: 4,
    zone: 'northamerica-northeast1-a',
  };
}

/**
 Writes a disposable host keypair into a sandbox's state directory so no
 `ssh-keygen` runs.

 @param sandbox - sandbox whose state directory holds the keypair

 @returns the `MVM_GCLOUD_DATA_DIR` environment variable
 */
async function hostKeyEnv({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<Readonly<Record<string, string>>> {
  /**
   Directory the backend keeps its host keypair in.
   */
  const dir = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(dir, 'id_ed25519',),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(dir, 'id_ed25519.pub',),
    `${STAND_IN_PUBLIC_KEY}\n`,
  );
  return { MVM_GCLOUD_DATA_DIR: dir, };
}

/**
 Runs one built `mvm` command.

 @param args - words after the backend words

 @param backendWords - backend words before the subcommand

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams
 */
async function runMvm({
  args,
  backendWords = GCLOUD_WORDS,
  env = {},
  sandbox,
}: {
  readonly args: readonly string[];
  readonly backendWords?: readonly string[];
  readonly env?: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords,
    env,
    sandbox,
  },);
}

/**
 The `gcloud compute instances create` calls a stand-in recorded.

 @param state - state directory holding the call log

 @returns the create argument vectors, oldest first
 */
async function createCalls({ state, }: { readonly state: string; },): Promise<readonly (readonly string[])[]> {
  return (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
    return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
  },);
}

//endregion Fixtures

await describe({
  name: '--delete-after on Google Cloud',
  children: [
    it({
      name: 'gcloudProvisioningArgs adds the max run duration and the delete action only when a time is asked for',
      fn: async () => {
        expect(gcloudProvisioningArgs('SPOT',),).toEqual([
          '--provisioning-model=SPOT',
          '--instance-termination-action=DELETE',
        ],);
        expect(gcloudProvisioningArgs('STANDARD',),).toEqual(['--provisioning-model=STANDARD',],);
        for (const model of ['SPOT', 'STANDARD',] as const) {
          /**
           Complete create arguments carrying the requested time.
           */
          const args = gcloudCreateArgs({
            attempt: createAttempt(),
            deleteAfter: '2m',
            fullName: 'mvm-dev-01',
            labels: 'mvm=true',
            model,
            projectArgs: [],
            publicKey: STAND_IN_PUBLIC_KEY,
            route: 'iap-nat',
          },);
          expect(args,).toContain(`--provisioning-model=${model}`,);
          expect(args,).toContain('--instance-termination-action=DELETE',);
          expect(args,).toContain('--max-run-duration=2m',);
          expect(args.filter(function isTerminationAction(word,) {
            return word === '--instance-termination-action=DELETE';
          },),).toHaveLength(1,);
        }
      },
    },),
    it({
      name: 'passes the two flags with the asked time through gcloud create on spot',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding zones and machine types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runMvm({
          args: ['create', 'dev', '--delete-after', '2m', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The create call the stand-in recorded.
         */
        const calls = await createCalls({ state, },);
        expect(calls,).toHaveLength(1,);
        expect(calls.at(0,),).toContain('--provisioning-model=SPOT',);
        expect(calls.at(0,),).toContain('--instance-termination-action=DELETE',);
        expect(calls.at(0,),).toContain('--max-run-duration=2m',);
      },
    },),
    it({
      name: 'passes the two flags with the asked time through gcloud create on a standard machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose zone refuses spot capacity so the create falls
         back to a standard machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            spotCapacityZones: ['northamerica-northeast1-a',],
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runMvm({
          args: [
            'create',
            'dev',
            '--delete-after',
            '2m',
            '--location',
            'northamerica-northeast1-a',
            '--server-type',
            'n4-highcpu-4',
          ],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The create calls the stand-in recorded.
         */
        const calls = await createCalls({ state, },);
        expect(calls,).toHaveLength(2,);
        expect(calls.at(0,),).toContain('--provisioning-model=SPOT',);
        expect(calls.at(0,),).toContain('--instance-termination-action=DELETE',);
        expect(calls.at(0,),).toContain('--max-run-duration=2m',);
        expect(calls.at(1,),).toContain('--provisioning-model=STANDARD',);
        expect(calls.at(1,),).toContain('--instance-termination-action=DELETE',);
        expect(calls.at(1,),).toContain('--max-run-duration=2m',);
      },
    },),
    it({
      name: 'without the option passes what it passed before on spot and standard',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose zone refuses spot capacity so both models are
         tried without the option.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            spotCapacityZones: ['northamerica-northeast1-a',],
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runMvm({
          args: [
            'create',
            'dev',
            '--location',
            'northamerica-northeast1-a',
            '--server-type',
            'n4-highcpu-4',
          ],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The create calls the stand-in recorded.
         */
        const calls = await createCalls({ state, },);
        expect(calls,).toHaveLength(2,);
        expect(calls.at(0,),).toContain('--provisioning-model=SPOT',);
        expect(calls.at(0,),).toContain('--instance-termination-action=DELETE',);
        expect(calls.at(0,),).not.toContain('--max-run-duration=2m',);
        expect(calls.at(1,),).toContain('--provisioning-model=STANDARD',);
        expect(calls.at(1,),).not.toContain('--instance-termination-action=DELETE',);
        expect(calls.at(1,),).not.toContain('--max-run-duration=2m',);
      },
    },),
    it({
      name: 'listing prints when Google Cloud says the machine will be gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         The time Compute Engine reports for the machine's run-time limit.
         */
        const terminationTimestamp = '2026-12-23T12:34:56Z';
        /**
         State directory holding one machine with that termination time.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              {
                name: 'mvm-dev',
                status: 'RUNNING',
                terminationTimestamp,
                zone: 'northamerica-northeast1-a',
              },
            ],
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         What the listing printed.
         */
        const result = await runMvm({
          args: ['list',],
          env: {
            ...gcloudEnv({ state, }),
            MVM_GCLOUD_ZONES: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`gone at ${terminationTimestamp}`,);
        /**
         The machine record read from a listing answer.
         */
        const machines = gcloudMachinesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: JSON.stringify([{
              name: 'mvm-dev',
              resourceStatus: { scheduling: { terminationTimestamp, }, },
              status: 'RUNNING',
              zone: 'northamerica-northeast1-a',
            },],),
            timedOut: false,
          },
        },);
        expect(machines.at(0,)?.terminatesAt,).toBe(terminationTimestamp,);
      },
    },),
    it({
      name: 'refuses an empty time on Google Cloud before contacting gcloud',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         What this create printed.
         */
        const result = await runMvm({
          args: ['create', 'dev', '--delete-after= ',],
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('--delete-after needs a duration',);
      },
    },),
    it({
      name: 'another backend refuses the option before contacting its provider',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        for (const backend of ['libvirt', 'local-beam-gcloud',]) {
          /**
           What this call answered.
           */
          // oxlint-disable-next-line no-await-in-loop -- one backend's refusal at a time, each named in its own case
          const result = await runMvm({
            args: ['create', 'dev-01', '--delete-after', '5m',],
            backendWords: ['--backend', backend,],
            sandbox,
          },);
          expect(result.exitCode,).not.toBe(0,);
          expect(result.stderr,).toContain('--delete-after',);
          expect(result.stderr,).toContain(backend,);
          expect(result.stderr,).toContain('no such setting',);
          expect(result.stderr,).toContain('Google Cloud',);
        }
      },
    },),
  ],
},);
