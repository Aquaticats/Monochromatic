/**
 One SSH attempt of the detached Google Cloud stream: it runs the guest runner
 script, parses its framed records, and keeps the child's exit status and last
 standard-error lines for the stream around it.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import {
  GCLOUD_SSH_COMMAND_ENV,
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
import {
  detachedRecordOfLine,
  detachedRunnerScript,
  NOT_A_DETACHED_RECORD,
} from './run-commit-guest-runner.ts';
import {
  lastStderrLines,
  streamSshKeepAliveOptions,
} from './run-commit-detached-settings.ts';
import {
  targetSshArgs,
  type GcloudTarget,
} from './target.ts';

//region Constants

/**
 Seconds between OpenSSH's own signs of life, kept in step with the settings
 module's options for the fallback `gcloud compute ssh` flags.
 */
const KEEP_ALIVE_INTERVAL_SECONDS = 15;

/**
 Unanswered signs of life before a connection is taken as dead, kept in step
 with the settings module's options.
 */
const KEEP_ALIVE_COUNT_MAX = 3;

/**
 Characters of child standard error kept while one attempt runs.
 */
const ATTEMPT_STDERR_CHARACTERS = 8_000;

//endregion Constants

//region Shapes

/**
 One connection attempt's answer.
 */
export type AttemptAnswer = {
  readonly sawEnd: boolean;
  readonly sawRecord: boolean;
  readonly status: number;
  readonly stderrTail: string;
};

//endregion Shapes

//region Helpers

/**
 The environment of one connection attempt: this process's environment with a
 POSIX shell for OpenSSH's `ProxyCommand`.

 @returns the environment

 @example
 ```ts
 const env = environmentForConnection();
 ```
 */
function environmentForConnection(): NodeJS.ProcessEnv {
  return { ...sshEnvironment(), };
}

/**
 Program and words of one attempt: `ssh` itself where the runtime folder helps
 open the kept connection's socket, else `gcloud compute ssh`.

 @param name - machine name without mvm's prefix

 @param shellLine - guest shell line to run

 @param target - resolved machine and connection facts

 @returns executable and its arguments

 @example
 ```ts
 await connectionCommand({ name: 'dev-01', shellLine: "'sh' '-c' 'true'", target });
 ```
 */
async function connectionCommand({
  name,
  shellLine,
  target,
}: {
  readonly name: string;
  readonly shellLine: string;
  readonly target: GcloudTarget;
},): Promise<readonly [
  string,
  ...string[]
]> {
  /**
   How this attempt reaches the machine.
   */
  const way = ((await gcloudSocketFolder()) === NO_SOCKET_FOLDER)
    ? NO_DIRECT_WAY
    : await directWay({
      name,
      target,
    },);
  if (way === NO_DIRECT_WAY) {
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
      `--ssh-flag=ServerAliveInterval=${String(KEEP_ALIVE_INTERVAL_SECONDS,)}`,
      `--ssh-flag=ServerAliveCountMax=${String(KEEP_ALIVE_COUNT_MAX,)}`,
      `--command=${shellLine}`,
    ];
  }
  return [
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
}

//endregion Helpers

//region One attempt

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
 await runDetachedAttempt({ commandLine: 'true', name: 'dev', offsets: { error: 0, output: 0 }, onRecord: () => {}, runId: 'x', target });
 ```
 */
export async function runDetachedAttempt({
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
  readonly offsets: {
    readonly error: number;
    readonly output: number
  };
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
   Program and words of this attempt.
   */
  const [executable, ...args] = await connectionCommand({
    name,
    shellLine,
    target,
  },);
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
   Mutable reading state of this attempt.
   */
  const reading: {
    pending: string;
    stderrText: string
  } = {
    pending: '',
    stderrText: '',
  };
  /**
   Whether any record arrived, whether END arrived, and the command status it
   carried.
   */
  const seen: {
    end: boolean;
    record: boolean;
    status: number
  } = {
    end: false,
    record: false,
    status: 0,
  };
  /**
   Writes complete lines through the protocol parser.

   @param chunk - bytes just read
   */
  function readChunk(chunk: Buffer,): void {
    reading.pending += chunk.toString('utf8',);
    for (;;) {
      /**
       Where the next line ends.
       */
      const newline = reading.pending
        .indexOf('\n',);
      if (newline === (-1))
        return;
      /**
       One complete line, without a trailing carriage return.
       */
      const withoutReturn = reading.pending
        .slice(
        0,
        newline,
        );
      /**
       The line without its trailing carriage return, when it has one.
       */
      const line = withoutReturn.endsWith('\r',)
        ? withoutReturn.slice(
          0,
          -1,
        )
        : withoutReturn;
      reading.pending = reading.pending
        .slice(newline + 1,);
      /**
       Record this line holds, when it is one.
       */
      const record = detachedRecordOfLine(line,);
      if (record === NOT_A_DETACHED_RECORD)
        continue;
      seen.record = true;
      onRecord(record,);
      if (record.kind === 'end') {
        seen.end = true;
        seen.status = record.status;
      }
    }
  }
  child.stdout
    .on(
    'data',
    readChunk,
    );
  child.stderr
    .on(
    'data',
    function keepStderr(chunk: Buffer,) {
      reading.stderrText = (reading.stderrText + chunk.toString('utf8',))
        .slice(-ATTEMPT_STDERR_CHARACTERS,);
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
  // oxlint-disable-next-line promise/avoid-new -- a child process reports its end through an event; this bridge resolves once, which PP1 allows at a callback-API boundary.
  const status = await new Promise<number>(function waitForExit(resolve,) {
    child.once(
      'error',
      function failed(error: unknown,) {
        reading.stderrText += `\n${String(error,)}`;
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
    stderrTail: lastStderrLines(reading.stderrText,),
  };
}

//endregion One attempt
