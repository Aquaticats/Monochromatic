// tracing setup for inspect-watch-limit.
import { join } from 'node:path';
import {
  readFile,
  realpath
} from 'node:fs/promises';
import { setTimeout as wait } from 'node:timers/promises';
import { straceLineMilliseconds } from './strace-timestamp.ts';
import {
  spawn,
  type ChildProcess
} from 'node:child_process';
import { once } from 'node:events';
import {
  artifact,
  VALUE_1_500,
  VALUE_3
} from './inspect-watch-limit.setup.ts';
import {
  key,
  own
} from './inspect-watch-limit.session-helpers.ts';

/**
 Start recording inotify watch calls and the starting log line count.

 @param pid - The application process to attach to.

 @returns The tracer handle, trace path, observed timestamps and starting line count.

 @internal
 */
export async function startTracing({ pid }: { readonly pid: string }): Promise<{
  readonly tracePath: string;
  readonly tracer: ChildProcess;
  readonly traced: Promise<unknown>;
  readonly observedFrom: number;
  readonly startLines: number
}> {
  /**
   The trace path value.
   */
  const tracePath = join(
    artifact,
    'strace.txt'
  );
/**
   Every thread of the IDE, so the watch thread's calls are seen; only the watch calls are recorded.
   */
  const tracer = spawn(
    'strace',
    [
      '--follow-forks',
      '--trace=inotify_add_watch',
      `--output=${  tracePath}`,
      `--attach=${  pid}`
    ],
    { stdio: 'ignore' }
  );
  /**
   The traced value.
   */
  const traced = once(
    tracer,
    'exit'
  );
  /**
   The observed from value.
   */
  const observedFrom = Date.now();
  /**
   The start lines value.
   */
  const startLines = (await own())
    .length;
  return {
    tracePath,
    tracer,
    traced,
    observedFrom,
    startLines
  };
}

/**
 The folder path the IDE logs for the last watched folder.

 @param project - The project root.
 
 @param folders - The number of watched folders.

 @returns The canonical path of the folder just below the watch limit.

 @internal
 */
export async function unwatchedFolder({
  project,
  folders
}: {
  readonly project: string;
  readonly folders: number
}): Promise<string> {
  return join(
    (await realpath(project)),
    `folder-${
      String(folders - 1)
        .padStart(
          VALUE_3,
          '0'
        )}`
  );
}

/**
 Scroll with Home and record the watch calls around the key.

 @param pid - The attached application process.
 
 @param socketPath - The compositor control socket.

 @returns The scroll timestamp and millisecond timestamps of the watch calls.

 @internal
 */
export async function traceScroll({
  pid,
  socketPath
}: {
  readonly pid: string;
  readonly socketPath: string
}): Promise<{
  readonly scrolledAt: number;
  readonly scrollCalls: number[]
}> {
  /**
   The scroll trace file.
   */
  const scrollTrace = join(
    artifact,
    'strace-scroll.txt'
  );
  /**
   The scroll tracer.
   */
  const scrollTracer = spawn(
    'strace',
    [
      '--follow-forks',
      '--timestamps=format:unix,precision=ms',
      '--trace=inotify_add_watch',
      `--output=${  scrollTrace}`,
      `--attach=${  pid}`
    ],
    { stdio: 'ignore' }
  );
  /**
   The scroll tracer exit.
   */
  const scrollTraced = once(
    scrollTracer,
    'exit'
  );
  await wait(VALUE_1_500);
  /**
   The scroll time.
   */
  const scrolledAt = Date.now();
  await key({
    socketPath,
    name: 'home'
  });
  await wait(VALUE_1_500);
  scrollTracer.kill('SIGINT');
  await scrollTraced;
  /**
   The scroll watch calls.
   */
  const scrollCalls = (await readFile(
    scrollTrace,
    'utf8'
  ))
    .split('\n')
    .filter(function filterLine(line) { return line.includes('inotify_add_watch('); })
    .map(function mapLine(line) { return straceLineMilliseconds(line); });
  return {
    scrolledAt,
    scrollCalls
  };
}
