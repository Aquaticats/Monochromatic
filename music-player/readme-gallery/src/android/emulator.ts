/**
 Starting and stopping an emulator the Android capture drives: a headful emulator on the host GPU as its own systemd
 user unit, from the private AVD copy `./avd.ts` prepared, on the pair of ports the operating system said was free.

 The rules the launch follows are the project's own (`.agents/skills/android-emulator/SKILL.md`): an emulator runs
 headful on the host GPU as its own systemd user unit, never under `-no-window`, `xvfb-run` or a container; and it is
 shut down gracefully with `sync`, an eight-second wait, `sync` and `adb emu kill`.

 @example
 ```ts
 

 await using emulator = await startEmulator({ avd: 'phone-360', request },);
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
  BOOT_POLL_MS,
  BOOT_TIMEOUT_MS,
  STOP_TIMEOUT_MS
} from './avd.ts';
import {
  type AdbTarget,
  adbPath,
  adbRun,
  adbShell,
  ADB_TIMEOUT_MS,
} from './driver.ts';
import type {
  Emulator,
  EmulatorRequest,
} from './emulator-types.ts';
import { stopUnit, } from './emulator-stop.ts';
import type {
  AndroidAvd,
  AndroidDevice,
} from './setups.ts';

/**
 Starts one emulator as its own systemd user unit, from the private AVD copy, and waits until the guest has booted.

 The unit's name carries this process's number, so two captures on this machine never collide; its memory is capped at
 the bound the emulator skill records, and its ports are the pair the operating system said was free.

 @param avd - which private AVD to start

 @param request - where its scratch and its log live

 @returns the running emulator, with the adb target that reaches it

 @throws CheckFailureError when the display environment is unset, the AVD cannot be prepared, the unit cannot start, the
 device never appears, or the guest never finishes booting

 @example
 ```ts
 await using emulator = await startEmulator({ avd: 'fold', request, },);
 ```
 */
export async function startEmulator(
  {
    avd,
    request,
  }: {
    readonly avd: AndroidAvd;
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
   The device the AVD emulates: the Fold's copy is the Fold, and both phone AVDs are the phone.
   */
  const device: AndroidDevice = avd === 'fold' ? 'fold' : 'phone';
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
    `home-${avd}`,
  );
  await mkdir(
    home,
    { recursive: true, },
  );
  /**
   The AVD to start.
   */
  const avdName = await prepareAvd({
    avd,
    avdHome,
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
   The private crash-report database, which every launch is given.

   The emulator keeps its reports in `/tmp/android-user/emu-crash-<version>.db` whatever `HOME` says, and a report left
   there makes the next launch stop and ask the desktop for consent before it opens its console port: four launches of
   2026-12-03 hung that way, each burning its whole boot bound
   (`doc/troubleshooting/android-emulator-crash-consent-dialog-blocks-a-launch.md`). Pointing the database at a folder
   this run owns keeps the machine's evidence where it is and never prompts; measured on 2026-12-03, the same AVD copy
   booted in 45 seconds with this set where two launches without it had hung.
   */
  const crashDatabase = join(
    request.androidRoot,
    'crash-db',
  );
  await mkdir(
    crashDatabase,
    { recursive: true, },
  );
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
   The adb target that reaches this emulator and no other: the private server port, and the private `HOME` its console
   token lives in.
   */
  const adb: AdbTarget = {
    adbPath: adbPath(),
    home,
    serial,
    serverPort,
  };
  /**
   Restrict the private server before the emulator can start one that claims an attached phone.
   */
  const serverStarted = await adbRun({
    target: adb,
    args: [
      '--one-device',
      serial,
      'start-server',
    ],
    timeoutMs: ADB_TIMEOUT_MS,
  },);
  if (serverStarted.status !== 0)
    throw new CheckFailureError(`adb --one-device ${serial} start-server failed: ${serverStarted.stderr}`,);

  /**
   Launch the host GPU emulator only after the private server has claimed its port.
   */
  async function launch(): Promise<void> {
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
        '--property=CPUQuota=400%',
        '--property=TasksMax=1024',
        '--property=RuntimeMaxSec=1800',
        '--expand-environment=no',
        `--setenv=DISPLAY=${display ?? ''}`,
        `--setenv=XAUTHORITY=${process.env
          .XAUTHORITY
          ?? ''}`,
        `--setenv=WAYLAND_DISPLAY=${waylandDisplay ?? ''}`,
        `--setenv=XDG_RUNTIME_DIR=${process.env
          .XDG_RUNTIME_DIR
          ?? ''}`,
        `--setenv=DBUS_SESSION_BUS_ADDRESS=${process.env
          .DBUS_SESSION_BUS_ADDRESS
          ?? ''}`,
        `--setenv=HOME=${home}`,
        `--setenv=ANDROID_USER_HOME=${join(
          home,
          '.android',
        )}`,
        `--setenv=ANDROID_AVD_HOME=${avdHome}`,
        `--setenv=ANDROID_ADB_SERVER_PORT=${String(serverPort,)}`,
        `--setenv=ANDROID_EMU_CRASH_REPORTING_DATABASE=${crashDatabase}`,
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

    rl.info(`${unitName} started: ${avdName} on ports ${String(consolePort,)},${String(consolePort + 1,)}`,);
  }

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
   Wait for the private server to list only the emulator. The guest opens its adb port after the unit starts.
   */
  async function waitForEmulator(): Promise<void> {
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
      .trim()
      === '1';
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
    await launch();
  }
  catch (error: unknown) {
    await adbRun({
      target: adb,
      args: ['kill-server',],
      timeoutMs: ADB_TIMEOUT_MS,
    },);
    throw error;
  }

  try {
    await waitForEmulator();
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
