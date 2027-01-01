/**
 Running commands on an AWS machine and moving files as SSH inside a Session
 Manager connection: the machine opens the connection from its side, so no port
 of it is open inward. `ssh` and `scp` start `aws ssm start-session` as their
 proxy command, which needs Amazon's Session Manager plugin.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { scratchParent, } from '@monochromatic-dev/scratch-parent/ts';

import { shellLineFromWords, } from '../../exec-shell.ts';
import type { ExecResult, } from '../../exec.ts';
import {
  commandInRunCommitMachineOf,
  runCommitCommandContextOf,
} from '../run-commit/exec-context.ts';
import type { ExitedCommand, } from '../../spawn.ts';
import {
  AWS_ACCOUNT_REGION,
  awsProfile,
} from './config.ts';
import { profileWords, } from './failure.ts';
import {
  NO_AWS_RECORD,
  readAwsRecord,
} from './kept-on-this-computer.ts';
import {
  awsMachinesIn,
  searchAwsRegions,
} from './machines-found.ts';
import {
  AWS_EXEC_TIMEOUT_MS,
  AWS_GUEST_ACCOUNT,
  awsReachDeadlineMs,
  awsRetryMs,
} from './machine-settings.ts';
import { validateAwsName, } from './machine-name.ts';
import { maskAwsText, } from './masking.ts';
import { readRegions, } from './reads.ts';
import {
  connectionWords,
  NEVER_CONNECTED,
  requireSessionPlugin,
  runConnected,
  SSH_FAILED,
} from './session-manager-connection.ts';

//region The new machine

/**
 Status the first command ends with when the machine's end timer does not run.
 */
const NO_END_TIMER_STATUS = 3;

/**
 The first command of a new machine: it waits for cloud-init, checks that the
 end timer runs, and prints the zone from the machine's own metadata, which
 spares a call of the `aws` command.
 */
const FIRST_COMMAND = [
  'cloud-init status --wait >/dev/null 2>&1',
  `systemctl is-active --quiet mvm-end.timer || exit ${String(NO_END_TIMER_STATUS,)}`,
  'token="$(curl --silent --fail --max-time 5 --request PUT http://169.254.169.254/latest/api/token --header "X-aws-ec2-metadata-token-ttl-seconds: 60")"',
  'curl --silent --fail --max-time 5 --header "X-aws-ec2-metadata-token: $token" http://169.254.169.254/latest/meta-data/placement/availability-zone',
  'exit 0',
].join('; ',);

/**
 Shortest a try to reach a new machine is given, also when the wait is almost
 over, so that a try is not ended before it could connect.
 */
const SHORTEST_TRY_MS = 30_000;

/**
 Waits until a new machine answers over its session and says its end timer runs.

 @param instanceId - the machine

 @param interrupted - whether a signal asked the create to stop

 @param name - machine name without the mvm- prefix

 @param region - its region

 @returns its zone, or empty text when it did not say

 @throws Error when it did not answer in time, the timer does not run, or the
 create was interrupted

 @example
 ```ts
 const zone = await reachAwsMachine({ instanceId: 'i-0', interrupted: () => false, name: 'dev', region: 'us-east-1' });
 ```
 */
export async function reachAwsMachine({
  instanceId,
  interrupted,
  name,
  region,
}: {
  readonly instanceId: string;
  readonly interrupted: () => boolean;
  readonly name: string;
  readonly region: string;
},): Promise<string> {
  /**
   Moment after which the machine counts as not answering.
   */
  const deadline = Date.now() + awsReachDeadlineMs();
  /**
   What the last try said.
   */
  const last = { said: 'no try was made', };
  while (Date.now() < deadline) {
    // A machine just made is not up yet, so the first try waits too.
    // oxlint-disable-next-line no-await-in-loop -- one try at a time, each after a pause
    await wait(awsRetryMs(),);
    if (interrupted())
      throw new Error('the create was interrupted while its machine started: run the create again when you are ready',);
    /**
     What this try answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one try at a time
    const answer = await runConnected({
      args: [
        `${AWS_GUEST_ACCOUNT}@${instanceId}`,
        FIRST_COMMAND,
      ],
      deadlineMs: Math.max(
        deadline - Date.now(),
        SHORTEST_TRY_MS,
      ),
      region,
      tool: 'ssh',
    },);
    if (answer.status === 0)
      return answer.stdout
        .trim();
    if (answer.status === NO_END_TIMER_STATUS)
      throw new Error(`the timer that ends the machine from inside does not run in it: end it with mvm --backend aws destroy ${name}, then create it again`,);
    last.said = connectionWords(answer.stderr,);
  }
  throw new Error(
    `the machine did not answer over Session Manager within ${String(awsReachDeadlineMs(),)}ms: ${last.said}; end it with mvm --backend aws destroy ${name}, then create it again`,
  );
}

//endregion The new machine

//region Commands and files

/**
 The machine one name stands for: from this computer's record, else by asking
 every region.

 @param name - machine name

 @returns its id and region

 @throws Error when no machine, or more than one, holds the name

 @example
 ```ts
 const target = await awsTargetOf('dev-01');
 ```
 */
export async function awsTargetOf(name: string,): Promise<{
  readonly commandUser?: string;
  readonly instanceId: string;
  readonly region: string;
}> {
  validateAwsName(name,);
  /**
   What this computer keeps of the name.
   */
  const record = await readAwsRecord(name,);
  if ((record !== NO_AWS_RECORD) && (record.instanceId !== undefined)) {
    return {
      ...(record.commandUser === undefined ? {} : { commandUser: record.commandUser, }),
      instanceId: record.instanceId,
      region: record.region,
    };
  }
  /**
   The machines of this name in every region.
   */
  const { found, } = await searchAwsRegions({
    name,
    regions: await readRegions(),
  },);
  /**
   The one machine, and any other of the name.
   */
  const [
    first,
    second,
  ] = found;
  if (first === undefined) {
    throw new Error(
      `no mvm-managed AWS machine named ${name}: run mvm --backend aws create ${name} to make one, or mvm --backend aws list to see the machines that stand`,
    );
  }
  if (second !== undefined) {
    throw new Error(
      `${String(found.length,)} AWS machines are named ${name}: end them with mvm --backend aws destroy ${name}`,
    );
  }
  return {
    ...(first.commandUser === undefined ? {} : { commandUser: first.commandUser, }),
    instanceId: first.id,
    region: first.region,
  };
}

/**
 Throws when a connection never stood, saying whether the machine still does.

 @param answer - what `ssh` or `scp` answered

 @param name - machine name

 @param region - its region
 */
async function refuseAFailedConnection({
  answer,
  name,
  region,
}: {
  readonly answer: ExitedCommand;
  readonly name: string;
  readonly region: string;
},): Promise<void> {
  /**
   Whether the program's own words show no connection.
   */
  const neverConnected = (answer.status === SSH_FAILED)
    && NEVER_CONNECTED.some(function isSaid(word,) {
      return answer.stderr
        .includes(word,);
    },);
  if (!neverConnected)
    return;
  /**
   Whether Amazon still lists a machine of the name there.
   */
  const standing = await awsMachinesIn({
    name,
    region: (region === '') ? AWS_ACCOUNT_REGION : region,
  },);
  throw new Error(
    (standing.length === 0)
      ? `no AWS machine named ${name} stands in ${region} any more: a spot machine can be taken back, and every machine ends at its time; run mvm --backend aws destroy ${name} to forget it, or mvm --backend aws create ${name} to make a new one`
      : `could not reach ${name} over Session Manager: ${connectionWords(answer.stderr,)}; check the sign-in with \`aws sso login${profileWords(awsProfile(),)}\` and run the command again`,
  );
}

/**
 Runs one command inside an AWS machine.

 @param name - machine name without the mvm- prefix

 @param standardInput - `end` gives the command an input already at its end,
 `forward` hands it this process's own

 @param words - words the caller gave, which become the line the guest's shell
 reads

 @returns exit code and both streams

 @throws Error when no one machine holds the name, it cannot be reached, or the
 command does not end in time

 @example
 ```ts
 const result = await awsExec({ name: 'dev-01', words: ['uname -a'] });
 ```
 */
export async function awsExec({
  name,
  standardInput = 'end',
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Line the guest's shell reads.
   */
  const rawCommand = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  await requireSessionPlugin();
  /**
   Machine reached.
   */
  const {
    commandUser,
    instanceId,
    region,
  } = await awsTargetOf(name,);
  /**
   Account and checkout of a run-commit machine, when this one is one.
   */
  const context = commandUser === undefined
    ? undefined
    : runCommitCommandContextOf({ record: { commandUser, }, },);
  /**
   Line the guest's shell reads, starting as a run-commit machine's command did.
   */
  const command = commandInRunCommitMachineOf({
    command: rawCommand,
    ...(context === undefined ? {} : { context, }),
  },);
  /**
   What `ssh` answered.
   */
  const answer = await runConnected({
    args: [
      `${AWS_GUEST_ACCOUNT}@${instanceId}`,
      command,
    ],
    deadlineMs: AWS_EXEC_TIMEOUT_MS,
    forwardStdin: standardInput === 'forward',
    region,
    tool: 'ssh',
  },);
  if (answer.timedOut)
    throw new Error(`the command for exec on ${name} did not finish before its ${String(AWS_EXEC_TIMEOUT_MS,)}ms deadline`,);
  await refuseAFailedConnection({
    answer,
    name,
    region,
  },);
  return {
    exitCode: answer.status ?? SSH_FAILED,
    stderr: answer.stderr,
    stdout: answer.stdout,
  };
}

/**
 Copies one file to or from a machine.

 @param name - machine name

 @param paths - source and destination, given how the machine's paths are named

 @param what - the transfer, for a failure

 @throws Error when the copy fails
 */
async function copy({
  name,
  paths,
  what,
}: {
  readonly name: string;
  readonly paths: (onMachine: (guestPath: string,) => string,) => readonly string[];
  readonly what: string;
},): Promise<void> {
  await requireSessionPlugin();
  /**
   Machine reached.
   */
  const {
    instanceId,
    region,
  } = await awsTargetOf(name,);
  /**
   What `scp` answered.
   */
  const answer = await runConnected({
    args: [
      '-C',
      '--',
      ...paths(function onMachine(guestPath,) {
        return `${AWS_GUEST_ACCOUNT}@${instanceId}:${guestPath}`;
      },),
    ],
    deadlineMs: AWS_EXEC_TIMEOUT_MS,
    region,
    tool: 'scp',
  },);
  if ((!answer.timedOut) && (answer.status === 0))
    return;
  await refuseAFailedConnection({
    answer,
    name,
    region,
  },);
  throw new Error(
    `${what} failed: ${
      answer.timedOut ? 'scp did not finish before its deadline' : `scp exited ${String(answer.status,)}`
    }: ${maskAwsText(answer.stderr,)}`,
  );
}

/**
 Copies one host file into an AWS machine.

 @param guestPath - destination on the machine

 @param hostPath - source on this computer

 @param name - machine name

 @returns the guest path written

 @example
 ```ts
 await awsPush({ guestPath: '/home/ubuntu/a', hostPath: 'a', name: 'dev-01' });
 ```
 */
export async function awsPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  await copy({
    name,
    paths(onMachine,) {
      return [
        hostPath,
        onMachine(guestPath,),
      ];
    },
    what: `pushing ${hostPath} into ${name} at ${guestPath}`,
  },);
  return guestPath;
}

/**
 Reads one file of an AWS machine.

 @param guestPath - source on the machine

 @param name - machine name

 @returns the file's bytes

 @example
 ```ts
 const bytes = await awsPull({ guestPath: '/home/ubuntu/out', name: 'dev-01' });
 ```
 */
export async function awsPull({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   Folder the file is copied into, removed once read.
   */
  const folder = await mkdtemp(join(
    await scratchParent({ name: 'mvm', },),
    'mvm-pull-',
  ),);
  /**
   Removes the folder when this call ends.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   File the bytes are copied to.
   */
  const local = join(
    folder,
    'pulled',
  );
  await copy({
    name,
    paths(onMachine,) {
      return [
        onMachine(guestPath,),
        local,
      ];
    },
    what: `pulling ${guestPath} from ${name}`,
  },);
  return await readFile(local,);
}

//endregion Commands and files
