/**
 Validate the protocol of scope_monitor.rs. Only a matching ready line can
 release a command. Loss of final evidence cannot make an approved command
 eligible for direct fallback.
 */

import type { Socket, } from 'node:net';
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
export class MonitorReply {
  /**
   True from the point at which user work might have started.
   */
  #approved = false;
  /**
   Empty until the monitor supplies affirmative memory evidence.
   */
  #diagnostic = '';
  /**
   Set by the monitor when the requested command exited normally.
   */
  #reportedCode: number | undefined;
  /**
   The signal that ended the requested program, if observed.
   */
  #signal: number | undefined;

  /**
   Whether the launcher must preserve the result and never retry.

   @returns whether the controller sent permission to start
   */
  get approved(): boolean {
    return this.#approved;
  }

  /**
   A captured memory event, or an empty string when the cause is unknown.

   @returns diagnostic supported by observed counters
   */
  get diagnostic(): string {
    return this.#diagnostic;
  }

  /**
   Preserve an observed signal even when the launcher itself exited normally.

   @returns signal number read from the monitor
   */
  get signal(): number | undefined {
    return this.#signal;
  }

  /**
   Prefer the actual child status over any later issue collecting the scope.

   @param otherwise - exit status of the systemd launcher

   @returns status seen by the shell
   */
  status(otherwise: number,): number {
    return this.#reportedCode ?? otherwise;
  }

  /**
   A command failure alone is never evidence of an out-of-memory kill.

   @param line - single report from the approved monitor

   @param launch - expected nonce, resource profile and unit
   */
  #finish({ line, launch, }: { readonly line: string; readonly launch: ScopeLaunch; },): void {
    /**
     Data is the final message format of the native monitor.
     */
    const [kind, nonce, exit, signal, oom, kills, extra,] = line.split(' ',);
    if ((kind !== 'done') || (nonce !== launch.nonce) || (extra !== undefined)) return;
    if ((exit !== '-') && Number.isInteger(Number(exit,),) && (signal === '-'))
      this.#reportedCode = Number(exit,);
    if ((exit === '-') && (Number(signal,) > 0)) {
      this.#signal = Number(signal,);
      /**
       Bash represents a signal as 128 plus its number.
       */
      const SIGNAL_EXIT_OFFSET = 128;
      this.#reportedCode = SIGNAL_EXIT_OFFSET + this.#signal;
    }
    if ((Number(kills,) > 0) && (Number(oom,) > 0)) {
      /**
       Fixed limit that applied when the kernel reported the kill.
       */
      const { profile, } = launch.invocation;
      this.#diagnostic = `The Pi ${profile} scope recorded an out-of-memory kill with MemoryMax=${PROFILES[profile].maxGiB} GiB. Reduce the memory needed by the command. The counters cannot identify which process was killed.`;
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
  async exchange({
    launch,
    socket,
    signal,
  }: {
    readonly launch: ScopeLaunch;
    readonly socket: Socket;
    readonly signal: AbortSignal;
  },): Promise<void> {
    /**
     A socket may fragment either message into arbitrarily many reads.
     */
    using lines = createInterface({ input: socket, crlfDelay: Infinity, },);
    /**
     The monitor sends precisely one ready and at most one final line.
     */
    const incoming = lines[Symbol.asyncIterator]();
    /**
     The observed kernel path is part of the greeting.
     */
    const hello = await incoming.next();
    if ((hello.done === true) || (hello.value !== `ready ${launch.nonce} ${launch.invocation.profile} ${launch.group}`))
      throw new ResourceSetupError(`Pi received an invalid monitor acknowledgement for ${launch.unit}.`,);
    if (launch.invocation.profile !== 'session')
      await verifyBudget({ group: launch.group, profile: launch.invocation.profile, },);
    signal.throwIfAborted();
    if (this.#approved || socket.destroyed)
      throw new ResourceSetupError(`The monitor connection for ${launch.unit} cannot start a command.`,);
    // No asynchronous operation may intervene between this decision and the write.
    this.#approved = true;
    socket.write(`start ${launch.nonce}\n`,);
    /**
     Missing evidence leaves the systemd exit status authoritative.
     */
    const report = await incoming.next();
    if (report.done !== true) this.#finish({ line: report.value, launch, },);
  }
}

//endregion Kernel evidence
