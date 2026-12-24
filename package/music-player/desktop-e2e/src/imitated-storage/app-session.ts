/**
 One start of the release app inside the guest: the nested compositor, the app under `strace`, a recording of what
 the sound output received, and the keys and clicks a person would give.

 @packageDocumentation
 */

import { spawn, } from 'node:child_process';
import { readFileSync, } from 'node:fs';
import {
  open,
  rm,
} from 'node:fs/promises';
import { connect, } from 'node:net';

import { pause, } from './storages.ts';
import { pathExists, } from './whether-path-exists.ts';

/**
 Samples the recording takes in one second, and bytes of one two-channel 16-bit frame.
 */
const FRAMES_PER_SECOND = 48_000;

/**
 Bytes of one frame.
 */
const FRAME_BYTES = 4;

/**
 Stretch of sound judged as one: sounding or silent.
 */
export const BLOCK_MS = 10;

/**
 Loudest sample that still counts as silence.
 */
const SILENCE_PEAK = 50;

/**
 How often the log is read while waiting.
 */
const LOG_POLL_MS = 3;

/**
 How long a quit may take before the run gives up on it.
 */
const QUIT_BOUND_MS = 120_000;

/**
 How often the compositor is asked whether a window is left.
 */
const WINDOW_POLL_MS = 20;

/**
 Control socket of the compositor.
 */
const SOCKET = '/run/mp/c.sock';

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
   When sound was first recorded after a moment, or 0.
   */
  readonly soundSince: (moment: number,) => number;
  /**
   Silences between sounding blocks after a moment, as [start, length] in milliseconds of the wall clock.
   */
  readonly gaps: (
    from: number,
    to: number,
  ) => (readonly [
    start: number,
    length: number
  ])[];
  /**
   Presses Ctrl+Q and gives how long the window and the process took to go.
   */
  readonly quit: () => Promise<Quit>;
  /**
   How many blocks were recorded between two moments, and how many of them sounded: tells a silent output from a
   recording that received nothing.
   */
  readonly recorded: (
    from: number,
    to: number,
  ) => {
    blocks: number;
    sounding: number
  };
};

/**
 Sends one line to the compositor and gives its answer.
 */
async function askCompositor(command: string,): Promise<string> {
  return await new Promise<string>(function exchange(
    resolve,
    reject,
  ): void {
    /**
     One connection for one command.
     */
    const socket = connect(SOCKET,);
    socket.once(
      'error',
      reject,
    );
    socket.once(
      'data',
      function answered(answer: Buffer,): void {
        socket.end();
        resolve(answer.toString('utf8',),);
      },
    );
    socket.write(`${command}\n`,);
  },);
}

/**
 Sends one line to the compositor.
 */
async function sendLine(command: string,): Promise<void> {
  await askCompositor(command,);
}

/**
 Waits until no window is on the screen any more, and gives the time since a moment in milliseconds, or -1 when one
 stayed. A process that a silent drive holds can outlive its window.
 */
async function msUntilNoWindow(from: number,): Promise<number> {
  while ((Date.now() - from) < QUIT_BOUND_MS) {
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- polling the compositor
      if (!(await askCompositor('windows',)).includes('index=',))
        return Date.now() - from;
    }
    catch (error: unknown) {
      // The compositor leaves with the app; the guest has no logger package.
      process.stderr
        .write(`the compositor left with its last window: ${String(error,)}\n`,);
      return Date.now() - from;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- polling the compositor
    await pause(WINDOW_POLL_MS,);
  }
  return -1;
}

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
   Each recorded block: when it was recorded and whether it sounded.
   */
  const blocks: {
    readonly at: number;
    readonly sounds: boolean
  }[] = [];
  /**
   Bytes not yet judged.
   */
  const recording = { held: Buffer.alloc(0,), };
  /**
   Recorder of the null sink's monitor.
   */
  const recorder = spawn(
    'parec',
    [
      '-d',
      'mpsink.monitor',
      '--raw',
      '--format=s16le',
      '--rate=48000',
      '--channels=2',
      '--latency-msec=20',
    ],
    { stdio: [
      'ignore',
      'pipe',
      'inherit',
    ], },
  );
  /**
   Bytes of one judged block.
   */
  const blockBytes = (FRAMES_PER_SECOND * FRAME_BYTES
    * BLOCK_MS) / 1_000;
  recorder.stdout
    .on(
    'data',
    function judge(chunk: Buffer,): void {
    /**
     When this chunk arrived, from which each of its blocks is dated backwards.
     */
      const arrived = Date.now();
      recording.held = Buffer.concat([
        recording.held,
        chunk,
      ],);
      while (recording.held
        .length
        >= blockBytes) {
      /**
       The block's samples.
       */
        const block = recording.held
          .subarray(
          0,
          blockBytes,
          );
      /**
       Whether any sample of the block is loud.
       */
        const sounds = block.some(function loud(
          _byte,
          at,
        ): boolean {
          return ((at % 2) === 0) && (Math.abs(block.readInt16LE(at,),) > SILENCE_PEAK);
        },);
        recording.held = recording.held
          .subarray(blockBytes,);
        blocks.push({
          at: arrived - ((recording.held
            .length
            / blockBytes)
            * BLOCK_MS),
          sounds,
        },);
      }
    },
    );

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
  const left = new Promise<void>(function watch(resolve,): void {
    compositor.once(
      'exit',
      function exited(): void {
        resolve();
      },
    );
  },);
  // The compositor holds its own copy of the file from here on.
  await out.close();

  /**
   The log so far, without color codes.
   */
  function log(): string[] {
    // Read while holding the event loop: a wait for a line ends with the read that found it, and reading in pieces
    // between other events would end it later. See doc/synchronous-calls-in-the-imitated-storage-bench.md.
    // oxlint-disable-next-line no-restricted-syntax/no-regex, no-restricted-syntax/no-sync -- the color codes of the app's logger; the read is part of the wait that is measured
    return readFileSync(
      logPath,
      'utf8',
    )
      .replaceAll(
      /\u001B\[[0-9;]*m/g,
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
    recorded: function recorded(
      from,
      to,
    ): {
      blocks: number;
      sounding: number
    } {
      /**
       Blocks of the stretch.
       */
      const within = blocks.filter(function inside(block,): boolean {
        return (block.at >= from) && (block.at <= to);
      },);
      return {
        blocks: within.length,
        sounding: within.filter(function loud(block,): boolean {
          return block.sounds;
        },)
          .length,
      };
    },
    soundSince: function soundSince(moment,): number {
      return blocks.find(function sounding(block,): boolean {
        return block.sounds && (block.at >= moment);
      },)
        ?.at
        ?? 0;
    },
    gaps: function gaps(
      from,
      to,
    ): (readonly [
      start: number,
      length: number
    ])[] {
      /**
       Silences found.
       */
      const found: (readonly [
        start: number,
        length: number
      ])[] = [];
      /**
       Blocks of the running silence, and whether sound was heard yet.
       */
      const silence = {
        silent: 0,
        start: 0,
        heard: false,
      };
      for (const block of blocks) {
        if ((block.at < from) || (block.at > to))
          continue;
        if (block.sounds) {
          if (silence.silent > 0)
            found.push([
              silence.start,
              silence.silent * BLOCK_MS,
            ],);
          silence.silent = 0;
          silence.heard = true;
        }
        else if (silence.heard) {
          if (silence.silent === 0)
            silence.start = block.at;
          silence.silent += 1;
        }
      }
      if (silence.silent > 0)
        found.push([
          silence.start,
          silence.silent * BLOCK_MS,
        ],);
      return found;
    },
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
       Which came first.
       */
      const ended = await Promise.race([
        left.then(function clean(): boolean {
          return true;
        },),
        pause(QUIT_BOUND_MS,)
          .then(function late(): boolean {
            return false;
          },),
      ],);
      /**
       When the process had left, or that it did not.
       */
      const leftMs = ended ? Date.now() - from : -1;
      recorder.kill('SIGKILL',);
      if (!ended)
        compositor.kill('SIGKILL',);
      return {
        windowGoneMs: await gone,
        leftMs,
      };
    },
  };
}
