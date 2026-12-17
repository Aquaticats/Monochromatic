/**
 Checks that the regex-necessity pipeline prints the summary keys `activeIssuesToFile` and `pausedIssuesToFile`.

 The pipeline printed them spelled `activeIssuesToFIle` and `pausedIssuesToFIle`, so a reader or a script naming the
 keys the meaning promises matched no field of the summary.

 The fixture gives the pipeline an empty site list, so it runs its summary path over a disposable audit folder without
 reading the worktree.
 */

import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Paths and the summary

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The committed pipeline script under test.
 */
const pipelinePath = join(repositoryRoot, 'doc/audit/regex-necessity/pipeline.mjs',);

/**
 Bound of the child script, which classifies no site.
 */
const CHILD_TIMEOUT_MS = 20_000;

/**
 Keys the summary prints for the counts of sites to file.
 */
const summaryKeys = ['activeIssuesToFile', 'pausedIssuesToFile',] as const;

/**
 Keys the old spelling printed.
 */
const misspelledSummaryKeys = ['activeIssuesToFIle', 'pausedIssuesToFIle',] as const;

/**
 Reads the first JSON object from the pipeline's standard output.

 The pipeline prints its summary first, then one JSON object of shape counts, then ordinary lines.

 @param stdout - The pipeline's standard output

 @returns The parsed summary object

 @throws {@link Error} When the output holds no complete first JSON object

 @example
 ```ts
 const summary = firstJsonObject('{"total":0}\n');
 ```
 */
function firstJsonObject(stdout: string,): Record<string, unknown> {
  /**
   Index of the newline that precedes the first object's closing brace.
   */
  const closingLineStart = stdout.indexOf('\n}\n',);
  if (closingLineStart === (-1)) throw new Error('the pipeline printed no complete JSON summary object',);
  return JSON.parse(stdout.slice(
    0,
    closingLineStart + 2,
  ),) as Record<string, unknown>;
}

//endregion Paths and the summary

await describe({
  name: 'regex-necessity pipeline summary',
  children: [
    it({
      name: 'prints the two counts-to-file keys spelled with File, not FIle',
      timeout: CHILD_TIMEOUT_MS,
      fn: async function printsTheCorrectKeys() {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'audit-pipeline-summary-',
        ),);
        await writeFile(
          join(
            fixture.path,
            'sites3.json',
          ),
          JSON.stringify([],),
          'utf8',
        );
        /**
         The pipeline run over the empty site list.
         */
        const run = spawnSync(
          process.execPath,
          [pipelinePath,],
          {
            cwd: fixture.path,
            encoding: 'utf8',
            env: {
              ...process.env,
              REGEX_AUDIT_WORK: fixture.path,
            },
            timeout: CHILD_TIMEOUT_MS,
          },
        );
        expect(run.error,).toBeUndefined();
        expect(run.status,).toBe(0,);
        /**
         The summary object the pipeline printed.
         */
        const summary = firstJsonObject(run.stdout,);
        for (const key of summaryKeys) expect(Object.hasOwn(
          summary,
          key,
        ),).toBe(true,);
        for (const key of misspelledSummaryKeys) expect(Object.hasOwn(
          summary,
          key,
        ),).toBe(false,);
      },
    },),
  ],
},);
