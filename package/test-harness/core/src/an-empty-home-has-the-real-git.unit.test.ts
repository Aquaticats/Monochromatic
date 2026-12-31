/**
 In the empty home of a test file, `git` is the real Git and never this repository's wrapper of it.

 The wrapper starts a commit service for the repository it is asked about. Started from an empty home, the service
 outlives the test and installs every tool of the repository again from the network (issue 7386).

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';
import { scratchRoot, } from '../dist/final/node/scratch-root.mjs';

/**
 The harness entry the fixture loads, by its source path, so the fixture needs no installed packages.
 */
const HARNESS = new URL(
  'index.ts',
  import.meta.url,
).href;

/**
 What the stand-in of the real Git prints.
 */
const REAL_GIT_WORDS = 'the real Git';

/**
 What the stand-in of the wrapper prints.
 */
const WRAPPER_WORDS = 'the wrapper';

/**
 Permissions of a program.
 */
const PROGRAM_MODE = 0o755;

/**
 What the fixture test file saw.
 */
type Seen = {
  readonly searchPath: string;
  readonly searchPathOfTheStart: string;
  readonly words: string;
};

/**
 Folders with a stand-in `git` each.
 */
type Stand = {
  readonly home: string;
  readonly realFolder: string;
  readonly testFile: string;
  readonly wrapperFolder: string;
};

/**
 Writes a stand-in program that prints its words.

 @param path - where it goes

 @param words - what it prints
 */
async function writeProgram({
  path,
  words,
}: {
  readonly path: string;
  readonly words: string;
},): Promise<void> {
  await writeFile(
    path,
    [
      '#!/bin/sh',
      `echo '${words}'`,
      '',
    ].join('\n',),
    { mode: PROGRAM_MODE, },
  );
}

/**
 Writes both stand-ins, an empty stand-in home and a test file that starts `git`.

 @param root - folder everything goes into

 @returns the places
 */
async function standIn(root: string,): Promise<Stand> {
  const stand = {
    home: join(root, 'stand-in-home',),
    realFolder: join(root, 'real',),
    testFile: join(root, 'package', 'a.unit.test.ts',),
    wrapperFolder: join(root, 'wrapper',),
  };
  await mkdir(stand.home,);
  await mkdir(stand.realFolder,);
  await mkdir(stand.wrapperFolder,);
  await mkdir(join(root, 'package',),);
  await writeFile(
    join(root, 'package', 'package.json',),
    JSON.stringify({ type: 'module', },),
  );
  await writeProgram({
    path: join(stand.realFolder, 'git',),
    words: REAL_GIT_WORDS,
  },);
  const wrapper = join(stand.wrapperFolder, 'monochromatic-git-policy-cli',);
  await writeProgram({
    path: wrapper,
    words: WRAPPER_WORDS,
  },);
  await symlink(wrapper, join(stand.wrapperFolder, 'git',),);
  await writeFile(
    stand.testFile,
    [
      `import { describe, it, realSearchPath, } from ${JSON.stringify(HARNESS,)};`,
      "import { execFileSync, } from 'node:child_process';",
      "await describe({ name: '', children: [it({ name: 'asks git', fn: async () => {",
      "  const words = execFileSync('git', { encoding: 'utf8', },).trim();",
      "  console.log('SEEN ' + JSON.stringify({ searchPath: process.env.PATH, searchPathOfTheStart: realSearchPath(), words, },),);",
      '}, },),], },);',
      '',
    ].join('\n',),
  );
  return stand;
}

/**
 Runs the fixture test file with a PATH.

 @param stand - the stand-ins

 @param folders - what PATH holds, in order

 @returns what the test file saw
 */
async function seenWith({
  folders,
  stand,
}: {
  readonly folders: readonly string[];
  readonly stand: Stand;
},): Promise<Seen> {
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    HOME: stand.home,
    PATH: folders.join(delimiter,),
  };
  delete env.MONOCHROMATIC_TEST_FILE_PROCESS;
  const child = spawn(
    process.execPath,
    [stand.testFile,],
    {
      env,
      stdio: ['ignore', 'pipe', 'inherit',],
    },
  );
  const chunks: string[] = [];
  child.stdout.on('data', (chunk: Buffer,) => {
    chunks.push(chunk.toString('utf8',),);
  },);
  await once(child, 'close',);
  const line = chunks
    .join('',)
    .split('\n',)
    .find(entry => entry.startsWith('SEEN ',));
  if (line === undefined)
    throw new Error(`the fixture reported nothing: ${chunks.join('',)}`,);
  return JSON.parse(line.slice('SEEN '.length,),) as Seen;
}

await describe({
  name: 'git in the empty home of a test file',
  children: [
    it({
      name: 'is the real Git when PATH finds the wrapper first',
      fn: async () => {
        const place = join(scratchRoot(), 'git-behind-the-wrapper-',);
        await using root = await mkdtempDisposable(place,);
        const stand = await standIn(root.path,);
        const folders = [stand.wrapperFolder, stand.realFolder,];
        const seen = await seenWith({ folders, stand, },);
        expect(seen.words,).toBe(REAL_GIT_WORDS,);
        const given = folders.join(delimiter,);
        expect(seen.searchPath.endsWith(given,),).toBe(true,);
        expect(seen.searchPathOfTheStart,).toBe(given,);
      },
    },),
    it({
      name: 'is left as it is when PATH finds the real Git first',
      fn: async () => {
        const place = join(scratchRoot(), 'git-before-the-wrapper-',);
        await using root = await mkdtempDisposable(place,);
        const stand = await standIn(root.path,);
        const folders = [stand.realFolder, stand.wrapperFolder,];
        const seen = await seenWith({ folders, stand, },);
        expect(seen,).toEqual({
          searchPath: folders.join(delimiter,),
          searchPathOfTheStart: folders.join(delimiter,),
          words: REAL_GIT_WORDS,
        },);
      },
    },),
    it({
      name: 'is left as it is when there is no other Git than the wrapper',
      fn: async () => {
        const place = join(scratchRoot(), 'only-the-wrapper-',);
        await using root = await mkdtempDisposable(place,);
        const stand = await standIn(root.path,);
        const folders = [stand.wrapperFolder,];
        const seen = await seenWith({ folders, stand, },);
        expect(seen,).toEqual({
          searchPath: folders.join(delimiter,),
          searchPathOfTheStart: folders.join(delimiter,),
          words: WRAPPER_WORDS,
        },);
      },
    },),
  ],
},);
