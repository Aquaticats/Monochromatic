/**
 Path, cast format and still-time checks for one recording input.
 
 @module
 */

import {
  mkdir,
  readFile,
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
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  findRepositoryRoot,
  parseStillTime,
  readCastInput,
  resolveCastPath,
} from './cast-input.ts';

/**
 Repository-relative folder used in scratch fixture repositories.
 */
const PACKAGE_ROOT = 'package/example/cli';

/**
 Folder holding accepted scratch casts.
 */
const README_FOLDER = `${PACKAGE_ROOT}/asset/readme`;

/**
 Source of the small reversed-text cast fixture.
 */
const REVERSED_CAST_SOURCE = join(
  import.meta.dirname,
  'fixtures',
  'casts',
  'reversed.cast',
);

/**
 Header of a version 3 cast used by malformed fixture cases.
 */
const V3_HEADER = '{"version":3,"term":{"cols":20,"rows":4},"timestamp":0}';

/**
 Version 2 header that asg rejects.
 */
const V2_HEADER = '{"version":2,"width":20,"height":4,"timestamp":0}';

/**
 Creates one scratch repository with `pants.toml` and an accepted cast folder.
 
 @param parent - scratch directory that will hold the fixture repository
 
 @returns fixture repository root and accepted cast folder
 */
async function createFixtureRepository(parent: string,): Promise<{
  readonly root: string;
  readonly readmeFolder: string;
}> {
  /**
   Fixture repository root.
   */
  const root = join(parent, 'repo',);
  /**
   Accepted recording folder inside the fixture repository.
   */
  const readmeFolder = join(
    root,
    README_FOLDER,
  );
  await mkdir(readmeFolder, { recursive: true, },);
  await writeFile(
    join(root, 'pants.toml',),
    '',
  );
  return {
    root,
    readmeFolder,
  };
}

/**
 Runs one synchronous action and returns what it threw.
 
 @param fn - action expected to throw
 
 @returns thrown value
 */
function caughtSync(fn: () => void,): unknown {
  try {
    fn();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Runs one async action and returns what it threw.
 
 @param fn - action expected to throw
 
 @returns thrown value
 */
async function caughtAsync(fn: () => Promise<void>,): Promise<unknown> {
  try {
    await fn();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: '',
  children: [
    it({
      name: 'finds the repository root through pants.toml',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-cast-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        expect(await findRepositoryRoot({ startDirectory: readmeFolder, },),).toBe(root,);
      },
    },),
    it({
      name: 'accepts repository-relative and absolute casts under asset/readme',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-cast-', },);
        const { root, } = await createFixtureRepository(scratch.path,);
        const relative = resolveCastPath({
          inputPath: `${README_FOLDER}/demo.cast`,
          repositoryRoot: root,
          cwd: root,
        },);
        expect(relative.castPath,).toBe(`${README_FOLDER}/demo.cast`,);
        const absolute = resolveCastPath({
          inputPath: join(root, README_FOLDER, 'demo.cast',),
          repositoryRoot: root,
          cwd: scratch.path,
        },);
        expect(absolute.castPath,).toBe(`${README_FOLDER}/demo.cast`,);
      },
    },),
    it({
      name: 'refuses casts outside asset/readme and paths outside the repository',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-cast-', },);
        const { root, } = await createFixtureRepository(scratch.path,);
        for (const inputPath of [
          `${PACKAGE_ROOT}/demo.cast`,
          `${PACKAGE_ROOT}/asset/other/demo.cast`,
          `${PACKAGE_ROOT}/asset/readme/sub/demo.cast`,
          `${PACKAGE_ROOT}/asset/readme/demo.txt`,
          'package/example/cli/asset/readme/../other/demo.cast',
          '../outside.cast',
          '/outside-repository/outside.cast',
        ]) {
          const caught = caughtSync(() => {
            resolveCastPath({
              inputPath,
              repositoryRoot: root,
              cwd: root,
            },);
          },);
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain(inputPath,);
        }
      },
    },),
    it({
      name: 'reads a valid reversed-text cast and its dimensions',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-cast-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        await writeFile(
          join(readmeFolder, 'reversed.cast',),
          await readFile(REVERSED_CAST_SOURCE, 'utf8',),
        );
        const cast = await readCastInput({
          inputPath: `${README_FOLDER}/reversed.cast`,
          repositoryRoot: root,
          cwd: root,
        },);
        expect(cast.stem,).toBe('reversed',);
        expect(cast.cols,).toBe(24,);
        expect(cast.rows,).toBe(3,);
      },
    },),
    it({
      name: 'refuses a malformed cast and a version 2 cast',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-cast-', },);
        const { root, readmeFolder, } = await createFixtureRepository(scratch.path,);
        const fixtures = {
          'malformed.cast': `${V3_HEADER}\nnot json\n`,
          'v2.cast': `${V2_HEADER}\n[0.0,"o","hi\\r\\n"]\n`,
          'empty.cast': '',
        };
        const results = await Promise.all(Object.entries(fixtures,).map(async function checkCast([name, text,],) {
          await writeFile(
            join(readmeFolder, name,),
            text,
          );
          return [
            name,
            await caughtAsync(async () => {
              await readCastInput({
                inputPath: `${README_FOLDER}/${name}`,
                repositoryRoot: root,
                cwd: root,
              },);
            },),
          ] as const;
        },),);
        for (const [name, caught,] of results) {
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toContain(name,);
        }
      },
    },),
    it({
      name: 'refuses a missing cast file',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'readme-images-cast-', },);
        const { root, } = await createFixtureRepository(scratch.path,);
        const caught = await caughtAsync(async () => {
          await readCastInput({
            inputPath: `${README_FOLDER}/missing.cast`,
            repositoryRoot: root,
            cwd: root,
          },);
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('missing.cast',);
      },
    },),
    it({
      name: 'accepts plain non-negative decimal still times and refuses other text',
      fn: async () => {
        expect(parseStillTime('0',),).toBe(0,);
        expect(parseStillTime('2.5',),).toBe(2.5,);
        for (const bad of ['', '-1', '1e2', 'NaN', ' 1', '1.2.3', '0x10', 'abc',]) {
          const caught = caughtSync(() => {
            parseStillTime(bad,);
          },);
          expect(caught,).toBeInstanceOf(Error,);
        }
      },
    },),
  ],
},);
