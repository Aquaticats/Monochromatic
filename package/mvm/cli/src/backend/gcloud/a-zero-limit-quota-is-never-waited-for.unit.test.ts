/**
 Controls for a Google Cloud quota refusal whose limit is zero: the refusal is
 read with its limit, every option of that family in that region is left out for
 the rest of the command, and the create goes to its next option at once or ends
 without waiting for that quota.

 The `gcloud` program, machine types, zones and prices here are stand-ins; no
 provider is reached. The graphics-card refusal is the one Google Cloud printed
 to a `run-commit` create on 2027-01-02T02:07 UTC.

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
  GCLOUD_DATA_DIR_ENV,
  emptyGcloudFamilyQuotaPass,
  gcloudFamilyQuotaLeavesOptionOut,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
  recordGcloudFamilyQuotaRefused,
  type GcloudCreateOption,
  type GcloudProvisioningModel,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  prepareEndedRun,
  startEndedRun,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
} from './fixture.gcloud-world.ts';

//region Constants

/**
 Google Cloud's refusal for a graphics-card family quota of zero, recorded from
 the `run-commit` create of 2027-01-02T02:07 UTC.
 */
const INCIDENT_REFUSAL = "(gcloud.compute.instances.create) Could not fetch resource: - QUOTA_EXCEEDED: Quota 'GPUS_PER_GPU_FAMILY' exceeded. Limit: 0.0 in region australia-southeast2.";

/**
 Seconds a case allows a quota wait, long enough that a wait for a zero limit
 would show.
 */
const WAIT_SECONDS = 2;

/**
 Seconds a case allows for a quota that gets room again; the wait ends with the
 quota's first room, so only a run that never gets any takes this long.
 */
const ROOM_COMES_WITHIN_SECONDS = '60';

/**
 Milliseconds between two quota retries, so a real wait ends within the case.
 */
const RETRY_MS = '50';

/**
 A stand-in public key line, shaped like `ssh-keygen`'s output and marked as a
 stand-in: no `ssh` or `ssh-keygen` reads it in these cases.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

//endregion Constants

//region Helpers

/**
 Builds one priced option for a family quota pass fixture.

 @param machineType - machine type of the option

 @param memoryGiB - memory of the option in gibibytes

 @param model - provisioning model of the option

 @param region - region of the option

 @param vcpus - virtual CPUs of the option

 @param zone - zone of the option

 @returns the priced option
 */
function optionOf({
  machineType,
  memoryGiB,
  model,
  region,
  vcpus,
  zone,
}: {
  readonly machineType: string;
  readonly memoryGiB: number;
  readonly model: GcloudProvisioningModel;
  readonly region: string;
  readonly vcpus: number;
  readonly zone: string;
},): GcloudCreateOption {
  return {
    attempt: {
      bootDiskType: 'pd-balanced',
      machineType,
      memoryGiB,
      priceList: {
        readOn: '2026-12-19',
        status: 'current',
      },
      region,
      vcpus,
      zone,
    },
    model,
  };
}

/**
 Writes a disposable host keypair under the sandbox's state directory so no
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
  return { [GCLOUD_DATA_DIR_ENV]: dir, };
}

/**
 Instance create calls the stand-in recorded, as joined command lines.

 @param state - stand-in state directory

 @returns joined command lines of every instance create
 */
async function instanceCreates(state: string,): Promise<readonly string[]> {
  return (await gcloudCalls({ state, },))
    .filter(function isCreate(call,) {
      return call.join(' ',)
        .startsWith('compute instances create',);
    },)
    .map(function joined(call,) {
      return call.join(' ',);
    },);
}

//endregion Helpers

await describe({
  name: 'a Google Cloud quota with a limit of zero',
  children: [
    it({
      name: 'reads a limit of zero from the graphics-card family refusal and keeps an unreadable or positive graphics-card limit waiting',
      fn: async () => {
        expect(optionQuotaRefusalOf({
          stderr: INCIDENT_REFUSAL,
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toEqual({
          metric: 'GPUS_PER_GPU_FAMILY',
          region: 'australia-southeast2',
          zeroLimit: true,
        },);
        expect(optionQuotaRefusalOf({
          stderr: "Quota 'GPUS_PER_GPU_FAMILY' exceeded. Limit: 1.0 in region australia-southeast2",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(NO_OPTION_QUOTA_REFUSAL,);
        expect(optionQuotaRefusalOf({
          stderr: "Quota 'GPUS_PER_GPU_FAMILY' exceeded in region australia-southeast2",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(NO_OPTION_QUOTA_REFUSAL,);
      },
    },),
    it({
      name: 'leaves out every size and model of a zero-limit family and region in the pass',
      fn: async () => {
        /**
         Pass holding one graphics-card family refusal with a limit of zero.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        recordGcloudFamilyQuotaRefused({
          attempt: optionOf({
            machineType: 'a3-highgpu-4g',
            memoryGiB: 208,
            model: 'SPOT',
            region: 'australia-southeast2',
            vcpus: 112,
            zone: 'australia-southeast2-b',
          },).attempt,
          pass,
          quota: {
            metric: 'GPUS_PER_GPU_FAMILY',
            region: 'australia-southeast2',
            zeroLimit: true,
          },
        },);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: optionOf({
            machineType: 'a3-highgpu-4g',
            memoryGiB: 208,
            model: 'STANDARD',
            region: 'australia-southeast2',
            vcpus: 112,
            zone: 'australia-southeast2-c',
          },),
          refused: pass.refused,
        },),).toBe(true,);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: optionOf({
            machineType: 'a3-highcpu-4',
            memoryGiB: 16,
            model: 'SPOT',
            region: 'australia-southeast2',
            vcpus: 4,
            zone: 'australia-southeast2-a',
          },),
          refused: pass.refused,
        },),).toBe(true,);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: optionOf({
            machineType: 'a3-highcpu-4',
            memoryGiB: 16,
            model: 'SPOT',
            region: 'europe-west1',
            vcpus: 4,
            zone: 'europe-west1-a',
          },),
          refused: pass.refused,
        },),).toBe(false,);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: optionOf({
            machineType: 'e2-standard-4',
            memoryGiB: 16,
            model: 'SPOT',
            region: 'australia-southeast2',
            vcpus: 4,
            zone: 'australia-southeast2-a',
          },),
          refused: pass.refused,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'a spot quota of zero leaves the machines in that Google keeps',
      fn: async () => {
        /**
         Pass holding one refusal of a spot quota with a limit of zero.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        /**
         The refused machine, as a spot one and as one Google keeps.
         */
        const wanted = {
          machineType: 'c3-highcpu-4',
          memoryGiB: 8,
          region: 'us-central1',
          vcpus: 4,
          zone: 'us-central1-a',
        } as const;
        recordGcloudFamilyQuotaRefused({
          attempt: optionOf({
            ...wanted,
            model: 'SPOT',
          },).attempt,
          pass,
          quota: {
            metric: 'PREEMPTIBLE_CPUS',
            region: 'us-central1',
            zeroLimit: true,
          },
        },);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: optionOf({
            ...wanted,
            model: 'SPOT',
          },),
          refused: pass.refused,
        },),).toBe(true,);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: optionOf({
            ...wanted,
            model: 'STANDARD',
          },),
          refused: pass.refused,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'goes to the next option at once without waiting when a create is refused by the graphics-card family quota of zero',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         World whose first create is refused with the incident refusal and
         whose next option in another family can be made.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            createQuotaRefusalText: INCIDENT_REFUSAL,
            createQuotaRefusals: 1,
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'australia-southeast2-a', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'australia-southeast2-b', },
            ],
            zones: [
              { name: 'australia-southeast2-a', region: 'australia-southeast2', status: 'UP', },
              { name: 'australia-southeast2-b', region: 'australia-southeast2', status: 'UP', },
            ],
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk', '--quota-wait-seconds', String(WAIT_SECONDS,),],
          prepared,
          sandbox,
        },);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).toBe(0,);
        expect(ended.stderr,).toContain("Quota 'GPUS_PER_GPU_FAMILY' has a limit of 0 in region australia-southeast2",);
        expect(ended.stderr,).not.toContain('waiting for room on Google Cloud',);
        /**
         Instance creates the stand-in recorded.
         */
        const creates = await instanceCreates(prepared.state,);
        expect(creates,).toHaveLength(2,);
        expect(creates[0],).toContain('--machine-type=c3-highcpu-4',);
        expect(creates[0],).toContain('--zone=australia-southeast2-a',);
        expect(creates[1],).toContain('--machine-type=e2-standard-4',);
        expect(creates[1],).toContain('--zone=australia-southeast2-b',);
      },
    },),
    it({
      name: 'ends at once and names the zero quota and its region when no option is left',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         World whose only offered family is refused by a family quota of zero.
         */
        const prepared = await prepareEndedRun({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 0, metric: 'C3_CPUS', region: 'us-central1', },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
            ],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
            ],
          },
        },);
        /**
         The run under test.
         */
        const run = startEndedRun({
          extraArgs: ['--keep-no-disk', '--quota-wait-seconds', String(WAIT_SECONDS,),],
          prepared,
          sandbox,
        },);
        /**
         How the run ended.
         */
        const ended = await run.ended;
        expect(ended.code,).not.toBe(0,);
        expect(ended.stderr,).toContain("Quota 'C3_CPUS' has a limit of 0 in region us-central1",);
        expect(ended.stderr,).toContain('raise that quota for us-central1 in Google Cloud',);
        expect(ended.stderr,).not.toContain('waiting for room on Google Cloud',);
        expect(await instanceCreates(prepared.state,),).toHaveLength(1,);
      },
    },),
    it({
      name: 'leaves every option of a zero-limit family and region out in later passes too while waiting for a quota above zero',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose C3 quota in us-central1 has limit zero and whose
         E2 quota in Montreal is full twice, waitable.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [
              { limit: 0, metric: 'C3_CPUS', region: 'us-central1', },
              { limit: 24, metric: 'E2_CPUS', region: 'northamerica-northeast1', times: 2, },
            ],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-b', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
            ],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'us-central1-b', region: 'us-central1', status: 'UP', },
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        /**
         The command under test.
         */
        const result = await runCli({
          args: [
            'create',
            'dev',
            '--location',
            'us-central1-a,us-central1-b,northamerica-northeast1-a',
            '--quota-wait-seconds',
            ROOM_COMES_WITHIN_SECONDS,
          ],
          backendWords: ['--backend', 'gcloud',],
          env: {
            ...gcloudEnv({ state, },),
            ...await hostKeyEnv({ sandbox, },),
            MVM_GCLOUD_QUOTA_RETRY_MS: RETRY_MS,
          },
          sandbox,
        },);
        expect((result.exitCode === 0) ? '' : result.stderr,).toBe('',);
        expect(result.stdout,).toContain("Quota 'C3_CPUS' has a limit of 0 in region us-central1",);
        expect(result.stdout,).toContain('waiting for room on Google Cloud',);
        /**
         Instance creates the stand-in recorded.
         */
        const creates = await instanceCreates(state,);
        expect(creates,).toHaveLength(4,);
        expect(creates.filter(function isC3(line,) {
          return line.includes('--machine-type=c3-highcpu-4',);
        },),).toHaveLength(1,);
        expect(creates.some(function inSecondZone(line,) {
          return line.includes('--zone=us-central1-b',);
        },),).toBe(false,);
        expect(creates.at(-1,),).toContain('--zone=northamerica-northeast1-a',);
      },
    },),
  ],
},);
