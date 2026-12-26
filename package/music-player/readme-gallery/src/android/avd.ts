/**
 The AVDs the Android capture drives and the ports it gives their emulators: a private copy-on-write copy of the owned
 Pixel 9 Pro Fold AVD, a 360 dp phone AVD made from the installed system image, and the free ports each launch needs.

 The rules the launcher follows are the project's own (`.agents/skills/android-emulator/SKILL.md`): an emulator drives a
 private copy of the owned AVD, never the owned AVD itself.

 @example
 ```ts
 import { prepareAvd, } from './avd.ts';

 await prepareAvd({ avd: 'fold', avdHome },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { createServer, } from 'node:net';
import { once, } from 'node:events';
import { homedir, } from 'node:os';
import {
  basename,
  join,
} from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import type { AndroidAvd, } from './setups.ts';

/**
 The AVD every copy is made from: the one AVD this machine's SDK lists, named in `../README.md`
 ("The Android setups").
 */
export const OWNED_AVD_NAME = 'Pixel_9_Pro_Fold';

/**
 Attempts made to find a pair of consecutive free ports before the launch gives up.
 */
export const PORT_ATTEMPTS = 40;

/**
 The device definition the 360 dp phone is made from, which is 1080 by 1920 at 480 dpi, so 360 by 640 dp.
 */
export const PHONE_DEVICE_DEFINITION = 'Nexus 5';

/**
 The name of the private AVD copy the Fold's captures drive, which never collides with the owned AVD.
 */
export const FOLD_COPY_NAME = 'Pixel9ProFold_GalleryCaptures';

/**
 The name of the 360 dp phone AVD the captures drive.
 */
export const PHONE_AVD_NAME = 'Nexus5_GalleryCaptures';

/**
 The device definition the landscape phone is made from, which is 1080 by 2400 at 420 dpi.
 */
export const LANDSCAPE_PHONE_DEVICE_DEFINITION = 'Pixel 8';

/**
 The name of the usual-height phone AVD the landscape captures drive.
 */
export const LANDSCAPE_PHONE_AVD_NAME = 'Pixel8_GalleryCaptures';

/**
 Milliseconds one emulator's boot is given. The recorded boot of the Fold AVD took 98 seconds on this machine under
 heavy load, and a cold boot of a fresh phone AVD takes longer, so the bound is generous; it exists so a hung boot ends
 a capture rather than holding it.
 */
export const BOOT_TIMEOUT_MS = 900_000;

/**
 How often the boot wait asks the guest again.
 */
export const BOOT_POLL_MS = 5_000;

/**
 Seconds between the two `sync` calls of the graceful shutdown, which the emulator skill records as eight.
 */
export const SHUTDOWN_SYNC_WAIT_MS = 8_000;

/**
 Milliseconds the emulator unit is given to leave after `adb emu kill` before it is reported as still running.
 */
export const STOP_TIMEOUT_MS = 120_000;

/**
 How often the stop waits for the unit to go inactive.
 */
export const STOP_POLL_MS = 1_000;

/**
 The SDK that holds the emulator and the system images.

 The repository's toolchain provisions an Android SDK for building, and this machine also has the SDK Android Studio
 installs, which holds `/emulator` and `/system-images`; the AVDs on this machine name their image relative to that one.
 The toolchain's is preferred when it holds an emulator, and the machine's own is used otherwise.

 @returns the SDK root that holds an emulator binary

 @throws CheckFailureError when neither SDK holds an emulator binary

 @example
 ```ts
 await emulatorSdkRoot(); // '~/Android/Sdk'
 ```
 */
export async function emulatorSdkRoot(): Promise<string> {
  /**
   The SDKs to try, in order: the one the toolchain exports, then the one Android Studio installs under the home folder.
   */
  const candidates = [
    process.env
      .ANDROID_HOME,
    process.env
      .ANDROID_SDK_ROOT,
    join(
      homedir(),
      'Android',
      'Sdk',
    ),
  ].filter(function isNamed(candidate,): candidate is string {
    return (candidate !== undefined) && (candidate !== '');
  },);
  for (const candidate of candidates) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- three candidates at most, checked in order
    if (await pathExists(join(
      candidate,
      'emulator',
      'emulator',
    ),))
      return candidate;
  }
  throw new CheckFailureError(
    `no Android SDK with an emulator was found; looked for emulator/emulator under ${candidates.join(', ',)}`,
  );
}

/**
 The directory the AVDs of this machine live in, which is where the owned AVD is read from and never written.

 @returns the AVD home

 @example
 ```ts
 ownedAvdHome(); // '~/.android/avd'
 ```
 */
export function ownedAvdHome(): string {
  return process.env
    .ANDROID_AVD_HOME
    ?? join(
      homedir(),
      '.android',
      'avd',
    );
}

/**
 Copies one file of the owned AVD into the private copy as a copy-on-write clone where the filesystem can, so the 64 GiB
 sdcard image costs no space and no time until the guest writes to it.

 @param from - the owned AVD's file, which is never written

 @param to - the private copy's file

 @throws CheckFailureError when `cp` fails

 @example
 ```ts
 await copyAvdFile({ from: '/a/config.ini', to: '/b/config.ini', },);
 ```
 */
async function copyAvdFile(
  {
    from,
    to,
  }: {
    readonly from: string;
    readonly to: string;
  },
): Promise<void> {
  /**
   What `cp` printed and how it ended.
   */
  const copied = await runCommand({
    command: 'cp',
    args: [
      '--archive',
      '--reflink=auto',
      from,
      to,
    ],
    timeoutMs: 600_000,
  },);
  if (copied.status !== 0)
    throw new CheckFailureError(`cp could not copy ${from} to ${to}: ${copied.stderr}`,);
}

/**
 Asks the operating system for a port nothing is listening on.

 @returns a free TCP port

 @example
 ```ts
 await freePort();
 ```
 */
export async function freePort(): Promise<number> {
  /**
   A server bound to port 0, whose port the operating system picks.
   */
  const server = createServer();
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  /**
   The address the operating system gave it.
   */
  const address = server.address();
  /**
   The port, when the address is the TCP one.
   */
  const port = (address === null) || ((typeof address) === 'string') ? 0 : address.port;
  server.close();
  return port;
}

/**
 Asks the operating system for two consecutive free ports, which is what the emulator's `-ports` takes: the console and
 the adb port beside it.

 @returns the first of the two ports

 @example
 ```ts
 await freePortPair();
 ```
 */
export async function freePortPair(): Promise<number> {
  for (let attempt = 0; attempt < PORT_ATTEMPTS; attempt += 1) {
    /**
     The first port of a candidate pair.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a port pair is chosen by asking again, not by a batch
    const first = await freePort();
    /**
     Whether the port beside it is free too.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a port pair is chosen by asking again, not by a batch
    const second = await isPortFree(first + 1,);
    if (second)
      return first;
  }
  throw new CheckFailureError(`no pair of consecutive free TCP ports was found in ${String(PORT_ATTEMPTS,)} attempts`,);
}

/**
 Tells whether a port is free by binding it.

 @param port - the port to test

 @returns whether the bind succeeded

 @example
 ```ts
 await isPortFree(5813,);
 ```
 */
async function isPortFree(port: number,): Promise<boolean> {
  /**
   A server that tries to take the port.
   */
  const server = createServer();
  try {
    server.listen(
      port,
      '127.0.0.1',
    );
    await once(
      server,
      'listening',
    );
  }
  catch (bindFailure: unknown) {
    logger.debug(`${String(port,)} is taken: ${String(bindFailure,)}`,);
    return false;
  }
  server.close();
  return true;
}

/**
 The system image package the installed AVDs were made from, read from the owned AVD's own `config.ini`.

 @returns the package path `avdmanager` takes, such as `system-images;android-37.2;google_apis_playstore_ps16k;x86_64`

 @throws CheckFailureError when the owned AVD is not there or names no image

 @example
 ```ts
 await systemImagePackage();
 ```
 */
export async function systemImagePackage(): Promise<string> {
  /**
   The owned AVD's own configuration, which names its image relative to the SDK.
   */
  const configPath = join(
    ownedAvdHome(),
    `${OWNED_AVD_NAME}.avd`,
    'config.ini',
  );
  if (!await pathExists(configPath,))
    throw new CheckFailureError(`the owned AVD ${configPath} is not there, so no system image can be named`,);
  /**
   The `image.sysdir.1` row, such as `system-images/android-37.2/google_apis_playstore_ps16k/x86_64/`.
   */
  const sysdir = (await readFile(
    configPath,
    'utf8',
  ))
    .split('\n',)
    .find(function isImage(line,): boolean {
      return line.startsWith('image.sysdir.1=',);
    },)
    ?.slice('image.sysdir.1='.length,)
    .trim();
  if ((sysdir === undefined) || (sysdir === ''))
    throw new CheckFailureError(`${configPath} names no image.sysdir.1, so no system image can be named`,);
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- one trailing slash, a string no other API trims
  return sysdir
    .replace(
    /\/$/u,
    '',
    )
    .split('/',)
    .join(';',);
}

/**
 Makes the private AVD home and the AVD a profile runs, copying the owned AVD's two files when the profile is the Fold
 and creating the Nexus 5 or Pixel 8 phone AVD when it is not.

 @param avd - which private AVD profile

 @param avdHome - the private AVD home this run owns

 @returns the AVD's name, which is what `-avd` takes

 @throws CheckFailureError when the owned AVD's files are missing or `avdmanager` fails

 @example
 ```ts
 await prepareAvd({ avd: 'fold', avdHome: '/work/android/avd', },);
 ```
 */
export async function prepareAvd(
  {
    avd,
    avdHome,
  }: {
    readonly avd: AndroidAvd;
    readonly avdHome: string;
  },
): Promise<string> {
  await mkdir(
    avdHome,
    { recursive: true, },
  );
  if (avd !== 'fold') {
    /**
     The phone AVD's own name and device definition.
     */
    const own = avd === 'phone-360'
      ? {
        definition: PHONE_DEVICE_DEFINITION,
        name: PHONE_AVD_NAME,
      }
      : {
        definition: LANDSCAPE_PHONE_DEVICE_DEFINITION,
        name: LANDSCAPE_PHONE_AVD_NAME,
      };
    /**
     The phone AVD's own directory, which `avdmanager` writes.
     */
    const phoneDirectory = join(
      avdHome,
      `${own.name}.avd`,
    );
    if (!await pathExists(join(
      phoneDirectory,
      'config.ini',
    ),))
      await createPhoneAvd({
        avdHome,
        definition: own.definition,
        name: own.name,
      },);
    return own.name;
  }

  /**
   The owned AVD's directory, which is read and never written.
   */
  const ownedDirectory = join(
    ownedAvdHome(),
    `${OWNED_AVD_NAME}.avd`,
  );
  /**
   The private copy's directory.
   */
  const copyDirectory = join(
    avdHome,
    `${FOLD_COPY_NAME}.avd`,
  );
  await mkdir(
    copyDirectory,
    { recursive: true, },
  );
  await Promise.all([
    'config.ini',
    'sdcard.img',
  ].map(async function copyOne(file,) {
    /**
     The file of the owned AVD this private copy needs.
     */
    const from = join(
      ownedDirectory,
      file,
    );
    /**
     Where the private copy keeps it.
     */
    const to = join(
      copyDirectory,
      file,
    );
    expect({
      condition: await pathExists(from,),
      message: `the owned AVD holds no ${from}`,
    },);
    return copyAvdFile({
      from,
      to,
    },);
  },),);
  await writeFile(
    join(
      avdHome,
      `${FOLD_COPY_NAME}.ini`,
    ),
    [
      'avd.ini.encoding=UTF-8',
      `path=${copyDirectory}`,
      `path.rel=avd/${basename(copyDirectory,)}`,
      'target=android-37.2',
      '',
    ].join('\n',),
  );
  return FOLD_COPY_NAME;
}

/**
 Creates one phone AVD from the installed system image and its device definition.

 @param avdHome - the private AVD home

 @param definition - the `avdmanager` device definition id

 @param name - the AVD's own name

 @throws CheckFailureError when `avdmanager` fails

 @example
 ```ts
 await createPhoneAvd({ avdHome: '/work/android/avd', definition: PHONE_DEVICE_DEFINITION, name: PHONE_AVD_NAME, },);
 ```
 */
async function createPhoneAvd(
  {
    avdHome,
    definition,
    name,
  }: {
    readonly avdHome: string;
    readonly definition: string;
    readonly name: string;
  },
): Promise<void> {
  /**
   The SDK that holds the system images and `avdmanager`.
   */
  const sdk = await emulatorSdkRoot();
  /**
   The image package the owned AVD was made from, which the phone AVD is made from as well.
   */
  const imagePackage = await systemImagePackage();
  /**
   What `avdmanager` printed and how it ended.
   */
  const created = await runCommand({
    command: join(
      sdk,
      'cmdline-tools',
      'latest',
      'bin',
      'avdmanager',
    ),
    args: [
      'create',
      'avd',
      '--name',
      name,
      '--package',
      imagePackage,
      '--device',
      definition,
      '--force',
    ],
    env: {
      ANDROID_AVD_HOME: avdHome,
      ANDROID_HOME: sdk,
      ANDROID_SDK_ROOT: sdk,
    },
    timeoutMs: BOOT_TIMEOUT_MS,
  },);
  if (created.status !== 0)
    throw new CheckFailureError(
      `avdmanager could not create ${name}: ${created.stderr}${created.stdout}`,
    );
}

/**
 Starts one emulator as its own systemd user unit, from a private AVD copy, and waits until the guest has booted.

 The unit's name carries this process's number, so two captures on this machine never collide; its memory is capped at
 the rule the emulator skill records, and its ports are the pair the operating system said was free.

 @param request - where its scratch and its log live

 @param avd - which private AVD to start

 @returns the running emulator, with the adb target that reaches it

 @throws CheckFailureError when the display environment is unset, the AVD cannot be prepared, the unit cannot start, the
 device never appears, or the guest never finishes booting

 @example
 ```ts
 const emulator = await startEmulator({ avd: 'fold', request, },);
 ```
 */
