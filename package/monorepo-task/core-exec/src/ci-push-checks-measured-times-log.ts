/**
 Reads the measured-time lines of a job log and the text inside a GitHub workflow-run log archive.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import RENEWAL from './ci-push-checks-measured-times-config.data.json' with { type: 'json', };

/**
 Runs unzip and collects its output.
 */
const runUnzip = promisify(execFile,);

/**
 Reads every measured time one job log holds, by list name and item.

 @param text - the job log

 @returns the times by list name and item

 @internal
 */
export function measurementsOfLog({ text, }: { readonly text: string; },): ReadonlyMap<string, ReadonlyMap<string, number>> {
  /**
   The tables and parsed pieces the loop works on.
   */
  const state: {
    readonly tables: Map<string, Map<string, number>>;
    words: string[];
    milliseconds: number;
  } = {
    tables: new Map(),
    words: [],
    milliseconds: -1,
  };
  for (const rawLine of text.split('\n',)) {
    if (!rawLine.includes(RENEWAL.measuredToken,)) continue;
    state.words = rawLine.slice(rawLine.indexOf(RENEWAL.measuredToken,) + RENEWAL.measuredToken.length,)
      .trim()
      .split(' ',);
    state.milliseconds = Number(state.words[2] ?? '',);
    if ((state.words[0] === undefined)
      || (state.words[1] === undefined)
      || ((state.words[2] ?? '') === '')
      || (!Number.isSafeInteger(state.milliseconds,))
      || (!Object.values(RENEWAL.lists,).includes(state.words[0],))) continue;
    state.tables.set(
      state.words[0],
      (state.tables.get(state.words[0],) ?? new Map<string, number>()).set(
        state.words[1],
        state.milliseconds,
      ),
    );
  }
  return state.tables;
}

/**
 Turns a GitHub workflow-run log archive into the text of its job logs.

 @returns the combined log text

 @internal
 */
export async function logTextOfZip({ archive, }: { readonly archive: Uint8Array; },): Promise<string> {
  /**
   A throwaway folder holding the archive, because unzip reads a file.
   */
  const folder = await mkdtemp(join(tmpdir(), RENEWAL.archiveFolderPrefix,),);
  /**
   The archive's path inside that folder.
   */
  const path = join(folder, RENEWAL.archiveFileName,);
  try {
    await writeFile(path, archive,);
    /**
     What unzip prints for the archive.
     */
    const { stdout, } = await runUnzip(
      RENEWAL.unzipCommand,
      [
        RENEWAL.unzipStdoutFlag,
        path,
      ],
      { maxBuffer: RENEWAL.maxLogBytes, },
    );
    return stdout.split('\uFEFF',).join('',);
  }
  catch (error) {
    throw new Error(`the run log archive could not be read: ${String(error,)}`,);
  }
  finally {
    await rm(
      folder,
      {
        recursive: true,
        force: true,
      },
    );
  }
}
