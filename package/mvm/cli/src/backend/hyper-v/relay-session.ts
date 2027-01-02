/**
 One live relay SSH session to the host, started on demand and ended by its
 process number.
 */

import { spawn as startProcess, } from 'node:child_process';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import { hostReach, } from '../hosts/host-address-that-answers.ts';
import { HostNoAnswerError, } from '../hosts/host-command-errors.ts';
import {
  hostCommandTimeoutMs,
  hostSshCommand,
} from '../hosts/ssh-command.ts';
import { runHostPowerShell, } from './operations.ts';
import {
  NO_RELAY_LISTENING,
  parseRelayListening,
  relayScript,
  type RelayListening,
} from './relay-script.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds between checks for the relay listening line.
 */
const RELAY_START_POLL_MILLISECONDS = 50;

/**
 Milliseconds to wait after ending the relay session child.
 */
const RELAY_EXIT_WAIT_MILLISECONDS = 200;

/**
 Milliseconds a relay starts within before it is taken as unready.
 */
const RELAY_START_MILLISECONDS = 20_000;

/**
 How many times a relay start is tried before giving up.
 */
const RELAY_START_ATTEMPTS = 3;

/**
 One live relay SSH session to the host: the child process holding it and the
 port the guest's SSH can be reached on.

 @example
 ```ts
 await using relay = await startRelay({ alias: 'x13-win', guestAddress: '127.0.0.1' });
 ```
 */
export type HyperVRelay = AsyncDisposable & {
  /**
   Whether the SSH session holding the relay is still running.
   */
  readonly alive: () => boolean;
  /**
   Loopback port the relay listens on.
   */
  readonly port: number;
  /**
   Process number of the relay on the host.
   */
  readonly pid: number;
  /**
   Host alias.
   */
  readonly alias: string;
};

/**
 Ends one relay process on the host that this call started, by the process
 number its own first line named.

 @param alias - SSH alias of the host

 @param pid - relay process number on the host
 */
async function stopRemoteRelay({
  alias,
  pid,
}: {
  readonly alias: string;
  readonly pid: number;
},): Promise<void> {
  try {
    await runHostPowerShell({
      alias,
      deadlineMs: 10_000,
      script: `$mvmRelay = Get-Process -Id ${String(pid,)} -ErrorAction SilentlyContinue; if ($null -ne $mvmRelay) { Stop-Process -Id ${String(pid,)} -Force -ErrorAction SilentlyContinue }`,
    },);
  }
  catch (error: unknown) {
    l.debug(`stopping relay process ${String(pid,)} on host ${alias} failed: ${caughtValueText(error,)}`,);
  }
}

/**
 Starts one relay session on the host and waits until it reports listening.

 @param alias - SSH alias of the host

 @param guestAddress - guest address the relay reaches

 @returns the live relay

 @example
 ```ts
 await using relay = await startRelay({ alias: 'x13-win', guestAddress: '172.24.16.42' });
 ```
 */
export async function startRelay({
  alias,
  guestAddress,
}: {
  readonly alias: string;
  readonly guestAddress: string;
},): Promise<HyperVRelay> {
  /**
   Command mvm runs for ssh to the host.
   */
  const [program, ...leading] = hostSshCommand();
  /**
   What reaching the host's address came to.
   */
  const reach = await hostReach({
    alias,
    deadlineMs: hostCommandTimeoutMs(),
  },);
  if ((reach.kind === 'none-answered') || (reach.kind === 'aborted')) {
    throw new HostNoAnswerError({
      alias,
      timeoutMs: hostCommandTimeoutMs(),
    },);
  }
  /**
   Marker when no attempt answered an error yet.
   */
  const noError = Symbol('relay attempt error absent');
  /**
   Last error an attempt answered, or the marker.
   */
  const attemptState: { lastError: Error | typeof noError } = { lastError: noError };
  for (let attempt = 1; attempt <= RELAY_START_ATTEMPTS; attempt += 1) {
    /**
     Script this attempt runs.
     */
    const script = relayScript({ guestAddress, },);
    /**
     Child holding the relay session.
     */
    const child = startProcess(
      program,
      [
        ...leading,
        ...(reach.options ?? []),
        '-o',
        'BatchMode=yes',
        '-o',
        'ConnectTimeout=10',
        '-T',
        alias,
        'powershell',
        '-NoProfile',
        '-NonInteractive',
        '-Command',
        '-',
      ],
      {
        stdio: [
          'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    child.stdin
      .on(
      'error',
      function ignoreStdinError(): void {
        // The script is written at once; a closed stdin pipe needs no report.
      },
      );
    child.stdin
      .end(script,);
    /**
     Whether this child still lives.
     */
    let running = true;
    child.once(
      'exit',
      function ended() {
        running = false;
      },
    );
    /**
     Text stdout has produced so far.
     */
    let stdout = '';
    /**
     Text stderr has produced so far.
     */
    let stderr = '';
    /**
     Whether the relay has printed its listening line, so later stderr is a
     live relay error mvm shows rather than a start failure it reports itself.
     */
    let relayListening = false;
    child.stdout
      .on(
      'data',
      function got(chunk: Buffer,) {
        stdout += chunk.toString('utf8',);
      },
      );
    child.stderr
      .on(
      'data',
      function got(chunk: Buffer,) {
        /**
         One chunk of relay standard error.
         */
        const text = chunk.toString('utf8',);
        stderr += text;
        if (relayListening) {
          process
            .stderr
            .write(text,);
        }
      },
      );
    /**
     When this attempt's wait ends.
     */
    const startedAt = Date.now();
    /**
     Port and pid once the relay reported listening.
     */
    let listening: RelayListening | typeof NO_RELAY_LISTENING = NO_RELAY_LISTENING;
    while ((Date.now() - startedAt) < RELAY_START_MILLISECONDS) {
      listening = parseRelayListening(stdout,);
      if (listening !== NO_RELAY_LISTENING) {
        relayListening = true;
        break;
      }
      if (!running)
        break;
      // oxlint-disable-next-line no-await-in-loop -- bounded wait for the relay's own line
      await wait(RELAY_START_POLL_MILLISECONDS,);
    }
    if (listening !== NO_RELAY_LISTENING) {
      /**
       The relay process this call started.
       */
      const relayPid = listening.pid;
      return {
        alias,
        async [Symbol.asyncDispose](): Promise<void> {
          if (running) {
            child.kill('SIGTERM',);
            await wait(RELAY_EXIT_WAIT_MILLISECONDS,);
          }
          if (running) {
            child.kill('SIGKILL',);
            await wait(RELAY_EXIT_WAIT_MILLISECONDS,);
          }
          await stopRemoteRelay({
            alias,
            pid: relayPid,
          },);
        },
        alive: function alive(): boolean {
          return running;
        },
        pid: relayPid,
        port: listening.port,
      };
    }
    if (running) {
      child.kill('SIGKILL',);
      // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
      await wait(100,);
    }
    attemptState.lastError = new Error(`relay did not listen: ${stderr.trim()}${stdout.trim()}`,);
  }
  throw new Error(`could not start a relay to the guest on host ${alias}: ${(attemptState.lastError === noError) ? 'no answer' : attemptState.lastError
    .message}`,);
}
