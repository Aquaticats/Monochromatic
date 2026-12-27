/**
 Keeps the evidence the finished runs give in a small cache file beside the runs folder, keyed by every finished run's summary, so a
 start that meets many finished runs reads their feeds once instead of reading them again on every new run.

 The key is built from the directory entries of the runs folder and the size, modification time and inode of each finished run's
 `summary.json`, which the driver writes whole and last: a new finished run, a removed one or a replaced summary changes the key.
 A cache file that cannot be read or written is no cache at all, and the evidence is computed from the runs folder as before.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  readFile,
  rename,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  resolve,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { direntsOrNothingIn, } from './newest-finished-run-of-a-name.ts';
import {
  type FinishedRunEvidence,
  evidenceFromRunsFolder,
} from './overdue-limits.ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The name a finished run writes whole and last, whose metadata is part of the cache key.
 */
const SUMMARY_FILE_NAME = 'summary.json';

/**
 The character between a run's folder name and the summary's stamp in the key.
 */
const KEY_FIELDS = '\0';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The stamp a finished run with no summary gives, as its own symbol so no text can be mistaken for it.
 */
const NO_SUMMARY_STAMP: unique symbol = Symbol('finished run holds no summary, so it has no stamp',);

/**
 What a cache file that does not hold the evidence shape answers, as its own symbol so no evidence can be mistaken for it.
 */
const NOT_CACHED_EVIDENCE: unique symbol = Symbol('cache file does not hold the evidence shape',);

//endregion Constants

//region The cache key

/**
 The stamp of one finished run's summary that says whether the evidence may have changed.

 @param runsFolder - folder the driver writes one run folder per run into

 @param entry - the finished run's folder name

 @returns the summary's stamp, or {@link NO_SUMMARY_STAMP} when the run has no summary

 @throws whatever the look gave other than a missing summary

 @example
 ```ts
 const stamp = await summaryStampIn({ runsFolder: '/runs', entry: 'a-1', });
 ```
 */
async function summaryStampIn({
  runsFolder,
  entry,
}: {
  readonly runsFolder: string;
  readonly entry: string;
}): Promise<string | typeof NO_SUMMARY_STAMP> {
  try {
    /**
     The summary's metadata, which needs no opening of the file.
     */
    const found = await stat(
      join(
        runsFolder,
        entry,
        SUMMARY_FILE_NAME,
      ),
      { bigint: true, },
    );
    if (!found.isFile()) {
      return NO_SUMMARY_STAMP;
    }
    return `${entry}${KEY_FIELDS}${String(found.size,)}${KEY_FIELDS}${String(found.mtimeNs,)}${KEY_FIELDS}${String(found.ino,)}`;
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_SUMMARY_STAMP;
    }
    throw error;
  }
}

/**
 The key of a runs folder's finished runs.

 @param runsFolder - folder the driver writes one run folder per run into

 @returns the key, a hash of every finished run's summary stamp

 @throws whatever listing the runs folder or reading a summary stamp gave other than a missing path

 @example
 ```ts
 const key = await evidenceCacheKeyOf({ runsFolder: '/runs', },);
 ```
 */
async function evidenceCacheKeyOf({
  runsFolder,
}: {
  readonly runsFolder: string;
}): Promise<string> {
  /**
   The entries of the runs folder, of which none is an answer for a folder that is not there.
   */
  const entries = await direntsOrNothingIn(runsFolder,);
  /**
   The names of the run folders, in name order so two readers build the same key.
   */
  const names = entries
    .filter(function isAFolder(entry,) {
      return entry.isDirectory();
    },)
    .map(function nameOf(entry,) {
      return entry.name;
    },)
    .toSorted();
  /**
   The summaries' stamps, of which a run with no summary contributes none.
   */
  const stamps = (await Promise.all(names.map(function stampOf(entry,) {
    return summaryStampIn({
      runsFolder,
      entry,
    },);
  },)))
    .filter(function isStamp(stamp,): stamp is string {
      return typeof stamp === 'string';
    },);
  return createHash('sha256',)
    .update(stamps.join('\n',),)
    .digest('hex',);
}

//endregion The cache key

//region Reading the evidence

/**
 Reads the evidence shape a cache file holds.

 @param value - the decoded cache file

 @returns the evidence, or {@link NOT_CACHED_EVIDENCE} when its fields are absent or of another kind

 @example
 ```ts
 const evidence = cachedEvidenceOf({ value: { finishedRuns: 1, toolCalls: 0 }, });
 ```
 */
function cachedEvidenceOf({ value, }: { readonly value: unknown },): FinishedRunEvidence | typeof NOT_CACHED_EVIDENCE {
  if (!isRecord(value,)) {
    return NOT_CACHED_EVIDENCE;
  }
  /**
   The evidence member of the cache file.
   */
  const { evidence, } = value;
  if (!isRecord(evidence,)) {
    return NOT_CACHED_EVIDENCE;
  }
  if (((typeof evidence.finishedRuns) !== 'number') || (!Number.isFinite(evidence.finishedRuns,))) {
    return NOT_CACHED_EVIDENCE;
  }
  if (((typeof evidence.toolCalls) !== 'number') || (!Number.isFinite(evidence.toolCalls,))) {
    return NOT_CACHED_EVIDENCE;
  }
  /**
   The optional limit fields, each allowed to be absent but not of another kind.
   */
  const overdue = evidence.overdueMilliseconds;
  /**
   The open-call limit, allowed to be absent but not of another kind.
   */
  const openCall = evidence.openCallMilliseconds;
  if ((overdue !== undefined) && (((typeof overdue) !== 'number') || (!Number.isFinite(overdue,)))) {
    return NOT_CACHED_EVIDENCE;
  }
  if ((openCall !== undefined) && (((typeof openCall) !== 'number') || (!Number.isFinite(openCall,)))) {
    return NOT_CACHED_EVIDENCE;
  }
  return {
    finishedRuns: evidence.finishedRuns,
    toolCalls: evidence.toolCalls,
    ...(overdue === undefined ? {} : { overdueMilliseconds: overdue, }),
    ...(openCall === undefined ? {} : { openCallMilliseconds: openCall, }),
  };
}

/**
 The hidden cache file that sits beside a runs folder, so the runs folder itself holds only run folders.

 @param runsFolder - folder the driver writes one run folder per run into

 @returns the cache file's path in the runs folder's parent

 @example
 ```ts
 const file = evidenceCacheFileOf({ runsFolder: '/runs', });
 ```
 */
function evidenceCacheFileOf({ runsFolder, }: { readonly runsFolder: string },): string {
  /**
   The runs folder as an absolute path, so its parent is a folder a writer can name.
   */
  const absolute = resolve(runsFolder,);
  return join(
    dirname(absolute,),
    `.${basename(absolute,)}-finished-evidence.json`,
  );
}

/**
 Computes the finished runs' evidence, reusing the cache file when no finished run's summary changed since it was written.

 @param runsFolder - folder the driver writes one run folder per run into

 @param compute - how the evidence is read when the cache does not answer, which a test replaces

 @returns what the finished runs in the folder say

 @throws whatever the key's stat or the computation gave

 @example
 ```ts
 const evidence = await evidenceFromFinishedRunsKept({ runsFolder: '/runs', compute: evidenceFromRunsFolder, });
 ```
 */
export async function evidenceFromFinishedRunsKept({
  runsFolder,
  compute,
}: {
  readonly runsFolder: string;
  readonly compute: (request: { readonly runsFolder: string }) => Promise<FinishedRunEvidence>;
},): Promise<FinishedRunEvidence> {
  /**
   The key the runs folder's summaries give now.
   */
  const key = await evidenceCacheKeyOf({ runsFolder, },);
  /**
   The cache file this runs folder keeps its evidence in.
   */
  const cacheFile = evidenceCacheFileOf({ runsFolder, },);
  try {
    /**
     The cache file as it was written.
     */
    const cached: unknown = JSON.parse(await readFile(
      cacheFile,
      'utf8',
    ),);
    /**
     The evidence the cache file holds, when its fields are the ones expected.
     */
    const held = cachedEvidenceOf({ value: cached, },);
    if (
      (held !== NOT_CACHED_EVIDENCE)
      && isRecord(cached,)
      && (cached.key === key)
    ) {
      return held;
    }
  }
  catch (error) {
    // A cache file that is absent, is not JSON, or cannot be read is no cache at all: the evidence is computed from the runs folder.
    void caughtValueText(error,);
  }
  /**
   What the finished runs say, read from the runs folder.
   */
  const evidence = await compute({ runsFolder, },);
  /**
   A name of this write's own, so two drivers writing the cache never share one.
   */
  const temporary = `${cacheFile}.${String(process.pid,)}.${String(Date.now(),)}.tmp`;
  /**
   The cache's text, whose write never fails this reading.
   */
  const text = JSON.stringify({
    key,
    evidence,
  },);
  try {
    await writeFile(
      temporary,
      `${text}\n`,
      'utf8',
    );
    await rename(
      temporary,
      cacheFile,
    );
  }
  catch (error) {
    // A cache that cannot be written costs a later reader the same read, and never fails this one.
    void caughtValueText(error,);
  }
  return evidence;
}

/**
 The evidence of a runs folder, computed from it the first time and then read from the cache file until a summary changes.

 @param runsFolder - folder the driver writes one run folder per run into

 @returns what the finished runs in the folder say

 @throws whatever reading the finished runs or the cache key gave

 @example
 ```ts
 const evidence = await evidenceKeptOfFinishedRuns({ runsFolder: '/runs', });
 ```
 */
export async function evidenceKeptOfFinishedRuns({
  runsFolder,
}: {
  readonly runsFolder: string;
},): Promise<FinishedRunEvidence> {
  return await evidenceFromFinishedRunsKept({
    runsFolder,
    compute: evidenceFromRunsFolder,
  },);
}

//endregion Reading the evidence
