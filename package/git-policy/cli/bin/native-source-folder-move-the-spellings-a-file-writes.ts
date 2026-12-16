/**
 Every spelling of a folder's name a file can write, and the refusal a file earns when it writes one folder two ways.
 */

import {
  modulePathOfFolder,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  escapeForRegExp,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import {
  THE_FILE_SUFFIXES_A_MOVE_READS,
} from './native-source-folder-move-types.ts';

/**
 The pattern that reads one folder's own spelling as a path segment, and only where it stands whole.

 @param spelled - the spelling, already escaped for a pattern

 @returns the pattern's own source

 @example
 ```ts
 theFolderSpellingPattern({ spelled: 'src\\/lock' });
 ```
 */
function theFolderSpellingPattern({ spelled, }: {
  readonly spelled: string;
}): string {
  return `(?<![A-Za-z0-9_/.-])${spelled}/(?![A-Za-z0-9_*-])`;
}

/**
 The shapes a text writes one folder's own name in, besides the paths a move rewrites: a path segment, a module segment
 and an element of a run of quoted path segments.

 A path segment is read with the boundaries the move's own whole-path rewrite uses, and any character of a longer segment
 before it is no separator: a folder's files that land under a shelf keep the folder's own name as a segment there
 (`src/the_parts_of_a_root_scan/the_zfs_kernel_gate/gate_paths.rs`), `merge/word_merge_corpus/` stays when `merge/`'s files
 leave, `src/lock/index_lock.rs` is the path the rewrites list carries, and a name a longer segment carries (`config` in
 `~/.config/`) names no folder of this crate. A module segment is counted only under the
 crate's own name and at the folder's own module chain, so `std::process::Command` names another crate's module, a segment
 that names a folder standing inside this one names that folder rather than this one, so
 `crate::invocation::typed_network_command_relay::Relay` is no spelling of `invocation` while this move carries no part of
 the child, and a folder of the same name standing under another shelf is another folder, so
 `crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::x` is no spelling of
 `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`. A word is counted only where it stands as one
 element of a run of two or more quoted path segments that is a path's: a run whose segments name no part of a path is a
 command's argument array (`&["push", "--quiet", "origin", "main"]`), and a lone quoted word names no path at all.

 @param text - the file's own text
 
 @param name - the folder's own name
 
 @param crateChains - the module chains a `crate::` path spells the folder by, each as a `crate::` path joins it
 
 @param sourceRoot - the crate's source root, which a path of the crate begins at
 
 @param childFolders - the names of the folders standing directly inside the carried one

 @returns how many times the text writes each spelling, keyed by the spelling

 @example
 ```ts
 spellingsOfAFolderIn({ text: "join(root, 'src', 'native', 'lock')", name: 'lock', crateChains: ['lock'], sourceRoot: 'native', childFolders: new Set() }); // new Map([["a run's 'lock'", 1]])
 ```
 */
export function spellingsOfAFolderIn({
  text,
  name,
  crateChains,
  sourceRoot,
  childFolders,
}: {
  readonly text: string;
  readonly name: string;
  readonly crateChains: readonly string[];
  readonly sourceRoot: string;
  readonly childFolders: ReadonlySet<string>;
},): ReadonlyMap<string, number> {
  /**
   How many times the text writes each spelling.
   */
  const found = new Map<string, number>();
  /**
   The folder's own name as a pattern reads it.
   */
  const spelled: string = escapeForRegExp({ text: name, },);
  /**
   The folders standing inside this one, which a path names after it and which this move carries no part of.
   */
  const notAFolderInside: string = childFolders.size === 0
    ? ''
    : `(?!${[...childFolders,].map(function escaped(child): string {
      return escapeForRegExp({ text: child, },);
    },)
      .join('|',)}::)`;
  /**
   Each spelling with the pattern that finds it, read with its own boundaries.
   */
  const patterns: readonly {
    readonly spelling: string;
    readonly pattern: RegExp
  }[] = [
    {
      spelling: `${name}/`,
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own name is read from the move, so the pattern is built at run time and only a lookbehind spells the boundary; input: one text of one file a move reads; backtracking: one literal, one character class and two fixed-width lookarounds, so no repetition can nest
      pattern: new RegExp(
        theFolderSpellingPattern({ spelled, },),
        'gu',
      ),
    },
    ...crateChains.map(function cratePath(chain): {
      readonly spelling: string;
      readonly pattern: RegExp
    } {
      return {
        spelling: `crate::${chain}::`,
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the folder's own module chain is read from the move, so the pattern is built at run time; input: one text of one file a move reads; backtracking: the chain and the names of the folders inside it are escaped literals, so nothing repeats and no character can be matched by two steps
        pattern: new RegExp(
          `crate::${escapeForRegExp({ text: chain, },)}::${notAFolderInside}`,
          'gu',
        ),
      };
    },),
  ];
  for (const {
    spelling,
    pattern,
  } of patterns) {
    /**
     How many times the file writes this spelling of the folder.
     */
    const count: number = text.match(pattern,)
      ?.length
      ?? 0;
    if (count > 0) found.set(
      spelling,
      (found.get(spelling,) ?? 0) + count,
    );
  }
  /**
   How many runs of quoted path segments write the folder's own name.
   */
  const runs: number = quotedPathRunsIn({
    text,
    name,
    sourceRoot,
  },);
  if (runs > 0) found.set(
    `a run's '${name}'`,
    (found.get(`a run's '${name}'`,) ?? 0) + runs,
  );
  return found;
}

/**
 How many runs of quoted path segments write one folder's own name.

 A run is the quoted strings a line writes beside each other with commas between them, which is how a path is written as
 the segments it joins. A command's argument array is written the same way, so the folder's own name in a run is a
 spelling of a path in exactly two shapes: it stands after a segment the crate's paths begin at (`src`, the source root's
 own name, `.` or `..`), or the segments after it are the plain names of one path and the last of them is a file
 (`'source_folder', 'nested', 'first_module.rs'`). A word that names an absolute path elsewhere in the run is no part of
 the folder's path: `&["-C", "/nonexistent/repository", "push", "origin", "main"]` names a folder in no path, and neither
 does `&["push", "origin", "main"]`.

 @param text - the file's own text
 
 @param name - the folder's own name
 
 @param sourceRoot - the crate's source root, which a path of the crate begins at

 @returns how many runs of path segments write the folder's own name

 @example
 ```ts
 quotedPathRunsIn({ text: "&[\"push\", \"origin\", \"main\"]", name: 'push', sourceRoot: '' }); // 0
 ```
 */
function quotedPathRunsIn({
  text,
  name,
  sourceRoot,
}: {
  readonly text: string;
  readonly name: string;
  readonly sourceRoot: string;
},): number {
  /**
   How many runs of path segments write the folder's own name.
   */
  let runs: number = 0;
  /**
   Each run of two or more quoted strings standing beside each other, with the quote marks around each of them.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a run is a quoted string, a comma and another quoted string, which no index scan reads without writing the same matcher by hand; input: one text of one file a move reads; backtracking: each step consumes a quote, a run of non-quotes and a comma, so a step matches no character another step can
  const quotedRuns: IterableIterator<RegExpMatchArray> = text.matchAll(
    /(?<quote>['"])[^'"]*\k<quote>(?:\s*,\s*(?<again>['"])[^'"]*\k<again>)*/gu,
  );
  for (const run of quotedRuns) {
    /**
     The segments the run writes, without their quote marks.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the segments of the run are the quoted strings it holds, which this reads with the one matcher the run itself was found by; input: one run of one file's text; backtracking: a quote, non-quotes and the same quote, so every attempt stops at the first quote of the other kind
    const segments: readonly string[] = [...run[0]
      .matchAll(/(?<quote>['"])[^'"]*\k<quote>/gu,)]
      .map(function withoutItsQuotes(segment): string {
        return segment[0]
          .slice(
          1,
          -1,
          );
      },);
    if (segments.length < 2) continue;
    /**
     Whether one of the folder's own names in this run is a spelling of a path, in one of the two shapes a path's folders
     are written in.
     */
    const spellsAPath: boolean = segments.some(function isTheFolderInAPath(
      segment,
      position
    ): boolean {
      if (segment !== name) return false;
      /**
       The segment the run climbs into the folder from, when it writes one.
       */
      const root = segments[position - 1];
      if ((root !== undefined) && isARootOfAPath({
        segment: root,
        sourceRoot,
      },)) return true;
      /**
       The segments the run writes after the folder, which are one path's plain names when it writes a deeper path.
       */
      const after: readonly string[] = segments.slice(position + 1,);
      if ((after.length === 0) || (!after.every(isAPlainPathName,))) return false;
      /**
       The last name of the path the run writes, which is the file when the run writes one.
       */
      const last = after.at(-1,);
      return (last !== undefined) && isAFileName({ segment: last, },);
    },);
    if (!spellsAPath) continue;
    runs++;
  }
  return runs;
}

/**
 Whether one quoted segment of a run is a segment a path of this crate climbs in from: its `src`, the source root's own
 name, or the folder above a name.

 @param segment - the segment's own text
 
 @param sourceRoot - the crate's source root, which a path of the crate begins at

 @returns whether a path of this crate begins at the segment

 @example
 ```ts
 isARootOfAPath({ segment: 'native', sourceRoot: 'native' }); // true
 isARootOfAPath({ segment: '/nonexistent/repository', sourceRoot: '' }); // false
 ```
 */
function isARootOfAPath({
  segment,
  sourceRoot,
}: {
  readonly segment: string;
  readonly sourceRoot: string;
},): boolean {
  if (segment === 'src') return true;
  if ((sourceRoot !== '') && (segment === sourceRoot)) return true;
  return (segment === '.') || (segment === '..');
}

/**
 Whether one quoted segment of a run is a plain name of a path, which a flag or a whole path written in one segment is not.

 @param segment - the segment's own text

 @returns whether the segment is one name of a path

 @example
 ```ts
 isAPlainPathName('nested'); // true
 isAPlainPathName('--quiet'); // false
 ```
 */
function isAPlainPathName(segment: string,): boolean {
  if ((segment === '.') || (segment === '..')) return true;
  /**
   The segment's first character, which no flag and no hidden name begins at.
   */
  const [first,] = segment;
  if ((first === undefined) || (first === '-')
    || (first === '.')) return false;
  for (const character of segment) {
    if ((character === '-') || (character === '_')
      || (character === '.')) continue;
    if ((character >= '0') && (character <= '9')) continue;
    if ((character >= 'A') && (character <= 'Z')) continue;
    if ((character >= 'a') && (character <= 'z')) continue;
    return false;
  }
  return true;
}

/**
 Whether one quoted segment of a run is a file the move reads, which ends the path a run writes.

 @param segment - the segment's own text

 @returns whether the segment names a file

 @example
 ```ts
 isAFileName({ segment: 'first_module.rs' }); // true
 isAFileName({ segment: 'main' }); // false
 ```
 */
function isAFileName({ segment, }: {
  readonly segment: string;
},): boolean {
  return THE_FILE_SUFFIXES_A_MOVE_READS.some(function endsWith(suffix): boolean {
    return segment.endsWith(suffix,);
  },);
}

/**
 The module chains a `crate::` path spells one folder by: the folder's own path under the source root's level, which is
 what a move rewrites, and, while the folder stands under that level, the same path with the level in front, which the
 crate's own module tree spells after `crate::` beside the first.

 A crate path names a folder by its own chain and no other: a chain of another shelf that ends in the folder's own name
 names that shelf's folder, and a path that ends in the folder's own name after any chain at all belongs to whichever
 folder the chain above it holds.

 @param path - the folder's own path under `src/` before the move
 
 @param sourceRoot - the crate's source root

 @returns each chain, as a `crate::` path joins its segments, and the empty text for a folder that is the source root itself,
 whose own chain under the level is empty and whose pattern therefore matches no text

 @example
 ```ts
 crateChainsOf({ path: 'safe_file_saving/saving_files_so_a_crash_leaves_no_half_file', sourceRoot: '' }); // ['safe_file_saving::saving_files_so_a_crash_leaves_no_half_file']
 crateChainsOf({ path: 'native/lock', sourceRoot: 'native' }); // ['lock', 'native::lock']
 ```
 */
export function crateChainsOf({
  path,
  sourceRoot,
}: {
  readonly path: string;
  readonly sourceRoot: string;
},): readonly string[] {
  /**
   The folder's own chain without the source root's level, which is what a `crate::` path spells.
   */
  const underTheRoot: string = modulePathOfFolder({
    path,
    sourceRoot,
  },)
    .split('/',)
    .join('::',);
  /**
   The same path with the level in front, which is a second chain only while the folder stands under that level.
   */
  const carryingTheRoot: string = path.split('/',)
    .join('::',);
  return carryingTheRoot === underTheRoot ? [underTheRoot,] : [
    underTheRoot,
    carryingTheRoot,
  ];
}
