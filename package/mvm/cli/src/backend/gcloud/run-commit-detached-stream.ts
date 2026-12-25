/**
 Streaming one guest command line on a Google Cloud machine so that a dropped
 connection neither kills the command nor loses its output.

 The command starts in the guest under `./run-commit-guest-runner.ts`; this
 module opens one connection attempt at a time, reads its framed records,
 commits each chunk's bytes and offsets only once the chunk reached the caller,
 and connects again from the last committed offsets when an attempt ends
 without the command's `END` record. Before a reconnect it looks the machine up;
 a machine that is gone ends the run with
 `RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` and a sentence naming it. A connection
 that carries no record for a bounded time gives up with SSH's last words and
 `RUN_COMMIT_NO_RECORD_EXIT_STATUS` or `RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS`.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { randomUUID, } from 'node:crypto';

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_NO_RECORD_EXIT_STATUS,
  connectionLostSentence,
  noRecordSentence,
} from '../run-commit/connection-gave-up.ts';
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
import { maskGcloudText, } from './masking.ts';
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
 Milliseconds between the first two connection attempts after one broke off;
 each later pause doubles up to {@link RECONNECT_MAX_DELAY_MS}.
 */
const RECONNECT_DELAY_MS = 250;

/**
 Longest pause between two connection attempts.
 */
const RECONNECT_MAX_DELAY_MS = 5_000;

/**
 Environment variable overriding the bounded time without a record before the
 stream gives up, in milliseconds, for tests; invalid or non-positive values
 keep the default.
 */
export const GCLOUD_STREAM_GIVE_UP_ENV = 'MVM_GCLOUD_STREAM_GIVE_UP_MS';

/**
 Bounded time without a record before the stream gives up, in milliseconds.

 Two minutes matches the measured SSH readiness bound of 120 seconds
 (31.335 s first answer times 3.8, `run-commit-ssh-ready.ts`): once the machine
 answers readiness, a stream attempt that carries no record for that long is
 not waited on for ever.
 */
const STREAM_GIVE_UP_MS = 120_000;

/**
 Reads the bounded time without a record from {@link GCLOUD_STREAM_GIVE_UP_ENV}
 or the default.

 @returns milliseconds

 @example
 ```ts
 streamGiveUpMs(); // 120_000 without the variable
 ```
 */
export function streamGiveUpMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[GCLOUD_STREAM_GIVE_UP_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : STREAM_GIVE_UP_MS;
}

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
 Keeps the last lines of one attempt's standard error, bounded in lines and
 characters, for a final give-up message.

 @param text - standard error read so far

 @returns its last non-empty lines

 @example
 ```ts
 lastStderrLines('a\nb\n'); // 'a\nb'
 ```
 */
export function lastStderrLines(text: string,): string {
  /**
   Non-empty trimmed lines.
   */
  const lines = text.split('\n',)
    .map(function trimmed(line,) {
      return line.trimEnd();
    },)
    .filter(function present(line,) {
      return line.trim() !== '';
    },);
  return lines.slice(-8,)
    .join('\n',)
    .slice(-2_000,);
}

/**
 One connection attempt's answer.
 */
type AttemptAnswer = {
  readonly sawEnd: boolean;
  readonly sawRecord: boolean;
  readonly status: number;
  readonly stderrTail: string;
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
   Whether any record arrived, whether END arrived, and the command status it
   carried.
   */
  const seen: { end: boolean; record: boolean; status: number; } = {
    end: false,
    record: false,
    status: 0,
  };
  /**
   Standard error of the child, kept bounded for the final give-up message.
   */
  let stderrText = '';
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
      seen.record = true;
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
  child.stderr.on(
    'data',
    function keepStderr(chunk: Buffer,) {
      stderrText = (stderrText + chunk.toString('utf8',)).slice(-8_000,);
    },
  );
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
      function failed(error: unknown,) {
        stderrText += `\n${String(error,)}`;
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
    sawRecord: seen.record,
    status: seen.end ? seen.status : status,
    stderrTail: lastStderrLines(stderrText,),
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

 @returns the guest command's exit status, or a status of this stream when the
 machine is gone or the connection gave up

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
   Full name the provider knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Bounded time without a record before this call gives up.
   */
  const giveUpMs = streamGiveUpMs();
  /**
   When this streaming call started, against the exec bound.
   */
  const startedAt = Date.now();
  /**
   When the last record of any attempt arrived, or when this call started.
   */
  let lastRecordAt = startedAt;
  /**
   Whether any attempt carried a record at all.
   */
  let sawAnyRecord = false;
  /**
   Last non-empty standard error lines SSH wrote.
   */
  let lastSshWords = '';
  /**
   Whether the one break-off line and the one stood-again line were written.
   */
  const told = { brokeOff: false, stoodAgain: false, };
  /**
   Pause before the next attempt, growing after each failed attempt.
   */
  let reconnectDelayMs = RECONNECT_DELAY_MS;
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
            fullName,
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
        if (record === undefined)
          return;
        lastRecordAt = Date.now();
        sawAnyRecord = true;
        reconnectDelayMs = RECONNECT_DELAY_MS;
        if (record.kind === 'ready') {
          if (told.brokeOff && (!told.stoodAgain)) {
            process.stderr.write(`mvm: connection to ${fullName} stands again\n`,);
            told.stoodAgain = true;
          }
          return;
        }
        if (record.kind === 'end')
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
    if (answer.stderrTail !== '')
      lastSshWords = answer.stderrTail;
    /**
     Milliseconds since a record last reached this call (or since it started).
     */
    const withoutRecordMs = Date.now() - lastRecordAt;
    if (withoutRecordMs >= giveUpMs) {
      /**
       SSH's last words, masked for the project id.
       */
      const maskedWords = (lastSshWords === '')
        ? ''
        : maskGcloudText({
          project: target.project
            .id,
          text: lastSshWords,
        },);
      if (!sawAnyRecord) {
        process.stderr.write(`${noRecordSentence({
          fullName,
          giveUpMs,
          sshWords: maskedWords,
        })}\n`,);
        stdoutMasker.end(process.stdout,);
        stderrMasker.end(process.stderr,);
        return RUN_COMMIT_NO_RECORD_EXIT_STATUS;
      }
      process.stderr.write(`${connectionLostSentence({
        fullName,
        giveUpMs,
        sshWords: maskedWords,
      })}\n`,);
      stdoutMasker.end(process.stdout,);
      stderrMasker.end(process.stderr,);
      return RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS;
    }
    if (!told.brokeOff) {
      process.stderr.write(`mvm: connection to ${fullName} broke off; reconnecting\n`,);
      told.brokeOff = true;
      told.stoodAgain = false;
    }
    if ((Date.now() - startedAt) >= GCLOUD_EXEC_TIMEOUT_MS)
      throw new Error(`the command on ${fullName} did not finish within ${String(GCLOUD_EXEC_TIMEOUT_MS,)}ms`,);
    // oxlint-disable-next-line no-await-in-loop -- deliberate growing pause before reconnecting
    await wait(reconnectDelayMs,);
    reconnectDelayMs = Math.min(reconnectDelayMs * 2, RECONNECT_MAX_DELAY_MS,);
  }
  stdoutMasker.end(process.stdout,);
  stderrMasker.end(process.stderr,);
  if (signal?.aborted === true)
    return 130;
  return ((answer !== undefined) && answer.sawEnd) ? answer.status : 1;
}

//endregion Streaming
