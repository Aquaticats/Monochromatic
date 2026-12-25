/**
 What a built DeepSeek Harness plugin takes of the processor to load and activate, against Node loading a plugin that
 does nothing, for the speed tests of the DSH plugins.

 The host imports a plugin once, calls its `apply` against a registration context, and keeps the registrations and
 projection it made for the whole session, so both sides are measured in one run of a Node of their own: the load,
 the `apply`, whatever asynchronous start work settles at once, and optionally the folding of assistant messages.
 The context records every registration and write, refuses any network fetch, and supplies no credential, so no run
 reaches a real account, a model or the network. Every path the plugin writes goes under the disposable folder the run
 is given as `HOME` and working folder.

 A fetch refusal or absent credential keeps a provider plugin's served snapshot, as its activation does on an
 unreachable endpoint, so the measurement stays on the same work either way.

 Processor time is compared and not time on the clock, which a busy computer stretches unevenly.
 It holds no time a plugin spends waiting.

 @module
 */

import type {
  TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  expectWithinTimesOfControl,
} from './time-against-control-with-report.ts';
import {
  timeAProgramRun,
} from './time-a-program-run.ts';

/**
 What Node runs: load the plugin, activate it with a context that records registrations and refuses network and
 credentials, let its immediate asynchronous start work settle, optionally fold assistant messages through its
 projection, and report that the work is done.

 It is the source of a module run from the command line, so that nothing is compiled for it and both sides of a
 comparison start alike.
 */
const LOAD_AND_ACTIVATE = [
  'const [url, messages, sentencePairs, requiresWork] = process.argv.slice(1);',
  'globalThis.fetch = async function refuseNetwork() {',
  '  throw new Error(\'the speed test refuses network access\');',
  '};',
  'const noopDispose = () => {};',
  'let registrations = 0;',
  'let unit;',
  'const effects = [];',
  'const ctx = {',
  '  settings: {',
  '    describe: () => [],',
  '    update: async function update() { registrations += 1; },',
  '  },',
  '  events: { on: noopDispose, once: noopDispose },',
  '  get: (name) => name === \'credentials\'',
  '    ? { resolve: async function resolve() { throw new Error(\'the speed test supplies no credential\'); } }',
  '    : undefined,',
  '  tools: {',
  '    register: () => { registrations += 1; return noopDispose; },',
  '    restrict: () => { registrations += 1; return noopDispose; },',
  '  },',
  '  commands: { register: () => { registrations += 1; return noopDispose; } },',
  '  systemPrompt: { section: () => { registrations += 1; return noopDispose; } },',
  '  sessionProjections: {',
  '    register(registered) { registrations += 1; unit = registered; },',
  '    stateOf() { return undefined; },',
  '  },',
  '  llm: {},',
  '  workingDirectory: { get: () => process.cwd() },',
  '  effect(execute) { effects.push(execute()); return undefined; },',
  '  on() { return noopDispose; },',
  '};',
  'const plugin = await import(url);',
  'if (typeof plugin.apply !== \'function\') throw new Error(\'the module exports no apply function\');',
  'plugin.apply(ctx);',
  'await Promise.all(effects);',
  '// A fire-and-forget mount refresh finishes its snapshot write and its refused fetch within these ticks.',
  'await new Promise((resolve) => setTimeout(resolve, 0));',
  'if (requiresWork === \'1\' && registrations === 0)',
  '  throw new Error(\'the plugin registered or wrote nothing\');',
  'const foldCount = Number(messages);',
  'if (foldCount > 0) {',
  '  if (unit === undefined) throw new Error(\'the plugin registers no projection\');',
  '  const thinking = \'The loop is quadratic but the list is short in practice. The parser reads one line. \'',
  '    .repeat(Number(sentencePairs));',
  '  let state = unit.init();',
  '  for (let message = 0; message < foldCount; message += 1) {',
  '    const content = [{ type: \'reasoning\', text: thinking + message }];',
  '    state = unit.apply(state, { type: \'assistant/message\', data: { message: { content } } });',
  '  }',
  '  if (state.hits.length === 0) throw new Error(\'the fold found nothing\');',
  '}',
  '// The line says the work is done; the process then stays until its input ends, so its processor time can be read.',
  String.raw`process.stdout.write('done\n');`,
  'process.stdin.resume();',
]
  .join('\n',);

/**
 A plugin that registers nothing, as a URL, so that the control loads no file of its own.
 */
const PLUGIN_THAT_DOES_NOTHING = 'data:text/javascript,export function apply() {}';

/**
 Thrown where the processor time of a run cannot be read, which is any system without
 `/proc/<pid>/task/<tid>/schedstat`.
 */
export class NoProcessorTimeForDshPluginError extends Error {
  /**
   Builds the error naming the plugin.

   @param url - plugin that was loaded
   */
  constructor(url: string,) {
    super(`no processor time can be read for a run that loads ${url} on this system, so it cannot be compared`,);
    this.name = 'NoProcessorTimeForDshPluginError';
  }
}

/**
 Loads a built DSH plugin in a Node of its own, activates it against a recording context that refuses network and
 credentials, and fails when that takes more of the processor than the bound's multiple of what Node takes to load
 and activate a plugin that does nothing.

 @param what - what was timed, in words that finish the sentence "<what> took 3 times the control"

 @param builtPluginUrl - URL of the built plugin file the DSH loader imports

 @param mostTimes - most the run may take, as a multiple of the control; cite beside the value the ratios measured
 on unchanged code, and when

 @param folder - disposable folder the run is given as `HOME`, `TMPDIR` and working folder

 @param messages - messages to fold through the plugin's projection, zero when the plugin registers none

 @param sentencePairs - times the dismissal sentence is repeated in each folded message, so folding is a visible
 part of the run

 @param rounds - counted runs of each side before the first verdict

 @returns what was measured, when the bound holds

 @throws TimeAgainstControlError when the plugin stays over the bound

 @throws NoProcessorTimeForDshPluginError when processor time cannot be read on this system

 @throws TimedProgramRunError when the plugin does not load, registers nothing, or throws

 @example
 ```ts
 await expectDshPluginWithinTimesOfAnEmptyOne({ what: 'the plugin loading', builtPluginUrl, mostTimes: 4, folder, });
 ```
 */
export async function expectDshPluginWithinTimesOfAnEmptyOne(
  {
    what,
    builtPluginUrl,
    mostTimes,
    folder,
    messages = 0,
    sentencePairs = 0,
    rounds,
  }: {
    readonly what: string;
    readonly builtPluginUrl: string;
    readonly mostTimes: number;
    readonly folder: string;
    readonly messages?: number;
    readonly sentencePairs?: number;
    readonly rounds?: number;
  },
): Promise<TimeAgainstControl> {
  /**
   Processor time of one run that loads and activates a plugin.

   @param url - plugin to load

   @param foldedMessages - messages to fold

   @param repeatedSentencePairs - times the dismissal sentence repeats in each message

   @param requiresRegistration - whether the plugin must register or write something, so an empty apply is caught

   @returns milliseconds of processor time

   @throws NoProcessorTimeForDshPluginError when processor time cannot be read

   @example
   ```ts
   await processorMillisecondsOf({ url: builtPluginUrl, foldedMessages: messages, repeatedSentencePairs: sentencePairs, requiresRegistration: true, });
   ```
   */
  async function processorMillisecondsOf(
    {
      url,
      foldedMessages,
      repeatedSentencePairs,
      requiresRegistration,
    }: {
      readonly url: string;
      readonly foldedMessages: number;
      readonly repeatedSentencePairs: number;
      readonly requiresRegistration: boolean;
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
        LOAD_AND_ACTIVATE,
        url,
        String(foldedMessages,),
        String(repeatedSentencePairs,),
        requiresRegistration ? '1' : '0',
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
      throw new NoProcessorTimeForDshPluginError(url,);
    return run.processorMs;
  }
  return await expectWithinTimesOfControl({
    what,
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: async function loadThePlugin(): Promise<number> {
      return await processorMillisecondsOf({
        url: builtPluginUrl,
        foldedMessages: messages,
        repeatedSentencePairs: sentencePairs,
        requiresRegistration: true,
      },);
    },
    control: async function loadNothing(): Promise<number> {
      return await processorMillisecondsOf({
        url: PLUGIN_THAT_DOES_NOTHING,
        foldedMessages: 0,
        repeatedSentencePairs: 0,
        requiresRegistration: false,
      },);
    },
  },);
}
