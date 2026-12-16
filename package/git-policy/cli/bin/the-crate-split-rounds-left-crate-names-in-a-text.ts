/**
 The paths one text writes by a crate's own name: `monochromatic_git_policy_cli::one_module`, and each entry of a brace
 list such a path opens a path of its own.

 A file standing in a lifted library's package reaches another crate of the split by that crate's name, because a
 `crate::` path in such a file names the library's own modules. So the reading of such a file asks this file for the paths
 it writes by a name, and hands each path's crate to the order the crates stand in
 (`the-crate-split-rounds-left-library-uses.ts`).

 A path's word is read wherever the text writes it and only where no name touches it, so the `monochromatic_x::` inside
 `my_monochromatic_x::thing` is no path by a crate's name. A brace list is read as the entries it holds, which
 `the-crate-split-rounds-left-entries-in-a-brace-list.ts` reads.

 One way of naming a crate is counted nowhere here: a file that renames a crate as it imports it (`use monochromatic_x as
 y;`) writes the crate's name with no separator after it, and every path that then says `y::` names a name this reading
 does not know. No file of the plan's end state writes one, and a reading of `as` is what would find a file that did.
 */
import { braceListFrom, } from './the-crate-split-rounds-left-entries-in-a-brace-list.ts';
import { writtenNameOf, } from './the-crate-split-rounds-left-library-uses.ts';
import {
  BRACE_OPEN,
  NAME_SEPARATOR,
  namesFrom,
} from './the-crate-split-rounds-left-path-characters.ts';
import { nameTouches, } from './the-crate-split-rounds-left-paths-in-a-text.ts';

//region The paths one text writes by a crate's name

/**
 One path a text writes by a crate's own name, as a reading of its use needs it.
 */
export type CrateNamePath = {
  /**
   The crate the path begins with, as the plan's data names that crate.
   */
  readonly crate: string;
  /**
   The path as the text wrote it, from the crate's name to the last name it spells.
   */
  readonly written: string;
  /**
   Whether the path was written as an entry of a brace list rather than on its own.
   */
  readonly inBraceList: boolean;
};

/**
 One crate of the split, and the name a Rust file writes it by.

 A crate name is no name a Rust file may hold, because the split's own names carry hyphens, so the file writes the
 package's name with underscores where the hyphens stand.
 */
type Spelling = {
  readonly crate: string;
  readonly name: string;
};

/**
 One place a path by a crate's name begins at, and the paths it writes.

 @param text - the text to read

 @param at - the place the crate's name begins at

 @param spelling - the crate, and the name this place writes it by

 @returns the paths this one place writes, and where to go on reading

 @example
 ```ts
 const read = onePathOfACrateName({ text: 'monochromatic_x::a::{B, C}', at: 0, spelling });
 ```
 */
function onePathOfACrateName({
  text,
  at,
  spelling,
}: {
  readonly text: string;
  readonly at: number;
  readonly spelling: Spelling;
},): {
  readonly paths: readonly CrateNamePath[];
  readonly end: number
} {
  /**
   The names written on the path's own line, up to the brace list it may open, which begin at the crate's own name: the
   run's first name is that name, and the names after it are the path's.
   */
  const run = namesFrom({
    text,
    from: at,
  },);
  /**
   The path's own names, which are every name of the run but the crate's: the run begins at the crate's name, so the
   names after the first are the ones the path writes.
   */
  const [, ...segments] = run.segments;
  /**
   Whether the brace after the names is a list of a `use`, which stands only where a separator ends the names: a name that
   touches a brace with no separator before it is a struct literal's own brace, and the names inside it are no entries.
   */
  const opensAList = (text.charAt(run.end,) === BRACE_OPEN)
    && (text.charAt(run.end - 1,) === ':');
  if (!opensAList) {
    return {
      paths: [{
        crate: spelling.crate,
        written: [
          spelling.name,
          ...segments,
        ].join(NAME_SEPARATOR,),
        inBraceList: false,
      },],
      end: run.end,
    };
  }
  /**
   The entries of the list this path opens, each with the names written before the list in front of it.
   */
  const list = braceListFrom({
    text,
    at: run.end,
  },);
  return {
    paths: list.entries
      .map(function entryOf(names) {
        return {
          crate: spelling.crate,
          written: [
            spelling.name,
            ...segments,
            ...names,
          ].join(NAME_SEPARATOR,),
          inBraceList: true,
        };
      },),
    end: list.end,
  };
}

/**
 The paths one text writes by a crate's own name, in the order the text writes them, each entry of a brace list a path of
 its own.

 A path is read wherever the text writes one, in a body and in a comment alike, as the reading of a `crate::` path is: a
 reading that skipped one kind of text would count a use in one file and nothing of the same use in another.

 @param text - one source file's text

 @param crates - every crate of the split, in the order the plan's data names them

 @returns every path the text writes by a crate's name

 @example
 ```ts
 const paths = cratePathsIn({ text: 'use monochromatic_git_policy_cli::one_module::ONE;', crates: ['cli'] });
 ```
 */
export function cratePathsIn({
  text,
  crates,
}: {
  readonly text: string;
  readonly crates: readonly string[];
},): readonly CrateNamePath[] {
  /**
   The name each crate of the split is written by, in the order the caller names them.
   */
  const spelled: readonly Spelling[] = crates.map(function written(crate) {
    return {
      crate,
      name: writtenNameOf({ crate, },),
    };
  },);
  /**
   The paths found so far.
   */
  const paths: CrateNamePath[] = [];
  /**
   Where the reading stands in the text: a beginning before this place was an entry of a brace list already read.
   */
  const skip = { until: 0, };
  for (let at = 0; at < text.length; at += 1) {
    if (at < skip.until)
      continue;
    if (nameTouches({
      text,
      at,
    },))
      continue;
    /**
     The crate whose name this place begins, when a crate's name and its separator stand here.
     */
    const found = spelled.find(function startsHere(one) {
      return text.startsWith(
        `${one.name}${NAME_SEPARATOR}`,
        at,
      );
    },);
    if (found === undefined)
      continue;
    /**
     The paths this one beginning writes.
     */
    const read = onePathOfACrateName({
      text,
      at,
      spelling: found,
    },);
    paths.push(...read.paths,);
    skip.until = read.end;
  }
  return paths;
}

//endregion The paths one text writes by a crate's name
