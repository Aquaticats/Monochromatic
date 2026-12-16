/**
 Tests for the refresh checks: each extra file change waits for one new measurement and asserts it, so a dead folder
 watcher cannot leave the broken-file check passing on the lines already in the log.
 
 @module
 */

import {
  mkdtempDisposable,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { RunContext, } from './context.ts';
import { CheckFailureError, } from './errors.ts';
import type {
  CheckBody,
  Recorder,
} from './recorder.ts';
import type { Session, } from './session.ts';
import { checkRefresh, } from './states-refresh.ts';

/**
 Log line of one finished decode whose decision was stored, copied from the line the app writes at
 `package/music-player/desktop-app/src/measure.rs:647`.
 */
const MEASURED_LINE = 'measured; upsert queued';

/**
 Log line of a window update that names files that cannot be played, copied from the line the app writes at
 `package/music-player/desktop-app/src/controller_flow.rs:265`.
 */
const REPORTED_LINE = 'files that could not be opened are reported to the window';

/**
 MEASURED_LINE lines already in the log when the broken-file check starts: the two files measured at launch, the
 replaced a.wav and the new c.wav.
 */
const INITIAL_MEASURED_LINES = 4;

/**
 REPORTED_LINE lines the log holds after the broken file was reported once.
 */
const REPORTED_LINES = 1;

/**
 How the stand-in folder watcher behaves as files appear: it measures nothing, only the first extra file, or every
 extra file.
 */
type Watcher = 'alive' | 'dead' | 'first-only';

/**
 A stand-in for the app on the refresh library: a log that grows only when the watcher measures a changed file.
 
 @param library - the library directory the check writes changes into
 
 @param watcher - how the stand-in watcher behaves
 
 @returns the stand-in session
 
 @example
 ```ts
 const session = standIn({ library, watcher: 'dead', },);
 ```
 */
function standIn(
  {
    library,
    watcher,
  }: {
    readonly library: string;
    readonly watcher: Watcher;
  },
): Session {
  const session = {
    async lines() {
      /**
       Names of the files the check wrote into the library.
       */
      const names = await readdir(library,);
      /**
       Decodes the watcher measured for the two extra files.
       */
      const extraMeasured = (watcher === 'dead' ? 0 : Number(names.includes('e.wav',)))
        + (watcher === 'alive' ? Number(names.includes('f.wav',)) : 0);
      return [
        ...Array.from({ length: INITIAL_MEASURED_LINES + extraMeasured, }, () => MEASURED_LINE),
        ...Array.from({ length: names.includes('d.wav',) ? REPORTED_LINES : 0, }, () => REPORTED_LINE),
      ];
    },
    async shot() {
      return 'refresh-broken-file.png';
    },
  };
  return session as unknown as Session;
}

/**
 Captures the check bodies the checks record, without running them.
 
 @returns the captured bodies by check id and the recorder
 */
function captureBodies(): {
  readonly bodies: Map<string, CheckBody>;
  readonly recorder: Recorder;
} {
  const bodies = new Map<string, CheckBody>();
  const recorder = {
    async check({ id, body, }: { readonly body: CheckBody; readonly id: string; },) {
      bodies.set(id, body,);
    },
    setGroup() {},
  } as unknown as Recorder;
  return {
    bodies,
    recorder,
  };
}

/**
 Runs the broken-file check body against a stand-in watcher.

 @param watcher - how the stand-in watcher behaves

 @returns what the check body reported and the error it threw, if any
 */
async function runBrokenFileCheck(watcher: Watcher,): Promise<{
  readonly caught: unknown;
  readonly detail: string | undefined;
}> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'e2e-refresh-',),);
  const { bodies, recorder, } = captureBodies();
  const session = standIn({
    library: directory.path,
    watcher,
  },);
  await checkRefresh({
    context: { recorder, } as unknown as RunContext,
    library: directory.path,
    session,
  },);
  /**
   The body of the broken-file check.
   */
  const body = nonNullishOrThrow(bodies.get('states/refresh-broken-file-once',),);
  let detail: string | undefined;
  let caught: unknown;
  try {
    detail = await body();
  }
  catch (error: unknown) {
    caught = error;
  }
  return {
    caught,
    detail,
  };
}

await describe({
  name: checkRefresh.name,
  children: [
    it({
      name: 'fails the broken-file check when the folder watcher stops measuring after e.wav',
      timeout: 45_000,
      fn: async ({ expect, }) => {
        const { caught, } = await runBrokenFileCheck('dead',);
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('the app did not measure e.wav',);
      },
    },),
    it({
      name: 'fails the broken-file check when f.wav is never measured again',
      timeout: 45_000,
      fn: async ({ expect, }) => {
        const { caught, } = await runBrokenFileCheck('first-only',);
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('the app did not measure f.wav',);
      },
    },),
    it({
      name: 'passes when e.wav and f.wav are each measured again and the broken file is reported once',
      timeout: 45_000,
      fn: async ({ expect, }) => {
        const { caught, detail, } = await runBrokenFileCheck('alive',);
        expect(caught,).toBeUndefined();
        expect(detail,).toBe('reported once',);
      },
    },),
  ],
},);
