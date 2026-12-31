/**
 The address of a host's name that answers, and the OpenSSH options that hand
 that address to `ssh`.

 `ssh` tries the addresses of a name one after another, each up to its
 `ConnectTimeout`, so a name whose first addresses do not answer uses up the
 whole bound of a call before an address that answers is tried (`#7378`).
 Before a call connects, this module asks every address of the name at the same
 time for a plain TCP connection and hands `ssh` the first that stands, with
 `HostName` and `HostKeyAlias` so that the account's known host key still
 counts. An alias whose configuration names `ProxyJump` or `ProxyCommand`
 stays as it is today.

 The name is asked again within the call's bound until an address stands,
 with the IPv4-only answer included, because a name can give only dead
 addresses on one look and a living one on the next. The address that answered
 is remembered for the rest of the process, one `mvm` call.

 @module
 */

import {
  lookup as lookupHost,
} from 'node:dns/promises';
import {
  connect as connectSocket,
  isIPv4,
  isIPv6,
} from 'node:net';

import { settleWithin, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runCommandKeepingItsOutput, } from '../running-a-command-keeping-its-output.ts';
import { hostSshCommand, } from './ssh-command.ts';

//region Constants

/**
 Environment variable naming the addresses a host name has, as a JSON object
 from host name to address texts, for tests whose four dead addresses no
 system name gives. When unset the system resolver answers.
 */
export const HOST_ADDRESSES_ENV = 'MVM_HOST_ADDRESSES';

/**
 Returned when no address of a host name answered before the deadline.
 */
export const NO_HOST_ADDRESS_ANSWERED: unique symbol = Symbol('no address of the host name answered before the deadline',);

/**
 Returned when an alias is handed to `ssh` exactly as it is today.
 */
const NO_DIRECT_ADDRESS_PLAN: unique symbol = Symbol('this alias goes to ssh as it is today',);

/**
 Returned when the address override names nothing for one host name.
 */
const NOT_NAMED_BY_OVERRIDE: unique symbol = Symbol('the address override names nothing for this host name',);

/**
 Milliseconds between two questions of one name while no address answers.

 Node's own family autodetection moves to its next address at
 `net.getDefaultAutoSelectFamilyAttemptTimeout()`, measured 500 ms on this
 computer (Node v26.15.1). Asking a name again takes the same pace, so a name
 whose addresses refuse is not asked in a tight loop.
 */
const LOOKUP_AGAIN_INTERVAL_MS = 500;

/**
 OpenSSH's default port when `ssh -G` prints no port (`man ssh_config`, `Port`).
 */
const DEFAULT_SSH_PORT = 22;

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Types

/**
 Address family of one host address.
 */
export type HostAddressFamily = 4 | 6;

/**
 One address of a host name.
 */
export type HostAddress = {
  readonly address: string;
  readonly family: HostAddressFamily;
};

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

/**
 What `ssh -G` says of an alias that may be asked by address.
 */
type HostAddressPlan = {
  readonly hostKeyAlias: string;
  readonly hostname: string;
  readonly port: number;
};

/**
 What the reach of one host alias comes to.
 */
export type HostReach =
  | {
    readonly address: string;
    readonly kind: 'answered';
    readonly options: readonly string[]
  }
  | {
    readonly kind: 'as-before';
    readonly options: readonly string[]
  }
  | { readonly kind: 'none-answered', }
  | { readonly kind: 'aborted', };

//endregion Types

//region Remembered plans and addresses

/**
 The direct-address plan of each alias asked in this process, or that it is
 handed to `ssh` as it is today.
 */
const PLAN_BY_ALIAS = new Map<string, HostAddressPlan | typeof NO_DIRECT_ADDRESS_PLAN>();

/**
 The address that answered for each alias in this process.
 */
const ANSWERED_ADDRESS_BY_ALIAS = new Map<string, string>();

//endregion Remembered plans and addresses

//region Address lookup

/**
 Whether a parsed JSON value is a plain object.

 @param value - value to check

 @returns whether it is an object and not a list
 */
function isJsonObject(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 Reads the addresses one override names for one host name.

 @param hostname - host name asked

 @param text - JSON object from {@link HOST_ADDRESSES_ENV}

 @returns the addresses, empty when the text names none for that name, or
 {@link NOT_NAMED_BY_OVERRIDE} when it names nothing for that name
 */
function overrideAddressesOf({
  hostname,
  text,
}: {
  readonly hostname: string;
  readonly text: string;
},): readonly HostAddress[] | typeof NOT_NAMED_BY_OVERRIDE {
  /**
   Parsed override text.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isJsonObject(parsed,) || (!Object.hasOwn(parsed, hostname,)))
    return NOT_NAMED_BY_OVERRIDE;
  /**
   Entry the override names for the host name.
   */
  const entries: unknown = parsed[hostname];
  if (!Array.isArray(entries,))
    return [];
  /**
   Addresses read so far, by address text.
   */
  const found = new Map<string, HostAddress>();
  for (const entry of entries) {
    if ((typeof entry) !== 'string')
      continue;
    /**
     Address text without surrounding spaces.
     */
    const address = entry.trim();
    if (isIPv6(address,))
      found.set(address, { address, family: 6, },);
    else if (isIPv4(address,))
      found.set(address, { address, family: 4, },);
  }
  return [...found.values(),];
}

/**
 Asks the resolver for every address of a host name, with the IPv4-only answer
 beside the all-address one, so an IPv4 address is reached even when an
 all-address look leads with dead IPv6 addresses.

 @param hostname - host name to look up

 @returns the addresses, each once

 @example
 ```ts
 await lookupHostAddresses({ hostname: 'localhost' });
 ```
 */
export async function lookupHostAddresses({
  hostname,
}: {
  readonly hostname: string;
},): Promise<readonly HostAddress[]> {
  /**
   Override text named by the environment, empty when unset.
   */
  const override = (process.env[HOST_ADDRESSES_ENV] ?? '').trim();
  if (override !== '') {
    try {
      /**
       Addresses the override names for this host name, or the sentinel that it
       names none.
       */
      const overridden = overrideAddressesOf({
        hostname,
        text: override,
      },);
      if (overridden !== NOT_NAMED_BY_OVERRIDE)
        return overridden;
    }
    catch (error: unknown) {
      tagged({
        tag: lookupHostAddresses.name,
        l,
      },)
        .warn(`${HOST_ADDRESSES_ENV} is not a JSON object of host addresses: ${caughtValueText(error,)}`,);
      return [];
    }
  }
  /**
   Answers of the all-address look and the IPv4-only look.
   */
  const [all, ipv4] = await Promise.allSettled([
    lookupHost(hostname, {
      all: true,
      verbatim: true,
    },),
    lookupHost(hostname, {
      all: true,
      family: 4,
      verbatim: true,
    },),
  ],);
  /**
   Addresses found so far, each once.
   */
  const found = new Map<string, HostAddress>();
  for (const answer of [all, ipv4,]) {
    if (answer.status !== 'fulfilled')
      continue;
    for (const entry of answer.value) {
      /**
       Family of this address when it is IPv4 or IPv6.
       */
      const family: HostAddressFamily | 0 = ((entry.family === 6) ? 6 : ((entry.family === 4) ? 4 : 0));
      if (family === 0)
        continue;
      if (!found.has(entry.address,))
        found.set(entry.address, { address: entry.address, family, },);
    }
  }
  return [...found.values(),];
}

/**
 The resolver in the shape {@link answeringAddressOfName} asks it.

 @param hostname - host name to look up

 @returns the addresses, each once
 */
async function lookupHostAddressesOfName(hostname: string,): Promise<readonly HostAddress[]> {
  return await lookupHostAddresses({ hostname, },);
}

//endregion Address lookup

//region Connecting

/**
 Opens one plain TCP connection to one address, ending it when the signal says
 so or after it stands or fails.

 @param attempt - address, port and stop signal

 @returns when the connection stands

 @throws Error when the address refused or the connection failed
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
 Opens plain TCP connections to every new address of a host name beside each
 other and answers the first that stands, asking the name again within the
 deadline while none stands.

 @param deadlineMs - longest this may take

 @param hostname - host name to ask

 @param lookup - resolver, the system's when absent

 @param open - connection opener, a plain TCP socket when absent

 @param port - TCP port to connect to

 @param signal - abort signal that stops the probe

 @returns the address that stood, or {@link NO_HOST_ADDRESS_ANSWERED}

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
},): Promise<string | typeof NO_HOST_ADDRESS_ANSWERED> {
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
  const answered = Promise.withResolvers<string | typeof NO_HOST_ADDRESS_ANSWERED>();
  /**
   Whether an answer or the deadline already settled this probe.
   */
  const state = { settled: false, };
  /**
   Addresses this probe already tried, each once.
   */
  const tried = new Set<string>();
  /**
   Settles this probe once.

   @param value - address that stood, or no answer
   */
  function settle(value: string | typeof NO_HOST_ADDRESS_ANSWERED,): void {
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
  async function waitForLookup(
    work: Promise<readonly HostAddress[]>,
    ms: number,
  ): Promise<'answered' | 'expired' | 'settled'> {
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
    /**
     Resolves when the lookup settled.
     */
    const settled = (async function awaitLookup(): Promise<'settled'> {
      await work;
      return 'settled';
    })();
    /**
     Resolves when an address stands.
     */
    const answer = (async function awaitAnswer(): Promise<'answered'> {
      await answered.promise;
      return 'answered';
    })();
    return await Promise.race([
      settled,
      deadline.promise,
      answer,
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
        return await lookup(hostname,);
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
    const outcome = await waitForLookup(
      lookupPromise,
      remaining,
    );
    if ((state.settled) || (outcome === 'answered'))
      break;
    if (outcome === 'settled') {
      // oxlint-disable-next-line no-await-in-loop -- the lookup already settled, this reads its addresses
      const addresses = await lookupPromise;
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

//region Reading ssh configuration

/**
 Whether a configuration value names a proxy rather than `none` or nothing.

 @param value - value `ssh -G` printed for a proxy option

 @returns whether the alias goes through a proxy
 */
function isProxyValue(value: string,): boolean {
  /**
   Value in lowercase without surrounding spaces.
   */
  const trimmed = value.trim()
    .toLowerCase();
  return (trimmed !== '') && (trimmed !== 'none');
}

/**
 Reads what `ssh -G` answers for one alias, or remembers that the alias goes to
 `ssh` as it is today.

 @param alias - SSH alias of the host

 @param deadlineMs - longest the question may take

 @param signal - abort signal that stops the question

 @returns the plan, or {@link NO_DIRECT_ADDRESS_PLAN}

 @example
 ```ts
 const plan = await planForAlias({ alias: 'a-host', deadlineMs: 15_000 });
 ```
 */
async function planForAlias({
  alias,
  deadlineMs,
  signal,
}: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly signal?: AbortSignal;
},): Promise<HostAddressPlan | typeof NO_DIRECT_ADDRESS_PLAN> {
  /**
   Plan already learned in this process.
   */
  const remembered = PLAN_BY_ALIAS.get(alias,);
  if (remembered !== undefined)
    return remembered;
  /**
   Command mvm runs for ssh.
   */
  const [program, ...leading] = hostSshCommand();
  /**
   What `ssh -G` answered.
   */
  const answer = await runCommandKeepingItsOutput({
    args: [
      ...leading,
      '-G',
      alias,
    ],
    executable: program,
    killSignal: 'SIGKILL',
    ...(signal === undefined ? {} : { signal, }),
    timeoutMs: deadlineMs,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    PLAN_BY_ALIAS.set(
      alias,
      NO_DIRECT_ADDRESS_PLAN,
    );
    return NO_DIRECT_ADDRESS_PLAN;
  }
  /**
   Configuration lines read, each by its key.
   */
  const fields = new Map<string, string>();
  for (const line of answer.stdout.split('\n',)) {
    /**
     Index of the space after the key.
     */
    const space = line.indexOf(' ',);
    if (space <= 0)
      continue;
    /**
     Configuration key of this line.
     */
    const key = line.slice(
      0,
      space,
    )
      .trim()
      .toLowerCase();
    if (!fields.has(key,)) {
      fields.set(
        key,
        line.slice(space + 1,)
          .trim(),
      );
    }
  }
  /**
   Host name `ssh -G` names, empty when it printed none.
   */
  const hostname = fields.get('hostname',) ?? '';
  if ((hostname === '')
    || isProxyValue(fields.get('proxyjump',) ?? '')
    || isProxyValue(fields.get('proxycommand',) ?? '')) {
    PLAN_BY_ALIAS.set(
      alias,
      NO_DIRECT_ADDRESS_PLAN,
    );
    return NO_DIRECT_ADDRESS_PLAN;
  }
  /**
   Port text `ssh -G` printed, empty when none.
   */
  const portText = fields.get('port',) ?? '';
  /**
   Port parsed from that text.
   */
  const parsedPort = Number(portText,);
  /**
   Port this alias connects to.
   */
  const port = ((portText !== '') && Number.isInteger(parsedPort,) && (parsedPort > 0))
    ? parsedPort
    : DEFAULT_SSH_PORT;
  /**
   Host key alias the account's configuration names, empty when none.
   */
  const configuredKeyAlias = fields.get('hostkeyalias',) ?? '';
  /**
   Plan for this alias.
   */
  const plan: HostAddressPlan = {
    hostKeyAlias: (configuredKeyAlias === '') ? alias : configuredKeyAlias,
    hostname,
    port,
  };
  PLAN_BY_ALIAS.set(
    alias,
    plan,
  );
  return plan;
}

//endregion Reading ssh configuration

//region Handing the address to ssh

/**
 Builds the OpenSSH options that hand `ssh` one address while its known host key
 still counts under the alias.

 @param address - address that answered

 @param plan - what `ssh -G` said of the alias

 @returns OpenSSH option tokens
 */
function addressOptions({
  address,
  plan,
}: {
  readonly address: string;
  readonly plan: HostAddressPlan;
},): readonly string[] {
  return [
    '-o',
    `HostName=${address}`,
    '-o',
    `HostKeyAlias=${plan.hostKeyAlias}`,
  ];
}

/**
 Reaches one host alias over whichever address of its name answers first,
 remembering that address for the rest of this process.

 @param alias - SSH alias of the host

 @param deadlineMs - longest the address question may take

 @param signal - abort signal that stops the address question

 @returns the address and options, or that the alias goes as before, or that
 no address answered

 @example
 ```ts
 const reach = await hostReach({ alias: 'a-host', deadlineMs: 15_000 });
 if (reach.kind === 'answered') sshArgs.push(...reach.options);
 ```
 */
export async function hostReach({
  alias,
  deadlineMs,
  signal,
}: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly signal?: AbortSignal;
},): Promise<HostReach> {
  /**
   When this question started, to give the address probe what the configuration
   question left.
   */
  const startedAt = Date.now();
  /**
   What `ssh -G` said, or that the alias goes as before.
   */
  const plan = await planForAlias({
    alias,
    deadlineMs,
    ...(signal === undefined ? {} : { signal, }),
  },);
  if (plan === NO_DIRECT_ADDRESS_PLAN)
    return { kind: 'as-before', options: [], };
  /**
   Address that answered earlier in this process, when any.
   */
  const remembered = ANSWERED_ADDRESS_BY_ALIAS.get(alias,);
  if (remembered !== undefined) {
    return {
      address: remembered,
      kind: 'answered',
      options: addressOptions({
        address: remembered,
        plan,
      },),
    };
  }
  if ((signal?.aborted) === true)
    return { kind: 'aborted', };
  /**
   Milliseconds left of the call's bound.
   */
  const remaining = deadlineMs - (Date.now() - startedAt);
  if (remaining <= 0)
    return { kind: 'none-answered', };
  /**
   Address of the name that stood, or the no-answer sentinel.
   */
  const address = await answeringAddressOfName({
    deadlineMs: remaining,
    hostname: plan.hostname,
    port: plan.port,
    ...(signal === undefined ? {} : { signal, }),
  },);
  if (address === NO_HOST_ADDRESS_ANSWERED) {
    return (((signal?.aborted) === true) ? { kind: 'aborted', } : { kind: 'none-answered', });
  }
  ANSWERED_ADDRESS_BY_ALIAS.set(
    alias,
    address,
  );
  return {
    address,
    kind: 'answered',
    options: addressOptions({
      address,
      plan,
    },),
  };
}

//endregion Handing the address to ssh
