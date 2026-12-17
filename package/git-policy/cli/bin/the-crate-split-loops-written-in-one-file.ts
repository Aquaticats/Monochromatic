/**
 The names one source file declares and the paths it writes, read in one pass over its characters.

 A path is read in each form the crate writes it: `crate::`, `self::`, `super::` and the library crate's own name at the
 front, a `use` declaration's brace list with each entry a path of its own, and a path anywhere else in the file, a macro
 body included. The names a file declares are read in the same pass, because a use is followed to the file that defines
 the item only when a declaration of that name is found.

 Comments, string literals, raw strings and character literals are skipped, so a path written inside one is no use.

 The reading is one linear pass over the text (`AGENTS.md`, rule `RG2`): the place it stands at never moves backwards, and
 every look ahead stands where the reader already is.

 @module
 */

import {
  afterBlanks,
  chainAfter,
  codeAt,
  nameAt,
  startsAName,
} from './the-crate-split-loops-source-characters.ts';
import { afterLiteral, } from './the-crate-split-loops-source-literals.ts';

import {
  type PathWritten,
  type NamedPath,
  type OneFileScan,
  type Reading,
  PUBLICATION_RESETS,
  MAY_OPEN_A_LITERAL,
  EXCLAMATION,
  DECLARING_KEYWORDS,
  PUBLICATION_RESET_WORDS,
  readUse,
  declaredNameAt,
} from './the-crate-split-loops-written-in-one-file-the-names-and-paths.ts';

export type {
  PathWritten,
  NamedPath,
  OneFileScan,
} from './the-crate-split-loops-written-in-one-file-the-names-and-paths.ts';

/**
 Read one source file's declarations and paths.

 @param text - the file's text

 @param crateNames - the names the crate's own root is written with, besides `crate`, `self` and `super`

 @returns the names the file declares, the paths its use declarations write, and every other path it writes

 @example
 ```ts
 const scan = scanOf({ text: 'use crate::lock;\n', crateNames: ['git_policy_cli'] });
 ```
 */
export function scanOf({
  text,
  crateNames,
}: {
  readonly text: string;
  readonly crateNames: readonly string[];
},): OneFileScan {
  return (function readFile(): OneFileScan {
    /**
     Every name a declaration of this file defines.
     */
    const definitions = new Set<string>();
    /**
     The paths this file's use declarations write.
     */
    const named: NamedPath[] = [];
    /**
     Every other path this file writes.
     */
    const paths: PathWritten[] = [];
    /**
     The macro names this file exports at the crate root.
     */
    const rootMacros = new Set<string>();
    /**
     Where the pass stands, and what the last statement published.
     */
    const reading: Reading = {
      at: 0,
      published: false,
      exporting: false,
    };
    while (reading.at < text.length) {
      reading.at = afterBlanks({
        text,
        at: reading.at,
      },);
      if (reading.at >= text.length)
        break;
      /**
       The code point at this place.
       */
      const code = codeAt({
        text,
        at: reading.at,
      },);
      if (MAY_OPEN_A_LITERAL.has(code,)) {
        /**
         The literal that begins here, when one does.
         */
        const literal = afterLiteral({
          text,
          at: reading.at,
        },);
        if (literal.after !== undefined) {
          reading.at = literal.after;
          continue;
        }
      }
      if (PUBLICATION_RESETS.has(code,)) {
        reading.published = false;
        reading.exporting = false;
      }
      if (!startsAName(code,)) {
        reading.at += 1;
        continue;
      }
      /**
       The word at this place, which is a keyword, a name, or neither.
       */
      const word = nameAt({
        text,
        at: reading.at,
      },);
      if (word.name === undefined) {
        reading.at += 1;
        continue;
      }
      reading.at = word.after;
      if (word.name === 'pub') {
        reading.published = true;
        continue;
      }
      if (word.name === 'macro_export') {
        reading.exporting = true;
        continue;
      }
      if (word.name === 'use') {
        /**
         The entries this declaration writes.
         */
        const written = readUse({
          text,
          at: reading.at,
          published: reading.published,
        },);
        named.push(...written.named,);
        reading.published = false;
        reading.at = written.after;
        continue;
      }
      if (PUBLICATION_RESET_WORDS.has(word.name,))
        reading.published = false;
      if (word.name === 'macro_rules') {
        /**
         Where the macro's name stands, past the exclamation mark a macro declaration writes.
         */
        const namePlace = codeAt({
          text,
          at: reading.at,
        },) === EXCLAMATION
          ? reading.at + 1
          : reading.at;
        /**
         The macro's name.
         */
        const macroName = nameAt({
          text,
          at: afterBlanks({
            text,
            at: namePlace,
          },),
        },);
        if (macroName.name !== undefined) {
          definitions.add(macroName.name,);
          if (reading.exporting)
            rootMacros.add(macroName.name,);
        }
        reading.exporting = false;
        reading.at = macroName.name === undefined ? namePlace : macroName.after;
        continue;
      }
      if (DECLARING_KEYWORDS.has(word.name,)) {
        /**
         The name this declaration writes.
         */
        const declared = declaredNameAt({
          text,
          at: reading.at,
        },);
        if (declared.name !== undefined)
          definitions.add(declared.name,);
        reading.at = declared.after;
        continue;
      }
      if (crateNames.includes(word.name,) || (word.name === 'crate')
        || (word.name === 'self')
        || (word.name === 'super')) {
        /**
         The segments after this keyword.

         A keyword standing alone names no file: `pub(crate)` writes one, and so does a `self` whose field is read with a
         dot rather than a path separator.
         */
        const chain = chainAfter({
          text,
          at: reading.at,
        },);
        if (chain.rest
          .length
          > 0) {
          paths.push({
            written: [
              word.name,
              ...chain.rest,
            ].join('::',),
            segments: [
              word.name,
              ...chain.rest,
            ],
            glob: false,
          },);
        }
        reading.at = chain.after;
      }
    }
    return {
      definitions,
      named,
      paths,
      rootMacros,
    };
  })();
}
