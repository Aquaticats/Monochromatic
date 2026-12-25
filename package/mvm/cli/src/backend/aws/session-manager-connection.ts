/**
 Reaching an AWS machine over SSH inside a Session Manager connection: the
 machine opens the connection from its side, so no port of it is open inward.
 `ssh` and `scp` start `aws ssm start-session` as their proxy command, which
 needs Amazon's Session Manager plugin. The plugin can outlive `ssh` when it
 holds a stream, so a supervisor ends the whole process group of `ssh`
 whenever `ssh` or this process ends.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';

import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  runToExit,
  type ExitedCommand,
} from '../../spawn.ts';
import { runProviderCommand, } from '../run-provider-command.ts';
import {
  awsCommand,
  awsProfile,
} from './config.ts';
import {
  awsKnownHostsPath,
  awsPrivateKeyPath,
} from './kept-on-this-computer.ts';
import {
  AWS_SCP_COMMAND_ENV,
  AWS_SESSION_PLUGIN_ENV,
  AWS_SSH_COMMAND_ENV,
  awsToolCommand,
} from './machine-settings.ts';
import { maskAwsText, } from './masking.ts';

//region The plugin

/**
 What a person does when the plugin is missing.
 */
export const SESSION_PLUGIN_REMEDY =
  'The aws backend reaches its machines through Amazon\'s Session Manager plugin, which is not installed: on Arch Linux install the AUR package aws-session-manager-plugin, elsewhere follow https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-install-plugin.html, and have `session-manager-plugin` on PATH.';

/**
 Longest asking the plugin for its version may take.
 */
const PLUGIN_ANSWER_MS = 60_000;

/**
 Refuses before anything is rented or reached when the plugin is not there.

 @throws {@link ExecutableNotFoundError} naming how to install it

 @example
 ```ts
 await requireSessionPlugin();
 ```
 */
export async function requireSessionPlugin(): Promise<void> {
  await runProviderCommand({
    args: ['--version',],
    command: awsToolCommand({
      example: 'session-manager-plugin',
      variable: AWS_SESSION_PLUGIN_ENV,
    },),
    deadlineMs: PLUGIN_ANSWER_MS,
    remedy: SESSION_PLUGIN_REMEDY,
  },);
}

//endregion The plugin

//region Connecting

/**
 Longest `ssh` waits for the session to open: a start of the `aws` command alone
 took 5 to 12 s on 2026-12-25 on a loaded computer.
 */
const CONNECT_TIMEOUT_SECONDS = 120;

/**
 Seconds between SSH's own signs of life, which keep a silent command's session
 from looking idle.
 */
const ALIVE_INTERVAL_SECONDS = 30;

/**
 Unanswered signs of life after which `ssh` gives up: ten minutes of silence
 from the machine.
 */
const ALIVE_COUNT_MAX = 20;

/**
 Word `ssh` replaces with the host, here the machine's id.
 */
const HOST_WORD = '%h';

/**
 Words `ssh` replaces with the port.
 */
const PORT_WORD = 'portNumber=%p';

/**
 The line `ssh` runs to carry its connection: `aws ssm start-session`. Every
 word is quoted for the shell `ssh` runs it in, and every `%` but the two
 `ssh` is to replace is doubled.

 @param region - region of the machine

 @returns the line

 @example
 ```ts
 awsProxyCommand('us-east-1');
 ```
 */
export function awsProxyCommand(region: string,): string {
  /**
   Profile every call names, or empty text.
   */
  const profile = awsProfile();
  return shellLineFromWords({
    osFamily: 'linux',
    words: [
      ...awsCommand(),
      'ssm',
      'start-session',
      '--target',
      HOST_WORD,
      '--document-name',
      'AWS-StartSSHSession',
      '--parameters',
      PORT_WORD,
      '--region',
      region,
      ...((profile === '') ? [] : [
        '--profile',
        profile,
      ]),
    ].map(function escapedForSsh(word,) {
      return ((word === HOST_WORD) || (word === PORT_WORD))
        ? word
        : word.replaceAll(
          '%',
          '%%',
        );
    },),
  },);
}

/**
 The options of every `ssh` and `scp` call.

 @param region - region of the machine

 @returns argument words
 */
function connectionOptions(region: string,): readonly string[] {
  return [
    '-F',
    '/dev/null',
    '-i',
    awsPrivateKeyPath(),
    ...[
      `UserKnownHostsFile=${awsKnownHostsPath()}`,
      'StrictHostKeyChecking=accept-new',
      'IdentitiesOnly=yes',
      'BatchMode=yes',
      'LogLevel=ERROR',
      `ConnectTimeout=${String(CONNECT_TIMEOUT_SECONDS,)}`,
      `ServerAliveInterval=${String(ALIVE_INTERVAL_SECONDS,)}`,
      `ServerAliveCountMax=${String(ALIVE_COUNT_MAX,)}`,
      `ProxyCommand=${awsProxyCommand(region,)}`,
    ].flatMap(function option(word,) {
      return [
        '-o',
        word,
      ];
    },),
  ];
}

/**
 Extra time the supervisor is given past the deadline before `runToExit` ends
 it itself, so the supervisor normally ends the whole group first.
 */
const SUPERVISOR_GRACE_MS = 5_000;

/**
 Program the supervisor runs: it starts the tool in a process group of its own,
 ends that group and itself with the tool's ending, and ends the group when its
 parent dies or the deadline passes.

 Written as text because it runs in a separate Node process whose command is
 this executable itself, with no file path that must survive bundling.
 */
const SUPERVISOR_SCRIPT = `
const { spawn } = require('node:child_process');
const [command, deadlineText, ...args] = process.argv.slice(1);
const deadlineMs = Number(deadlineText);
const parent = process.ppid;
const child = spawn(command, args, { detached: true, stdio: [0, 1, 2] });
const group = child.pid;
let ended = false;
function killGroup() {
  if (group !== undefined) {
    try { process.kill(-group, 'SIGKILL'); } catch {}
  }
}
function stop(signal) {
  if (ended) return;
  ended = true;
  killGroup();
  process.removeAllListeners(signal);
  process.kill(process.pid, signal);
}
process.on('SIGINT', () => stop('SIGINT'));
process.on('SIGTERM', () => stop('SIGTERM'));
const timer = setTimeout(() => {
  ended = true;
  killGroup();
  process.kill(process.pid, 'SIGKILL');
}, Math.max(0, deadlineMs));
const watch = setInterval(() => {
  if (process.ppid !== parent) {
    clearInterval(watch);
    clearTimeout(timer);
    ended = true;
    killGroup();
    process.exit(0);
  }
}, 20);
child.on('exit', (code, signal) => {
  clearInterval(watch);
  clearTimeout(timer);
  ended = true;
  killGroup();
  if (signal) process.kill(process.pid, signal);
  else process.exit(code === null ? 1 : code);
});
child.on('error', (error) => {
  clearInterval(watch);
  clearTimeout(timer);
  process.stderr.write(String((error && error.message) || error) + '\\n');
  process.exit(127);
});
`;

/**
 One run of `ssh` or `scp`. The shell that runs the proxy command is `sh`,
 whatever this account's login shell is, since the line is quoted for it.

 @param args - words after the options

 @param deadlineMs - longest it may take

 @param forwardStdin - whether it reads this process's standard input

 @param region - region of the machine

 @param tool - which program

 @returns status and both streams

 @example
 ```ts
 const ran = await runConnected({ args: ['ubuntu@i-0', 'true'], deadlineMs: 60_000, region: 'us-east-1', tool: 'ssh' });
 ```
 */
export async function runConnected({
  args,
  deadlineMs,
  forwardStdin = false,
  region,
  tool,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly forwardStdin?: boolean;
  readonly region: string;
  readonly tool: 'scp' | 'ssh';
},): Promise<ExitedCommand> {
  /**
   The program, or what a variable names instead.
   */
  const [executable, ...leading] = awsToolCommand({
    example: tool,
    variable: (tool === 'ssh') ? AWS_SSH_COMMAND_ENV : AWS_SCP_COMMAND_ENV,
  },);
  return await runToExit({
    args: [
      '-e',
      SUPERVISOR_SCRIPT,
      executable,
      String(deadlineMs,),
      ...leading,
      ...connectionOptions(region,),
      ...args,
    ],
    command: process.execPath,
    deadlineMs: deadlineMs + SUPERVISOR_GRACE_MS,
    env: { SHELL: '/bin/sh', },
    forwardStdin,
    notFoundRemedy: 'The aws backend needs an OpenSSH client (`ssh` and `scp`) on PATH.',
  },);
}

/**
 How one streamed `ssh` run ended.
 */
export type StreamedConnection = {
  /**
   Exit status the command reported, absent when a signal ended it.
   */
  readonly status?: number;
  /**
   Whether this connection's own deadline stopped it.
   */
  readonly timedOut: boolean;
};

/**
 Runs one `ssh` command whose output streams to this process's own as lines
 arrive, ending the whole process group of `ssh` when this run is interrupted or
 its deadline passes.

 @param args - words after the options

 @param deadlineMs - longest it may take

 @param region - region of the machine

 @param signal - abort signal that stops it when this run is interrupted

 @returns how it ended

 @example
 ```ts
 const ended = await runConnectedStreaming({ args: ['ubuntu@i-0', 'true'], deadlineMs: 60_000, region: 'us-east-1' });
 ```
 */
export async function runConnectedStreaming({
  args,
  deadlineMs,
  region,
  signal,
}: {
  readonly args: readonly string[];
  readonly deadlineMs: number;
  readonly region: string;
  readonly signal?: AbortSignal;
},): Promise<StreamedConnection> {
  /**
   The program, or what a variable names instead.
   */
  const [executable, ...leading] = awsToolCommand({
    example: 'ssh',
    variable: AWS_SSH_COMMAND_ENV,
  },);
  /**
   Child running the supervisor that carries this `ssh` call.
   */
  const child = startProcess(
    process.execPath,
    [
      '-e',
      SUPERVISOR_SCRIPT,
      executable,
      String(deadlineMs,),
      ...leading,
      ...connectionOptions(region,),
      ...args,
    ],
    {
      env: {
        ...process.env,
        SHELL: '/bin/sh',
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Whether this connection's own deadline, rather than an interrupt, stopped it.
   */
  const stopped = { deadline: false, };
  /**
   Text of a line not ended yet, so an identifier split across chunks stays whole.
   */
  const resting = { stderr: '', stdout: '', };
  /**
   Forwards complete lines through the AWS masking, keeping any partial tail.

   @param chunk - bytes that arrived

   @param rest - partial line from before

   @param sink - stream the lines go to

   @returns the new partial line
   */
  function forwardLines(
    chunk: Buffer,
    rest: string,
    sink: { write: (text: string,) => unknown; },
  ): string {
    /**
     Lines and the partial tail of this chunk.
     */
    const parts = `${rest}${chunk.toString('utf8',)}`.split('\n',);
    /**
     Text after the last newline.
     */
    const tail = parts.pop() ?? '';
    for (const line of parts)
      sink.write(`${maskAwsText(line)}\n`,);
    return tail;
  }
  child.stdout
    ?.on(
    'data',
    function streamedOut(chunk: Buffer,): void {
      resting.stdout = forwardLines(
        chunk,
        resting.stdout,
        process.stdout,
      );
    },
    );
  child.stderr
    ?.on(
    'data',
    function streamedErr(chunk: Buffer,): void {
      resting.stderr = forwardLines(
        chunk,
        resting.stderr,
        process.stderr,
      );
    },
    );
  /**
   Asks the supervisor to end `ssh`'s whole process group.
   */
  function stop(): void {
    child.kill('SIGTERM',);
  }
  signal?.addEventListener(
    'abort',
    stop,
    { once: true, },
  );
  if (signal?.aborted === true)
    stop();
  /**
   Timer that ends a command that outlives its bound.
   */
  const deadline = setTimeout(
    function stopStuckCommand(): void {
      stopped.deadline = true;
      stop();
    },
    deadlineMs,
  );
  /**
   What the close event carried.
   */
  const closed: readonly unknown[] = await new Promise<readonly unknown[]>(function awaitStream(
    resolve,
  ) {
    child.once(
      'close',
      function closedStream(code: unknown, endedBy: unknown,): void {
        resolve([
          code,
          endedBy,
        ],);
      },
    );
    child.once(
      'error',
      function failedToStart(): void {
        resolve([
          null,
          null,
        ],);
      },
    );
  },);
  clearTimeout(deadline,);
  signal?.removeEventListener(
    'abort',
    stop,
  );
  if (resting.stdout !== '')
    process.stdout
      .write(maskAwsText(resting.stdout,),);
  if (resting.stderr !== '')
    process.stderr
      .write(maskAwsText(resting.stderr,),);
  return {
    ...(((typeof closed[0]) === 'number') ? { status: closed[0], } : {}),
    timedOut: stopped.deadline,
  };
}

/**
 Exit status `ssh` gives a failure of its own.
 */
export const SSH_FAILED = 255;

/**
 Words that show a connection never stood, beside `ssh`'s own status.
 */
export const NEVER_CONNECTED: readonly string[] = [
  'An error occurred (',
  'banner exchange',
  'kex_exchange_identification',
  'UNKNOWN port',
  'Permission denied (publickey',
];

/**
 What `ssh` says when the session opened and nothing came through it.
 */
const NOTHING_CAME_THROUGH = 'timed out during banner exchange';

/**
 What `ssh` said, masked, after a line naming a firewall on this computer where
 its own words would send a person to the machine: a firewall that holds the
 plugin lets the session open and then nothing through.

 @param said - what `ssh` or `scp` wrote on standard error

 @returns the words to show

 @example
 ```ts
 connectionWords('Connection timed out during banner exchange');
 ```
 */
export function connectionWords(said: string,): string {
  /**
   Its words as they may be shown.
   */
  const masked = maskAwsText(said,);
  return said.includes(NOTHING_CAME_THROUGH,)
    ? `a firewall on this computer may hold session-manager-plugin (OpenSnitch: /var/log/opensnitchd.log): ${masked}`
    : masked;
}

//endregion Connecting
