/**
 The argument vectors the Google Cloud backend hands `gcloud compute ssh` and
 `gcloud compute scp`.

 Every call passes `--plain` and the OpenSSH options explicitly, so gcloud never
 writes to `~/.ssh/google_compute_known_hosts` or adds a key to project metadata,
 and so this workstation's unreadable system SSH config cannot stop the client:
 the probe's working invocation on 2026-12-19 passed `-F /dev/null` together
 with the explicit `-i`, known-hosts, strict-host-key and identity options
 (`doc/troubleshooting/openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md`).

 @module
 */

import type { GcloudNetworkRoute, } from './config.ts';

//region Constants

/**
 Per-connection timeout in seconds handed to OpenSSH, matching the OVHcloud and
 Hetzner backends' bound for a connection that never answers.
 */
const CONNECT_TIMEOUT_SECONDS = 10;

//endregion Constants

//region OpenSSH options

/**
 The OpenSSH options any connection of this backend passes, as ordered argv
 tokens: ignore the system configuration, use the managed key only, trust the
 backend's own known-hosts file, record a new machine's host key on first
 connection and refuse a changed one, and bound connection setup.

 @param keyPath - path of the managed private key

 @param knownHostsPath - path of the backend's known-hosts file

 @returns OpenSSH argv tokens

 @example
 ```ts
 const tokens = gcloudOpenSshOptionTokens({ keyPath: '/d/id_ed25519', knownHostsPath: '/d/known_hosts' });
 ```
 */
export function gcloudOpenSshOptionTokens({
  keyPath,
  knownHostsPath,
}: {
  readonly keyPath: string;
  readonly knownHostsPath: string;
},): readonly string[] {
  return [
    '-F',
    '/dev/null',
    '-i',
    keyPath,
    '-o',
    `UserKnownHostsFile=${knownHostsPath}`,
    '-o',
    'StrictHostKeyChecking=accept-new',
    '-o',
    'IdentitiesOnly=yes',
    '-o',
    `ConnectTimeout=${String(CONNECT_TIMEOUT_SECONDS,)}`,
  ];
}

/**
 The `--ssh-flag` words one `gcloud compute ssh` call carries. gcloud splits
 each `--ssh-flag` value on whitespace itself, so each token goes in as its own
 flag value.

 @param keyPath - path of the managed private key

 @param knownHostsPath - path of the backend's known-hosts file

 @returns repeated `--ssh-flag=` arguments

 @example
 ```ts
 const args = gcloudSshFlagArgs({ keyPath: '/d/id_ed25519', knownHostsPath: '/d/known_hosts' });
 ```
 */
export function gcloudSshFlagArgs({
  keyPath,
  knownHostsPath,
}: {
  readonly keyPath: string;
  readonly knownHostsPath: string;
},): readonly string[] {
  return gcloudOpenSshOptionTokens({
    keyPath,
    knownHostsPath,
  },)
    .map(function sshFlag(token,): string {
      return `--ssh-flag=${token}`;
    },);
}

/**
 The `--scp-flag` words one `gcloud compute scp` call carries; scp takes each
 flag value without splitting it on whitespace.

 @param keyPath - path of the managed private key

 @param knownHostsPath - path of the backend's known-hosts file

 @returns repeated `--scp-flag=` arguments

 @example
 ```ts
 const args = gcloudScpFlagArgs({ keyPath: '/d/id_ed25519', knownHostsPath: '/d/known_hosts' });
 ```
 */
export function gcloudScpFlagArgs({
  keyPath,
  knownHostsPath,
}: {
  readonly keyPath: string;
  readonly knownHostsPath: string;
},): readonly string[] {
  return gcloudOpenSshOptionTokens({
    keyPath,
    knownHostsPath,
  },)
    .map(function scpFlag(token,): string {
      return `--scp-flag=${token}`;
    },);
}

//endregion OpenSSH options

//region Gcloud flags

/**
 The network-routing words a `gcloud compute ssh` or `gcloud compute scp` call
 carries for the chosen route: an IAP tunnel for `iap-nat`, and none for
 `external-ip`, which reaches the machine's ephemeral external address.

 @param route - the network route the backend uses

 @returns the routing word in a list of one, or an empty list

 @example
 ```ts
 gcloudRouteArgs('iap-nat'); // ['--tunnel-through-iap']
 ```
 */
export function gcloudRouteArgs(route: GcloudNetworkRoute,): readonly string[] {
  return (route === 'iap-nat') ? ['--tunnel-through-iap',] : [];
}

/**
 The words that name the machine, its zone, its host keypair and its route for a
 `gcloud compute ssh` call: `--plain`, `--zone=`, `--ssh-key-file=`, the
 `--ssh-flag` options and the route's tunnel flag.

 @param route - the network route the backend uses

 @param zone - zone the instance stands in

 @param keyPath - path of the managed private key

 @param knownHostsPath - path of the backend's known-hosts file

 @returns the gcloud arguments shared by ssh and shell calls

 @example
 ```ts
 const args = gcloudSshBaseArgs({ keyPath, knownHostsPath, route: 'iap-nat', zone: 'us-central1-a' });
 ```
 */
export function gcloudSshBaseArgs({
  keyPath,
  knownHostsPath,
  route,
  zone,
}: {
  readonly keyPath: string;
  readonly knownHostsPath: string;
  readonly route: GcloudNetworkRoute;
  readonly zone: string;
},): readonly string[] {
  return [
    '--plain',
    `--zone=${zone}`,
    `--ssh-key-file=${keyPath}`,
    ...gcloudSshFlagArgs({
      keyPath,
      knownHostsPath,
    },),
    ...gcloudRouteArgs(route,),
  ];
}

/**
 The words that prepare one `gcloud compute scp` call for a machine: `--plain`,
 `--compress`, `--zone=`, `--ssh-key-file=`, the `--scp-flag` options and the
 route's tunnel flag.

 @param route - the network route the backend uses

 @param zone - zone the instance stands in

 @param keyPath - path of the managed private key

 @param knownHostsPath - path of the backend's known-hosts file

 @returns the gcloud arguments shared by push and pull calls

 @example
 ```ts
 const args = gcloudScpBaseArgs({ keyPath, knownHostsPath, route: 'iap-nat', zone: 'us-central1-a' });
 ```
 */
export function gcloudScpBaseArgs({
  keyPath,
  knownHostsPath,
  route,
  zone,
}: {
  readonly keyPath: string;
  readonly knownHostsPath: string;
  readonly route: GcloudNetworkRoute;
  readonly zone: string;
},): readonly string[] {
  return [
    '--plain',
    '--compress',
    `--zone=${zone}`,
    `--ssh-key-file=${keyPath}`,
    ...gcloudScpFlagArgs({
      keyPath,
      knownHostsPath,
    },),
    ...gcloudRouteArgs(route,),
  ];
}

//endregion Gcloud flags
