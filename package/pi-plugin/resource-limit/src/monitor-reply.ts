/**
 Validate the protocol of scope_monitor.rs. Only a matching ready line can
 release a command. Loss of final evidence cannot make an approved command
 eligible for direct fallback.
 */

import type { Socket, } from 'node:net';
import { constants, } from 'node:os';
import { createInterface, } from 'node:readline';

import {
  ResourceSetupError,
  verifyBudget,
} from './cgroup.ts';
import type { ScopeLaunch, } from './command-scope.ts';
import { PROFILES, } from './profiles.ts';

//region Kernel evidence

/**
 One controller owns this state across setup, monitor output and process exit.
 */
export type MonitorReply = {
  readonly approved: () => boolean;
  readonly termination: () => { readonly signal?: string; };
  readonly diagnostic: () => string;
  readonly status: (otherwise: number,) => number;
  readonly exchange: (input: Exchange,) => Promise<void>;
};

/**
 Channel, expected launch identity and lifetime of the setup window.
 */
type Exchange = {
  readonly launch: ScopeLaunch;
  readonly socket: Socket;
  readonly signal: AbortSignal;
};

/**
 Create independent response handling for one transient unit.

 @returns protocol methods bound to this command's approval and final evidence

 @example
 ```ts
 const reply = createMonitorReply();
 ```
 */
export function createMonitorReply(): MonitorReply {
  /**
   Approval becomes permanent as soon as work might have started.
   Only a complete report adds a child status or a memory diagnostic.
   */
  const state: {
    started: boolean;
    message: string;
    code?: number;
    signalNumber?: number;
  } = {
    started: false,
    message: '',
  };

  /**
   Whether the launcher must preserve the result and never retry.

   @returns whether the controller sent permission to start
   */
  function approved(): boolean {
    return state.started;
  }

  /**
   A captured memory event, or an empty string when the cause is unknown.

   @returns diagnostic supported by observed counters
   */
  function diagnostic(): string {
    return state.message;
  }

  /**
   Prefer the actual child status over any later issue collecting the scope.

   @param otherwise - exit status of the systemd launcher

   @returns status seen by the shell
   */
  function status(otherwise: number,): number {
    return state.code ?? otherwise;
  }

  /**
   Return an actual terminating signal separately from a numeric shell exit.

   @returns recognized signal name only for a waitpid signal
   */
  function termination(): { readonly signal?: string; } {
    if (state.signalNumber === undefined) return {};
    for (const [name, number,] of Object.entries(constants.signals,)) {
      if (number === state.signalNumber) return { signal: name, };
    }
    return {};
  }

  /**
   A command failure alone is never evidence of an out-of-memory kill.

   @param line - single report from the approved monitor

   @param launch - expected nonce, resource profile and unit
   */
  function finish({
    line,
    launch,
  }: {
    readonly line: string;
    readonly launch: ScopeLaunch
  },): void {
    /**
     Data is the final message format of the native monitor.
     */
    const [kind, nonce, exit, signal, oom, kills, extra,] = line.split(' ',);
    if ((kind !== 'done') || (nonce !== launch.nonce)
      || (extra !== undefined)) return;
    if ((exit !== '-') && Number.isInteger(Number(exit,),)
      && (signal === '-'))
      state.code = Number(exit,);
    if ((exit === '-') && (Number(signal,) > 0)) {
      /**
       Bash represents a signal as 128 plus its number.
       */
      const SIGNAL_EXIT_OFFSET = 128;
      state.signalNumber = Number(signal,);
      state.code = SIGNAL_EXIT_OFFSET + Number(signal,);
    }
    if ((Number(kills,) > 0) && (Number(oom,) > 0)) {
      /**
       Fixed limit that applied when the kernel reported the kill.
       */
      const { profile, } = launch.invocation;
      state.message = `The Pi ${profile} scope recorded an out-of-memory kill with MemoryMax=${PROFILES[profile]
        .maxGiB} GiB. Reduce the memory needed by the command. The counters cannot identify which process was killed.`;
    }
  }

  /**
   Read the exact monitor greeting, verify actual child budgets and send the
   start reply at most once. Closing the socket before that reply cancels a late launch.

   @param launch - single expected scope and nonce

   @param socket - accepted private connection

   @param signal - lifetime of the setup decision

   @throws ResourceSetupError on a missing or inconsistent acknowledgement
   */
  async function exchange({
    launch,
    socket,
    signal,
  }: Exchange,): Promise<void> {
    /**
     A socket may fragment either message into arbitrarily many reads.
     */
    using lines = createInterface({
      input: socket,
      crlfDelay: Infinity,
    },);
    /**
     The monitor sends precisely one ready and at most one final line.
     */
    const incoming = lines[Symbol.asyncIterator]();
    /**
     The observed kernel path is part of the greeting.
     */
    const hello = await incoming.next();
    if ((hello.done === true) || (hello.value !== `ready ${launch.nonce} ${launch.invocation
      .profile} ${launch.group}`))
      throw new ResourceSetupError(`Pi received an invalid monitor acknowledgement for ${launch.unit}.`,);
    if (launch.invocation
      .profile
      !== 'session')
      await verifyBudget({
        group: launch.group,
        profile: launch.invocation
          .profile,
      },);
    signal.throwIfAborted();
    if (state.started || socket.destroyed)
      throw new ResourceSetupError(`The monitor connection for ${launch.unit} cannot start a command.`,);
    // No asynchronous operation may intervene between this decision and the write.
    state.started = true;
    socket.write(`start ${launch.nonce}\n`,);
    /**
     Missing evidence leaves the systemd exit status authoritative.
     */
    const report = await incoming.next();
    if (report.done !== true) finish({
      line: report.value,
      launch,
    },);
  }
  return {
    approved,
    diagnostic,
    termination,
    status,
    exchange,
  };
}

//endregion Kernel evidence
