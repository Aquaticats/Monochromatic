/**
 One carried line with the one name it must take after the move: a `mod` declaration's module, a `#[path]` attribute's
 file, a `use` item's module, a list entry's file, and a top doc's fence, whose folder name follows its target folder.

 Every rename reads the line the old index wrote and replaces the one name the placement changes, leaving every other
 character as it stood, so no sentence and no attribute is lost and nothing the reading did not understand is rewritten.
 A line this reading cannot find the name in comes back unchanged, which is the safe answer: the caller refuses the
 folder on the finding the reading already named.
 */
import {
  skipSpaces,
  visibilityEnd,
} from './native-one-index-per-target-folder-reading-the-lines.ts';

//region The words one carried line is walked by

/**
 The keyword a `mod` line declares with.
 */
const MOD_KEYWORD = 'mod';

/**
 The keyword a `use` item re-exports with.
 */
const USE_KEYWORD = 'use';

/**
 The two characters a `#[path]` attribute opens with.
 */
const PATH_ATTRIBUTE = '#[path';

/**
 The one character a `#[path]` value stands in.
 */
const QUOTE = '"';

/**
 The extension every Rust file's name ends with.
 */
const RUST_EXTENSION = '.rs';

/**
 The one separator between a folder's name and its index file's name in a top doc's fence.
 */
const INDEX_PATH_TAIL = '/index.ts';

/**
 The position no character stands at, which every scan that found nothing answers.
 */
const NOT_FOUND = -1;

//endregion

//region Renaming one line

/**
 The position of one `mod` declaration's module name in its line.

 @param declaration - the declaration as the old index writes it

 @param name - the module name the declaration gives

 @returns the position the name starts at, or -1 when the line does not hold it where a declaration would

 @example
 ```ts
 namePosition({ declaration: 'pub(crate) mod index_lock;', name: 'index_lock' }); // 16
 ```
 */
function namePosition({
  declaration,
  name,
}: {
  readonly declaration: string;
  readonly name: string;
},): number {
  /**
   The declaration's own text, without the spaces around it.
   */
  const text = declaration.trim();
  /**
   How many spaces the line wrote before its own text.
   */
  const firstText = declaration.trimStart();
  /**
   How many characters the line's own text stands after.
   */
  const leading = declaration.length - firstText.length;
  /**
   The position after the declaration's visibility.
   */
  const afterVisibility = visibilityEnd({
    text,
    from: 0,
  },);
  /**
   The position of the keyword that declares the module.
   */
  const keywordAt = text.indexOf(
    MOD_KEYWORD,
    afterVisibility,
  );
  if (keywordAt === NOT_FOUND) return NOT_FOUND;
  /**
   The position the module name starts at.
   */
  const at = skipSpaces({
    text,
    from: (keywordAt + MOD_KEYWORD.length),
  },);
  if (!text.startsWith(
    name,
    at,
  )) return NOT_FOUND;
  return leading + at;
}

/**
 One `mod` declaration with its module renamed.

 @param declaration - the declaration as the old index writes it

 @param name - the module it names now

 @param targetModule - the module it takes after the move

 @returns the declaration with its module renamed, and everything else as it stood

 @example
 ```ts
 declarationRenamed({ declaration: 'pub(crate) mod command_options;', name: 'command_options', targetModule: 'reading_options' });
 ```
 */
export function declarationRenamed({
  declaration,
  name,
  targetModule,
}: {
  readonly declaration: string;
  readonly name: string;
  readonly targetModule: string;
},): string {
  /**
   The position the module name starts at.
   */
  const at = namePosition({
    declaration,
    name,
  },);
  if (at === NOT_FOUND) return declaration;
  /**
   Everything the declaration writes before its module name.
   */
  const head = declaration.slice(
    0,
    at,
  );
  /**
   Everything it writes after it.
   */
  const tail = declaration.slice((at + name.length),);
  return `${head}${targetModule}${tail}`;
}

/**
 One line with a `#[path]` value rewritten to the file the renamed module declares.

 @param line - one line of the declaration's block

 @param targetModule - the module name the file takes after the move

 @returns the line with its `#[path]` value replaced, and the line unchanged when it carries no attribute

 @example
 ```ts
 pathRenamed({ line: '#[path = "commit_preparation_work_counted_tests.rs"]', targetModule: 'the_counted_work' });
 ```
 */
export function pathRenamed({
  line,
  targetModule,
}: {
  readonly line: string;
  readonly targetModule: string;
},): string {
  /**
   The position the attribute starts at.
   */
  const attributeAt = line.indexOf(PATH_ATTRIBUTE,);
  if (attributeAt === NOT_FOUND) return line;
  /**
   The position of the quote that opens the value.
   */
  const opening = line.indexOf(
    QUOTE,
    attributeAt,
  );
  if (opening === NOT_FOUND) return line;
  /**
   The position of the quote that closes it.
   */
  const closing = line.indexOf(
    QUOTE,
    (opening + 1),
  );
  if (closing === NOT_FOUND) return line;
  /**
   Everything the line writes before its attribute's value.
   */
  const head = line.slice(
    0,
    (opening + 1),
  );
  /**
   Everything it writes after it.
   */
  const tail = line.slice(closing,);
  return `${head}${targetModule}${RUST_EXTENSION}${tail}`;
}

/**
 One `use` item's lines with the module it names first renamed.

 @param lines - every line of the item

 @param module - the module it names now

 @param targetModule - the module it takes after the move

 @returns the item's lines, with the first named module replaced and everything else as it stood

 @example
 ```ts
 useRenamed({ lines: ['pub use bookmark_rule::{', '};'], module: 'bookmark_rule', targetModule: 'bookmarks' });
 ```
 */
export function useRenamed({
  lines,
  module,
  targetModule,
}: {
  readonly lines: readonly string[];
  readonly module: string;
  readonly targetModule: string;
},): readonly string[] {
  /**
   The item's whole text, over as many lines as it takes.
   */
  const text = lines.join('\n',);
  /**
   The position of the keyword the item re-exports with.
   */
  const keywordAt = text.indexOf(USE_KEYWORD,);
  if (keywordAt === NOT_FOUND) return lines;
  /**
   The position the module name starts at.
   */
  const at = skipSpaces({
    text,
    from: (keywordAt + USE_KEYWORD.length),
  },);
  if (!text.startsWith(
    module,
    at,
  )) return lines;
  /**
   The item's text with its first module replaced.
   */
  const head = text.slice(
    0,
    at,
  );
  /**
   The item's text with its first module replaced.
   */
  const renamed = `${head}${targetModule}${text.slice((at + module.length),)}`;
  return renamed.split('\n',);
}

/**
 One list entry's line with the file it names renamed to the file the target folder holds.

 @param line - the entry's first line

 @param file - the file it names now

 @param targetModule - the module the file takes after the move

 @returns the entry's line with its backticked name replaced, and the continuation lines left as they stood

 @example
 ```ts
 entryRenamed({ line: '//! - `index_lock.rs`:', file: 'index_lock.rs', targetModule: 'the_lock_file' });
 ```
 */
export function entryRenamed({
  line,
  file,
  targetModule,
}: {
  readonly line: string;
  readonly file: string;
  readonly targetModule: string;
},): string {
  return line.replace(
    `\`${file}\``,
    `\`${targetModule}${RUST_EXTENSION}\``,
  );
}

/**
 The fence paragraph with the old folder's name rewritten to one target folder's.

 @param fence - the fence's lines, as the old top doc writes them

 @param oldFolderName - the old folder's own name, as the fence's contract spells it

 @param targetFolder - the target folder's name

 @returns the fence's lines, with every `<folder>/index.ts` naming the target folder

 @example
 ```ts
 fenceFor({ fence, oldFolderName: 'command', targetFolder: 'what_each_git_command_accepts' });
 ```
 */
export function fenceFor({
  fence,
  oldFolderName,
  targetFolder,
}: {
  readonly fence: readonly string[];
  readonly oldFolderName: string;
  readonly targetFolder: string;
},): readonly string[] {
  return fence.map(function renamed(line): string {
    return line.replaceAll(
      `${oldFolderName}${INDEX_PATH_TAIL}`,
      `${targetFolder}${INDEX_PATH_TAIL}`,
    );
  },);
}

//endregion
