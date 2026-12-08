/**
 The paths one text of the crate writes: `crate::`, `super::` and `self::` paths, each entry of a brace list a path of its
 own, and the place each path's names end at.

 A path's word is read wherever the text writes it and only where no name touches it, so `mycrate::thing` is no path from
 the crate root. A brace list is read as the entries it holds, which
 `the-crate-split-rounds-left-entries-in-a-brace-list.ts` reads, and a list a comment opens is read inside that comment,
 which `the-crate-split-rounds-left-comments-of-a-text.ts` answers the end of. The characters all three files ask for stand
 in `the-crate-split-rounds-left-path-characters.ts`.

 The module each path names, and the order the crates stand in, are `the-crate-split-rounds-left-library-uses.ts`.
 */
import { isNameCharacter, } from './the-crate-split-rounds-left-lines.ts';
import {
  type NonCodePiece,
  nonCodePiecesIn,
} from './the-crate-split-rounds-left-comments-of-a-text.ts';
import { braceListFrom, } from './the-crate-split-rounds-left-entries-in-a-brace-list.ts';
import {
  AT_THE_CRATE_ROOT,
  AT_THE_MODULE_ABOVE,
  AT_THIS_MODULE,
  BRACE_OPEN,
  NAME_SEPARATOR,
  namesFrom,
  ONE_MODULE_ABOVE,
} from './the-crate-split-rounds-left-path-characters.ts';

//region The paths one text writes

/**
 The word a path begins with, which says where its names are read from: the crate root, the module of the file that
 holds it, or a module above that one.
 */
export type PathBeginning = 'crate' | 'self' | 'super';

/**
 Every beginning a path may carry, in the order a line about them names them.
 */
export const PATH_BEGINNINGS: readonly PathBeginning[] = [
  'crate',
  'super',
  'self',
];

/**
 One path a text writes, as a reading of its module needs it.

 `upSteps` counts the `super::` words a path begins with, which is how many modules above the file's own its names are
 read from; it is zero for a path that begins `crate::` or `self::`. `inBraceList` says the path was written as an entry
 of a brace list rather than on its own, which a line about the count says so a reader knows what the count covers.
 */
export type PathInText = {
  readonly beginning: PathBeginning;
  readonly upSteps: number;
  readonly segments: readonly string[];
  readonly inBraceList: boolean;
};

/**
 The spelling a path's first names are written with: the word it begins with, repeated once for each module above its
 own when it begins `super::`.

 @param beginning - the word the path begins with

 @param upSteps - how many `super::` words the path begins with

 @returns the text the path's first name follows

 @example
 ```ts
 const written = writtenBeginningOf({ beginning: 'super', upSteps: 2 });
 ```
 */
export function writtenBeginningOf({
  beginning,
  upSteps,
}: {
  readonly beginning: PathBeginning;
  readonly upSteps: number;
},): string {
  if (beginning === 'crate')
    return AT_THE_CRATE_ROOT;
  if (beginning === 'self')
    return AT_THIS_MODULE;
  return AT_THE_MODULE_ABOVE.repeat(upSteps,);
}

/**
 The path as the file wrote it, which a reader can search the file for.

 @param path - the path a reading found

 @returns the path's beginning and names, as one text

 @example
 ```ts
 const written = pathText({ path: { beginning: 'super', upSteps: 1, segments: ['names'], inBraceList: false } });
 ```
 */
export function pathText({ path, }: {
  readonly path: PathInText;
},): string {
  /**
   The word the path begins with.
   */
  const beginning = writtenBeginningOf({
    beginning: path.beginning,
    upSteps: path.upSteps,
  },);
  /**
   The names the path writes after that word.
   */
  const names = path.segments
    .join(NAME_SEPARATOR,);
  return `${beginning}${names}`;
}

/**
 The word a line names a path's beginning by, which is the text every path of that beginning follows.

 @param beginning - the word the paths begin with

 @returns the beginning as a line about a count of those paths writes it

 @example
 ```ts
 const named = beginningText({ beginning: 'crate' });
 ```
 */
export function beginningText({ beginning, }: {
  readonly beginning: PathBeginning;
},): string {
  return writtenBeginningOf({
    beginning,
    upSteps: ONE_MODULE_ABOVE,
  },);
}

/**
 Where a path begins, and which word it begins with.
 */
export type PathBeginningFound = {
  readonly at: number;
  readonly beginning: PathBeginning;
};

/**
 Whether the character before one place in a text is part of a name, which a path's own word must not be.

 A word inside a longer name is no beginning: the `crate::` of `mycrate::thing` is not a path from the crate root, and
 the `self::` of `myself::thing` is not a path from this module.

 @param text - the text to read

 @param at - the place a path's word would begin at

 @returns true when the character before that place may stand in a name

 @example
 ```ts
 const inside = nameTouches({ text: 'mycrate::thing', at: 2 });
 ```
 */
export function nameTouches({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  if (at <= 0)
    return false;
  return isNameCharacter({
    line: text,
    index: at - 1,
  },);
}

/**
 Every place a path begins at in one text, in the order the text writes them.

 A beginning inside a brace list an entry of which the reading has already taken is still yielded here; the reading that
 asks for the paths skips it, because the entry it stands in was read as that entry.

 @param text - the text to read

 @returns each place a path begins at, with the word it begins with

 @example
 ```ts
 const beginnings = [...beginningsIn({ text: 'use super::names;' })];
 ```
 */
function* beginningsIn({ text, }: {
  readonly text: string;
},): Generator<PathBeginningFound> {
  for (let at = 0; at < text.length; at += 1) {
    if (nameTouches({
      text,
      at,
    },))
      continue;
    for (const beginning of PATH_BEGINNINGS) {
      if (!text.startsWith(
        writtenBeginningOf({
          beginning,
          upSteps: ONE_MODULE_ABOVE,
        },),
        at,
      ))
        continue;
      yield {
        at,
        beginning,
      };
    }
  }
}

/**
 One path's reading: the paths it writes, which are the path itself and no entry of a brace list, or one path for each
 entry of the list it names; and the place the reading ended at.

 @param text - the text to read

 @param at - the place the path's word begins at

 @param beginning - the word the path begins with

 @param pieces - every piece of the text that is not code, in the order the text writes them

 @returns the paths this one place writes, and where to go on reading

 @example
 ```ts
 const read = onePathFrom({ text: 'super::{a, b}', at: 0, beginning: 'super', pieces: [] });
 ```
 */
function onePathFrom({
  text,
  at,
  beginning,
  pieces,
}: {
  readonly text: string;
  readonly at: number;
  readonly beginning: PathBeginning;
  readonly pieces: readonly NonCodePiece[];
},): {
  readonly paths: readonly PathInText[];
  readonly end: number
} {
  /**
   Where the path's names begin, which a `super::` path moves up from once for each `super::` it writes.
   */
  const from = { at: at
    + writtenBeginningOf({
      beginning,
      upSteps: ONE_MODULE_ABOVE,
    },)
      .length, };
  /**
   How many modules above the file's own the path's names are read from.
   */
  const steps = { above: beginning === 'super' ? ONE_MODULE_ABOVE : 0, };
  if (beginning === 'super') {
    while (text.startsWith(
      AT_THE_MODULE_ABOVE,
      from.at,
    )) {
      steps.above += ONE_MODULE_ABOVE;
      from.at += AT_THE_MODULE_ABOVE.length;
    }
  }
  /**
   The names written on the path's own line, up to the brace list it may open.
   */
  const {
    segments,
    end,
  } = namesFrom({
    text,
    from: from.at,
  },);
  /**
   Whether the brace after the names is a list of a `use`, which stands only where a separator ends the names: a name that
   touches a brace with no separator before it is a struct literal's own brace, and the names inside it are no entries.
   */
  const opensAList = (text.charAt(end,) === BRACE_OPEN)
    && ((end === from.at) || (text.charAt(end - 1,) === ':'));
  if (!opensAList) {
    return {
      paths: [{
        beginning,
        upSteps: steps.above,
        segments,
        inBraceList: false,
      },],
      end,
    };
  }
  /**
   The entries of the list this path opens, each with the names written before the list in front of it.
   */
  const list = braceListFrom({
    text,
    at: end,
    pieces,
  },);
  return {
    paths: list.entries
      .map(function entryOf(names) {
        return {
          beginning,
          upSteps: steps.above,
          segments: [
            ...segments,
            ...names,
          ],
          inBraceList: true,
        };
      },),
    end: list.end,
  };
}

/**
 The paths one text writes, in the order the text writes them, each entry of a brace list a path of its own.

 A path is read wherever the text writes one, in a body and in a comment alike, because a reader of this reading that
 skipped one kind of text would count a use in one file and nothing of the same use in another. What a text says in its
 words rather than in its code is a path this reading counts, which is a limit of reading a text rather than a tree.

 @param text - one source file's text

 @returns every path the text writes

 @example
 ```ts
 const paths = pathsIn({ text: 'use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::rename_noreplace;' });
 ```
 */
export function pathsIn({ text, }: {
  readonly text: string;
},): readonly PathInText[] {
  /**
   The paths found so far.
   */
  const paths: PathInText[] = [];
  /**
   Every literal and every comment the text writes, read once so that no list's own reading walks the text again.
   */
  const pieces = nonCodePiecesIn({ text, },);
  /**
   Where the reading stands in the text: a beginning before this place was an entry of a brace list already read.
   */
  const skip = { until: 0, };
  for (const found of beginningsIn({ text, },)) {
    if (found.at < skip.until)
      continue;
    /**
     The paths this one beginning writes.
     */
    const read = onePathFrom({
      text,
      at: found.at,
      beginning: found.beginning,
      pieces,
    },);
    paths.push(...read.paths,);
    skip.until = read.end;
  }
  return paths;
}

//endregion The paths one text writes
