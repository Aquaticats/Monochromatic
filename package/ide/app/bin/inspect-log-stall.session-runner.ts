/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// session runner for inspect-log-stall.
import { finishCompositor } from './inspect-log-stall.session-cleanup.ts';
import { join } from 'node:path';
import {
  copyFile,
  mkdir,
  mkdtemp,
  open,
  readFile,
  rm,
  writeFile
} from 'node:fs/promises';
import { spawnProcess } from './async-child-process.ts';
import { spawn } from 'node:child_process';
import {
  compositor,
  endedWithin
} from './nested-compositor.ts';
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
  VALUE_120_000,
  VALUE_120,
  VALUE_200,
  seconds,
  MILLISECONDS_PER_SECOND,
  VALUE_40,
  VALUE_50,
  VALUE_12
} from './inspect-log-stall.setup.ts';
import type { Variant } from './inspect-log-stall.build-and-variants.ts';
import {
  control,
  finishSession,
  longestGap,
  pictureHash
} from './inspect-log-stall.session-helpers.ts';
import { prepareSession } from './inspect-log-stall.session-preparation.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';
/**
 The session function.

 @param variant - The variant argument.

 @returns The session result.

 @internal
 */
export async function session(variant: Variant): Promise<Variant> {
  /**
   The prepared session resources.
   */
  const {
    directory,
    live,
    fifo,
    unread,
    socketPath,
    compositorLogPath,
    compositorLog,
    environment,
    launcher
  } = await prepareSession({ variant });
  /**
   The host value.
   */
  const host = spawn(
    compositor,
    [
      '--socket',
      socketPath,
      '--size',
      '1100x660',
      '--color-scheme',
      'dark',
      '--',
      ...launcher
    ],
    {
      env: environment,
      stdio: [
        'ignore',
        compositorLog.fd,
        compositorLog.fd
      ]
    }
  );
  /**
   The exited value.
   */
  const exited = new Promise<{
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
    readonly code: number | null;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
    readonly signal: NodeJS.Signals | null
  }>(function doneCallback(_resolve) { host.on(
    'exit',
    function codeCallback(
      code,
      signal
    ) {  _resolve({
      code,
      signal
    }); }
  ); });
/**
   [milliseconds into the measurement, picture hash] for each photograph, and the times the picture changed.
   */
  const probes: [
    number,
    string
  ][] = [];
  /**
   The changes value.
   */
  const changes: number[] = [];
  /**
   The picture path value.
   */
  const picturePath = join(
    live,
    'picture.png'
  );
  /**
   The keys value.
   */
  let keys = 0;
  /**
   The measured from value.
   */
  let measuredFrom: number | undefined;
  /**
   The measured to value.
   */
  let measuredTo: number | undefined;
  /**
   The started value.
   */
  const started = performance.now();
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose](): Promise<void> {

/**
     Drain the FIFO so the IDE can write again, then quit it; the drained text holds any gap warning.
     A non-blocking descriptor is read in a timer: a blocking read of a FIFO that this script also holds open
     for writing would never return and keep the script alive after its work.
     */
        await finishCompositor({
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
          ...(measuredFrom === undefined ? {} : { measuredFrom }),
          ...(measuredTo === undefined ? {} : { measuredTo })
        });
  
      }
    };

/**
     The compositor lists the IDE's window once the IDE has committed its first frame. A loop that is blocked
     before that never maps a window, which counts as a window that never showed, not as a setup failure.
     */
    const ready = performance.now() + VALUE_120_000;
    variant.windowShown = false;
    while (performance.now() < ready) {
      if (host.exitCode !== null) throw new Error(`${variant.name  }: the compositor exited early; inspect ${
         directory}`);
      try {
        /**
         The windows value.
         */
        const windows = await control({
          socketPath,
          line: 'windows'
        });
        if (windows.startsWith('ok') && (!/^ok 0\b/u.test(windows))) {
          variant.windowShown = true;
          break;
        }
      } catch (error) {
        // The control socket does not exist yet, or the compositor is not answering; the loop's own deadline decides.
        variant.lastStartupError = (caughtValueText(error)).slice(
          0,
          VALUE_120
        );
      }
      await wait(VALUE_200);
    }
    variant.windowAfterMs = variant.windowShown ? Math.round(performance.now() - started) : null;
/**
     Keys come at a steady pace whether or not the IDE answers; each caret move logs debug records.
     */
    const end = performance.now() + (seconds
      * MILLISECONDS_PER_SECOND);
    measuredFrom = Date.now();
    /**
     The down value.
     */
    let down = true;
    /**
     The typing value.
     */
    const typing = (async function valueCallback(): Promise<void> {
      while ((variant.windowShown === true) && (performance.now() < end)) {
        /**
         The response value.
         */
        const response = await control({
          socketPath,
          line: `key ${  down ? 'down' : 'up'}`
        });
        if (response.startsWith('ok')) keys += 1;
        if ((keys % VALUE_40)
          === 0) down = !down;
        await wait(VALUE_50);
      }
    })();
/**
     The first photograph opens the measurement, so a picture that never changes shows as no change at all.
     */
    let lastHash = variant.windowShown ? await pictureHash({
      socketPath,
      path: picturePath
    }) : undefined;
    if (lastHash !== undefined) probes.push([
      0,
      lastHash.slice(
        0,
        VALUE_12
      )
    ]);
    while ((variant.windowShown) && (performance.now() < end)) {
      await wait(VALUE_200);
      /**
       The at value.
       */
      const at = Date.now() - measuredFrom;
      /**
       The hash value.
       */
      const hash = await pictureHash({
        socketPath,
        path: picturePath
      });
      probes.push([
        at,
        hash.slice(
          0,
          VALUE_12
        )
      ]);
      if (hash !== lastHash) changes.push(at);
      lastHash = hash;
    }
    await typing;
    measuredTo = Date.now();
  
  }
  return finishSession({
    variant,
    keys,
    probes,
    changes,
    measuredFrom,
    measuredTo
  });
}
