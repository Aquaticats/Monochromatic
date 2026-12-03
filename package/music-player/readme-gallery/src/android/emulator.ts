/**
 Starting and stopping an emulator the Android capture drives: a headful emulator on the host GPU as its own systemd
 user unit, from the private AVD copy `./avd.ts` prepared, on the pair of ports the operating system said was free.

 The rules the launch follows are the project's own (`.agents/skills/android-emulator/SKILL.md`): an emulator runs
 headful on the host GPU as its own systemd user unit, never under `-no-window`, `xvfb-run` or a container; and it is
 shut down gracefully with `sync`, an eight-second wait, `sync` and `adb emu kill`.

 @example
 ```ts
 import { startEmulator, } from './emulator.ts';

 await using emulator = await startEmulator({ device: 'phone', request },);
 ```

 @packageDocumentation
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';

import {
  emulatorSdkRoot,
  freePort,
  freePortPair,
  prepareAvd,
} from './avd.ts';
import {
  type AdbTarget,
  adbPath,
  adbRun,
  adbShell,
  ADB_TIMEOUT_MS,
} from './driver.ts';
import {
  BOOT_POLL_MS,
  BOOT_TIMEOUT_MS,
  SHUTDOWN_SYNC_WAIT_MS,
  STOP_POLL_MS,
  STOP_TIMEOUT_MS,
} from './avd.ts';
import type {
  Emulator,
  EmulatorRequest,
} from './emulator-types.ts';
import type { AndroidDevice, } from './setups.ts';

/**
 Starts one emulator as its own systemd user unit, from the private AVD copy, and waits until the guest has booted.

 The unit's name carries this process's number, so two captures on this machine never collide; its memory is capped at
 the bound the emulator skill records, and its ports are the pair the operating system said was free.

 @param device - which device to start

 @param request - where its scratch and its log live

 @returns the running emulator, with the adb target that reaches it

 @throws CheckFailureError when the display environment is unset, the AVD cannot be prepared, the unit cannot start, the
 device never appears, or the guest never finishes booting

 @example
 ```ts
 await using emulator = await startEmulator({ device: 'fold', request, },);
 ```
 */
export async function startEmulator(
  {
    device,
    request,
  }: {
    readonly device: AndroidDevice;
    readonly request: EmulatorRequest;
  },
): Promise<Emulator> {
  /**
   Tagged logger naming the launch.
   */
  const rl = tagged({
    tag: startEmulator.name,
    l: logger,
  },);
  /**
   The SDK that holds the emulator and the system images.
   */
  const sdk = await emulatorSdkRoot();
  /**
   The private AVD home, which holds both AVDs and nothing of the owned one.
   */
  const avdHome = join(
    request.androidRoot,
    'avd',
  );
  /**
   The private `HOME`, which holds this run's adb key and console token.
   */
  const home = join(
    request.androidRoot,
    `home-${device}`,
  );
  await mkdir(home, { recursive: true, },);
  /**
   The AVD to start.
   */
  const avdName = await prepareAvd({
    avdHome,
    device,
  },);
  /**
   The free console port, with the adb port beside it.
   */
  const consolePort = await freePortPair();
  /**
   The free port of the private adb server.
   */
  const serverPort = await freePort();
  /**
   The serial the emulator registers under, which is its console port with `emulator-` in front: the emulator started
   with `-ports 5812,5813` is `emulator-5812`, and the port beside it is its adb port. A round of 2026-12-03 built this
   serial from the port beside the console instead, so every command missed the guest, the boot wait burned its whole
   bound, and `adb emu kill` aimed at a device that was never there.
   */
  const serial = `emulator-${String(consolePort,)}`;
  /**
   The unit's name, which this process alone owns.
   */
  const unitName = `readme-gallery-${device}-emulator-${String(process.pid,)}`;
  await mkdir(
    request.logDirectory,
    { recursive: true, },
  );

  /**
   The display environment the headful emulator draws on, taken from the session this run was started in.
   */
  const display = process.env
    .DISPLAY;
  /**
   The Wayland display the same session offers, which the emulator prefers when it is there.
   */
  const waylandDisplay = process.env
    .WAYLAND_DISPLAY;
  if ((display === undefined) && (waylandDisplay === undefined))
    throw new CheckFailureError(
      'neither DISPLAY nor WAYLAND_DISPLAY is set, so a headful emulator would have nowhere to draw; headless '
        + 'launches are banned',
    );

  /**
   What `systemd-run` printed and how it ended.
   */
  const started = await runCommand({
    command: 'systemd-run',
    args: [
      '--user',
      `--unit=${unitName}`,
      '--collect',
      '--slice=agent-work.slice',
      '--property=MemoryMax=12G',
      '--expand-environment=no',
      `--setenv=DISPLAY=${display ?? ''}`,
      `--setenv=WAYLAND_DISPLAY=${waylandDisplay ?? ''}`,
      `--setenv=XDG_RUNTIME_DIR=${process.env
        .XDG_RUNTIME_DIR ?? ''}`,
      `--setenv=DBUS_SESSION_BUS_ADDRESS=${process.env
        .DBUS_SESSION_BUS_ADDRESS ?? ''}`,
      `--setenv=HOME=${home}`,
      `--setenv=ANDROID_USER_HOME=${join(home, '.android',)}`,
      `--setenv=ANDROID_AVD_HOME=${avdHome}`,
      `--setenv=ANDROID_ADB_SERVER_PORT=${String(serverPort,)}`,
      `--setenv=ANDROID_HOME=${sdk}`,
      `--setenv=ANDROID_SDK_ROOT=${sdk}`,
      join(
        sdk,
        'emulator',
        'emulator',
      ),
      '-avd',
      avdName,
      '-ports',
      `${String(consolePort,)},${String(consolePort + 1,)}`,
      '-no-snapshot',
      '-no-audio',
      '-no-boot-anim',
      '-gpu',
      'host',
      '-camera-back',
      'none',
      '-camera-front',
      'none',
      '-memory',
      '4096',
      '-cores',
      '4',
      '-no-metrics',
    ],
    timeoutMs: 60_000,
  },);
  if (started.status !== 0)
    throw new CheckFailureError(`systemd-run could not start ${unitName}: ${started.stderr}`,);

  /**
   The adb target that reaches this emulator and no other: the private server port, and the private `HOME` its console
   token lives in.
   */
  const adb: AdbTarget = {
    adbPath: adbPath(),
    home,
    serial,
    serverPort,
  };
  rl.info(`${unitName} started: ${avdName} on ports ${String(consolePort,)},${String(consolePort + 1,)}`,);

  /**
   The serials this run's own adb server lists.
   
   @returns the serials, one per device the server holds
   */
  async function listedSerials(): Promise<readonly string[]> {
    /**
     What the server answered.
     */
    const listed = await adbRun({
      target: adb,
      args: ['devices',],
      timeoutMs: 60_000,
    },);
    return listed.stdout
      .split('\n',)
      .slice(1,)
      .map(function serialOf(line,) {
        return line.split('\t',)[0] ?? '';
      },)
      .filter(function isNamed(candidate,): boolean {
        return candidate.trim() !== '';
      },);
  }

  /**
   Whether this run's server holds this emulator and nothing else.
   
   @returns whether the list is exactly the emulator's serial
   */
  async function holdsOnlyTheEmulator(): Promise<boolean> {
    /**
     The serials the server holds right now.
     */
    const serials = await listedSerials();
    return (serials.length === 1) && (serials[0] === serial);
  }

  /**
   Starts this run's own adb server with the emulator as the one device it may own, then waits until the server lists
   it.

   `--one-device` is the skill's rule EM1: a server started without it owns every USB device on the machine, and a round
   of 2026-12-03 took the owner's Pixel 6 away from every other server that way. The emulator is not a USB device, so
   it still connects. The list is waited for rather than read once, because the emulator opens its adb port a moment
   after the unit starts.

   @throws CheckFailureError when the server refuses to start, or never lists exactly this emulator
   */
  async function startPrivateServer(): Promise<void> {
    /**
     Whether the server was started.
     */
    const serverStarted = await adbRun({
      target: adb,
      args: [
        '--one-device',
        serial,
        'start-server',
      ],
      timeoutMs: 60_000,
    },);
    if (serverStarted.status !== 0)
      throw new CheckFailureError(`adb --one-device ${serial} start-server failed: ${serverStarted.stderr}`,);
    /**
     Whether the server came to hold exactly this emulator inside the bound.
     */
    const holding = await pollUntilDeadline({
      timeoutMs: BOOT_TIMEOUT_MS,
      intervalMs: BOOT_POLL_MS,
      check: holdsOnlyTheEmulator,
    },);
    if (holding)
      return;
    throw new CheckFailureError(
      `the private adb server lists ${(await listedSerials()).join(', ',) || 'no device'}, and this run may drive `
        + `only ${serial}`,
    );
  }

  /**
   One look at the guest's boot flag.
   
   @returns whether the guest finished booting
   */
  async function booted(): Promise<boolean> {
    /**
     What the guest answered, which fails while the device is still offline.
     */
    const answer = await adbRun({
      target: adb,
      args: [
        'shell',
        'getprop',
        'sys.boot_completed',
      ],
      timeoutMs: ADB_TIMEOUT_MS,
    },);
    return answer.stdout
      .trim() === '1';
  }

  /**
   Ends this emulator the way the emulator skill records.
   */
  async function dispose(): Promise<void> {
    await stopUnit({
      adb,
      unitName,
    },);
  }

  try {
    await startPrivateServer();
    /**
     Whether the guest finished booting inside the bound.
     */
    const ready = await pollUntilDeadline({
      timeoutMs: BOOT_TIMEOUT_MS,
      intervalMs: BOOT_POLL_MS,
      check: booted,
    },);
    if (!ready)
      throw new CheckFailureError(`${unitName} did not finish booting within ${String(BOOT_TIMEOUT_MS,)} ms`,);
  }
  catch (error: unknown) {
    rl.error(`the launch of ${unitName} failed; ending its unit`,);
    try {
      await dispose();
    }
    catch (stopFailure: unknown) {
      rl.error(`the failed launch left ${unitName} behind: ${String(stopFailure,)}`,);
    }
    throw error;
  }
  rl.info(`${unitName} finished booting`,);
  return {
    adb,
    device,
    stop: dispose,
    unitName,
    [Symbol.asyncDispose]: dispose,
  };
}

/**
 Ends one emulator the way the emulator skill records: `sync`, an eight-second wait, `sync`, then `adb emu kill`, and
 then waits until the unit has gone.

 @param adb - the target that reaches the emulator

 @param unitName - the unit that started it

 @throws CheckFailureError when the unit is still active after the bound

 @example
 ```ts
 await stopUnit({ adb, unitName: 'readme-gallery-fold-emulator-1234', },);
 ```
 */
export async function stopUnit(
  {
    adb,
    unitName,
  }: {
    readonly adb: AdbTarget;
    readonly unitName: string;
  },
): Promise<void> {
  /**
   Tagged logger naming the shutdown.
   */
  const rl = tagged({
    tag: stopUnit.name,
    l: logger,
  },);
  /**
   The first flush, which the emulator skill requires before the kill so nothing the guest wrote is lost.
   */
  await adbRun({
    target: adb,
    args: [
      'shell',
      'sync',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  await wait(SHUTDOWN_SYNC_WAIT_MS,);
  await adbRun({
    target: adb,
    args: [
      'shell',
      'sync',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  /**
   What the console answered the kill.
   */
  const killed = await adbRun({
    target: adb,
    args: [
      'emu',
      'kill',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  if (killed.status !== 0)
    rl.warn(`adb emu kill exited ${String(killed.status,)}: ${killed.stdout}${killed.stderr}`,);

  /**
   One look at whether the unit is still running.
   
   @returns whether the unit has gone
   */
  async function gone(): Promise<boolean> {
    /**
     What `systemctl` printed about the unit.
     */
    const state = await runCommand({
      command: 'systemctl',
      args: [
        '--user',
        '--no-ask-password',
        'is-active',
        unitName,
      ],
      timeoutMs: 20_000,
    },);
    return state.stdout
      .trim()
      !== 'active';
  }
  /**
   Whether the unit left inside the bound.
   */
  const stopped = await pollUntilDeadline({
    timeoutMs: STOP_TIMEOUT_MS,
    intervalMs: STOP_POLL_MS,
    check: gone,
  },);
  /**
   What the private adb server is left as: stopped, so the next capture starts its own.
   */
  await adbRun({
    target: adb,
    args: ['kill-server',],
    timeoutMs: 20_000,
  },);
  if (stopped) {
    rl.info(`${unitName} is gone`,);
    return;
  }
  /**
   What the fallback stop printed, which the emulator skill allows only for this run's own unit.
   */
  const forced = await runCommand({
    command: 'systemctl',
    args: [
      '--user',
      '--no-ask-password',
      'stop',
      unitName,
    ],
    timeoutMs: 60_000,
  },);
  if (forced.status !== 0)
    throw new CheckFailureError(
      `${unitName} is still active after ${String(STOP_TIMEOUT_MS,)} ms and could not be stopped: ${forced.stderr}`,
    );
  rl.warn(`${unitName} ignored adb emu kill, so the run stopped its own unit with systemctl --user stop`,);
  /**
   Whether the unit went after the fallback stop.
   */
  const goneAfterStop = await pollUntilDeadline({
    timeoutMs: STOP_TIMEOUT_MS,
    intervalMs: STOP_POLL_MS,
    check: gone,
  },);
  if (!goneAfterStop)
    throw new CheckFailureError(`${unitName} is still active after systemctl --user stop`,);
}
