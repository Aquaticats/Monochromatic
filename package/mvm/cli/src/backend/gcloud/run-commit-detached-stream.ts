/**
 Streaming one guest command line on a Google Cloud machine so that a dropped
 connection neither kills the command nor loses its output.

 The command starts in the guest under `./run-commit-guest-runner.ts`; this
 module opens one connection attempt at a time, reads its framed records,
 commits each chunk's bytes and offsets only once the chunk reached the caller,
 and connects again from the last committed offsets when an attempt ends
 without the command's `END` record. Before a reconnect it looks the machine up;
 a machine that is gone ends the run with
 `RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` and a sentence naming it.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { randomUUID, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  runCommitMachineGoneSentence,
} from '../run-commit/machine-gone.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import {
  GCLOUD_COMMAND_ENV,
  GCLOUD_NETWORK_ENV,
  GCLOUD_PROJECT_ENV,
  GCLOUD_SCP_COMMAND_ENV,
  GCLOUD_SSH_COMMAND_ENV,
  GCLOUD_ZONES_ENV,
  gcloudCommand,
  gcloudOpenSshCommand,
} from './config.ts';
import { sshEnvironment, } from './kept-ssh-connection-client.ts';
import {
  gcloudSocketFolder,
  NO_SOCKET_FOLDER,
} from './kept-ssh-connection-socket.ts';
import {
  directWay,
  NO_DIRECT_WAY,
} from './kept-ssh-connection-way.ts';
import { GCLOUD_EXEC_TIMEOUT_MS, } from './ssh.ts';
import { projectIdMaskingWriter, } from './project-id-masking-writer.ts';
import {
  detachedRecordOfLine,
  detachedRunnerScript,
} from './run-commit-guest-runner.ts';
import {
  resolveGcloudTarget,
  targetSshArgs,
  type GcloudTarget,
} from './target.ts';

//region Constants

/**
 Milliseconds between two connection attempts after one broke off.
 */
const RECONNECT_DELAY_MS = 250;

/**
 Seconds between OpenSSH's own signs of life, which keep a silent streamed
 command's session from looking idle to a relay on the way.

 Measured against a silent Amazon Session Manager session with
 `ServerAliveInterval=30` and `ServerAliveCountMax=20` that held for 4,200
 seconds on this computer (`ssh-through-session.ts` on
 `feat/mvm-cli-aws-makes-reaches-and-ends-a-machine`), so this computer's
 firewall ends no silent connection as such, and against three silent Google
 Cloud sessions that broke off after 19 to 21 minutes on 2026-12-25, whose
 `gcloud compute ssh` call passed no keep-alive option.
 */
const STREAM_ALIVE_INTERVAL_SECONDS = 15;

/**
 Unanswered signs of life after which a streamed connection is taken as dead:
 three messages of fifteen seconds, so a dead connection is noticed within 45
 seconds while a silent command keeps its session open.
 */
const STREAM_ALIVE_COUNT_MAX = 3;

/**
 The OpenSSH options a streamed connection passes to keep a silent command's
 session alive and to notice a dead one.

 @example
 ```ts
 const options = streamSshKeepAliveOptions();
 ```
 */
export function streamSshKeepAliveOptions(): readonly string[] {
  return [
    '-o',
    `ServerAliveInterval=${String(STREAM_ALIVE_INTERVAL_SECONDS,)}`,
    '-o',
    `ServerAliveCountMax=${String(STREAM_ALIVE_COUNT_MAX,)}`,
  ];
}

/**
 Environment variable names naming mvm's own commands, which a guest connection
 does not need passed on.
 */
const HIDDEN_FROM_GUEST: readonly string[] = [
  GCLOUD_COMMAND_ENV,
  GCLOUD_NETWORK_ENV,
  GCLOUD_PROJECT_ENV,
  GCLOUD_SCP_COMMAND_ENV,
  GCLOUD_SSH_COMMAND_ENV,
  GCLOUD_ZONES_ENV,
];

//endregion Constants

//region Helpers

/**
 Removes mvm's own command variables before a spawned child inherits them.

 @returns a copy of this process's environment

 @example
 ```ts
 const env = environmentForConnection();
 ```
 */
function environmentForConnection(): NodeJS.ProcessEnv {
  /**
   Copy of this process's environment.
   */
  const env: NodeJS.ProcessEnv = { ...sshEnvironment(), };
  for (const name of HIDDEN_FROM_GUEST)
    delete env[name];
  return env;
}

/**
 One connection attempt's answer.
 */
type AttemptAnswer = {
  readonly sawEnd: boolean;
  readonly status: number;
};

/**
 Starts one connection attempt running the detached runner script.

 @param commandLine - guest shell line of the caller's command

 @param name - machine name without mvm's prefix

 @param offsets - byte offsets already shown to the caller

 @param onRecord - receiver of each complete framed record

 @param runId - run folder id shared by every attempt

 @param signal - abort signal ending the attempt when the caller is interrupted

 @param target - resolved machine and connection facts

 @returns whether the attempt saw END and its own exit status

 @example
 ```ts
 await runAttempt({ commandLine: 'true', name: 'dev', offsets: { error: 0, output: 0 }, onRecord: () => {}, runId: 'x', target });
 ```
 */
async function runAttempt({
  commandLine,
  name,
  offsets,
  onRecord,
  runId,
  signal,
  target,
}: {
  readonly commandLine: string;
  readonly name: string;
  readonly offsets: { readonly error: number; readonly output: number; };
  readonly onRecord: (record: ReturnType<typeof detachedRecordOfLine>,) => void;
  readonly runId: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
},): Promise<AttemptAnswer> {
  /**
   Script line of this attempt, with the offsets it starts reading from.
   */
  const shellLine = shellLineFromWords({
    osFamily: 'linux',
    words: [
      'sh',
      '-c',
      detachedRunnerScript(),
      'mvm-detached',
      runId,
      commandLine,
      String(offsets.output,),
      String(offsets.error,),
    ],
  },);
  /**
   How this attempt reaches the machine: over `ssh` itself when the account's
   runtime folder admits a kept connection's socket, else through `gcloud
   compute ssh` as before.
   */
  const way = ((await gcloudSocketFolder()) === NO_SOCKET_FOLDER)
    ? NO_DIRECT_WAY
    : directWay({
      name,
      target,
    },);
  /**
   Program and words of this attempt.
   */
  const [executable, ...args] = (way === NO_DIRECT_WAY)
    ? (() => {
      /**
       Gcloud command executable and leading words.
       */
      const [gcloudExecutable, ...leading] = gcloudCommand();
      return [
        gcloudExecutable,
        ...leading,
        'compute',
        'ssh',
        `${gcloudGuestAccountOf(target.machine
          .labels,)}@${VM_PREFIX}${name}`,
        ...targetSshArgs(target,),
        `--ssh-flag=ServerAliveInterval=${String(STREAM_ALIVE_INTERVAL_SECONDS,)}`,
        `--ssh-flag=ServerAliveCountMax=${String(STREAM_ALIVE_COUNT_MAX,)}`,
        `--command=${shellLine}`,
      ];
    })()
    : [
      ...gcloudOpenSshCommand({
        program: 'ssh',
        variable: GCLOUD_SSH_COMMAND_ENV,
      },),
      ...way.options,
      ...streamSshKeepAliveOptions(),
      '-o',
      'ControlPath=none',
      '-o',
      'BatchMode=yes',
      '-T',
      way.destination,
      '--',
      shellLine,
    ];
  /**
   Child process of this attempt.
   */
  const child = startProcess(
    executable,
    args,
    {
      env: environmentForConnection(),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Lines received so far from the child's standard output.
   */
  let pending = '';
  /**
   Whether the END record arrived, and the command status it carried.
   */
  const seen: { end: boolean; status: number; } = { end: false, status: 0, };
  /**
   Writes complete lines through the protocol parser.
   *
   * @param chunk - bytes just read
   */
  function readChunk(chunk: Buffer,): void {
    pending += chunk.toString('utf8',);
    for (;;) {
      /**
       Where the next line ends.
       */
      const newline = pending.indexOf('\n',);
      if (newline === (-1))
        return;
      /**
       One complete line.
       */
      const line = pending.slice(
        0,
        newline,
      ).replace(
        /\r$/,
        '',
      );
      pending = pending.slice(newline + 1,);
      /**
       Record this line holds, when it is one.
       */
      const record = detachedRecordOfLine(line,);
      if (record === undefined)
        continue;
      onRecord(record,);
      if (record.kind === 'end') {
        seen.end = true;
        seen.status = record.status;
      }
    }
  }
  child.stdout.on(
    'data',
    readChunk,
  );
  child.stderr.resume();
  /**
   Handler that kills the attempt when the caller is interrupted.
   */
  function onAbort(): void {
    child.kill('SIGKILL',);
  }
  signal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  if (signal?.aborted === true)
    onAbort();
  /**
   Child's exit status, resolved once.
   */
  const status = await new Promise<number>(function waitForExit(resolve,) {
    child.once(
      'error',
      function failed() {
        resolve(255,);
      },
    );
    child.once(
      'close',
      function closed(code,) {
        resolve(((typeof code) === 'number') ? code : 255,);
      },
    );
  },);
  signal?.removeEventListener(
    'abort',
    onAbort,
  );
  // A line without its newline at the end of a dead connection is discarded: its bytes are read again.
  return {
    sawEnd: seen.end,
    status: seen.end ? seen.status : status,
  };
}

//endregion Helpers

//region Streaming

/**
 Streams one guest command line on a machine, starting it detached in the guest
 and reconnecting from the last committed offsets whenever the connection drops.

 @param name - machine name without mvm's prefix

 @param signal - abort signal ending the attempt when the caller is interrupted

 @param target - resolved machine and connection facts

 @param words - guest command words, already wrapped in the disk-weight scope

 @returns the guest command's exit status, or
 {@link RUN_COMMIT_MACHINE_GONE_EXIT_STATUS} when the machine is gone

 @example
 ```ts
 const code = await streamDetachedGcloudCommand({ name: 'dev-01', target, words: ['sh', '-c', 'true'] });
 ```
 */
export async function streamDetachedGcloudCommand({
  name,
  signal,
  target,
  words,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
  readonly target: GcloudTarget;
  readonly words: readonly string[];
},): Promise<number> {
  /**
   Run folder id shared by every attempt of this call.
   */
  const runId = randomUUID()
    .replaceAll(
      '-',
      '',
    );
  /**
   Line the guest command's shell reads.
   */
  const commandLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Offsets of the bytes the caller was already shown, committed only with whole records.
   */
  const offsets = {
    error: 0,
    output: 0,
  };
  /**
   Masker on the guest command's standard output.
   */
  const stdoutMasker = projectIdMaskingWriter(target.project
    .id,);
  /**
   Masker on the guest command's standard error.
   */
  const stderrMasker = projectIdMaskingWriter(target.project
    .id,);
  /**
   When this streaming call started, against the exec bound.
   */
  const startedAt = Date.now();
  /**
   Last connection attempt's answer.
   */
  let answer: AttemptAnswer | undefined;
  for (;;) {
    if (signal?.aborted === true)
      break;
    /**
     Target this attempt uses, resolved again after a broken connection so a
     machine that is gone is named as such.
     */
    let attemptTarget = target;
    if (answer !== undefined) {
      try {
        // oxlint-disable-next-line no-await-in-loop -- one reconnect at a time
        attemptTarget = await resolveGcloudTarget({ name, },);
      }
      catch (error: unknown) {
        if (signal?.aborted === true)
          break;
        if (String(error,).includes('no Google Cloud machine is named',)) {
          process.stderr.write(`${runCommitMachineGoneSentence({
            fullName: `${VM_PREFIX}${name}`,
            provider: 'gcloud',
          })}\n`,);
          stdoutMasker.end(process.stdout,);
          stderrMasker.end(process.stderr,);
          return RUN_COMMIT_MACHINE_GONE_EXIT_STATUS;
        }
        throw error;
      }
    }
    // oxlint-disable-next-line no-await-in-loop -- one connection attempt at a time
    answer = await runAttempt({
      commandLine,
      name,
      offsets,
      onRecord(record,) {
        if ((record === undefined) || (record.kind === 'end'))
          return;
        if (record.kind === 'output') {
          stdoutMasker.write(
            record.bytes,
            process.stdout,
          );
          offsets.output += record.bytes.length;
          return;
        }
        stderrMasker.write(
          record.bytes,
          process.stderr,
        );
        offsets.error += record.bytes.length;
      },
      runId,
      ...(signal === undefined ? {} : { signal, }),
      target: attemptTarget,
    },);
    if ((answer.sawEnd) || (signal?.aborted === true))
      break;
    if ((Date.now() - startedAt) >= GCLOUD_EXEC_TIMEOUT_MS)
      throw new Error(`the command on ${VM_PREFIX}${name} did not finish within ${String(GCLOUD_EXEC_TIMEOUT_MS,)}ms`,);
    // oxlint-disable-next-line no-await-in-loop -- deliberate pause before reconnecting
    await wait(RECONNECT_DELAY_MS,);
  }
  stdoutMasker.end(process.stdout,);
  stderrMasker.end(process.stderr,);
  if (signal?.aborted === true)
    return 130;
  return ((answer !== undefined) && answer.sawEnd) ? answer.status : 1;
}

//endregion Streaming
