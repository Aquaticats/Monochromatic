/* oxlint-disable eslint/no-await-in-loop -- Draining and stopping one session waits on each step in order. */
// session cleanup for inspect-log-stall.
import { join } from 'node:path';
import {
  copyFile,
  open,
  readFile,
  rm,
  type FileHandle,
  writeFile
} from 'node:fs/promises';
import { spawnProcess } from './async-child-process.ts';
import { endedWithin } from './nested-compositor.ts';
import { constants } from 'node:fs';
import { setTimeout as wait } from 'node:timers/promises';
import { withoutColourSequences } from './language-log-records.ts';
import {
  BYTE_BUFFER_SIZE,
  VALUE_20,
  VALUE_500,
  VALUE_30_000,
  VALUE_10_000,
  VALUE_27,
  VALUE_220,
  VALUE_120
} from './inspect-log-stall.setup.ts';
import type { Variant } from './inspect-log-stall.build-and-variants.ts';
import {
  control,
  longestGap,
  NO_GAP
} from './inspect-log-stall.session-helpers.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';
import type { ChildProcess } from 'node:child_process';
import type { ChildExit } from './child-process-events.ts';

/**
 Drain the fifo, stop the compositor, collect leftovers and finish the measurements.

 @param input - The live session resources and measurements.

 @internal
 */
export async function finishCompositor(input: {
  readonly fifo: string;
  readonly host: ChildProcess;
  readonly exited: Promise<ChildExit>;
  readonly socketPath: string;
  readonly compositorLogPath: string;
  readonly compositorLog: FileHandle;
  readonly unread: FileHandle;
  readonly live: string;
  readonly directory: string;
  readonly variant: Variant;
  readonly probes: [
    number,
    string
  ][];
  readonly measuredFrom?: number;
  readonly measuredTo?: number
}): Promise<void> {
  /**
   The cleanup inputs.
   */
  const {
    fifo,
    host,
    exited,
    socketPath,
    compositorLogPath,
    compositorLog,
    unread,
    live,
    directory,
    variant,
    probes,
    measuredFrom,
    measuredTo
  } = input;
  /**
   The drained log chunks.
   */
  const drained: Buffer[] = [];
    /**
     The drain fd value.
     */
  const drainHandle = await open(
    fifo,
    constants.O_RDONLY | constants.O_NONBLOCK
  );
    /**
     The drain once value.
     */
  async function drainOnce(): Promise<void> {
/**
 The buffer value.
 */
    const buffer = Buffer.alloc(BYTE_BUFFER_SIZE);
    for (;;) {
      let count = 0;
      try {
        count = (await drainHandle.read(
          buffer,
          0,
          buffer.length,
          null
        )).bytesRead;
      } catch (error) { if ((Error.isError(error,)) && ('code' in error)
        && (error.code === 'EAGAIN')) return; throw error; }
      if (count === 0) return;
      drained.push(
        Buffer.from(buffer.subarray(
          0,
          count
        )),
      );
    }
  }
    /**
     The draining value.
     */
  const draining = setInterval(
    function drainTick() { void drainOnce(); },
    VALUE_20
  );
  await wait(VALUE_500);
    /**
     The quit at value.
     */
  const quitAt = performance.now();
  try {
    await control({
      socketPath,
      line: 'quit'
    });
  } catch (error) {
// The session cannot be asked to quit; a signal is the only way to end it.
    console.error(`the session did not accept its quit request: ${  caughtValueText(error)}`);
    host.kill('SIGTERM');
  }
    // The compositor gets time to stop its private bus; a forced kill leaves that bus behind.
  if (await endedWithin({
    exited,
    ms: VALUE_30_000
  })) {
    variant.exit = await exited;
  } else {
    host.kill('SIGTERM');
    if (await endedWithin({
      exited,
      ms: VALUE_10_000
    })) variant.exit = await exited;
    else {
      host.kill('SIGKILL');
      variant.exit = { killed: true };
    }
  }
  variant.exitAfterQuitMs = Math.round(performance.now() - quitAt);
  clearInterval(draining);
  await drainOnce();
  await drainHandle.close();
  await unread.close();
  await compositorLog.close();
    // Processes the compositor started for this session (its private bus) must be gone with it.
  variant.leftovers = (await spawnProcess({
    program: 'pgrep',
    args: [
      '--full',
      `monochromatic-nested-wayland-session-${  host.pid  }-`
    ],
    options: { encoding: 'utf8' }
  }))
    .stdout
    .trim()
    .split('\n')
    .filter(Boolean);
  for (const pid of variant.leftovers) (await spawnProcess({
    program: 'kill',
    args: [pid]
  }));
    /**
     The text value.
     */
  const text = withoutColourSequences(Buffer.concat(drained)
    .toString());
  (await writeFile(
    join(
      directory,
      'ide-log-drained.log'
    ),
    text
  ));
  (await copyFile(
    compositorLogPath,
    join(
      directory,
      'compositor.log'
    )
  ));
  (await rm(
    live,
    {
      recursive: true,
      force: true
    }
  ));
  variant.drainedBytes = Buffer.concat(drained)
    .length;
  variant.forcedByCompositor = (await readFile(
    join(
      directory,
      'compositor.log'
    ),
    'utf8'
  ))
    .includes('forcing shutdown');
/**
     The IDE stamps each key it handles on the window's thread; the longest pause between two of them inside
     the measured interval is the window's own account of how long it could not handle input.
     */
  const handled = text.split('\n')
    .filter(function filterLine(line) { return line.includes('monochromatic_ide::native::input:'); })
    .map(function mapLine(line) { return Date.parse(line.slice(
      0,
      VALUE_27
    )); })
    .filter(function filterAt(at) { return (at >= (measuredFrom ?? Infinity)) && (at <= (measuredTo ?? (-Infinity))); });
  variant.keysHandled = handled.length;
  if ((measuredFrom === undefined) || (measuredTo === undefined)) delete variant.measured;
  else variant.measured = {
    from: new Date(measuredFrom).toISOString(),
    to: new Date(measuredTo).toISOString()
  };
/**
     The interval's start and end count as edges, so a window that stops handling keys for good shows that pause too.
     */
  const edges = (measuredFrom === undefined) || (measuredTo === undefined) ? [] : [
    measuredFrom,
    ...handled,
    measuredTo
  ];
  /**
   The longest input gap.
   */
  const inputGap = longestGap(edges);
  if (inputGap === NO_GAP) delete variant.longestInputPauseMs;
  else variant.longestInputPauseMs = inputGap;
  variant.probes = probes;
  variant.gapWarnings = text.split('\n')
    .filter(function filterLine(line) { return line.includes('were not written because the log output did not accept them'); })
    .map(function mapLine(line) { return line.slice(
      0,
      VALUE_220
    ); });
}
