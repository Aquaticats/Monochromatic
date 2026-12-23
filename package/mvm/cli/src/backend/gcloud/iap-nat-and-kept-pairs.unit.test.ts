/**
 Controls for Google Cloud's IAP router and NAT pair: making and finding the
 pair before a machine is made, copying a standing pair's settings, ending well
 when two callers race for the same new pair, falling back when the project's
 router quota is full, keeping no template from a run that failed before its
 command started, listing kept pairs apart from leftovers, and removing one.

 Every case runs the built `mvm` against the stand-in `gcloud` command and a
 disposable sandbox; no provider is reached.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import { runCommitScriptOf, } from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
} from './fixture.gcloud-world.ts';

//region Helpers

/**
 Directory holding the host's plain `git` for fixture setup.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 A stand-in public key line shaped like `ssh-keygen`'s output and marked as a
 stand-in: no `ssh` reads it in these cases.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 One fixture checkout with its bare remote.
 */
type GitFixture = {
  readonly commit: string;
  readonly work: string;
};

/**
 Environment for fixture Git commands.
 */
function gitEnvOf(sandbox: Sandbox,): NodeJS.ProcessEnv {
  return {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: sandbox.home,
  };
}

/**
 Runs one Git command in a fixture checkout with no global or system config.
 */
function gitIn({
  sandbox,
  work,
  args,
}: {
  readonly sandbox: Sandbox;
  readonly work: string;
  readonly args: readonly string[];
},): string {
  return execFileSync(
    standingGitProgram,
    [
      '-C',
      work,
      ...args,
    ],
    {
      encoding: 'utf8',
      env: gitEnvOf(sandbox,),
    },
  ).trim();
}

/**
 Makes a checkout whose configured remote is an HTTPS-shaped URL rewritten to a
 local bare repository, with one pushed commit.
 */
async function gitFixture({
  sandbox,
  label = 'fixture',
}: {
  readonly sandbox: Sandbox;
  readonly label?: string;
},): Promise<GitFixture> {
  /**
   Directory holding both the checkout and the bare remote.
   */
  const root = join(
    sandbox.home,
    label,
  );
  /**
   Bare repository path.
   */
  const bare = join(
    root,
    'bare.git',
  );
  /**
   Checkout path.
   */
  const work = join(
    root,
    'work',
  );
  /**
   HTTPS-shaped configured remote, rewritten locally to the bare repository.
   */
  const remoteUrl = 'https://example.invalid/owner/repo.git';
  await mkdir(
    bare,
    { recursive: true, },
  );
  await mkdir(
    work,
    { recursive: true, },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--bare', '--quiet', bare,],
    {
      encoding: 'utf8',
      env: gitEnvOf(sandbox,),
    },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--quiet', work,],
    {
      encoding: 'utf8',
      env: gitEnvOf(sandbox,),
    },
  );
  gitIn({
    args: ['config', 'user.email', 'test@example.invalid',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', 'user.name', 'Test',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['remote', 'add', 'origin', remoteUrl,],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', `url.${bare}.insteadOf`, remoteUrl,],
    sandbox,
    work,
  },);
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  gitIn({
    args: ['add', 'file.txt',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['commit', '--quiet', '--message', 'first', '--', 'file.txt',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['branch', '--move', 'main',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['push', '--quiet', 'origin', 'main',],
    sandbox,
    work,
  },);
  return {
    commit: gitIn({
      args: ['rev-parse', 'HEAD',],
      sandbox,
      work,
    },),
    work,
  };
}

/**
 Writes a disposable host keypair under the sandbox and answers its environment.
 */
async function gcloudHostKeyEnv({
  sandbox,
}: {
  readonly sandbox: Sandbox;
},): Promise<Readonly<Record<string, string>>> {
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
 Environment a Google Cloud CLI child needs.
 */
async function gcloudCliEnv({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<Record<string, string>> {
  return {
    ...gcloudEnv({ state, }),
    ...await gcloudHostKeyEnv({ sandbox, }),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
}

/**
 Longest one case of this suite may take; a slow machine's own work is what the
 former 20 s bound cut, and this bound is above the slowest measured case.
 */
const CASE_TIMEOUT_MS = 120_000;

/**
 The standing public NAT settings the real project's router describes.
 */
const STANDING_NAT = {
  autoNetworkTier: 'PREMIUM',
  enableEndpointIndependentMapping: false,
  endpointTypes: ['ENDPOINT_TYPE_VM',],
  name: 'mvm-probe-nat',
  natIpAllocateOption: 'AUTO_ONLY',
  sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
  type: 'PUBLIC',
} as const;

/**
 A router record holding the standing NAT in one region.
 */
function standingRouter(region = 'northamerica-northeast1',) {
  return {
    name: 'mvm-probe-router',
    nats: [STANDING_NAT,],
    network: 'default',
    region,
  };
}

/**
 Counts recorded calls whose subcommand matches one router or NAT action.
 */
async function callsOf({
  action,
  state,
}: {
  readonly action: string;
  readonly state: string;
},): Promise<readonly (readonly string[])[]> {
  return (await gcloudCalls({ state, },)).filter(function matches(call,) {
    return call.includes(action,);
  },);
}

//endregion Helpers

await describe({
  name: 'Google Cloud IAP router and NAT pair',
  concurrency: 1,
  children: [
    it({
      name: 'makes the pair in a region lacking one with the standing pair\'s settings, and a later run finds it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'us-east1-b', },
            ],
            project: 'blue-example-project',
            routerQuotaLimit: 10,
            routers: [standingRouter(),],
            zones: [
              { name: 'us-east1-b', region: 'us-east1', status: 'UP', },
            ],
          },
        },);
        const env = await gcloudCliEnv({ sandbox, state, },);
        const first = await runCli({
          args: ['create', 'dev', '--location', 'us-east1-b',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(first.exitCode,).toBe(0,);
        expect(first.stdout,).toContain(
          'created the Cloud Router mvm-iap-router-us-east1 and Cloud NAT mvm-iap-nat-us-east1 in us-east1 for mvm\'s IAP route, keeping both',
        );
        const world = await readGcloudWorld({ state, },);
        expect(world.routers,).toHaveLength(2,);
        const created = world.routers?.find(function same(router,) {
          return router.name === 'mvm-iap-router-us-east1';
        },);
        expect(created?.region,).toBe('us-east1',);
        expect(created?.network,).toBe('default',);
        const nat = created?.nats?.[0];
        expect(nat?.name,).toBe('mvm-iap-nat-us-east1',);
        expect(nat?.type,).toBe(STANDING_NAT.type,);
        expect(nat?.natIpAllocateOption,).toBe(STANDING_NAT.natIpAllocateOption,);
        expect(nat?.sourceSubnetworkIpRangesToNat,).toBe(STANDING_NAT.sourceSubnetworkIpRangesToNat,);
        expect(nat?.autoNetworkTier,).toBe(STANDING_NAT.autoNetworkTier,);
        expect(nat?.endpointTypes,).toEqual(STANDING_NAT.endpointTypes,);
        const second = await runCli({
          args: ['create', 'dev2', '--location', 'us-east1-b',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(second.exitCode,).toBe(0,);
        expect(second.stdout,).not.toContain('created the Cloud Router mvm-iap-router-us-east1',);
        const calls = await gcloudCalls({ state, },);
        expect(calls.filter(function routerCreates(call,) {
          return (call[1] === 'routers') && (call[2] === 'create');
        },),).toHaveLength(1,);
        expect(calls.filter(function natCreates(call,) {
          return (call[1] === 'routers') && (call[2] === 'nats') && (call[3] === 'create');
        },),).toHaveLength(1,);
        expect((await readGcloudWorld({ state, },)).routers,).toHaveLength(2,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'ends well when another caller created the router and NAT at the same moment',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'us-east1-b', },
            ],
            natCreateAlreadyExists: true,
            project: 'blue-example-project',
            routerCreateAlreadyExists: true,
            routerQuotaLimit: 10,
            routers: [],
            zones: [
              { name: 'us-east1-b', region: 'us-east1', status: 'UP', },
            ],
          },
        },);
        const result = await runCli({
          args: ['create', 'dev', '--location', 'us-east1-b',],
          backendWords: ['--backend', 'gcloud',],
          env: await gcloudCliEnv({ sandbox, state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const world = await readGcloudWorld({ state, },);
        expect(world.routers,).toHaveLength(1,);
        expect(world.routers?.[0]?.name,).toBe('mvm-iap-router-us-east1',);
        expect(world.routers?.[0]?.nats?.[0]?.name,).toBe('mvm-iap-nat-us-east1',);
        expect(world.instances,).toHaveLength(1,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'takes the cheapest option in a region with a NAT when the router quota is full and names the region left out',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'us-central1-a', },
            ],
            project: 'blue-example-project',
            routerQuotaLimit: 1,
            routers: [{
              name: 'mvm-iap-router-us-central1',
              nats: [{
                ...STANDING_NAT,
                name: 'mvm-iap-nat-us-central1',
              },],
              network: 'default',
              region: 'us-central1',
            },],
            zones: [
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
            ],
          },
        },);
        const result = await runCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a,us-central1-a',],
          backendWords: ['--backend', 'gcloud',],
          env: await gcloudCliEnv({ sandbox, state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('leaving out northamerica-northeast1',);
        expect(result.stdout,).toContain('Cloud Router quota is full',);
        expect(result.stdout,).toContain('ask Google for a higher quota',);
        expect(result.stdout,).toContain('cheapest option in a region that already has a Cloud NAT',);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances?.[0]?.zone,).toBe('us-central1-a',);
        expect(world.routers,).toHaveLength(1,);
        expect(await callsOf({ action: 'routers', state, }).then(function creates(calls,) {
          return calls.filter(function isCreate(call,) {
            return call.includes('create',);
          },);
        },),).toEqual([],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'takes a slightly dearer option in a region whose NAT pair stands instead of creating a new pair',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'c3-highcpu-4', zone: 'us-central1-a', },
              { guestCpus: 4, memoryMb: 16_384, name: 'e2-standard-4', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            routerQuotaLimit: 10,
            routers: [standingRouter('northamerica-northeast1',),],
            zones: [
              { name: 'us-central1-a', region: 'us-central1', status: 'UP', },
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runCli({
          args: ['create', 'dev', '--location', 'us-central1-a,northamerica-northeast1-a',],
          backendWords: ['--backend', 'gcloud',],
          env: await gcloudCliEnv({ sandbox, state, },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances?.[0]?.zone,).toBe('northamerica-northeast1-a',);
        expect(world.instances?.[0]?.machineType,).toBe('e2-standard-4',);
        expect(world.routers,).toHaveLength(1,);
        expect(await callsOf({ action: 'routers', state, }).then(function creates(calls,) {
          return calls.filter(function isCreate(call,) {
            return call.includes('create',);
          },);
        },),).toEqual([],);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'run-commit makes the pair before its machine and runs the command over it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'us-east1-b', },
            ],
            project: 'blue-example-project',
            routerQuotaLimit: 10,
            routers: [standingRouter(),],
            sshStdout: 'guest says hi\n',
            zones: [
              { name: 'us-east1-b', region: 'us-east1', status: 'UP', },
            ],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'true',],
          backendWords: ['--backend', 'gcloud',],
          env: await gcloudCliEnv({ sandbox, state, },),
          sandbox,
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('guest says hi',);
        const world = await readGcloudWorld({ state, },);
        expect(world.routers?.some(function hasPair(router,) {
          return (router.name === 'mvm-iap-router-us-east1')
            && (router.nats?.[0]?.name === 'mvm-iap-nat-us-east1');
        },),).toBe(true,);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toHaveLength(1,);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'keeps no template disk when the guest failed before its command started',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await gitFixture({ sandbox, },);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: [
              { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
            ],
            project: 'blue-example-project',
            routers: [standingRouter(),],
            sshExitCode: 125,
            zones: [
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
            ],
          },
        },);
        const result = await runCli({
          args: ['run-commit', '--', 'true',],
          backendWords: ['--backend', 'gcloud',],
          env: await gcloudCliEnv({ sandbox, state, },),
          sandbox,
          cwd: fixture.work,
        },);
        expect(result.exitCode,).toBe(125,);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        const script = runCommitScriptOf({
          source: {
            commit: fixture.commit,
            remoteUrl: 'https://example.invalid/owner/repo.git',
          },
          words: ['true',],
        },);
        expect(script,).toContain('command_started=0',);
        expect(script,).toContain('command_started=1',);
        expect(script,).toContain('exit 125',);
      },
      timeout: CASE_TIMEOUT_MS,
    },),
    it({
      name: 'leftovers names kept pairs apart from leftovers and remove-network removes one pair',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            instances: [],
            project: 'blue-example-project',
            routers: [
              standingRouter(),
              {
                name: 'mvm-iap-router-us-east1',
                nats: [{
                  ...STANDING_NAT,
                  name: 'mvm-iap-nat-us-east1',
                },],
                network: 'default',
                region: 'us-east1',
              },
            ],
            zones: [
              { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
              { name: 'us-east1-b', region: 'us-east1', status: 'UP', },
            ],
          },
        },);
        const env = await gcloudCliEnv({ sandbox, state, },);
        const listed = await runCli({
          args: ['leftovers',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain('kept on purpose: Cloud Router mvm-probe-router in northamerica-northeast1 with Cloud NAT mvm-probe-nat');
        expect(listed.stdout,).toContain('remove it with `mvm --backend gcloud remove-network mvm-probe-router`');
        expect(listed.stdout,).toContain('kept on purpose: Cloud Router mvm-iap-router-us-east1 in us-east1 with Cloud NAT mvm-iap-nat-us-east1');
        const removed = await runCli({
          args: ['remove-network', 'mvm-probe-router',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(removed.exitCode,).toBe(0,);
        expect(removed.stdout,).toContain('removed the kept Cloud Router mvm-probe-router and Cloud NAT mvm-probe-nat in northamerica-northeast1');
        const after = await readGcloudWorld({ state, },);
        expect(after.routers?.map(function nameOf(router,) {
          return router.name;
        },),).toEqual(['mvm-iap-router-us-east1',],);
        const again = await runCli({
          args: ['remove-network', 'mvm-probe-router',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(again.exitCode,).not.toBe(0,);
        expect(again.stderr,).toContain('no kept Cloud Router named mvm-probe-router');
        const foreign = await runCli({
          args: ['remove-network', 'not-an-mvm-router',],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
        },);
        expect(foreign.exitCode,).not.toBe(0,);
        expect(foreign.stderr,).toContain('names start mvm-');
      },
      timeout: CASE_TIMEOUT_MS,
    },),
  ],
},);
