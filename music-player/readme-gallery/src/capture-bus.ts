/**
 The service-free private session bus of one desktop capture, its short runtime directory and its audio socket links.

 @example
 ```ts
 const bus = await startPrivateBus({ layout, runtimeParent: '/run/user/1000', rl, },);
 ```

 @packageDocumentation
 */

import {
  chmod,
  mkdir,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import type {
  CaptureEnvironmentLayout,
  PrivateAddressVariable,
} from './capture-environment-addresses.ts';

/**
 Milliseconds allowed for `dbus-daemon` to print its address and process id.
 */
export const BUS_START_TIMEOUT_MS = 3_000;

/**
 Directory mode for the private runtime directory.
 */
const PRIVATE_RUNTIME_MODE = 0o700;

/**
 Times the cleanup looks for the recorded bus process before sending a kill signal.
 */
const BUS_STOP_ATTEMPTS = 20;

/**
 Milliseconds between two looks at the recorded bus process during cleanup.
 */
const BUS_STOP_PAUSE_MS = 25;

/**
 A service-free D-Bus configuration: no service directory can start a host program through the private bus.
 */
const BUS_CONFIGURATION = `<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN"
 "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig>
  <type>session</type>
  <keep_umask/>
  <listen>unix:path=/dev/null/replaced-by-the-address-option</listen>
  <auth>EXTERNAL</auth>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
`;

/**
 A running private session bus and its runtime folder.

 @example
 ```ts
 const bus = await startPrivateBus({ layout, runtimeParent: '/run/user/1000', rl, },);
 ```
 */
export type PrivateBus = {
  readonly busPid: number;
  readonly stop: () => Promise<void>;
};

/**
 Links one audio socket inside the private runtime directory, or logs why it is absent.

 @param from - host socket path

 @param to - private socket path

 @param rl - logger of the private environment

 @param what - short name of the socket for the log
 */
async function linkSocket(
  {
    from,
    rl,
    to,
    what,
  }: {
    readonly from: string;
    readonly rl: ReturnType<typeof tagged>;
    readonly to: string;
    readonly what: string;
  },
): Promise<void> {
  try {
    await symlink(
      from,
      to,
    );
  }
  catch (error: unknown) {
    rl.debug(`no host ${what} socket at ${from}: ${caughtValueText(error,)}`,);
  }
}

/**
 Tells whether a string holds one or more ASCII digits.

 @param line - text to test

 @returns true when every character is a digit and the text is not empty
 */
function isDigits(line: string,): boolean {
  return (line !== '')
    && Array.from(line,)
      .every(function isDigit(character,) {
        return (character >= '0') && (character <= '9');
      },);
}

/**
 Starts a service-free private session bus under the layout's runtime folder and records its process number.

 @param dbusDaemon - program that starts the bus

 @param environment - the four private addresses passed to the daemon

 @param layout - short paths of this run's environment

 @param rl - logger of the private environment

 @param runtimeParent - existing per-user runtime folder the audio sockets come from

 @returns the bus process number and its stop function

 @throws CheckFailureError when the daemon fails or prints no Unix address and process id

 @example
 ```ts
 const bus = await startPrivateBus({ dbusDaemon: 'dbus-daemon', environment, layout, rl, runtimeParent: '/run/user/1000', },);
 ```
 */
export async function startPrivateBus(
  {
    dbusDaemon,
    environment,
    layout,
    rl,
    runtimeParent,
    waylandSocketSource,
  }: {
    readonly dbusDaemon: string;
    readonly environment: Readonly<Record<PrivateAddressVariable, string>>;
    readonly layout: CaptureEnvironmentLayout;
    readonly rl: ReturnType<typeof tagged>;
    readonly runtimeParent: string;
    readonly waylandSocketSource?: string;
  },
): Promise<PrivateBus> {
  await rm(
    layout.runtimeDirectory,
    {
      force: true,
      recursive: true,
    },
  );
  await mkdir(
    layout.runtimeDirectory,
    { recursive: true, },
  );
  await chmod(
    layout.runtimeDirectory,
    PRIVATE_RUNTIME_MODE,
  );
  await linkSocket({
    from: join(
      runtimeParent,
      'systemd',
    ),
    rl,
    to: join(
      layout.runtimeDirectory,
      'systemd',
    ),
    what: 'user manager',
  },);
  await linkSocket({
    from: join(
      runtimeParent,
      'pipewire-0',
    ),
    rl,
    to: join(
      layout.runtimeDirectory,
      'pipewire-0',
    ),
    what: 'PipeWire',
  },);
  await mkdir(
    join(
      layout.runtimeDirectory,
      'pulse',
    ),
    { recursive: true, },
  );
  await linkSocket({
    from: join(
      runtimeParent,
      'pulse/native',
    ),
    rl,
    to: join(
      layout.runtimeDirectory,
      'pulse/native',
    ),
    what: 'Pulse',
  },);
  if (waylandSocketSource !== undefined)
    await linkSocket({
      from: waylandSocketSource,
      rl,
      to: join(
        layout.runtimeDirectory,
        layout.waylandDisplay,
      ),
      what: 'Wayland',
    },);
  /**
   Where the service-free bus configuration sits.
   */
  const configurationPath = join(
    layout.runtimeDirectory,
    'bus.conf',
  );
  await writeFile(
    configurationPath,
    BUS_CONFIGURATION,
  );
  /**
   Result of starting the private bus.
   */
  const started = await runCommand({
    command: dbusDaemon,
    args: [
      '--fork',
      '--print-address=1',
      '--print-pid=1',
      `--config-file=${configurationPath}`,
      `--address=unix:path=${layout.busSocket}`,
    ],
    env: environment,
    timeoutMs: BUS_START_TIMEOUT_MS,
  },);
  if (started.status !== 0) {
    await rm(
      layout.runtimeDirectory,
      {
        force: true,
        recursive: true,
      },
    );
    throw new CheckFailureError(
      `the private session bus did not come up, so the capture started nothing: ${started.stderr}`,
    );
  }
  /**
   Lines printed by the daemon: its address and its process id.
   */
  const lines = started.stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },);
  /**
   The printed Unix address line.
   */
  const addressLine = lines.find(function isAddress(line,) {
    return line.startsWith('unix:',);
  },);
  /**
   The printed process number line.
   */
  const pidText = lines.find(isDigits,);
  /**
   Process number of the started daemon, recorded so cleanup ends exactly this process.
   */
  const busPid = Number(pidText,);
  if ((addressLine === undefined) || (!addressLine.startsWith(`unix:path=${layout.busSocket}`,))
    || (!Number.isInteger(busPid))
    || (busPid <= 0)) {
    if (Number.isInteger(busPid) && (busPid > 0)) {
      try {
        process.kill(
          busPid,
          'SIGTERM',
        );
      }
      catch (error: unknown) {
        rl.debug(`the private bus was already gone: ${caughtValueText(error,)}`,);
      }
    }
    await rm(
      layout.runtimeDirectory,
      {
        force: true,
        recursive: true,
      },
    );
    throw new CheckFailureError(
      `the private session bus did not print its address and process id; it printed ${JSON.stringify(started.stdout,)}`,
    );
  }
  rl.info(`started private session bus ${String(busPid,)} at ${layout.busSocket}`,);
  /**
   Ends the recorded bus process and removes its runtime folder.
   */
  async function stop(): Promise<void> {
    try {
      process.kill(
        busPid,
        'SIGTERM',
      );
    }
    catch (error: unknown) {
      rl.debug(`the private bus ${String(busPid,)} was already gone: ${caughtValueText(error,)}`,);
    }
    for (let attempt = 0; attempt < BUS_STOP_ATTEMPTS; attempt += 1) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one recorded process must leave before its folder goes
      await wait(BUS_STOP_PAUSE_MS,);
      try {
        process.kill(
          busPid,
          0,
        );
      }
      catch (error: unknown) {
        rl.debug(`the private bus ${String(busPid,)} left after its signal: ${caughtValueText(error,)}`,);
        break;
      }
    }
    try {
      process.kill(
        busPid,
        0,
      );
      process.kill(
        busPid,
        'SIGKILL',
      );
    }
    catch (error: unknown) {
      rl.debug(`the private bus ${String(busPid,)} ended after its signal: ${caughtValueText(error,)}`,);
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
    busPid,
    stop,
  };
}
