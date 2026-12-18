/**
 The settings file one branch check reads: the scratch script's own shape, its defaults, and the refusals of a shape it
 cannot run.

 Unapproved and non-final: the owner declares completion.
 */
import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  areTwoLowerCaseLetters,
  branchSettingsOf,
} from './native-rented-branch-settings.ts';
import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';

/**
 The scratch folder this file's cases write their settings files in.

 @param prefix - what the folder holds

 @returns the folder, removed when the case ends
 */
async function settingsFolder({ prefix, }: { readonly prefix: string; },) {
  return await createGateScratchDirectory({ prefix, },);
}

/**
 The smallest settings file the check accepts, with only the fields every file needs.

 @param folder - the fixture folder

 @param settings - the fields to write

 @returns the settings file's path
 */
async function writeSettings({
  folder,
  settings,
}: {
  readonly folder: string;
  readonly settings: Readonly<Record<string, unknown>>;
},): Promise<string> {
  /**
   The settings file's path inside the fixture folder.
   */
  const path = join(
    folder,
    'settings.json',
  );
  await writeFile(
    path,
    `${JSON.stringify(settings,)}\n`,
  );
  return path;
}

/**
 The fields every settings file needs, before a case changes one.

 @returns the base settings object
 */
function baseSettings(): Record<string, unknown> {
  return {
    branch: 'fix/topic',
    letters: 'qa',
    'letters for the tests': 'qb',
    library: [
      '',
    ],
    program: [
      '',
    ],
    land: 'land-topic.json',
  };
}

/**
 The sentence one refused settings file threw.

 @param settingsPath - the settings file to read

 @returns what the read threw, as a message
 */
async function refusalOf({ settingsPath, }: { readonly settingsPath: string; },): Promise<string> {
  try {
    await branchSettingsOf({ settingsPath, },);
  }
  catch (error) {
    return (error as Error).message;
  }
  throw new Error(`the settings file ${settingsPath} was read instead of refused`,);
}

await describe({
  name: branchSettingsOf.name,
  children: [
    it({
      name: 'reads the scratch shape and gives its optional fields the scratch defaults',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-valid-', },);
        /**
         The settings file's path.
         */
        const settingsPath = await writeSettings({
          folder: scratch.path,
          settings: baseSettings(),
        },);
        /**
         The settings the check read.
         */
        const settings = await branchSettingsOf({ settingsPath, },);
        expect(settings.branch,).toBe('fix/topic',);
        expect(settings.letters,).toBe('qa',);
        expect(settings.lettersForTests,).toBe('qb',);
        expect(settings.library,).toEqual(['',],);
        expect(settings.program,).toEqual(['',],);
        expect(settings.known,).toEqual([],);
        expect(settings.land,).toEqual(['land-topic.json',],);
        expect(settings.lints,).toEqual([
          'check',
          'clippy',
        ],);
        expect(settings.mergeMain,).toBe(true,);
        expect(settings.oneMachine,).toBe(false,);
      },
    },),
    it({
      name: 'reads a list of landing files, compiled known patterns and the optional booleans',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-full-', },);
        /**
         The settings file's path.
         */
        const settingsPath = await writeSettings({
          folder: scratch.path,
          settings: {
            ...baseSettings(),
            known: [
              '^a::',
              'flaky$',
            ],
            land: [
              'one.json',
              'two.json',
            ],
            lints: [
              'clippy',
            ],
            'merge main': false,
            'one machine': true,
          },
        },);
        /**
         The settings the check read.
         */
        const settings = await branchSettingsOf({ settingsPath, },);
        expect(settings.land,).toEqual([
          'one.json',
          'two.json',
        ],);
        expect(settings.lints,).toEqual(['clippy',],);
        expect(settings.mergeMain,).toBe(false,);
        expect(settings.oneMachine,).toBe(true,);
        expect(settings.known,).toHaveLength(2,);
        expect(settings.known[0]?.test('a::b',),).toBe(true,);
        expect(settings.known[1]?.test('a::flaky',),).toBe(true,);
      },
    },),
    it({
      name: 'refuses letters that are not two lowercase Latin letters',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-letters-', },);
        /**
         A settings file whose letters are not two lowercase letters.
         */
        const settingsPath = await writeSettings({
          folder: scratch.path,
          settings: {
            ...baseSettings(),
            letters: 'QA',
          },
        },);
        expect(await refusalOf({ settingsPath, },),).toContain('two lowercase Latin letters',);
      },
    },),
    it({
      name: 'refuses two prefixes that are the same',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-same-', },);
        /**
         A settings file whose two prefixes are one prefix.
         */
        const settingsPath = await writeSettings({
          folder: scratch.path,
          settings: {
            ...baseSettings(),
            'letters for the tests': 'qa',
          },
        },);
        expect(await refusalOf({ settingsPath, },),).toContain('to differ',);
      },
    },),
    it({
      name: 'refuses a JSON file that is not one object',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-array-', },);
        /**
         A settings file holding a JSON array.
         */
        const settingsPath = join(
          scratch.path,
          'settings.json',
        );
        await writeFile(
          settingsPath,
          '[]\n',
        );
        expect(await refusalOf({ settingsPath, },),).toContain('needs one JSON object',);
      },
    },),
    it({
      name: 'refuses a file that is not JSON and one that cannot be read',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-broken-', },);
        /**
         A settings file holding text that is not JSON.
         */
        const broken = join(
          scratch.path,
          'broken.json',
        );
        await writeFile(
          broken,
          '{ not json',
        );
        expect(await refusalOf({ settingsPath: broken, },),).toContain('is not JSON',);
        expect(await refusalOf({ settingsPath: join(
          scratch.path,
          'absent.json',
        ), },),).toContain('could not be read',);
      },
    },),
    it({
      name: 'refuses a missing branch, a bad land field and a bad boolean',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-fields-', },);
        /**
         The base settings without a branch.
         */
        const withoutBranch = baseSettings();
        delete withoutBranch.branch;
        expect(await refusalOf({ settingsPath: await writeSettings({
          folder: scratch.path,
          settings: withoutBranch,
        },), },),).toContain('text field \'branch\'',);
        expect(await refusalOf({ settingsPath: await writeSettings({
          folder: scratch.path,
          settings: {
            ...baseSettings(),
            land: 4,
          },
        },), },),).toContain('land',);
        expect(await refusalOf({ settingsPath: await writeSettings({
          folder: scratch.path,
          settings: {
            ...baseSettings(),
            'merge main': 'yes',
          },
        },), },),).toContain('true or false',);
      },
    },),
    it({
      name: 'refuses a known pattern that is not a regular expression',
      fn: async () => {
        await using scratch = await settingsFolder({ prefix: 'branch-settings-pattern-', },);
        expect(await refusalOf({ settingsPath: await writeSettings({
          folder: scratch.path,
          settings: {
            ...baseSettings(),
            known: [
              '[',
            ],
          },
        },), },),).toContain('is not a regular expression',);
      },
    },),
    it({
      name: 'checks the two-letter shape with its own scan',
      fn: async () => {
        expect(areTwoLowerCaseLetters({ text: 'ab', },),).toBe(true,);
        expect(areTwoLowerCaseLetters({ text: 'aZ', },),).toBe(false,);
        expect(areTwoLowerCaseLetters({ text: 'abc', },),).toBe(false,);
        expect(areTwoLowerCaseLetters({ text: 'a', },),).toBe(false,);
      },
    },),
  ],
},);
