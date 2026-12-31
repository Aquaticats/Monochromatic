/**
 Tests for the private addresses of the desktop capture: every variable is set to a value of the run's own, every socket
 path fits the Unix and D-Bus limits, and a failed private bus stops the capture before any capture program starts.

 @module
 */

import { join, } from 'node:path';

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import {
  DEFAULT_UNIT_LIMITS,
  sessionLaunchArguments,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/session-launch.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { commandStartEnvironment, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-command.ts';

import {
  captureAddressesFromProcess,
  captureEnvironmentLayout,
  MAX_DBUS_SOCKET_PATH_LENGTH,
  MAX_SOCKET_PATH_LENGTH,
  PRIVATE_ADDRESS_VARIABLES,
  PRIVATE_WAYLAND_DISPLAY,
} from './capture-environment.ts';

/**
 The package's command, started as a program the way Pants starts it.
 */
const CLI = join(
  import.meta.dirname,
  'cli.ts',
);

await describe({
  name: captureEnvironmentLayout.name,
  children: [
    it({
      name: 'keeps every private socket path under the Unix and D-Bus limits and names no owner folder',
      fn: async ({ expect, }) => {
        const layout = captureEnvironmentLayout({
          pid: 123_456,
          runtimeParent: '/run/user/1000',
          scratchRoot: '/work/scratch',
        },);
        expect(layout.runtimeDirectory,).toBe('/run/user/1000/mpg-123456',);
        expect(layout.busSocket.length,).toBeLessThan(MAX_DBUS_SOCKET_PATH_LENGTH,);
        expect(layout.runtimeDirectory.length,).toBeLessThan(MAX_SOCKET_PATH_LENGTH,);
        expect(layout.waylandDisplay,).toBe(PRIVATE_WAYLAND_DISPLAY,);
        expect(layout.home,).not.toBe(layout.runtimeDirectory,);
        expect(layout.busSocket.startsWith(layout.runtimeDirectory,),).toBe(true,);
      },
    },),
  ],
},);

await describe({
  name: captureAddressesFromProcess.name,
  children: [
    it({
      name: 'returns the four nonempty private addresses and refuses an unset or empty one',
      fn: async ({ expect, }) => {
        const privateEnvironment = {
          DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1000/mpg-1/bus',
          HOME: '/work/private/home',
          WAYLAND_DISPLAY: PRIVATE_WAYLAND_DISPLAY,
          XDG_RUNTIME_DIR: '/run/user/1000/mpg-1',
        };
        expect(captureAddressesFromProcess(privateEnvironment,),).toEqual(privateEnvironment,);
        for (const name of PRIVATE_ADDRESS_VARIABLES) {
          expect(function missing() {
            captureAddressesFromProcess({
              ...privateEnvironment,
              [name]: '',
            },);
          },).toThrow(name,);
        }
      },
    },),
  ],
},);

await describe({
  name: 'a session unit of a private capture',
  children: [
    it({
      name: 'sets all four own addresses and keeps its Wayland display name in a headless unit',
      fn: async ({ expect, }) => {
        const args = sessionLaunchArguments({
          display: { kind: 'headless', gpu: '/dev/dri/renderD129', },
          unit: 'music-player-e2e-1-wide',
          logPath: '/work/wide.log',
          sinkName: 'sink',
          xdg: '/work/wide-xdg',
          binDir: '/work/bin',
          host: {
            runtimeDir: '/run/user/1000/mpg-1',
            waylandDisplay: PRIVATE_WAYLAND_DISPLAY,
            path: '/usr/bin',
          },
          compositorPath: '/bin/compositor',
          socket: '/work/wide.sock',
          extraEnv: {
            DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1000/mpg-1/bus',
            HOME: '/work/wide-home',
          },
          options: {
            accent: '4E5E8B',
            bindPaths: ['/work/bind-root:/mnt',],
            height: 800,
            label: 'wide',
            library: '/mnt/Music',
            privateEnvironment: true,
            scheme: 'light',
            width: 1_012,
          },
          releaseBinary: '/app/music-player',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        expect(args,).toContain('--setenv=HOME=/work/wide-home',);
        expect(args,).toContain('--setenv=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/mpg-1/bus',);
        expect(args,).toContain('--setenv=XDG_RUNTIME_DIR=/run/user/1000/mpg-1',);
        expect(args,).toContain(`--setenv=WAYLAND_DISPLAY=${PRIVATE_WAYLAND_DISPLAY}`,);
        expect(args,).toContain('--property=BindPaths=/work/bind-root:/mnt',);
        expect(args.some((argument,) => argument.includes('UnsetEnvironment=') && argument.includes('WAYLAND_DISPLAY'),),)
          .toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: 'capture with a private bus that cannot start',
  children: [
    it({
      name: 'ends before the private session bus and starts no capture program',
      fn: async ({ expect, }) => {
        await using folder = await usingTempDirectory({ prefix: 'gallery-private-bus-failure-', },);
        const env = await commandStartEnvironment({ folder: folder.path, },);
        const result = await runCommand({
          command: process.execPath,
          args: [
            CLI,
            'capture',
            '--only',
            'two-pane-light',
          ],
          env: {
            ...env,
            GALLERY_DBUS_DAEMON: '/bin/false',
          },
          timeoutMs: 30_000,
        },);
        expect(result.status,).toBe(1,);
        expect(result.stderr,).toContain('the private session bus did not come up, so the capture started nothing',);
        expect(result.stderr,).not.toContain('createNullSink',);
        expect(result.stderr,).not.toContain('session two-pane-light',);
        expect(result.stderr,).not.toContain('startSession',);
      },
    },),
  ],
},);
