/**
 The private addresses of one desktop capture: its own home, runtime directory, Wayland display name and session bus
 address, plus a stop that removes the bus and restores the caller's environment.

 Every program the capture command starts gets these values set and never unset, so no program can reach the desktop
 session of the person who ran it. The private bus is a service-free `dbus-daemon`; a failure to start it throws before
 the compositor or any other program starts.

 @example
 ```ts
 import { startCaptureEnvironment, } from './capture-environment.ts';

 await using environment = await startCaptureEnvironment({ scratchRoot: '/work/scratch', },);
 environment.apply();
 ```

 @packageDocumentation
 */

import {
  mkdir,
  rm,
} from 'node:fs/promises';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import { startPrivateBus, } from './capture-bus.ts';
import {
  type CaptureEnvironmentLayout,
  captureEnvironmentLayout,
  MAX_DBUS_SOCKET_PATH_LENGTH,
  MAX_SOCKET_PATH_LENGTH,
  PRIVATE_ADDRESS_VARIABLES,
  type PrivateAddressVariable,
} from './capture-environment-addresses.ts';

export {
  BUS_START_TIMEOUT_MS,
} from './capture-bus.ts';
export {
  type CaptureEnvironmentLayout,
  captureAddressesFromProcess,
  captureEnvironmentLayout,
  MAX_DBUS_SOCKET_PATH_LENGTH,
  MAX_SOCKET_PATH_LENGTH,
  PRIVATE_ADDRESS_VARIABLES,
  type PrivateAddressVariable,
  PRIVATE_WAYLAND_DISPLAY,
} from './capture-environment-addresses.ts';

/**
 The running private environment: its values, how it is applied, and how it is ended.

 @example
 ```ts
 await using environment = await startCaptureEnvironment({ scratchRoot: '/work/scratch', },);
 ```
 */
export type CaptureEnvironment = {
  readonly [Symbol.asyncDispose]: () => Promise<void>;
  readonly busPid: number;
  readonly environment: Readonly<Record<PrivateAddressVariable, string>>;
  readonly layout: CaptureEnvironmentLayout;
  readonly apply: () => void;
};

/**
 Starts a service-free private session bus and returns the private addresses of the capture.

 The function checks all socket paths fit under the kernel and D-Bus limits before it starts the bus. When the bus does
 not print a Unix address and a process id within the deadline, the temporary bus process, if any, is ended by its
 recorded number and the function throws; no compositor or other capture program has started yet.

 @param scratchRoot - scratch folder of the capture, where the private home goes

 @param runtimeParent - existing per-user runtime folder; defaults to `/run/user/<uid>`

 @param dbusDaemon - program that starts the bus; defaults to the `GALLERY_DBUS_DAEMON` environment variable or `dbus-daemon`

 @returns the running environment; dispose ends the bus and removes its folder

 @throws CheckFailureError when a socket path is too long or the private bus does not come up

 @example
 ```ts
 await using environment = await startCaptureEnvironment({ scratchRoot: '/work/scratch', },);
 ```
 */
export async function startCaptureEnvironment(
  {
    dbusDaemon = process.env
      .GALLERY_DBUS_DAEMON
      ?? 'dbus-daemon',
    runtimeParent = `/run/user/${String(process.getuid?.() ?? 0,)}`,
    scratchRoot,
    waylandSocketSource,
  }: {
    readonly dbusDaemon?: string;
    readonly runtimeParent?: string;
    readonly scratchRoot: string;
    readonly waylandSocketSource?: string;
  },
): Promise<CaptureEnvironment> {
  /**
   Tagged logger naming the private environment.
   */
  const rl = tagged({
    tag: startCaptureEnvironment.name,
    l: logger,
  },);
  /**
   Short paths of this run's private environment.
   */
  const layout = captureEnvironmentLayout({
    pid: process.pid,
    runtimeParent,
    scratchRoot,
  },);
  expect({
    condition: layout.busSocket
      .length
      < MAX_DBUS_SOCKET_PATH_LENGTH,
    message: `the private bus socket path ${layout.busSocket} is ${String(layout.busSocket
      .length,)} bytes; `
      + `D-Bus keeps it under ${String(MAX_DBUS_SOCKET_PATH_LENGTH,)} bytes`,
  },);
  expect({
    condition: layout.runtimeDirectory
      .length
      < MAX_SOCKET_PATH_LENGTH,
    message: `the private runtime directory ${layout.runtimeDirectory} is ${String(layout.runtimeDirectory
      .length,)} `
      + `bytes; keep every socket path under ${String(MAX_SOCKET_PATH_LENGTH,)} bytes`,
  },);
  /**
   The four variables given to the bus and every later program.
   */
  const environment: Readonly<Record<PrivateAddressVariable, string>> = {
    DBUS_SESSION_BUS_ADDRESS: `unix:path=${layout.busSocket}`,
    HOME: layout.home,
    WAYLAND_DISPLAY: layout.waylandDisplay,
    XDG_RUNTIME_DIR: layout.runtimeDirectory,
  };
  /**
   The started bus, whose process number cleanup ends by.
   */
  const bus = await startPrivateBus({
    dbusDaemon,
    environment,
    layout,
    rl,
    runtimeParent,
    ...(waylandSocketSource === undefined) ? {} : { waylandSocketSource, },
  },);
  await mkdir(
    layout.home,
    { recursive: true, },
  );
  /**
   Values of every variable before `apply`, keyed by name.
   */
  const saved = new Map<string, string>();
  /**
   Names that were unset before `apply`, so restore deletes them again.
   */
  const wereUnset = new Set<string>();
  /**
   Host Pulse server address given to every program, because the host Pulse client cannot create its own folder
   under this runtime.
   */
  const pulseServer = `unix:${runtimeParent}/pulse/native`;
  /**
   Applies the private addresses to the current process, which every later program inherits.
   */
  function apply(): void {
    for (const name of PRIVATE_ADDRESS_VARIABLES) {
      /**
       Value before `apply`, if it was set.
       */
      const before = process.env[name];
      if (before === undefined)
        wereUnset.add(name,);
      else
        saved.set(
          name,
          before,
        );
      process.env[name] = environment[name];
    }
    /**
     Pulse server before `apply`, if it was set, so restore keeps it.
     */
    const beforePulse = process.env
      .PULSE_SERVER;
    if (beforePulse === undefined)
      wereUnset.add('PULSE_SERVER',);
    else
      saved.set(
        'PULSE_SERVER',
        beforePulse,
      );
    process.env
      .PULSE_SERVER = pulseServer;
  }
  /**
   Stops the recorded bus process, removes its folder and restores the caller's environment.
   */
  async function dispose(): Promise<void> {
    await bus.stop();
    for (const name of PRIVATE_ADDRESS_VARIABLES) {
      if (wereUnset.has(name,))
        Reflect.deleteProperty(
          process.env,
          name,
        );
      else {
        /**
         Value before `apply`.
         */
        const before = saved.get(name,);
        if (before !== undefined)
          process.env[name] = before;
      }
    }
    if (wereUnset.has('PULSE_SERVER',))
      Reflect.deleteProperty(
        process.env,
        'PULSE_SERVER',
      );
    else {
      /**
       Pulse server before `apply`.
       */
      const beforePulse = saved.get('PULSE_SERVER',);
      if (beforePulse !== undefined)
        process.env
          .PULSE_SERVER = beforePulse;
    }
    await rm(
      layout.runtimeDirectory,
      {
        force: true,
        recursive: true,
      },
    );
  }
  return {
    [Symbol.asyncDispose]: dispose,
    apply,
    busPid: bus.busPid,
    environment,
    layout,
  };
}
