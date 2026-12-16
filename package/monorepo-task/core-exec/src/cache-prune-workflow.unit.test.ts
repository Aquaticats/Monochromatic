/**
 Checks that the cache families the workflows write are the families `cache-prune.yml` prunes.

 The prune workflow reads its patterns from the `FAMILIES` list in its inline Node step and keeps the newest entry
 of each captured family on each ref. A family whose key shape no pattern captures is never pruned, so its superseded
 entries stay until the seven-day idle rule or the ten-gigabyte cap evicts them.

 The key here is built the way the workflow builds it: the runner's operating system and architecture, then the
 SHA-256 hex digest `hashFiles` writes for the lock file. The digest's text is a stand-in for two lock file contents,
 never a captured repository digest.
 */

import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Reading the prune workflow's family list

/**
 The workflow whose family patterns are read.
 */
const WORKFLOW_PATH = new URL('../../../../.github/workflows/cache-prune.yml', import.meta.url,);

/**
 Whole text of the workflow.
 */
const workflow = await readFile(WORKFLOW_PATH, 'utf8',);

/**
 Reads every regular expression literal out of the workflow's `FAMILIES` list.

 @param text - whole text of `cache-prune.yml`

 @returns the compiled family patterns, in the order the workflow writes them

 @throws {@link Error} When the list or one of its `/u` literals cannot be read
 */
function familyPatterns(text: string,): readonly RegExp[] {
  /**
   Marker that opens the list declaration.
   */
  const marker = 'const FAMILIES = [';
  /**
   Offset of the list declaration.
   */
  const start = text.indexOf(marker,);
  if (start === (-1))
    throw new Error('cache-prune.yml holds no FAMILIES list',);
  /**
   Offset after the list's opening bracket.
   */
  const bodyStart = start + marker.length;
  /**
   Offset of the indented closing bracket that ends the list.
   */
  const end = text.indexOf('\n        ]', bodyStart,);
  if (end === (-1))
    throw new Error('cache-prune.yml FAMILIES list has no closing bracket',);
  const patterns: RegExp[] = [];
  for (const rawLine of text.slice(bodyStart, end,).split('\n',)) {
    /**
     Trimmed line, so a comment or an indented literal can be told apart.
     */
    const line = rawLine.trim();
    if ((!line.startsWith('/',)) || line.startsWith('//',))
      continue;
    /**
     Offset of the `/u` terminator at the end of the literal.
     */
    const close = line.lastIndexOf('/u',);
    if (close <= 0)
      throw new Error(`cache-prune.yml family line has no /u terminator: ${line}`,);
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: cache-prune.yml declares its family patterns as regex literals, so the test must compile the exact text it reads; input-bound: each source is one line of that workflow file and each key is built locally; backtracking-safety: the repository's own family patterns run over one key, with no nested repetition.
    patterns.push(new RegExp(line.slice(1, close,), 'u',),);
  }
  if (patterns.length === 0)
    throw new Error('cache-prune.yml FAMILIES list holds no pattern',);
  return patterns;
}

//endregion

//region Building keys the way the workflow does

/**
 Computes the SHA-256 hex digest the workflow's `hashFiles` writes.

 @param contents - stand-in text for one lock file

 @returns the 64-character hexadecimal digest

 @example
 ```ts
 lockHash('current').length === 64;
 ```
 */
function lockHash(contents: string,): string {
  return createHash('sha256',)
    .update(contents,)
    .digest('hex',);
}

/**
 Builds a `music-player-notices-v1` key for one runner and lock file.

 @param options - the runner's operating system and architecture, and the lock file's stand-in contents

 @returns the cache key the notices job writes

 @example
 ```ts
 noticesKey({ os: 'Linux', arch: 'X64', contents: 'lock' });
 ```
 */
function noticesKey({
  os,
  arch,
  contents,
}: {
  readonly os: string;
  readonly arch: string;
  readonly contents: string;
}): string {
  return `music-player-notices-v1-${os}-${arch}-${lockHash(contents,)}`;
}

//endregion

await describe({
  name: 'cache-prune workflow families',
  children: [
    it({
      name: 'groups two music-player-notices-v1 lock hashes under one family for each runner',
      fn: async () => {
        /**
         The family patterns the workflow declares.
         */
        const patterns = familyPatterns(workflow,);
        /**
         Finds the first family pattern that captures a key, and its captured family.

         @param key - cache key built from the workflow's own shape
         @returns the captured family
         @throws {@link Error} When no family pattern captures the key
         */
        const familyOf = (key: string,): string => {
          for (const pattern of patterns) {
            const match = pattern.exec(key,);
            if (match === null)
              continue;
            const [, captured,] = match;
            if (captured === undefined)
              throw new Error(`cache-prune.yml pattern captured no family from ${key}`,);
            return captured;
          }
          throw new Error(`no cache-prune.yml family pattern captures ${key}`,);
        };
        for (const runner of [
          { os: 'Linux', arch: 'X64', },
          { os: 'macOS', arch: 'ARM64', },
          { os: 'Windows', arch: 'X64', },
        ]) {
          const current = noticesKey({ ...runner, contents: 'current Cargo.lock', },);
          const superseded = noticesKey({ ...runner, contents: 'previous Cargo.lock', },);
          const expected = `music-player-notices-v1-${runner.os}-${runner.arch}`;
          expect(current,).not.toBe(superseded,);
          expect(familyOf(current,),).toBe(expected,);
          expect(familyOf(superseded,),).toBe(expected,);
        }
      },
    },),
  ],
},);
