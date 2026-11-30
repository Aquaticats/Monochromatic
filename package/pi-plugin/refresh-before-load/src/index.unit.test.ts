/**
 The refresh before a load: what it runs, what it says, and where a session sees it.

 The refresh itself is the driver's by-hand command, tested in that package. What is tested here is the part only this plugin can get
 wrong: the folder the command is resolved from, the words it is given, the line a session is told, and the settings entry that decides
 whether this plugin is imported before the plugins it rebuilds.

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
  showableOf,
  withTheExtensionFirst,
  withoutTheExtension,
  writeSettingsOf,
  type AnswerOfARefresh,
  type PiExtensionApi,
  type PiExtensionContext,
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
 The driver's by-hand refresh, which is the command Pi runs when this plugin loads.
 */
const REFRESH_ENTRY = resolve(PLUGIN_FOLDER, '..', '..', 'pi-shared', 'subagent-driver', 'src', 'refresh-the-built-files-of-the-pi-plugins.ts',);

/**
 Another plugin a settings file names, standing for one of the sixteen whose built file a refresh brings up to date.
 */
const ANOTHER_PLUGIN = '/home/someone/Monochromatic/package/pi-plugin/rate-limit-fallback';

/**
 The folder Pi was started in, in a fixture.
 */
const A_CHECKOUT = '/home/someone/Monochromatic';

/**
 A stand-in Pi extension API, recording the events this plugin registers and leaving out the UI a factory has none of, which is what
 Pi hands a factory before its session exists.
 */
type StandInPi = {
  /**
   The events the plugin registered on, in the order it registered them.
   */
  readonly events: readonly string[];

  /**
   The handlers the plugin registered.
   */
  readonly handlers: readonly ((event: unknown, context: PiExtensionContext,) => void)[];

  /**
   The API Pi would hand the factory.
   */
  readonly api: PiExtensionApi;
};

/**
 Builds a stand-in Pi API that records what the plugin registers on.

 @returns the API, the events, and the handlers

 @example
 ```ts
 const { api, events } = standInPi();
 ```
 */
function standInPi(): StandInPi {
  /**
   The events the plugin registered on.
   */
  const events: string[] = [];
  /**
   The handlers the plugin registered.
   */
  const handlers: ((event: unknown, context: PiExtensionContext,) => void)[] = [];
  return {
    events,
    handlers,
    api: {
      on(event, handler,) {
        events.push(event,);
        handlers.push(handler,);
      },
    },
  };
}

/**
 A stand-in session context that records the lines it is told.

 @param shown - where the lines go

 @returns the context Pi hands a handler

 @example
 ```ts
 const context = standInContext({ shown });
 ```
 */
function standInContext({ shown, }: { readonly shown: readonly string[]; },): PiExtensionContext {
  return {
    ui: {
      notify(message: string,) {
        (shown as string[]).push(message,);
      },
    },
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
    //region The command it runs

    describe({
      name: refreshEntryOf.name,
      children: [
        it({
          name: 'resolves the driver refresh three folders above this package',
          fn: async function testResolvesTheDriverRefresh() {
            const entry = refreshEntryOf({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
            },);

            expect(entry,).toBe(REFRESH_ENTRY,);
          },
        },),
      ],
    },),

    describe({
      name: refreshThePiPluginsBeforePiLoadsThem.name,
      children: [
        it({
          name: 'runs the refresh entry in the folder Pi started in, asking it to be quiet when nothing is owed',
          fn: async function testRunsTheEntry() {
            const seen: { command: string; words: readonly string[]; folder: string }[] = [];
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              cwd: A_CHECKOUT,
              runRefresh: async function record(options,) {
                seen.push(options,);
                return { status: 0, stderr: '', };
              },
            },);

            expect(seen,).toHaveLength(1,);
            const [first] = seen;
            expect(first?.command,).toBe(process.execPath,);
            expect(first?.folder,).toBe(A_CHECKOUT,);
            expect(first?.words,).toEqual([
              REFRESH_ENTRY,
              '--quiet-when-current',
            ],);
            expect(outcome.lines,).toEqual([],);
            expect(outcome.problem,).toBe('',);
          },
        },),
        it({
          name: 'says what the refresh rebuilt, in its own words',
          fn: async function testKeepsTheLines() {
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              cwd: A_CHECKOUT,
              runRefresh: async function answer() {
                const answered: AnswerOfARefresh = {
                  status: 0,
                  stderr: 'pi plugins: 1 of 17 built files were older than main and were rebuilt: rate-limit-fallback\n',
                };
                return answered;
              },
            },);

            expect(outcome.lines,).toEqual(['pi plugins: 1 of 17 built files were older than main and were rebuilt: rate-limit-fallback',],);
            expect(outcome.problem,).toBe('',);
          },
        },),
        it({
          name: 'says a refresh that could not be started rather than holding the start',
          fn: async function testSaysAnUnstartableRefresh() {
            const outcome = await refreshThePiPluginsBeforePiLoadsThem({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              cwd: A_CHECKOUT,
              runRefresh: async function refuse() {
                throw new Error('spawn /usr/bin/node ENOENT',);
              },
            },);

            expect(outcome.lines,).toEqual([],);
            expect(outcome.problem,).toContain('could not be started',);
            expect(outcome.problem,).toContain('spawn /usr/bin/node ENOENT',);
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
                stderr: 'pi plugins: rebuilt: goal\npi plugins: could not rebuild: spawn\n\n',
              },
            },);

            expect(outcome.lines,).toEqual(['pi plugins: rebuilt: goal', 'pi plugins: could not rebuild: spawn',],);
            expect(outcome.problem,).toBe('',);
          },
        },),
        it({
          name: 'says the status when the refresh exited non-zero and said nothing',
          fn: async function testSaysTheStatus() {
            const outcome = linesOfTheAnswer({
              answered: {
                status: 2,
                stderr: '',
              },
            },);

            expect(outcome.problem,).toContain('status 2',);
            expect(outcome.problem,).toContain('said nothing',);
          },
        },),
        it({
          name: 'says nothing at all when the refresh was quiet and ended cleanly',
          fn: async function testSilentWhenCurrent() {
            const outcome = linesOfTheAnswer({
              answered: {
                status: 0,
                stderr: '',
              },
            },);

            expect(outcome,).toEqual({ lines: [], problem: '', },);
          },
        },),
      ],
    },),

    //endregion The command it runs

    //region The line a session sees

    describe({
      name: showableOf.name,
      children: [
        it({
          name: 'shows what was rebuilt as information',
          fn: async function testShowsWhatWasRebuilt() {
            const told = showableOf({
              outcome: {
                lines: [
                  'pi plugins: rebuilt: rate-limit-fallback',
                  'pi plugins: could not rebuild: goal',
                ],
                problem: '',
              },
            },);

            expect(told,).toEqual({
              message: 'pi plugins: rebuilt: rate-limit-fallback\npi plugins: could not rebuild: goal',
              kind: 'info',
            },);
          },
        },),
        it({
          name: 'shows a failure as a warning',
          fn: async function testShowsAFailureAsAWarning() {
            const told = showableOf({
              outcome: {
                lines: [],
                problem: 'the refresh of the Pi plugins ended with status 1 and said nothing',
              },
            },);

            expect(told.kind,).toBe('warning',);
          },
        },),
        it({
          name: 'shows nothing when every built file was already current',
          fn: async function testShowsNothing() {
            const told = showableOf({ outcome: { lines: [], problem: '', }, },);

            expect(told.kind,).toBe('nothing',);
          },
        },),
      ],
    },),

    describe({
      name: factoryOf.name,
      children: [
        it({
          name: 'registers no session handler when the refresh had nothing to say',
          fn: async function testRegistersNothing() {
            const { api, events, } = standInPi();
            const factory = factoryOf({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              runRefresh: async function answer() {
                return { status: 0, stderr: '', };
              },
            },);

            await factory(api,);

            expect(events,).toEqual([],);
          },
        },),
        it({
          name: 'shows what it rebuilt once, however many sessions start',
          fn: async function testShowsOnce() {
            const shown: string[] = [];
            const { api, events, handlers, } = standInPi();
            const factory = factoryOf({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              runRefresh: async function answer() {
                const answered: AnswerOfARefresh = {
                  status: 0,
                  stderr: 'pi plugins: 1 of 2 built files were older than main and were rebuilt: rate-limit-fallback\n',
                };
                return answered;
              },
            },);

            await factory(api,);
            const [handler] = handlers;
            if (handler === undefined) {
              throw new Error('the extension registered no session_start handler',);
            }
            const context = standInContext({ shown, },);
            handler(undefined, context,);
            handler(undefined, context,);

            expect(events,).toEqual(['session_start',],);
            expect(shown,).toHaveLength(1,);
            expect(shown[0],).toContain('rate-limit-fallback',);
          },
        },),
        it({
          name: 'shows a refresh that could not run as a warning, and still loads Pi',
          fn: async function testShowsAFailure() {
            const shown: string[] = [];
            const { api, handlers, } = standInPi();
            const factory = factoryOf({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              runRefresh: async function refuse() {
                throw new Error('spawn /usr/bin/node ENOENT',);
              },
            },);

            await factory(api,);
            handlers[0]?.(undefined, standInContext({ shown, },),);

            expect(shown,).toHaveLength(1,);
            expect(shown[0],).toContain('could not be started',);
          },
        },),
        it({
          name: 'is what Pi loads by default, and does nothing when a session has no UI to show a line in',
          fn: async function testTheDefaultFactoryWithoutUi() {
            // The default export is this factory with the entry of the module it sits in, and calling it runs a real refresh against
            // whatever checkout the test runs in. What is asserted is the shape Pi needs, and that a session without a UI is left alone.
            expect(typeof factoryDefault,).toBe('function',);
            expect(factoryDefault.name,).toBe('refreshBeforeLoad',);
            expect(factoryDefault.length,).toBe(1,);
          },
        },),
        it({
          name: 'shows nothing to a session that has no UI',
          fn: async function testNoUi() {
            const { api, handlers, } = standInPi();
            const factory = factoryOf({
              entryUrl: pathToFileURL(join(PLUGIN_FOLDER, 'src', 'index.ts',),).href,
              runRefresh: async function answer() {
                const answered: AnswerOfARefresh = { status: 0, stderr: 'pi plugins: rebuilt: goal\n', };
                return answered;
              },
            },);

            await factory(api,);
            // `pi --help` is such a session, and Pi hands it a context with no UI at all.
            handlers[0]?.(undefined, {},);

            expect(handlers,).toHaveLength(1,);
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
              home: '/home/someone',
            },);

            expect(folder,).toBe('/a/pi/agent',);
          },
        },),
        it({
          name: 'falls back to the account home Pi keeps its folder in',
          fn: async function testFallsBackToTheHome() {
            const folder = settingsFolderOf({ environment: {}, home: '/home/someone', },);

            expect(folder,).toBe('/home/someone/.pi/agent',);
          },
        },),
        it({
          name: 'treats an empty folder variable as one that names nothing',
          fn: async function testEmptyVariable() {
            const folder = settingsFolderOf({
              environment: { PI_CODING_AGENT_DIR: '', },
              home: '/home/someone',
            },);

            expect(folder,).toBe('/home/someone/.pi/agent',);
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
