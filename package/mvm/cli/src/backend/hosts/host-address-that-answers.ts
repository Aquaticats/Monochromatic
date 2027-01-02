/**
 The address of a host's name that answers, and the OpenSSH options that hand
 that address to `ssh`.

 `ssh` tries the addresses of a name one after another, each up to its
 `ConnectTimeout`, so a name whose first addresses do not answer uses up the
 whole bound of a call before an address that answers is tried (`#7378`).
 Before a call connects, this module asks every address of the name at the same
 time for a plain TCP connection and hands `ssh` the first that stands, with
 `HostName` and `HostKeyAlias`. The host key is looked up under the configured
 `HostKeyAlias` when there is one, else the host name for port 22 and
 `[hostname]:port` for any other port, as `ssh` looks it up without the change
 (`get_hostfile_hostname_ipaddr` in `sshconnect.c`, `put_host_port` in
 `misc.c`). An alias whose configuration names `ProxyJump` or `ProxyCommand`
 stays as it is today.

 An address that is valid only together with a network card (`fe80::/10`) is
 never handed on. The resolver answer of Node leaves the card out; Node's own
 connection finds the card by itself, and `ssh` ends with "Invalid argument".
 A name with no other address goes to `ssh` as it is today, whose resolver
 answer keeps the card.

 The name is asked again within the call's bound until an address stands,
 with the IPv4-only answer included, because a name can give only dead
 addresses on one look and a living one on the next. The address that answered
 is remembered for the rest of the process, one `mvm` call.

 @module
 */

import { lookup as lookupDns, } from 'node:dns/promises';
import { once, } from 'node:events';
import {
  BlockList,
  connect as connectSocket,
} from 'node:net';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runCommandKeepingItsOutput, } from '../running-a-command-keeping-its-output.ts';
import { hostSshCommand, } from './ssh-command.ts';

//region Constants

/**
 Returned when no address of a host name answered before the deadline.
 */
export const NO_HOST_ADDRESS_ANSWERED: unique symbol = Symbol('the TCP attempts all failed or ran out of time, so ssh must not start',);

/**
 Returned when the alias goes to `ssh` as it is today: no direct-address plan,
 or the name the resolver gave no address for.
 */
const NO_DIRECT_ADDRESS: unique symbol = Symbol('the alias goes to ssh as it is today',);

/**
 OpenSSH's default port when `ssh -G` prints no port (`man ssh_config`, `Port`).
 */
const DEFAULT_SSH_PORT = 22;

/**
 Milliseconds between two questions of one name while no address answers.

 Node's own family autodetection moves to its next address at
 `net.getDefaultAutoSelectFamilyAttemptTimeout()`, measured 500 ms on this
 computer (Node v26.15.1). Asking a name again takes the same pace, so a name
 whose addresses refuse is not asked in a tight loop.
 */
const LOOKUP_AGAIN_INTERVAL_MS = 500;

/**
 Length of the prefix all addresses of one network card alone share
 (RFC 4291, section 2.5.6).
 */
const ONE_CARD_PREFIX_LENGTH = 10;

/**
 The IPv4 address family number.
 */
const ADDRESS_FAMILY_IPV4 = 4;

/**
 The IPv6 address family number.
 */
const ADDRESS_FAMILY_IPV6 = 6;

/**
 The IPv6 addresses that are valid only together with a network card.
 */
const ADDRESSES_OF_ONE_CARD = new BlockList();
ADDRESSES_OF_ONE_CARD.addSubnet(
  'fe80::',
  ONE_CARD_PREFIX_LENGTH,
  'ipv6',
);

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
  readonly port: number;
  readonly signal: AbortSignal;
};

/**
 What `ssh -G` says of an alias that may be asked by address.
 */
export type HostAddressPlan = {
  readonly hostKeyAlias: string;
  readonly hostname: string;
  readonly port: number;
};

/**
 What the reach of one host alias comes to.
 */
export type HostReach = {
  readonly address?: string;
  readonly kind: 'aborted' | 'answered' | 'as-before' | 'none-answered';
  readonly options?: readonly string[];
};

/**
 One address the resolver answers.
 */
type ResolvedHostAddress = {
  readonly address: string;
};

/**
 One question to the resolver: every family, or one family alone.
 */
type HostAddressQuestion = {
  readonly all: true;
  readonly family?: typeof ADDRESS_FAMILY_IPV4 | typeof ADDRESS_FAMILY_IPV6;
};

/**
 The resolver a host name look asks.
 */
type HostAddressResolver = (
  hostname: string,
  question: HostAddressQuestion,
) => Promise<readonly ResolvedHostAddress[]>;

//endregion Types

//region Remembered plans and addresses

/**
 The plan of each alias asked in this process.
 */
const PLAN_BY_ALIAS = new Map<string, HostAddressPlan>();

/**
 The reach that answered for each alias in this process.
 */
const REACH_BY_ALIAS = new Map<string, HostReach>();

//endregion Remembered plans and addresses

//region Reading addresses

/**
 Asks the resolver for every address of a host name, with the IPv4-only and
 IPv6-only answers beside the all-address one, so a loopback address is reached
 even when the all-address look leaves its family out because this machine has
 no other address of that family.

 @param hostname - host name to look up

 @param lookup - resolver, the system's when omitted

 @returns the addresses, each once

 @example
 ```ts
 await lookupHostAddresses({ hostname: 'localhost' });
 ```
 */
export async function lookupHostAddresses({
  hostname,
  lookup = lookupDns,
}: {
  readonly hostname: string;
  readonly lookup?: HostAddressResolver;
},): Promise<readonly string[]> {
  /**
   Answers of the all-address look, the IPv4-only look and the IPv6-only look.
   */
  const answers = await Promise.allSettled([
    lookup(
      hostname,
      { all: true, },
    ),
    lookup(
      hostname,
      {
        all: true,
        family: ADDRESS_FAMILY_IPV4,
      },
    ),
    lookup(
      hostname,
      {
        all: true,
        family: ADDRESS_FAMILY_IPV6,
      },
    ),
  ],);
  /**
   Addresses found so far, each once.
   */
  const found = new Set<string>();
  for (const answer of answers) {
    if (answer.status !== 'fulfilled') continue;
    for (const entry of answer.value) found.add(entry.address,);
  }
  return [...found,];
}

/**
 The name `ssh` looks a host key up under in its known host keys files.

 @param plan - configured `HostKeyAlias`, host name and port `ssh -G` printed

 @returns the configured alias, else the host name for port 22 and `[hostname]:port` otherwise

 @example
 ```ts
 hostKeyLookupName({ hostKeyAlias: '', hostname: 'a-host', port: 2_222 }); // '[a-host]:2222'
 ```
 */
export function hostKeyLookupName(plan: HostAddressPlan,): string {
  if (plan.hostKeyAlias !== '') return plan.hostKeyAlias;
  return (plan.port === DEFAULT_SSH_PORT) ? plan.hostname : `[${plan.hostname}]:${String(plan.port,)}`;
}

/**
 Opens one plain TCP connection to one address, ending it when the signal says
 so or after it stands or fails.

 @param attempt - address, port and stop signal

 @throws Error when the address refused, the connection failed, or the attempt was stopped
 */
async function openTcpConnection(attempt: HostAddressAttempt,): Promise<void> {
  /**
   The TCP socket trying this address.
   */
  const socket = connectSocket(
    attempt.port,
    attempt.address,
  );
  try {
    await once(
      socket,
      'connect',
      { signal: attempt.signal, },
    );
    socket.destroy();
  }
  catch (error: unknown) {
    socket.destroy();
    throw error;
  }
}

/**
 Asks the system resolver for the addresses of one host name.

 @param hostname - host name to look up

 @returns the addresses, each once
 */
async function lookupSystemHostAddresses(hostname: string,): Promise<readonly string[]> {
  return await lookupHostAddresses({ hostname, },);
}

/**
 Opens plain TCP connections to every address of a host name beside each other
 and answers the first that stands, asking the name again within the deadline
 while none stands.

 @param options - name plan, bound, abort signal and stand-ins for tests

 @returns the address that stood, {@link NO_DIRECT_ADDRESS} when the name had no
 address at all, or {@link NO_HOST_ADDRESS_ANSWERED} when none answered before
 the deadline

 @example
 ```ts
 const address = await answeringAddressOfName({
   deadlineMs: 15_000,
   plan: { hostKeyAlias: '', hostname: 'a-host', port: 22 },
 });
 ```
 */
export async function answeringAddressOfName(options: {
  readonly deadlineMs: number;
  readonly lookup?: (hostname: string,) => Promise<readonly string[]>;
  readonly open?: (attempt: HostAddressAttempt,) => Promise<void>;
  readonly plan: HostAddressPlan;
  readonly signal?: AbortSignal;
},): Promise<string | typeof NO_DIRECT_ADDRESS | typeof NO_HOST_ADDRESS_ANSWERED> {
  /**
   Resolver and connection opener, the system's and a plain TCP socket when the
   caller gives none.
   */
  const lookupName = options.lookup ?? lookupSystemHostAddresses;
  /**
   Opens one connection attempt to one address.
   */
  const open = options.open ?? openTcpConnection;
  /**
   Name, port and configured key alias the probe asks.
   */
  const { plan, } = options;
  /**
   Logger tagged with this function.
   */
  const log = tagged({
    tag: answeringAddressOfName.name,
    l,
  },);
  /**
   When every attempt and every question ends.
   */
  const deadlineAt = Date.now() + options.deadlineMs;
  /**
   Ends every attempt and question at the deadline or when the caller stops.
   */
  const stop = AbortSignal.any([
    AbortSignal.timeout(options.deadlineMs,),
    ...(options.signal === undefined ? [] : [options.signal,]),
  ],);
  while ((Date.now() < deadlineAt) && (!stop.aborted)) {
    /**
     One question of the name, empty when the resolver failed.
     */
    let found: readonly string[] = [];
    try {
      // oxlint-disable-next-line no-await-in-loop -- one question of the name at a time
      found = await lookupName(plan.hostname,);
    }
    catch (error: unknown) {
      log.debug(`the name ${plan.hostname} could not be looked up: ${caughtValueText(error,)}`,);
    }
    /**
     Addresses `ssh` can use as they stand.
     */
    const usable = found.filter(function isUsableWithoutCard(address: string,): boolean {
      return !(address.includes(':',) && ADDRESSES_OF_ONE_CARD.check(
        address,
        'ipv6',
      ));
    },);
    if (usable.length === 0) return NO_DIRECT_ADDRESS;
    /**
     Stops the losing attempts once one address stands.
     */
    const wave = new AbortController();
    /**
     Stops this wave's attempts when one stands or the call ends.
     */
    const waveStop = AbortSignal.any([
      stop,
      wave.signal,
    ],);
    try {
      /* oxlint-disable no-await-in-loop -- one wave of addresses at a time */
      /**
       The address that stood first in this wave.
       */
      const answer = await Promise.any(usable.map(async function openAddress(address: string,): Promise<string> {
        await open({
          address,
          port: plan.port,
          signal: waveStop,
        },);
        return address;
      },),);
      /* oxlint-enable no-await-in-loop */
      wave.abort();
      return answer;
    }
    catch (error: unknown) {
      log.debug(`no address of ${plan.hostname} answered: ${caughtValueText(error,)}`,);
    }
    // oxlint-disable-next-line no-await-in-loop -- waits the pace between two questions of the name
    await wait(((deadlineAt - Date.now()) < LOOKUP_AGAIN_INTERVAL_MS) ? (deadlineAt - Date.now()) : LOOKUP_AGAIN_INTERVAL_MS,);
  }
  return NO_HOST_ADDRESS_ANSWERED;
}

//endregion Reading addresses

//region Handing the address to ssh

/**
 Reaches one host alias over whichever address of its name answers first,
 remembering that reach for the rest of this process.

 @param options - SSH alias of the host, bound of the question and abort signal

 @returns the address and options, or that the alias goes as before, or that
 no address answered

 @example
 ```ts
 const reach = await hostReach({ alias: 'a-host', deadlineMs: 15_000 });
 if (reach.kind === 'answered') sshArgs.push(...(reach.options ?? []));
 ```
 */
export async function hostReach(options: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly signal?: AbortSignal;
},): Promise<HostReach> {
  /**
   Reads what `ssh -G` answers for this alias, or remembers that it goes to
   `ssh` as it is today.

   @returns the plan, or {@link NO_DIRECT_ADDRESS}
   */
  async function planForAlias(): Promise<HostAddressPlan | typeof NO_DIRECT_ADDRESS> {
    /**
     Plan already learned in this process.
     */
    const remembered = PLAN_BY_ALIAS.get(options.alias,);
    if (remembered !== undefined) return remembered;
    /**
     Command mvm runs for ssh and what `ssh -G` answered.
     */
    const [program, ...leading] = hostSshCommand();
    /**
     Lines `ssh -G` printed for this alias.
     */
    const answer = await runCommandKeepingItsOutput({
      args: [
        ...leading,
        '-G',
        options.alias,
      ],
      executable: program,
      killSignal: 'SIGKILL',
      ...(options.signal === undefined ? {} : { signal: options.signal, }),
      timeoutMs: options.deadlineMs,
    },);
    if (answer.timedOut || (answer.status !== 0)) return NO_DIRECT_ADDRESS;
    /**
     Value `ssh -G` printed for one configuration key, empty when none.

     @param name - configuration key to read

     @returns the value, empty when `ssh -G` printed none
     */
    function field(name: string,): string {
      for (const line of answer.stdout
        .split('\n',)) {
        if (line.startsWith(`${name} `,)) return line.slice(name.length + 1,);
      }
      return '';
    }
    /**
     Host name `ssh -G` names, empty when it printed none.
     */
    const hostname = field('hostname',);
    /**
     Proxy jump or proxy command `ssh -G` names, empty when it printed none.
     */
    const proxy = field('proxyjump',) || field('proxycommand',);
    if ((hostname === '') || (proxy !== '')) return NO_DIRECT_ADDRESS;
    /**
     Port `ssh -G` prints, OpenSSH's default when it prints none.
     */
    const port = Number(field('port',) || DEFAULT_SSH_PORT,);
    /**
     Plan for this alias.
     */
    const aliasPlan: HostAddressPlan = {
      hostKeyAlias: field('hostkeyalias',),
      hostname,
      port,
    };
    PLAN_BY_ALIAS.set(
      options.alias,
      aliasPlan,
    );
    return aliasPlan;
  }
  /**
   Reach already remembered in this process, when any.
   */
  const rememberedReach = REACH_BY_ALIAS.get(options.alias,);
  /**
   Abort signal of the call, when it has one.
   */
  const { signal: callerSignal, } = options;
  if (rememberedReach !== undefined) return rememberedReach;
  /**
   When this question started, to give the address probe what the configuration
   question left.
   */
  const startedAt = Date.now();
  /**
   Plan `ssh -G` gives for this alias, or that it goes to `ssh` as it is today.
   */
  const plan = await planForAlias();
  if (plan === NO_DIRECT_ADDRESS) return { kind: 'as-before', };
  /**
   Milliseconds left of the call's bound.
   */
  const remaining = options.deadlineMs - (Date.now() - startedAt);
  if (remaining <= 0) return { kind: 'none-answered', };
  /**
   Address of the name that stood, or a no-answer sentinel.
   */
  const address = await answeringAddressOfName({
    ...options,
    deadlineMs: remaining,
    plan,
  },);
  if (address === NO_DIRECT_ADDRESS) return { kind: 'as-before', };
  if (address === NO_HOST_ADDRESS_ANSWERED) return { kind: (callerSignal?.aborted === true) ? 'aborted' : 'none-answered', };
  /**
   The reach this process remembers for the alias.
   */
  const reach: HostReach = {
    address,
    kind: 'answered',
    options: [
      '-o',
      `HostName=${address}`,
      '-o',
      `HostKeyAlias=${hostKeyLookupName(plan,)}`,
    ],
  };
  REACH_BY_ALIAS.set(
    options.alias,
    reach,
  );
  return reach;
}

//endregion Handing the address to ssh
