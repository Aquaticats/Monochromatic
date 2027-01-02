/**
 The PowerShell relay program and the first line that names its port and host
 process.
 */

import relayProgramSource from '../../../../../cli-rust/src/hyper_v/relay_program.cs' with { type: 'text', };

import { powerShellSingleQuoted, } from './maker-identity.ts';

/**
 Milliseconds a relay bounds its own connection attempt to the guest: the guest
 may still be booting, and the client waiting on the relay must not hang.
 */
export const RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS = 1_500;

/**
 Milliseconds a relay with no connection stays alive before ending itself, so a
 relay left by a died caller does not stand forever.
 */
const RELAY_IDLE_EXIT_MILLISECONDS = 30_000;

/**
 Milliseconds one connection may carry no bytes either way before it is closed.
 The guest ssh client's keepalive interval is shorter, so a quiet live command
 keeps its connection.
 */
const RELAY_CONNECTION_IDLE_MILLISECONDS = 30_000;

/**
 Connections one relay serves at once: mvm opens one connection through a relay
 per guest ssh call, and one relay per command, push or pull.
 */
const RELAY_MAX_CONNECTIONS = 8;

/**
 The relay PowerShell program: a listener on an operating-system-chosen loopback
 port that serves every client on its own task, bounds each guest connect to
 {@link RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS}, and drops a connection when
 either side goes away.

 @param connectTimeoutMilliseconds - guest connect limit in milliseconds

 @param connectionIdleMilliseconds - connection idle limit in milliseconds

 @param guestAddress - guest address the relay reaches

 @param guestPort - guest SSH port

 @param idleExitMilliseconds - idle time before the relay exits

 @param maxConnections - connections served at once

 @returns PowerShell text

 @example
 ```ts
 const script = relayScript({ guestAddress: '172.24.16.42', guestPort: 22 });
 ```
 */
export function relayScript({
  connectionIdleMilliseconds = RELAY_CONNECTION_IDLE_MILLISECONDS,
  connectTimeoutMilliseconds = RELAY_GUEST_CONNECT_TIMEOUT_MILLISECONDS,
  guestAddress,
  guestPort = 22,
  idleExitMilliseconds = RELAY_IDLE_EXIT_MILLISECONDS,
  maxConnections = RELAY_MAX_CONNECTIONS,
}: {
  readonly connectionIdleMilliseconds?: number;
  readonly connectTimeoutMilliseconds?: number;
  readonly guestAddress: string;
  readonly guestPort?: number;
  readonly idleExitMilliseconds?: number;
  readonly maxConnections?: number;
},): string {
  /**
   C# relay class compiled into the PowerShell host once per relay.
   */
  const csharp = relayProgramSource
    .replace('__MAX_CONNECTIONS__', String(maxConnections,),)
    .replace('__CONNECT_TIMEOUT__', String(connectTimeoutMilliseconds,),)
    .replace('__IDLE_EXIT__', String(idleExitMilliseconds,),)
    .replace('__CONNECTION_IDLE__', String(connectionIdleMilliseconds,),);
  /**
   C# source as base64, so the PowerShell program carries no here-string and
   stays short enough to pass through the remote command.
   */
  const sourceBase64 = Buffer.from(
    csharp,
    'utf8',
  )
    .toString('base64',);
  return [
    '# mvm-relay',
    "$ErrorActionPreference = 'Stop'",
    `$mvmSource = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('${sourceBase64}'))`,
    'Add-Type -TypeDefinition $mvmSource',
    `[void][MvmRelay]::Run(${powerShellSingleQuoted(guestAddress,)}, ${String(guestPort,)})`,
  ]
    .join('\n',);
}

/**
 What one relay's first line names: its loopback port and its host process
 number.
 */
export type RelayListening = {
  readonly port: number;
  readonly pid: number;
};

/**
 Marker when the relay has printed no listening line yet.
 */
export const NO_RELAY_LISTENING: unique symbol = Symbol('relay has printed no listening line');

/**
 Whether text holds digits only.

 @param text - text to check

 @returns whether every character is a decimal digit
 */
function digitsOnly(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if (!'0123456789'.includes(character,))
      return false;
  }
  return true;
}

/**
 What one relay's first line names: its loopback port and its host process
 number.

 @param stdout - relay standard output so far

 @returns port and process number, or the absent marker when the line has not arrived

 @example
 ```ts
 parseRelayListening('RELAY_LISTENING 51234 4242\n'); // { port: 51234, pid: 4242 }
 ```
 */
export function parseRelayListening(stdout: string,): RelayListening | typeof NO_RELAY_LISTENING {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    /**
     Prefix before the two numbers.
     */
    const prefix = 'RELAY_LISTENING ';
    if (!trimmed.startsWith(prefix,))
      continue;
    /**
     Two number words after the prefix.
     */
    const parts = trimmed.slice(prefix.length,)
      .split(' ',);
    if (parts.length !== 2)
      continue;
    /**
     Port and process number words.
     */
    const [portText, pidText] = parts;
    if ((portText === undefined) || (pidText === undefined)
      || (!digitsOnly(portText,))
      || (!digitsOnly(pidText,)))
      continue;
    return {
      pid: Number(pidText,),
      port: Number(portText,),
    };
  }
  return NO_RELAY_LISTENING;
}
