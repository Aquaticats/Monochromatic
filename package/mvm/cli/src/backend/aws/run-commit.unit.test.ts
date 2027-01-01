/**
 Controls for `mvm --backend aws run-commit`: the shared promises of the core on
 a fresh AWS machine with the stand-ins of `backend/aws`, its size choice and
 KVM need, its refusal kinds, and what it leaves behind.

 Every provider answer comes from the stand-ins; nothing here is a claim about
 what Amazon or its guest do.

 @module
 */

import {
  spawn as startProcess,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AWS_DEFAULT_DELETE_AFTER,
  durationSeconds,
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  SPOT_MACHINE_LOG_DIR_ENV,
  SPOT_MACHINE_LOG_FILE_NAME,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  type CliResult,
  MVM_UNDER_TEST,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import {
  filesIn,
  standInMachines,
} from './fixture.aws-machines-stand-in.ts';
import {
  awsRunCommitCase,
  awsWorldOf,
  type AwsRunCommitCase,
} from './fixture.aws-run-commit.ts';
import {
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';

//region Helpers

/**
 One field of the first recorded `create-launch-template` call of a run.

 @param made - the case

 @returns the parsed template data
 */
async function templateDataOf(made: AwsRunCommitCase,): Promise<{
  readonly CpuOptions?: { readonly NestedVirtualization?: string; };
  readonly InstanceInitiatedShutdownBehavior: string;
  readonly UserData: string;
}> {
  /**
   The first template call.
   */
  const call = (await made.calls()).find(function isTemplate(candidate,) {
    return (candidate[0] === 'ec2') && (candidate[1] === 'create-launch-template');
  },) ?? [];
  return JSON.parse(call[call.indexOf('--launch-template-data',) + 1] ?? '{}',) as {
    readonly CpuOptions?: { readonly NestedVirtualization?: string; };
    readonly InstanceInitiatedShutdownBehavior: string;
    readonly UserData: string;
  };
}

/**
 The instance types the first fleet request named.

 @param made - the case

 @returns the type names
 */
async function firstFleetTypesOf(made: AwsRunCommitCase,): Promise<readonly string[]> {
  /**
   The first fleet call.
   */
  const call = (await made.calls()).find(function isFleet(candidate,) {
    return (candidate[0] === 'ec2') && (candidate[1] === 'create-fleet');
  },) ?? [];
  /**
   Launch configuration of that call.
   */
  const configs = JSON.parse(call[call.indexOf('--launch-template-configs',) + 1] ?? '[]',) as readonly {
    readonly Overrides?: readonly { readonly InstanceType?: string; }[];
  }[];
  return (configs[0]?.Overrides ?? []).flatMap(function typeOf(entry,) {
    return ((typeof entry.InstanceType) === 'string') ? [entry.InstanceType,] : [];
  },);
}

/**
 Names of the machines the stand-in still has in a state that runs and bills.

 @param made - the case

 @returns the full machine names
 */
async function runningMachinesOf(made: AwsRunCommitCase,): Promise<readonly string[]> {
  return (await standInMachines(made.state,))
    .filter(function runs(machine,) {
      return (machine.state === 'running') || (machine.state === 'pending');
    },)
    .map(function nameOf(machine,) {
      return machine.tags.find(function isName(tag,) {
        return tag.Key === 'Name';
      },)?.Value ?? '';
    },);
}

/**
 Names of the stand-in's schedules in the case's region.

 @param made - the case

 @returns the schedule names
 */
async function schedulesOf(made: AwsRunCommitCase,): Promise<readonly string[]> {
  return await filesIn(join(made.state, 'schedules', 'us-east-1',),);
}

/**
 Names of the stand-in's launch templates in the case's region.

 @param made - the case

 @returns the template ids
 */
async function templatesOf(made: AwsRunCommitCase,): Promise<readonly string[]> {
  return await filesIn(join(made.state, 'templates', 'us-east-1',),);
}

/**
 Names of this computer's AWS machine records.

 @param made - the case

 @returns the record file names
 */
async function recordsOf(made: AwsRunCommitCase,): Promise<readonly string[]> {
  return await filesIn(join(made.sandbox.state, 'aws-data', 'machines',),);
}

/**
 Waits until a condition holds, failing after a deadline.

 @param holds - whether it holds now

 @param what - what was waited for
 */
async function until({
  holds,
  what,
}: {
  readonly holds: () => boolean | Promise<boolean>;
  readonly what: string;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    if (await holds())
      return;
    // oxlint-disable-next-line no-await-in-loop -- the pause between looks
    await delay(20,);
  }
  throw new Error(`never seen: ${what}`,);
}

/**
 Whether the stand-in `ssh` has been handed a command line holding a text.

 @param made - the case

 @param text - text of the command line

 @returns whether it has
 */
async function sshCommandSeen(made: AwsRunCommitCase, text: string,): Promise<boolean> {
  try {
    return (await readFile(
      join(
        made.state,
        'ssh-calls.jsonl',
      ),
      'utf8',
    )).split('\n',)
      .some(function holds(line,) {
        return line.includes(text,);
      },);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Starts `mvm --backend aws run-commit` in a process group of its own so a case
 can send it a signal.

 @param made - the case

 @param args - words after the backend words

 @returns the started process and a promise of its ending
 */
async function startRunCommit(
  made: AwsRunCommitCase,
  args: readonly string[],
): Promise<{
  readonly child: ChildProcess;
  readonly ended: Promise<{
    readonly code: unknown;
    readonly signal: unknown;
    readonly stderr: string;
    readonly stdout: string;
  }>;
}> {
  /**
   The built command leading its own process group.
   */
  const child = startProcess(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      '--backend',
      'aws',
      ...args,
    ],
    {
      cwd: made.work,
      detached: true,
      env: checkedSandboxEnvironment({
        env: made.env,
        home: made.sandbox.home,
      },),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard error written so far.
   */
  const stderr: Buffer[] = [];
  /**
   Standard output written so far.
   */
  const stdout: Buffer[] = [];
  child.stderr
    ?.on('data', function onErr(chunk: Buffer,) {
      stderr.push(chunk,);
    },);
  child.stdout
    ?.on('data', function onOut(chunk: Buffer,) {
      stdout.push(chunk,);
    },);
  /**
   Resolves once both streams closed.
   */
  const ended = new Promise<{
    readonly code: unknown;
    readonly signal: unknown;
    readonly stderr: string;
    readonly stdout: string;
  }>((resolve,) => {
    const timer = setTimeout(
      function giveUp() {
        resolve({
          code: 'timed out',
          signal: null,
          stderr: Buffer.concat(stderr,).toString('utf8',),
          stdout: Buffer.concat(stdout,).toString('utf8',),
        },);
      },
      LAST_RESORT_MS,
    );
    child.once('close', function onClose(code: unknown, signal: unknown,) {
      clearTimeout(timer,);
      resolve({
        code,
        signal,
        stderr: Buffer.concat(stderr,).toString('utf8',),
        stdout: Buffer.concat(stdout,).toString('utf8',),
      },);
    },);
  },);
  return {
    child,
    ended,
  };
}

/**
 Waits for the guest command to be seen, or reports the run's early end.

 @param started - the started run

 @param made - the case

 @returns 'started' once the stand-in saw the command

 @throws Error naming what the run wrote when it ended first
 */
async function seenOrEnded(
  started: Awaited<ReturnType<typeof startRunCommit>>,
  made: AwsRunCommitCase,
): Promise<'started'> {
  /**
   Waits for the guest command.
   */
  const seen = (async function waitForCommand(): Promise<'started'> {
    await until({
      holds: () => sshCommandSeen(made, 'sleep 300',),
      what: 'the guest command to start',
    },);
    return 'started';
  })();
  /**
   The run's ending, in words.
   */
  const ended = started.ended.then(function words(ending,) {
    return `code ${String(ending.code)}, signal ${String(ending.signal)}, stderr: ${ending.stderr}, stdout: ${ending.stdout}`;
  },);
  /**
   Whichever came first.
   */
  const answer: string = await Promise.race([
    seen,
    ended,
  ],);
  if (answer !== 'started') {
    throw new Error(`the run ended before its guest command started: ${answer}`,);
  }
  return 'started';
}

/**
 Writes the standing IAM role files a steady account has, so a direct run starts
 no `aws` program to make them.

 @param state - case state folder
 */
async function steadyAccount(state: string,): Promise<void> {
  await mkdir(
    join(
      state,
      'profiles',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      state,
      'policies',
    ),
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        state,
        'profiles',
        'mvm-machine',
      ),
      JSON.stringify({ roles: ['mvm-machine',], },),
    ),
    writeFile(
      join(
        state,
        'policies',
        'mvm-machine',
      ),
      '{}',
    ),
    writeFile(
      join(
        state,
        'policies',
        'mvm-scheduler',
      ),
      '{}',
    ),
  ],);
}

/**
 Fails with the child's own output when it did not exit with the expected status.

 @param result - run's status and streams

 @param expected - status the run must have

 @throws Error naming the status and both streams when it differs
 */
function expectExit(result: CliResult, expected = 0,): void {
  if (result.exitCode !== expected) {
    throw new Error(`mvm exited ${String(result.exitCode,)} instead of ${String(expected,)}\nstdout:\n${result.stdout}\nstderr:\n${result.stderr}`,);
  }
}

//endregion Helpers

await describe({
  name: 'mvm --backend aws run-commit',
  concurrency: 4,
  children: [
    //region Promises of run-commit

    it({
      name: 'a whole run-commit over HTTPS starts aws only for the keys and the connection to the machine',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          direct: true,
          sandbox,
          world: awsWorldOf(),
        },);
        await steadyAccount(made.state,);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expectExit(result,);
        const programs = await made.programs();
        // SSH reaches the machine through `aws ssm start-session`, once for each connection; it changes nothing at Amazon.
        expect(programs.filter(function changesOrReads(args,) {
          return (args[0] !== 'ssm') || (args[1] !== 'start-session');
        },)
          .map(function head(args,) {
            return args[0];
          },),).toEqual(['configure',],);
        expect(programs.filter(function isIamOrSts(args,) {
          return (args[0] === 'iam') || (args[0] === 'sts');
        },),).toEqual([],);
        expect(programs.filter(function isEc2OrScheduler(args,) {
          return (args[0] === 'ec2') || (args[0] === 'scheduler');
        },),).toEqual([],);
        expect(made.server?.requests.some(function isProfile(request,) {
          return (request.service === 'iam') && (request.action === 'GetInstanceProfile');
        },),).toBe(true,);
        expect(made.server?.requests.some(function isPolicy(request,) {
          return (request.service === 'iam') && (request.action === 'GetRolePolicy');
        },),).toBe(true,);
        expect(made.server?.requests.some(function isCreate(request,) {
          return request.action === 'CreateFleet';
        },),).toBe(true,);
        expect(made.server?.requests.some(function isTerminate(request,) {
          return request.action === 'TerminateInstances';
        },),).toBe(true,);
        expect(made.server?.requests.some(function isSchedule(request,) {
          return request.action === 'CreateSchedule';
        },),).toBe(true,);
        expect(made.server?.requests.some(function isEnd(request,) {
          return request.action === 'DescribeInstances';
        },),).toBe(true,);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'finds the one machine a fleet request made when its answer is cut off after Amazon accepted it',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          direct: true,
          sandbox,
          world: awsWorldOf({ machines: { loses: 'ec2 create-fleet', }, },),
        },);
        await steadyAccount(made.state,);
        const created = await made.mvm([
          'create',
          'dev',
          '--location',
          'us-east-1',
        ],);
        expectExit(created,);
        expect(await runningMachinesOf(made,),).toHaveLength(1,);
        expect(await standInMachines(made.state,),).toHaveLength(1,);
        const destroyed = await made.mvm(['destroy', 'dev',],);
        expectExit(destroyed,);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'asks a throttled create again with the same token and makes one machine',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          direct: true,
          sandbox,
          world: awsWorldOf({ machines: {
            fails: {
              'ec2 create-fleet': {
                message: 'An error occurred (ThrottlingException) when calling the CreateFleet operation: slow down',
                status: 429,
                times: 1,
              },
            },
          }, },),
        },);
        await steadyAccount(made.state,);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--no-run-report',
          '--',
          'true',
        ],);
        expectExit(result,);
        expect(await standInMachines(made.state,),).toHaveLength(1,);
        expect(made.server?.requests.filter(function isFleet(request,) {
          return request.action === 'CreateFleet';
        },).length,).toBeGreaterThanOrEqual(2,);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'ends a machine by asking its state over HTTPS without aws ec2 wait',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          direct: true,
          sandbox,
          world: awsWorldOf(),
        },);
        await steadyAccount(made.state,);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--no-run-report',
          '--',
          'true',
        ],);
        expectExit(result,);
        expect((await made.programs()).some(function isWait(args,) {
          return (args[0] === 'ec2') && (args[1] === 'wait');
        },),).toBe(false,);
        expect(made.server?.requests.some(function isDescribe(request,) {
          return request.action === 'DescribeInstances';
        },),).toBe(true,);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'checks out the pushed commit, brings back a named file, reports the Amazon price and leaves nothing',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Run whose command prints the commit, writes a file and fails.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--prefix',
          'ac',
          '--vcpus',
          '8',
          '--memory',
          '4',
          '--pull',
          'report.txt',
          '--',
          `git log -1 --format=%h; printf 'the report\\n' > report.txt; exit 7`,
        ],);
        expect(result.exitCode,).toBe(7,);
        expect(result.stdout.trim(),).toBe(made.commit.slice(0, 7,),);
        expect(await readFile(join(made.work, 'report.txt',), 'utf8',),).toBe('the report\n',);
        expect(result.stderr,).toContain('ran on aws: virtual-machine, rented as spot, 8 vCPUs, 32.00 GiB, m7i.2xlarge',);
        expect(result.stderr,).toContain('cost ',);
        expect(result.stderr,).not.toContain('cost unknown',);
        expect(result.stderr,).toContain(' USD;');
        // The advice line is the shared report's own logic and is covered by its
        // unit cases; the host's /proc figures the stand-in guest reads are too
        // noisy to decide a size.
        expect(await runningMachinesOf(made,),).toEqual([],);
        expect(await schedulesOf(made,),).toEqual([],);
        expect(await templatesOf(made,),).toEqual([],);
        expect(await recordsOf(made,),).toEqual([],);
        /**
         What stands after the run.
         */
        const leftovers = await made.mvm(['leftovers',],);
        expect(leftovers.stdout,).toContain('security group mvm-no-inbound',);
        expect(leftovers.stdout,).not.toContain('left by a create',);
        expect(leftovers.stdout,).not.toContain('whose machine is gone',);
        expect(leftovers.stdout,).not.toContain('record of mvm-',);
        /**
         What the listing shows.
         */
        const list = await made.mvm(['list',],);
        expect(list.stdout,).not.toContain('mvm-ac-',);
      },
    },),
    it({
      name: 'passes the job\'s output on byte for byte and masks only what the aws command says of the connection',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Digits as many as an account number has, which a job may print for any reason.
         */
        const digits = '123456789012';
        /**
         A line longer than any excerpt mvm shows of a command's words.
         */
        const long = 'x'.repeat(20_000,);
        /**
         Run whose command prints indentation, an empty line, a long line, letters of several bytes and such digits.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--no-run-report',
          '--',
          `printf '  indented\t${digits}  \\n\\né ü\\n'; head -c ${String(long.length,)} /dev/zero | tr '\\0' x; printf '  warning ${digits}\\n' >&2; printf 'An error occurred (AccessDenied): User: arn:aws:iam::${digits}:user/a is not authorized\\n' >&2`,
        ],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toBe(`  indented\t${digits}  \n\né ü\n${long}`,);
        expect(result.stderr,).toContain(`  warning ${digits}\n`,);
        expect(result.stderr,).toContain('An error occurred (AccessDenied): User: <masked> is not authorized\n',);
        expect(result.stderr,).not.toContain('arn:aws',);
      },
    },),
    it({
      name: 'destroys the machine after a failing command and leaves no record, schedule or launch template',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Run whose command fails.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--',
          'exit 9',
        ],);
        expect(result.exitCode,).toBe(9,);
        expect(await runningMachinesOf(made,),).toEqual([],);
        expect(await schedulesOf(made,),).toEqual([],);
        expect(await templatesOf(made,),).toEqual([],);
        expect(await recordsOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'says when Amazon took back the spot machine and ends with 121 rather than ssh status 255',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { guest: 'spot-taken-back', }, },),
        },);
        /**
         Run whose spot machine Amazon takes back while its command runs.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--name',
          'aws-255-spot',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.stderr,).toContain('the spot machine mvm-aws-255-spot',);
        expect(result.stderr,).toContain('on aws was taken back by Amazon',);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'says when the connection breaks while the machine still runs and ends 123',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { guest: 'connection-breaks', }, },),
        },);
        /**
         Run whose connection breaks while its machine still runs.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
        expect(result.stderr,).toContain('broke off while its machine still runs',);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'says a machine its own timer ended was shut down from inside, not taken back by Amazon',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { guest: 'ended-by-timer', }, },),
        },);
        /**
         Run whose machine its own timer shuts down.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.stderr,).toContain('is gone because the machine shut itself down from inside',);
        expect(result.stderr,).not.toContain('taken back by Amazon',);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'says the connection broke when Amazon cannot be asked whether the machine still runs',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: {
            describeFailsAfterCommand: 3,
            guest: 'connection-breaks',
          }, },),
        },);
        /**
         Run whose connection breaks while Amazon does not answer.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
        expect(result.stderr,).toContain('broke off');
        expect(result.stderr,).toContain('Amazon could not be asked');
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'ends with 255 and pulls results when the command itself exited 255',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Run whose command prints a line, writes a result and exits 255.
         */
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--name',
          'aws-255-own',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--pull',
          'report.txt',
          '--',
          `printf 'line\\n'; printf 'report\\n' > report.txt; exit 255`,
        ],);
        expect(result.exitCode,).toBe(255,);
        expect(result.stdout.trim(),).toBe('line',);
        expect(result.stderr,).not.toContain('broke off',);
        expect(await readFile(join(made.work, 'report.txt',), 'utf8',),).toBe('report\n',);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'ends the machine when SIGINT interrupts the running command',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        /**
         A world whose guest stays reachable and runs the command.
         */
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const started = await startRunCommit(
          made,
          [
            'run-commit',
            '--location',
            'us-east-1',
            '--',
            'sleep 300',
          ],
        );
        expect(await seenOrEnded(started, made,),).toBe('started',);
        expect((await runningMachinesOf(made,)).length,).toBe(1,);
        if (started.child.pid === undefined)
          throw new Error('the run never started',);
        process.kill(
          -started.child.pid,
          'SIGINT',
        );
        const ended = await started.ended;
        expect(ended.signal,).toBe('SIGINT',);
        await until({
          holds: async () => (await runningMachinesOf(made,)).length === 0,
          what: 'the machine to be terminated',
        },);
        expect(await schedulesOf(made,),).toEqual([],);
        expect(await templatesOf(made,),).toEqual([],);
        expect(await recordsOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'leaves a machine killed by SIGKILL with both ends set, and destroy ends it',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const started = await startRunCommit(
          made,
          [
            'run-commit',
            '--location',
            'us-east-1',
            '--',
            'sleep 300',
          ],
        );
        expect(await seenOrEnded(started, made,),).toBe('started',);
        if (started.child.pid === undefined)
          throw new Error('the run never started',);
        // The run's own process only, as a person's `kill -9` ends it: the supervisor it
        // started sees its parent gone and ends the ssh group within its watch interval,
        // where a group SIGKILL leaves that group running and holding the pipes open.
        process.kill(
          started.child.pid,
          'SIGKILL',
        );
        await started.ended;
        /**
         The machine the killed run left running.
         */
        const running = await runningMachinesOf(made,);
        expect(running,).toHaveLength(1,);
        /**
         Its launch template data.
         */
        const template = await templateDataOf(made,);
        expect(template.InstanceInitiatedShutdownBehavior,).toBe('terminate',);
        expect(Buffer.from(template.UserData, 'base64',).toString('utf8',),)
          .toContain(`OnBootSec=${String(durationSeconds(AWS_DEFAULT_DELETE_AFTER,),)}`,);
        expect(await schedulesOf(made,),).toHaveLength(1,);
        /**
         Full name of that machine.
         */
        const fullName = running[0] ?? '';
        /**
         Short name of that machine, without the mvm- prefix.
         */
        const shortName = fullName.startsWith('mvm-',)
          ? fullName.slice('mvm-'.length,)
          : fullName;
        /**
         What destroy of that name answers.
         */
        const destroyed = await made.mvm(['destroy', shortName,],);
        expect(destroyed.exitCode,).toBe(0,);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),
    it({
      name: 'a later aws command ends the machine a killed run-commit left and the next one says so once',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const started = await startRunCommit(
          made,
          [
            'run-commit',
            '--location',
            'us-east-1',
            '--',
            'sleep 300',
          ],
        );
        expect(await seenOrEnded(started, made,),).toBe('started',);
        if (started.child.pid === undefined)
          throw new Error('the run never started',);
        process.kill(
          -started.child.pid,
          'SIGKILL',
        );
        await started.ended;
        /**
         The machine the killed run left running.
         */
        const running = await runningMachinesOf(made,);
        expect(running,).toHaveLength(1,);
        /**
         Full name of that machine.
         */
        const fullName = running[0] ?? '';
        /**
         Short name of that machine, without the mvm- prefix.
         */
        const shortName = fullName.startsWith('mvm-',)
          ? fullName.slice('mvm-'.length,)
          : fullName;
        /**
         Command whose detached sweep ends the machine.
         */
        const first = await made.mvm(['list',],);
        expect(first.exitCode,).toBe(0,);
        await until({
          holds: async () => (await runningMachinesOf(made,)).length === 0,
          what: 'the detached sweep to end the machine',
        },);
        /**
         What the listings said until the worker's line came. The worker writes
         it only after it has seen the machine gone, so the first listing after
         that moment can still be too early for it.
         */
        const said = { text: '', };
        await until({
          holds: async () => {
            /**
             Command that prints the line the worker left, once it is there.
             */
            const printed = await made.mvm(['list',],);
            expect(printed.exitCode,).toBe(0,);
            said.text += printed.stderr;
            return said.text
              .includes(`ended mvm-${shortName} on the aws backend, which a run that ended left behind`,);
          },
          what: 'the line about the machine a run that ended left behind',
        },);
        /**
         Command after the line was printed once.
         */
        const later = await made.mvm(['list',],);
        expect(later.stderr,).not.toContain(`ended mvm-${shortName}`,);
      },
    },),

    //endregion Promises of run-commit

    //region Size and needs

    it({
      name: 'takes the cheapest type the floors fit, and asks for a kvm-fitted type when the job needs kvm',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        /**
         Run asking for two processors and four gibibytes.
         */
        const small = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--vcpus',
          '2',
          '--memory',
          '4',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(small.exitCode,).toBe(0,);
        expect(small.stderr,).toContain('as m7i.large spot',);
        expect((await firstFleetTypesOf(made,)).includes('m7i.large',),).toBe(true,);
        await using kvmSandbox: Sandbox = await createSandbox({},);
        await using kvmMade = await awsRunCommitCase({
          sandbox: kvmSandbox,
          world: awsWorldOf(),
        },);
        /**
         Run whose job needs KVM.
         */
        const kvm = await kvmMade.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--needs-vm',
          'kvm',
          '--no-run-report',
          '--',
          'true',
        ],);
        expect(kvm.exitCode,).toBe(0,);
        expect(kvm.stderr,).toContain('as c8i.xlarge spot',);
        expect(await firstFleetTypesOf(kvmMade,),).toEqual(['c8i.xlarge',],);
        expect((await templateDataOf(kvmMade,)).CpuOptions,).toEqual({ NestedVirtualization: 'enabled', },);
      },
    },),

    //endregion Size and needs

    //region Refusal kinds

    ...[
      {
        expected: 'capacity',
        market: 'capacity',
        world: awsWorldOf({
          machines: {
            fleet: {
              'us-east-1 on-demand': 'InsufficientInstanceCapacity',
              'us-east-1 spot': 'InsufficientCapacity',
            },
          },
        },),
      },
      {
        expected: 'quota',
        market: 'quota',
        world: awsWorldOf({
          machines: {
            fleet: {
              'us-east-1 on-demand': 'VcpuLimitExceeded',
              'us-east-1 spot': 'VcpuLimitExceeded',
            },
          },
        },),
      },
    ].map(function refusalCase({
      expected,
      market,
      world,
    },) {
      return it({
        name: `reports a ${market} refusal with the kind another provider can act on`,
        fn: async () => {
          await using sandbox: Sandbox = await createSandbox({},);
          await using made = await awsRunCommitCase({
            sandbox,
            world,
          },);
          /**
           Child asking the port for a machine no offer can make.
           */
          const child = startProcess(
            process.execPath,
            [
              join(
                import.meta.dirname,
                'fixture.aws-run-commit-refusal-child.ts',
              ),
            ],
            {
              env: checkedSandboxEnvironment({
                env: made.env,
                home: made.sandbox.home,
              },),
              stdio: [
                'ignore',
                'pipe',
                'pipe',
              ],
            },
          );
          /**
           Standard output of the child.
           */
          let out = '';
          child.stdout
            ?.on('data', function onData(chunk: Buffer,) {
              out += chunk.toString('utf8',);
            },);
          await new Promise<void>((resolve,) => {
            child.once('close', function closed() {
              resolve();
            },);
          },);
          expect(out,).toContain(`failure kind: ${expected} recoverable: true`,);
        },
      },);
    },),

    ...[{
      expected: 'capacity',
      fleet: {
        'us-east-1 on-demand': 'InsufficientInstanceCapacity',
        'us-east-1 spot': 'InsufficientCapacity',
      },
    },{
      expected: 'quota',
      fleet: {
        'us-east-1 on-demand': 'VcpuLimitExceeded',
        'us-east-1 spot': 'VcpuLimitExceeded',
      },
    },{
      expected: 'outage',
      fleet: {
        'us-east-1 on-demand': 'RequestLimitExceeded',
        'us-east-1 spot': 'RequestLimitExceeded',
      },
    },].map(function directRefusalCase({
      expected,
      fleet,
    },) {
      return it({
        name: `over HTTPS reports a ${expected} refusal with the kind another provider can act on`,
        fn: async () => {
          await using sandbox: Sandbox = await createSandbox({},);
          await using made = await awsRunCommitCase({
            direct: true,
            sandbox,
            world: awsWorldOf({ machines: { fleet, }, },),
          },);
          await steadyAccount(made.state,);
          const child = startProcess(
            process.execPath,
            [
              join(
                import.meta.dirname,
                'fixture.aws-run-commit-refusal-child.ts',
              ),
            ],
            {
              env: checkedSandboxEnvironment({
                env: made.env,
                home: made.sandbox.home,
              },),
              stdio: [
                'ignore',
                'pipe',
                'pipe',
              ],
            },
          );
          let out = '';
          child.stdout
            ?.on('data', function onData(chunk: Buffer,) {
              out += chunk.toString('utf8',);
            },);
          await new Promise<void>((resolve,) => {
            child.once('close', function closed() {
              resolve();
            },);
          },);
          expect(out,).toContain(`failure kind: ${expected} recoverable: true`,);
        },
      },);
    },),
    it({
      name: 'reports a create a signal interrupted as interrupted, which no other provider is asked for, and ends its machine',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { held: 'ec2 create-fleet', }, },),
        },);
        /**
         Child asking the port for a machine whose answer is kept back.
         */
        const child = startProcess(
          process.execPath,
          [
            join(
              import.meta.dirname,
              'fixture.aws-run-commit-refusal-child.ts',
            ),
          ],
          {
            env: checkedSandboxEnvironment({
              env: made.env,
              home: made.sandbox.home,
            },),
            stdio: [
              'ignore',
              'pipe',
              'pipe',
            ],
          },
        );
        /**
         Standard output of the child.
         */
        const said: string[] = [];
        child.stdout
          ?.on('data', function onData(chunk: Buffer,) {
            said.push(chunk.toString('utf8',),);
          },);
        const closed = once(
          child,
          'close',
        );
        await until({
          holds: async () => (await runningMachinesOf(made,)).length === 1,
          what: 'Amazon to make the machine',
        },);
        child.kill('SIGINT',);
        await releaseStandIns(made.state,);
        await closed;
        expect(said.join('',),).toContain('failure kind: interrupted recoverable: false',);
        expect(await runningMachinesOf(made,),).toEqual([],);
      },
    },),

    it({
      name: 'says the machine is gone and ends 121 when Amazon took it back after the command and before the pull',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { guest: 'spot-taken-back-after-command', }, },),
        },);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--name',
          'aws-pull-gone',
          '--no-run-report',
          '--pull',
          'report.txt',
          '--',
          String.raw`printf 'the report\n' > report.txt`,
        ],);
        expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.stderr,).toContain('the spot machine mvm-aws-pull-gone',);
        expect(result.stderr,).toContain('on aws was taken back by Amazon',);
        expect(result.stderr,).not.toContain('failed in both ways',);
      },
    },),
    it({
      name: 'says the failed command status too and ends 121 when its machine is gone before the pull',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { guest: 'spot-taken-back-after-command', }, },),
        },);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--name',
          'aws-pull-failed-command',
          '--no-run-report',
          '--pull',
          'report.txt',
          '--',
          String.raw`printf 'the report\n' > report.txt; exit 7`,
        ],);
        expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(result.stderr,).toContain('the command ended with status 7',);
        expect(result.stderr,).toContain('on aws was taken back by Amazon',);
        expect(result.stderr,).not.toContain('failed in both ways',);
      },
    },),
    it({
      name: 'runs again on a new machine and logs the taken-away spot machine when Amazon took the first one back before the pull',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf({ machines: { guest: 'spot-taken-back-after-command', }, },),
        },);
        const logDir = join(
          sandbox.state,
          'spot-log',
        );
        await mkdir(
          logDir,
          { recursive: true, },
        );
        const result = await made.mvm(
          [
            'run-commit',
            '--location',
            'us-east-1',
            '--again-when-taken-away',
            '--name',
            'aws-pull-again',
            '--no-run-report',
            '--pull',
            'report.txt',
            '--',
            String.raw`printf 'the report\n' > report.txt`,
          ],
          { [SPOT_MACHINE_LOG_DIR_ENV]: logDir, },
        );
        expect(result.exitCode,).toBe(0,);
        expect(await readFile(join(
          made.work,
          'report.txt',
        ), 'utf8',),).toBe('the report\n',);
        expect(result.stderr,).toContain('on the aws provider was taken away after',);
        expect(result.stderr,).toContain('running the command again on mvm-',);
        const lines = (await readFile(join(
          logDir,
          SPOT_MACHINE_LOG_FILE_NAME,
        ), 'utf8',)).trim()
          .split('\n',)
          .map(function parsed(line,) {
            return JSON.parse(line,) as { readonly end: string; readonly provider: string; readonly reason?: string; };
          },);
        expect(lines.some(function takenAway(line,) {
          return (line.end === 'taken-away') && (line.provider === 'aws') && (line.reason === 'spot-taken-back');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'keeps status 1 and the pull failure words when the file is missing on a machine that stands',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        await using made = await awsRunCommitCase({
          sandbox,
          world: awsWorldOf(),
        },);
        const result = await made.mvm([
          'run-commit',
          '--location',
          'us-east-1',
          '--name',
          'aws-pull-missing',
          '--no-run-report',
          '--pull',
          'report.txt',
          '--',
          'true',
        ],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('failed in both ways',);
        expect(result.stderr,).not.toContain('mvm: the machine',);
      },
    },),

    //endregion Refusal kinds
  ],
},);
