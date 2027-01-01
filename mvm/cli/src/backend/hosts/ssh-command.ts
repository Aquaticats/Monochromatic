/**
 The command mvm runs for `ssh`, and the tunables of a host's kept connection.

 `MVM_HOST_SSH_COMMAND` names the command (a JSON array of non-empty strings) so
 tests hand it a stand-in, and `MVM_HOST_CONNECTION_IDLE_SECONDS`,
 `MVM_HOST_COMMAND_TIMEOUT_MS` and `MVM_HOST_PROBE_MS` move its bounds in tests.

 @module
 */

import { parseToolCommand, } from '../../libvirt-tools.ts';

//region Constants

/**
 Environment variable naming the command that runs `ssh`, as a JSON array of
 non-empty strings.
 */
export const HOST_SSH_COMMAND_ENV = 'MVM_HOST_SSH_COMMAND';

/**
 Environment variable naming the seconds a kept SSH connection stays open with
 no call on it.
 */
export const HOST_CONNECTION_IDLE_ENV = 'MVM_HOST_CONNECTION_IDLE_SECONDS';

/**
 Environment variable naming the milliseconds one host command may take before
 it is ended and named as unanswered.
 */
export const HOST_COMMAND_TIMEOUT_ENV = 'MVM_HOST_COMMAND_TIMEOUT_MS';

/**
 Environment variable naming the milliseconds the probe showing a kept
 connection alive may take.
 */
export const HOST_CONNECTION_PROBE_ENV = 'MVM_HOST_PROBE_MS';

/**
 Seconds a kept SSH connection stays open with no call on it, unless the
 environment says otherwise.
 */
const DEFAULT_CONNECTION_IDLE_SECONDS = 60;

/**
 Longest one call on a host computer may take, unless the environment says
 otherwise. A host that is asleep, off the network or has its lid closed costs
 this much and no more.
 */
const DEFAULT_COMMAND_TIMEOUT_MS = 15_000;

/**
 Longest the `true` that shows a kept connection alive may take, unless the
 environment says otherwise.
 */
const DEFAULT_PROBE_TIMEOUT_MS = 5_000;

/**
 Seconds OpenSSH waits for a connection to open.
 */
const CONNECT_TIMEOUT_SECONDS = 10;

/**
 Seconds between OpenSSH's own signs of life.
 */
const ALIVE_INTERVAL_SECONDS = 5;

/**
 Unanswered signs of life after which a connection is taken as dead.
 */
const ALIVE_COUNT_MAX = 3;

//endregion Constants

//region Readers

/**
 The command mvm runs for `ssh`.

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 hostSshCommand(); // ['ssh']
 ```
 */
export function hostSshCommand(): readonly [
  string,
  ...string[]
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[HOST_SSH_COMMAND_ENV] ?? '';
  if (value === '')
    return ['ssh',];
  return parseToolCommand({
    example: JSON.stringify(['ssh',],),
    value,
    variable: HOST_SSH_COMMAND_ENV,
  },);
}

/**
 Reads a positive whole number from an environment variable, or the default.

 @param variable - environment variable to read

 @param fallback - value used when the variable is unset or empty

 @returns the number

 @throws Error when the variable is not a whole number above zero
 */
function positiveNumber({
  fallback,
  variable,
}: {
  readonly fallback: number;
  readonly variable: string;
},): number {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[variable] ?? '';
  if (value === '')
    return fallback;
  /**
   The number the variable names.
   */
  const number = Number(value,);
  if ((!Number.isInteger(number,)) || (number <= 0)) {
    throw new Error(`${variable} must be a whole number above zero`,);
  }
  return number;
}

/**
 Seconds a kept connection stays open with no call on it.

 @returns the seconds
 
 @example
 ```ts
 hostConnectionIdleSeconds(); // 60
 ```
 */
export function hostConnectionIdleSeconds(): number {
  return positiveNumber({
    fallback: DEFAULT_CONNECTION_IDLE_SECONDS,
    variable: HOST_CONNECTION_IDLE_ENV,
  },);
}

/**
 Longest one call on a host may take.

 @returns milliseconds
 
 @example
 ```ts
 hostCommandTimeoutMs(); // 15000
 ```
 */
export function hostCommandTimeoutMs(): number {
  return positiveNumber({
    fallback: DEFAULT_COMMAND_TIMEOUT_MS,
    variable: HOST_COMMAND_TIMEOUT_ENV,
  },);
}

/**
 Longest the probe showing a kept connection alive may take.

 @returns milliseconds
 
 @example
 ```ts
 hostProbeTimeoutMs(); // 5000
 ```
 */
export function hostProbeTimeoutMs(): number {
  return positiveNumber({
    fallback: DEFAULT_PROBE_TIMEOUT_MS,
    variable: HOST_CONNECTION_PROBE_ENV,
  },);
}

//endregion Readers

//region Options

/**
 OpenSSH options of a call that travels the kept connection, or opens it when
 none stands. The account's own SSH configuration decides what an alias means.

 @param socket - the kept connection's socket

 @returns OpenSSH option tokens

 @example
 ```ts
 hostKeptOptions('/run/user/1000/mvm-host-ssh/a-b'); // ['-o', 'ControlPath=...']
 ```
 */
export function hostKeptOptions(socket: string,): readonly string[] {
  return [
    '-o',
    `ControlPath=${socket}`,
    '-o',
    'ControlMaster=auto',
    '-o',
    `ControlPersist=${String(hostConnectionIdleSeconds(),)}`,
    '-o',
    'BatchMode=yes',
    '-o',
    `ConnectTimeout=${String(CONNECT_TIMEOUT_SECONDS,)}`,
    '-o',
    `ServerAliveInterval=${String(ALIVE_INTERVAL_SECONDS,)}`,
    '-o',
    `ServerAliveCountMax=${String(ALIVE_COUNT_MAX,)}`,
  ];
}

/**
 Options of a call that only travels the kept connection: it never connects by
 itself.

 @param socket - the kept connection's socket

 @returns OpenSSH option tokens

 @example
 ```ts
 hostKeptOnlyOptions('/run/user/1000/mvm-host-ssh/a-b');
 ```
 */
export function hostKeptOnlyOptions(socket: string,): readonly string[] {
  return [
    '-o',
    `ControlPath=${socket}`,
    '-o',
    'ControlMaster=no',
    '-o',
    'ProxyCommand=false',
    '-o',
    'LogLevel=DEBUG1',
    '-o',
    'BatchMode=yes',
  ];
}

/**
 Options of a call that makes its own connection, without a kept one.

 @returns OpenSSH option tokens

 @example
 ```ts
 hostDirectOptions();
 ```
 */
export function hostDirectOptions(): readonly string[] {
  return [
    '-o',
    'ControlPath=none',
    '-o',
    'ControlMaster=no',
    '-o',
    'BatchMode=yes',
    '-o',
    `ConnectTimeout=${String(CONNECT_TIMEOUT_SECONDS,)}`,
    '-o',
    `ServerAliveInterval=${String(ALIVE_INTERVAL_SECONDS,)}`,
    '-o',
    `ServerAliveCountMax=${String(ALIVE_COUNT_MAX,)}`,
  ];
}

//endregion Options
