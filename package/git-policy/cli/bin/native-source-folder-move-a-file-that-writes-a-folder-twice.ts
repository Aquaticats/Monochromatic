/**
 The refusal a file earns when it writes one folder the move carries in two spellings, and the reading of one path written
 whole inside a quoted run.
 */

import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import {
  escapeForRegExp,
} from './native-source-folder-move-the-path-rewrites-of-a-move.ts';
import {
  spellingsOfAFolderIn,
  crateChainsOf,
} from './native-source-folder-move-the-spellings-a-file-writes.ts';
import type {
  PathRewrite,
  CarriedFolder,
} from './native-source-folder-move-types.ts';

/**
 Every moved path one file writes two ways, in the words the refusal names them by.

 A move rewrites the spellings of a path it knows: the path from the crate's root, the path as the source root spells it,
 and, for one file, the folders written beside each other as quoted segments. A file that writes one of those spellings and
 another the move does not reach names two places for one path, so the move refuses the file and writes nothing.

 A folder whose target folder keeps its own name is no disagreement: the name stands after the move by design, and the file
 names one place. A folder's files that land under a shelf keep the folder's own name as a path segment there, which is no
 second spelling either: a spelling that stands under a slash is part of a longer path, and a longer path is another
 folder's or a target folder's own. A crate path counts only at the moved folder's own module chain, so the folder of the
 same name that a target folder's own name puts under another shelf is another folder.

 @param path - the file's path, for the refusal's own sentence

 @param before - the file's text before the rewrite

 @param after - the file's text after the rewrite

 @param carried - the folders this move carries

 @param rewrites - the path pairs the move rewrites

 @param sourceRoot - the crate's source root

 @param childFolders - the folders standing inside each folder the move carries

 @returns one sentence for each path the file writes two ways after the rewrite, naming the file and both spellings

 @example
 ```ts
 const refused = spellingsThatDisagree({ path: 'bin/x.ts', before, after, carried, rewrites: paths, sourceRoot: 'native', childFolders: new Set() });
 ```
 */
export function spellingsThatDisagree({
  path,
  before,
  after,
  carried,
  rewrites,
  sourceRoot,
  childFolders,
}: {
  readonly path: string;
  readonly before: string;
  readonly after: string;
  readonly carried: readonly CarriedFolder[];
  readonly rewrites: readonly PathRewrite[];
  readonly sourceRoot: string;
  readonly childFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   One sentence per path the file writes two ways, which is what the refusal names.
   */
  const answer: string[] = [];
  for (const folder of carried) {
    /**
     Whether the folder's own name stands after the move, which a target folder that keeps the name does by design.
     */
    const keepsItsName: boolean = folder.to
      .some(function sameName(target): boolean {
        return lastSegment({
          path: target.endsWith('/',) ? target.slice(
            0,
            -1,
          ) : target,
        },) === folder.from;
      },);
    if (keepsItsName) continue;
    /**
     Whether the move rewrote one of the folder's own paths in this file, which is what makes the folder this file's to
     agree about.
     */
    const rewroteOne: boolean = folder.under
      .some(function fewer(from): boolean {
        return before.split(from,)
          .length
          > after.split(from,)
            .length;
      },);
    if (!rewroteOne) continue;
    /**
     The chains a `crate::` path spells the folder by.
     */
    const crateChains: readonly string[] = crateChainsOf({
      path: folder.pathUnderSrc,
      sourceRoot,
    },);
    /**
     How many times the file wrote each spelling before the rewrite and after it.
     */
    const was: ReadonlyMap<string, number> = spellingsOfAFolderIn({
      text: before,
      name: folder.from,
      crateChains,
      sourceRoot,
      childFolders,
    },);
    /**
     How many times the file writes each spelling after the rewrite.
     */
    const now: ReadonlyMap<string, number> = spellingsOfAFolderIn({
      text: after,
      name: folder.from,
      crateChains,
      sourceRoot,
      childFolders,
    },);
    if ((was.size === 0) || (now.size === 0)) continue;
    answer.push([
      `'${path}' writes the folder '${folder.from}' two ways: this move rewrote its path`,
      `and left ${[...now.keys(),].join(', ',)} standing, where the folder's files stand at ${folder.to
        .join(', ',)} after this move;`,
      'a file that names one folder as two paths is refused, so nothing of this move is written.',
    ].join(' ',),);
  }
  /**
   The source root's own level, which a path from the crate's root carries and the source root's folders do not.
   */
  const level: string = sourceRoot === '' ? '' : `${sourceRoot}/`;
  for (const rewrite of rewrites) {
    if (!rewrite.from
      .startsWith('src/',)) continue;
    /**
     Whether the move rewrote this path in this file, which it did where the file wrote it and the rewrite took it away.
     */
    if (before.split(rewrite.from,)
      .length
      <= after.split(rewrite.from,)
        .length) continue;
    /**
     The path's text under `src/`, and the four spellings of the same path the pair list reaches only some of: with the
     source root's level taken off, with it doubled, and each of those without the crate's `src/`.
     */
    const rest: string = rewrite.from
      .slice('src/'.length,);
    /**
     The path's text with the source root's own level taken off.
     */
    const withoutTheLevel: string = rest.startsWith(level,) ? rest.slice(level.length,) : rest;
    /**
     Each spelling of the same path this file stands with after the rewrite, the pair list's own spelling aside.
     */
    const others: readonly string[] = [...new Set([
      `src/${withoutTheLevel}`,
      withoutTheLevel,
      `src/${level}${rest}`,
      `${level}${rest}`,
    ],),].filter(function another(spelling): boolean {
      if (spelling === rewrite.from) return false;
      /**
       The spelling read with the boundaries the move's own whole-path rewrite uses: a longer path beneath it names
       another folder, and a path segment under a slash is a target folder's own name after this move, so neither is a
       spelling of this one.
       */
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the spelling is read from the move's own pairs, so the pattern is built at run time, and only two lookarounds spell where a spelling stands whole; input: one file's text after the rewrite; backtracking: one escaped literal between two fixed-width lookarounds, so no repetition can nest
      return new RegExp(
        `(?<![A-Za-z0-9_/.-])${escapeForRegExp({ text: spelling, },)}(?![A-Za-z0-9_*-])`,
        'u',
      ).test(after,);
    },);
    if (others.length === 0) continue;
    answer.push([
      `'${path}' writes one moved path two ways: this move rewrote '${rewrite.from}'`,
      `and left ${others.map(function quoted(spelling): string {
        return `'${spelling}'`;
      },)
        .join(', ',)} standing, which name the same file;`,
      'a file left naming one path two ways is refused, so nothing of this move is written.',
    ].join(' ',),);
  }
  return answer;
}

/**
 One text whose `use` items keep the name a renamed module was written under.

 A file that writes `use crate::<folder>::<module>;` and names `<module>::<item>` in its body loses the name when the move
 renames the module where it lands: the path would name the new module and the body's bare name would name nothing. The
 item is written `<path> as <module>`, so the module's own name stays the name the file wrote and no line of a body
 changes.

 @param text - the file's own text

 @param folder - the folder the move carries

 @param placements - the files the move places

 @returns the text with each `use` item of a renamed module given the name the file wrote

 @example
 ```ts
 useNamesKept({ text: 'use crate::a::b;', folder: 'a', placements }); // 'use crate::a::b as b;'
 ```
 */
export function useNamesKept({
  text,
  folder,
  placements
}: {
  readonly text: string;
  readonly folder: string;
  readonly placements: readonly FilePlacement[];
},): string {
  /**
   The text with each renamed module's own `use` item given its name.
   */
  let next: string = text;
  for (const placement of placements) {
    if ((placement.module === placement.targetModule)
      || placement.source
        .endsWith('/mod.rs',)) continue;
    /**
     The two shapes a file writes the module's path in: the moved folder's own pair, and a `super::` path beside it.
     */
    for (const named of [
      `${folder}::${placement.module}`,
      `super::${placement.module}`,
    ]) {
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the module pair is read from the move's own placements, so the pattern is built at run time, and the item's `;` is what the name is written in front of; input: one file's text; backtracking: one escaped literal, one whitespace run and a fixed `;`, so no repetition can nest
      next = next.replaceAll(
        new RegExp(
          `(?<![A-Za-z0-9_])(${escapeForRegExp({ text: named, },)})(\\s*;)`,
          'gu',
        ),
        `$1 as ${placement.module}$2`,
      );
    }
  }
  return next;
}

/**
 One text with one old path replaced by the path it stands for, only where the old path stands whole.

 A path written beside another path of a longer name shares that name's beginning: `super::fs_beneath` stands inside
 `super::fs_beneath_names`, and a replacement that ignores the end of a name rewrites the longer path into a name no
 module answers. One of the two paths ends at a separator, whose next character may be any name; every other one ends at
 a name's last character, and no name character may follow it.

 @param text - the file's own text

 @param from - the old path

 @param to - the path the old path stands for

 @returns the text with every whole occurrence of the old path replaced

 @example
 ```ts
 replaceWholePath({ text: 'super::a_names', from: 'super::a', to: 'super::b' }); // 'super::a_names'
 ```
 */
export function replaceWholePath({
  text,
  from,
  to
}: {
  readonly text: string;
  readonly from: string;
  readonly to: string;
},): string {
  /**
   The old path's last character, which a separator or a name's own last character is.
   */
  const last: string = from.slice(-1,);
  /**
   Whether the old path ends at a separator, after which any character may stand.
   */
  const endsAtASeparator: boolean = (last !== '') && ':/."\''.includes(last,);
  /**
   Whether the old path is a module path that names no crate of its own, which a crate-rooted line writes in front of
   `crate::` as well as bare.
   */
  const isAModulePath: boolean = from.endsWith('::',) && (!from.startsWith('crate::',));
  /**
   Whether the old path is a folder's path with its slash, which stands inside a quoted filesystem path as well as in a
   Rust path: an `include_str!` literal the move already rewrote from its own folder must keep the way it spells, and a
   rewrite of the folder inside it would name a file the tree does not hold.
   */
  const isAFolderPath: boolean = from.endsWith('/',);
  /**
   The old path, as a search that only meets it where it stands whole. No path is met where a name character stands before
   it: a folder named `markdown` stands at the end of a module named `policy_markdown`, and a rewrite of the folder that
   met it there would rename the module's own name. A module path that already carries the target's own segments stands
   under them once, and the crate root's own `crate::` in front of it is written by the rule below instead.
   */
  /**
   Whether the old path names a module beside its file, which a `super::` or `self::` path writes. Such a path stands
   nowhere a colon stands before it: the second `super::` of a `super::super::<module>` path would otherwise be read as the
   beginning of the module's own path, and the rewrite would write one `super::` in front of a `crate::` path.
   */
  const isAModuleBesideItsFile: boolean = from.startsWith('super::',) || from.startsWith('self::',);
  /**
   The lookbehind that keeps a name's own last characters from ending the old path early.
   */
  const guardBefore: string = isAModulePath || isAModuleBesideItsFile ? '(?<![A-Za-z0-9_:])' : '(?<![A-Za-z0-9_])';
  /**
   The search that meets the old path only where it stands whole.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the old path is read from the move's own pairs, so the pattern is built at run time, and only a lookbehind spells where a name character stands before it; input: one file's text; backtracking: one escaped literal between a fixed-width lookbehind and one optional lookahead, so no repetition can nest
  const pattern: RegExp = new RegExp(
    `${guardBefore}${escapeForRegExp({ text: from, },)}${endsAtASeparator ? '' : '(?![A-Za-z0-9_])'}`,
    'gu',
  );
  /**
   The text whose crate-rooted form of the old path is written first, which a bare form may not reach again.
   */
  const rooted: string = isAModulePath
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the old path is read from the move's own pairs, so the pattern is built at run time, and only the crate's own front is written in front of it; input: one file's text; backtracking: two fixed literals and one escaped path, so no repetition can nest
    ? text.replaceAll(
      new RegExp(
        `crate::${escapeForRegExp({ text: from, },)}`,
        'gu',
      ),
      `crate::${to}`,
    )
    : text;
  if (!isAFolderPath) {
    return rooted.replaceAll(
      pattern,
      function stand(): string {
        return to;
      },
    );
  }
  return rooted.replaceAll(
    pattern,
    function stand(
      match: string,
      at: number
    ): string {
      if (insideAQuotedLiteral({
        text: rooted,
        at,
      },)) return match;
      return to;
    },
  );
}

/**
 Whether one position of a text stands inside a double-quoted literal, which a folder's own path in a quoted value does.

 @param text - the text the position stands in

 @param at - the position

 @returns whether an odd number of quotes stand before the position

 @example
 ```ts
 insideAQuotedLiteral({ text: 'include_str!("../a/")', at: 16 }); // true
 ```
 */
function insideAQuotedLiteral({
  text,
  at
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  /**
   The text before the position, split at every quote it holds: an odd count of quotes leaves an even count of parts.
   */
  const parts: readonly string[] = text.slice(
    0,
    at,
  )
    .split('"',);
  return (parts.length % 2) === 0;
}
