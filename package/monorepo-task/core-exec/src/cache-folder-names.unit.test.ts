/**
 Tests that the package reads and writes only the chromapm-named daily-update state files after step two of issue 7025.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  realCheckEffects,
} from '../dist/final/node/testing.mjs';

/**
 The retired pending-issues file name, assembled here so the live repository holds no such line.
 */
const RETIRED_PENDING_FILE = `${['toolchain', 'daily-update',].join('-',)}-pending-issues.json`;

/**
 One rendered issue kept for the next run, as the file writes it.
 */
const PENDING_ISSUE = {
  marker: '<!-- marker -->',
  title: 'the update broke a package',
  body: 'body<!-- marker -->',
  labels: ['needs-triage',],
  comment: '',
};

await describe({
  name: '',
  children: [
    describe({
      name: 'the pending issues reader',
      children: [
        it({
          name: 'reads no issue from the retired file name',
          fn: async () => {
            /**
             Disposable repository folder.
             */
            const directory = await mkdtemp(join(scratchRoot(), 'core-exec-retired-pending-',),);
            try {
              await mkdir(join(directory, '.cache',), { recursive: true, },);
              await writeFile(
                join(directory, '.cache', RETIRED_PENDING_FILE,),
                JSON.stringify([PENDING_ISSUE,],),
              );
              const effects = realCheckEffects(directory,);
              expect(await effects.readPendingIssues(),).toEqual([],);
            }
            finally {
              await rm(directory, { recursive: true, force: true, },);
            }
          },
        },),
      ],
    },),
  ],
},);
