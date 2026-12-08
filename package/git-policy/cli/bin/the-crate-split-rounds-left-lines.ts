/**
 The readers of one text's lines that every predicate of the crate split's rounds stands on: the lines of a file, the
 entries of a record file, and the names one line spells.

 The scanners are written out here so the readings themselves hold no regular expression, which this repository asks to be
 rare and justified at each use instead of preferred for reading text.
 */
import {
  basename,
  relative,
  sep,
} from 'node:path';

//region Reading the lines of one text

/**
 The lines of one text, with the line ending kept off each.

 @param text - the file's whole text

 @returns one string per line

 @example
 ```ts
 const lines = linesOf({ text: 'a\nb\n' });
 ```
 */
export function linesOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  return text.split('\n',);
}

/**
 The entries of one record file: every line that is not blank and does not begin with `#`.

 Every allow list and every ledger of this package is written that way, so one reader serves them all.

 @param text - the file's whole text

 @returns one string per entry line, trimmed

 @example
 ```ts
 const entries = entryLines({ text: '# note\nfile-uses a b -> c\n' });
 ```
 */
export function entryLines({ text, }: {
  readonly text: string;
},): readonly string[] {
  return linesOf({ text, },)
    .map(function trimmed(line) {
      return line.trim();
    },)
    .filter(function isEntry(line) {
      return (line !== '') && (!line.startsWith('#',));
    },);
}

/**
 The characters a Rust name may be made of, which is what every scanner here splits a line on.
 */
const NAME_CHARACTERS: ReadonlySet<string> = new Set([
  'a',
  'b',
  'c',
  'd',
  'e',
  'f',
  'g',
  'h',
  'i',
  'j',
  'k',
  'l',
  'm',
  'n',
  'o',
  'p',
  'q',
  'r',
  's',
  't',
  'u',
  'v',
  'w',
  'x',
  'y',
  'z',
  'A',
  'B',
  'C',
  'D',
  'E',
  'F',
  'G',
  'H',
  'I',
  'J',
  'K',
  'L',
  'M',
  'N',
  'O',
  'P',
  'Q',
  'R',
  'S',
  'T',
  'U',
  'V',
  'W',
  'X',
  'Y',
  'Z',
  '0',
  '1',
  '2',
  '3',
  '4',
  '5',
  '6',
  '7',
  '8',
  '9',
  '_',
],);

/**
 Whether the character at one place in a line may stand in a name.

 @param line - the line to read a character of

 @param index - the character's place in the line

 @returns true when a name may hold that character

 @example
 ```ts
 const part = isNameCharacter({ line: 'pub struct Finished {', index: 0 });
 ```
 */
export function isNameCharacter({
  line,
  index,
}: {
  readonly line: string;
  readonly index: number;
},): boolean {
  /**
   The character at that place, and an empty string past the line's end.
   */
  const at = line.at(index,) ?? '';
  return NAME_CHARACTERS.has(at,);
}

/**
 The names one line spells, split wherever a character is not part of a name.

 A scanner of its own keeps the readings free of regular expressions, which this repository asks to be rare and justified
 at each use instead of preferred for reading text.

 @param line - the line to split

 @returns the names the line spells, in order

 @example
 ```ts
 const words = wordsOf({ line: 'pub fn is_slash(byte: &u8) -> bool {' });
 ```
 */
export function wordsOf({ line, }: {
  readonly line: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const words: string[] = [];
  /**
   Where the name being read began, and `-1` between names.
   */
  const open = { start: -1, };
  for (let index = 0; index < line.length; index += 1) {
    if (isNameCharacter({
      line,
      index,
    },)) {
      if (open.start === (-1))
        open.start = index;
      continue;
    }
    if (open.start === (-1))
      continue;
    words.push(line.slice(
      open.start,
      index,
    ),);
    open.start = -1;
  }
  if (open.start !== (-1))
    words.push(line.slice(open.start,),);
  return words;
}

/**
 The characters the fold treats as whitespace, which is what a line of a terminal cannot hold inside one line.
 */
const WHITESPACE: ReadonlySet<string> = new Set([
  ' ',
  '\t',
  '\n',
  '\r',
  '\f',
  '\v',
]);

/**
 One text as a single line, with every run of whitespace folded into one space.

 A line of this command's output is one line of the terminal's, and a tool's own message may be written over two lines:
 V8 writes a JSON parse error across a line break once its context snippet is long enough. So a refusal that prints
 another program's words folds them before the line is built, and the folding is written out here rather than as a
 regular expression, which this repository asks to be rare and justified at each use.

 @param text - the text to fold

 @returns the text on one line, with no space at either end

 @example
 ```ts
 const line = oneLine({ text: 'Unexpected token } in JSON at position 53\n "is not valid JSON' });
 ```
 */
export function oneLine({ text, }: {
  readonly text: string;
},): string {
  /**
   The words found so far.
   */
  const words: string[] = [];
  /**
   Where the word being read began, and `-1` between words.
   */
  const open = { start: -1, };
  for (let index = 0; index < text.length; index += 1) {
    /**
     The character at this place in the text.
     */
    const at = text.charAt(index,);
    if (!WHITESPACE.has(at,)) {
      if (open.start === (-1))
        open.start = index;
      continue;
    }
    if (open.start === (-1))
      continue;
    words.push(text.slice(
      open.start,
      index,
    ),);
    open.start = -1;
  }
  if (open.start !== (-1))
    words.push(text.slice(open.start,),);
  return words.join(' ',);
}

/**
 The last name-segment of a path, which is how a file the tree may move is found again.

 @param path - absolute path to take the last segment of

 @returns the file or folder name the path ends with

 @example
 ```ts
 const name = lastSegmentOf('/repo/src/native/source_guard/test_waits_not_yet_bounded/binary.txt');
 ```
 */
export function lastSegmentOf(path: string,): string {
  return basename(path,);
}

/**
 A path of the tree as a line names it: relative to the repository root, with forward slashes.

 @param root - repository root the path sits under

 @param path - absolute path to name

 @returns the path a reader opens from the repository's top level

 @example
 ```ts
 const named = nameInTree({ root: '/repo', path: '/repo/package/git-policy/cli/src/lib.rs' });
 ```
 */
export function nameInTree({
  root,
  path,
}: {
  readonly root: string;
  readonly path: string;
},): string {
  return relative(
    root,
    path,
  )
    .split(sep,)
    .join('/',);
}

/**
 The first few of a list of names, for a line that gives examples rather than every one.

 @param names - the names a reading found, in the order it found them

 @returns up to three of them, and an ellipsis when there were more

 @example
 ```ts
 const named = firstFew(['a.rs', 'b.rs', 'c.rs', 'd.rs']);
 ```
 */
export function firstFew(names: readonly string[],): string {
  /**
   How many a line prints before it stops naming them.
   */
  const NAMED = 3;
  if (names.length <= NAMED)
    return names.join(', ',);
  return `${names.slice(
    0,
    NAMED,
  )
    .join(', ',)}, ...`;
}

//endregion Reading the lines of one text
