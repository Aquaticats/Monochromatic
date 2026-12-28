/**
 Tests that `publish:fastly` finds its publisher whatever folder it is started in.

 The workflow starts every task at the repository root, and a person may start one in the package. The task runs whole
 here, in a copy of its sources, against a stand-in for the publisher that writes down each call: nothing reaches Fastly.

 @module
 */

import {
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  extname,
  join,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn from 'nano-spawn';

import {
  SITE_BUILD_MANIFEST_FILE,
  SITE_BUILD_SCHEMA_VERSION,
} from '../dist/final/node/index.mjs';

//region The fixture

/**
 The package this test belongs to, whose sources the copy holds.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The repository this package is in.
 */
const REPOSITORY_ROOT = resolve(
  PACKAGE_ROOT,
  '../../..',
);

/**
 A build id of the shape the workflow's stamp step writes.
 */
const BUILD = '2026.01.02.030405-0123456789ab';

/**
 The publisher's three steps, in the order the task makes them.
 */
const STEPS = [
  'publish-content',
  'collections',
  'clean',
] as const;

/**
 The environment variable that tells the stand-in where to write its calls.
 */
const CALLS_VARIABLE = 'PUBLISHER_CALLS_FILE';

/**
 The stand-in for the publisher: it writes down the folder it runs in and the step it was asked for.
 */
const STAND_IN = `#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
appendFileSync(
  process.env.${CALLS_VARIABLE},
  JSON.stringify({ folder: process.cwd(), step: process.argv[2] }) + '\\n',
);
`;

/**
 Mode of a file its owner may run.
 */
const RUNNABLE = 0o755;

/**
 Lay out a copy of the package that holds what the task reads: its sources, a build's manifest and the stand-in.

 @param root - empty folder the copy is made in

 @returns the copy's package folder, with every link in its path resolved
 */
async function copyOfThePackage(root: string,): Promise<string> {
  /**
   The copy's package folder.
   */
  const copy = join(
    root,
    'package',
  );
  await mkdir(copy,);
  await Promise.all(['publish', 'src',].map(async function copySources(folder,) {
    await cp(
      join(
        PACKAGE_ROOT,
        folder,
      ),
      join(
        copy,
        folder,
      ),
      {
        recursive: true,
        filter: function onlySources(source,) {
          return ['', '.ts',].includes(extname(source,),);
        },
      },
    );
  },),);
  // The sources import what this package installed and what the repository root did, so the copy finds both the same way.
  await Promise.all([
    {
      from: PACKAGE_ROOT,
      to: copy,
    },
    {
      from: REPOSITORY_ROOT,
      to: root,
    },
  ].map(async function linkInstalled({
    from,
    to,
  },) {
    await symlink(
      join(
        from,
        'node_modules',
      ),
      join(
        to,
        'node_modules',
      ),
    );
  },),);
  await writeFile(
    join(
      copy,
      'package.json',
    ),
    JSON.stringify({ type: 'module', },),
  );
  await mkdir(join(
    copy,
    'dist',
  ),);
  await writeFile(
    join(
      copy,
      'dist',
      SITE_BUILD_MANIFEST_FILE,
    ),
    JSON.stringify({
      schemaVersion: SITE_BUILD_SCHEMA_VERSION,
      build: BUILD,
      commit: 'fixture',
      builtAt: 'fixture',
      languages: ['en',],
      files: {},
    },),
  );
  /**
   Where the task looks for the publisher.
   */
  const programs = join(
    copy,
    'fastly-serve',
    'node_modules',
    '.bin',
  );
  await mkdir(
    programs,
    { recursive: true, },
  );
  await writeFile(
    join(
      programs,
      'compute-js-static-publish',
    ),
    STAND_IN,
    { mode: RUNNABLE, },
  );
  return await realpath(copy,);
}

//endregion The fixture

await describe({
  name: 'publish:fastly',
  children: ['the package folder', 'the folder above the package',].map(function startedIn(place,) {
    return it({
      name: `runs its three steps in the package folder when started in ${place}`,
      fn: async () => {
        await using scratch = await mkdtempDisposable(join(
          scratchRoot(),
          'fastly-task-starts-from-any-folder-',
        ),);
        const copy = await copyOfThePackage(scratch.path,);
        const calls = join(
          scratch.path,
          'calls.jsonl',
        );
        await spawn(
          process.execPath,
          [
            join(
              copy,
              'publish',
              'fastly-task.ts',
            ),
            '--build',
            BUILD,
          ],
          {
            cwd: place === 'the package folder' ? copy : scratch.path,
            env: {
              ...process.env,
              FASTLY_API_TOKEN: 'fixture-token',
              FASTLY_SERVICE: 'fixture-service',
              [CALLS_VARIABLE]: calls,
            },
          },
        );
        const written = await readFile(
          calls,
          'utf8',
        );
        expect(written
          .trimEnd()
          .split('\n',)
          .map(function parsed(line,) {
            return JSON.parse(line,) as unknown;
          },),)
          .toEqual(STEPS.map(function inTheCopy(step,) {
            return {
              folder: copy,
              step,
            };
          },),);
      },
    },);
  },),
},);
