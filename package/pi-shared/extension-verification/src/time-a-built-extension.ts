/**
 What a built extension takes of the processor to load and answer a number of calls, against Node loading an extension
 that registers nothing, for the speed tests of the Pi plugins.

 Pi loads an extension once, when a session starts, and then calls its handlers for as long as the session lasts,
 so both are measured in one run of a Node of its own: the load from the built file, then the calls.
 The timed child loads the host modules the built file imports before it loads the extension and reports on its last
 line the processor time that took and the run's whole processor time, both from `process.cpuUsage()`, which counts
 every thread the process had, including one that ended. The parent takes the host module time off the run; the control
 loads no host module, only an empty extension, so the extension's own load and answers are compared alike whether or
 not it imports a host module.

 Import it by its own subpath, `@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts`:
 the package entry does not export it, since it takes the whole test harness with it.

 Processor time is compared and not time on the clock, which a busy computer stretches unevenly:
 on 2026-12-24, at a load of 75 to 95 on 30 threads, ten runs of the unchanged terminal-title extension
 read from 2.65 to 6.45 times on the clock and from 4.05 to 5.46 times in processor time.
 It holds no time an extension spends waiting, on a timer, a network or a program it starts.

 @module
 */

import {
  describe,
  expectWithinTimesOfControl,
  it,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { timeAProgramRun, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts';
import { readFile, } from 'node:fs/promises';
import { createRequire, } from 'node:module';
import { fileURLToPath, pathToFileURL, } from 'node:url';

/**
 Microseconds in a millisecond, since `process.cpuUsage()` counts microseconds.
 */
const MICROSECONDS_PER_MILLISECOND = 1_000;

/**
 What Node runs: load the extension, hand it a Pi that records its handlers, and call one of them.

 It is the source of a module run from the command line, so that nothing is compiled for it
 and both sides of a comparison start alike. The fake Pi answers every member the plugins call, the network is refused
 so no speed test opens a connection, and a plugin's own standard output goes to standard error so its lines cannot
 end the wait before the calls finish.
 The host modules named on the command line are loaded before the extension, and the last line tells what loading them
 took and what the whole run took, both from `process.cpuUsage()`, so the parent can take the host load off the run.
 */
const LOAD_AND_CALL = [
  'const [url, hostParentUrl, hostModulesJson, eventName, eventJson, calls] = process.argv.slice(1);',
  '// No speed test opens a connection: a plugin that reads live data falls back, as it does with no network.',
  'globalThis.fetch = async function refusedByTheSpeedTest() {',
  '  throw new TypeError(\'network is disabled in the extension speed test\');',
  '};',
  'const handlers = new Map();',
  'const noop = () => {};',
  'const ui = { notify: noop, setStatus: noop, setTitle: noop, setWidget: noop, theme: { fg: (_colour, text) => text, bg: (_colour, text) => text } };',
  'const api = {',
  '  on(event, handler) { handlers.set(event, handler); return noop; },',
  '  registerTool: noop,',
  '  registerCommand: noop,',
  '  registerShortcut: noop,',
  '  registerFlag: noop,',
  '  registerMessageRenderer: noop,',
  '  registerMarkdownTransformer: noop,',
  '  registerEntryRenderer: noop,',
  '  registerToolRenderer: noop,',
  '  registerProvider: noop,',
  '  unregisterProvider: noop,',
  '  registerVirtualModel: noop,',
  '  unregisterVirtualModel: noop,',
  '  registerMcpServer: noop,',
  '  unregisterMcpServer: noop,',
  '  registerPendingNamespace: noop,',
  '  sendMessage: noop,',
  '  sendUserMessage: noop,',
  '  appendEntry: noop,',
  '  getFlag: () => undefined,',
  '  getSessionName: () => undefined,',
  '  setSessionName: noop,',
  '  appendUsage: noop,',
  '  setLabel: noop,',
  '  exec: () => Promise.resolve({ stdout: \'\', stderr: \'\', code: 0, killed: false, truncated: false }),',
  '  getActiveTools: () => [],',
  '  getAllTools: () => [],',
  '  getSettings: () => ({}),',
  '  setActiveTools: noop,',
  '  getCommands: () => [],',
  '  setModel: () => Promise.resolve(false),',
  '  getThinkingLevel: () => \'off\',',
  '  setThinkingLevel: noop,',
  '  getMcpServers: () => [],',
  '  getPendingNamespaces: () => [],',
  '  events: { on: () => noop, once: () => noop, off: noop, emit: noop },',
  '};',
  'const context = { cwd: process.cwd(), hasUI: true, ui };',
  '// A plugin printing to standard output must not end the wait before the calls finish, so its lines go to standard error.',
  'const writeDone = process.stdout.write.bind(process.stdout);',
  'process.stdout.write = function toStandardError(chunk, encoding, callback) {',
  '  return process.stderr.write(chunk, encoding, callback);',
  '};',
  'const hostCpuUsageBefore = process.cpuUsage();',
  'for (const specifier of JSON.parse(hostModulesJson))',
  '  await import(import.meta.resolve(specifier, hostParentUrl));',
  'const hostCpuUsage = process.cpuUsage(hostCpuUsageBefore);',
  'const hostCpuMicroseconds = hostCpuUsage.user + hostCpuUsage.system;',
  'const extension = await import(url);',
  'await extension.default(api);',
  'if (Number(calls) > 0 && (eventName === \'\' || !handlers.has(eventName)))',
  '  throw new Error(\'the extension registers no handler for \' + eventName);',
  'for (let call = 0; call < Number(calls); call += 1)',
  '  await handlers.get(eventName)(JSON.parse(eventJson), context);',
  '// The last line says the work is done, what loading the host modules took and what the whole run took, both as process.cpuUsage() counts them; the process then stays until its input ends, so its processor time can be read.',
  'const totalCpuUsage = process.cpuUsage();',
  String.raw`writeDone('done ' + hostCpuMicroseconds + ' ' + (totalCpuUsage.user + totalCpuUsage.system) + '\n');`,
  'process.stdin.resume();',
]
  .join('\n',);

/**
 An extension that registers nothing, as a URL, so that the control loads no file of its own.
 */
const EXTENSION_THAT_REGISTERS_NOTHING = 'data:text/javascript,export default function nothing() {}';

//region Host modules a plugin imports

/**
 Reads the module names Pi's installed virtual-modules file gives extensions from its own loaded copies.

 This is the set `dist/core/extensions/virtual-modules.js` of installed `@earendil-works/pi-coding-agent` exports,
 and the unbundled loader aliases the same names to Pi's own files.
 A plugin's import of one of them costs nothing of the plugin's time inside Pi, because the host has already loaded it.

 @returns module specifiers Pi provides to extensions

 @example
 ```ts
 const names = await hostModuleSpecifiers();
 ```
 */
async function hostModuleSpecifiers(): Promise<ReadonlySet<string>> {
  /**
   Entry file of installed Pi, from which its virtual-modules file sits.
   */
  const piEntry = createRequire(import.meta.url,).resolve('@earendil-works/pi-coding-agent',);
  /**
   URL of installed Pi's virtual-modules file.
   */
  const virtualModulesUrl = new URL('./core/extensions/virtual-modules.js', pathToFileURL(piEntry,),);
  /**
   Source of the virtual-modules file.
   */
  const source = await readFile(virtualModulesUrl, 'utf8',);
  /**
   Text of the exported module map.
   */
  const objectText = /export const VIRTUAL_MODULES = \{([\s\S]*?)\n\};/.exec(source,)?.[1];
  if (objectText === undefined)
    throw new Error(`no VIRTUAL_MODULES object in ${virtualModulesUrl.href}`,);
  /**
   Module names the map holds, quoted or bare keys.
   */
  const specifiers = new Set<string>();
  /**
   Keys at the start of lines of the map.
   */
  const entryKey = /^\s*(?:"([^"]+)"|'([^']+)'|([A-Za-z0-9_@/.-]+)):/gm;
  for (const match of objectText.matchAll(entryKey,)) {
    /**
     Name of the key.
     */
    const specifier = match[1] ?? match[2] ?? match[3];
    if (specifier !== undefined)
      specifiers.add(specifier,);
  }
  return specifiers;
}

/**
 Reads the host modules a built extension imports.

 The built file is read rather than a list the plugin states, so a plugin that starts or stops importing a host module
 keeps its control in step without an edit. Imports are found by their `from` and `import` clauses; a module name of
 the host list is kept once, sorted, and every other import is ignored.

 @param builtExtensionUrl - URL of the built file Pi loads

 @returns host module specifiers the file imports

 @example
 ```ts
 const modules = await hostModulesImportedBy(builtExtensionUrl);
 ```
 */
async function hostModulesImportedBy(builtExtensionUrl: string,): Promise<string[]> {
  /**
   Text of the built file.
   */
  const source = await readFile(fileURLToPath(builtExtensionUrl,), 'utf8',);
  /**
   Names Pi provides to extensions from its loaded copies.
   */
  const hostModuleNames = await hostModuleSpecifiers();
  /**
   Host modules the file imports, each once.
   */
  const modules = new Set<string>();
  /**
   Import and re-export clauses with their quoted specifier.
   */
  const importClause = /(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s*)["']([^"']+)["']/g;
  for (const match of source.matchAll(importClause,)) {
    /**
     Specifier the clause names.
     */
    const specifier = match[1];
    if ((specifier !== undefined) && hostModuleNames.has(specifier,))
      modules.add(specifier,);
  }
  return [...modules,].sort();
}

//endregion Host modules a plugin imports

/**
 Thrown where the processor time of a run is not on the last line the timed child wrote.
 */
export class NoProcessorTimeError extends Error {
  /**
   Builds the error naming the extension.

   @param url - extension that was loaded

   @param outputText - what the timed run wrote on standard output
   */
  constructor(url: string, outputText: string,) {
    super(`no processor time can be read for a run that loads ${url}; it wrote ${JSON.stringify(outputText,)}`,);
    this.name = 'NoProcessorTimeError';
  }
}

/**
 Loads a built extension in a Node of its own, calls one of its handlers, and fails when that takes more of the
 processor than the bound's multiple of what Node takes to load an extension that registers nothing.
 The time the run spends loading the host modules the built file imports is taken off it first.

 @param builtExtensionUrl - URL of the built file Pi loads

 @param eventName - event whose handler is called, absent when a load-only test calls none

 @param event - event the handler is given, fresh at every call, absent when a load-only test calls none

 @param calls - times the handler is called, chosen so that the calls are a visible part of the run, or zero to time
 the load alone

 @param mostTimes - most the run may take, as a multiple of the control;
 cite beside the value the ratios measured on unchanged code, and when

 @param folder - disposable folder the run is given as `HOME`, `TMPDIR` and working folder

 @param rounds - counted runs of each before the first verdict

 @returns what was measured, when the bound holds

 @throws Error when `calls` is above zero and the event or its payload is absent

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
    readonly eventName?: string;
    readonly event?: Readonly<Record<string, unknown>>;
    readonly calls: number;
    readonly mostTimes: number;
    readonly folder: string;
    readonly rounds?: number;
  },
): Promise<TimeAgainstControl> {
  if ((calls > 0) && ((eventName === undefined) || (event === undefined)))
    throw new Error('a timed run with calls above zero must name the event and its payload',);
  /**
   Host modules the built file imports, which the timed child loads and whose time the parent takes off.
   */
  const hostModules = await hostModulesImportedBy(builtExtensionUrl,);
  /**
   Milliseconds of one run.

   @param url - extension to load

   @param times - calls of its handler

   @param hostModulesToLoad - host modules to load before the extension and subtract the time of

   @returns processor time from the start of Node to the end of the calls, less the time loading the host modules,
 both read from `process.cpuUsage()` in the timed child

   @example
   ```ts
   await millisecondsOfLoading({ url: builtExtensionUrl, times: calls, hostModulesToLoad: [] });
   ```
   */
  async function millisecondsOfLoading(
    {
      url,
      times,
      hostModulesToLoad,
    }: {
      readonly url: string;
      readonly times: number;
      readonly hostModulesToLoad: readonly string[];
    },
  ): Promise<number> {
    /**
     The finished run.
     */
    const run = await timeAProgramRun({
      command: process.execPath,
      args: [
        '--experimental-import-meta-resolve',
        '--input-type=module',
        '--eval',
        LOAD_AND_CALL,
        url,
        builtExtensionUrl,
        JSON.stringify(hostModulesToLoad,),
        eventName ?? '',
        JSON.stringify(event ?? {},),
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
    /**
     The last line's report of the processor time loading the host modules took and the whole run took, in microseconds.
     */
    const cpuReport = /^done (\d+) (\d+)$/.exec(run.outputText.trim(),);
    if ((cpuReport?.[1] === undefined) || (cpuReport[2] === undefined))
      throw new NoProcessorTimeError(url, run.outputText,);
    /**
     Microseconds loading the host modules took.
     */
    const hostCpuMicroseconds = Number(cpuReport[1],);
    /**
     Microseconds the whole run took.
     */
    const totalCpuMicroseconds = Number(cpuReport[2],);
    return (totalCpuMicroseconds - hostCpuMicroseconds) / MICROSECONDS_PER_MILLISECOND;
  }
  /**
   What the comparison says was timed: the calls it answered, or the load alone.
   */
  const timed = calls > 0
    ? `loading the extension and calling its ${String(eventName,)} handler`
    : 'loading the extension';
  return await expectWithinTimesOfControl({
    what: `the processor time of ${timed}`,
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: async function loadTheExtension(): Promise<number> {
      return await millisecondsOfLoading({
        url: builtExtensionUrl,
        times: calls,
        hostModulesToLoad: hostModules,
      },);
    },
    control: async function loadNothing(): Promise<number> {
      return await millisecondsOfLoading({
        url: EXTENSION_THAT_REGISTERS_NOTHING,
        times: 0,
        hostModulesToLoad: [],
      },);
    },
  },);
}

//region One plugin's speed test

/**
 One plugin's speed test, as the plugin's own file states it.

 @example
 ```ts
 await describeHowFastAnExtensionLoadsAndAnswers({
   extensionName: 'guardrail',
   builtExtensionUrl: new URL('../dist/final/node/index.mjs', import.meta.url).href,
   eventName: 'tool_call',
   event: { type: 'tool_call' },
   calls: 100,
   mostTimes: 18,
 });
 ```
 */
export type ExtensionSpeedTest = {
  /**
   Extension name the suite names and the test reports.
   */
  readonly extensionName: string;
  /**
   URL of the built file Pi loads.
   */
  readonly builtExtensionUrl: string;
  /**
   Event whose handler is called, absent for a plugin that registers none of its own.
   */
  readonly eventName?: string;
  /**
   Event payload the handler is given fresh at each call.
   */
  readonly event?: Readonly<Record<string, unknown>>;
  /**
   Times the handler is called, or zero when only the load is timed.
   */
  readonly calls: number;
  /**
   Most processor time the run may take, as a multiple of the control.
   */
  readonly mostTimes: number;
};

/**
 Describes one plugin's speed test through the shared timed comparison, giving it a disposable folder and a test line
 naming its calls and bound.

 @param extensionName - plugin's name the suite names

 @param builtExtensionUrl - URL of the built file Pi loads

 @param eventName - event whose handler is called, absent for a plugin that registers none of its own

 @param event - event payload the handler is given fresh at each call

 @param calls - times the handler is called, or zero when only the load is timed

 @param mostTimes - most processor time the run may take, as a multiple of the control

 @throws TimeAgainstControlError when the extension stays over the bound

 @throws TimedProgramRunError when the extension does not load, registers no handler or a handler throws

 @example
 ```ts
 await describeHowFastAnExtensionLoadsAndAnswers({ extensionName: 'statusline', builtExtensionUrl, eventName: 'after_provider_response', event, calls: 3_000, mostTimes: 5 });
 ```
 */
export async function describeHowFastAnExtensionLoadsAndAnswers(
  {
    extensionName,
    builtExtensionUrl,
    eventName,
    event,
    calls,
    mostTimes,
  }: ExtensionSpeedTest,
): Promise<void> {
  /**
   What one test line says the run did.
   */
  const answers = calls === 0
    ? `loads within ${String(mostTimes,)} times the processor time of an extension that registers nothing`
    : `loads and answers ${String(calls,)} calls within ${String(mostTimes,)} times the processor time of an extension that registers nothing`;
  await describe({
    name: `how fast the ${extensionName} extension loads and answers`,
    concurrency: 1,
    children: [
      it({
        name: answers,
        fn: async function runTheSpeedTest(): Promise<void> {
          /**
           Disposable folder the run is given as its home, temporary folder and working folder.
           */
          await using folder = await usingTempDirectory({ prefix: 'speed-of-a-pi-extension-', },);
          await expectExtensionWithinTimesOfAnEmptyOne({
            builtExtensionUrl,
            ...(eventName === undefined ? {} : { eventName, }),
            ...(event === undefined ? {} : { event, }),
            calls,
            mostTimes,
            folder: folder.path,
          },);
        },
      },),
    ],
  },);
}

//endregion One plugin's speed test
