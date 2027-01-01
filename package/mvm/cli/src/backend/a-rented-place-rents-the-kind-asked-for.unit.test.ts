/**
 Controls for `--rental spot|on-demand` through the built `mvm`: Google Cloud
 rents the provisioning model asked for and prices that model's rate in `sizes`,
 Amazon rents the market asked for, Beam and its container rent the tiers of the
 kind asked for, and a local or host backend refuses the option when named alone.

 Every provider answer comes from the stand-ins; no provider is reached.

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
  runCli,
} from '../fixture.cli-harness.ts';
import { it, } from '../fixture.test-limits.ts';
import {
  beamEnv,
  prepareBeamWorld,
} from './beam/fixture.beam-world.ts';
import {
  gcloudCalls,
  gcloudEnv,
  gcloudHostKeyEnv,
  prepareGcloudWorld,
} from './gcloud/fixture.gcloud-world.ts';
import {
  awsEnv,
  prepareAwsWorld,
} from './aws/fixture.aws-world.ts';
import { STAND_IN_RUNTIME, } from '../fixture.stand-in-runtime.ts';

/**
 The machine types and zones both Google Cloud worlds offer.

 @returns the world fields
 */
function gcloudWorld() {
  return {
    machineTypes: [
      { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
    ],
    zones: [
      { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
    ],
  };
}

await describe({
  name: 'a rented place rents the kind asked for',
  concurrency: 2,
  children: [
    //region Google Cloud

    it({
      name: 'Google Cloud create rents STANDARD for on-demand and SPOT for spot, and its ready line names the kind',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({ sandbox, world: gcloudWorld(), },);
        const env = { ...gcloudEnv({ state, }), ...await gcloudHostKeyEnv({ sandbox, }), };
        const onDemand = await runCli({
          args: ['create', 'dev-od', '--rental', 'on-demand', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(onDemand.exitCode,).toBe(0,);
        expect(`${onDemand.stdout}${onDemand.stderr}`,).toContain('rented as on-demand',);
        const spot = await runCli({
          args: ['create', 'dev-sp', '--rental', 'spot', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(spot.exitCode,).toBe(0,);
        expect(`${spot.stdout}${spot.stderr}`,).toContain('rented as spot',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call: readonly string[],) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates.find((call) => call.includes('mvm-dev-od'),),).toContain('--provisioning-model=STANDARD',);
        expect(creates.find((call) => call.includes('mvm-dev-sp'),),).toContain('--provisioning-model=SPOT',);
      },
    },),
    it({
      name: 'Google Cloud sizes prices the standard rate for on-demand and the spot rate for spot',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({ sandbox, world: gcloudWorld(), },);
        const env = gcloudEnv({ state, },);
        const onDemand = await runCli({
          args: ['sizes', '--rental', 'on-demand', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(onDemand.exitCode,).toBe(0,);
        expect(onDemand.stdout,).toContain('by the standard rate',);
        expect(onDemand.stdout,).not.toContain('USD per hour spot',);
        const spot = await runCli({
          args: ['sizes', '--rental', 'spot', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(spot.exitCode,).toBe(0,);
        expect(spot.stdout,).toContain('by the spot rate',);
      },
    },),
    it({
      name: 'Google Cloud sizes prices --no-spot like --rental on-demand',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({ sandbox, world: gcloudWorld(), },);
        const env = gcloudEnv({ state, },);
        const onDemand = await runCli({
          args: ['sizes', '--rental', 'on-demand', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        const noSpot = await runCli({
          args: ['sizes', '--no-spot', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(noSpot.exitCode,).toBe(0,);
        expect(noSpot.stdout,).toContain('by the standard rate',);
        expect(noSpot.stdout,).not.toContain('USD per hour spot',);
      },
    },),
    it({
      name: 'Google Cloud create makes the same kept machine for --no-spot as for --rental on-demand',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({ sandbox, world: gcloudWorld(), },);
        const env = { ...gcloudEnv({ state, }), ...await gcloudHostKeyEnv({ sandbox, }), };
        const onDemand = await runCli({
          args: ['create', 'dev-od', '--rental', 'on-demand', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        const noSpot = await runCli({
          args: ['create', 'dev-ns', '--no-spot', '--location', 'northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(onDemand.exitCode,).toBe(0,);
        expect(noSpot.exitCode,).toBe(0,);
        expect(`${onDemand.stdout}${onDemand.stderr}`,).toContain('rented as on-demand',);
        expect(`${noSpot.stdout}${noSpot.stderr}`,).toContain('rented as on-demand',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call: readonly string[],) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        const onDemandCall = creates.find((call) => call.includes('mvm-dev-od'),);
        const noSpotCall = creates.find((call) => call.includes('mvm-dev-ns'),);
        expect(onDemandCall,).toContain('--provisioning-model=STANDARD',);
        expect(noSpotCall,).toContain('--provisioning-model=STANDARD',);
        expect(noSpotCall,).not.toContain('--provisioning-model=SPOT',);
      },
    },),

    //endregion Google Cloud

    //region Amazon

    it({
      name: 'Amazon create rents an on-demand machine when on-demand is asked for',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareAwsWorld({
          sandbox,
          world: {
            machines: {},
            regions: {
              'us-east-1': {
                onDemand: { 'm7i.xlarge': '0.2016000000', },
                quotas: { 'L-1216C47A': 32, 'L-34B43A08': 32, },
                spot: [{ type: 'm7i.xlarge', usd: '0.0800', zone: 'us-east-1a', },],
                types: [{ memoryMiB: 16_384, name: 'm7i.xlarge', vcpus: 4, },],
              },
            },
          },
        },);
        const data = join(sandbox.home, '.local', 'share', 'mvm', 'aws',);
        await mkdir(data, { recursive: true, },);
        await writeFile(join(data, 'id_ed25519',), 'a stand-in private key',);
        await writeFile(join(data, 'id_ed25519.pub',), 'ssh-ed25519 AAAAstandin mvm\n',);
        const ssh = JSON.stringify([
          STAND_IN_RUNTIME,
          join(import.meta.dirname, 'aws', 'fixture.aws-ssh-stand-in.ts',),
          'ssh',
        ],);
        const env = {
          ...awsEnv({ state, },),
          MVM_AWS_RETRY_MS: '10',
          MVM_AWS_SCP_COMMAND: ssh,
          MVM_AWS_SESSION_PLUGIN: JSON.stringify([process.execPath, '--eval', '0',],),
          MVM_AWS_SSH_COMMAND: ssh,
        };
        const result = await runCli({
          args: ['create', 'dev', '--location', 'us-east-1', '--rental', 'on-demand',],
          backendWords: ['--backend', 'aws',],
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const said = `${result.stdout}${result.stderr}`;
        expect(said,).toContain('m7i.xlarge on-demand');
        expect(said,).toContain('rented as on-demand',);
        expect(said,).not.toContain('made mvm-dev as m7i.xlarge spot');
      },
    },),

    //endregion Amazon

    //region Beam

    it({
      name: 'Beam create asks shared for on-demand and names the kind, and asks no spot tier',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({ machines: {}, sandbox, },);
        const result = await runCli({
          args: ['create', '--vcpus', '2', '--memory', '4', 'dev-01', '--rental', 'on-demand',],
          backendWords: ['--backend', 'beam',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('on Beam\'s shared tier',);
        expect(result.stdout,).toContain('rented as on-demand',);
        expect(result.stdout,).not.toContain('on Beam\'s spot tier',);
      },
    },),
    it({
      name: 'Beam create asking for spot refuses when spot has no room instead of taking a kept tier',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({ machines: {}, sandbox, scenario: { unavailableTiers: ['spot',], }, },);
        const result = await runCli({
          args: ['create', '--vcpus', '2', '--memory', '4', 'dev-sp', '--rental', 'spot',],
          backendWords: ['--backend', 'beam',],
          env: beamEnv({ state, },),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        const said = `${result.stdout}${result.stderr}`;
        expect(said,).toContain('no Beam tier could take');
        expect(said,).not.toContain('on Beam\'s shared tier');
      },
    },),

    //endregion Beam

    //region Local and host places

    it({
      name: 'a local or host backend named alone with --rental refuses in one sentence saying why',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const emptyHosts = join(sandbox.home, 'no-hosts.jsonc',);
        await writeFile(emptyHosts, '{}\n',);
        const env = { MVM_HOSTS_FILE: emptyHosts, };
        const cases = [
          { backend: 'libvirt', args: ['create', 'dev-01', '--rental', 'spot',], phrase: 'the libvirt backend rents nothing: its machines run on this computer', },
          { backend: 'podman', args: ['sizes', '--rental', 'on-demand',], phrase: 'the podman backend rents nothing: its machines run on this computer', },
          { backend: 'podman', args: ['sizes', '--no-spot',], phrase: 'the podman backend rents nothing: its machines run on this computer', },
          { backend: 'hyper-v', args: ['run-commit', '--rental', 'spot', '--', 'true',], phrase: 'the hyper-v backend rents nothing: its machines run on the Windows computer', },
          { backend: 'utm', args: ['run', '--rental', 'on-demand', '--', 'true',], phrase: 'the utm backend rents nothing: its machines run on the Mac', },
        ];
        for (const entry of cases) {
          // oxlint-disable-next-line no-await-in-loop -- one built command at a time so the child processes do not pile up
          const result = await runCli({
            args: entry.args,
            backendWords: ['--backend', entry.backend,],
            env,
            sandbox,
          },);
          expect(result.exitCode,).not.toBe(0,);
          expect(result.stderr,).toContain(entry.phrase,);
          expect(result.stderr,).toContain(`--rental ${entry.args.includes('spot',) ? 'spot' : 'on-demand'}`,);
        }
      },
    },),
    it({
      name: '--no-spot beside --rental spot is refused naming both words',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['create', 'dev-01', '--no-spot', '--rental', 'spot',],
          backendWords: ['--backend', 'gcloud',],
          env: {},
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('--no-spot',);
        expect(result.stderr,).toContain('--rental spot',);
      },
    },),

    //endregion Local and host places
  ],
},);
