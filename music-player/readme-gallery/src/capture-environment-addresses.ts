/**
 The four private addresses of a desktop capture and the short paths that hold their sockets.

 @example
 ```ts
 import { captureEnvironmentLayout, } from './capture-environment-addresses.ts';

 captureEnvironmentLayout({ runtimeParent: '/run/user/1000', pid: 42, scratchRoot: '/work/scratch', },);
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

/**
 The four variables every program the capture starts must receive from the capture itself.
 */
export const PRIVATE_ADDRESS_VARIABLES = [
  'HOME',
  'XDG_RUNTIME_DIR',
  'WAYLAND_DISPLAY',
  'DBUS_SESSION_BUS_ADDRESS',
] as const;

/**
 One of the four private address variables.
 */
export type PrivateAddressVariable = typeof PRIVATE_ADDRESS_VARIABLES[number];

/**
 The longest Unix socket path Linux accepts, in bytes, including the terminating NUL.
 */
export const MAX_SOCKET_PATH_LENGTH = 108;

/**
 The longest path D-Bus accepts for a socket address, in bytes.
 */
export const MAX_DBUS_SOCKET_PATH_LENGTH = 99;

/**
 The Wayland display name the capture passes to programs it starts. It names no socket in the caller's runtime
 directory; a session's hosted app receives the nested compositor's own socket name.
 */
export const PRIVATE_WAYLAND_DISPLAY = 'wayland-0';

/**
 Environment fields the four private addresses are read from.
 */
type PrivateAddressSource = Readonly<{
  DBUS_SESSION_BUS_ADDRESS?: string;
  HOME?: string;
  WAYLAND_DISPLAY?: string;
  XDG_RUNTIME_DIR?: string;
}>;

/**
 Where a private capture environment lives.

 @example
 ```ts
 const layout = captureEnvironmentLayout({ runtimeParent: '/run/user/1000', pid: 42, scratchRoot: '/work/scratch', },);
 ```
 */
export type CaptureEnvironmentLayout = {
  readonly busSocket: string;
  readonly home: string;
  readonly runtimeDirectory: string;
  readonly waylandDisplay: string;
};

/**
 Reads one nonempty private address from an environment.

 @param environment - variables to read

 @param name - variable name in `PRIVATE_ADDRESS_VARIABLES`

 @returns its value

 @throws CheckFailureError when it is unset or empty
 */
function privateAddress(
  {
    environment,
    name,
  }: {
    readonly environment: PrivateAddressSource;
    readonly name: PrivateAddressVariable;
  },
): string {
  /**
   Value in the environment.
   */
  const value = environment[name];
  if ((value === undefined) || (value === ''))
    throw new CheckFailureError(
      `the capture needs ${name} set to a private address; it is unset or empty, so the capture stops before starting a `
        + 'program',
    );
  return value;
}

/**
 Reads the four private addresses from an environment, refusing any that is unset or empty.

 @param environment - variables to read; defaults to the current process

 @returns the four addresses, all nonempty strings

 @throws CheckFailureError when one of the four is unset or empty

 @example
 ```ts
 const addresses = captureAddressesFromProcess();
 ```
 */
export function captureAddressesFromProcess(
  environment: PrivateAddressSource = process.env,
): Readonly<Record<PrivateAddressVariable, string>> {
  return {
    DBUS_SESSION_BUS_ADDRESS: privateAddress({
      environment,
      name: 'DBUS_SESSION_BUS_ADDRESS',
    },),
    HOME: privateAddress({
      environment,
      name: 'HOME',
    },),
    WAYLAND_DISPLAY: privateAddress({
      environment,
      name: 'WAYLAND_DISPLAY',
    },),
    XDG_RUNTIME_DIR: privateAddress({
      environment,
      name: 'XDG_RUNTIME_DIR',
    },),
  };
}

/**
 Computes the short paths of one capture environment.

 @param runtimeParent - existing per-user runtime folder under which the short directory is made

 @param pid - process id that names the directory

 @param scratchRoot - scratch folder of the capture, where the private home goes

 @returns the layout's paths

 @example
 ```ts
 captureEnvironmentLayout({ runtimeParent: '/run/user/1000', pid: 42, scratchRoot: '/work/scratch', },);
 ```
 */
export function captureEnvironmentLayout(
  {
    pid,
    runtimeParent,
    scratchRoot,
  }: {
    readonly pid: number;
    readonly runtimeParent: string;
    readonly scratchRoot: string;
  },
): CaptureEnvironmentLayout {
  return {
    busSocket: join(
      runtimeParent,
      `mpg-${String(pid,)}`,
      'bus',
    ),
    home: join(
      scratchRoot,
      'private-environment',
      'home',
    ),
    runtimeDirectory: join(
      runtimeParent,
      `mpg-${String(pid,)}`,
    ),
    waylandDisplay: PRIVATE_WAYLAND_DISPLAY,
  };
}
