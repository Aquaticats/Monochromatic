/**
 How `mvm --backend aws` makes, reaches, lists and destroys a machine, and what
 it leaves when a create ends halfway, shown against
 `fixture.aws-cli-stand-in.ts` and `fixture.aws-ssh-stand-in.ts`: no account is
 asked anything and no machine is made.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  amazonCodeOf,
  AwsSignInError,
  durationSeconds,
  kindOfAwsCreateFailure,
  nextFleetTurn,
  offersAfterRefusal,
  refusalKindOfCode,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  MVM_UNDER_TEST,
  runCli,
  type CliResult,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import {
  it,
  LAST_RESORT_MS,
  PLUGIN_END_MS,
} from '../../fixture.test-limits.ts';
import {
  filesIn,
  STAND_IN_ACCOUNT,
  standInMachines,
} from './fixture.aws-machines-stand-in.ts';
import {
  awsCalls,
  awsEnv,
  prepareAwsWorld,
  type AwsWorld,
  type MachineWorld,
  type WorldRegion,
} from './fixture.aws-world.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region World

/**
 A region where the account may run 32 processors of either market.

 @param spotUsd - hourly spot price of the four-processor type

 @returns the region
 */
function region(spotUsd: string,): WorldRegion {
  return {
    onDemand: { 'm7i.2xlarge': '0.4032000000', 'm7i.xlarge': '0.2016000000', },
    quotas: { 'L-1216C47A': 32, 'L-34B43A08': 32, },
    spot: [
      { type: 'm7i.xlarge', usd: spotUsd, zone: 'us-east-1a', },
      { type: 'm7i.2xlarge', usd: '0.1600', zone: 'us-east-1a', },
    ],
    types: [
      { memoryMiB: 16_384, name: 'm7i.xlarge', vcpus: 4, },
      { memoryMiB: 32_768, name: 'm7i.2xlarge', vcpus: 8, },
    ],
  };
}

/**
 Two regions, the European one cheaper.

 @param machines - what goes on with machines

 @returns the world
 */
function worldOf(machines: MachineWorld = {},): AwsWorld {
  return {
    machines,
    regions: {
      'eu-west-1': region('0.0700',),
      'us-east-1': region('0.0800',),
    },
  };
}

//endregion World

//region Case

/**
 Words of a create in one region.
 */
const CREATE: readonly string[] = [
  'create',
  'dev',
  '--location',
  'us-east-1',
];

/**
 One case's sandbox and stand-ins.

 @param world - scenario

 @returns the case
 */
async function machineCase(world: AwsWorld,) {
  /**
   Disposable home and programs.
   */
  const sandbox: Sandbox = await createSandbox({},);
  /**
   The stand-in's state folder.
   */
  const state = await prepareAwsWorld({
    sandbox,
    world,
  },);
  /**
   mvm's folder for this backend, with a key already there: the sandbox's PATH
   holds no ssh-keygen.
   */
  const data = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'aws',
  );
  await mkdir(
    data,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        data,
        'id_ed25519',
      ),
      'a stand-in private key',
    ),
    writeFile(
      join(
        data,
        'id_ed25519.pub',
      ),
      'ssh-ed25519 AAAAstandin mvm\n',
    ),
  ],);
  /**
   The ssh stand-in, as one program or the other.

   @param tool - which

   @returns the command words
   */
  function sshStandIn(tool: string,): string {
    return JSON.stringify([
      STAND_IN_RUNTIME,
      join(
        import.meta.dirname,
        'fixture.aws-ssh-stand-in.ts',
      ),
      tool,
    ],);
  }
  /**
   What every call of `mvm` in this case gets.
   */
  const env: Readonly<Record<string, string>> = {
    ...awsEnv({ state, },),
    MVM_AWS_RETRY_MS: '10',
    MVM_AWS_SCP_COMMAND: sshStandIn('scp',),
    MVM_AWS_SESSION_PLUGIN: JSON.stringify([
      process.execPath,
      '--eval',
      '0',
    ],),
    MVM_AWS_SSH_COMMAND: sshStandIn('ssh',),
  };
  return {
    env,
    sandbox,
    state,
    data,
    async mvm(
      args: readonly string[],
      more: Readonly<Record<string, string>> = {},
    ): Promise<CliResult> {
      return await runCli({
        args,
        backendWords: ['--backend', 'aws',],
        env: {
          ...env,
          ...more,
        },
        sandbox,
      },);
    },
    async rewrite(changed: AwsWorld,): Promise<void> {
      await prepareAwsWorld({
        sandbox,
        world: changed,
      },);
    },
    async calls(): Promise<readonly (readonly string[])[]> {
      return await awsCalls({ state, },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await releaseStandIns(state,);
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 Both streams as one text.

 @param result - a run of mvm

 @returns the text
 */
function said(result: CliResult,): string {
  return `${result.stdout}\n${result.stderr}`;
}

/**
 Service and operation of each call.

 @param calls - recorded calls

 @returns the words
 */
function operations(calls: readonly (readonly string[])[],): readonly string[] {
  return calls.map(function words(call,) {
    return `${call[0] ?? ''} ${call[1] ?? ''}`;
  },);
}

/**
 The word after an option in the first call of an operation.

 @param calls - recorded calls

 @param operation - service and operation

 @param option - option

 @returns the word, or empty text
 */
function wordOf({
  calls,
  operation,
  option,
}: {
  readonly calls: readonly (readonly string[])[];
  readonly operation: string;
  readonly option: string;
},): string {
  /**
   The first such call.
   */
  const call = calls.find(function isOf(candidate,) {
    return `${candidate[0] ?? ''} ${candidate[1] ?? ''}` === operation;
  },) ?? [];
  return call[call.indexOf(option,) + 1] ?? '';
}

/**
 What stands in the stand-in's account for the machines: their states, the
 launch templates and the schedules of a region.

 @param state - state folder

 @returns the three
 */
async function standing(state: string,) {
  return {
    machines: (await standInMachines(state,)).map(function stateOf(machine,) {
      return machine.state;
    },),
    schedules: await filesIn(join(
      state,
      'schedules',
      'us-east-1',
    ),),
    templates: await filesIn(join(
      state,
      'templates',
      'us-east-1',
    ),),
  };
}

/**
 Waits until something is so.

 @param what - what is waited for, for the failure

 @param so - whether it is
 */
async function until({
  so,
  what,
}: {
  readonly so: () => Promise<boolean>;
  readonly what: string;
},): Promise<void> {
  /**
   Moment after which it never came.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    if (await so())
      return;
    // oxlint-disable-next-line no-await-in-loop -- the pause between looks
    await delay(20,);
  }
  throw new Error(`never came: ${what}`,);
}

/**
 Waits until a number is written into a file.

 @param file - file holding the number

 @returns the number
 */
async function numberIn(file: string,): Promise<number> {
  await until({
    so: async function written() {
      try {
        /**
         Text of the file.
         */
        const text = await readFile(
          file,
          'utf8',
        );
        return text.trim() !== '';
      }
      catch (error: unknown) {
        if (!(Error.isError(error,) && ('code' in error)
          && (error.code === 'ENOENT')))
          throw error;
        return false;
      }
    },
    what: `${file} to hold a process number`,
  },);
  /**
   Text of the file.
   */
  const text = await readFile(
    file,
    'utf8',
  );
  return Number(text.trim(),);
}

/**
 Whether a process still runs.

 @param pid - process number

 @returns whether signal zero reaches it
 */
function processRuns(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'ESRCH')))
      throw error;
    return false;
  }
}

/**
 Waits until a process is gone, and kills it when it is not.

 @param pid - process number
 */
async function expectGone(pid: number,): Promise<void> {
  /**
   Moment after which the process counts as left behind.
   */
  const deadline = Date.now() + PLUGIN_END_MS;
  while (Date.now() < deadline) {
    if (!processRuns(pid,))
      return;
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    await delay(20,);
  }
  if (processRuns(pid,)) {
    try {
      process.kill(
        pid,
        'SIGKILL',
      );
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ESRCH')))
        throw error;
    }
  }
  throw new Error(`process ${String(pid,)} still runs after ${String(PLUGIN_END_MS,)}ms`,);
}

/**
 Starts an exec that runs long enough to be signalled, together with its end.

 @param made - the case

 @returns the running process and a promise of its end
 */
async function runningExec(made: Awaited<ReturnType<typeof machineCase>>,) {
  /**
   Running exec.
   */
  const running = spawn(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      '--backend',
      'aws',
      'exec',
      'dev',
      '--',
      'sleep 600',
    ],
    {
      env: {
        ...made.env,
        HOME: made.sandbox.home,
        PATH: made.sandbox.bin,
        XDG_CACHE_HOME: join(
          made.sandbox.home,
          '.cache',
        ),
      },
    },
  );
  /**
   How it ended, however that was.
   */
  const ended = (async function outcome(): Promise<void> {
    try {
      await running;
    }
    catch (error: unknown) {
      if (!(error instanceof SubprocessError))
        throw error;
    }
  })();
  return {
    child: await running.nodeChildProcess,
    ended,
  };
}

/**
 Starts a create, waits until the stand-in keeps the answer of one operation
 back after it acted, sends a signal and lets the answer go.

 @param made - the case

 @param signal - signal sent

 @param ready - whether the operation has acted

 @returns what mvm said
 */
async function signalledCreate({
  made,
  ready,
  signal,
}: {
  readonly made: Awaited<ReturnType<typeof machineCase>>;
  readonly ready: () => Promise<boolean>;
  readonly signal: NodeJS.Signals;
},): Promise<string> {
  /**
   The running create.
   */
  const running = spawn(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      '--backend',
      'aws',
      ...CREATE,
    ],
    {
      env: {
        ...made.env,
        HOME: made.sandbox
          .home,
        PATH: made.sandbox
          .bin,
        XDG_CACHE_HOME: join(
          made.sandbox
            .home,
          '.cache',
        ),
      },
    },
  );
  /**
   How it ended.
   */
  const ended = (async function outcome(): Promise<string> {
    try {
      return (await running).stderr;
    }
    catch (error: unknown) {
      if (!(error instanceof SubprocessError))
        throw error;
      return error.stderr;
    }
  })();
  await until({
    so: ready,
    what: 'the operation whose answer is kept back',
  },);
  /**
   The process of the create.
   */
  const child = await running.nodeChildProcess;
  child.kill(signal,);
  await releaseStandIns(made.state,);
  return await ended;
}

//endregion Case

await describe({
  name: 'mvm --backend aws, a machine',
  // Each case runs `mvm`, which starts stand-ins of `aws` and `ssh` several at a time, each a process of its own.
  concurrency: 4,
  children: [
    //region Making

    it({
      name: 'makes the cheapest offer with both ends set, and leaves no launch template',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(0,);
        expect(said(result,),).toContain('made mvm-dev as m7i.xlarge spot in us-east-1a (4 vCPUs, 16 GiB), 0.08 USD per hour',);
        const calls = await made.calls();
        const data = JSON.parse(wordOf({ calls, operation: 'ec2 create-launch-template', option: '--launch-template-data', },),) as {
          readonly InstanceInitiatedShutdownBehavior: string;
          readonly ImageId: string;
          readonly UserData: string;
          readonly NetworkInterfaces: readonly { readonly AssociatePublicIpAddress: boolean; }[];
          readonly TagSpecifications: readonly { readonly Tags: readonly { readonly Key: string; readonly Value: string; }[]; }[];
        };
        expect(data.InstanceInitiatedShutdownBehavior,).toBe('terminate',);
        expect(data.ImageId,).toBe('ami-newest',);
        expect(data.NetworkInterfaces[0]?.AssociatePublicIpAddress,).toBe(true,);
        const userData = Buffer.from(data.UserData, 'base64',).toString('utf8',);
        expect(userData,).toContain('OnBootSec=86400',);
        expect(userData,).toContain('ssh-ed25519 AAAAstandin mvm',);
        expect(userData,).toContain('systemctl poweroff',);
        const tags = Object.fromEntries((data.TagSpecifications[0]?.Tags ?? []).map(function entry(tag,) {
          return [tag.Key, tag.Value,] as const;
        },),);
        expect(tags.mvm,).toBe('true',);
        expect(tags.Name,).toBe('mvm-dev',);
        const endsAt = tags['mvm-ends-at'] ?? '';
        expect(wordOf({ calls, operation: 'scheduler create-schedule', option: '--schedule-expression', },),).toBe(`at(${endsAt.slice(0, 'YYYY-MM-DDTHH:MM:SS'.length,)})`,);
        expect(await standing(made.state,),).toEqual({
          machines: ['running',],
          schedules: ['mvm-dev-00000001',],
          templates: [],
        },);
        const boundary = JSON.parse(await readFile(join(made.state, 'roles', 'mvm-scheduler',), 'utf8',),) as { readonly boundary: string; };
        expect(boundary.boundary.endsWith(':policy/mvm-role-boundary',),).toBe(true,);
        expect(await readFile(join(made.data, 'machines', 'dev.json',), 'utf8',),).not.toContain(STAND_IN_ACCOUNT,);
        expect(said(result,),).not.toContain(STAND_IN_ACCOUNT,);
      },
    },),
    it({
      name: 'finds the roles, the network and the rules again for the next machine, and ends it at the asked time',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const second = await made.mvm(['create', 'other', '--location', 'us-east-1', '--delete-after', '90m',],);
        expect(second.exitCode,).toBe(0,);
        const calls = await made.calls();
        const names = operations(calls,);
        expect(names.filter(function isCreate(name,) {
          return name === 'iam create-role';
        },).length,).toBe(2,);
        expect(names.filter(function isCreateGroup(name,) {
          return name === 'ec2 create-security-group';
        },).length,).toBe(1,);
        const userData = calls.filter(function isTemplate(call,) {
          return call[1] === 'create-launch-template';
        },)
          .map(function userDataOf(call,) {
            const data = JSON.parse(call[call.indexOf('--launch-template-data',) + 1] ?? '',) as { readonly UserData: string; };
            return Buffer.from(data.UserData, 'base64',).toString('utf8',);
          },);
        expect(userData.some(function ninetyMinutes(text,) {
          return text.includes('OnBootSec=5400',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'takes the next offer in the order of price when one region is full',
      fn: async () => {
        await using made = await machineCase(worldOf({ fleet: { 'eu-west-1 spot': 'InsufficientInstanceCapacity', }, },),);
        const result = await made.mvm(['create', 'dev',],);
        expect(result.exitCode,).toBe(0,);
        const fleets = (await made.calls()).filter(function isFleet(call,) {
          return call[1] === 'create-fleet';
        },)
          .map(function regionAndMarket(call,) {
            const capacity = JSON.parse(call[call.indexOf('--target-capacity-specification',) + 1] ?? '',) as { readonly DefaultTargetCapacityType: string; };
            return `${call[call.indexOf('--region',) + 1] ?? ''} ${capacity.DefaultTargetCapacityType}`;
          },);
        expect(fleets,).toEqual(['eu-west-1 spot', 'us-east-1 spot',],);
        expect((await standInMachines(made.state,)).map(function regionOf(machine,) {
          return machine.region;
        },),).toEqual(['us-east-1',],);
        expect(
          await filesIn(join(made.state, 'templates', 'eu-west-1',),),
        ).toEqual([],);
      },
    },),
    it({
      name: 'ends as full when every offer is refused, and leaves nothing',
      fn: async () => {
        await using made = await machineCase(worldOf({
          fleet: {
            'us-east-1 on-demand': 'VcpuLimitExceeded',
            'us-east-1 spot': 'InsufficientInstanceCapacity',
          },
        },),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('no offer could be had',);
        expect(result.stderr,).toContain('InsufficientInstanceCapacity',);
        expect(result.stderr,).toContain('VcpuLimitExceeded',);
        expect(await standing(made.state,),).toEqual({ machines: [], schedules: [], templates: [], },);
        expect(
          await filesIn(join(made.data, 'machines',),),
        ).toEqual([],);
      },
    },),
    it({
      name: 'refuses a name a standing machine holds',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const again = await made.mvm(CREATE,);
        expect(again.exitCode,).toBe(1,);
        expect(again.stderr,).toContain('a machine named dev already stands in us-east-1',);
        expect((await standing(made.state,)).machines,).toEqual(['running',],);
      },
    },),
    it({
      name: 'refuses a name whose record this computer lost, from what the region lists',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await rm(join(made.data, 'machines', 'dev.json',),);
        const again = await made.mvm(CREATE,);
        expect(again.exitCode,).toBe(1,);
        expect(again.stderr,).toContain('a machine named dev already stands in us-east-1',);
        expect((await standing(made.state,)).machines,).toEqual(['running',],);
      },
    },),
    it({
      name: 'refuses a name standing in another region than it would rent in',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const elsewhere = await made.mvm(['create', 'dev', '--location', 'eu-west-1',],);
        expect(elsewhere.exitCode,).toBe(1,);
        expect(elsewhere.stderr,).toContain('a machine named dev already stands in us-east-1',);
        expect((await standInMachines(made.state,)).length,).toBe(1,);
      },
    },),
    it({
      name: 'refuses a name another create is making',
      fn: async () => {
        await using made = await machineCase(worldOf({ held: 'ec2 create-fleet', },),);
        const first = made.mvm(CREATE,);
        await until({
          so: async function machineMade() {
            return (await standInMachines(made.state,)).length === 1;
          },
          what: 'the first create\'s machine',
        },);
        const second = await made.mvm(CREATE,);
        await releaseStandIns(made.state,);
        expect(second.exitCode,).toBe(1,);
        expect(second.stderr,).toContain('is making a machine named dev',);
        expect((await first).exitCode,).toBe(0,);
        expect((await standInMachines(made.state,)).length,).toBe(1,);
      },
    },),
    it({
      name: 'leaves a create still at work out of leftovers, before it has a machine',
      fn: async () => {
        await using made = await machineCase(worldOf({ held: 'ec2 create-launch-template', },),);
        const first = made.mvm(CREATE,);
        await until({
          so: async function templateMade() {
            return (await standing(made.state,)).templates.length === 1;
          },
          what: 'the first create\'s launch template',
        },);
        const leftovers = await made.mvm(['leftovers',],);
        await releaseStandIns(made.state,);
        // Neither its record, which names no machine yet, nor the template it is about to ask with is left over.
        expect(leftovers.stdout,).not.toContain('record of mvm-dev',);
        expect(leftovers.stdout,).not.toContain('launch template mvm-dev-',);
        expect(leftovers.stdout,).toContain('security group mvm-no-inbound',);
        expect((await first).exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'waits and asks again while Amazon does not know the new role yet',
      fn: async () => {
        await using made = await machineCase(worldOf({ profileUnknownTimes: 2, },),);
        const started = Date.now();
        const result = await made.mvm(CREATE, { MVM_AWS_RETRY_MS: '1000', },);
        const elapsed = Date.now() - started;
        expect(result.exitCode,).toBe(0,);
        expect(operations(await made.calls(),).filter(function isFleet(name,) {
          return name === 'ec2 create-fleet';
        },).length,).toBe(3,);
        // Two pauses before the fleet and one before the first try to reach the machine.
        expect(elapsed,).toBeGreaterThanOrEqual(3_000,);
      },
    },),
    it({
      name: 'says how to make the boundary policy when the account has none',
      fn: async () => {
        await using made = await machineCase(worldOf({ noBoundary: true, },),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('permissions/mvm-role-boundary.json',);
        expect((await standing(made.state,)).machines,).toEqual([],);
      },
    },),
    it({
      name: 'refuses before anything is asked when the Session Manager plugin is missing',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        const result = await made.mvm(CREATE, { MVM_AWS_SESSION_PLUGIN: JSON.stringify(['/nonexistent/session-manager-plugin',],), },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('aws-session-manager-plugin',);
        expect(await made.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'stops as signed out when the sign-in has ended, keeping no record',
      fn: async () => {
        await using made = await machineCase({
          ...worldOf(),
          signIn: { message: 'Error when retrieving token from sso: Token has expired and refresh failed', status: 255, },
        },);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('the AWS sign-in has ended: type `aws sso login',);
        expect(
          await filesIn(join(made.data, 'machines',),),
        ).toEqual([],);
      },
    },),

    it({
      name: 'refuses a job that needs KVM when no type of the request offers it, before renting',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        const result = await made.mvm(['create', 'dev', '--location', 'us-east-1', '--needs-vm', 'kvm',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('nested virtualization is supported only on c8i, m8i and r8i types and their flex variants',);
        expect(await standing(made.state,),).toEqual({ machines: [], schedules: [], templates: [], },);
        const named = await made.mvm(['create', 'dev', '--location', 'us-east-1', '--needs-vm', 'kvm', '--server-type', 'm7i.xlarge',],);
        expect(named.exitCode,).toBe(1,);
        expect(named.stderr,).toContain('the instance type "m7i.xlarge" and KVM',);
        expect(await standing(made.state,),).toEqual({ machines: [], schedules: [], templates: [], },);
      },
    },),
    it({
      name: 'takes a type that offers KVM when the job needs it, with nested virtualization enabled',
      fn: async () => {
        const kvmWorld: AwsWorld = {
          regions: {
            'us-east-1': {
              onDemand: { 'c8i.xlarge': '0.4032000000', 'm7i.xlarge': '0.2016000000', },
              quotas: { 'L-1216C47A': 32, 'L-34B43A08': 32, },
              spot: [
                { type: 'm7i.xlarge', usd: '0.0700', zone: 'us-east-1a', },
                { type: 'c8i.xlarge', usd: '0.0900', zone: 'us-east-1a', },
              ],
              types: [
                { memoryMiB: 16_384, name: 'c8i.xlarge', vcpus: 4, },
                { memoryMiB: 16_384, name: 'm7i.xlarge', vcpus: 4, },
              ],
            },
          },
        };
        await using made = await machineCase(kvmWorld,);
        const result = await made.mvm(['create', 'dev', '--location', 'us-east-1', '--needs-vm', 'kvm',],);
        expect(result.exitCode,).toBe(0,);
        expect(said(result,),).toContain('made mvm-dev as c8i.xlarge spot',);
        const calls = await made.calls();
        const data = JSON.parse(wordOf({ calls, operation: 'ec2 create-launch-template', option: '--launch-template-data', },),) as {
          readonly CpuOptions?: { readonly NestedVirtualization?: string; };
          readonly UserData: string;
        };
        expect(data.CpuOptions,).toEqual({ NestedVirtualization: 'enabled', },);
        expect(Buffer.from(data.UserData, 'base64',).toString('utf8',),).toContain('KERNEL=="kvm", MODE="0666"',);
        expect(calls.filter(function isFleet(call,) {
          return call[1] === 'create-fleet';
        },).join(' ',),).not.toContain('m7i.xlarge',);
      },
    },),

    //endregion Making

    //region A create that ends halfway

    ...[
      {
        machines: { fails: { 'ec2 create-launch-template': { message: 'An error occurred (UnauthorizedOperation) when calling the CreateLaunchTemplate operation: no', }, }, },
        name: 'the launch template is refused',
        states: [],
        words: 'UnauthorizedOperation',
      },
      {
        machines: { loses: 'ec2 create-fleet', },
        name: 'the answer is lost after the machine was made',
        states: ['terminated',],
        words: 'ec2 create-fleet',
      },
      {
        machines: { fails: { 'scheduler create-schedule': { message: 'An error occurred (AccessDeniedException) when calling the CreateSchedule operation: no', }, }, },
        name: 'the end cannot be set at the scheduler',
        states: ['terminated',],
        words: 'the machine was ended',
      },
      {
        machines: { guest: 'never-answers' as const, },
        name: 'the machine never answers',
        states: ['terminated',],
        words: 'did not answer over Session Manager',
      },
      {
        machines: { guest: 'no-end-timer' as const, },
        name: 'the end timer does not run in the machine',
        states: ['terminated',],
        words: 'the timer that ends the machine from inside does not run',
      },
    ].map(function halfDone({
      machines,
      name,
      states,
      words,
    },) {
      return it({
        name: `leaves no machine standing when ${name}`,
        fn: async () => {
          await using made = await machineCase(worldOf(machines,),);
          const result = await made.mvm(CREATE, { MVM_AWS_REACH_DEADLINE_MS: '2000', },);
          expect(result.exitCode,).toBe(1,);
          expect(result.stderr,).toContain(words,);
          expect(await standing(made.state,),).toEqual({ machines: states, schedules: [], templates: [], },);
          expect(
            await filesIn(join(made.data, 'machines',),),
          ).toEqual([],);
        },
      },);
    },),
    it({
      name: 'says the machine may still stand when Amazon does not confirm its end, and destroy ends it later',
      fn: async () => {
        const failing = worldOf({ guest: 'no-end-timer', neverTerminates: true, },);
        await using made = await machineCase(failing,);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('a machine named mvm-dev may still stand at AWS and bill',);
        expect(result.stderr,).toContain('mvm --backend aws destroy dev',);
        expect(
          await filesIn(join(made.data, 'machines',),),
        ).toEqual(['dev.json',],);
        await made.rewrite(worldOf(),);
        const destroyed = await made.mvm(['destroy', 'dev',],);
        expect(destroyed.exitCode,).toBe(0,);
        expect(await standing(made.state,),).toEqual({ machines: ['terminated',], schedules: [], templates: [], },);
        expect(
          await filesIn(join(made.data, 'machines',),),
        ).toEqual([],);
      },
    },),
    it({
      name: 'lists a launch template that would not go as a leftover',
      fn: async () => {
        await using made = await machineCase(worldOf({ fails: { 'ec2 delete-launch-template': { message: 'An error occurred (InternalError) when calling the DeleteLaunchTemplate operation: no', }, }, },),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(0,);
        const leftovers = await made.mvm(['leftovers',],);
        expect(leftovers.stdout,).toContain('launch template mvm-dev-',);
        expect(leftovers.stdout,).toContain('mvm --backend aws destroy dev',);
      },
    },),
    it({
      name: 'ends the machine when a signal arrives while Amazon makes it',
      fn: async () => {
        await using made = await machineCase(worldOf({ held: 'ec2 create-fleet', },),);
        const stderr = await signalledCreate({
          made,
          ready: async function machineMade() {
            return (await standInMachines(made.state,)).length === 1;
          },
          signal: 'SIGTERM',
        },);
        expect(stderr,).toContain('SIGTERM',);
        expect(await standing(made.state,),).toEqual({ machines: ['terminated',], schedules: [], templates: [], },);
      },
    },),
    it({
      name: 'leaves a killed create\'s machine listed, and destroy ends it with its schedule and template',
      fn: async () => {
        await using made = await machineCase(worldOf({ held: 'scheduler create-schedule', },),);
        await signalledCreate({
          made,
          ready: async function scheduleMade() {
            return (await standing(made.state,)).schedules.length === 1;
          },
          signal: 'SIGKILL',
        },);
        await made.rewrite(worldOf(),);
        const listed = await made.mvm(['list',],);
        expect(listed.stdout,).toContain('dev',);
        const destroyed = await made.mvm(['destroy', 'dev',],);
        expect(destroyed.exitCode,).toBe(0,);
        expect(await standing(made.state,),).toEqual({ machines: ['terminated',], schedules: [], templates: [], },);
      },
    },),

    //endregion A create that ends halfway

    //region Reaching

    it({
      name: 'gives the command\'s exit status and both streams, over the proxy command ssh runs with sh',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const result = await made.mvm(['exec', 'dev', '--', 'echo out; echo err >&2; exit 7',],);
        expect(result.exitCode,).toBe(7,);
        expect(result.stdout,).toContain('out',);
        expect(result.stderr,).toContain('err',);
        const last = (await readFile(join(made.state, 'ssh-calls.jsonl',), 'utf8',)).trim().split('\n',).at(-1,) ?? '';
        const call = JSON.parse(last,) as { readonly argv: readonly string[]; readonly shell: string; };
        expect(call.shell,).toBe('/bin/sh',);
        expect(call.argv,).toContain('ServerAliveInterval=30',);
      },
    },),
    it({
      name: 'hands the profile to the proxy command as it is, whatever it holds',
      fn: async () => {
        const profile = 'a \'b" ;echo %h $(x)';
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE, { MVM_AWS_PROFILE: profile, },);
        const session = (await made.calls()).find(function isSession(call,) {
          return call[1] === 'start-session';
        },) ?? [];
        expect(session[session.indexOf('--profile',) + 1],).toBe(profile,);
        expect(session[session.indexOf('--target',) + 1],).toBe('i-00000000000000001',);
        expect(session,).toContain('portNumber=22',);
      },
    },),
    it({
      name: 'ends the plugin that never ends by itself when ssh ends normally',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ pluginNeverEnds: true, },),);
        const result = await made.mvm(['exec', 'dev', '--', 'echo out; exit 3',],);
        expect(result.exitCode,).toBe(3,);
        expect(result.stdout,).toContain('out',);
        await expectGone(
          await numberIn(join(made.state, 'plugin.pid',),),
        );
      },
    },),
    it({
      name: 'ends the plugin that never ends by itself when ssh gets SIGINT',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ pluginNeverEnds: true, },),);
        const running = await runningExec(made,);
        const plugin = await numberIn(join(made.state, 'plugin.pid',),);
        const ssh = await numberIn(join(made.state, 'ssh.pid',),);
        expect(processRuns(plugin),).toBe(true,);
        process.kill(ssh, 'SIGINT',);
        await running.ended;
        await expectGone(plugin,);
      },
    },),
    it({
      name: 'ends the plugin that never ends by itself when ssh gets SIGKILL',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ pluginNeverEnds: true, },),);
        const running = await runningExec(made,);
        const plugin = await numberIn(join(made.state, 'plugin.pid',),);
        const ssh = await numberIn(join(made.state, 'ssh.pid',),);
        expect(processRuns(plugin),).toBe(true,);
        process.kill(ssh, 'SIGKILL',);
        await running.ended;
        await expectGone(plugin,);
      },
    },),
    it({
      name: 'ends the plugin that never ends by itself when mvm gets SIGKILL',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ pluginNeverEnds: true, },),);
        const running = await runningExec(made,);
        const plugin = await numberIn(join(made.state, 'plugin.pid',),);
        expect(processRuns(plugin),).toBe(true,);
        running.child.kill('SIGKILL',);
        await running.ended;
        await expectGone(plugin,);
      },
    },),
    it({
      name: 'ends the plugin that never ends by itself when mvm gets SIGINT',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ pluginNeverEnds: true, },),);
        const running = await runningExec(made,);
        const plugin = await numberIn(join(made.state, 'plugin.pid',),);
        expect(processRuns(plugin),).toBe(true,);
        running.child.kill('SIGINT',);
        await running.ended;
        await expectGone(plugin,);
      },
    },),
    it({
      name: 'carries a binary file into the machine and back',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const bytes = Buffer.from(Array.from({ length: 256, }, function byte(_unused, index,) {
          return index;
        },),);
        const source = join(made.sandbox.home, 'source',);
        const back = join(made.sandbox.home, 'back',);
        await writeFile(source, bytes,);
        const pushed = await made.mvm(['push', 'dev', source, '/home/ubuntu/blob',],);
        expect(pushed.exitCode,).toBe(0,);
        const pulled = await made.mvm(['pull', 'dev', '/home/ubuntu/blob', back,],);
        expect(pulled.exitCode,).toBe(0,);
        expect((await readFile(back,)).equals(bytes,),).toBe(true,);
      },
    },),
    it({
      name: 'names a firewall on this computer when the session opens and nothing comes through',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ guest: 'held-by-a-firewall', },),);
        const result = await made.mvm(['exec', 'dev', '--', 'true',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('a firewall on this computer may hold session-manager-plugin (OpenSnitch: /var/log/opensnitchd.log)',);
      },
    },),
    it({
      name: 'says a machine that is gone is gone',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const [machine,] = await standInMachines(made.state,);
        await writeFile(
          join(made.state, 'machines', machine?.id ?? '',),
          JSON.stringify({ ...machine, state: 'terminated', },),
        );
        const result = await made.mvm(['exec', 'dev', '--', 'true',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('no AWS machine named dev stands in us-east-1 any more',);
      },
    },),

    //endregion Reaching

    //region Listing and ending

    it({
      name: 'lists each machine with its state, size, zone and end, and names a region that did not answer',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const listed = await made.mvm(['list',],);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain('running  (4 vCPUs, 16 GiB)  in us-east-1a  gone at ',);
        const world = worldOf();
        await made.rewrite({
          ...world,
          regions: {
            ...world.regions,
            'eu-west-1': { refuses: 'An error occurred (UnauthorizedOperation) when calling the DescribeInstances operation: no', },
          },
        },);
        const partial = await made.mvm(['list',],);
        expect(partial.exitCode,).not.toBe(0,);
        expect(partial.stdout,).toContain('dev',);
        expect(partial.stderr,).toContain('Could not read AWS regions eu-west-1',);
      },
    },),
    it({
      name: 'destroys only once Amazon says terminated, removes the schedule, and leaves free standing things',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        const destroyed = await made.mvm(['destroy', 'dev',],);
        expect(destroyed.exitCode,).toBe(0,);
        expect(said(destroyed,),).toContain('VM dev destroyed: Amazon says terminated',);
        const names = operations(await made.calls(),);
        expect(names.indexOf('ec2 wait',),).toBeGreaterThan(names.indexOf('ec2 terminate-instances',),);
        expect(await standing(made.state,),).toEqual({ machines: ['terminated',], schedules: [], templates: [], },);
        const leftovers = await made.mvm(['leftovers',],);
        const lines = leftovers.stdout.split('\n',).filter(function notEmpty(line,) {
          return (line !== '') && (line !== 'nothing here was removed');
        },);
        expect(lines.every(function kept(line,) {
          return line.startsWith('kept on purpose: ',);
        },),).toBe(true,);
        expect(leftovers.stdout,).toContain('security group mvm-no-inbound (no port open inward) in us-east-1',);
        expect(leftovers.stdout,).toContain('IAM role mvm-machine',);
        expect(leftovers.stdout,).toContain('IAM role mvm-scheduler',);
        expect(leftovers.stdout,).toContain('IAM instance profile mvm-machine',);
        const again = await made.mvm(['destroy', 'dev',],);
        expect(again.exitCode,).toBe(1,);
        expect(again.stderr,).toContain('no mvm-managed AWS machine named dev',);
      },
    },),
    it({
      name: 'fails a destroy Amazon does not confirm, and keeps the record',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await made.rewrite(worldOf({ neverTerminates: true, },),);
        const destroyed = await made.mvm(['destroy', 'dev',],);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('may still stand and bill',);
        expect(
          await filesIn(join(made.data, 'machines',),),
        ).toEqual(['dev.json',],);
      },
    },),
    it({
      name: 'says a machine may still stand in a region a destroy could not ask',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        await rm(join(made.data, 'machines', 'dev.json',),);
        const world = worldOf();
        await made.rewrite({
          ...world,
          regions: {
            ...world.regions,
            'eu-west-1': { refuses: 'An error occurred (UnauthorizedOperation) when calling the DescribeInstances operation: no', },
          },
        },);
        const destroyed = await made.mvm(['destroy', 'dev',],);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('may still stand and bill in a region that did not answer: eu-west-1',);
        expect((await standing(made.state,)).machines,).toEqual(['terminated',],);
      },
    },),
    it({
      name: 'names the default network it made',
      fn: async () => {
        await using made = await machineCase(worldOf({ noDefaultNetwork: true, },),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(0,);
        expect(
          operations(await made.calls(),),
        ).toContain('ec2 create-default-vpc',);
        const leftovers = await made.mvm(['leftovers',],);
        expect(leftovers.stdout,).toContain('default network in us-east-1, which mvm made',);
      },
    },),
    it({
      name: 'prints no account number, ARN, principal or sign-in address from a refusal',
      fn: async () => {
        const secrets = [
          STAND_IN_ACCOUNT,
          `arn:aws:sts::${STAND_IN_ACCOUNT}:assumed-role/AWSReservedSSO_mvm/a-persons-name`,
          'a-persons-name',
          'AROAEXAMPLEEXAMPLE:a-persons-name',
          'd-1234567890.awsapps.com',
          'https://d-1234567890.awsapps.com/start',
        ];
        await using made = await machineCase(worldOf({
          fails: {
            'ec2 create-fleet': {
              message: `An error occurred (UnauthorizedOperation) when calling the CreateFleet operation: User: ${secrets[1] ?? ''} (${secrets[3] ?? ''}) of account ${STAND_IN_ACCOUNT} from ${secrets[4] ?? ''} or ${secrets[5] ?? ''} is not authorized`,
            },
          },
        },),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('UnauthorizedOperation',);
        for (const secret of secrets)
          expect(said(result,),).not.toContain(secret,);
      },
    },),

    //endregion Listing and ending

    //region Calls

    it({
      name: 'asks Amazon a fixed set of calls for a create',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        const result = await made.mvm(CREATE,);
        expect(result.exitCode,).toBe(0,);
        expect(operations(await made.calls(),).toSorted(),).toEqual([
          'ec2 create-fleet',
          'ec2 create-launch-template',
          'ec2 create-security-group',
          'ec2 delete-launch-template',
          'ec2 describe-images',
          'ec2 describe-images',
          'ec2 describe-instance-types',
          'ec2 describe-instances',
          'ec2 describe-regions',
          'ec2 describe-security-groups',
          'ec2 describe-spot-price-history',
          'ec2 describe-vpcs',
          'iam add-role-to-instance-profile',
          'iam create-instance-profile',
          'iam create-role',
          'iam create-role',
          'iam get-instance-profile',
          'iam get-instance-profile',
          'iam get-role-policy',
          'iam put-role-policy',
          'iam put-role-policy',
          'pricing get-products',
          'scheduler create-schedule',
          'service-quotas list-service-quotas',
          'service-quotas list-service-quotas',
          'ssm start-session',
          'sts get-caller-identity',
          'sts get-caller-identity',
        ],);
      },
    },),
    it({
      name: 'asks Amazon a fixed set of calls for an exec',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        /**
         Calls before the exec.
         */
        const before = (await made.calls()).length;
        const result = await made.mvm(['exec', 'dev', '--', 'true',],);
        expect(result.exitCode,).toBe(0,);
        expect(operations((await made.calls()).slice(before,),).toSorted(),).toEqual(['ssm start-session',],);
      },
    },),
    it({
      name: 'asks Amazon a fixed set of calls for a list',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        /**
         Calls before the list.
         */
        const before = (await made.calls()).length;
        const result = await made.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(operations((await made.calls()).slice(before,),).toSorted(),).toEqual([
          'ec2 describe-instances',
          'ec2 describe-instances',
          'ec2 describe-regions',
        ],);
      },
    },),
    it({
      name: 'asks Amazon a fixed set of calls for a destroy',
      fn: async () => {
        await using made = await machineCase(worldOf(),);
        await made.mvm(CREATE,);
        /**
         Calls before the destroy.
         */
        const before = (await made.calls()).length;
        const result = await made.mvm(['destroy', 'dev',],);
        expect(result.exitCode,).toBe(0,);
        expect(operations((await made.calls()).slice(before,),).toSorted(),).toEqual([
          'ec2 describe-instances',
          'ec2 terminate-instances',
          'ec2 wait',
          'scheduler delete-schedule',
        ],);
      },
    },),

    //endregion Calls

    //region Parts

    it({
      name: 'reads a duration as Google Cloud writes one, and refuses any other',
      fn: async () => {
        expect(durationSeconds('1d2h3m4s',),).toBe(93_784,);
        expect(durationSeconds('90m',),).toBe(5_400,);
        for (const bad of ['', '0s', '1h1d', '5', 'm', '1w',]) {
          expect(function read() {
            return durationSeconds(bad,);
          },).toThrow('--delete-after takes a duration',);
        }
      },
    },),
    it({
      name: 'puts each code of Amazon\'s in its class',
      fn: async () => {
        expect(refusalKindOfCode('InsufficientInstanceCapacity',),).toBe('capacity',);
        expect(refusalKindOfCode('MaxSpotInstanceCountExceeded',),).toBe('quota',);
        expect(refusalKindOfCode('RequestLimitExceeded',),).toBe('outage',);
        expect(refusalKindOfCode('InvalidParameterValue',),).toBe('request',);
        expect(amazonCodeOf('aws iam get-role in us-east-1 exited 254: An error occurred (NoSuchEntity) when calling',),).toBe('NoSuchEntity',);
        expect(amazonCodeOf('did not finish before its deadline',),).toBe('',);
        expect(
          kindOfAwsCreateFailure(new AwsSignInError('nobody is signed in',),),
        ).toBe('signed-out',);
        expect(
          kindOfAwsCreateFailure(new Error('anything else',),),
        ).toBe('outage',);
      },
    },),
    it({
      name: 'asks fleets in the order of price and drops what a refusal rules out',
      fn: async () => {
        function offer(name: string, regionName: string, usdPerHour: number, vcpus: number,) {
          return { market: 'spot' as const, memoryGiB: 16, name, region: regionName, usdPerHour, vcpus, };
        }
        const open = [
          offer('a', 'one', 1, 4,),
          offer('b', 'one', 2, 8,),
          offer('c', 'two', 3, 4,),
          offer('d', 'one', 4, 4,),
        ];
        const turn = nextFleetTurn(open,);
        expect(turn.offers.map(function nameOf(one,) {
          return one.name;
        },),).toEqual(['a', 'b',],);
        function after(kinds: readonly ('capacity' | 'quota' | 'outage')[],) {
          return offersAfterRefusal({ kinds, open, turn, },).map(function nameOf(one,) {
            return one.name;
          },);
        }
        expect(after(['capacity',],),).toEqual(['c', 'd',],);
        expect(after(['quota',],),).toEqual(['c',],);
        expect(after(['outage',],),).toEqual(['c',],);
      },
    },),

    //endregion Parts
  ],
},);
