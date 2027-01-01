/**
 One start of the release app inside the guest: the nested compositor, the app under `strace`, a recording of what
 the sound output received, and the keys and clicks a person would give.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFileSync, } from 'node:fs';
import {
  open,
  rm,
} from 'node:fs/promises';
import { setTimeout as pause, } from 'node:timers/promises';

import {
  pathExists,
} from '@monochromatic-dev/imitated-storage-core/ts';

import {
  msUntilNoWindow,
  QUIT_BOUND_MS,
  sendLine,
  SOCKET,
} from './compositor-socket.ts';
import {
  type Recording,
  startRecording,
} from './recording.ts';

/**
 How often the log is read while waiting.
 */
const LOG_POLL_MS = 3;

/**
 The color codes of the app's logger.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex, eslint/no-control-regex -- a fixed grammar with one repeated class, so one linear pass over the app's log
const COLOR_CODES = /\u001B\[[0-9;]*m/gv;

/**
 How a quit went: when the window was gone, which is what a person sees, and when the process had left. Each is -1 when
 it did not happen in time.
 */
export type Quit = {
  readonly windowGoneMs: number;
  readonly leftMs: number;
};

/**
 A running app.
 */
export type App = {
  readonly startedAt: number;
  readonly log: () => string[];
  /**
   Waits for a log line that matches, after the given count of lines; gives the wait in milliseconds, or -1.
   */
  readonly waitFor: (
    matches: (line: string,) => boolean,
    after: number,
    boundMs: number,
  ) => Promise<number>;
  readonly send: (command: string,) => Promise<void>;
  /**
   Presses Ctrl+Q and gives how long the window and the process took to go.
   */
  readonly quit: () => Promise<Quit>;
} & Pick<Recording, 'gaps' | 'recorded' | 'soundSince'>;

/**
 Starts the app.

 @param music - folder the app opens
 
 @param home - folder holding the app's own configuration, cache and state
 
 @param tracePath - where `strace` writes
 
 @returns the running app
 
 @throws Error when the compositor's socket never appears

 @example
 ```ts
 const app = await startApp({ music: '/mnt/d/music', home: '/mnt/d/home', tracePath: '/var/tmp/trace', },);
 ```


 */
export async function startApp(
  {
    music,
    home,
    tracePath,
  }: {
    readonly music: string;
    readonly home: string;
    readonly tracePath: string
  },
): Promise<App> {
  await rm(
    SOCKET,
    { force: true, },
  );
  /**
   File the compositor and the app write to.
   */
  const logPath = `${tracePath}.log`;
  /**
   The same file, opened.
   */
  const out = await open(
    logPath,
    'w',
  );
  /**
   What the sound output received.
   */
  const recording = startRecording();
  /**
   When the app was started.
   */
  const startedAt = Date.now();
  /**
   The compositor, which ends when the app does.
   */
  const compositor = spawn(
    '/opt/mp/compositor',
    [
      '--headless',
      '--gpu',
      'software',
      '--socket',
      SOCKET,
      '--size',
      '1200x800',
      '--color-scheme',
      'dark',
      '--accent-color',
      '3584e4',
      '--',
      'strace',
      '-f',
      '--seccomp-bpf',
      '-tt',
      '-T',
      '-y',
      '-Y',
      '-s',
      '0',
      '-o',
      tracePath,
      '-e',
      'trace=openat,statx,newfstatat,getdents64,read,write,pread64,fsync,fdatasync,rename,renameat2,unlink',
      '/opt/mp/app',
      music,
    ],
    {
      stdio: [
        'ignore',
        out.fd,
        out.fd,
      ],
      env: {
        ...process.env,
        XDG_CONFIG_HOME: `${home}/config`,
        XDG_CACHE_HOME: `${home}/cache`,
        XDG_DATA_HOME: `${home}/data`,
        XDG_STATE_HOME: `${home}/state`,
        PIPEWIRE_NODE: 'mpsink',
        RUST_LOG: 'info,music_player=debug',
      },
    },
  );
  /**
   Settles when the compositor left.
   */
  const left = once(
    compositor,
    'exit',
  );
  // The compositor holds its own copy of the file from here on.
  await out.close();

  /**
   The log so far, without color codes.

   @returns its lines, oldest first
   */
  function log(): string[] {
    // Read while holding the event loop: a wait for a line ends with the read that found it, and reading in pieces
    // between other events would end it later. See doc/synchronous-calls-in-the-imitated-storage-bench.md.
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- the read is part of the wait that is measured
    return readFileSync(
      logPath,
      'utf8',
    )
      .replaceAll(
      COLOR_CODES,
      '',
      )
      .split('\n',);
  }

  // oxlint-disable-next-line eslint/no-await-in-loop -- polling for the socket
  while (!(await pathExists(SOCKET,))) {
    if ((Date.now() - startedAt) > QUIT_BOUND_MS)
      throw new Error(`the compositor's socket never appeared; see ${logPath}`,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- polling for the socket
    await pause(LOG_POLL_MS,);
  }

  return {
    startedAt,
    log,
    waitFor: async function waitFor(
      matches,
      after,
      boundMs,
    ): Promise<number> {
      /**
       Start of the wait.
       */
      const from = Date.now();
      while ((Date.now() - from) < boundMs) {
        if (log()
          .slice(after,)
          .some(function found(line,): boolean {
            return matches(line,);
          },))
          return Date.now() - from;
        // oxlint-disable-next-line eslint/no-await-in-loop -- polling the log
        await pause(LOG_POLL_MS,);
      }
      return -1;
    },
    send: sendLine,
    recorded: recording.recorded,
    soundSince: recording.soundSince,
    gaps: recording.gaps,
    quit: async function quit(): Promise<Quit> {
      /**
       When the keys were given.
       */
      const from = Date.now();
      for (const command of [
        'key ctrl press',
        'key q tap',
        'key ctrl release',
      ]) {
        // The app may be gone before the last key is given; that the key was refused changes nothing.
        // oxlint-disable-next-line eslint/no-await-in-loop -- keys in order
        await Promise.allSettled([sendLine(command,),],);
      }
      /**
       When the window went, asked while the process is waited for.
       */
      const gone = msUntilNoWindow(from,);
      /**
       Which came first. The bound's timer stays when the process leaves first, as the guest ends by itself.
       */
      const ended = await Promise.race([
        left.then(function clean(): boolean {
          return true;
        },),
        pause(
          QUIT_BOUND_MS,
          false,
        ),
      ],);
      /**
       When the process had left, or that it did not.
       */
      const leftMs = ended ? Date.now() - from : -1;
      recording.stop();
      if (!ended)
        compositor.kill('SIGKILL',);
      return {
        windowGoneMs: await gone,
        leftMs,
      };
    },
  };
}
