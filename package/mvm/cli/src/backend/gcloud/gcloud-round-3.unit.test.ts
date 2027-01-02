/**
 Controls for the Google Cloud backend's create, exec, shell, push, pull, clone,
 run, update and quota wait through the built `mvm` and the stand-in `gcloud`
 command.

 Every case runs with a disposable `HOME`, a `PATH` holding only the sandbox's
 stand-ins, a disposable host keypair so no `ssh-keygen` runs, and
 `MVM_GCLOUD_COMMAND` naming `fixture.gcloud-cli-stand-in.ts`: no provider is
 asked anything, and no cloud machine exists anywhere. The stand-in's records
 stand in for Google Cloud's answers and rest on the installed client's message
 schema and the probe record, not on a capture of a provider answer.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { execFileSync, } from 'node:child_process';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  customMachineTypeName,
  customNeedsExtensions,
  DEFAULT_LINUX_DISK_GIB,
  describeGcloudCreate,
  gcloudCreateArgs,
  gcloudImageArgs,
  gcloudLabelsOf,
  gcloudMachineTypeArgs,
  gcloudMetadataArg,
  gcloudNetworkArgs,
  gcloudPriceRowOf,
  gcloudProvisioningArgs,
  gcloudRouteArgs,
  gcloudScpFlagArgs,
  gcloudSshBaseArgs,
  gcloudSshFlagArgs,
  QUOTED_END_CHARACTERS,
  quotaRefOf,
  roundPrefixOf,
  snapshotNameOf,
  type GcloudCreateAttempt,
  type GcloudCustomType,
  type GcloudPriceRow,
  type GcloudProvisioningModel,
} from '../../../dist/final/node/index.mjs';
import {
  cliEnvironment,
  createSandbox,
  MVM_UNDER_TEST,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { fixtureGcloudPriceListRead, } from '../price-lists/fixture.price-lists.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
} from './fixture.gcloud-world.ts';
import {
  it,
  UNDECIDING_QUOTA_WAIT_SECONDS,
} from '../../fixture.test-limits.ts';

//region Helpers

/**
 The backend words every CLI case names.
 */
const GCLOUD_WORDS: readonly string[] = [
  '--backend',
  'gcloud',
];

/**
 A stand-in public key line, shaped like `ssh-keygen`'s output and marked as a
 stand-in: no `ssh` or `ssh-keygen` reads it in these cases, and it carries no
 real key material.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 The metadata flag of a create whose guest is to call itself by its machine name.

 @param guestName - the machine's full name

 @returns the whole argument

 @example
 ```ts
 namedGuestMetadata('mvm-dev-01');
 ```
 */
function namedGuestMetadata(guestName: string,): string {
  return `--metadata=^|||^ssh-keys=ubuntu:${STAND_IN_PUBLIC_KEY}|||user-data=#cloud-config\npreserve_hostname: false\nprefer_fqdn_over_hostname: false\ncreate_hostname_file: true\nhostname: ${guestName}\n`;
}

/**
 The standard zones the stand-in worlds offer, Montreal first.

 @returns the zone records
 */
function standardZones() {
  return [
    { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
    { name: 'northamerica-northeast1-b', region: 'northamerica-northeast1', status: 'UP', },
    { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
  ] as const;
}

/**
 The machine types the stand-in worlds offer: n4-highcpu-4 (cheapest spot) and
 n4-standard-4 in Montreal, and n4-highcpu-4 in Iowa.

 @returns the machine type records
 */
function standardMachineTypes() {
  return [
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
    { guestCpus: 4, memoryMb: 16_384, name: 'n4-standard-4', zone: 'northamerica-northeast1-a', },
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-b', },
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'us-central1-a', },
  ] as const;
}

/**
 Writes a disposable host keypair under the sandbox's state directory so no
 `ssh-keygen` runs, and answers the environment naming it.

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
 Runs one command of the built `mvm` against the stand-in.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams
 */
async function runGcloudCli({
  args,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: GCLOUD_WORDS,
    env,
    sandbox,
  },);
}

/**
 One create attempt for the pure line and argument controls.

 @param overrides - fields to replace on the standard Montreal spot attempt

 @returns the attempt
 */
type AttemptOverrides = {
  readonly bootDiskType?: GcloudCreateAttempt['bootDiskType'];
  readonly custom?: GcloudCustomType;
  readonly machineType?: string;
  readonly memoryGiB?: number;
  readonly priceRow?: GcloudPriceRow;
  readonly region?: string;
  readonly vcpus?: number;
  readonly zone?: string;
};

function montrealAttempt(overrides: AttemptOverrides = {},): GcloudCreateAttempt {
  const prices = fixtureGcloudPriceListRead();
  const row = gcloudPriceRowOf({
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    prices,
    region: 'northamerica-northeast1',
    vcpus: 4,
  },);
  if ((typeof row) === 'symbol')
    throw new Error('the price list holds no n4-highcpu-4 row in northamerica-northeast1',);
  return {
    bootDiskType: 'hyperdisk-balanced',
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    priceList: {
      readOn: '2026-12-19',
      status: 'current',
    },
    priceRow: row,
    region: 'northamerica-northeast1',
    vcpus: 4,
    zone: 'northamerica-northeast1-a',
    ...overrides,
  };
}

/**
 The floors in effect for the pure line controls.

 @returns floors in effect
 */
function defaultFloors() {
  return {
    fromDefault: true,
    request: { memoryGiB: 8, vcpus: 4, },
  };
}

//endregion Helpers

await describe({
  name: 'Google Cloud create arguments, lines and pure helpers',
  children: [
    it({
      name: 'names the provider, type, model, zone, read date and pinned hourly figure on the create line',
      fn: async () => {
        /**
         The Montreal spot attempt.
         */
        const attempt = montrealAttempt();
        for (const model of ['SPOT', 'STANDARD',] as const) {
          /**
           One create line.
           */
          const line = describeGcloudCreate({
            attempt,
            floors: defaultFloors(),
            fullName: 'mvm-dev',
            model,
          },);
          expect(line,).toContain('Google Cloud',);
          expect(line,).toContain('creating mvm-dev on Google Cloud as n4-highcpu-4',);
          expect(line,).toContain('in northamerica-northeast1-a (northamerica-northeast1)',);
          expect(line,).toContain(model,);
          expect(line,).toContain('2026-12-19',);
          expect(line,).toContain('excluding tax',);
        }
        expect(describeGcloudCreate({
          attempt,
          floors: defaultFloors(),
          fullName: 'mvm-dev',
          model: 'SPOT',
        },),).toContain('0.02964 USD per hour',);
        expect(describeGcloudCreate({
          attempt,
          floors: defaultFloors(),
          fullName: 'mvm-dev',
          model: 'STANDARD',
        },),).toContain('0.168556392 USD per hour',);
        /**
         A standard create in another region, whose standard rate the price list carries.
         */
        const iowaRow = gcloudPriceRowOf({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices: fixtureGcloudPriceListRead(),
          region: 'us-central1',
          vcpus: 4,
        },);
        if ((typeof iowaRow) === 'symbol')
          throw new Error('the price list holds no n4-highcpu-4 row in us-central1',);
        const iowaStandard = describeGcloudCreate({
          attempt: montrealAttempt({
            machineType: 'n4-highcpu-4',
            priceRow: iowaRow,
            region: 'us-central1',
            zone: 'us-central1-a',
          },),
          floors: defaultFloors(),
          fullName: 'mvm-dev',
          model: 'STANDARD',
        },);
        expect(iowaStandard,).toContain('0.15308 USD per hour',);
        expect(iowaStandard,).toContain('2026-12-19',);
      },
    },),
    it({
      name: 'builds custom machine types with their published premium and the extended flag only outside the standard ratio',
      fn: async () => {
        expect(customMachineTypeName({
          memoryGiB: 8,
          vcpus: 4,
          vmType: 'e2',
        },),).toBe('e2-custom-4-8192',);
        expect(customNeedsExtensions({
          memoryGiB: 8,
          vcpus: 4,
          vmType: 'e2',
        },),).toBe(false,);
        expect(customNeedsExtensions({
          memoryGiB: 64,
          vcpus: 4,
          vmType: 'e2',
        },),).toBe(true,);
        /**
         A custom attempt.
         */
        const customAttempt = montrealAttempt({
          bootDiskType: 'pd-balanced',
          custom: { memoryGiB: 32, vcpus: 4, vmType: 'e2', },
          machineType: 'e2-custom-4-32768',
          memoryGiB: 32,
        },);
        /**
         The custom line.
         */
        const line = describeGcloudCreate({
          attempt: customAttempt,
          floors: defaultFloors(),
          fullName: 'mvm-dev',
          model: 'SPOT',
        },);
        expect(line,).toContain('Google Cloud',);
        expect(line,).toContain('e2-custom-4-32768',);
        expect(line,).toContain('5% premium',);
        expect(gcloudMachineTypeArgs(customAttempt,),).toContain('--custom-cpu=4',);
        expect(gcloudMachineTypeArgs(customAttempt,),).toContain('--custom-memory=32GB',);
        expect(gcloudMachineTypeArgs(customAttempt,),).toContain('--custom-vm-type=e2',);
        expect(gcloudMachineTypeArgs(customAttempt,),).not.toContain('--custom-extensions',);
        expect(
          gcloudMachineTypeArgs(montrealAttempt({
            bootDiskType: 'pd-balanced',
            custom: { memoryGiB: 128, vcpus: 4, vmType: 'e2', },
            machineType: 'e2-custom-4-131072',
          },),),
        ).toContain('--custom-extensions',);
      },
    },),
    it({
      name: 'writes the round label, image, network, credential and metadata arguments',
      fn: async () => {
        expect(roundPrefixOf('qd-03',),).toBe('qd-',);
        expect(roundPrefixOf('dev',),).toBe('',);
        expect(gcloudLabelsOf('qd-03',),).toBe('mvm=true,mvm-round=qd-',);
        expect(gcloudLabelsOf('dev',),).toBe('mvm=true',);
        expect(gcloudImageArgs(),).toEqual([
          '--image-family=ubuntu-2604-lts-amd64',
          '--image-project=ubuntu-os-cloud',
        ],);
        expect(gcloudImageArgs({ image: 'ubuntu', },),).toEqual(gcloudImageArgs(),);
        expect(gcloudImageArgs({ image: 'debian-12', },),).toEqual([
          '--image=debian-12',
          '--image-project=ubuntu-os-cloud',
        ],);
        expect(gcloudImageArgs({ image: 'projects/p/global/images/i', },),).toEqual(['--image=projects/p/global/images/i',],);
        expect(gcloudNetworkArgs('iap-nat',),).toContain('--no-address',);
        expect(gcloudNetworkArgs('external-ip',),).not.toContain('--no-address',);
        expect(gcloudNetworkArgs('iap-external-ip',),).not.toContain('--no-address',);
        expect(gcloudMetadataArg({ publicKey: STAND_IN_PUBLIC_KEY, },),).toBe(
          `--metadata=ssh-keys=ubuntu:${STAND_IN_PUBLIC_KEY}`,
        );
        expect(() => gcloudMetadataArg({ publicKey: 'ssh-ed25519 A, mvm', },)).toThrow('--metadata',);
        expect(gcloudMetadataArg({
          guestName: 'mvm-dev-01',
          publicKey: STAND_IN_PUBLIC_KEY,
        },),).toBe(namedGuestMetadata('mvm-dev-01',),);
        expect(gcloudProvisioningArgs('SPOT',),).toEqual([
          '--provisioning-model=SPOT',
          '--instance-termination-action=DELETE',
        ],);
        expect(gcloudProvisioningArgs('STANDARD',),).toEqual(['--provisioning-model=STANDARD',],);
        /**
         Complete create arguments for a spot create on the IAP route.
         */
        const args = gcloudCreateArgs({
          attempt: montrealAttempt(),
          fullName: 'mvm-dev-01',
          labels: 'mvm=true',
          model: 'SPOT',
          projectArgs: [],
          publicKey: STAND_IN_PUBLIC_KEY,
          route: 'iap-nat',
        },);
        expect(args.slice(0, 4,),).toEqual(['compute', 'instances', 'create', 'mvm-dev-01',],);
        expect(args,).toContain('--machine-type=n4-highcpu-4',);
        expect(args,).toContain(`--boot-disk-size=${String(DEFAULT_LINUX_DISK_GIB,)}GB`,);
        expect(args,).toContain('--boot-disk-type=hyperdisk-balanced',);
        expect(args,).toContain('--no-service-account',);
        expect(args,).toContain('--no-scopes',);
        expect(args,).toContain('--no-address',);
        expect(args,).toContain('--labels=mvm=true',);
        expect(args,).toContain(namedGuestMetadata('mvm-dev-01',),);
        expect(args,).toContain('--instance-termination-action=DELETE',);
        expect(args,).toContain('--zone=northamerica-northeast1-a',);
        /**
         Arguments with a snapshot and standard model.
         */
        const cloned = gcloudCreateArgs({
          attempt: montrealAttempt(),
          fullName: 'mvm-dev-02',
          labels: 'mvm=true',
          model: 'STANDARD',
          projectArgs: ['--project=stand-in-project',],
          publicKey: STAND_IN_PUBLIC_KEY,
          route: 'external-ip',
          snapshot: 'mvm-clone-dev-abc',
        },);
        expect(cloned,).toContain('--source-snapshot=mvm-clone-dev-abc',);
        expect(cloned,).not.toContain(`--boot-disk-size=${String(DEFAULT_LINUX_DISK_GIB,)}GB`,);
        expect(cloned,).not.toContain('--no-address',);
        expect(cloned,).toContain('--project=stand-in-project',);
      },
    },),
    it({
      name: 'passes explicit OpenSSH options through gcloud ssh and scp flags and extracts a quoted quota name',
      fn: async () => {
        /**
         Key path the flags name.
         */
        const keyPath = '/d/id_ed25519';
        /**
         Known-hosts path the flags name.
         */
        const knownHostsPath = '/d/known_hosts';
        expect(gcloudSshFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain('--ssh-flag=-F',);
        expect(gcloudSshFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain('--ssh-flag=/dev/null',);
        expect(gcloudSshFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain(`--ssh-flag=-i`,);
        expect(gcloudSshFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain(`--ssh-flag=${keyPath}`,);
        expect(gcloudSshFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain(`--ssh-flag=UserKnownHostsFile=${knownHostsPath}`,);
        expect(gcloudSshFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain('--ssh-flag=StrictHostKeyChecking=accept-new',);
        expect(gcloudScpFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain('--scp-flag=-F',);
        expect(gcloudScpFlagArgs({
          keyPath,
          knownHostsPath,
        },),).toContain('--scp-flag=/dev/null',);
        expect(gcloudRouteArgs('iap-nat',),).toEqual(['--tunnel-through-iap',],);
        expect(gcloudRouteArgs('iap-external-ip',),).toEqual(['--tunnel-through-iap',],);
        expect(gcloudRouteArgs('external-ip',),).toEqual([],);
        expect(gcloudSshBaseArgs({
          keyPath,
          knownHostsPath,
          route: 'iap-nat',
          zone: 'us-central1-a',
        },),).toContain('--plain',);
        expect(gcloudSshBaseArgs({
          keyPath,
          knownHostsPath,
          route: 'iap-nat',
          zone: 'us-central1-a',
        },),).toContain('--tunnel-through-iap',);
        expect(quotaRefOf("Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0",),).toBe('CPUS_ALL_REGIONS',);
        expect(quotaRefOf('code: QUOTA_EXCEEDED',),).toBe('',);
        /**
         Snapshot name shape.
         */
        const snapshot = snapshotNameOf('dev-02',);
        expect(snapshot,).toContain('mvm-clone-dev-02-',);
        expect(snapshot.length,).toBeLessThanOrEqual(63,);
      },
    },),
  ],
},);

await describe({
  name: 'Google Cloud create through the stand-in',
  concurrency: 8,
  children: [
    it({
      name: 'creates the cheapest fitting type on spot with credential-less metadata, labels and an address of its own behind IAP',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding zones and machine types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Google Cloud',);
        expect(result.stdout,).toContain('n4-highcpu-4',);
        expect(result.stdout,).toContain('SPOT',);
        expect(result.stdout,).toContain('0.02964 USD per hour',);
        expect(result.stdout,).toContain('2026-12-19',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        expect(result.stdout,).not.toContain('203.0.113.7',);
        /**
         World after the create.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toHaveLength(1,);
        expect(world.instances?.at(0,)?.name,).toBe('mvm-dev',);
        expect(world.instances?.at(0,)?.labels,).toEqual({ mvm: 'true', },);
        expect(world.disks,).toHaveLength(1,);
        expect(world.disks?.at(0,)?.labels,).toEqual({ mvm: 'true', },);
        /**
         Recorded create calls.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The instances create call.
         */
        const createCall = calls.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toBeDefined();
        expect(createCall,).toContain('--machine-type=n4-highcpu-4',);
        expect(createCall,).toContain('--boot-disk-type=hyperdisk-balanced',);
        expect(createCall,).toContain('--no-service-account',);
        expect(createCall,).toContain('--no-scopes',);
        expect(createCall,).not.toContain('--no-address',);
        expect(createCall,).toContain('--tags=mvm-ssh',);
        expect(createCall,).toContain('--labels=mvm=true',);
        expect(createCall,).toContain('--provisioning-model=SPOT',);
        expect(createCall,).toContain('--instance-termination-action=DELETE',);
        expect(createCall,).toContain(namedGuestMetadata('mvm-dev',),);
      },
    },),
    it({
      name: 'falls back from spot to standard in the same zone on a capacity refusal',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose zone refuses spot capacity.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            spotCapacityZones: ['northamerica-northeast1-a',],
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('trying the next priced option',);
        expect(result.stdout,).toContain('STANDARD',);
        expect(result.stdout,).toContain('0.168556392 USD per hour',);
        expect(result.stdout,).toContain('Google Cloud',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        /**
         Create calls the stand-in recorded.
         */
        const calls = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(calls,).toHaveLength(2,);
        expect(calls.at(0,),).toContain('--provisioning-model=SPOT',);
        expect(calls.at(1,),).toContain('--provisioning-model=STANDARD',);
        expect(calls.at(1,),).not.toContain('--instance-termination-action=DELETE',);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
      },
    },),
    it({
      name: 'moves to the next priced zone spot before a dearer standard when the first spot refuses capacity',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first zone refuses spot and standard, the second
         refusing nothing.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            spotCapacityZones: ['northamerica-northeast1-a',],
            standardCapacityZones: ['northamerica-northeast1-a',],
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a,northamerica-northeast1-b',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('trying the next priced option',);
        expect(result.stdout,).toContain('in northamerica-northeast1-b',);
        /**
         Create calls the stand-in recorded.
         */
        const calls = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(calls,).toHaveLength(2,);
        expect(calls.at(0,),).toContain('--zone=northamerica-northeast1-a',);
        expect(calls.at(0,),).toContain('--provisioning-model=SPOT',);
        expect(calls.at(1,),).toContain('--zone=northamerica-northeast1-b',);
        expect(calls.at(1,),).toContain('--provisioning-model=SPOT',);
        expect((await readGcloudWorld({ state, },)).instances?.at(0,)?.zone,).toBe('northamerica-northeast1-b',);
      },
    },),
    it({
      name: 'refuses at once on a quota refusal at zero, naming the quota read and running machine counts and masking the project id',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with two running mvm machines and quota refusals left.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            createQuotaRefusals: 5,
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-qd-02', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
              { machineType: 'n4-highcpu-4', name: 'mvm-other', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'qd-01', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a', '--quota-wait-seconds', '0',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('Google Cloud',);
        expect(result.stderr,).toContain("Google Cloud's project quota refused the request",);
        expect(result.stderr,).toContain('quota read:',);
        expect(result.stderr,).toContain('CPUs (all regions)',);
        expect(result.stderr,).toContain('global: 32',);
        expect(result.stderr,).toContain('1 running machine stands under the caller\'s prefix "qd-" and 2 under the mvm- prefix in Google Cloud',);
        expect(result.stderr,).toContain('The wait was zero seconds',);
        expect(result.stderr,).toContain('mvm --backend gcloud list',);
        expect(result.stderr,).toContain('mvm --backend gcloud destroy <name>',);
        expect(result.stderr,).not.toContain('blue-example-project',);
        expect(result.stderr,).not.toContain('203.0.113.7',);
        /**
         Create calls the stand-in recorded.
         */
        const calls = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(calls,).toHaveLength(1,);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(2,);
      },
    },),
    it({
      name: 'waits for quota room and prints one waiting line and one accepted line',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first create is refused by quota and whose second is accepted.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            createQuotaRefusalText: "(gcloud.compute.instances.create) Could not fetch resource: - Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0 for projects/blue-example-project near 203.0.113.7 and someone@example.com",
            createQuotaRefusals: 2,
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev-other', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
              { machineType: 'n4-highcpu-4', name: 'mvm-other', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS,],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_QUOTA_RETRY_MS: '1',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('waiting for room on Google Cloud',);
        expect(result.stdout,).toContain("Quota 'CPUS_ALL_REGIONS' is full for all regions",);
        expect(result.stdout,).toContain("Google Cloud holds 8 vCPUs (4 under caller's prefix \"dev\")",);
        expect(result.stdout,).toContain('a smaller --vcpus than 4 finds room sooner',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        expect(result.stdout,).not.toContain('203.0.113.7',);
        expect(result.stdout,).not.toContain('someone@example.com',);
        expect(result.stdout,).toContain('1 try in',);
        expect(result.stdout,).toContain('--backend auto asks every place',);
        /**
         Wait lines of this create.
         */
        const waitLines = result.stdout
          .split('\n',)
          .filter(function isWaitLine(line,) {
            return line.includes('waiting for room',);
          },);
        expect(waitLines.length,).toBeGreaterThan(0,);
        for (const waitLine of waitLines)
          expect(waitLine,).not.toContain('--backend gcloud');
        expect(result.stdout,).toContain('--quota-wait-seconds',);
        expect(result.stdout,).toContain('Google Cloud accepted mvm-dev',);
        expect(result.stdout,).toContain('Google Cloud',);
        /**
         Retries of the refused create are named when the wait ends: two
         refusals before the request Google Cloud accepted.
         */
        expect(result.stdout,).toContain('after waiting for room: 2 tries were refused',);
        /**
         Create calls the stand-in recorded.
         */
        const calls = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(calls,).toHaveLength(3,);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(3,);
      },
    },),
    it({
      name: 'tries the next priced option at once when one family and region quota is full and logs one line naming the quota and where it went on',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose cheapest option uses C3 in us-central1, whose
         C3_CPUS quota is full, and whose next priced option is E2 in Montreal.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'us-central1-a,northamerica-northeast1-a', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS,],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain("Quota 'C3_CPUS' is full in region us-central1",);
        expect(result.stdout,).toContain('trying the next priced option e2-standard-4 in northamerica-northeast1-a on SPOT',);
        expect(result.stdout,).not.toContain('waiting for room on Google Cloud',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(2,);
        expect(creates.at(0,),).toContain('--machine-type=c3-highcpu-4',);
        expect(creates.at(0,),).toContain('--zone=us-central1-a',);
        expect(creates.at(1,),).toContain('--machine-type=e2-standard-4',);
        expect(creates.at(1,),).toContain('--zone=northamerica-northeast1-a',);
        expect((await readGcloudWorld({ state, },)).instances?.at(0,)?.zone,).toBe('northamerica-northeast1-a',);
      },
    },),
    it({
      name: 'asks one full family-and-region quota once in a pass, leaves its other options there out, and names the option in the other region it asks next',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with four C3 options of 22 vCPUs in us-central1 across
         three zones and two sizes, one C3 option in Europe, and a full C3_CPUS
         quota in us-central1.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
            machineTypes: [
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-a', },
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-b', },
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-c', },
              { guestCpus: 22, memoryMb: 90_112, name: 'c3-standard-22', zone: 'us-central1-a', },
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'europe-west1-a', },
            ],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'us-central1-b', region: 'us-central1', status: 'UP', },
              { name: 'us-central1-c', region: 'us-central1', status: 'UP', },
              { name: 'europe-west1-a', region: 'europe-west1', status: 'UP', },
            ],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'us-central1-a,us-central1-b,us-central1-c,europe-west1-a', '--quota-wait-seconds', '0',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('left out 3 other options',);
        expect(result.stdout,).toContain('trying the next priced option c3-highcpu-22 in europe-west1-a on SPOT',);
        expect(result.stdout,).not.toContain('trying the next priced option c3-highcpu-22 in us-central1',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(2,);
        expect(creates.at(0,)?.join(' ',),).toContain('--zone=us-central1-',);
        expect(creates.at(0,)?.join(' ',),).toContain('--machine-type=c3-',);
        expect(creates.at(1,)?.join(' ',),).toContain('--zone=europe-west1-a',);
        expect(creates.at(1,)?.join(' ',),).toContain('--machine-type=c3-highcpu-22',);
      },
    },),
    it({
      name: 'asks a smaller size of the refused family in the same region when it would fit under the limit',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose larger C3 option is refused by C3_CPUS in
         us-central1 and whose 8-vCPU C3 option is dearer only because its
         stand-in memory makes it later in price order.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
            machineTypes: [
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-a', },
              { guestCpus: 8, memoryMb: 262_144, name: 'c3-highcpu-8', zone: 'us-central1-a', },
            ],
            zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'us-central1-a', '--quota-wait-seconds', '0',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(2,);
        expect(creates.at(0,)?.join(' ',),).toContain('--machine-type=c3-highcpu-22',);
        expect(creates.at(1,)?.join(' ',),).toContain('--machine-type=c3-highcpu-8',);
      },
    },),
    it({
      name: 'asks options left out of the previous pass again after the wait',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first C3 option is refused once by C3_CPUS in
         us-central1, so the other zone is left out of that pass, and whose
         first zone refuses spot capacity on the next pass so the second zone
         is asked again after the wait.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 1, },],
            machineTypes: [
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-a', },
              { guestCpus: 22, memoryMb: 45_056, name: 'c3-highcpu-22', zone: 'us-central1-b', },
            ],
            spotCapacityZones: ['us-central1-a',],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'us-central1-b', region: 'us-central1', status: 'UP', },
            ],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'c3-highcpu-22', '--location', 'us-central1-a,us-central1-b', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS,],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('waiting for room on Google Cloud',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(3,);
        expect(creates.at(0,)?.join(' ',),).toContain('--zone=us-central1-a',);
        expect(creates.at(1,)?.join(' ',),).toContain('--zone=us-central1-a',);
        expect(creates.at(2,)?.join(' ',),).toContain('--zone=us-central1-b',);
      },
    },),
    it({
      name: 'waits and retries a refused family option and leaves the same family option out until the quota clears',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose one machine type is refused by C3_CPUS in
         us-central1 twice before the retry succeeds, with its standard option
         left out of each pass.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 2, },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
            ],
            project: 'blue-example-project',
            zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'c3-highcpu-4', '--location', 'us-central1-a', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS,],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('waiting for room on Google Cloud',);
        expect(result.stdout,).toContain('Google Cloud accepted mvm-dev',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(3,);
        expect(creates.at(0,),).toContain('--provisioning-model=SPOT',);
        expect(creates.at(1,),).toContain('--provisioning-model=SPOT',);
        expect(creates.at(2,),).toContain('--provisioning-model=SPOT',);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses at once at zero when a family and region quota refuses the first option and says none is left in the pass',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first C3 option is refused by C3_CPUS in
         us-central1 and whose standard option is then left out.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
            ],
            project: 'blue-example-project',
            zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'c3-highcpu-4', '--location', 'us-central1-a', '--quota-wait-seconds', '0',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain("Google Cloud's project quota refused the request",);
        expect(result.stderr,).toContain("Quota 'C3_CPUS' exceeded",);
        expect(result.stderr,).toContain('The wait was zero seconds',);
        expect(result.stderr,).toContain('quota read:',);
        expect(result.stdout,).toContain('left out 1 other option',);
        expect(result.stdout,).toContain('no priced option is left in this pass',);
        expect(result.stdout,).not.toContain('trying the next priced option',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(1,);
        expect((await readGcloudWorld({ state, },)).instances ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'waits after a family quota refusal and a capacity refusal and takes the machine the second pass offers',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose C3 family refuses the first pass in us-central1
         and whose E2 family has no capacity in Montreal.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 2, },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            spotCapacityZones: ['northamerica-northeast1-a',],
            standardCapacityZones: ['northamerica-northeast1-a',],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'us-central1-a,northamerica-northeast1-a', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS,],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('waiting for room on Google Cloud',);
        expect(result.stdout,).toContain("Quota 'C3_CPUS'",);
        expect(result.stdout,).toContain('other options had no place',);
        expect(result.stdout,).toContain('Google Cloud accepted mvm-dev',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates.length,).toBeGreaterThan(4,);
        expect(creates.at(-1,),).toContain('--machine-type=c3-highcpu-4',);
        expect(creates.at(-1,),).toContain('--zone=us-central1-a',);
        expect(creates.at(-1,),).toContain('--provisioning-model=SPOT',);
        const instances = (await readGcloudWorld({ state, },)).instances ?? [];
        expect(instances,).toHaveLength(1,);
        expect(instances.at(0,)?.zone,).toBe('us-central1-a',);
      },
    },),
    it({
      name: 'ends at once at zero when options are refused by a family quota and by capacity',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose C3 family refuses the first pass in us-central1
         and whose E2 family has no capacity in Montreal.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            familyQuotaRefusals: [{ limit: 24, metric: 'C3_CPUS', region: 'us-central1', times: 2, },],
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            spotCapacityZones: ['northamerica-northeast1-a',],
            standardCapacityZones: ['northamerica-northeast1-a',],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'us-central1-a,northamerica-northeast1-a', '--quota-wait-seconds', '0',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain("Google Cloud's project quota refused the request",);
        expect(result.stderr,).toContain("Quota 'C3_CPUS' exceeded",);
        expect(result.stderr,).toContain('The wait was zero seconds',);
        expect(result.stdout,).not.toContain('waiting for room on Google Cloud',);
        expect(result.stdout,).toContain('left out 1 other option',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(3,);
        expect((await readGcloudWorld({ state, },)).instances ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'stops without waiting when every option is refused for capacity alone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose one machine type has no spot or standard capacity
         in us-central1.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
            ],
            project: 'blue-example-project',
            spotCapacityZones: ['us-central1-a',],
            standardCapacityZones: ['us-central1-a',],
            zones: [{ name: 'us-central1-a', region: 'us-central1', status: 'UP', },],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'c3-highcpu-4', '--location', 'us-central1-a', '--quota-wait-seconds', UNDECIDING_QUOTA_WAIT_SECONDS,],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stdout,).not.toContain('waiting for room on Google Cloud',);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(2,);
      },
    },),
    it({
      name: 'stops at once without walking the list on a whole-project all-processors quota refusal',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with two priced options whose first create answers the
         whole-project CPUS_ALL_REGIONS refusal.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            createQuotaRefusals: 1,
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'us-central1-a,northamerica-northeast1-a', '--quota-wait-seconds', '0',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain("Google Cloud's project quota refused the request",);
        expect(result.stderr,).toContain("Quota 'CPUS_ALL_REGIONS' exceeded",);
        const creates = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(creates,).toHaveLength(1,);
      },
    },),
    it({
      name: 'leaves another caller\'s machine alone on a name conflict and names both commands',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory already holding mvm-dev in the zone.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('removed no machine',);
        expect(result.stderr,).toContain('mvm --backend gcloud list',);
        expect(result.stderr,).toContain('mvm --backend gcloud destroy dev',);
        expect(result.stderr,).not.toContain('blue-example-project',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },),).toBe(false,);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
      },
    },),
    it({
      name: 'removes the instance and the leftover labelled disk a failed create left',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create fails after leaving an instance and disk,
         and whose instance delete leaves the disk behind.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            createFails: 'PERMISSION_DENIED for blue-example-project at 203.0.113.7',
            createLeavesInstanceOnFailure: true,
            deleteLeavesDisk: true,
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('was removed, so nothing is left billed',);
        expect(result.stderr,).toContain('bl...',);
        expect(result.stderr,).not.toContain('blue-example-project',);
        expect(result.stderr,).not.toContain('203.0.113.7',);
        /**
         World after cleanup.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toEqual([],);
        expect(world.disks,).toEqual([],);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isDeleteInstance(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },),).toBe(true,);
        expect(calls.some(function isDeleteDisk(call,) {
          return (call[0] === 'compute') && (call[1] === 'disks') && (call[2] === 'delete');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'removes a machine an unreadable create answer named',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose create answers plain text after leaving a machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            createUnreadable: true,
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--server-type', 'n4-highcpu-4', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('could not read',);
        expect(result.stderr,).toContain('was removed, so nothing is left billed',);
        expect((await readGcloudWorld({ state, },)).instances,).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: 'Google Cloud remote commands, clone, run and update through the stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'runs exec through gcloud compute ssh with explicit host-key options and forwards the exit code',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine and its scripted command answer.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            sshStderr: 'warning\n',
            sshStdout: 'Linux dev\n',
            sshTransientFailures: 1,
            zones: standardZones(),
          },
        },);
        /**
         What this exec printed.
         */
        const result = await runGcloudCli({
          args: ['exec', 'dev', '--', 'uname -a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe('Linux dev',);
        expect(result.stderr,).toContain('warning',);
        expect(result.stderr,).toContain('answered through IAP',);
        /**
         Recorded ssh call.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The compute ssh invocation.
         */
        const sshCall = calls.find(function isSsh(call,) {
          return (call[0] === 'compute') && (call[1] === 'ssh');
        },);
        expect(sshCall,).toBeDefined();
        expect(sshCall,).toContain('ubuntu@mvm-dev',);
        expect(sshCall,).toContain('--zone=northamerica-northeast1-a',);
        // A typed exec sends its line behind a question for the file a run-commit left on its machine.
        expect((sshCall ?? []).some(function commandIsLast(word,) {
          return word.startsWith('--command=',) && word.endsWith('; uname -a',);
        },),).toBe(true,);
        expect(sshCall,).toContain('--plain',);
        expect(sshCall,).toContain('--tunnel-through-iap',);
        expect(sshCall,).toContain('--ssh-flag=-F',);
        expect(sshCall,).toContain('--ssh-flag=/dev/null',);
        expect(sshCall,).toContain('--ssh-flag=StrictHostKeyChecking=accept-new',);
        expect(sshCall,).not.toContain('--format=json',);
        expect(result.stdout,).not.toContain('blue-example-project',);
      },
    },),
    it({
      name: 'exec keeps the last newline a guest command wrote',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine and a command answer ending in a newline.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            sshStdout: 'MVM1 END 0\n',
            zones: standardZones(),
          },
        },);
        /**
         Every byte the built mvm wrote on standard output.
         */
        const stdout = execFileSync(
          MVM_UNDER_TEST.program,
          [...MVM_UNDER_TEST.words, ...GCLOUD_WORDS, 'exec', 'dev', '--', 'uname', '-a',],
          {
            env: cliEnvironment({
              env: {
                ...gcloudEnv({ state, }),
                ...await hostKeyEnv({ sandbox, }),
              },
              sandbox,
            },),
          },
        );
        expect(stdout.toString('utf8',)).toBe('MVM1 END 0\n',);
      },
    },),
    it({
      name: 'waits out an IAP refusal that stands in the middle of more output than a message quotes',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first ssh refuses among long warnings.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            sshStdout: 'Linux dev\n',
            sshTransientFailures: 1,
            sshTransientNoiseCharacters: QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS,
            zones: standardZones(),
          },
        },);
        /**
         What this exec printed.
         */
        const result = await runGcloudCli({
          args: ['exec', 'dev', '--', 'uname -a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('answered through IAP',);
      },
    },),
    it({
      name: 'returns the guest command\'s nonzero status through exec',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose remote command exits 7.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            sshExitCode: 7,
            sshStderr: 'boom\n',
            zones: standardZones(),
          },
        },);
        /**
         What this exec printed.
         */
        const result = await runGcloudCli({
          args: ['exec', 'dev', '--', 'false',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(7,);
        expect(result.stderr,).toContain('boom',);
      },
    },),
    it({
      name: 'pushes and pulls one file through gcloud compute scp with compress and the route flags',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine and the bytes a pull returns.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            pullContents: 'pulled bytes\n',
            zones: standardZones(),
          },
        },);
        /**
         Host file to push.
         */
        const hostFile = join(sandbox.state, 'host.txt',);
        await writeFile(hostFile, 'host bytes\n',);
        /**
         Environment naming the stand-in and the host keypair.
         */
        const env = {
          ...gcloudEnv({ state, }),
          ...await hostKeyEnv({ sandbox, }),
        };
        /**
         What the push printed.
         */
        const pushed = await runGcloudCli({
          args: ['push', 'dev', hostFile, '/home/ubuntu/host.txt',],
          env,
          sandbox,
        },);
        expect(pushed.exitCode,).toBe(0,);
        expect(pushed.stdout,).toContain('pushed',);
        /**
         Host destination for the pull.
         */
        const pulledPath = join(sandbox.state, 'pulled.txt',);
        /**
         What the pull printed.
         */
        const pulled = await runGcloudCli({
          args: ['pull', 'dev', '/home/ubuntu/out.txt', pulledPath,],
          env,
          sandbox,
        },);
        expect(pulled.exitCode,).toBe(0,);
        expect(await readFile(pulledPath, 'utf8',),).toBe('pulled bytes\n',);
        /**
         Recorded scp calls.
         */
        const scpCalls = (await gcloudCalls({ state, },)).filter(function isScp(call,) {
          return (call[0] === 'compute') && (call[1] === 'scp');
        },);
        expect(scpCalls,).toHaveLength(2,);
        const pushCall = scpCalls.at(0,);
        const pullCall = scpCalls.at(1,);
        for (const call of scpCalls) {
          expect(call,).toContain('--compress',);
          expect(call,).toContain('--plain',);
          expect(call,).toContain('--tunnel-through-iap',);
          expect(call,).toContain('--scp-flag=-F',);
          expect(call,).toContain('--scp-flag=/dev/null',);
        }
        expect(pushCall,).toContain(hostFile,);
        expect(pushCall,).toContain('ubuntu@mvm-dev:/home/ubuntu/host.txt',);
        expect(pullCall,).toContain('ubuntu@mvm-dev:/home/ubuntu/out.txt',);
        expect(pullCall?.at(-1,)?.endsWith('/pulled',),).toBe(true,);
      },
    },),
    it({
      name: 'opens an interactive shell through gcloud compute ssh',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine and a shell banner.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            sshStdout: 'shell banner\n',
            zones: standardZones(),
          },
        },);
        /**
         What this shell printed.
         */
        const result = await runGcloudCli({
          args: ['shell', 'dev',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('shell banner',);
        /**
         Recorded ssh call.
         */
        const sshCall = (await gcloudCalls({ state, },)).find(function isSsh(call,) {
          return (call[0] === 'compute') && (call[1] === 'ssh');
        },);
        expect(sshCall,).toBeDefined();
        expect(sshCall,).toContain('ubuntu@mvm-dev',);
        expect(sshCall,).not.toContain('--command',);
      },
    },),
    it({
      name: 'clones through a temporary snapshot, keeps the source zone and deletes the snapshot',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the source machine and its disk.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [
              { name: 'mvm-dev', type: 'hyperdisk-balanced', zone: 'northamerica-northeast1-a', },
            ],
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this clone printed.
         */
        const result = await runGcloudCli({
          args: ['create', '--from', 'dev', 'dev2',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Google Cloud',);
        expect(result.stdout,).toContain('cloned from dev',);
        expect(result.stdout,).toContain('northamerica-northeast1-a',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        /**
         World after the clone.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances?.map(function nameOf(instance,) {
          return instance.name;
        },),).toContain('mvm-dev2',);
        expect(world.snapshots ?? [],).toEqual([],);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isSnapshotCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'snapshots') && (call[2] === 'create');
        },),).toBe(true,);
        expect(calls.some(function isSnapshotDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'snapshots') && (call[2] === 'delete');
        },),).toBe(true,);
        /**
         The create call that booted from the snapshot.
         */
        const createCall = calls.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--zone=northamerica-northeast1-a',);
        expect(createCall,).toContain('--machine-type=n4-highcpu-4',);
        expect(createCall?.some(function isSnapshot(arg,) {
          return arg.startsWith('--source-snapshot=mvm-clone-dev2-',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'refuses a clone named size before snapshotting anything',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the source machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What the refused clone printed.
         */
        const result = await runGcloudCli({
          args: ['create', '--from', 'dev', 'dev2', '--server-type', 'n4-standard-4',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('MVM_GCLOUD_MACHINE_TYPE',);
        expect(await gcloudCalls({ state, },),).toEqual([],);
      },
    },),
    it({
      name: 'creates, runs, and destroys one ephemeral machine through gcloud run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding zones and machine types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            sshStdout: 'ephemeral output\n',
            zones: standardZones(),
          },
        },);
        /**
         What this run printed.
         */
        const result = await runGcloudCli({
          args: ['run', '--', 'uname', '-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('ephemeral output',);
        expect(result.stderr,).toContain('Google Cloud',);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toEqual([],);
        expect(world.disks,).toEqual([],);
      },
    },),
    it({
      name: 'tries a fresh instance\'s first SSH again while IAP answers 4047 and runs the command once it connects',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first SSH connections answer IAP 4047.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            sshStdout: 'Linux guest\n',
            sshTransientFailures: 3,
            zones: standardZones(),
          },
        },);
        /**
         What this run printed after the retries.
         */
        const result = await runGcloudCli({
          args: ['run', '--', 'uname', '-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe('Linux guest',);
        expect(result.stderr,).toContain('answered through IAP',);
        /**
         SSH calls the stand-in recorded: three transient answers, the one that ran the command, and the one that read what the
         command had used.
         */
        const sshCalls = (await gcloudCalls({ state, },)).filter(function isSsh(call,) {
          return (call[0] === 'compute') && (call[1] === 'ssh');
        },);
        expect(sshCalls,).toHaveLength(5,);
        expect((await readGcloudWorld({ state, },)).instances,).toEqual([],);
      },
    },),
    it({
      name: 'ends an SSH failure that is not IAP lacking the instance at once with its own words',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose SSH answer refuses the key.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            sshFails: 'Permission denied (publickey).',
            zones: standardZones(),
          },
        },);
        /**
         What this run printed.
         */
        const result = await runGcloudCli({
          args: ['run', '--', 'uname', '-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stdout,).not.toContain('Linux guest',);
        expect(result.stderr,).toContain('Permission denied (publickey).',);
        const sshCalls = (await gcloudCalls({ state, },)).filter(function isSsh(call,) {
          return (call[0] === 'compute') && (call[1] === 'ssh');
        },);
        expect(sshCalls,).toHaveLength(1,);
        expect((await readGcloudWorld({ state, },)).instances,).toEqual([],);
      },
    },),
    it({
      name: 'reports the current image and the pinned rate read date on update and never prints the project id',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine, zones and the image name.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            imageName: 'ubuntu-2604-resolute-amd64-v20261217',
            instances: [
              { machineType: 'n4-highcpu-4', name: 'mvm-dev', status: 'RUNNING', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this update printed.
         */
        const result = await runGcloudCli({
          args: ['update',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('Google Cloud manages images server-side',);
        expect(result.stdout,).toContain('ubuntu-2604-resolute-amd64-v20261217',);
        expect(result.stdout,).toContain('2026-12-19',);
        expect(result.stdout,).not.toContain('blue-example-project',);
      },
    },),
  ],
},);
