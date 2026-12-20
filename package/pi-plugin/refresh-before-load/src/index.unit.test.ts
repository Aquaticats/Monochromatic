/**
 The refresh before Pi loads the plugins: what it runs, where it runs it, what it says, and that the factory awaits it.

 The refresh itself is the driver's by-hand command, tested in that package. What is tested here is the part only this plugin can get
 wrong: the checkout the command is resolved from, the words it is given, the state a session is shown or a log hears, that the
 factory awaits the refresh and never reloads Pi, and the settings entry that decides whether this plugin is seen before the plugins it
 rebuilds.

 The settings fixtures are made under the test harness's scratch root, one folder per test, and are left to the harness: this package
 declares no built artifact, and no fixture of it is worth removing by hand.

 Files are imported from source, which is deliberate: Pi loads these very files (`pi.extensions` names `./src/index.ts`), so a test of a
 built copy would prove nothing about what Pi runs.

 @module
 */

import {
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import factoryDefault, {
  checkoutOf,
  comparablePathOf,
  extensionsIn,
  factoryOf,
  isTheFirstExtension,
  linesOfTheAnswer,
  positionOf,
  readSettingsOf,
  refreshEntryOf,
  refreshThePiPluginsBeforePiLoadsThem,
  settingsFolderOf,
  settingsPathIn,
  SettingsFileUnreadableError,
  whatTheSessionGets,
  withTheExtensionFirst,
  withoutTheExtension,
  writeSettingsOf,
  type AnswerOfARefresh,
  type PiEventName,
  type PiEventHandler,
  type PiExtensionApi,
  type PiExtensionContext,
  type RunARefresh,
} from './index.ts';

//region Fixtures

/**
 The plugin's own source folder, whose parent is the folder the settings entry names.
 */
const SOURCE_FOLDER = resolve(new URL('.', import.meta.url,).pathname,);

/**
 The plugin's folder, which is one folder above its source, and the path a settings entry names for it.
 */
const PLUGIN_FOLDER = resolve(SOURCE_FOLDER, '..',);

/**
 The URL of this plugin's entry, which is the module Pi loads and the one every fixture here is built from.
 */
const ENTRY_URL = pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href;

/**
 The checkout this package was read from, which is the one whose built files the plugin refreshes.
 */
const THE_CHECKOUT = resolve(PLUGIN_FOLDER, '..', '..', '..',);

/**
 The driver's by-hand refresh, which is the command Pi runs when a session begins.
 */
const REFRESH_ENTRY = resolve(THE_CHECKOUT, 'package', 'pi-shared', 'subagent-driver', 'src', 'refresh-the-built-files-of-the-pi-plugins.ts',);

/**
 Another plugin a settings file names, standing for one of the eighteen whose built file a refresh brings up to date.
 */
const ANOTHER_PLUGIN = '/fixture/homedir/Monochromatic/package/pi-plugin/rate-limit-fallback';

/**
 The commit the fixture lines name, which is a made-up commit standing in for whatever `main` stands at. Nothing about a real checkout's
 history is claimed by it.
 */
const A_MADE_UP_COMMIT = '1c0ffee';

/**
 A line the refresh prints when it rebuilt a built file: the sentence `linesOfTheFilesRebuilt` builds
 (`package/pi-shared/subagent-driver/src/built-files-of-the-pi-plugins.ts:446-451`), with this test's own checkout, commit and plugin
 name.
 */
const A_REBUILD_LINE = `pi plugins: 1 of 18 built files in ${THE_CHECKOUT} were older than main at ${A_MADE_UP_COMMIT}`
  + ' and were rebuilt, so this start loads them: rate-limit-fallback';

/**
 A line the refresh prints when it would not build: the sentence `lineOfAWorkingTreeWithChanges` builds
 (`package/pi-shared/subagent-driver/src/built-files-of-the-pi-plugins.ts:587-597`), with this test's own checkout, count and commit.
 */
const A_REFUSAL_LINE = `pi plugins: the working tree of ${THE_CHECKOUT} holds 2 changed path(s) under package,`
  + ' pnpm-lock.yaml or pnpm-workspace.yaml, so nothing was rebuilt and this start loads the files built for'
  + ` main at ${A_MADE_UP_COMMIT};`
  + ' commit or discard those changes, and the next start builds them in';

/**
 An answer the refresh gives, as the fixture of a test answers it.
 */
type AnAnswer = AnswerOfARefresh;

/**
 A stand-in Pi extension API that records what the plugin registers, and hands it no session.
 */
type StandInPi = {
  /**
   The API Pi would hand the factory.
   */
  readonly api: PiExtensionApi;

  /**
   The events the plugin registered on, in the order it registered them.
   */
  readonly events: readonly string[];

  /**
   The handler the plugin registered for each event, which Pi keeps until the session ends.
   */
  readonly handlers: readonly {
    readonly event: PiEventName;
    readonly handler: PiEventHandler;
  }[];
};

/**
 A line a stand-in session was told.
 */
type AShownLine = {
  /**
   What the line said.
   */
  readonly message: string;

  /**
   How the UI was asked to draw it.
   */
  readonly kind: 'info' | 'warning';
};

/**
 Builds a stand-in Pi API that records what the plugin registers, and nothing else.

 @returns the API, the events and the handlers it registered

 @example
 ```ts
 const pi = standInPi();
 ```
 */
function standInPi(): StandInPi {
  /**
   The events the plugin registered on.
   */
  const events: string[] = [];
  /**
   The handler registered for each event.
   */
  const handlers: { event: PiEventName; handler: PiEventHandler }[] = [];
  return {
    events,
    handlers,
    api: {
      on(event, handler,) {
        events.push(event,);
        handlers.push({ event, handler, },);
      },
    },
  };
}

/**
 The handler the plugin registered for an event.

 @param pi - the stand-in API the plugin registered on

 @param event - the event whose handler is wanted

 @returns the handler Pi would call

 @throws when the plugin registered no handler for that event, which is what a test then asserts against
 */
function handlerOf({
  pi,
  event,
}: {
  readonly pi: StandInPi;
  readonly event: PiEventName;
},): PiEventHandler {
  /**
   The registration for that event, when there is one.
   */
  const found = pi.handlers.find(function isThatEvent(registered,) {
    return registered.event === event;
  },);
  if (found === undefined) {
    throw new Error(`the extension registered no ${event} handler`,);
  }
  return found.handler;
}

/**
 A stand-in session context that records the lines it is told.

 @param shown - where the lines go

 @returns the context Pi hands a handler

 @example
 ```ts
 const context = standInContext({ shown },);
 ```
 */
function standInContext({
  shown,
}: {
  readonly shown: AShownLine[];
},): PiExtensionContext {
  return {
    ui: {
      notify(message: string, kind: 'info' | 'warning',) {
        shown.push({ message, kind, },);
      },
    },
  };
}

/**
 The message Pi's extension runner throws when a captured context is used after the runtime was invalidated.

 Copied from `@earendil-works/pi-coding-agent` 1.10.0 `dist/core/extensions/runner.js:489` (and `agent-session.js:1098`).
 */
const STALE_CONTEXT_MESSAGE = 'This extension ctx is stale after session replacement or reload.'
  + ' Do not use a captured pi or command ctx after ctx.newSession(), ctx.fork(), ctx.switchSession(), or ctx.reload().'
  + ' For newSession, fork, and switchSession, move post-replacement work into withSession and use the ctx passed to withSession.'
  + ' For reload, do not use the old ctx after await ctx.reload().';

/**
 A stand-in session context that throws Pi's stale-context error once the session that owns it is gone.

 Pi's runner invalidates a context on reload, session replacement and disposal; every guarded read or call after that
 throws the message above (`dist/core/extensions/runner.js:489`).

 @param shown - where the lines go while the context is live

 @returns the context and the way to retire it

 @example
 ```ts
 const aging = standInContextThatAges({ shown });
 aging.retire();
 ```
 */
function standInContextThatAges({
  shown,
}: {
  readonly shown: AShownLine[];
},): {
  readonly context: PiExtensionContext;
  readonly retire: () => void;
} {
  /**
   Whether Pi has invalidated this context.
   */
  const state = { stale: false, };
  /**
   Throws as Pi's `assertActive()` does once this runtime is stale.
   */
  function assertLive(): void {
    if (state.stale)
      throw new Error(STALE_CONTEXT_MESSAGE,);
  }
  return {
    context: {
      get ui() {
        assertLive();
        return {
          notify(message: string, kind: 'info' | 'warning',) {
            assertLive();
            shown.push({ message, kind, },);
          },
        };
      },
    },
    retire() {
      state.stale = true;
    },
  };
}

/**
 An answer that arrives when the test says so, so a test can see what a session shows while the refresh is still running.

 @returns the promise the plugin awaits, and the way to answer it

 @example
 ```ts
 const delayed = anAnswerThatArrivesLater();
 ```
 */
function anAnswerThatArrivesLater(): {
  readonly promise: Promise<AnAnswer>;
  readonly answer: (value: AnAnswer) => void;
} {
  /**
   The promise and the function that settles it, which Node hands together.
   */
  const { promise, resolve: answer, } = Promise.withResolvers<AnAnswer>();
  return { promise, answer, };
}

/**
 A refresh a test hands in, which answers from a function of its own and records nothing.

 @param answer - what the refresh answers

 @returns a refresh that answers that, whatever it is asked

 @example
 ```ts
 const runRefresh = answering({ status: 0, stderr: '' });
 ```
 */
function answering({ answer, }: { readonly answer: AnAnswer; },): RunARefresh {
  return async function answerAtOnce() {
    return answer;
  };
}

/**
 Creates one empty folder for a settings fixture, under the harness's scratch root.

 @param name - what the fixture holds, so a reader of the scratch folder knows

 @returns the folder's absolute path

 @example
 ```ts
 const folder = await aFolderOfItsOwn({ name: 'settings-', });
 ```
 */
async function aFolderOfItsOwn({ name, }: { readonly name: string; },): Promise<string> {
  return mkdtemp(join(scratchRoot(), `refresh-before-load-${name}`,),);
}

/**
 A settings file that holds a text which is not JSON, for the refusal.

 @returns the folder holding it

 @example
 ```ts
 const folder = await aFolderHoldingBrokenJson();
 ```
 */
async function aFolderHoldingBrokenJson(): Promise<string> {
  /**
   The folder this fixture lives in.
   */
  const folder = await aFolderOfItsOwn({ name: 'broken-', },);
  await writeFile(settingsPathIn({ folder, },), '{ not json', { encoding: 'utf8', },);
  return folder;
}

/**
 What a promise refused with, or the sentinel when it did not refuse at all.
 */
const NO_REFUSAL: unique symbol = Symbol('the promise did not refuse',);

/**
 The value a promise refused with, which keeps a test from holding the refusal in a variable it reassigns.

 @param work - the work that is expected to refuse

 @returns what it refused with, or {@link NO_REFUSAL}

 @example
 ```ts
 const refusal = await refusalOf(async () => readSettingsOf({ settingsPath },));
 ```
 */
async function refusalOf(work: () => Promise<unknown>,): Promise<unknown> {
  try {
    await work();
    return NO_REFUSAL;
  }
  catch (error) {
    return error;
  }
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region The command it runs, and the checkout it runs it in

    describe({
      name: refreshEntryOf.name,
      children: [
        it({
          name: 'resolves the driver refresh three folders above this package',
          fn: async function testResolvesTheDriverRefresh() {
            const entry = refreshEntryOf({ entryUrl: ENTRY_URL, },);

            expect(entry,).toBe(REFRESH_ENTRY,);
          },
        },),
      ],
    },),

    describe({
      name: checkoutOf.name,
      children: [
        it({
          name: 'answers the checkout this plugin was loaded from, wherever Pi was started',
          fn: async function testAnswersTheCheckout() {
            const checkout = checkoutOf({ entryUrl: ENTRY_URL, },);

            expect(checkout,).toBe(THE_CHECKOUT,);
          },
        },),
        it({
          name: 'answers the same checkout whatever the working folder is',
          fn: async function testIgnoresTheWorkingFolder() {
            // Pi may be started anywhere: another repository, a home folder, or the root. This plugin's reach is the checkout its own
            // module sits in, which is why the refresh is handed this answer and never `process.cwd()`.
            const before = process.cwd();
            expect(checkoutOf({ entryUrl: ENTRY_URL, },),).toBe(THE_CHECKOUT,);
            expect(process.cwd(),).toBe(before,);
          },
        },),
      ],
    },),

    describe({
      name: refreshThePiPluginsBeforePiLoadsThem.name,
      children: [
        it({
          name: 'runs the refresh entry in the checkout this plugin came from, asking it to be quiet when nothing is owed',
          fn: async function testRunsTheEntry() {
            const seen: { command: string; words: readonly string[]; folder: string }[] = [];
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: ENTRY_URL,
              runRefresh: async function record(options,) {
                seen.push(options,);
                return { status: 0, stderr: '', };
              },
            },);

            expect(seen,).toHaveLength(1,);
            const [first] = seen;
            expect(first?.command,).toBe(process.execPath,);
            expect(first?.folder,).toBe(THE_CHECKOUT,);
            expect(first?.words,).toEqual([
              REFRESH_ENTRY,
              '--quiet-when-current',
            ],);
            expect(outcome.lines,).toEqual([],);
            expect(outcome.problem,).toBe('',);
            expect(outcome.rebuilt,).toBe(false,);
          },
        },),
        it({
          name: 'says what the refresh rebuilt, in its own words, and that a built file changed',
          fn: async function testKeepsTheLines() {
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },),
            },);

            expect(outcome.lines,).toEqual([A_REBUILD_LINE,],);
            expect(outcome.problem,).toBe('',);
            expect(outcome.rebuilt,).toBe(true,);
          },
        },),
        it({
          name: 'keeps a refusal line and says no built file changed',
          fn: async function testKeepsARefusal() {
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 1, stderr: `${A_REFUSAL_LINE}\n`, }, },),
            },);

            expect(outcome.lines,).toEqual([A_REFUSAL_LINE,],);
            expect(outcome.rebuilt,).toBe(false,);
          },
        },),
        it({
          name: 'says a refresh that could not be started rather than holding the start',
          fn: async function testSaysAnUnstartableRefresh() {
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: ENTRY_URL,
              runRefresh: async function refuse() {
                throw new Error('spawn /usr/bin/node ENOENT',);
              },
            },);

            expect(outcome.lines,).toEqual([],);
            expect(outcome.problem,).toContain('could not be started',);
            expect(outcome.problem,).toContain('spawn /usr/bin/node ENOENT',);
            expect(outcome.rebuilt,).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: linesOfTheAnswer.name,
      children: [
        it({
          name: 'keeps one line per thing the refresh said and drops the empty tail',
          fn: async function testKeepsOneLineEach() {
            const outcome = linesOfTheAnswer({
              answered: {
                status: 1,
                stderr: `${A_REBUILD_LINE}\n${A_REFUSAL_LINE}\n\n`,
              },
            },);

            expect(outcome.lines,).toEqual([A_REBUILD_LINE, A_REFUSAL_LINE,],);
            expect(outcome.problem,).toBe('',);
            expect(outcome.rebuilt,).toBe(false,);
          },
        },),
        it({
          name: 'says the status when the refresh exited non-zero and said nothing',
          fn: async function testSaysTheStatus() {
            const outcome = linesOfTheAnswer({ answered: { status: 2, stderr: '', }, },);

            expect(outcome.problem,).toContain('status 2',);
            expect(outcome.problem,).toContain('said nothing',);
            expect(outcome.rebuilt,).toBe(false,);
          },
        },),
        it({
          name: 'says nothing at all when the refresh was quiet and ended cleanly',
          fn: async function testSilentWhenCurrent() {
            const outcome = linesOfTheAnswer({ answered: { status: 0, stderr: '', }, },);

            expect(outcome,).toEqual({
              lines: [],
              problem: '',
              rebuilt: false,
            },);
          },
        },),
        it({
          name: 'calls a clean answer with a line a rebuild, which is the one state worth showing the person',
          fn: async function testACleanAnswerWithALineIsARebuild() {
            const outcome = linesOfTheAnswer({ answered: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },);

            expect(outcome.rebuilt,).toBe(true,);
          },
        },),
        it({
          name: 'keeps the bound a refresh exceeded as the problem, with whatever it printed before it was stopped',
          fn: async function testKeepsABoundProblem() {
            const outcome = linesOfTheAnswer({
              answered: {
                status: -1,
                stderr: `${A_REBUILD_LINE}\n`,
                problem: 'the refresh of the Pi plugins exceeded its bound of 180 seconds and was stopped',
              },
            },);

            expect(outcome.lines,).toEqual([A_REBUILD_LINE,],);
            expect(outcome.problem,).toContain('exceeded its bound',);
            expect(outcome.rebuilt,).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The command it runs, and the checkout it runs it in

    //region The line a session sees

    describe({
      name: whatTheSessionGets.name,
      children: [
        it({
          name: 'shows the refresh line when a built file changed, and adds no sentence about an older session',
          fn: async function testShowsWhatWasRebuilt() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [A_REBUILD_LINE,],
                problem: '',
                rebuilt: true,
              },
            },);

            expect(told,).toEqual({
              message: A_REBUILD_LINE,
              kind: 'rebuilt',
            },);
          },
        },),
        it({
          name: 'shows nothing for a refusal, which the log hears about instead',
          fn: async function testShowsNothingForARefusal() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [A_REFUSAL_LINE,],
                problem: '',
                rebuilt: false,
              },
            },);

            expect(told,).toEqual({ kind: 'nothing', },);
          },
        },),
        it({
          name: 'shows nothing when the refresh reported a problem',
          fn: async function testShowsNothingForAProblem() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [],
                problem: 'the refresh of the Pi plugins ended with status 1 and said nothing',
                rebuilt: false,
              },
            },);

            expect(told,).toEqual({ kind: 'nothing', },);
          },
        },),
        it({
          name: 'shows nothing when every built file was already current',
          fn: async function testShowsNothing() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [],
                problem: '',
                rebuilt: false,
              },
            },);

            expect(told.kind,).toBe('nothing',);
          },
        },),
      ],
    },),

    describe({
      name: factoryOf.name,
      children: [
        it({
          name: 'registers the two session handlers and awaits the refresh in its factory',
          fn: async function testRegistersAndAwaits() {
            const pi = standInPi();
            const delayed = anAnswerThatArrivesLater();
            /**
             Resolves once the refresh was started.
             */
            const started = Promise.withResolvers<void>();
            const state = { resolved: false, };
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function record() {
                started.resolve();
                return await delayed.promise;
              },
            },);
            const pending = factory(pi.api,);
            expect(pending,).toBeInstanceOf(Promise,);
            void pending.then(function markResolved() {
              state.resolved = true;
              return state.resolved;
            },);
            await started.promise;
            expect(state.resolved,).toBe(false,);
            expect(pi.events,).toEqual(['session_start', 'session_shutdown',],);
            delayed.answer({ status: 0, stderr: '', },);
            await pending;
            expect(state.resolved,).toBe(true,);
          },
        },),
        it({
          name: 'shows the refresh line once on session_start when a built file changed, without reloading Pi',
          fn: async function testShowsTheRebuiltLine() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            /**
             Every line the failure log heard, which must be none.
             */
            const logged: string[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },),
              log: function record(line,) {
                logged.push(line,);
              },
            },);
            await factory(pi.api,);

            const onSessionStart = handlerOf({
              pi,
              event: 'session_start',
            },);
            onSessionStart({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
            },),);
            onSessionStart({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
            },),);

            expect(shown,).toEqual([{
              message: A_REBUILD_LINE,
              kind: 'info',
            },],);
            expect(logged,).toEqual([],);
            expect(pi.events,).toEqual(['session_start', 'session_shutdown',],);
          },
        },),
        it({
          name: 'shows nothing and logs nothing when every built file was current',
          fn: async function testSilentWhenCurrent() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const logged: string[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: '', }, },),
              log: function record(line,) {
                logged.push(line,);
              },
            },);
            await factory(pi.api,);
            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
            },),);

            expect(shown,).toEqual([],);
            expect(logged,).toEqual([],);
          },
        },),
        it({
          name: 'logs a refusal and shows nothing in the session',
          fn: async function testLogsARefusal() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const logged: string[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 1, stderr: `${A_REFUSAL_LINE}\n`, }, },),
              log: function record(line,) {
                logged.push(line,);
              },
            },);
            await factory(pi.api,);
            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
            },),);

            expect(logged,).toEqual([A_REFUSAL_LINE,],);
            expect(shown,).toEqual([],);
          },
        },),
        it({
          name: 'logs a refresh that could not be started and still registers its handlers and resolves',
          fn: async function testLogsAnUnstartableRefresh() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const logged: string[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function refuse() {
                throw new Error('spawn /usr/bin/node ENOENT',);
              },
              log: function record(line,) {
                logged.push(line,);
              },
            },);
            await factory(pi.api,);
            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
            },),);

            expect(logged,).toHaveLength(1,);
            expect(logged[0],).toContain('could not be started',);
            expect(logged[0],).toContain('spawn /usr/bin/node ENOENT',);
            expect(shown,).toEqual([],);
            expect(pi.events,).toEqual(['session_start', 'session_shutdown',],);
          },
        },),
        it({
          name: 'logs a refresh that exceeded its bound and goes on with the builds that exist',
          fn: async function testLogsABoundFailure() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const logged: string[] = [];
            const boundProblem = 'the refresh of the Pi plugins exceeded its bound of 180 seconds and was stopped';
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({
                answer: {
                  status: -1,
                  stderr: '',
                  problem: boundProblem,
                },
              },),
              log: function record(line,) {
                logged.push(line,);
              },
            },);
            await factory(pi.api,);
            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
            },),);

            expect(logged,).toEqual([boundProblem,],);
            expect(shown,).toEqual([],);
          },
        },),
        it({
          name: 'logs a refresh that exited without a word and says its status',
          fn: async function testLogsSilentFailure() {
            const pi = standInPi();
            const logged: string[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 2, stderr: '', }, },),
              log: function record(line,) {
                logged.push(line,);
              },
            },);
            await factory(pi.api,);

            expect(logged,).toHaveLength(1,);
            expect(logged[0],).toContain('status 2',);
            expect(logged[0],).toContain('said nothing',);
          },
        },),
        it({
          name: 'drops a rebuilt line when the session context turns stale before it is shown',
          fn: async function testDropsAStaleLine() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const aged = standInContextThatAges({ shown, },);
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },),
              log: function record() {},
            },);
            await factory(pi.api,);
            aged.retire();

            expect(function callTheStaleHandler() {
              handlerOf({
                pi,
                event: 'session_start',
              },)({ type: 'session_start', reason: 'startup', }, aged.context,);
            },).not.toThrow();
            expect(shown,).toEqual([],);
          },
        },),
        it({
          name: 'starts no local write when Pi reloads the session',
          fn: async function testNoLocalWriteOnReload() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const started: string[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: '', }, },),
              runFileEnforcer: async function record() {
                started.push('a local write',);
                return { ran: true, status: 0, stdout: '', stderr: '', };
              },
              log: function record() {},
            },);
            await factory(pi.api,);
            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'reload', }, standInContext({
              shown,
            },),);
            await Promise.resolve();

            expect(started,).toEqual([],);
            expect(shown,).toEqual([],);
          },
        },),
        it({
          name: 'is what Pi loads by default, with a factory that takes the extension API and returns a promise',
          fn: async function testTheDefaultFactory() {
            expect(typeof factoryDefault,).toBe('function',);
            expect(factoryDefault.name,).toBe('refreshBeforeLoad',);
            expect(factoryDefault.length,).toBe(1,);
          },
        },),
      ],
    },),

    //endregion The line a session sees

    //region Where it has to sit in the settings

    describe({
      name: settingsFolderOf.name,
      children: [
        it({
          name: 'follows the variable Pi reads its configuration folder from',
          fn: async function testFollowsTheVariable() {
            const folder = settingsFolderOf({
              environment: { PI_CODING_AGENT_DIR: '/a/pi/agent', },
              home: '/fixture/homedir',
            },);

            expect(folder,).toBe('/a/pi/agent',);
          },
        },),
        it({
          name: 'falls back to the account home Pi keeps its folder in',
          fn: async function testFallsBackToTheHome() {
            const folder = settingsFolderOf({ environment: {}, home: '/fixture/homedir', },);

            expect(folder,).toBe('/fixture/homedir/.pi/agent',);
          },
        },),
        it({
          name: 'treats an empty folder variable as one that names nothing',
          fn: async function testEmptyVariable() {
            const folder = settingsFolderOf({
              environment: { PI_CODING_AGENT_DIR: '', },
              home: '/fixture/homedir',
            },);

            expect(folder,).toBe('/fixture/homedir/.pi/agent',);
          },
        },),
      ],
    },),

    describe({
      name: settingsPathIn.name,
      children: [
        it({
          name: 'names the settings file of a folder',
          fn: async function testNamesTheFile() {
            expect(settingsPathIn({ folder: '/a/pi/agent', },),).toBe('/a/pi/agent/settings.json',);
          },
        },),
      ],
    },),

    describe({
      name: extensionsIn.name,
      children: [
        it({
          name: 'keeps the entries that are text',
          fn: async function testKeepsText() {
            const listed = extensionsIn({
              settings: {
                extensions: [
                  '/plugin',
                  7,
                  null,
                ],
              },
            },);

            expect(listed,).toEqual(['/plugin',],);
          },
        },),
        it({
          name: 'answers an empty list when the settings name none',
          fn: async function testAnswersEmpty() {
            expect(extensionsIn({ settings: {}, },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: comparablePathOf.name,
      children: [
        it({
          name: 'resolves a trailing separator away',
          fn: async function testDropsTheSeparator() {
            expect(comparablePathOf({ path: '/plugin/', },),).toBe('/plugin',);
          },
        },),
        it({
          name: 'resolves a relative path against the working folder',
          fn: async function testResolvesRelative() {
            expect(comparablePathOf({ path: 'plugin', },),).toBe(join(process.cwd(), 'plugin',),);
          },
        },),
        it({
          name: 'leaves the root alone',
          fn: async function testKeepsTheRoot() {
            expect(comparablePathOf({ path: '/', },),).toBe('/',);
          },
        },),
      ],
    },),

    describe({
      name: positionOf.name,
      children: [
        it({
          name: 'counts from zero and answers a position no list holds for an entry that is not there',
          fn: async function testPositions() {
            expect(positionOf({ extensions: [ANOTHER_PLUGIN, PLUGIN_FOLDER,], path: PLUGIN_FOLDER, },),).toBe(1,);
            expect(positionOf({ extensions: [ANOTHER_PLUGIN,], path: PLUGIN_FOLDER, },),).toBe(-1,);
          },
        },),
      ],
    },),

    describe({
      name: isTheFirstExtension.name,
      children: [
        it({
          name: 'is true only for the first entry',
          fn: async function testOnlyTheFirst() {
            expect(isTheFirstExtension({ extensions: [PLUGIN_FOLDER, ANOTHER_PLUGIN,], path: PLUGIN_FOLDER, },),).toBe(true,);
            expect(isTheFirstExtension({ extensions: [ANOTHER_PLUGIN, PLUGIN_FOLDER,], path: PLUGIN_FOLDER, },),).toBe(false,);
          },
        },),
        it({
          name: 'is false for a settings file that names no extension',
          fn: async function testEmpty() {
            expect(isTheFirstExtension({ extensions: [], path: PLUGIN_FOLDER, },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: withTheExtensionFirst.name,
      children: [
        it({
          name: 'puts the folder first and names it once',
          fn: async function testPutsItFirst() {
            const listed = withTheExtensionFirst({
              extensions: [ANOTHER_PLUGIN, PLUGIN_FOLDER,],
              path: PLUGIN_FOLDER,
            },);

            expect(listed,).toEqual([PLUGIN_FOLDER, ANOTHER_PLUGIN,],);
          },
        },),
        it({
          name: 'keeps the other entries in order',
          fn: async function testKeepsTheOrder() {
            const listed = withTheExtensionFirst({
              extensions: ['/a', '/b', '/c',],
              path: PLUGIN_FOLDER,
            },);

            expect(listed,).toEqual([PLUGIN_FOLDER, '/a', '/b', '/c',],);
          },
        },),
        it({
          name: 'answers the same list when the folder is already first',
          fn: async function testAlreadyFirst() {
            const listed = withTheExtensionFirst({ extensions: [PLUGIN_FOLDER,], path: PLUGIN_FOLDER, },);

            expect(listed,).toEqual([PLUGIN_FOLDER,],);
          },
        },),
      ],
    },),

    describe({
      name: withoutTheExtension.name,
      children: [
        it({
          name: 'takes the folder out and keeps the rest',
          fn: async function testTakesItOut() {
            const listed = withoutTheExtension({
              extensions: [PLUGIN_FOLDER, ANOTHER_PLUGIN,],
              path: PLUGIN_FOLDER,
            },);

            expect(listed,).toEqual([ANOTHER_PLUGIN,],);
          },
        },),
        it({
          name: 'answers the same list when the folder is not there',
          fn: async function testNotThere() {
            expect(withoutTheExtension({ extensions: ['/a',], path: PLUGIN_FOLDER, },),).toEqual(['/a',],);
          },
        },),
      ],
    },),

    //endregion Where it has to sit in the settings

    //region Reading and writing the settings file

    describe({
      name: readSettingsOf.name,
      children: [
        it({
          name: 'answers an empty object for a settings file that is not there',
          fn: async function testAbsent() {
            const folder = await aFolderOfItsOwn({ name: 'absent-', },);

            const settings = await readSettingsOf({ settingsPath: settingsPathIn({ folder, },), },);

            expect(settings,).toEqual({},);
          },
        },),
        it({
          name: 'reads what the file holds',
          fn: async function testReads() {
            const folder = await aFolderOfItsOwn({ name: 'held-', },);
            const settingsPath = settingsPathIn({ folder, },);
            await writeFile(settingsPath, '{"extensions":["/a"]}\n', { encoding: 'utf8', },);

            const settings = await readSettingsOf({ settingsPath, },);

            expect(settings,).toEqual({ extensions: ['/a',], },);
          },
        },),
        it({
          name: 'refuses a file that is not JSON rather than overwriting it',
          fn: async function testRefusesBrokenJson() {
            const folder = await aFolderHoldingBrokenJson();
            const settingsPath = settingsPathIn({ folder, },);
            const refusal = await refusalOf(async function readTheBrokenFile() {
              await readSettingsOf({ settingsPath, },);
            },);

            expect(refusal,).toBeInstanceOf(SettingsFileUnreadableError,);
            expect((refusal as Error).message,).toContain(settingsPath,);
            expect((refusal as Error).message,).toContain('Nothing was written',);
          },
        },),
        it({
          name: 'refuses a file whose top level is not an object',
          fn: async function testRefusesAList() {
            const folder = await aFolderOfItsOwn({ name: 'list-', },);
            const settingsPath = settingsPathIn({ folder, },);
            await writeFile(settingsPath, '[]\n', { encoding: 'utf8', },);
            const refusal = await refusalOf(async function readTheList() {
              await readSettingsOf({ settingsPath, },);
            },);

            expect(refusal,).toBeInstanceOf(SettingsFileUnreadableError,);
            expect((refusal as Error).message,).toContain('no JSON object',);
          },
        },),
      ],
    },),

    describe({
      name: writeSettingsOf.name,
      children: [
        it({
          name: 'creates the folder and writes the settings as JSON',
          fn: async function testWrites() {
            const folder = await aFolderOfItsOwn({ name: 'written-', },);
            const settingsPath = settingsPathIn({ folder: join(folder, 'agent',), },);

            await writeSettingsOf({ settingsPath, settings: { extensions: [PLUGIN_FOLDER,], }, },);

            const written = await readFile(settingsPath, { encoding: 'utf8', },);
            expect(JSON.parse(written,),).toEqual({ extensions: [PLUGIN_FOLDER,], },);
            expect(written.endsWith('\n',),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion Reading and writing the settings file

  ],
},);
