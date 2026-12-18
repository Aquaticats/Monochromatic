// tracing setup for inspect-watch-limit.
import { join } from 'node:path';
import { spawn, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { artifact } from './inspect-watch-limit.setup.ts';
import { own } from './inspect-watch-limit.session-helpers.ts';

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
