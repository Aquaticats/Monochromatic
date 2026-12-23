/**
 Reading and rewriting the Ubuntu runner's `/etc/apt/apt-mirrors.txt`, which APT's mirror method reads through
 `mirror+file:/etc/apt/apt-mirrors.txt` in `/etc/apt/sources.list.d/ubuntu.sources`.

 The runner image's `configure-apt-sources.sh` writes one `<url>` and `priority:<n>` per line (`actions/runner-images`,
 `images/ubuntu/scripts/build/configure-apt-sources.sh:19`, `:24` and `:25`, read 2026-12-23).

 @module
 */

import { readFile, } from 'node:fs/promises';

import { errorTextOf, } from './ci-push-checks-closure-bounded-program.ts';
import {
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region Splitting text into words

/**
 The whitespace-separated words of one text, ignoring empty words.

 @param text - the text to split

 @returns the words in order

 @example
 ```ts
 whitespaceSeparatedWordsOf({ text: 'a\tb c' }); // ['a', 'b', 'c']
 ```
 */
export function whitespaceSeparatedWordsOf({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The words found so far.
   */
  const words: string[] = [];
  for (const spaced of text.split(' ',)) {
    for (const tabbed of spaced.split('\t',)) {
      for (const lined of tabbed.split('\n',)) {
        for (const word of lined.split('\r',)) {
          if (word !== '') words.push(word,);
        }
      }
    }
  }
  return words;
}

//endregion Splitting text into words

//region Reading and switching the mirror list

/**
 One mirror entry of `/etc/apt/apt-mirrors.txt`.
 */
export type AptMirror = {
  /**
   The archive URI, as the mirror method reads it.
   */
  readonly url: string;
  /**
   The entry's priority, lower numbers tried first.
   */
  readonly priority: number;
  /**
   The entry's position in the file, breaking equal priorities.
   */
  readonly order: number;
};

/**
 The mirrors one mirror-list text names, in the order APT tries them.

 Blank lines and lines starting with `#` are ignored, as APT's mirror method ignores them.

 @param text - the mirror list's contents

 @returns the entries, lowest priority number first and then in file order

 @example
 ```ts
 aptMirrorsOf({ text: 'http://one/ubuntu/\tpriority:2\nhttp://two/ubuntu/\tpriority:1\n' });
 // [{ url: 'http://two/ubuntu/', priority: 1, order: 1 }, { url: 'http://one/ubuntu/', priority: 2, order: 0 }]
 ```
 */
export function aptMirrorsOf({ text, }: { readonly text: string; },): readonly AptMirror[] {
  /**
   The entries found so far.
   */
  const mirrors: AptMirror[] = [];
  for (const rawLine of text.split('\n',)) {
    /**
     The line without its carriage return and surrounding whitespace.
     */
    const line = rawLine.endsWith('\r',)
      ? rawLine.slice(
        0,
        -1,
      )
      : rawLine;
    /**
     The line without surrounding whitespace.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('#',)) continue;
    /**
     The line's whitespace-separated words.
     */
    const words = whitespaceSeparatedWordsOf({ text: trimmed, },);
    /**
     The mirror's archive URI.
     */
    const [url,] = words;
    if ((url === undefined) || (url === '')) continue;
    /**
     The lowest priority number the line names, or the last priority when it names none.
     */
    let priority = Number.MAX_SAFE_INTEGER;
    for (const word of words.slice(1,)) {
      if (!word.startsWith('priority:',)) continue;
      /**
       The priority number after the colon.
       */
      const value = Number(word.slice('priority:'.length,),);
      if (Number.isSafeInteger(value,)) priority = value;
    }
    mirrors.push({
      url,
      priority,
      order: mirrors.length,
    },);
  }
  return [...mirrors,].toSorted(function byPriorityThenOrder(
    left: AptMirror,
    right: AptMirror,
  ): number {
    if (left.priority !== right.priority) return left.priority - right.priority;
    return left.order - right.order;
  },);
}

/**
 The mirror-list text with one mirror moved first, every entry renumbered from priority 1.

 @param mirrors - the entries in their current priority order

 @param preferredUrl - the mirror to put first

 @returns the new mirror-list text, one `<url>` and `priority:<n>` per line

 @throws {@link Error} When the preferred mirror is not one of the entries

 @example
 ```ts
 switchedMirrorTextOf({ mirrors, preferredUrl: 'https://archive.ubuntu.com/ubuntu/' });
 ```
 */
export function switchedMirrorTextOf({
  mirrors,
  preferredUrl,
}: {
  readonly mirrors: readonly AptMirror[];
  readonly preferredUrl: string;
},): string {
  /**
   The entry moved to the front.
   */
  const preferred = mirrors.find(function isPreferred(mirror: AptMirror,): boolean {
    return mirror.url === preferredUrl;
  },);
  if (preferred === undefined) throw new Error(`The mirror ${preferredUrl} is not in the mirror list`,);
  /**
   The entries other than the preferred one, in their current order.
   */
  const rest = mirrors.filter(function isNotPreferred(mirror: AptMirror,): boolean {
    return mirror !== preferred;
  },);
  /**
   The entries in the order the new file lists them.
   */
  const ordered: readonly AptMirror[] = [
    preferred,
    ...rest,
  ];
  /**
   One mirror-list line per entry.
   */
  const lines = ordered.map(function lineOf(
    mirror: AptMirror,
    at: number,
  ): string {
    return `${mirror.url}\tpriority:${String(at + 1,)}`;
  },);
  return `${lines.join('\n',)}\n`;
}

/**
 The mirrors a mirror-list file names, or an empty list when the file is absent.

 @param path - the mirror-list path

 @returns the entries in APT's priority order

 @throws {@link StepExitError} With status 1 when the file cannot be read for a reason other than absence

 @example
 ```ts
 const mirrors = await readMirrorsOf({ path: '/etc/apt/apt-mirrors.txt' });
 ```
 */
export async function readMirrorsOf({
  path,
}: {
  readonly path: string;
},): Promise<readonly AptMirror[]> {
  try {
    /**
     The file's contents.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    return aptMirrorsOf({ text, },);
  }
  catch (error) {
    // A missing mirror list leaves no mirror to switch to; every other read failure is a real one.
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    sayOnStandardError(`::error::The Ubuntu mirror list ${path} could not be read (${errorTextOf(error,)}), so the step cannot know which mirrors to try. Restore the runner's ${path}, or unset CLOSURE_APT_MIRRORS_FILE to use the standard path.`,);
    throw new StepExitError(1,);
  }
}

//endregion Reading and switching the mirror list
