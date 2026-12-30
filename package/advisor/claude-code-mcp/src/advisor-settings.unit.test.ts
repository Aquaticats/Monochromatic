/**
 Tests for the Claude Code advisor settings reader.

 Every test uses a disposable home under the test scratch folder, so no test
 reads or writes the owner's real settings file.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, resolve, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AdvisorSettingsError,
  advisorSettingsFilePath,
  DEFAULT_ADVISOR_SETTINGS,
  parseAdvisorSettings,
  readAdvisorSettings,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 Fixture Windows APPDATA folder used by the Windows fallback tests.
 */
const WINDOWS_APPDATA = String.raw`C:\Users\example\AppData\Roaming`;

/**
 Built package URL imported by the child that counts the fallback warning.
 */
const DIST_ENTRY_URL = pathToFileURL(
  resolve(
    import.meta.dirname,
    '../dist/final/node/index.mjs',
  ),
).href;

//endregion Constants

//region Fixtures

/**
 Settings path under a disposable home with no XDG override.
 */
function settingsPathForHome(home: string,): string {
  return join(
    home,
    '.config',
    'monochromatic-dev',
    'advisor',
    'claude-code.jsonc',
  );
}

/**
 Write settings text at the owner's settings path under one disposable home.

 @param home - disposable home folder

 @param text - settings file contents

 @returns absolute settings path written
 */
async function writeSettings(
  {
    home,
    text,
  }: {
    readonly home: string;
    readonly text: string;
  },
): Promise<string> {
  /**
   Settings path under this home.
   */
  const filePath = settingsPathForHome(home,);
  await mkdir(
    dirname(filePath,),
    { recursive: true, },
  );
  await writeFile(
    filePath,
    text,
    'utf8',
  );
  return filePath;
}

/**
 Run one synchronous parse and return what it threw.

 @param action - parse call expected to throw

 @returns thrown value, or undefined when nothing threw
 */
function caughtSyncError(action: () => unknown,): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Run one read and return what it threw.

 @param action - read call expected to reject

 @returns rejected value, or undefined when it resolved
 */
async function caughtAsyncError(action: () => Promise<unknown>,): Promise<unknown> {
  try {
    await action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: readAdvisorSettings.name,
      children: [
        it({
          name: 'returns the defaults when the settings file is absent',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-absent-',
            ),);
            /**
             Settings read from a home with no settings file.
             */
            const settings = await readAdvisorSettings({
              home: directory.path,
              environment: {},
            },);
            expect(settings,).toEqual({
              enabled: DEFAULT_ADVISOR_SETTINGS.enabled,
              reviewerModels: DEFAULT_ADVISOR_SETTINGS.reviewerModels,
            },);
            expect(settings.enabled,).toBe(true,);
            expect(settings.reviewerModels,).toEqual([
              'fable',
              'opus',
            ],);
          },
        },),
        it({
          name: 'reads a settings file with comments and trailing commas',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-jsonc-',
            ),);
            await writeSettings({
              home: directory.path,
              text: `{
                // Turn the tool off for this owner.
                "enabled": false,
                "reviewerModels": [
                  "opus",
                  "fable",
                ],
              }`,
            },);
            /**
             Settings parsed from the commented file.
             */
            const settings = await readAdvisorSettings({
              home: directory.path,
              environment: {},
            },);
            expect(settings.enabled,).toBe(false,);
            expect(settings.reviewerModels,).toEqual([
              'opus',
              'fable',
            ],);
          },
        },),
        it({
          name: 'fills absent settings keys from the defaults',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-partial-',
            ),);
            await writeSettings({
              home: directory.path,
              text: '{ "enabled": false }',
            },);
            /**
             Settings with only `enabled` present.
             */
            const onlyEnabled = await readAdvisorSettings({
              home: directory.path,
              environment: {},
            },);
            expect(onlyEnabled.enabled,).toBe(false,);
            expect(onlyEnabled.reviewerModels,).toEqual([
              'fable',
              'opus',
            ],);
            await writeSettings({
              home: directory.path,
              text: '{ "reviewerModels": ["haiku"] }',
            },);
            /**
             Settings with only `reviewerModels` present.
             */
            const onlyModels = await readAdvisorSettings({
              home: directory.path,
              environment: {},
            },);
            expect(onlyModels.enabled,).toBe(true,);
            expect(onlyModels.reviewerModels,).toEqual(['haiku',],);
          },
        },),
        it({
          name: 'refuses malformed settings text with a file-naming error',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-malformed-',
            ),);
            /**
             Path holding the malformed settings file.
             */
            const filePath = await writeSettings({
              home: directory.path,
              text: '{ "enabled": true',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readMalformed() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.filePath,).toBe(filePath,);
            expect(error.key,).toBeUndefined();
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('could not be parsed',);
            expect(error.message,).toContain('comments and trailing commas',);
            expect(error.cause,).toBeDefined();
          },
        },),
        it({
          name: 'refuses a settings file that is not a JSON object',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-root-shape-',
            ),);
            /**
             Path holding the array-shaped settings file.
             */
            const filePath = await writeSettings({
              home: directory.path,
              text: '[]',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readArray() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.key,).toBeUndefined();
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('must hold one settings object',);
            expect(error.message,).toContain('"enabled"',);
            expect(error.message,).toContain('"reviewerModels"',);
          },
        },),
        it({
          name: 'refuses an unknown settings key and names the valid keys',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-unknown-key-',
            ),);
            /**
             Path holding the unknown key.
             */
            const filePath = await writeSettings({
              home: directory.path,
              text: '{ "enabled": true, "model": "fable" }',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readUnknown() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for key and message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.key,).toBe('model',);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('"model"',);
            expect(error.message,).toContain('"enabled" and "reviewerModels"',);
          },
        },),
        it({
          name: 'names every unknown key when a file has more than one',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-many-unknown-',
            ),);
            await writeSettings({
              home: directory.path,
              text: '{ "enabled": true, "alpha": 1, "beta": 2 }',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readManyUnknown() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.key,).toBe('alpha',);
            expect(error.message,).toContain('"beta"',);
            expect(error.message,).toContain('"enabled" and "reviewerModels"',);
          },
        },),
        it({
          name: 'refuses a non-boolean enabled value',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-enabled-type-',
            ),);
            /**
             Path holding a string `enabled`.
             */
            const filePath = await writeSettings({
              home: directory.path,
              text: '{ "enabled": "yes" }',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readBadEnabled() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for key and message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.key,).toBe('enabled',);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('"enabled"',);
            expect(error.message,).toContain('true or false',);
            expect(error.message,).toContain('"yes"',);
          },
        },),
        it({
          name: 'refuses a reviewerModels value that is not a list',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-models-type-',
            ),);
            /**
             Path holding a string `reviewerModels`.
             */
            const filePath = await writeSettings({
              home: directory.path,
              text: '{ "reviewerModels": "fable" }',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readBadModels() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for key and message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.key,).toBe('reviewerModels',);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('"reviewerModels"',);
            expect(error.message,).toContain('ordered list',);
            expect(error.message,).toContain('"fable"',);
          },
        },),
        it({
          name: 'refuses an empty reviewer model list',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-models-empty-',
            ),);
            /**
             Path holding an empty model list.
             */
            const filePath = await writeSettings({
              home: directory.path,
              text: '{ "reviewerModels": [] }',
            },);
            /**
             Failure from reading that file.
             */
            const caught = await caughtAsyncError(async function readEmptyModels() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for key and message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.key,).toBe('reviewerModels',);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('the list is empty',);
            expect(error.message,).toContain('"fable" or "opus"',);
          },
        },),
        ...([
          {
            label: 'a number entry',
            text: '{ "reviewerModels": [3] }',
            expectedKey: 'reviewerModels[0]',
            expectedFound: 'the number 3',
          },
          {
            label: 'an empty string entry',
            text: '{ "reviewerModels": [""] }',
            expectedKey: 'reviewerModels[0]',
            expectedFound: 'the text ""',
          },
          {
            label: 'a blank second entry',
            text: '{ "reviewerModels": ["fable", "   "] }',
            expectedKey: 'reviewerModels[1]',
            expectedFound: 'the text "   "',
          },
        ]).map(function mapBadEntry(testCase,) {
          return it({
            name: `refuses ${testCase.label} in reviewerModels`,
            fn: async () => {
              await using directory = await mkdtempDisposable(join(
                scratchRoot(),
                'advisor-settings-model-entry-',
              ),);
              /**
               Path holding the invalid model entry.
               */
              const filePath = await writeSettings({
                home: directory.path,
                text: testCase.text,
              },);
              /**
               Failure from reading that file.
               */
              const caught = await caughtAsyncError(async function readBadEntry() {
                await readAdvisorSettings({
                  home: directory.path,
                  environment: {},
                },);
              },);
              expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
              /**
               Typed settings error for key and message checks.
               */
              const error = caught as AdvisorSettingsError;
              expect(error.key,).toBe(testCase.expectedKey,);
              expect(error.message,).toContain(filePath,);
              expect(error.message,).toContain(testCase.expectedKey,);
              expect(error.message,).toContain('non-empty model name',);
              expect(error.message,).toContain(testCase.expectedFound,);
            },
          },);
        },),
        it({
          name: 'refuses a settings path that cannot be read',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-unreadable-',
            ),);
            /**
             Path holding a directory where the settings file belongs.
             */
            const filePath = settingsPathForHome(directory.path,);
            await mkdir(
              filePath,
              { recursive: true, },
            );
            /**
             Failure from reading that path.
             */
            const caught = await caughtAsyncError(async function readUnreadable() {
              await readAdvisorSettings({
                home: directory.path,
                environment: {},
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            /**
             Typed settings error for message checks.
             */
            const error = caught as AdvisorSettingsError;
            expect(error.filePath,).toBe(filePath,);
            expect(error.message,).toContain(filePath,);
            expect(error.message,).toContain('could not be read',);
            expect(error.cause,).toBeDefined();
          },
        },),
        it({
          name: 'reads settings from the earlier Windows location when the new one has none',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-windows-legacy-',
            ),);
            await writeSettings({
              home: directory.path,
              text: '{ "enabled": false, "reviewerModels": ["opus"] }',
            },);
            /**
             Settings read on Windows from the earlier home configuration location.
             */
            const settings = await readAdvisorSettings({
              home: directory.path,
              environment: { APPDATA: WINDOWS_APPDATA, },
              platform: 'win32',
            },);
            expect(settings.enabled,).toBe(false,);
            expect(settings.reviewerModels,).toEqual(['opus',],);
          },
        },),
        it({
          name: 'logs the earlier Windows settings location once across two reads',
          fn: async () => {
            await using directory = await mkdtempDisposable(join(
              scratchRoot(),
              'advisor-settings-windows-legacy-log-',
            ),);
            await writeSettings({
              home: directory.path,
              text: '{ "enabled": false }',
            },);
            /**
             Options passed to both readings in the child process.
             */
            const options = {
              home: directory.path,
              environment: { APPDATA: WINDOWS_APPDATA, },
              platform: 'win32',
            };
            /**
             Child module script reading twice and reporting both results.
             */
            const script = `const { readAdvisorSettings } = await import(${JSON.stringify(DIST_ENTRY_URL,)});\n`
              + `const options = ${JSON.stringify(options,)};\n`
              + 'const first = await readAdvisorSettings(options);\n'
              + 'const second = await readAdvisorSettings(options);\n'
              + 'process.stdout.write(JSON.stringify({ first, second }));\n'
              + 'await new Promise((resolve) => setTimeout(resolve, 100));\n';
            /**
             Child process running the two settings reads.
             */
            const child = spawn(
              process.execPath,
              [
                '--input-type=module',
                '--eval',
                script,
              ],
              {
                env: {
                  HOME: directory.path,
                  MONOCHROMATIC_LOG_CONSOLE: 'stderr',
                  MONOCHROMATIC_LOG_FILE: 'off',
                  PATH: process.env.PATH ?? '',
                },
                stdio: ['ignore', 'pipe', 'pipe',],
              },
            );
            /**
             Standard output text of the child.
             */
            let stdout = '';
            /**
             Standard error text carrying the warning.
             */
            let stderr = '';
            child.stdout.setEncoding('utf8',);
            child.stdout.on('data', function onStdout(chunk: string,) {
              stdout += chunk;
            },);
            child.stderr.setEncoding('utf8',);
            child.stderr.on('data', function onStderr(chunk: string,) {
              stderr += chunk;
            },);
            await once(child, 'close',);
            expect(child.exitCode,).toBe(0,);
            /**
             Both settings results reported by the child.
             */
            const reported = JSON.parse(stdout,) as {
              readonly first: { readonly enabled: boolean; };
              readonly second: { readonly enabled: boolean; };
            };
            expect(reported.first.enabled,).toBe(false,);
            expect(reported.second.enabled,).toBe(false,);
            /**
             Parts the warning leaves when it appears once in the child's standard error.
             */
            const warningParts = stderr.split('earlier Windows settings location',);
            expect(warningParts,).toHaveLength(2,);
          },
        },),
      ],
    },),
    describe({
      name: parseAdvisorSettings.name,
      children: [
        it({
          name: 'returns defaults for an empty settings object',
          fn: async () => {
            /**
             Settings parsed from an empty object.
             */
            const settings = parseAdvisorSettings({
              filePath: '/fixture/claude-code.jsonc',
              source: '{}',
            },);
            expect(settings.enabled,).toBe(true,);
            expect(settings.reviewerModels,).toEqual([
              'fable',
              'opus',
            ],);
          },
        },),
        it({
          name: 'throws a settings error directly when parsing fails',
          fn: async () => {
            /**
             Thrown value from parsing malformed JSONC.
             */
            const caught = caughtSyncError(function parseBroken() {
              parseAdvisorSettings({
                filePath: '/fixture/claude-code.jsonc',
                source: '{',
              },);
            },);
            expect(caught,).toBeInstanceOf(AdvisorSettingsError,);
            expect((caught as AdvisorSettingsError).message,).toContain(
              '/fixture/claude-code.jsonc',
            );
          },
        },),
      ],
    },),
    describe({
      name: advisorSettingsFilePath.name,
      children: [
        it({
          name: 'uses the home configuration folder when XDG_CONFIG_HOME is unset',
          fn: async () => {
            expect(advisorSettingsFilePath({
              home: '/fixture/home',
              environment: {},
            },),).toBe('/fixture/home/.config/monochromatic-dev/advisor/claude-code.jsonc',);
          },
        },),
        it({
          name: 'uses an absolute XDG_CONFIG_HOME',
          fn: async () => {
            expect(advisorSettingsFilePath({
              home: '/fixture/home',
              environment: { XDG_CONFIG_HOME: '/fixture/xdg-config', },
            },),).toBe('/fixture/xdg-config/monochromatic-dev/advisor/claude-code.jsonc',);
          },
        },),
        ...([
          {
            label: 'relative',
            value: 'relative/config',
          },
          {
            label: 'empty',
            value: '',
          },
        ]).map(function mapIgnoredXdg(testCase,) {
          return it({
            name: `ignores a ${testCase.label} XDG_CONFIG_HOME`,
            fn: async () => {
              expect(advisorSettingsFilePath({
                home: '/fixture/home',
                environment: { XDG_CONFIG_HOME: testCase.value, },
              },),).toBe('/fixture/home/.config/monochromatic-dev/advisor/claude-code.jsonc',);
            },
          },);
        },),
        it({
          name: 'names the Linux settings path',
          fn: async () => {
            expect(advisorSettingsFilePath({
              home: '/fixture/home',
              environment: {},
              platform: 'linux',
            },),).toBe('/fixture/home/.config/monochromatic-dev/advisor/claude-code.jsonc',);
          },
        },),
        it({
          name: 'names the macOS settings path',
          fn: async () => {
            expect(advisorSettingsFilePath({
              home: '/fixture/home',
              environment: {},
              platform: 'darwin',
            },),).toBe('/fixture/home/.config/monochromatic-dev/advisor/claude-code.jsonc',);
          },
        },),
        it({
          name: 'names the Windows settings path under APPDATA',
          fn: async () => {
            expect(advisorSettingsFilePath({
              home: String.raw`C:\Users\example`,
              environment: { APPDATA: WINDOWS_APPDATA, },
              platform: 'win32',
            },),).toBe(String.raw`C:\Users\example\AppData\Roaming\monochromatic-dev\advisor\claude-code.jsonc`,);
          },
        },),
      ],
    },),
  ],
},);
