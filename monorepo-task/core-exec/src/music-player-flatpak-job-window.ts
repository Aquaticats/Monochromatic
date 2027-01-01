/**
 Opening the window of the installed Flatpak on a compositor without a screen (`weston`'s headless backend, software
 rendering), and reading from the player's log that it came up.

 What this shows: the sandboxed program connects to Wayland, builds its window, finds the Music folder through the
 permissions it was installed with and lists what is in it, without a panic. It shows nothing about sound (the runner has
 no sound server), a graphics card, the desktop's portals or a real desktop.

 @module
 */

import {
  copyFile,
  mkdir,
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout, } from 'node:timers/promises';

import {
  failWith,
  pathFacts,
  runProgram,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  startInBackground,
  waitFor,
} from './music-player-flatpak-job-background.ts';
import { APP_FOLDER, } from './music-player-flatpak-job-manifest.ts';
import { FLATPAK_APPLICATION_ID, } from './music-player-release-platforms.ts';

/**
 Name of the compositor's Wayland socket.
 */
const SOCKET = 'music-player-start';

/**
 The player's log line once it has put its list of tracks on screen.
 */
const PROJECTED = 'queue projected';

/**
 Start of the log line that says how many tracks the list holds.
 */
const APPLIED = 'queue applied; the library rows are projected next names=';

/**
 Folder of the invented tracks the player is shown, which it finds as the person's Music folder.
 */
const FIXTURES: string = `${APP_FOLDER}/fixture`;

/**
 How long each wait may take, in milliseconds. The app installed and started in seconds where it was tried; the bound
 is far above that so that only a program that will never answer reaches it.
 */
const DEADLINE_MILLISECONDS = 120_000;

/**
 How long the window stays up after its list is shown before it is read and ended, in milliseconds: long enough for a
 panic that follows the first screen, as a missing library loaded late would give.
 */
const SETTLE_MILLISECONDS = 3_000;

/**
 The environment variable a test sets to shorten the waits.
 */
const DEADLINE_VARIABLE = 'FLATPAK_START_DEADLINE_MILLISECONDS';

/**
 Copies the invented tracks into a folder.

 @param music - Folder the player reads as the person's Music folder

 @returns how many tracks it holds

 @example
 ```ts
 const tracks = await fillMusicFolder('/tmp/home/Music',);
 ```
 */
async function fillMusicFolder(music: string,): Promise<number> {
  await mkdir(
    music,
    { recursive: true, },
  );
  /**
   The invented tracks.
   */
  const names = await readdir(FIXTURES,);
  await Promise.all(names.map(async function copyOne(name: string,): Promise<void> {
    await copyFile(
      join(
        FIXTURES,
        name,
      ),
      join(
        music,
        name,
      ),
    );
  },),);
  return names.length;
}

/**
 The deadline of each wait.

 @returns the milliseconds, the test's own when it set them

 @example
 ```ts
 const deadline = deadlineOf();
 ```
 */
function deadlineOf(): number {
  /**
   What the environment asks for.
   */
  const asked = Number(process.env[DEADLINE_VARIABLE] ?? '',);
  return (Number.isSafeInteger(asked,) && (asked > 0)) ? asked : DEADLINE_MILLISECONDS;
}

/**
 Opens the window of the installed Flatpak on a headless compositor and checks what the player's log says of it, then
 keeps a picture of the screen.

 @param home - The throwaway home folder of the installation, whose `Music` folder is filled

 @param runtime - The throwaway `XDG_RUNTIME_DIR`, where the compositor's socket is made

 @param out - Folder the logs and the picture are kept in

 @param env - Environment of the throwaway installation

 @throws {@link StepExitError} With status 1 when the compositor or the player does not come up, the list is not the
 folder's, the player panicked, or no picture was taken

 @example
 ```ts
 await startWindow({ home, runtime, out, env, },);
 ```
 */
export async function startWindow(
  {
    home,
    runtime,
    out,
    env,
  }: {
    readonly home: string;
    readonly runtime: string;
    readonly out: string;
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<void> {
  /**
   The bound of each wait.
   */
  const deadline = deadlineOf();
  /**
   Where the compositor writes.
   */
  const westonLog = join(
    out,
    'weston.log',
  );
  /**
   Where the player writes.
   */
  const playerLog = join(
    out,
    'music-player.log',
  );
  /**
   How many tracks the Music folder holds.
   */
  const tracks = await fillMusicFolder(join(
    home,
    'Music',
  ),);
  /**
   The compositor; `--debug` lets a client take a picture of its screen.
   */
  await using weston = await startInBackground({
    command: [
      'weston',
      '--backend=headless',
      '--renderer=pixman',
      `--socket=${SOCKET}`,
      '--idle-time=0',
      '--width=1280',
      '--height=720',
      '--debug',
    ],
    env,
    log: westonLog,
  },);
  /**
   Whether the compositor's socket appeared.
   */
  const listening = await waitFor({
    holds: async function socketThere() {
      return (await pathFacts(join(
        runtime,
        SOCKET,
      ),)).exists;
    },
    ended: weston.hasEnded,
    deadline,
  },);
  if (!listening) {
    say(await readFile(
      westonLog,
      'utf8',
    ),);
    failWith({
      message: '::error::The headless compositor made no Wayland socket; its log is above.',
      status: 1,
    },);
  }
  await openAndRead({
    playerLog,
    tracks,
    deadline,
    out,
    env: {
      ...env,
      WAYLAND_DISPLAY: SOCKET,
    },
  },);
}

/**
 Starts the installed player on the compositor, waits for its list, checks its log and takes the picture.

 @param playerLog - File that receives the player's output

 @param tracks - How many tracks its Music folder holds

 @param deadline - Bound of the wait

 @param out - Folder the picture is kept in

 @param env - Environment of the throwaway installation, naming the compositor's socket

 @throws {@link StepExitError} With status 1 when a check fails

 @example
 ```ts
 await openAndRead({ playerLog, tracks: 17, deadline: 1000, out, env, },);
 ```
 */
async function openAndRead(
  {
    playerLog,
    tracks,
    deadline,
    out,
    env,
  }: {
    readonly playerLog: string;
    readonly tracks: number;
    readonly deadline: number;
    readonly out: string;
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<void> {
  /**
   The player, on a session bus of its own, as a desktop gives it one. `NO_COLOR` keeps escape codes out of its log.
   */
  await using player = await startInBackground({
    command: [
      'dbus-run-session',
      '--',
      'flatpak',
      'run',
      '--user',
      '--env=NO_COLOR=1',
      FLATPAK_APPLICATION_ID,
    ],
    env,
    log: playerLog,
  },);
  // Ended before the program above it: Flatpak's sandbox first, then the session bus that started it.
  /**
   The sandbox of the running player, which `flatpak kill` ends.
   */
  await using _sandbox = {
    [Symbol.asyncDispose]: async function killSandbox(): Promise<void> {
      await runProgram({
        file: 'flatpak',
        args: [
          'kill',
          FLATPAK_APPLICATION_ID,
        ],
        cwd: process.cwd(),
        env,
      },);
    },
  };
  /**
   Whether the list came on screen.
   */
  const shown = await waitFor({
    holds: async function projected() {
      return (await readFile(
        playerLog,
        'utf8',
      )).includes(PROJECTED,);
    },
    ended: player.hasEnded,
    deadline,
  },);
  if (shown)
    await setTimeout(Math.min(
      SETTLE_MILLISECONDS,
      deadline,
    ),);
  /**
   Everything the player said.
   */
  const log = await readFile(
    playerLog,
    'utf8',
  );
  say(log,);
  if (!shown) {
    failWith({
      message: `::error::The window of the installed Flatpak never showed its list: the player's log, above, has no "${PROJECTED}" line.`,
      status: 1,
    },);
  }
  if (log.includes('panicked at',) || player.hasEnded()) {
    failWith({
      message: '::error::The installed Flatpak did not stay up: it panicked or ended after it showed its list. Its log is above.',
      status: 1,
    },);
  }
  if (!log.includes(`${APPLIED}${String(tracks,)}`,)) {
    failWith({
      message: `::error::The installed Flatpak did not list the ${String(tracks,)} tracks of its Music folder; its log is above.`,
      status: 1,
    },);
  }
  await takePicture({
    out,
    env,
  },);
}

/**
 Takes a picture of the compositor's screen into the kept folder.

 @param out - Folder the picture goes into

 @param env - Environment naming the compositor's socket

 @throws {@link StepExitError} With status 1 when no picture was written

 @example
 ```ts
 await takePicture({ out, env, },);
 ```
 */
async function takePicture(
  {
    out,
    env,
  }: {
    readonly out: string;
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<void> {
  /**
   What the screenshot program left.
   */
  const taken = await runProgram({
    file: 'weston-screenshooter',
    args: [],
    cwd: out,
    env,
  },);
  if (taken.status !== 0)
    throw new StepExitError(taken.status,);
  /**
   The pictures the program wrote, which it names by the moment.
   */
  const pictures = (await readdir(out,))
    .filter(function isPicture(name: string,): boolean {
      return name.endsWith('.png',);
    },);
  if (pictures.length === 0) {
    failWith({
      message: `::error::weston-screenshooter wrote no picture into ${out}.`,
      status: 1,
    },);
  }
  await Promise.all(pictures.map(async function sayPicture(name: string,): Promise<void> {
    say(`The screen as drawn: ${name}, ${String((await stat(join(
      out,
      name,
    ),)).size,)} bytes`,);
  },),);
}
