/**
 Controls for the Google Cloud backend's base, records and listing through the
 built `mvm` and the stand-in `gcloud` command.

 Every case runs with a disposable `HOME`, a `PATH` holding only the sandbox's
 stand-ins, and `MVM_GCLOUD_COMMAND` naming
 `fixture.gcloud-cli-stand-in.ts`: no provider is asked anything, and no cloud
 machine exists anywhere. The stand-in's records stand in for Google Cloud's
 answers and rest on the installed client's message schema and the probe record,
 not on a capture of a provider answer.

 @module
 */

import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';


import {
  BACKENDS,
  bootDiskTypeForMachineType,
  CREDENTIAL_NAMES_BY_BACKEND,
  diskOfRecord,
  disksFromListAnswer,
  DEFAULT_LINUX_DISK_GIB,
  GCLOUD_BOOT_DISK_SIZE_GB,
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
  GCLOUD_COMMAND_ENV,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_DEFAULT_IMAGE_PROJECT,
  GCLOUD_DESTROY_POLL_ENV,
  GCLOUD_DESTROY_POLL_MS,
  GCLOUD_GUEST_ACCOUNT,
  GCLOUD_MACHINE_TYPE_ENV,
  GCLOUD_NETWORK_ENV,
  GCLOUD_PROJECT_ENV,
  GCLOUD_QUOTA_RETRY_INTERVAL_ENV,
  GCLOUD_QUOTA_RETRY_INTERVAL_MS,
  GCLOUD_SSH_READY_POLL_ENV,
  GCLOUD_SSH_READY_POLL_MS,
  GCLOUD_ZONES_ENV,
  gcloudCommand,
  gcloudDestroy,
  gcloudDestroyPollMs,
  gcloudDestroyAll,
  gcloudDestroyNotConfirmedMessage,
  gcloudFailureText,
  gcloudLeftovers,
  gcloudList,
  gcloudMachineOfRecord,
  gcloudMachinesFromListAnswer,
  gcloudMachineTypeOverride,
  gcloudNetworkRoute,
  gcloudPriceRowOf,
  gcloudProjectOverride,
  gcloudQuotaRetryIntervalMs,
  gcloudSshReadyPollMs,
  gcloudZonesOverride,
  IncompleteListingError,
  isGcloudRecord,
  isIapNotReadyFailure,
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  optionQuotaRefusalOf,
  isZoneCapacityRefusal,
  listGcloudDisks,
  listGcloudMachines,
  listGcloudMachineTypes,
  listGcloudZones,
  machineTypeOfRecord,
  machineTypesFromListAnswer,
  maskGcloudText,
  NO_OPTION_QUOTA_REFUSAL,
  NO_PRICE_ROW,
  parseGcloudJson,
  parseGcloudZoneList,
  regionOfZone,
  resolveBackendKind,
  resolveGcloudProject,
  resolveGcloudZones,
  runGcloud,
  selectBackend,
  shortProjectForm,
  validateGcloudName,
  waitUntilGcloudGone,
  zoneNameOf,
  zoneOfRecord,
  zonesFromListAnswer,
  type GcloudAnswer,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';
import {
  it,
  HANG_LIMIT_MS,
} from '../../fixture.test-limits.ts';
import { finishedInTime, } from '../../fixture.wait-with-an-end.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Helpers

/**
 The backend words every CLI case names.
 */
const GCLOUD_WORDS: readonly string[] = [
  '--backend',
  'gcloud',
];

/**
 The stand-in project id the stand-in answers when a world names none.
 */
const STAND_IN_PROJECT = 'stand-in-project';

/**
 A project record for direct calls that run the stand-in from the test process.
 */
const STAND_IN_PROJECT_RECORD = {
  id: STAND_IN_PROJECT,
  projectArgs: [],
  shortForm: 'st...',
} as const;

/**
 A logger that writes nothing, for direct wait calls.
 */
const QUIET_LOG = {
  debug() {},
  info() {},
};

/**
 Sets one environment variable for the duration of a `using` scope, restoring it
 after.

 @param name - variable to set

 @param value - value to set, or nothing to remove it

 @returns a disposable that restores the variable

 @example
 ```ts
 using _env = withEnv({ name: GCLOUD_PROJECT_ENV, value: 'stand-in-explicit' });
 ```
 */
function withEnv({
  name,
  value,
}: {
  readonly name: string;
  readonly value?: string;
},): Disposable {
  /**
   Value the variable held before this scope.
   */
  const prior = process.env[name];
  if (value === undefined) {
    Reflect.deleteProperty(process.env, name,);
  }
  else {
    process.env[name] = value;
  }
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, name,);
      }
      else {
        process.env[name] = prior;
      }
    },
  };
}

/**
 Runs one command of the built `mvm` against the stand-in.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams

 @example
 ```ts
 const result = await runGcloudCli({ args: ['list'], env, sandbox });
 ```
 */
async function runGcloudCli({
  args,
  backendWords = GCLOUD_WORDS,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly backendWords?: readonly string[];
  readonly env: Readonly<Record<string, string>>;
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
 Runs one operation and answers what it threw, or empty text when it did not.

 @param run - async operation to run

 @returns the caught value's text, or empty text

 @example
 ```ts
 const said = await thrownBy(() => resolveGcloudZones({ project: STAND_IN_PROJECT_RECORD }));
 ```
 */
async function thrownBy(run: () => Promise<unknown>,): Promise<string> {
  try {
    await run();
  }
  catch (error: unknown) {
    return String(error,);
  }
  return '';
}

/**
 An answer with no status and no words, standing for a command stopped by a
 signal.

 @returns the answer
 */
function signalAnswer(): GcloudAnswer {
  return {
    stderr: '',
    stdout: '',
    timedOut: false,
  };
}

/**
 The standard zones the stand-in worlds offer: three in Montreal and two in
 central Iowa.

 @returns the zone records
 */
function standardZones() {
  return [
    {
      name: 'northamerica-northeast1-a',
      region: 'northamerica-northeast1',
      status: 'UP',
    },
    {
      name: 'northamerica-northeast1-b',
      region: 'northamerica-northeast1',
      status: 'UP',
    },
    {
      name: 'northamerica-northeast1-c',
      region: 'northamerica-northeast1',
      status: 'UP',
    },
    {
      name: 'us-central1-a',
      region: 'us-central1',
      status: 'UP',
    },
    {
      name: 'us-central1-b',
      region: 'us-central1',
      status: 'UP',
    },
  ] as const;
}

/**
 The machine types the sizes worlds offer, with `c3-highcpu-4` absent from
 `northamerica-northeast1-a` as the planning page records.

 @returns the machine type records
 */
function standardMachineTypes() {
  return [
    {
      guestCpus: 4,
      memoryMb: 8_192,
      name: 'n4-highcpu-4',
      zone: 'northamerica-northeast1-a',
    },
    {
      guestCpus: 4,
      memoryMb: 16_384,
      name: 'n4-standard-4',
      zone: 'northamerica-northeast1-a',
    },
    {
      guestCpus: 4,
      memoryMb: 8_192,
      name: 'c3-highcpu-4',
      zone: 'northamerica-northeast1-b',
    },
    {
      guestCpus: 4,
      memoryMb: 8_192,
      name: 'n4-highcpu-4',
      zone: 'us-central1-a',
    },
    {
      guestCpus: 4,
      memoryMb: 8_192,
      name: 'c3-highcpu-4',
      zone: 'us-central1-a',
    },
    {
      guestCpus: 4,
      memoryMb: 16_384,
      name: 'e2-standard-4',
      zone: 'us-central1-a',
    },
  ] as const;
}

//endregion Helpers

await describe({
  name: 'gcloud masking',
  children: [
    it({
      name: 'masks the project id to its first two letters, and links, addresses, accounts, UUIDs and numeric identifiers',
      fn: async () => {
        /**
         Text a failed command might print, with every kind of masked value.
         */
        const text = 'ERROR: mvm-dev in blue-example-project at 203.0.113.7 said operator@example.com see https://www.googleapis.com/compute/v1/projects/blue-example-project/zones/us-central1-a on us-central1-a and 123e4567-e89b-12d3-a456-426614174000 and 1234567890123456789 on 2026-12-19';
        /**
         Masked result.
         */
        const masked = maskGcloudText({
          project: 'blue-example-project',
          text,
        },);
        expect(masked,).toContain('mvm-dev',);
        expect(masked,).toContain('us-central1-a',);
        expect(masked,).toContain('2026-12-19',);
        expect(masked,).toContain('bl...',);
        expect(masked,).toContain('<masked>',);
        expect(masked,).not.toContain('blue-example-project',);
        expect(masked,).not.toContain('203.0.113.7',);
        expect(masked,).not.toContain('operator@example.com',);
        expect(masked,).not.toContain('123e4567-e89b-12d3-a456-426614174000',);
        expect(masked,).not.toContain('1234567890123456789',);
        expect(masked,).not.toContain('https://',);
      },
    },),
    it({
      name: 'masks the project id inside a projects resource path and keeps a long mvm machine name',
      fn: async () => {
        /**
         A resource path carrying the project id and a long mvm machine name.
         */
        const text = 'projects/blue-example-project/zones/us-central1-a mvm-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
        /**
         Masked result.
         */
        const masked = maskGcloudText({
          project: 'blue-example-project',
          text,
        },);
        expect(masked,).toContain('projects/bl.../zones/us-central1-a',);
        expect(masked,).toContain('mvm-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',);
        expect(masked,).not.toContain('blue-example-project',);
      },
    },),
    it({
      name: 'masks an IPv6 address and leaves a clock time and a machine type readable',
      fn: async () => {
        /**
         Text carrying an IPv6 address, a clock time and a machine type.
         */
        const text = 'at 2001:db8::1 at 12:30:45 on n4-highcpu-4';
        /**
         Masked result.
         */
        const masked = maskGcloudText({ text, },);
        expect(masked,).toContain('<masked>',);
        expect(masked,).toContain('12:30:45',);
        expect(masked,).toContain('n4-highcpu-4',);
        expect(masked,).not.toContain('2001:db8',);
      },
    },),
    it({
      name: 'shortProjectForm reduces a project id to two characters and an ellipsis',
      fn: async () => {
        expect(shortProjectForm('blue-example-project',),).toBe('bl...',);
        expect(shortProjectForm('',),).toBe('',);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud configuration',
  concurrency: 1,
  children: [
    it({
      name: 'gcloudCommand defaults to gcloud and reads a JSON array from its variable',
      fn: async () => {
        using _unset = withEnv({ name: GCLOUD_COMMAND_ENV, },);
        expect(gcloudCommand(),).toEqual(['gcloud',],);
        using _set = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify(['/usr/bin/gcloud', '--quiet',],),
        },);
        expect(gcloudCommand(),).toEqual([
          '/usr/bin/gcloud',
          '--quiet',
        ],);
      },
    },),
    it({
      name: 'gcloudCommand refuses a variable that is not a JSON array of non-empty strings',
      fn: async () => {
        using _set = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: 'not json',
        },);
        expect(() => gcloudCommand(),).toThrow(GCLOUD_COMMAND_ENV,);
      },
    },),
    it({
      name: 'parseGcloudZoneList reads comma-separated and whitespace-separated entries in order',
      fn: async () => {
        expect(parseGcloudZoneList('us-central1-a, northamerica-northeast1-a\nus-central1-b',),).toEqual([
          'us-central1-a',
          'northamerica-northeast1-a',
          'us-central1-b',
        ],);
        expect(parseGcloudZoneList('',),).toEqual([],);
        expect(parseGcloudZoneList(undefined,),).toEqual([],);
      },
    },),
    it({
      name: 'gcloudZonesOverride lets --location win over MVM_GCLOUD_ZONES',
      fn: async () => {
        using _env = withEnv({
          name: GCLOUD_ZONES_ENV,
          value: 'us-central1-a',
        },);
        expect(gcloudZonesOverride('northamerica-northeast1-a',),).toEqual(['northamerica-northeast1-a',],);
        expect(gcloudZonesOverride(undefined,),).toEqual(['us-central1-a',],);
      },
    },),
    it({
      name: 'gcloudMachineTypeOverride lets an explicit value win over its variable',
      fn: async () => {
        using _env = withEnv({
          name: GCLOUD_MACHINE_TYPE_ENV,
          value: 'e2-standard-4',
        },);
        expect(gcloudMachineTypeOverride('n4-highcpu-4',),).toBe('n4-highcpu-4',);
        expect(gcloudMachineTypeOverride(undefined,),).toBe('e2-standard-4',);
      },
    },),
    it({
      name: 'gcloudNetworkRoute accepts iap-external-ip and external-ip, and tells that iap-nat is gone',
      fn: async () => {
        using _unset = withEnv({ name: GCLOUD_NETWORK_ENV, },);
        expect(gcloudNetworkRoute(),).toBe('iap-external-ip',);
        using _explicit = withEnv({
          name: GCLOUD_NETWORK_ENV,
          value: 'iap-external-ip',
        },);
        expect(gcloudNetworkRoute(),).toBe('iap-external-ip',);
        using _set = withEnv({
          name: GCLOUD_NETWORK_ENV,
          value: 'external-ip',
        },);
        expect(gcloudNetworkRoute(),).toBe('external-ip',);
        using _nat = withEnv({
          name: GCLOUD_NETWORK_ENV,
          value: 'iap-nat',
        },);
        expect(() => gcloudNetworkRoute(),).toThrow('iap-nat route is gone',);
        expect(() => gcloudNetworkRoute(),).toThrow('iap-external-ip',);
        using _bad = withEnv({
          name: GCLOUD_NETWORK_ENV,
          value: 'nat',
        },);
        expect(() => gcloudNetworkRoute(),).toThrow('external-ip',);
        expect(() => gcloudNetworkRoute(),).toThrow('iap-external-ip',);
      },
    },),
    it({
      name: 'gcloudProjectOverride reads and trims the project variable',
      fn: async () => {
        using _unset = withEnv({ name: GCLOUD_PROJECT_ENV, },);
        expect(gcloudProjectOverride(),).toBe('',);
        using _set = withEnv({
          name: GCLOUD_PROJECT_ENV,
          value: '  stand-in-explicit  ',
        },);
        expect(gcloudProjectOverride(),).toBe('stand-in-explicit',);
      },
    },),
    it({
      name: 'isIapNotReadyFailure recognises answers from before a command started and refuses every other SSH failure',
      fn: async () => {
        expect(isIapNotReadyFailure("error while connecting [4047: 'failed to lookup instance']",),).toBe(true,);
        expect(isIapNotReadyFailure("error while connecting [4003: 'failed to connect to backend']",),).toBe(true,);
        expect(isIapNotReadyFailure('Permission denied (publickey).',),).toBe(false,);
        expect(
          isIapNotReadyFailure('connection timed out during banner exchange\nconnection to unknown port 65535 timed out',),
        ).toBe(true,);
        // An `ssh` the caller's own command runs on the machine: that command has started and must not run again.
        expect(
          isIapNotReadyFailure('connection timed out during banner exchange\nconnection to 192.0.2.7 port 22 timed out',),
        ).toBe(false,);
      },
    },),
    it({
      name: 'reads the quota retry, destroy poll and SSH readiness poll from their variables, keeping defaults on unusable values',
      fn: async () => {
        using _unsetQuota = withEnv({ name: GCLOUD_QUOTA_RETRY_INTERVAL_ENV, },);
        using _unsetDestroy = withEnv({ name: GCLOUD_DESTROY_POLL_ENV, },);
        using _unsetSsh = withEnv({ name: GCLOUD_SSH_READY_POLL_ENV, },);
        expect(gcloudQuotaRetryIntervalMs(),).toBe(GCLOUD_QUOTA_RETRY_INTERVAL_MS,);
        expect(gcloudDestroyPollMs(),).toBe(GCLOUD_DESTROY_POLL_MS,);
        expect(gcloudSshReadyPollMs(),).toBe(GCLOUD_SSH_READY_POLL_MS,);
        using _quota = withEnv({ name: GCLOUD_QUOTA_RETRY_INTERVAL_ENV, value: '7', },);
        using _destroy = withEnv({ name: GCLOUD_DESTROY_POLL_ENV, value: '9', },);
        using _ssh = withEnv({ name: GCLOUD_SSH_READY_POLL_ENV, value: '11', },);
        expect(gcloudQuotaRetryIntervalMs(),).toBe(7,);
        expect(gcloudDestroyPollMs(),).toBe(9,);
        expect(gcloudSshReadyPollMs(),).toBe(11,);
        for (const bad of ['0', '-1', 'soon']) {
          using _badQuota = withEnv({ name: GCLOUD_QUOTA_RETRY_INTERVAL_ENV, value: bad, },);
          using _badDestroy = withEnv({ name: GCLOUD_DESTROY_POLL_ENV, value: bad, },);
          using _badSsh = withEnv({ name: GCLOUD_SSH_READY_POLL_ENV, value: bad, },);
          expect(gcloudQuotaRetryIntervalMs(),).toBe(GCLOUD_QUOTA_RETRY_INTERVAL_MS,);
          expect(gcloudDestroyPollMs(),).toBe(GCLOUD_DESTROY_POLL_MS,);
          expect(gcloudSshReadyPollMs(),).toBe(GCLOUD_SSH_READY_POLL_MS,);
        }
      },
    },),
    it({
      name: 'validateGcloudName accepts a Compute Engine name and refuses each shape the provider refuses',
      fn: async () => {
        validateGcloudName('dev-01',);
        validateGcloudName('a',);
        validateGcloudName('a'.repeat(59,),);
        expect(() => validateGcloudName('',),).toThrow('must not be empty',);
        expect(() => validateGcloudName('Dev-01',),).toThrow('begin with a lowercase letter',);
        expect(() => validateGcloudName('dev-A',),).toThrow('lowercase letters',);
        expect(() => validateGcloudName('dev_01',),).toThrow('lowercase letters',);
        expect(() => validateGcloudName('1dev',),).toThrow('begin with a lowercase letter',);
        expect(() => validateGcloudName('dev-',),).toThrow('end with a letter or digit',);
        expect(() => validateGcloudName('a'.repeat(60,),),).toThrow('exceeds 63 characters',);
      },
    },),
    it({
      name: 'bootDiskTypeForMachineType picks the disk type each machine family accepts',
      fn: async () => {
        expect(bootDiskTypeForMachineType('n4-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('c3-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('c4-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('c4a-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('c4d-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('c4n-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('n4a-highcpu-1',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('n4d-highcpu-4',),).toBe('hyperdisk-balanced',);
        expect(bootDiskTypeForMachineType('e2-standard-4',),).toBe('pd-balanced',);
        expect(bootDiskTypeForMachineType('n2-standard-4',),).toBe('pd-balanced',);
      },
    },),
    it({
      name: 'derives a machine type price row from the Google Cloud price list and accepted boot disks',
      fn: async () => {
        /**
         Stand-in price list read on 2026-12-19.
         */
        const prices = fixtureGcloudPriceListRead();
        expect(FIXTURE_PRICE_READ_ON,).toBe('2026-12-19',);
        expect(GCLOUD_BOOT_DISK_SIZE_GB,).toBe(DEFAULT_LINUX_DISK_GIB,);
        expect(GCLOUD_RUN_COMMIT_DISK_SIZE_GB,).toBeLessThan(DEFAULT_LINUX_DISK_GIB,);
        expect(GCLOUD_DEFAULT_IMAGE_FAMILY,).toBe('ubuntu-2604-lts-amd64',);
        expect(GCLOUD_DEFAULT_IMAGE_PROJECT,).toBe('ubuntu-os-cloud',);
        expect(GCLOUD_GUEST_ACCOUNT,).toBe('ubuntu',);
        /**
         The cheapest row the list prices for the default floors.
         */
        const n4 = gcloudPriceRowOf({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices,
          region: 'northamerica-northeast1',
          vcpus: 4,
        },);
        expect(n4,).not.toBe(NO_PRICE_ROW,);
        if ((typeof n4) === 'symbol')
          throw new Error('the list holds no n4-highcpu-4 row in northamerica-northeast1',);
        expect(n4.spotUsdPerHour,).toBe(0.02964,);
        expect(n4.standardUsdPerHour,).toBe(0.168556392,);
        expect(n4.bootDiskType,).toBe('hyperdisk-balanced',);
        expect(n4.vcpus,).toBe(4,);
        expect(n4.memoryGiB,).toBe(8,);
        expect(n4.readOn,).toBe(FIXTURE_PRICE_READ_ON,);
        /**
         The same type in central Iowa, whose list has both rates.
         */
        const iowa = gcloudPriceRowOf({
          machineType: 'n4-highcpu-4',
          memoryGiB: 8,
          prices,
          region: 'us-central1',
          vcpus: 4,
        },);
        if ((typeof iowa) === 'symbol')
          throw new Error('the list holds no n4-highcpu-4 row in us-central1',);
        expect(iowa.spotUsdPerHour,).toBeCloseTo(0.091592,);
        expect(iowa.standardUsdPerHour,).toBeCloseTo(0.15308,);
        expect(gcloudPriceRowOf({
          machineType: 'no-such-type',
          memoryGiB: 8,
          prices,
          region: 'us-central1',
          vcpus: 4,
        },),).toBe(NO_PRICE_ROW,);
        expect(bootDiskTypeForMachineType('n4-highcpu-4',),).toBe(n4.bootDiskType,);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud failure classification',
  children: [
    it({
      name: 'gcloudFailureText masks the project id and names a silent status',
      fn: async () => {
        expect(gcloudFailureText({
          answer: {
            stderr: 'failed in blue-example-project at 203.0.113.7',
            status: 1,
            stdout: '',
            timedOut: false,
          },
          project: 'blue-example-project',
        },),).toContain('bl...',);
        expect(gcloudFailureText({
          answer: { stderr: '', stdout: '', timedOut: true },
          project: 'blue-example-project',
        },),).toContain('deadline',);
        expect(gcloudFailureText({
          answer: signalAnswer(),
          project: 'blue-example-project',
        },),).toContain('signal',);
        expect(gcloudFailureText({
          answer: {
            stderr: '',
            status: 7,
            stdout: '',
            timedOut: false,
          },
          project: 'blue-example-project',
        },),).toContain('exited 7',);
      },
    },),
    it({
      name: 'classifies the installed client\'s capacity codes and not a quota or name refusal',
      fn: async () => {
        for (const code of [
          'ZONE_RESOURCE_POOL_EXHAUSTED',
          'ZONE_RESOURCE_POOL_EXHAUSTED_WITH_DETAILS',
        ]) {
          /**
           Answer carrying one capacity code.
           */
          const answer: GcloudAnswer = {
            stderr: `Could not fetch resource: code: ${code}`,
            status: 1,
            stdout: '',
            timedOut: false,
          };
          expect(isZoneCapacityRefusal(answer,),).toBe(true,);
          expect(isQuotaExceededRefusal(answer,),).toBe(false,);
          expect(isNameTakenRefusal(answer,),).toBe(false,);
        }
      },
    },),
    it({
      name: 'classifies QUOTA_EXCEEDED and the quota text error as a quota refusal',
      fn: async () => {
        expect(isQuotaExceededRefusal({
          stderr: 'code: QUOTA_EXCEEDED',
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(true,);
        expect(isQuotaExceededRefusal({
          stderr: "Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(true,);
        expect(isQuotaExceededRefusal({
          stderr: 'code: ZONE_RESOURCE_POOL_EXHAUSTED',
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'classifies a family-and-region quota refusal apart from whole-project and unquoted quota refusals',
      fn: async () => {
        expect(optionQuotaRefusalOf({
          stderr: "ERROR: (gcloud.compute.instances.create) Could not fetch resource: - Quota 'C3_CPUS' exceeded. Limit: 24.0 in region asia-south2",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toEqual({ metric: 'C3_CPUS', region: 'asia-south2', },);
        expect(optionQuotaRefusalOf({
          stderr: "Quota 'N4_CPUS' exceeded. Limit: 200.0 in zone us-central1-a",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toEqual({ metric: 'N4_CPUS', region: 'us-central1', },);
        expect(optionQuotaRefusalOf({
          stderr: "Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(NO_OPTION_QUOTA_REFUSAL,);
        expect(optionQuotaRefusalOf({
          stderr: 'code: QUOTA_EXCEEDED',
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(NO_OPTION_QUOTA_REFUSAL,);
        expect(optionQuotaRefusalOf({
          stderr: 'Quota "C3_CPUS" exceeded',
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(NO_OPTION_QUOTA_REFUSAL,);
        expect(optionQuotaRefusalOf({
          stderr: "Quota 'C3_CPUS exceeded. Limit: 24.0 in region asia-south2",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(NO_OPTION_QUOTA_REFUSAL,);
        expect(optionQuotaRefusalOf({
          stderr: "Quota 'C3_CPUS' exceeded. Limit: 24.0",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toEqual({ metric: 'C3_CPUS', region: '', },);
      },
    },),
    it({
      name: 'classifies a name already taken and leaves the real pd-balanced refusal as a plain failure',
      fn: async () => {
        expect(isNameTakenRefusal({
          stderr: "ERROR: The resource 'projects/p/zones/z/instances/mvm-dev' already exists",
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(true,);
        expect(isNameTakenRefusal({
          stderr: 'code: alreadyExists',
          status: 1,
          stdout: '',
          timedOut: false,
        },),).toBe(true,);
        /**
         The refusal the probe captured on 2026-12-19
         (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section
         `1. Machine and request`).
         */
        const pdBalancedRefusal: GcloudAnswer = {
          stderr: 'ERROR: (gcloud.compute.instances.create) Could not fetch resource:  - pd-balanced disk type cannot be used by n4-highcpu-4 machine type.',
          status: 1,
          stdout: '',
          timedOut: false,
        };
        expect(isZoneCapacityRefusal(pdBalancedRefusal,),).toBe(false,);
        expect(isQuotaExceededRefusal(pdBalancedRefusal,),).toBe(false,);
        expect(isNameTakenRefusal(pdBalancedRefusal,),).toBe(false,);
        /**
         A permission refusal, which asks for no other zone or tier.
         */
        const permissionRefusal: GcloudAnswer = {
          stderr: 'ERROR: (gcloud.compute.instances.create) PERMISSION_DENIED: Required permission compute.instances.create',
          status: 1,
          stdout: '',
          timedOut: false,
        };
        expect(isZoneCapacityRefusal(permissionRefusal,),).toBe(false,);
        expect(isQuotaExceededRefusal(permissionRefusal,),).toBe(false,);
        expect(isNameTakenRefusal(permissionRefusal,),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud record reading',
  children: [
    it({
      name: 'reads an instance record keeping only name, zone, status, machine type and labels',
      fn: async () => {
        /**
         An instance record with a zone URL, a machine type URL, labels and
         fields mvm never reads.
         */
        const record = {
          labels: {
            mvm: 'true',
            nonText: 7,
          },
          machineType: 'https://www.googleapis.com/compute/v1/projects/stand-in-project/zones/us-central1-a/machineTypes/n4-highcpu-4',
          name: 'mvm-dev',
          networkInterfaces: [
            { accessConfigs: [{ natIP: '203.0.113.7', }], },
          ],
          status: 'RUNNING',
          zone: 'https://www.googleapis.com/compute/v1/projects/stand-in-project/zones/us-central1-a',
        };
        /**
         Machine facts read from the record.
         */
        const machine = gcloudMachineOfRecord({
          value: record,
          what: 'instances list',
        },);
        expect(machine.fullName,).toBe('mvm-dev',);
        expect(machine.zone,).toBe('us-central1-a',);
        expect(machine.region,).toBe('us-central1',);
        expect(machine.status,).toBe('running',);
        expect(machine.machineType,).toBe('n4-highcpu-4',);
        expect(machine.labels,).toEqual({ mvm: 'true', },);
        expect(JSON.stringify(machine,),).not.toContain('203.0.113.7',);
        expect(zoneNameOf('https://example.invalid/zones/us-central1-a',),).toBe('us-central1-a',);
        expect(regionOfZone('northamerica-northeast1-a',),).toBe('northamerica-northeast1',);
        expect(regionOfZone('plain',),).toBe('plain',);
        expect(isGcloudRecord({ x: 1, },),).toBe(true,);
        expect(isGcloudRecord([],),).toBe(false,);
        expect(isGcloudRecord(null,),).toBe(false,);
      },
    },),
    it({
      name: 'refuses an instance record that is not an object or carries no name or zone',
      fn: async () => {
        expect(() => gcloudMachineOfRecord({
          value: [],
          what: 'instances list',
        },),).toThrow('not an object',);
        expect(() => gcloudMachineOfRecord({
          value: { zone: 'us-central1-a', },
          what: 'instances list',
        },),).toThrow('no name',);
        expect(() => gcloudMachineOfRecord({
          value: { name: 'mvm-dev', },
          what: 'instances list',
        },),).toThrow('no zone',);
        expect(() => gcloudMachineOfRecord({
          value: { name: 'mvm-dev', zone: '/', },
          what: 'instances list',
        },),).toThrow('empty zone',);
      },
    },),
    it({
      name: 'reads machine-types, zones and disks and refuses their malformed records',
      fn: async () => {
        /**
         A machine type with a numeric string memory and a bare zone name.
         */
        const type = machineTypeOfRecord({
          value: {
            guestCpus: '4',
            memoryMb: '8192',
            name: 'n4-highcpu-4',
            zone: 'northamerica-northeast1-a',
          },
          what: 'machine-types list',
        },);
        expect(type,).toEqual({
          accelerators: [],
          memoryGiB: 8,
          name: 'n4-highcpu-4',
          region: 'northamerica-northeast1',
          vcpus: 4,
          zone: 'northamerica-northeast1-a',
        },);
        const armType = machineTypeOfRecord({
          value: {
            architecture: 'ARM64',
            guestCpus: 1,
            memoryMb: 2_048,
            name: 'n4a-highcpu-1',
            zone: 'us-east1-b',
          },
          what: 'machine-types list',
        },);
        expect(armType.architecture,).toBe('ARM64',);
        expect(() => machineTypeOfRecord({
          value: { name: 'x', zone: 'z', },
          what: 'machine-types list',
        },),).toThrow('no guestCpus',);
        expect(() => machineTypeOfRecord({
          value: { guestCpus: 4, name: 'x', zone: 'z', },
          what: 'machine-types list',
        },),).toThrow('no memoryMb',);
        /**
         A zone record whose region is a URL.
         */
        const zone = zoneOfRecord({
          value: {
            name: 'us-central1-a',
            region: 'https://www.googleapis.com/compute/v1/projects/p/regions/us-central1',
            status: 'UP',
          },
          what: 'zones list',
        },);
        expect(zone,).toEqual({
          name: 'us-central1-a',
          region: 'us-central1',
          status: 'UP',
        },);
        expect(() => zoneOfRecord({
          value: { name: 'us-central1-a', },
          what: 'zones list',
        },),).toThrow('no region',);
        /**
         A disk record with labels and its disk type.
         */
        const disk = diskOfRecord({
          value: {
            labels: { mvm: 'true', },
            name: 'mvm-dev',
            status: 'READY',
            type: 'https://www.googleapis.com/compute/v1/projects/p/zones/us-central1-a/diskTypes/hyperdisk-balanced',
            users: ['https://www.googleapis.com/compute/v1/projects/p/zones/us-central1-a/instances/mvm-dev',],
            zone: 'https://www.googleapis.com/compute/v1/projects/p/zones/us-central1-a',
          },
          what: 'disks list',
        },);
        expect(disk,).toEqual({
          labels: { mvm: 'true', },
          name: 'mvm-dev',
          region: 'us-central1',
          status: 'READY',
          type: 'hyperdisk-balanced',
          usedBy: ['mvm-dev',],
          zone: 'us-central1-a',
        },);
        expect(() => diskOfRecord({
          value: { zone: 'us-central1-a', },
          what: 'disks list',
        },),).toThrow('no name',);
      },
    },),
    it({
      name: 'reads listings, filters instances to mvm names and masks the project in an error',
      fn: async () => {
        /**
         A listing answer with one mvm machine and one foreign machine.
         */
        const answer: GcloudAnswer = {
          status: 0,
          stderr: '',
          stdout: JSON.stringify([
            {
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'us-central1-a',
            },
            {
              name: 'foreign-machine',
              status: 'RUNNING',
              zone: 'us-central1-a',
            },
          ],),
          timedOut: false,
        };
        /**
         Machines read from the listing.
         */
        const machines = gcloudMachinesFromListAnswer({ answer, },);
        expect(machines,).toHaveLength(1,);
        expect(machines.at(0,)?.fullName,).toBe('mvm-dev',);
        expect(gcloudMachinesFromListAnswer({ answer, },),).toHaveLength(1,);
        /**
         A failed answer naming the project and an address.
         */
        const failed: GcloudAnswer = {
          status: 1,
          stderr: 'ERROR: failed in blue-example-project at 203.0.113.7',
          stdout: '',
          timedOut: false,
        };
        /**
         Refusal thrown for the failed answer.
         */
        let caught: unknown;
        try {
          parseGcloudJson({
            answer: failed,
            project: 'blue-example-project',
            what: 'instances list',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught,),).toContain('bl...',);
        expect(String(caught,),).not.toContain('blue-example-project',);
        expect(String(caught,),).not.toContain('203.0.113.7',);
        expect(() => parseGcloudJson({
          answer: {
            status: 0,
            stderr: '',
            stdout: 'not json',
            timedOut: false,
          },
          what: 'instances list',
        },),).toThrow('printed no JSON',);
        expect(() => gcloudMachinesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: '{}',
            timedOut: false,
          },
        },),).toThrow('not a list',);
        const zones = zonesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: JSON.stringify([{
              name: 'us-central1-a',
              region: 'https://www.googleapis.com/compute/v1/projects/p/regions/us-central1',
            },],),
            timedOut: false,
          },
        },);
        expect(zones,).toHaveLength(1,);
        const types = machineTypesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: JSON.stringify([{
              guestCpus: 4,
              memoryMb: 8_192,
              name: 'n4-highcpu-4',
              zone: 'us-central1-a',
            },],),
            timedOut: false,
          },
        },);
        expect(types,).toHaveLength(1,);
        const disks = disksFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: JSON.stringify([{
              name: 'mvm-dev',
              zone: 'us-central1-a',
            },],),
            timedOut: false,
          },
        },);
        expect(disks,).toHaveLength(1,);
        expect(() => machineTypesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: '{}',
            timedOut: false,
          },
        },),).toThrow('not a list',);
        expect(() => zonesFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: '{}',
            timedOut: false,
          },
        },),).toThrow('not a list',);
        expect(() => disksFromListAnswer({
          answer: {
            status: 0,
            stderr: '',
            stdout: '{}',
            timedOut: false,
          },
        },),).toThrow('not a list',);
      },
    },),
    it({
      name: 'skips foreign records before their other fields and keeps owned machines beside broken rows',
      fn: async () => {
        /**
         An answer holding a foreign record without a zone, a good owned
         machine, an unidentifiable record and an owned record without a zone.
         */
        const answer: GcloudAnswer = {
          status: 0,
          stderr: '',
          stdout: JSON.stringify([
            { name: 'foreign-without-zone', status: 'RUNNING', },
            { name: 'mvm-dev', status: 'RUNNING', zone: 'us-central1-a', },
            { status: 'RUNNING', },
            { name: 'mvm-broken', },
          ],),
          timedOut: false,
        };
        /**
         Owned machines read from the listing.
         */
        const machines = gcloudMachinesFromListAnswer({ answer, },);
        expect(machines.map(function nameOf(machine,) {
          return machine.fullName;
        },),).toEqual(['mvm-dev',],);
      },
    },),
    it({
      name: 'keeps the existing failure when no owned machine could be read',
      fn: async () => {
        /**
         An answer holding only a broken owned record.
         */
        const answer: GcloudAnswer = {
          status: 0,
          stderr: '',
          stdout: JSON.stringify([{ name: 'mvm-broken', },],),
          timedOut: false,
        };
        expect(() => gcloudMachinesFromListAnswer({ answer, },),).toThrow('no zone',);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud project and zones through the stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'uses MVM_GCLOUD_PROJECT, or reads gcloud config get-value project without a JSON format',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of the stand-in world holding a project id.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: { project: 'blue-example-project', },
        },);
        using _unsetProject = withEnv({ name: GCLOUD_PROJECT_ENV, },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_GCLOUD_DIR',
          value: state,
        },);
        /**
         Project record read from the stand-in.
         */
        const project = await resolveGcloudProject();
        expect(project.id,).toBe('blue-example-project',);
        expect(project.shortForm,).toBe('bl...',);
        expect(project.projectArgs,).toEqual([],);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls,).toHaveLength(1,);
        expect(calls.at(0,),).toEqual([
          'config',
          'get-value',
          'project',
        ],);
        using _explicit = withEnv({
          name: GCLOUD_PROJECT_ENV,
          value: 'stand-in-explicit',
        },);
        /**
         Project record read from the environment.
         */
        const explicit = await resolveGcloudProject();
        expect(explicit.id,).toBe('stand-in-explicit',);
        expect(explicit.projectArgs,).toEqual(['--project=stand-in-explicit',],);
        expect(await gcloudCalls({ state, },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses an invalid project variable, an unset project and a failed project read without printing an id',
      fn: async () => {
        {
          using _bad = withEnv({
            name: GCLOUD_PROJECT_ENV,
            value: 'BAD',
          },);
          /**
           Refusal for an invalid variable.
           */
          let caught: unknown;
          try {
            await resolveGcloudProject();
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain(GCLOUD_PROJECT_ENV,);
          expect(String(caught,),).not.toContain('BAD',);
        }
        await using sandbox = await createSandbox({},);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _unsetProject = withEnv({ name: GCLOUD_PROJECT_ENV, },);
        /**
         Unset project case.
         */
        const unsetState = await prepareGcloudWorld({
          sandbox,
          world: { configGetProjectUnset: true, },
        },);
        using _unsetDir = withEnv({
          name: 'MVM_FAKE_GCLOUD_DIR',
          value: unsetState,
        },);
        expect(await thrownBy(() => resolveGcloudProject(),),).toContain('no Google Cloud project is configured',);
        /**
         Failed project read case.
         */
        const failedState = await prepareGcloudWorld({
          sandbox,
          world: { configGetProjectFails: true, },
        },);
        using _failedDir = withEnv({
          name: 'MVM_FAKE_GCLOUD_DIR',
          value: failedState,
        },);
        expect(await thrownBy(() => resolveGcloudProject(),),).toContain('exited 1',);
      },
    },),
    it({
      name: 'lists every zone gcloud answers and expands a region entry in gcloud order',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the standard zones.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        using _unsetZones = withEnv({ name: GCLOUD_ZONES_ENV, },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({
          name: 'MVM_FAKE_GCLOUD_DIR',
          value: state,
        },);
        /**
         Zones read directly.
         */
        const readZones = await listGcloudZones({
          project: STAND_IN_PROJECT_RECORD,
        },);
        expect(readZones.map(function zoneName(zone,) {
          return zone.name;
        },),).toEqual([
          'northamerica-northeast1-a',
          'northamerica-northeast1-b',
          'northamerica-northeast1-c',
          'us-central1-a',
          'us-central1-b',
        ],);
        expect(readZones.at(0,)?.region,).toBe('northamerica-northeast1',);
        expect(await resolveGcloudZones({ project: STAND_IN_PROJECT_RECORD, },),).toEqual([
          'northamerica-northeast1-a',
          'northamerica-northeast1-b',
          'northamerica-northeast1-c',
          'us-central1-a',
          'us-central1-b',
        ],);
        expect(await resolveGcloudZones({
          location: 'northamerica-northeast1,us-central1-a',
          project: STAND_IN_PROJECT_RECORD,
        },),).toEqual([
          'northamerica-northeast1-a',
          'northamerica-northeast1-b',
          'northamerica-northeast1-c',
          'us-central1-a',
        ],);
        expect(await resolveGcloudZones({
          location: 'us-central1-a,us-central1',
          project: STAND_IN_PROJECT_RECORD,
        },),).toEqual([
          'us-central1-a',
          'us-central1-b',
        ],);
        expect(await thrownBy(() => resolveGcloudZones({
          location: 'no-such-region1',
          project: STAND_IN_PROJECT_RECORD,
        },),),).toContain('no Google Cloud zone is in region',);
      },
    },),
    it({
      name: 'refuses a region with no zone and a listing of no zones at all',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        using _unsetZones = withEnv({ name: GCLOUD_ZONES_ENV, },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        /**
         Empty world with no zones.
         */
        const emptyState = await prepareGcloudWorld({
          sandbox,
          world: { zones: [], },
        },);
        using _emptyDir = withEnv({
          name: 'MVM_FAKE_GCLOUD_DIR',
          value: emptyState,
        },);
        expect(await thrownBy(() => resolveGcloudZones({ project: STAND_IN_PROJECT_RECORD, },),),).toContain('listed no zone',);
        /**
         World whose zones listing refuses.
         */
        const failedState = await prepareGcloudWorld({
          sandbox,
          world: { zonesFails: 'PERMISSION_DENIED', },
        },);
        using _failedDir = withEnv({
          name: 'MVM_FAKE_GCLOUD_DIR',
          value: failedState,
        },);
        expect(await thrownBy(() => listGcloudZones({ project: STAND_IN_PROJECT_RECORD, },),),).toContain('PERMISSION_DENIED',);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud listing through the stand-in',
  children: [
    it({
      name: 'prints mvm machines with size, state and region and never the project id, address or foreign machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding two mvm machines and one foreign machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [],
            machineTypes: [
              ...standardMachineTypes(),
              {
                guestCpus: 4,
                memoryMb: 16_384,
                name: 'n4-standard-4',
                zone: 'us-central1-a',
              },
            ],
            instances: [
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'northamerica-northeast1-a',
              },
              {
                machineType: 'n4-standard-4',
                name: 'mvm-idle',
                status: 'TERMINATED',
                zone: 'us-central1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'foreign-machine',
                status: 'RUNNING',
                zone: 'northamerica-northeast1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-elsewhere',
                status: 'RUNNING',
                zone: 'us-central1-b',
              },
            ],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['list',],
          env: {
            ...gcloudEnv({ state, }),
            [GCLOUD_ZONES_ENV]: 'northamerica-northeast1-a,us-central1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        expect(result.stdout,).toContain('running',);
        expect(result.stdout,).toContain('4 vCPUs, 8 GiB',);
        expect(result.stdout,).toContain('in northamerica-northeast1',);
        expect(result.stdout,).toContain('idle',);
        expect(result.stdout,).toContain('terminated',);
        expect(result.stdout,).toContain('4 vCPUs, 16 GiB',);
        expect(result.stdout,).toContain('in us-central1',);
        expect(result.stdout,).not.toContain('foreign-machine',);
        expect(result.stdout,).not.toContain('elsewhere',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        expect(result.stdout,).not.toContain('203.0.113.7',);
        expect(result.stdout,).not.toContain('1234567890123456789',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The instances listing call.
         */
        const listCall = calls.find(function isInstanceList(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'list');
        },);
        expect(listCall,).toBeDefined();
        expect(listCall,).toContain('--zones=northamerica-northeast1-a,us-central1-a',);
        expect(listCall,).toContain('--format=json',);
        expect(listCall,).not.toContain('--project=blue-example-project',);
      },
    },),
    it({
      name: 'passes --project when MVM_GCLOUD_PROJECT names the project and asks gcloud for none',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose configured project is another one.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['list',],
          env: {
            ...gcloudEnv({ state, }),
            [GCLOUD_PROJECT_ENV]: 'stand-in-explicit',
            [GCLOUD_ZONES_ENV]: 'us-central1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('no VMs found',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isConfigRead(call,) {
          return call[0] === 'config';
        },),).toBe(false,);
        expect(calls.at(0,),).toContain('--project=stand-in-explicit',);
        expect(result.stdout,).not.toContain('stand-in-explicit',);
        expect(result.stdout,).not.toContain('st...',);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud incomplete machine listings through the stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'gcloudList carries verified rows on an incomplete listing and its summary names no machine or provider detail',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one good owned machine, one broken owned
         record and one unidentifiable record.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'northamerica-northeast1-a',
            },],
            machineTypes: standardMachineTypes(),
            project: 'blue-example-project',
            rawInstances: [
              { name: 'mvm-broken', },
              { status: 'RUNNING', },
            ],
            zones: standardZones(),
          },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        using _unsetZones = withEnv({ name: GCLOUD_ZONES_ENV, },);
        using _unsetProject = withEnv({ name: GCLOUD_PROJECT_ENV, },);
        /**
         Refusal thrown by the incomplete listing.
         */
        let caught: unknown;
        try {
          await gcloudList();
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(IncompleteListingError,);
        /**
         The incomplete listing error carrying the verified rows.
         */
        const incomplete = caught as IncompleteListingError;
        expect(incomplete.machines.map(function nameOf(vm,) {
          return vm.name;
        },),).toEqual(['dev',],);
        expect(incomplete.machines.at(0,)?.vcpus,).toBe(4,);
        expect(incomplete.summary,).toContain('VM listing incomplete',);
        expect(incomplete.summary,).not.toContain('mvm-dev',);
        expect(incomplete.summary,).not.toContain('mvm-broken',);
        expect(incomplete.summary,).not.toContain('blue-example-project',);
        expect(incomplete.summary,).not.toContain('203.0.113.7',);
        expect(incomplete.summary,).not.toContain('no zone',);
        expect(incomplete.message,).toBe(incomplete.summary,);
      },
    },),
    it({
      name: 'gcloudList keeps the existing failure when no owned machine could be read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding only a broken owned record.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [],
            rawInstances: [{ name: 'mvm-broken', },],
            zones: standardZones(),
          },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        using _unsetZones = withEnv({ name: GCLOUD_ZONES_ENV, },);
        using _unsetProject = withEnv({ name: GCLOUD_PROJECT_ENV, },);
        /**
         Refusal thrown by the unreadable listing.
         */
        let caught: unknown;
        try {
          await gcloudList();
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).not.toBeInstanceOf(IncompleteListingError,);
        expect(String(caught,),).toContain('no zone',);
      },
    },),
    it({
      name: 'lists a good machine beside a foreign record that carries no zone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one good machine and a foreign record without
         a zone.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'northamerica-northeast1-a',
            },],
            machineTypes: standardMachineTypes(),
            rawInstances: [{ name: 'foreign-vm', },],
            zones: standardZones(),
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['list',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        expect(result.stdout,).not.toContain('foreign-vm',);
      },
    },),
    it({
      name: 'refuses destroy on an incomplete listing and deletes nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the requested machine in two zones and a
         broken owned record beside it.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [
              { name: 'mvm-dev', zone: 'northamerica-northeast1-a', },
              { name: 'mvm-dev', zone: 'us-central1-a', },
            ],
            instances: [
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'northamerica-northeast1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'us-central1-a',
              },
            ],
            rawInstances: [{ name: 'mvm-other', },],
            zones: standardZones(),
          },
        },);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: ['destroy', 'dev',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        /**
         World after the refused destroy, whose two machines and disks still stand.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toHaveLength(2,);
        expect(world.disks,).toHaveLength(2,);
        /**
         Calls the stand-in recorded, with no delete.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },),).toBe(false,);
      },
    },),
    it({
      name: 'destroys one name in every zone while ignoring a foreign record without its other fields',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the requested machine in two zones and a
         foreign record without a zone.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [
              { name: 'mvm-dev', zone: 'northamerica-northeast1-a', },
              { name: 'mvm-dev', zone: 'us-central1-a', },
            ],
            instances: [
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'northamerica-northeast1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'us-central1-a',
              },
            ],
            rawInstances: [{ name: 'foreign-vm', },],
            zones: standardZones(),
          },
        },);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: ['destroy', 'dev',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('ended 2 Google Cloud instances named mvm-dev',);
        /**
         Calls the stand-in recorded, with a delete in each zone.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.filter(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },),).toHaveLength(2,);
      },
    },),
    it({
      name: "deletes nothing for a machine without mvm's ownership label",
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding the named machine without mvm's label.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              labels: {},
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'northamerica-northeast1-a',
            },],
            zones: standardZones(),
          },
        },);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: ['destroy', 'dev',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('no mvm-managed Google Cloud machine named dev',);
        /**
         Calls the stand-in recorded, with no delete.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud destroy through the stand-in',
  children: [
    it({
      name: 'deletes the name in every zone holding it, says how many it ended and confirms it gone from two listing reads',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one name in two zones, one boot disk per zone
         and another machine that must stay.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [
              { name: 'mvm-dev', zone: 'northamerica-northeast1-a', },
              { name: 'mvm-dev', zone: 'us-central1-a', },
              { name: 'mvm-keep', zone: 'us-central1-a', },
              { name: 'mvm-keep', zone: 'northamerica-northeast1-a', },
            ],
            instances: [
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'northamerica-northeast1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                status: 'RUNNING',
                zone: 'us-central1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-keep',
                status: 'RUNNING',
                zone: 'us-central1-a',
              },
            ],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: [
            'destroy',
            'dev',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('ended 2 Google Cloud instances named mvm-dev',);
        expect(result.stdout,).toContain('VM dev destroyed',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        expect(result.stdout,).not.toContain('203.0.113.7',);
        /**
         World after the destroy.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances?.map(function nameOf(instance,) {
          return instance.name;
        },),).toEqual(['mvm-keep',],);
        expect(world.disks?.map(function nameOf(disk,) {
          return disk.name;
        },),).toEqual([
          'mvm-keep',
          'mvm-keep',
        ],);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The delete calls.
         */
        const deletes = calls.filter(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'delete');
        },);
        expect(deletes,).toHaveLength(2,);
        expect(deletes.some(function inNorthAmerica(call,) {
          return call.includes('--zone=northamerica-northeast1-a',);
        },),).toBe(true,);
        expect(deletes.some(function inIowa(call,) {
          return call.includes('--zone=us-central1-a',);
        },),).toBe(true,);
        for (const call of deletes) {
          expect(call,).toContain('--quiet',);
          expect(call,).toContain('--format=json',);
        }
        /**
         Instance and disk listing calls after the deletes, which show the two
         confirming reads the wait made.
         */
        const instanceLists = calls.filter(function isInstanceList(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'list');
        },);
        const diskLists = calls.filter(function isDiskList(call,) {
          return (call[0] === 'compute') && (call[1] === 'disks') && (call[2] === 'list');
        },);
        expect(instanceLists.length,).toBeGreaterThanOrEqual(3,);
        expect(diskLists.length,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'removes this host\'s folder when Google Cloud holds no machine of the name, and refuses a name neither holds',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with no mvm machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [],
            zones: standardZones(),
          },
        },);
        /**
         Folder this host kept under the name.
         */
        const folder = join(sandbox.vms, 'dev',);
        await mkdir(folder, { recursive: true, },);
        await writeFile(join(folder, 'kept.txt',), 'kept',);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: ['destroy', 'dev',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('no Google Cloud machine is named mvm-dev any more',);
        expect(result.stdout,).toContain('nothing this host kept for dev is left',);
        expect(await readdir(sandbox.vms,),).toEqual([],);
        /**
         Refusal for a name neither the project nor this host holds.
         */
        const refused = await runGcloudCli({
          args: ['destroy', 'gone',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(refused.exitCode,).not.toBe(0,);
        expect(refused.stderr,).toContain('no mvm-managed Google Cloud machine named gone',);
        expect(refused.stderr,).toContain(join(sandbox.vms, 'gone',),);
      },
    },),
    it({
      name: 'refuses the identifier reading and ends nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              zone: 'northamerica-northeast1-a',
            },],
            zones: standardZones(),
          },
        },);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: [
            'destroy',
            '--by',
            'id',
            'dev',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('looks no machine up by an identifier',);
        expect(result.stderr,).toContain('mvm --backend gcloud destroy <name>',);
        /**
         World after the refused destroy.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toHaveLength(1,);
        expect(await gcloudCalls({ state, },),).toEqual([],);
      },
    },),
    it({
      name: 'masks the project id and address in a failed delete, leaves the machine and folder and names both commands',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose delete refuses with words carrying a project id,
         an address and an account.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            deleteFails: 'failed in blue-example-project at 203.0.113.7 for operator@example.com',
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              zone: 'northamerica-northeast1-a',
            },],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        /**
         Folder this host kept under the name, which must survive.
         */
        const folder = join(sandbox.vms, 'dev',);
        await mkdir(folder, { recursive: true, },);
        await writeFile(join(folder, 'kept.txt',), 'kept',);
        /**
         What this destroy printed.
         */
        const result = await runGcloudCli({
          args: ['destroy', 'dev',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('did not confirm it gone',);
        expect(result.stderr,).toContain('mvm --backend gcloud list',);
        expect(result.stderr,).toContain('mvm --backend gcloud destroy dev',);
        expect(result.stderr,).toContain('bl...',);
        expect(result.stderr,).toContain('<masked>',);
        expect(result.stderr,).not.toContain('blue-example-project',);
        expect(result.stderr,).not.toContain('203.0.113.7',);
        expect(result.stderr,).not.toContain('operator@example.com',);
        expect(await readFile(join(folder, 'kept.txt',), 'utf8',),).toBe('kept',);
        /**
         World after the failed destroy.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toHaveLength(1,);
      },
    },),
    it({
      name: 'destroyAll ends every mvm machine across zones and sweeps folders no machine carries',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding two mvm machines and a foreign machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [
              { name: 'mvm-dev', zone: 'northamerica-northeast1-a', },
              { name: 'mvm-other', zone: 'us-central1-a', },
            ],
            instances: [
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-dev',
                zone: 'northamerica-northeast1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'mvm-other',
                zone: 'us-central1-a',
              },
              {
                machineType: 'n4-highcpu-4',
                name: 'foreign-machine',
                zone: 'us-central1-a',
              },
            ],
            zones: standardZones(),
          },
        },);
        await mkdir(join(sandbox.vms, 'dev',), { recursive: true, },);
        await mkdir(join(sandbox.vms, 'stale',), { recursive: true, },);
        /**
         What this sweep printed.
         */
        const result = await runGcloudCli({
          args: [
            'destroy',
            '--all',
            '--no-enforce-one-round',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('destroying all 2 VMs',);
        /**
         World after the sweep.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances?.map(function nameOf(instance,) {
          return instance.name;
        },),).toEqual(['foreign-machine',],);
        expect(world.disks ?? [],).toEqual([],);
        expect(await readdir(sandbox.vms,),).toEqual([],);
      },
    },),
    it({
      name: 'leftovers names only folders no Google Cloud machine stands behind',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one mvm machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              zone: 'northamerica-northeast1-a',
            },],
            zones: standardZones(),
          },
        },);
        await mkdir(join(sandbox.vms, 'dev',), { recursive: true, },);
        await mkdir(join(sandbox.vms, 'stale',), { recursive: true, },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['leftovers',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('stale',);
        expect(result.stdout,).not.toContain('dev  ',);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud two-read confirmation without a run of the CLI',
  concurrency: 1,
  children: [
    it({
      name: 'returns once two reads an interval apart find both machine and boot disk gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with no machine and no disk.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: { zones: standardZones(), },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        await waitUntilGcloudGone({
          name: 'dev',
          pollMs: 5,
          project: STAND_IN_PROJECT_RECORD,
          rl: QUIET_LOG,
          // Success is wanted here, so the bound must not be what decides.
          timeoutMs: HANG_LIMIT_MS,
          zones: ['northamerica-northeast1-a',],
        },);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.filter(function isInstanceList(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'list');
        },).length,).toBeGreaterThanOrEqual(2,);
        expect(calls.filter(function isDiskList(call,) {
          return (call[0] === 'compute') && (call[1] === 'disks') && (call[2] === 'list');
        },).length,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'throws the not-confirmed sentence when the listing keeps showing the machine or its boot disk',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory where the instance is gone but its boot disk stays.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [{
              name: 'mvm-dev',
              status: 'READY',
              zone: 'northamerica-northeast1-a',
            },],
            instances: [],
            zones: standardZones(),
          },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        /**
         Refusal the wait threw.
         */
        const said = await thrownBy(() => waitUntilGcloudGone({
          name: 'dev',
          pollMs: 5,
          project: STAND_IN_PROJECT_RECORD,
          rl: QUIET_LOG,
          timeoutMs: 40,
          zones: ['northamerica-northeast1-a',],
        },),);
        expect(said,).toContain('did not confirm it gone',);
        expect(said,).toContain('mvm --backend gcloud list',);
        expect(said,).toContain('mvm --backend gcloud destroy dev',);
        expect(said,).toContain('boot disk',);
        expect(gcloudDestroyNotConfirmedMessage({
          name: 'dev',
          reason: 'the listing still showed it as its boot disk is listed as READY after 40ms',
        },),).toContain('mvm --backend gcloud destroy dev',);
      },
    },),
    it({
      name: 'throws the not-confirmed sentence naming a listing that could not be read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose instances listing refuses.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            listFails: 'PERMISSION_DENIED',
            zones: standardZones(),
          },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        /**
         Refusal the wait threw.
         */
        const said = await thrownBy(() => waitUntilGcloudGone({
          name: 'dev',
          pollMs: 5,
          project: STAND_IN_PROJECT_RECORD,
          rl: QUIET_LOG,
          timeoutMs: 40,
          zones: ['northamerica-northeast1-a',],
        },),);
        expect(said,).toContain('the listing could not be read',);
        expect(said,).toContain('PERMISSION_DENIED',);
      },
    },),
    it({
      name: 'returns once two reads find no owned machine when the listed name has no label',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose named machine carries no mvm label.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [{
              labels: {},
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'northamerica-northeast1-a',
            },],
            zones: standardZones(),
          },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        await waitUntilGcloudGone({
          name: 'dev',
          pollMs: 5,
          project: STAND_IN_PROJECT_RECORD,
          rl: QUIET_LOG,
          timeoutMs: HANG_LIMIT_MS,
          zones: ['northamerica-northeast1-a',],
        },);
        /**
         Calls the stand-in recorded, with at least two listing reads.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.filter(function isInstanceList(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'list');
        },).length,).toBeGreaterThanOrEqual(2,);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud sizes through the stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'marks the cheapest fitting type from the pinned table with the default floors',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with the standard zones and machine types.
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
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['sizes',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory',);
        expect(result.stdout,).toContain('* n4-highcpu-4 in northamerica-northeast1',);
        expect(result.stdout,).toContain('0.02964',);
        expect(result.stdout,).toContain('hyperdisk-balanced boot disk',);
        expect(result.stdout,).toContain('2026-12-19',);
        expect(result.stdout,).toContain('the first 4:',);
        expect(result.stdout,).not.toContain('blue-example-project',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The machine-types listing call.
         */
        const typeCall = calls.find(function isTypeList(call,) {
          return (call[0] === 'compute') && (call[1] === 'machine-types') && (call[2] === 'list');
        },);
        expect(typeCall,).toContain('--zones=northamerica-northeast1-a,northamerica-northeast1-b,northamerica-northeast1-c,us-central1-a,us-central1-b',);
        expect(typeCall,).toContain('--format=json(name,zone,guestCpus,memoryMb,architecture,accelerators)',);
      },
    },),
    it({
      name: 'with --location northamerica-northeast1-a skips the type that zone does not offer',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose `northamerica-northeast1-a` lacks `c3-highcpu-4`.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: [
            'sizes',
            '--location',
            'northamerica-northeast1-a',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('* n4-highcpu-4 in northamerica-northeast1',);
        expect(result.stdout,).not.toContain('c3-highcpu-4',);
        expect(result.stdout,).not.toContain('us-central1',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The machine-types listing call.
         */
        const typeCall = calls.find(function isTypeList(call,) {
          return (call[0] === 'compute') && (call[1] === 'machine-types') && (call[2] === 'list');
        },);
        expect(typeCall,).toContain('--zones=northamerica-northeast1-a',);
      },
    },),
    it({
      name: 'leaves an ARM64 type out of the default amd64 image sizes and lists it for an arm64 image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              ...standardMachineTypes(),
              {
                architecture: 'ARM64',
                guestCpus: 4,
                memoryMb: 8_192,
                name: 'c4a-highcpu-4',
                zone: 'northamerica-northeast1-a',
              },
            ],
            project: 'blue-example-project',
            zones: standardZones(),
          },
        },);
        const amd64 = await runGcloudCli({
          args: ['sizes',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(amd64.exitCode,).toBe(0,);
        expect(amd64.stdout,).not.toContain('c4a-highcpu-4',);
        const arm = await runGcloudCli({
          args: ['sizes', '--image', 'ubuntu-2604-lts-arm64',],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(arm.exitCode,).toBe(0,);
        expect(arm.stdout,).toContain('c4a-highcpu-4',);
      },
    },),
    it({
      name: 'expands a region location into its zones in gcloud order',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with the standard zones and types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: [
            'sizes',
            '--location',
            'northamerica-northeast1',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The machine-types listing call.
         */
        const typeCall = calls.find(function isTypeList(call,) {
          return (call[0] === 'compute') && (call[1] === 'machine-types') && (call[2] === 'list');
        },);
        expect(typeCall,).toContain('--zones=northamerica-northeast1-a,northamerica-northeast1-b,northamerica-northeast1-c',);
      },
    },),
    it({
      name: 'a named type is taken exactly as typed and a floor beside it is refused naming both ways',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with the standard zones and types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         What the named listing printed.
         */
        const named = await runGcloudCli({
          args: [
            'sizes',
            '--server-type',
            'n4-standard-4',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(named.exitCode,).toBe(0,);
        expect(named.stdout,).toContain('makes it exactly as typed',);
        expect(named.stdout,).toContain('* n4-standard-4 in northamerica-northeast1',);
        expect(named.stdout,).toContain('0.03512',);
        /**
         Refusal for a floor beside the named type.
         */
        const refused = await runGcloudCli({
          args: [
            'sizes',
            '--server-type',
            'n4-standard-4',
            '--vcpus',
            '4',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(refused.exitCode,).not.toBe(0,);
        expect(refused.stderr,).toContain('--server-type',);
        expect(refused.stderr,).toContain(GCLOUD_MACHINE_TYPE_ENV,);
        expect(refused.stderr,).toContain('n4-standard-4',);
        /**
         Refusal for a named type no selected zone offers.
         */
        const missing = await runGcloudCli({
          args: [
            'sizes',
            '--location',
            'us-central1-b',
            '--server-type',
            'n4-standard-4',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(missing.exitCode,).not.toBe(0,);
        expect(missing.stderr,).toContain('no Google Cloud machine type is named "n4-standard-4"',);
      },
    },),
    it({
      name: 'MVM_GCLOUD_MACHINE_TYPE names a type outright too',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with the standard zones and types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['sizes',],
          env: {
            ...gcloudEnv({ state, }),
            [GCLOUD_MACHINE_TYPE_ENV]: 'e2-standard-4',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('makes it exactly as typed',);
        expect(result.stdout,).toContain('* e2-standard-4 in us-central1',);
        expect(result.stdout,).toContain('pd-balanced boot disk',);
      },
    },),
    it({
      name: 'without a pinned price row the smallest fitting type wins and the line says the price was not read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory in a region the stand-in price list does not price.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              {
                guestCpus: 2,
                memoryMb: 8_192,
                name: 'e2-standard-2',
                zone: 'asia-east1-a',
              },
              {
                guestCpus: 4,
                memoryMb: 16_384,
                name: 'e2-standard-4',
                zone: 'asia-east1-a',
              },
            ],
            zones: [{
              name: 'asia-east1-a',
              region: 'asia-east1',
            },],
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: [
            'sizes',
            '--vcpus',
            '2',
            '--memory',
            '8',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('* e2-standard-2 in asia-east1',);
        expect(result.stdout,).toContain('the spot price was not read for this machine type in this region',);
        expect(result.stdout,).toContain('pd-balanced boot disk',);
      },
    },),
    it({
      name: 'refuses when no offered type meets the floors',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with only a 4-vCPU type.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [{
              guestCpus: 4,
              memoryMb: 8_192,
              name: 'n4-highcpu-4',
              zone: 'northamerica-northeast1-a',
            },],
            zones: standardZones(),
          },
        },);
        /**
         Refusal for eight vCPUs.
         */
        const refused = await runGcloudCli({
          args: [
            'sizes',
            '--vcpus',
            '8',
          ],
          env: gcloudEnv({ state, }),
          sandbox,
        },);
        expect(refused.exitCode,).not.toBe(0,);
        expect(refused.stderr,).toContain('nothing on Google Cloud',);
        expect(refused.stderr,).toContain('--server-type',);
        expect(refused.stderr,).toContain(GCLOUD_MACHINE_TYPE_ENV,);
      },
    },),
    it({
      name: 'direct sizes calls agree on the default allocation',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory with the standard zones and types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        /**
         The direct call, in a child whose cache folder is the sandbox's: a call
         in this process would keep the stand-in's types in the account's own.
         */
        const { stdout, } = await finishedInTime({
          running: spawn(
            process.execPath,
            [join(import.meta.dirname, 'fixture.gcloud-direct-sizes.ts',),],
            {
              env: {
                ...checkedSandboxEnvironment({
                  env: {
                    ...gcloudEnv({ state, }),
                    [GCLOUD_PROJECT_ENV]: STAND_IN_PROJECT,
                  },
                  home: sandbox.home,
                },),
                PATH: sandbox.bin,
              },
            },
          ),
        },);
        /**
         Listing answer from the direct call.
         */
        const lines = JSON.parse(stdout,) as readonly string[];
        expect(lines,).toHaveLength(5,);
        expect(lines.at(1,),).toContain('* n4-highcpu-4 in northamerica-northeast1',);
      },
    },),
  ],
},);

await describe({
  name: 'gcloud backend registration and direct listing',
  concurrency: 1,
  children: [
    it({
      name: 'registers gcloud with empty stored credentials and loads the backend',
      fn: async () => {
        expect(resolveBackendKind('gcloud',),).toBe('gcloud',);
        expect(Object.keys(BACKENDS,),).toContain('gcloud',);
        expect(CREDENTIAL_NAMES_BY_BACKEND.gcloud,).toEqual([],);
        /**
         Loaded backend.
         */
        const backend = await selectBackend('gcloud',);
        expect(typeof backend.list,).toBe('function',);
        expect(typeof backend.destroy,).toBe('function',);
        expect(typeof backend.destroyAll,).toBe('function',);
        expect(typeof backend.leftovers,).toBe('function',);
        expect(typeof backend.sizes,).toBe('function',);
        expect(typeof backend.clone,).toBe('function',);
        expect(typeof backend.create,).toBe('function',);
        expect(typeof backend.exec,).toBe('function',);
        expect(typeof backend.pullFile,).toBe('function',);
        expect(typeof backend.pushFile,).toBe('function',);
        expect(typeof backend.run,).toBe('function',);
        expect(typeof backend.shell,).toBe('function',);
        expect(typeof backend.update,).toBe('function',);
      },
    },),
    it({
      name: 'the CLI help footer names every backend there is',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         What `mvm --help` printed.
         */
        const result = await runGcloudCli({
          args: ['--help',],
          backendWords: [],
          env: {},
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain(`<${Object.keys(BACKENDS,).toSorted().join('|',)}>`,);
      },
    },),
    it({
      name: 'direct list and destroy calls resolve the project and zones through the stand-in',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            disks: [{ name: 'mvm-dev', zone: 'northamerica-northeast1-a', },],
            instances: [{
              machineType: 'n4-highcpu-4',
              name: 'mvm-dev',
              status: 'RUNNING',
              zone: 'northamerica-northeast1-a',
            },],
            machineTypes: [{
              guestCpus: 4,
              memoryMb: 8_192,
              name: 'n4-highcpu-4',
              zone: 'northamerica-northeast1-a',
            },],
            zones: standardZones(),
          },
        },);
        using _command = withEnv({
          name: GCLOUD_COMMAND_ENV,
          value: JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.gcloud-cli-stand-in.ts',),
          ],),
        },);
        using _dir = withEnv({ name: 'MVM_FAKE_GCLOUD_DIR', value: state, },);
        using _unsetZones = withEnv({ name: GCLOUD_ZONES_ENV, },);
        using _unsetProject = withEnv({ name: GCLOUD_PROJECT_ENV, },);
        /**
         Machines read directly.
         */
        const vms = await gcloudList();
        expect(vms,).toHaveLength(1,);
        expect(vms.at(0,)?.name,).toBe('dev',);
        expect(vms.at(0,)?.region,).toBe('northamerica-northeast1',);
        expect(vms.at(0,)?.vcpus,).toBe(4,);
        expect(vms.at(0,)?.memoryGiB,).toBe(8,);
        /**
         Machines read with a direct listing helper.
         */
        const machines = await listGcloudMachines({
          project: STAND_IN_PROJECT_RECORD,
          zones: ['northamerica-northeast1-a',],
        },);
        expect(machines,).toHaveLength(1,);
        /**
         Machine types and disks read directly, which the backend calls.
         */
        const types = await listGcloudMachineTypes({
          project: STAND_IN_PROJECT_RECORD,
          zones: ['northamerica-northeast1-a',],
        },);
        expect(types,).toHaveLength(1,);
        const disks = await listGcloudDisks({
          project: STAND_IN_PROJECT_RECORD,
          zones: ['northamerica-northeast1-a',],
        },);
        expect(disks,).toHaveLength(1,);
        await gcloudDestroy({ word: 'dev', },);
        expect(await gcloudList(),).toEqual([],);
        expect(await gcloudLeftovers(),).toEqual([],);
        /**
         A run with no machine ends with nothing to destroy.
         */
        await gcloudDestroyAll();
        /**
         A direct run call that the stand-in answers.
         */
        const answer = await runGcloud({
          args: [
            'compute',
            'instances',
            'list',
            '--zones=northamerica-northeast1-a',
          ],
          deadlineMs: HANG_LIMIT_MS,
        },);
        expect(answer.status,).toBe(0,);
      },
    },),
  ],
},);
