/**
 The characters a path of the crate is written with: the separator between its names, the braces and comma of a brace
 list, the glob that names every item of a module, the attribute an entry may carry, and the two kinds of comment a reading
 passes over.

 The readings of one text and of its brace lists both ask these, and both ask where one run of names ends, so they stand
 in one file rather than in each of them: `the-crate-split-rounds-left-paths-in-a-text.ts` reads a path, and
 `the-crate-split-rounds-left-entries-in-a-brace-list.ts` reads the entries of a list.
 */
import { isNameCharacter, } from './the-crate-split-rounds-left-lines.ts';

//region The characters a path is written with

/**
 The characters that separate one name of a path from the next.
 */
export const NAME_SEPARATOR = '::';

/**
 The characters that separate one module of a chain from the next, which are the ones a path separates names with.

 A chain is keyed as one text, so a reading of modules asks for `waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files` rather than for a run of
 names it has to search a list for.
 */
export const CHAIN_SEPARATOR: string = NAME_SEPARATOR;

/**
 The spelling of a path from the crate root, which this crate's own modules are named through.
 */
export const AT_THE_CRATE_ROOT: string = `crate${NAME_SEPARATOR}`;

/**
 The spelling of a path from the module of the file that holds it.
 */
export const AT_THIS_MODULE: string = `self${NAME_SEPARATOR}`;

/**
 The spelling of a path from the module one step above the file's own.
 */
export const AT_THE_MODULE_ABOVE: string = `super${NAME_SEPARATOR}`;

/**
 How many modules above its own a `super::` path is read from when it carries no second `super::`.
 */
export const ONE_MODULE_ABOVE = 1;

/**
 How much one bracket or one brace adds to a count of the ones standing open around a reading.
 */
export const ONE_BRACKET = 1;

/**
 The character that opens a brace list of a `use` statement.
 */
export const BRACE_OPEN = '{';

/**
 The character that closes a brace list of a `use` statement, and one of its entries.
 */
export const BRACE_CLOSE = '}';

/**
 The character that separates the entries of a brace list.
 */
export const ENTRY_SEPARATOR = ',';

/**
 The character a glob entry stands behind, which names every item of a module rather than a module of its own.
 */
export const GLOB = '*';

/**
 The character that opens an attribute, which a brace list may carry before an entry.
 */
export const ATTRIBUTE_OPEN = '#';

/**
 The character that opens the brackets an attribute stands in.
 */
export const ATTRIBUTE_BEGIN = '[';

/**
 The character that closes the brackets an attribute stands in.
 */
export const ATTRIBUTE_END = ']';

/**
 The characters that open a comment that runs to the end of its line.
 */
export const LINE_COMMENT = '//';

/**
 The characters that open a comment that runs to the characters that close it.
 */
export const BLOCK_COMMENT = '/*';

/**
 The characters that close a block comment.
 */
export const BLOCK_COMMENT_END = '*/';

/**
 The character a comment that runs to the end of its line ends at.
 */
export const LINE_END = '\n';

/**
 Where the reading goes on after one name of a path, and after the separators that follow it.

 @param text - the text to read

 @param from - the place the name begins at

 @returns the place the name and its separators end at

 @example
 ```ts
 const end = nameRunEnd({ text: 'waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files as private_storage;', from: 0 });
 ```
 */
function nameRunEnd({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   The place the run has reached, from the one it begins at.
   */
  const run = { end: from, };
  while (run.end < text.length) {
    /**
     The character at this place in the run.
     */
    const at = text.charAt(run.end,);
    /**
     Whether the character may stand in a path's names: a name's own characters and the separators between names.
     */
    const inPath = (at === ':') || isNameCharacter({
      line: text,
      index: run.end,
    },);
    if (!inPath)
      break;
    run.end += 1;
  }
  return run.end;
}

/**
 The names one run of a text spells, read the way a path's names are written.

 @param text - the text to read

 @param from - the place the run begins at

 @returns the run's names, and the place the run ends at

 @example
 ```ts
 const read = namesFrom({ text: 'names::TAG;', from: 0 });
 ```
 */
export function namesFrom({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): {
  readonly segments: readonly string[];
  readonly end: number
} {
  /**
   Where the run of a path's characters ends.
   */
  const end = nameRunEnd({
    text,
    from,
  },);
  /**
   The names the run spells, which a pair of separators leaves empty segments between.
   */
  const segments = text.slice(
    from,
    end,
  )
    .split(':',)
    .filter(function isName(segment) {
      return segment !== '';
    },);
  return {
    segments,
    end,
  };
}

//endregion The characters a path is written with
