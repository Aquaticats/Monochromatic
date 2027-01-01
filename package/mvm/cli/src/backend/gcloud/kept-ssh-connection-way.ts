/**
 How a client reaches a machine: over the kept connection, or by itself.

 @module
 */

import { scriptOfTheMvmCommand, } from '../background-process.ts';
import { VM_PREFIX, } from '../../config.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  GCLOUD_COMMAND_ENV,
  gcloudCommand,
  gcloudRouteTunnels,
} from './config.ts';
import { IAP_TUNNEL_PORT, } from './iap-tunnel-protocol.ts';
import { gcloudGuestAccountOf, } from './cachyos-guest.ts';
import { gcloudOpenSshOptionTokens, } from './ssh-arguments.ts';
import {
  gcloudKnownHostsPath,
  gcloudPrivateKeyPath,
} from './ssh-key.ts';
import type { GcloudTarget, } from './target.ts';

/**
 Destination word of a call that travels a kept connection, which reads only the
 socket.
 */
export const KEPT_DESTINATION = 'mvm-kept';

/**
 Returned when the listing lacks what a connection of mvm's own needs.
 */
export const NO_DIRECT_WAY: unique symbol = Symbol('the listing lacks what a connection needs',);

/**
 How one client reaches a machine: the options it passes and the destination it
 names.

 @example
 ```ts
 const way: GcloudSshWay = { destination: 'mvm-kept', options: ['-o', 'ControlPath=/run/user/1000/s'] };
 ```
 */
export type GcloudSshWay = {
  /**
   Options before the destination.
   */
  readonly options: readonly string[];
  /**
   Destination the client names.
   */
  readonly destination: string;
};

/**
 The options of a call that only travels the kept connection: it connects by
 itself in no case.

 @param socket - the kept connection's socket

 @returns OpenSSH option tokens

 @example
 ```ts
 keptOptions('/run/user/1000/mvm-gcloud-ssh/a-b');
 ```
 */
export function keptOptions(socket: string,): readonly string[] {
  return [
    '-F',
    '/dev/null',
    '-o',
    `ControlPath=${socket}`,
    '-o',
    'ControlMaster=no',
    '-o',
    'ProxyCommand=false',
    // The messages that say a call never reached the server are debug ones.
    '-o',
    'LogLevel=DEBUG1',
    '-o',
    'BatchMode=yes',
  ];
}

/**
 The options that reach a machine through the IAP tunnel.

 @param target - resolved machine

 @param name - VM name without the mvm- prefix

 @returns OpenSSH option tokens
 */
async function tunnelOptions({
  target,
  name,
}: {
  readonly target: GcloudTarget;
  readonly name: string;
},): Promise<readonly string[]> {
  /**
   Whether this run stands in for gcloud through MVM_GCLOUD_COMMAND, where the
   stand-in tunnel is the only tunnel a test has.
   */
  const gcloudIsStandIn = ((process.env[GCLOUD_COMMAND_ENV] ?? '') !== '');
  /**
   The tunnel's command: mvm's own WebSocket tunnel, which falls back to gcloud
   on one line when it cannot open, or gcloud itself when a stand-in `gcloud`
   is named, each word quoted for the shell OpenSSH runs it with.
   */
  const script = await scriptOfTheMvmCommand();
  /**
   Command line OpenSSH runs as its ProxyCommand.
   */
  const quoted = shellLineFromWords({
    osFamily: 'linux',
    words: gcloudIsStandIn || (script === '')
      ? [
        ...gcloudCommand(),
        'compute',
        'start-iap-tunnel',
        `${VM_PREFIX}${name}`,
        String(IAP_TUNNEL_PORT,),
        '--listen-on-stdin',
        `--zone=${target.machine
          .zone}`,
        ...target.project
          .projectArgs,
        '--verbosity=warning',
      ]
      : [
        process.execPath,
        script,
        '--internal-iap-tunnel',
        target.project
          .id,
        target.machine
          .zone,
        `${VM_PREFIX}${name}`,
        String(IAP_TUNNEL_PORT,),
      ],
  },);
  /**
   The command with each `%` doubled, so OpenSSH expands nothing in it.
   */
  const proxy = quoted.replaceAll(
    '%',
    '%%',
  );
  return [
    '-o',
    `ProxyCommand=${proxy}`,
    '-o',
    'ProxyUseFdpass=no',
  ];
}

/**
 How `ssh` connects to a machine by itself: the managed key and host-key file
 as `gcloud compute ssh --plain` is handed them, and the host key recorded under
 the name `gcloud` records it by (`surface/compute/ssh.py` of the Google Cloud
 SDK): through the IAP tunnel, here the `ProxyCommand`,
 `compute.<instance number>`, and by the external route the address itself.

 @param target - resolved machine

 @param name - VM name without the mvm- prefix

 @returns the way, or {@link NO_DIRECT_WAY} when the listing named no instance
 number, or no external address for a route that needs one

 @example
 ```ts
 const way = directWay({ target, name: 'dev-01' });
 ```
 */
export async function directWay({
  target,
  name,
}: {
  readonly target: GcloudTarget;
  readonly name: string;
},): Promise<GcloudSshWay | typeof NO_DIRECT_WAY> {
  /**
   Machine read from the listing.
   */
  const { machine, } = target;
  /**
   What the connection needs of it, empty when the record held none.
   */
  const {
    instanceId,
    externalAddress,
  } = machine.connectionFacts?.() ?? {
    externalAddress: '',
    instanceId: '',
  };
  if ((instanceId === '') || ((!gcloudRouteTunnels(target.route,)) && (externalAddress === '')))
    return NO_DIRECT_WAY;
  /**
   Name the machine's host key is recorded under.
   */
  const alias = `compute.${instanceId}`;
  /**
   How the bytes reach the machine.
   */
  const routeOptions = gcloudRouteTunnels(target.route,)
    ? await tunnelOptions({
      name,
      target,
    },)
    : [
      '-o',
      `HostName=${externalAddress}`,
    ];
  return {
    destination: `${gcloudGuestAccountOf(machine.labels,)}@${alias}`,
    options: [
      ...gcloudOpenSshOptionTokens({
        keyPath: gcloudPrivateKeyPath(),
        knownHostsPath: gcloudKnownHostsPath(),
      },),
      ...routeOptions,
    ],
  };
}
