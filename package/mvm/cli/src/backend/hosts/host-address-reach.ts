/**
 Reads what `ssh -G` says of one host alias, asks the name's addresses for a
 plain TCP answer, and hands `ssh` the address that stood.

 @module
 */

import { runCommandKeepingItsOutput, } from '../running-a-command-keeping-its-output.ts';
import {
  answeringAddressOfName,
  HOST_NAME_HAS_NO_ADDRESS,
  NO_HOST_ADDRESS_ANSWERED,
} from './host-address-connection.ts';
import { hostSshCommand, } from './ssh-command.ts';

//region Constants

/**
 Returned when an alias is handed to `ssh` exactly as it is today.
 */
const NO_DIRECT_ADDRESS_PLAN: unique symbol = Symbol('this alias goes to ssh as it is today',);

/**
 OpenSSH's default port when `ssh -G` prints no port (`man ssh_config`, `Port`).
 */
const DEFAULT_SSH_PORT = 22;

//endregion Constants

//region Types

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

//region Reading ssh configuration

/**
 Whether an abort signal has fired.

 @param signal - signal to read, when any

 @returns whether it fired
 */
function signalIsAborted(signal?: AbortSignal,): boolean {
  return (signal?.aborted) === true;
}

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
  /**
   Lines of what `ssh -G` printed.
   */
  const lines = answer.stdout
    .split('\n',);
  for (const line of lines) {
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
  const port = ((portText !== '')
    && Number.isInteger(parsedPort,)
    && (parsedPort > 0))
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
  if (plan === NO_DIRECT_ADDRESS_PLAN) {
    return {
      kind: 'as-before',
      options: [],
    };
  }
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
  if (signalIsAborted(signal,))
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
  if (address === HOST_NAME_HAS_NO_ADDRESS) {
    return {
      kind: 'as-before',
      options: [],
    };
  }
  if (address === NO_HOST_ADDRESS_ANSWERED)
    return (signalIsAborted(signal,) ? { kind: 'aborted', } : { kind: 'none-answered', });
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
