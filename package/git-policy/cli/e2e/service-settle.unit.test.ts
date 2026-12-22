/**
 Waiting for a repository's after-commit work ignores the staging file a killed record writer left.
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { waitForServiceWork, } from './service-settle-fixture.ts';

//region Fixtures

/**
 A maintenance record name as the wrapper writes it.
 */
const MAINTENANCE_RECORD = 'maintenance-0a1b2c3d4e5f';

/**
 The random part `tempfile` puts between a record's name and `.partial` in a staging file.
 */
const STAGING_RANDOM = '83T9Ia';

/**
 A record's staging file name, as `staging_beside` writes it beside the record.
 */
const STAGING_FILE = `.${MAINTENANCE_RECORD}.${STAGING_RANDOM}.partial`;

/**
 Writes entries into one work state directory.

 @param gitDir - the repository's own Git directory

 @param state - the work state directory

 @param names - entry names to write

 @returns the work directory path for a failure to name
 */
async function writeStateEntries({
  gitDir,
  state,
  names,
}: Readonly<{
  gitDir: string;
  state: string;
  names: readonly string[];
}>,): Promise<string> {
  /**
   Directory holding the state's entries.
   */
  const directory = join(
    gitDir,
    'monochromatic-git-policy-cli',
    'work',
    state,
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  await Promise.all(names.map(async function writeEntry(name,) {
    await writeFile(
      join(
        directory,
        name,
      ),
      '{"tries":0}\n',
    );
  },),);
  return directory;
}

//endregion Fixtures

await describe({
  name: 'after-commit work settlement',
  children: [
    it({
      name: 'treats a killed writer staging file as no pending, claimed or recovering record',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'work-staging-',),);
        /**
         Entries in every state a record is written to.
         */
        const states = [
          'pending',
          'claimed',
          'recovering',
        ] as const;
        await Promise.all(states.map(async function writeStaging(state,) {
          await writeStateEntries({
            gitDir: root.path,
            state,
            names: [STAGING_FILE,],
          },);
        },),);
        const unsettled = await waitForServiceWork({
          gitDir: root.path,
          deadlineMilliseconds: 0,
        },);
        expect(unsettled,).toEqual([],);
      },
    },),
    it({
      name: 'still reports a real pending record beside a staging file',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'work-staging-loss-',),);
        await writeStateEntries({
          gitDir: root.path,
          state: 'pending',
          names: [
            STAGING_FILE,
            MAINTENANCE_RECORD,
          ],
        },);
        const unsettled = await waitForServiceWork({
          gitDir: root.path,
          deadlineMilliseconds: 0,
        },);
        expect(unsettled,).toEqual([`pending/${MAINTENANCE_RECORD}`,],);
      },
    },),
  ],
},);
