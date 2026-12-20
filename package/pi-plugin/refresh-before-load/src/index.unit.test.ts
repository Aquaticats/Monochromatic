/**
 The refresh after a session begins: what it runs, where it runs it, what it says, and when it reloads Pi's extensions.

 The refresh itself is the driver's by-hand command, tested in that package. What is tested here is the part only this plugin can get
 wrong: the checkout the command is resolved from, the words it is given, the state a session is told about, the reload that a rebuilt
 file owes, the reason that must start no refresh at all, and the settings entry that decides whether this plugin is seen before the
 plugins it rebuilds.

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
  setImmediate as waitForTheMicrotasks,
} from 'node:timers/promises';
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
  RELOAD_COMMAND,
  settingsFolderOf,
  settingsPathIn,
  SettingsFileUnreadableError,
  whatTheSessionGets,
  withTheExtensionFirst,
  withoutTheExtension,
  writeSettingsOf,
  type AnswerOfARefresh,
  type PiCommandContext,
  type PiCommandHandler,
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
 A stand-in Pi extension API that records what the plugin registers and sends, and hands it no session.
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

  /**
   The commands the plugin registered, by the name a person types after the slash.
   */
  readonly commands: ReadonlyMap<string, {
    readonly description: string;
    readonly handler: PiCommandHandler;
  }>;

  /**
   The messages the plugin sent to the session, in the order it sent them.
   */
  readonly sent: readonly {
    readonly content: string;
    readonly expandPromptTemplates: boolean;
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
 Builds a stand-in Pi API that records what the plugin registers, what it sends, and nothing else.

 @returns the API, the events, the handlers, the commands and the messages it sent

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
  /**
   The commands the plugin registered.
   */
  const commands = new Map<string, { description: string; handler: PiCommandHandler }>();
  /**
   The messages the plugin sent.
   */
  const sent: { content: string; expandPromptTemplates: boolean }[] = [];
  return {
    events,
    handlers,
    commands,
    sent,
    api: {
      on(event, handler,) {
        events.push(event,);
        handlers.push({ event, handler, },);
      },
      registerCommand(name, options,) {
        commands.set(
          name,
          options,
        );
      },
      sendUserMessage(content, options,) {
        sent.push({
          content,
          expandPromptTemplates: options?.expandPromptTemplates === true,
        },);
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
 The command the plugin registered, which is the one that reaches `ctx.reload()`.

 @param pi - the stand-in API the plugin registered on

 @returns the command's handler and the line Pi lists beside it

 @throws when no such command was registered
 */
function reloadCommandOf({ pi, }: { readonly pi: StandInPi; },): {
  readonly description: string;
  readonly handler: PiCommandHandler;
} {
  /**
   The command under the name this plugin documents.
   */
  const found = pi.commands.get(RELOAD_COMMAND,);
  if (found === undefined) {
    throw new Error(`the extension registered no ${RELOAD_COMMAND} command`,);
  }
  return found;
}

/**
 A stand-in session context that records the lines it is told and answers whether the agent is idle.

 @param shown - where the lines go

 @param idle - what the context answers to `isIdle()`, which is what decides when a reload is sent

 @returns the context Pi hands a handler

 @example
 ```ts
 const context = standInContext({ shown, idle: true },);
 ```
 */
function standInContext({
  shown,
  idle,
}: {
  readonly shown: AShownLine[];
  readonly idle: boolean;
},): PiExtensionContext {
  return {
    isIdle() {
      return idle;
    },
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

 @param idle - what the live context answers to `isIdle()`

 @param mode - the Pi mode the context belongs to, `--print` or RPC

 @returns the context and the way to retire it

 @example
 ```ts
 const aging = standInContextThatAges({ shown, idle: true, mode: 'print' });
 aging.retire();
 ```
 */
function standInContextThatAges({
  shown,
  idle,
  mode,
}: {
  readonly shown: AShownLine[];
  readonly idle: boolean;
  readonly mode: 'print' | 'rpc';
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
      mode,
      get ui() {
        assertLive();
        return {
          notify(message: string, kind: 'info' | 'warning',) {
            assertLive();
            shown.push({ message, kind, },);
          },
        };
      },
      isIdle() {
        assertLive();
        return idle;
      },
    },
    retire() {
      state.stale = true;
    },
  };
}

/**
 A stand-in command context, which is the one Pi hands a command handler and the only one that can reload.

 @param reloaded - how many times the session was asked to reload

 @returns the context, whose reload counts itself and does nothing else

 @example
 ```ts
 const context = standInCommandContext({ reloaded });
 ```
 */
function standInCommandContext({ reloaded, }: { readonly reloaded: { count: number }; },): PiCommandContext {
  return {
    isIdle() {
      return true;
    },
    async reload() {
      reloaded.count += 1;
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
          name: 'calls a clean answer with a line a rebuild, which is the one state that reloads a session',
          fn: async function testACleanAnswerWithALineIsARebuild() {
            const outcome = linesOfTheAnswer({ answered: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },);

            expect(outcome.rebuilt,).toBe(true,);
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
          name: 'shows what was rebuilt, and what this session keeps of its code, as information a session owes a reload for',
          fn: async function testShowsWhatWasRebuilt() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [A_REBUILD_LINE,],
                problem: '',
                rebuilt: true,
              },
            },);

            expect(told.kind,).toBe('rebuilt',);
            // The refresh's own sentence is about a start. This session is not one: it imported every plugin before its
            // `session_start` fired, and Pi 1.7.0 does not import a built module again on a reload.
            const [first, second, ...rest] = told.kind === 'nothing' ? [] : told.message.split('\n',);
            expect(first,).toBe(A_REBUILD_LINE,);
            expect(second,).toContain('this session runs the older files',);
            expect(second,).toContain('a Pi started now runs the rebuilt ones',);
            expect(rest,).toEqual([],);
          },
        },),
        it({
          name: 'shows a refusal line as a refusal, which reloads nothing',
          fn: async function testShowsARefusal() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [A_REFUSAL_LINE,],
                problem: '',
                rebuilt: false,
              },
            },);

            expect(told,).toEqual({
              message: A_REFUSAL_LINE,
              kind: 'refused',
            },);
          },
        },),
        it({
          name: 'shows what went wrong as a refusal',
          fn: async function testShowsAProblem() {
            const told = whatTheSessionGets({
              outcome: {
                lines: [],
                problem: 'the refresh of the Pi plugins ended with status 1 and said nothing',
                rebuilt: false,
              },
            },);

            expect(told.kind,).toBe('refused',);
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
          name: 'registers the reload command and the three handlers, and starts no refresh of its own',
          fn: async function testRegistersAndStartsNothing() {
            const pi = standInPi();
            /**
             How many refreshes were started.
             */
            const started: string[] = [];

            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function record() {
                started.push('a refresh',);
                return { status: 0, stderr: '', };
              },
            },);
            /**
             What Pi gets back from the factory, which it awaits before it continues starting.
             */
            const returned: unknown = factory(pi.api,);

            expect(returned,).toBeUndefined();
            expect(started,).toHaveLength(0,);
            expect(pi.events,).toEqual(['session_start', 'agent_settled', 'session_shutdown',],);
            expect([...pi.commands.keys(),],).toEqual([RELOAD_COMMAND,],);
          },
        },),
        it({
          name: 'starts the refresh when a session begins, and returns before the refresh answers',
          fn: async function testStartsWithoutWaiting() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const delayed = anAnswerThatArrivesLater();
            /**
             What the refresh was asked, in the order the plugin asked it.
             */
            const asked: { readonly folder: string }[] = [];

            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function holdTheAnswer(options,) {
                asked.push({ folder: options.folder, },);
                return await delayed.promise;
              },
            },);
            factory(pi.api,);

            /**
             What the handler returns to Pi, which waits for it.
             */
            const returned: unknown = handlerOf({
              pi,
              event: 'session_start',
            },)({
              type: 'session_start',
              reason: 'startup',
            }, standInContext({
              shown,
              idle: true,
            },),);

            expect(returned,).toBeUndefined();
            expect(asked,).toHaveLength(1,);
            expect(asked[0]?.folder,).toBe(THE_CHECKOUT,);
            expect(shown,).toHaveLength(0,);
            expect(pi.sent,).toHaveLength(0,);

            delayed.answer({ status: 0, stderr: '', },);
            await waitForTheMicrotasks();

            expect(shown,).toHaveLength(0,);
            expect(pi.sent,).toHaveLength(0,);
          },
        },),
        it({
          name: 'shows the refresh line and sends the reload command when a built file changed',
          fn: async function testShowsAndReloads() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },),
            },);
            factory(pi.api,);

            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
              idle: true,
            },),);
            await waitForTheMicrotasks();

            expect(shown,).toHaveLength(1,);
            expect(shown[0]?.kind,).toBe('info',);
            expect(shown[0]?.message.split('\n',)[0],).toBe(A_REBUILD_LINE,);
            expect(pi.sent,).toEqual([{
              content: `/${RELOAD_COMMAND}`,
              expandPromptTemplates: true,
            },],);
          },
        },),
        it({
          name: 'shows nothing and sends no reload when every built file was current',
          fn: async function testSilentWhenCurrent() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: '', }, },),
            },);
            factory(pi.api,);

            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
              idle: true,
            },),);
            await waitForTheMicrotasks();

            expect(shown,).toHaveLength(0,);
            expect(pi.sent,).toHaveLength(0,);
          },
        },),
        it({
          name: 'shows a refusal once as a warning, and sends no reload',
          fn: async function testShowsARefusalWithoutReloading() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 1, stderr: `${A_REFUSAL_LINE}\n`, }, },),
            },);
            factory(pi.api,);

            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
              idle: true,
            },),);
            await waitForTheMicrotasks();

            expect(shown,).toEqual([{
              message: A_REFUSAL_LINE,
              kind: 'warning',
            },],);
            expect(pi.sent,).toHaveLength(0,);
          },
        },),
        it({
          name: 'keeps the reload for the next settle when the agent is running, and sends it once there',
          fn: async function testWaitsForTheAgentToSettle() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },),
            },);
            factory(pi.api,);

            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
              idle: false,
            },),);
            await waitForTheMicrotasks();

            expect(shown,).toHaveLength(1,);
            expect(pi.sent,).toHaveLength(0,);

            /**
             The settled handler, which Pi calls once the agent has nothing left to run.
             */
            const settled = handlerOf({
              pi,
              event: 'agent_settled',
            },);
            settled({ type: 'agent_settled', aborted: false, }, standInContext({
              shown,
              idle: true,
            },),);
            settled({ type: 'agent_settled', aborted: false, }, standInContext({
              shown,
              idle: true,
            },),);

            expect(pi.sent,).toHaveLength(1,);
            expect(pi.sent[0]?.content,).toBe(`/${RELOAD_COMMAND}`,);
          },
        },),
        it({
          name: 'starts no refresh when Pi reloads the session, which is the guard against a reload loop',
          fn: async function testNoRefreshOnAReload() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            /**
             How many refreshes the plugin started.
             */
            const started: AnAnswer[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function record() {
                started.push({ status: 0, stderr: '', },);
                return { status: 0, stderr: '', };
              },
            },);
            factory(pi.api,);

            /**
             The session_start handler, which a reload calls again with its own reason.
             */
            const onSessionStart = handlerOf({
              pi,
              event: 'session_start',
            },);
            onSessionStart({ type: 'session_start', reason: 'startup', }, standInContext({
              shown,
              idle: true,
            },),);
            await waitForTheMicrotasks();
            onSessionStart({ type: 'session_start', reason: 'reload', }, standInContext({
              shown,
              idle: true,
            },),);
            await waitForTheMicrotasks();

            expect(started,).toHaveLength(1,);
            expect(shown,).toHaveLength(0,);
            expect(pi.sent,).toHaveLength(0,);
          },
        },),
        it({
          name: 'starts a refresh for a session that is resumed or forked, which is not a reload',
          fn: async function testStartsForANewSession() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: '', }, },),
            },);
            factory(pi.api,);

            for (const reason of ['startup', 'new', 'resume', 'fork',]) {
              handlerOf({
                pi,
                event: 'session_start',
              },)({ type: 'session_start', reason, }, standInContext({
                shown,
                idle: true,
              },),);
            }
            await waitForTheMicrotasks();

            expect(pi.sent,).toHaveLength(0,);
            expect(shown,).toHaveLength(0,);
          },
        },),
        it({
          name: 'reloads Pi\'s extensions when the command it registers runs',
          fn: async function testTheCommandReloads() {
            const pi = standInPi();
            const factory = factoryOf({ entryUrl: ENTRY_URL, },);
            factory(pi.api,);

            /**
             How many times the session was asked to reload.
             */
            const reloaded = { count: 0, };
            /**
             The command the plugin registered.
             */
            const command = reloadCommandOf({ pi, },);
            await command.handler('', standInCommandContext({ reloaded, },),);

            expect(reloaded.count,).toBe(1,);
            expect(command.description,).toContain('Reload',);
          },
        },),
        it({
          name: 'shows a line only where a session has a UI, and still reloads a rebuilt file',
          fn: async function testNoUi() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: answering({ answer: { status: 0, stderr: `${A_REBUILD_LINE}\n`, }, },),
            },);
            factory(pi.api,);

            // A session Pi started with no UI hands its handler a context with no `ui` at all, and one that says nothing about whether
            // the agent is idle. The line has nowhere to go, and the reload waits for the settle that says the agent has stopped.
            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, {},);
            await waitForTheMicrotasks();

            expect(shown,).toHaveLength(0,);
            expect(pi.sent,).toHaveLength(0,);

            handlerOf({
              pi,
              event: 'agent_settled',
            },)({ type: 'agent_settled', aborted: false, }, standInContext({
              shown,
              idle: true,
            },),);

            expect(pi.sent,).toEqual([{
              content: `/${RELOAD_COMMAND}`,
              expandPromptTemplates: true,
            },],);
          },
        },),
        it({
          name: 'drops a pending refresh answer in --print mode when its context turns stale before Pi\'s next event',
          fn: async function testPrintDisposalDoesNotUseStaleContext() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const delayed = anAnswerThatArrivesLater();
            const aged = standInContextThatAges({
              shown,
              idle: true,
              mode: 'print',
            },);
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function holdTheAnswer() {
                return await delayed.promise;
              },
            },);
            factory(pi.api,);

            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, aged.context,);
            aged.retire();
            delayed.answer({ status: 0, stderr: `${A_REBUILD_LINE}\n`, },);
            await waitForTheMicrotasks();

            expect(shown,).toEqual([],);
            expect(pi.sent,).toEqual([],);
          },
        },),
        it({
          name: 'forgets the live session on session_shutdown, so a later refresh answer is dropped',
          fn: async function testSessionShutdownDropsTheAnswer() {
            const pi = standInPi();
            const shown: AShownLine[] = [];
            const delayed = anAnswerThatArrivesLater();
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function holdTheAnswer() {
                return await delayed.promise;
              },
            },);
            factory(pi.api,);
            const context = standInContext({
              shown,
              idle: true,
            },);

            handlerOf({
              pi,
              event: 'session_start',
            },)({ type: 'session_start', reason: 'startup', }, context,);
            handlerOf({
              pi,
              event: 'session_shutdown',
            },)({ type: 'session_shutdown', reason: 'quit', }, context,);
            delayed.answer({ status: 0, stderr: `${A_REBUILD_LINE}\n`, },);
            await waitForTheMicrotasks();

            expect(shown,).toEqual([],);
            expect(pi.sent,).toEqual([],);
          },
        },),
        it({
          name: 'shows a pending refresh answer on the fresh context Pi hands a reload in RPC mode, not the stale one',
          fn: async function testReloadUsesFreshContext() {
            const pi = standInPi();
            const shownBefore: AShownLine[] = [];
            const shownAfter: AShownLine[] = [];
            const delayed = anAnswerThatArrivesLater();
            const oldSession = standInContextThatAges({
              shown: shownBefore,
              idle: true,
              mode: 'rpc',
            },);
            const freshSession = standInContextThatAges({
              shown: shownAfter,
              idle: true,
              mode: 'rpc',
            },);
            const factory = factoryOf({
              entryUrl: ENTRY_URL,
              runRefresh: async function holdTheAnswer() {
                return await delayed.promise;
              },
            },);
            factory(pi.api,);

            /**
             The session_start handler Pi calls again for a reload.
             */
            const onSessionStart = handlerOf({
              pi,
              event: 'session_start',
            },);
            onSessionStart({ type: 'session_start', reason: 'startup', }, oldSession.context,);
            onSessionStart({ type: 'session_start', reason: 'reload', }, freshSession.context,);
            oldSession.retire();
            delayed.answer({ status: 0, stderr: `${A_REBUILD_LINE}\n`, },);
            await waitForTheMicrotasks();

            expect(shownBefore,).toEqual([],);
            expect(shownAfter,).toHaveLength(1,);
            expect(shownAfter[0]?.kind,).toBe('info',);
            expect(shownAfter[0]?.message.split('\n',)[0],).toBe(A_REBUILD_LINE,);
            expect(pi.sent,).toEqual([{
              content: `/${RELOAD_COMMAND}`,
              expandPromptTemplates: true,
            },],);
          },
        },),
        it({
          name: 'is what Pi loads by default, and returns at once',
          fn: async function testTheDefaultFactory() {
            expect(typeof factoryDefault,).toBe('function',);
            expect(factoryDefault.name,).toBe('refreshBeforeLoad',);
            expect(factoryDefault.length,).toBe(1,);

            /**
             What Pi gets back from the factory it loads, which it awaits before it continues starting.
             */
            const returned: unknown = factoryDefault(standInPi().api,);

            expect(returned,).toBeUndefined();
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
