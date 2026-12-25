/**
 What a built extension takes of the processor to load and answer a number of calls, against Node loading an extension
 that registers nothing, for the speed tests of the Pi plugins.

 Pi loads an extension once, when a session starts, and then calls its handlers for as long as the session lasts,
 so both are measured in one run of a Node of its own: the load from the built file, then the calls.

 Import it by its own subpath, `@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts`:
 the package entry does not export it, since it takes the whole test harness with it.

 Processor time is compared and not time on the clock, which a busy computer stretches unevenly:
 on 2026-12-24, at a load of 75 to 95 on 30 threads, ten runs of the unchanged terminal-title extension
 read from 2.65 to 6.45 times on the clock and from 4.05 to 5.46 times in processor time.
 It holds no time an extension spends waiting, on a timer, a network or a program it starts.

 @module
 */

import {
  expectWithinTimesOfControl,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
import { timeAProgramRun, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts';

/**
 What Node runs: load the extension, hand it a Pi that records its handlers, and call one of them.

 It is the source of a module run from the command line, so that nothing is compiled for it
 and both sides of a comparison start alike.
 */
const LOAD_AND_CALL = [
  'const [url, eventName, eventJson, calls] = process.argv.slice(1);',
  'const handlers = new Map();',
  'const noop = () => {};',
  'const extension = await import(url);',
  'await extension.default({ on(event, handler) { handlers.set(event, handler); } });',
  'const ui = { notify: noop, setStatus: noop, setTitle: noop, theme: { fg: (_colour, text) => text } };',
  'const context = { cwd: process.cwd(), hasUI: true, ui };',
  'if (Number(calls) > 0 && !handlers.has(eventName))',
  '  throw new Error(\'the extension registers no handler for \' + eventName);',
  'for (let call = 0; call < Number(calls); call += 1)',
  '  await handlers.get(eventName)(JSON.parse(eventJson), context);',
  '// The line says the work is done; the process then stays until its input ends, so its processor time can be read.',
  String.raw`process.stdout.write('done\n');`,
  'process.stdin.resume();',
]
  .join('\n',);

/**
 An extension that registers nothing, as a URL, so that the control loads no file of its own.
 */
const EXTENSION_THAT_REGISTERS_NOTHING = 'data:text/javascript,export default function nothing() {}';

/**
 Thrown where the processor time of a run cannot be read, which is any system without
 `/proc/<pid>/task/<tid>/schedstat`.
 */
export class NoProcessorTimeError extends Error {
  /**
   Builds the error naming the extension.

   @param url - extension that was loaded
   */
  constructor(url: string,) {
    super(`no processor time can be read for a run that loads ${url} on this system, so it cannot be compared`,);
    this.name = 'NoProcessorTimeError';
  }
}

/**
 Loads a built extension in a Node of its own, calls one of its handlers, and fails when that takes more of the
 processor than the bound's multiple of what Node takes to load an extension that registers nothing.

 @param builtExtensionUrl - URL of the built file Pi loads

 @param eventName - event whose handler is called

 @param event - event the handler is given, fresh at every call

 @param calls - times the handler is called, chosen so that the calls are a visible part of the run

 @param mostTimes - most the run may take, as a multiple of the control;
 cite beside the value the ratios measured on unchanged code, and when

 @param folder - disposable folder the run is given as `HOME`, `TMPDIR` and working folder

 @param rounds - counted runs of each before the first verdict

 @returns what was measured, when the bound holds

 @throws TimeAgainstControlError when the extension stays over the bound

 @throws TimedProgramRunError when the extension does not load, registers no handler or a handler throws

 @example
 ```ts
 await expectExtensionWithinTimesOfAnEmptyOne({ builtExtensionUrl, eventName: 'tool_call', event, calls: 100, mostTimes: 6, folder, });
 ```
 */
export async function expectExtensionWithinTimesOfAnEmptyOne(
  {
    builtExtensionUrl,
    eventName,
    event,
    calls,
    mostTimes,
    folder,
    rounds,
  }: {
    readonly builtExtensionUrl: string;
    readonly eventName: string;
    readonly event: Readonly<Record<string, unknown>>;
    readonly calls: number;
    readonly mostTimes: number;
    readonly folder: string;
    readonly rounds?: number;
  },
): Promise<TimeAgainstControl> {
  /**
   Milliseconds of one run.

   @param url - extension to load

   @param times - calls of its handler

   @returns processor time from the start of Node to the end of the calls

   @example
   ```ts
   await millisecondsOfLoading({ url: builtExtensionUrl, times: calls, });
   ```
   */
  async function millisecondsOfLoading(
    {
      url,
      times,
    }: {
      readonly url: string;
      readonly times: number;
    },
  ): Promise<number> {
    /**
     The finished run.
     */
    const run = await timeAProgramRun({
      command: process.execPath,
      args: [
        '--input-type=module',
        '--eval',
        LOAD_AND_CALL,
        url,
        eventName,
        JSON.stringify(event,),
        String(times,),
      ],
      env: {
        HOME: folder,
        TMPDIR: folder,
        PATH: '/usr/bin:/bin',
      },
      cwd: folder,
      answerLines: 1,
    },);
    if (run.processorMs === undefined)
      throw new NoProcessorTimeError(url,);
    return run.processorMs;
  }
  return await expectWithinTimesOfControl({
    what: `the processor time of loading the extension and calling its ${eventName} handler`,
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: async function loadTheExtension(): Promise<number> {
      return await millisecondsOfLoading({
        url: builtExtensionUrl,
        times: calls,
      },);
    },
    control: async function loadNothing(): Promise<number> {
      return await millisecondsOfLoading({
        url: EXTENSION_THAT_REGISTERS_NOTHING,
        times: 0,
      },);
    },
  },);
}
