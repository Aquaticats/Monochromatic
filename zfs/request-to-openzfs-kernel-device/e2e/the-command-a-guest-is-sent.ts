// The command text a guest is sent, and the environment its suites read.
//
// What:  quotes a shell script, builds the command line one guest script runs by, names the root prefix a backend
//        needs, and writes the environment every live suite reads.

import {
  ACCOUNT,
  ACCOUNT_POOL,
  FIXTURE_ROOT,
  GUEST_TIMEOUT_MARGIN_SECONDS,
  OPENZFS_PREFIX,
  OPENZFS_SOURCE,
} from './the-guest-and-openzfs-paths.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The command a guest is sent

/**
 Milliseconds in a second, which turns a guest script's bound into the seconds its `timeout` takes.
 */
const MILLISECONDS_IN_A_SECOND = 1_000;

/**
 Quote one block of shell for the guest's `sh -ec`, quotes included.

 @param script - the shell text to quote

 @returns the script inside single quotes, its own quotes escaped

 @example
 ```ts
 shellQuote('uname --kernel-release');
 ```
 */
export function shellQuote(script: string): string {
  return `'${script.replaceAll(
    "'",
    `'\\''`
  )}'`;
}

/**
 One guest script, its log and the time it may take.
 */
export type GuestScript = {
  readonly options: Options;
  readonly script: string;
  readonly log: string;
  readonly timeout: number;
};

/**
 The shell prefix that runs one guest command as root, trailing space included, or empty text.
 A libvirt guest's command already runs as root through the guest agent, so its prefix is nothing.

 @param options - the run's options, whose backend names the prefix words

 @returns the root prefix and its trailing space, or empty text

 @example
 ```ts
 rootPrefixOf(options); // "sudo "
 ```
 */
export function rootPrefixOf(options: Options): string {
  return (options.backend
    .rootWords
    .length
    === 0) ? '' : `${options.backend
      .rootWords
      .join(' ')} `;
}

/**
 The command line one guest script is run by, its name checked first and its bound inside.

 @param options - the run's options, whose guest name the command checks

 @param script - the shell text the guest runs

 @param timeout - the bound in milliseconds the guest command is given

 @returns the shell command the guest agent runs

 @example
 ```ts
 guestCommandOf({ options, script, timeout });
 ```
 */
export function guestCommandOf({
  options,
  script,
  timeout
}: {
  readonly options: Options;
  readonly script: string;
  readonly timeout: number;
}): string {
  return `test "$(hostname)" = ${options.backend
    .hostnameOf(options.name)} && ${rootPrefixOf(options)}timeout ${Math.floor(timeout / MILLISECONDS_IN_A_SECOND) - GUEST_TIMEOUT_MARGIN_SECONDS} sh -ec ${shellQuote(script)}`;
}


/**
 The environment every live suite reads, as shell assignments.

 Each `*_GUEST` variable carries the guest's own hostname, which is what the crate's arms compare `gethostname()` with
 before they change a dataset; on libvirt that is the name the run gave, and on a cloud backend it is the instance's name.

 @param options - the run's options, whose guest name the environment carries

 @returns shell assignments naming the guest and the fixture paths

 @example
 ```ts
 fixtureEnvironment(options);
 ```
 */
export function fixtureEnvironment(options: Options): string {
  return `MONOCHROMATIC_ZFS_FIXTURE_GUEST=${options.backend
    .hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_SBIN=${OPENZFS_PREFIX}/sbin `
    +
    `MONOCHROMATIC_ZFS_FIXTURE_ROOT=${FIXTURE_ROOT} `
    +
    `MONOCHROMATIC_ZFS_FIXTURE_ACCOUNT=${ACCOUNT} `
    +
    `MONOCHROMATIC_ZFS_FIXTURE_ACCOUNT_POOL=${ACCOUNT_POOL} `
    +
    `MONOCHROMATIC_ZFS_FIXTURE_SOURCE=${OPENZFS_SOURCE} `
    +
    `MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=compatible`;
}

/**
 One guest script runner, such as the spawner run-fixture.ts passes to a moved step.
 */
export type GuestRunner = (script: GuestScript) => Promise<void>;

/**
 One guest script capture, such as the spawner run-fixture.ts passes to a moved step.
 */
export type GuestCaptureRunner = (script: GuestScript) => Promise<string>;

//endregion The command a guest is sent
