/**
 Opens plain TCP connections to every address of a host name beside each other
 and answers the first that stands, asking the name again within the deadline
 while none stands.

 @module
 */

import {
  connect as connectSocket,
} from 'node:net';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  type HostAddress,
  type HostAddressFamily,
  lookupHostAddressesOfName,
} from './host-address-lookup.ts';

//region Constants

/**
 Returned when no address of a host name answered before the deadline.
 */
export const NO_HOST_ADDRESS_ANSWERED: unique symbol = Symbol('the TCP attempts all failed or ran out of time, so ssh must not start',);

/**
 Returned when the resolver found no entries for the host name at all, so `ssh`
 itself asks the name as it did before.
 */
export const HOST_NAME_HAS_NO_ADDRESS: unique symbol = Symbol('resolver found zero entries for this queried machine label',);

/**
 Milliseconds between two questions of one name while no address answers.

 Node's own family autodetection moves to its next address at
 `net.getDefaultAutoSelectFamilyAttemptTimeout()`, measured 500 ms on this
 computer (Node v26.15.1). Asking a name again takes the same pace, so a name
 whose addresses refuse is not asked in a tight loop.
 */
const LOOKUP_AGAIN_INTERVAL_MS = 500;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Types

/**
 What one TCP connection attempt is given.
 */
export type HostAddressAttempt = {
  readonly address: string;
  readonly family: HostAddressFamily;
  readonly port: number;
  readonly signal: AbortSignal;
};

/**
 Asks the resolver which addresses a host name has.

 @param hostname - name to look up

 @returns the addresses, empty when the name has none
 */
export type HostAddressLookup = (hostname: string,) => Promise<readonly HostAddress[]>;

/**
 Opens one TCP connection to one address, resolving when it stands and rejecting
 when it does not or the signal ends the attempt.

 @param attempt - address, port and stop signal

 @returns when the connection stands
 */
export type HostAddressOpen = (attempt: HostAddressAttempt,) => Promise<void>;

//endregion Types

//region Connecting

/**
 Opens one plain TCP connection to one address, ending it when the signal says
 so or after it stands or fails.

 @param address - address to connect to

 @param family - address family of that address

 @param port - TCP port to connect to

 @param signal - stop signal of this attempt

 @throws Error when the address refused, the connection failed, or the attempt was stopped
 */
async function openTcpConnection({
  address,
  family,
  port,
  signal,
}: HostAddressAttempt,): Promise<void> {
  if (signal.aborted)
    throw new Error(`the connection attempt to ${address} was already stopped`,);
  /**
   Settles once this attempt stands or fails.
   */
  const attempt = Promise.withResolvers<void>();
  /**
   The TCP socket trying this address.
   */
  const socket = connectSocket({
    autoSelectFamily: false,
    family,
    host: address,
    port,
  },);
  /**
   Ends a connection that was never made when the call is done.
   */
  function onAbort(): void {
    socket.destroy();
    attempt.reject(new Error(`the connection attempt to ${address} was stopped`,),);
  }
  /**
   Stops listening for a stop once this attempt settled.
   */
  function stopListening(): void {
    signal.removeEventListener(
      'abort',
      onAbort,
    );
  }
  socket.once(
    'connect',
    function connected(): void {
      stopListening();
      socket.destroy();
      attempt.resolve();
    },
  );
  socket.once(
    'error',
    function failed(error: Error,): void {
      stopListening();
      socket.destroy();
      attempt.reject(error,);
    },
  );
  signal.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  await attempt.promise;
}

/**
 Waits for a lookup, naming the wait as settled once the lookup ends.

 @param work - lookup to wait for

 @returns the settled word
 */
async function viewAsSettled(work: Promise<readonly HostAddress[]>,): Promise<'settled'> {
  await work;
  return 'settled';
}

/**
 Waits for an answer, naming the wait as answered once an address stands.

 @param answered - promise that resolves when an address stands

 @returns the answered word
 */
async function viewAsAnswered(
  answered: Promise<string | typeof NO_HOST_ADDRESS_ANSWERED | typeof HOST_NAME_HAS_NO_ADDRESS>,
): Promise<'answered'> {
  await answered;
  return 'answered';
}

/**
 Opens plain TCP connections to every new address of a host name beside each
 other and answers the first that stands, asking the name again within the
 deadline while none stands.

 @param deadlineMs - longest this may take

 @param hostname - host name to ask

 @param lookup - resolver, the system's when absent

 @param open - connection opener, a plain TCP socket when absent

 @param port - TCP port to connect to

 @param signal - abort signal that stops the probe

 @returns the address that stood, {@link NO_HOST_ADDRESS_ANSWERED}, or
 {@link HOST_NAME_HAS_NO_ADDRESS}

 @example
 ```ts
 const address = await answeringAddressOfName({ hostname: 'a-host', port: 22, deadlineMs: 15_000 });
 ```
 */
export async function answeringAddressOfName({
  deadlineMs,
  hostname,
  lookup = lookupHostAddressesOfName,
  open = openTcpConnection,
  port,
  signal,
}: {
  readonly deadlineMs: number;
  readonly hostname: string;
  readonly lookup?: HostAddressLookup;
  readonly open?: HostAddressOpen;
  readonly port: number;
  readonly signal?: AbortSignal;
},): Promise<string | typeof NO_HOST_ADDRESS_ANSWERED | typeof HOST_NAME_HAS_NO_ADDRESS> {
  if ((signal?.aborted) === true)
    return NO_HOST_ADDRESS_ANSWERED;
  /**
   When every attempt and every question ends.
   */
  const deadlineAt = Date.now() + deadlineMs;
  /**
   Stops every connection attempt still standing when one answer arrives.
   */
  const stop = new AbortController();
  /**
   Resolves once with the address that stood, or with no answer.
   */
  const answered = Promise.withResolvers<string | typeof NO_HOST_ADDRESS_ANSWERED | typeof HOST_NAME_HAS_NO_ADDRESS>();
  /**
   Whether an answer or the deadline already settled this probe, how the last
   question of the name ended, and the addresses that question named.
   */
  const state: {
    addresses: readonly HostAddress[];
    outcome: 'answered' | 'expired' | 'settled';
    settled: boolean
  } = {
    addresses: [],
    outcome: 'expired',
    settled: false,
  };
  /**
   Addresses this probe already tried, each once, and whether the resolver ever
   named any address.
   */
  const tried = new Set<string>();
  /**
   Whether the resolver named any address at all.
   */
  const named = { any: false, };
  /**
   Settles this probe once.

   @param value - address that stood, or a no-answer sentinel
   */
  function settle(value: string | typeof NO_HOST_ADDRESS_ANSWERED | typeof HOST_NAME_HAS_NO_ADDRESS,): void {
    if (state.settled)
      return;
    state.settled = true;
    stop.abort();
    answered.resolve(value,);
  }
  /**
   Settles this probe with no answer when the call's signal fires.
   */
  function onAbort(): void {
    settle(NO_HOST_ADDRESS_ANSWERED,);
  }
  signal?.addEventListener(
    'abort',
    onAbort,
    { once: true, },
  );
  /**
   Stops attempts and forgets the signal when this scope ends.
   */
  using _cleanup = {
    [Symbol.dispose](): void {
      stop.abort();
      signal?.removeEventListener(
        'abort',
        onAbort,
      );
    },
  };
  /**
   Starts one connection attempt to an address not tried yet.

   @param target - address to try
   */
  function startAttempt(target: HostAddress,): void {
    /**
     One attempt, ending on its own error without holding the probe open.
     */
    async function run(): Promise<void> {
      try {
        await open({
          address: target.address,
          family: target.family,
          port,
          signal: stop.signal,
        },);
        settle(target.address,);
      }
      catch (error: unknown) {
        tagged({
          tag: answeringAddressOfName.name,
          l,
        },)
          .debug(`address ${target.address} did not answer: ${caughtValueText(error,)}`,);
      }
    }
    void run();
  }
  /**
   Waits until the next question of the name is due, or until an address
   stands.

   @param ms - milliseconds to wait
   */
  async function waitForNextWave(ms: number,): Promise<void> {
    if (ms <= 0)
      return;
    /**
     Resolved when the wait ends.
     */
    const reached = Promise.withResolvers<undefined>();
    /**
     Timer of this wait, cleared when an answer arrives first.
     */
    const timer = setTimeout(
      function waveEnded(): void {
        reached.resolve(undefined,);
      },
      ms,
    );
    /**
     Clears the timer when this wait ends early.
     */
    using _timer = {
      [Symbol.dispose](): void {
        clearTimeout(timer,);
      },
    };
    await Promise.race([
      reached.promise,
      answered.promise,
    ],);
  }
  /**
   Waits for the name's answer, or for the deadline, or for an address that
   stood meanwhile.

   @param work - lookup to wait for

   @param ms - longest to wait

   @returns how the wait ended
   */
  async function waitForLookup({
    ms,
    work,
  }: {
    readonly ms: number;
    readonly work: Promise<readonly HostAddress[]>;
  },): Promise<'answered' | 'expired' | 'settled'> {
    /**
     Resolved when the deadline of this question passes.
     */
    const deadline = Promise.withResolvers<'expired'>();
    /**
     Timer of this question, cleared however the wait ends.
     */
    const timer = setTimeout(
      function questionEnded(): void {
        deadline.resolve('expired',);
      },
      ms,
    );
    /**
     Clears the timer when the wait ends early.
     */
    using _timer = {
      [Symbol.dispose](): void {
        clearTimeout(timer,);
      },
    };
    return await Promise.race([
      viewAsSettled(work,),
      deadline.promise,
      viewAsAnswered(answered.promise,),
    ],);
  }
  while ((!state.settled) && (Date.now() < deadlineAt)) {
    /**
     Milliseconds left before the deadline.
     */
    const remaining = Math.max(
      0,
      deadlineAt - Date.now(),
    );
    /**
     One question of the name, empty when the resolver failed.
     */
    const lookupPromise = (async function askName(): Promise<readonly HostAddress[]> {
      try {
        /**
         Addresses the resolver named for this host name.
         */
        const found = await lookup(hostname,);
        state.addresses = found;
        return found;
      }
      catch (error: unknown) {
        tagged({
          tag: answeringAddressOfName.name,
          l,
        },)
          .debug(`the name ${hostname} could not be looked up: ${caughtValueText(error,)}`,);
        return [];
      }
    })();
    // oxlint-disable-next-line no-await-in-loop -- one question of the name at a time
    state.outcome = await waitForLookup({
      ms: remaining,
      work: lookupPromise,
    },);
    if ((state.settled) || (state.outcome === 'answered'))
      break;
    /**
     Addresses the last question of the name named.
     */
    const { addresses, } = state;
    if (state.outcome === 'settled') {
      if ((addresses.length === 0) && (!named.any)) {
        settle(HOST_NAME_HAS_NO_ADDRESS,);
        break;
      }
      if (addresses.length > 0)
        named.any = true;
      for (const target of addresses) {
        if (tried.has(target.address,))
          continue;
        tried.add(target.address,);
        startAttempt(target,);
      }
    }
    if (state.settled)
      break;
    /**
     Milliseconds left after the question.
     */
    const left = deadlineAt - Date.now();
    if (left <= 0)
      break;
    // oxlint-disable-next-line no-await-in-loop -- waits the pace between two questions of the name
    await waitForNextWave(Math.min(
      LOOKUP_AGAIN_INTERVAL_MS,
      left,
    ),);
  }
  settle(NO_HOST_ADDRESS_ANSWERED,);
  return await answered.promise;
}

//endregion Connecting
