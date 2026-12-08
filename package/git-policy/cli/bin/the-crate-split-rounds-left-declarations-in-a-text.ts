/**
 The declaration of one item in one file's text, and every item name a text declares.

 A name a comment, a doc line, a string or a `use` line spells is no declaration of the item, and a reading of step 2's named
 changes is a reading of declarations: the plan's step 2 is a set of moves and changes, and a tree that only spells a name
 has made none of them (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 2).

 The scan is a scanner of its own and never a regular expression, as every scan of this package's readings is
 (`the-crate-split-rounds-left-code-scans.ts`): the lines are read through the code with their comments and their literals
 blanked, and a declaration is a keyword at the start of a line up to the item's name through the modifiers a declaration may
 carry.
 */
import {
  isNameCharacter,
  linesOf,
} from './the-crate-split-rounds-left-lines.ts';

//region The words before a declaration, and the line's words with their places

/**
 The keywords that open the declaration of an item a name stands for, which is what a name of step 2's changes is read
 from: a name a comment, a string or a line that only uses an item spells is no declaration of it.
 */
const ITEM_KEYWORDS: ReadonlySet<string> = new Set([
  'const',
  'enum',
  'fn',
  'mod',
  'static',
  'struct',
  'trait',
  'type',
  'union',
]);

/**
 The words that may stand before an item's keyword in a declaration, so a doc line that names an item is not read as its
 declaration and a `let` statement that calls one is not either.
 */
const BEFORE_AN_ITEM: ReadonlySet<string> = new Set([
  'pub',
  'crate',
  'super',
  'self',
  'in',
  'const',
  'unsafe',
  'async',
  'default',
  'dyn',
  'extern',
  'impl',
  'move',
]);

/**
 One word of a line, with the place it begins at and the place it ends at.
 */
type PlacedWord = {
  readonly text: string;
  readonly at: number;
  readonly after: number;
};

/**
 Every word of one line, in the order the line writes them, each with its own place: the same words `wordsOf` answers,
 with the places a scanner that reads on into the line needs.

 @param line - the line to read

 @returns each word, with the place it begins at and the place it ends at

 @example
 ```ts
 const words = placedWordsOf({ line: 'pub fn copy_file_exclusive() {}' });
 ```
 */
function placedWordsOf({ line, }: {
  readonly line: string;
},): readonly PlacedWord[] {
  /**
   The words found so far.
   */
  const words: PlacedWord[] = [];
  /**
   Where the word being read began, and `-1` between words.
   */
  const open = { start: -1, };
  for (let index = 0; index <= line.length; index += 1) {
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
    words.push({
      text: line.slice(
        open.start,
        index,
      ),
      at: open.start,
      after: index,
    },);
    open.start = -1;
  }
  return words;
}

/**
 One item's declaration, as a scanner that reads code finds it.
 */
export type ItemDeclaration = {
  /**
   The place in the file's code where the keyword that opens the declaration begins.
   */
  readonly at: number;
  /**
   What the declaration writes from its keyword to the opening brace of its body or its semicolon, which is where a
   signature is read: `fn copy_file_exclusive() -> Result<(), std::io::Error>`.
   */
  readonly signature: string;
};

/**
 The word of one line that declares an item of a name, with the place it begins at in that line.

 @param line - the line to read, with its comments and its literals already blanked

 @param name - the name of the item

 @returns the place the keyword that declares it begins at, and nothing when the line declares no such item

 @example
 ```ts
 const word = declarationWordIn({ line: 'pub mod worktree_command_facts;', name: 'worktree_command_facts' });
 ```
 */
function declarationWordIn({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): { readonly at?: number } {
  /**
   This line's words, with their places.
   */
  const words = placedWordsOf({ line, },);
  for (const [index, keyword,] of words.entries()) {
    if (!ITEM_KEYWORDS.has(keyword.text,))
      continue;
    /**
     The word after this one, which is the item's name where this keyword declares it.
     */
    const next = words[index + 1];
    if (next?.text !== name)
      continue;
    if (!words.slice(
      0,
      index,
    )
      .every(function allowed(word) {
        return BEFORE_AN_ITEM.has(word.text,);
      },))
      continue;
    return { at: keyword.at, };
  }
  return {};
}

/**
 The declaration of one item, read out of a file's code, and nothing when no line of the code declares it.

 The code is the file's text with its comments and its literals blanked (`textOutsideItsCommentsAndLiterals`), so a name
 written in a comment, in a doc line or inside a string is no declaration of an item. The line is read by the words before
 the keyword: a declaration is a keyword at the start of a line up to the item's name through the modifiers a declaration may
 carry, which is what tells `pub mod worktree_command_facts;` and `pub async fn watch_loop(` from
 `let name = copy_file_exclusive();` and from a `use` line that only names it.

 @param code - the file's code, with its comments and its literals already blanked

 @param name - the name of the item

 @returns the declaration's place and signature, and nothing when no line of the code declares that item

 @example
 ```ts
 const found = declarationOf({ code: 'pub fn copy_file_exclusive() -> Result<(), std::io::Error> {\n', name: 'copy_file_exclusive' });
 ```
 */
export function declarationOf({
  code,
  name,
}: {
  readonly code: string;
  readonly name: string;
},): { readonly declaration?: ItemDeclaration } {
  /**
   The code's lines.
   */
  const lines = linesOf({ text: code, },);
  /**
   Where each line begins in the code, which a declaration's own place is read from.
   */
  const place = {
    starts: [] as number[],
    offset: 0,
  };
  lines.forEach(function placed(line) {
    /**
     Where each line before this one begins.
     */
    const { starts } = place;
    starts.push(place.offset,);
    place.offset += line.length + 1;
  },);
  /**
   The first line that declares the item, and nothing when no line does.
   */
  const found = lines.findIndex(function declares(line) {
    /**
     The word of this line that declares the item, when it holds one.
     */
    const word = declarationWordIn({
      line,
      name,
    },);
    return word.at !== undefined;
  },);
  if (found === (-1))
    return {};
  /**
   The word of that line that declares the item, which the declaration's own place is read from.
   */
  const word = declarationWordIn({
    line: lines[found] ?? '',
    name,
  },);
  /**
   The place in that line where the keyword begins.
   */
  const { at } = word;
  if (at === undefined)
    return {};
  return {
    declaration: {
      at: (place.starts[found] ?? 0) + at,
      signature: signatureFrom({
        code,
        at: (place.starts[found] ?? 0) + at,
      },),
    },
  };
}

/**
 What a declaration writes from its keyword to the opening brace of its body or its semicolon.

 The scan follows one parenthesis list to its close and then stops at the first brace or semicolon, so a `mod` line, a
 struct's fields and a function's parameters are read the same way, and a declaration whose parameters, return type and body
 all stand on one line is read the same as one that wraps them: the scan never looks at a line's end.

 @param code - the file's code

 @param at - the place the declaration's keyword begins at

 @returns the declaration's signature, from its keyword to its body or its semicolon

 @example
 ```ts
 const signature = signatureFrom({ code: 'fn it() {}', at: 0 });
 ```
 */
function signatureFrom({
  code,
  at,
}: {
  readonly code: string;
  readonly at: number;
},): string {
  /**
   How many parenthesis lists the scan stands inside, which a brace or a semicolon inside one ends nothing.
   */
  const scan = { depth: 0, };
  /**
   The place the scan stops at, and the code's own end when it stops nowhere.
   */
  const stop = Array.from(code.slice(at,),)
    .findIndex(function ends(character) {
      if (character === '(') {
        scan.depth += 1;
        return false;
      }
      if (character === ')') {
        scan.depth -= 1;
        return false;
      }
      if (scan.depth > 0)
        return false;
      return (character === '{') || (character === ';');
    },);
  return code.slice(
    at,
    stop === (-1) ? code.length : at + stop,
  )
    .trim();
}

/**
 Every item name one file's code declares, which is the set a path through a library's own crate is resolved against.

 @param code - the file's code, with its comments and its literals already blanked

 @returns the name of every item a line of the code declares

 @example
 ```ts
 const names = declaredItemsIn({ code: 'pub const LIFTED: u8 = 1;\n' });
 ```
 */
export function declaredItemsIn({ code, }: {
  readonly code: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  for (const line of linesOf({ text: code, },)) {
    /**
     This line's words.
     */
    const words = placedWordsOf({ line, },);
    for (let index = 0; index < (words.length - 1); index += 1) {
      /**
       The word, which is the keyword that opens a declaration where this is one.
       */
      const keyword = words[index];
      if ((keyword === undefined) || (!ITEM_KEYWORDS.has(keyword.text,)))
        continue;
      if (!words.slice(
        0,
        index,
      )
        .every(function allowed(word) {
          return BEFORE_AN_ITEM.has(word.text,);
        },))
        continue;
      /**
       The name the keyword declares.
       */
      /**
       The word after the keyword, which is the name it declares.
       */
      const next = words[index + 1];
      /**
       The name the keyword declares.
       */
      const declared = next?.text;
      if (declared !== undefined)
        names.push(declared,);
    }
  }
  return names;
}
