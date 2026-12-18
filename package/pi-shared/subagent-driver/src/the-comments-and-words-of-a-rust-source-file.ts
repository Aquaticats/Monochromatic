/**
 The comments of a Rust source file, so the step that inserts the missing Markdown line breaks of a run can require that its fix
 changes every line outside comments not at all and keeps the words of its doc comments.

 The linter reads Rust doc comments as virtual Markdown files and inserts a line-break prefix on each new comment line, so a fixed
 Rust file adds comment markers its before text did not hold. The words are compared with those markers removed, and the lines
 outside comments are compared exactly, with comment-only lines dropped.

 @module
 */

import { holdsSameWords, } from './the-words-of-a-markdown-file.ts';
import { rustLiteralEnd, } from './the-literals-of-a-rust-source-file.ts';

//region Vocabulary

/**
 The newline character, which ends a line comment and is kept by every line comparison.
 */
const NEWLINE = '\n';

/**
 The one-character spaces a person writes inside a line, which the words of a comment treat as whitespace.
 */
const SPACE = ' ';

/**
 The tab character, which the words of a comment treat as whitespace and which a comment line may hold as indentation.
 */
const TAB = '\t';

/**
 The slash that opens a Rust line comment or a block comment.
 */
const SLASH = '/';

/**
 The star that opens a Rust block doc comment or decorates one of its continuation lines.
 */
const STAR = '*';

/**
 The bang that turns a line or block comment into an inner comment.
 */
const BANG = '!';

//endregion Vocabulary

//region The comment mask and lines

/**
 Marks every character of a Rust source that lies inside a comment, including the newlines inside a block comment.

 Nesting block comments are one comment, and comment markers inside strings, raw strings and char literals are text rather than
 comments.

 @param text - the Rust source

 @returns one flag per character, true when that character is part of a comment

 @example
 ```ts
 const mask = commentMaskOfRustSource({ text: '/// one two\nfn a() {}\n' });
 ```
 */
function commentMaskOfRustSource({ text, }: { readonly text: string },): readonly boolean[] {
  /**
   The file's characters, whose indices are the mask's indices.
   */
  const characters = text.split('',);
  /**
   One flag per character, all false until the walk reaches a comment.
   */
  const mask: boolean[] = characters.map(function isNoComment() {
    return false;
  },);
  for (let index = 0; index < characters.length;) {
    if ((characters[index] === SLASH) && (characters[index + 1] === SLASH)) {
      mask[index] = true;
      mask[index + 1] = true;
      /**
       Index past the newline that ends the line comment.
       */
      let scan = index + 2;
      while ((scan < characters.length) && (characters[scan] !== NEWLINE)) {
        mask[scan] = true;
        scan += 1;
      }
      index = scan;
      continue;
    }
    if ((characters[index] === SLASH) && (characters[index + 1] === STAR)) {
      /**
       Depth of the block comments opened so far, which Rust nests.
       */
      let depth = 1;
      mask[index] = true;
      mask[index + 1] = true;
      /**
       Index past the comment marker the walk read.
       */
      let scan = index + 2;
      while ((scan < characters.length) && (depth > 0)) {
        if ((characters[scan] === SLASH) && (characters[scan + 1] === STAR)) {
          depth += 1;
          mask[scan] = true;
          mask[scan + 1] = true;
          scan += 2;
          continue;
        }
        if ((characters[scan] === STAR) && (characters[scan + 1] === SLASH)) {
          depth -= 1;
          mask[scan] = true;
          mask[scan + 1] = true;
          scan += 2;
          continue;
        }
        mask[scan] = true;
        scan += 1;
      }
      index = scan;
      continue;
    }
    /**
     What the literal that opens here ends at, when one opens here.
     */
    const literal = rustLiteralEnd({
      characters,
      index,
      to: characters.length,
    },);
    if (literal.end !== undefined) {
      index = literal.end;
      continue;
    }
    index += 1;
  }
  return mask;
}

/**
 The lines outside comments of a Rust source, with every comment-only line dropped and every code line kept word for word.

 A line that holds code and a comment keeps only its code characters; a blank line outside comments stays an empty entry, so a fix
 that adds or drops one is seen.

 @param text - the Rust source

 @returns the kept lines in order

 @example
 ```ts
 const lines = linesOutsideCommentsOf({ text: '/// one two\nfn a() {}\n' });
 ```
 */
function linesOutsideCommentsOf({ text, }: { readonly text: string },): readonly string[] {
  /**
   The comment membership of every character of the file.
   */
  const mask = commentMaskOfRustSource({ text, },);
  /**
   The lines kept so far.
   */
  const lines: string[] = [];
  /**
   The non-comment characters read on the current line.
   */
  let kept = '';
  /**
   Whether the current line holds any comment character, its newline included.
   */
  let hasComment = false;
  for (let index = 0; index < text.length; index += 1) {
    if (text[index] === NEWLINE) {
      if (mask[index] === true)
        hasComment = true;
      if (!hasComment)
        lines.push(kept,);
      else if (kept.trim() !== '')
        lines.push(kept,);
      kept = '';
      hasComment = false;
      continue;
    }
    if (mask[index] === true) {
      hasComment = true;
      continue;
    }
    kept += text[index];
  }
  if ((kept !== '') && ((!hasComment) || (kept.trim() !== '')))
    lines.push(kept,);
  return lines;
}

//endregion The comment mask and lines

//region Source comparisons

/**
 Says whether every line of a Rust source outside comments stands unchanged.

 @param before - the text before the fixer ran

 @param after - the text after the fixer ran


 @returns whether every kept line is the same, in the same order


 @example
 ```ts
 const same = holdsSameRustCodeOutsideComments({ before: '/// a b\nfn f() {}\n', after: '/// a\n/// b\nfn f() {}\n' });
 ```
 */
export function holdsSameRustCodeOutsideComments({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): boolean {
  /**
   The lines of the source before the fixer ran.
   */
  const beforeLines = linesOutsideCommentsOf({ text: before, },);
  /**
   The lines of the source after the fixer ran.
   */
  const afterLines = linesOutsideCommentsOf({ text: after, },);
  if (beforeLines.length !== afterLines.length)
    return false;
  return beforeLines.every(function sameAt(
    line,
    index,
  ) {
    return line === afterLines[index];
  },);
}

/**
 The words of a Rust source with the comment markers the fixer adds back on each new comment line removed.

 @param text - the Rust source

 @returns the source with comment markers replaced by spaces

 @example
 ```ts
 const stripped = textWithoutCommentMarkersOf({ text: '/// one\n/// two\n' });
 ```
 */
function textWithoutCommentMarkersOf({ text, }: { readonly text: string },): string {
  /**
   The file's characters, which the markers are blanked in.
   */
  const characters = text.split('',);
  /**
   The comment membership of every character.
   */
  const mask = commentMaskOfRustSource({ text, },);
  /**
   The characters with comment markers replaced by spaces.
   */
  const result = [...characters,];
  /**
   The block depth and whether a line's content has begun, held together so neither is a root binding.
   */
  const state = {
    blockDepth: 0,
    atLineStart: true,
  };
  for (let index = 0; index < characters.length; index += 1) {
    /**
     The character the walk reads.
     */
    const character = characters[index];
    if (character === NEWLINE) {
      state.atLineStart = true;
      continue;
    }
    if (state.atLineStart && ((character === SPACE) || (character === TAB)))
      continue;
    /**
     Whether this character is the first content character of its line.
     */
    const lineStart = state.atLineStart;
    state.atLineStart = false;
    if (mask[index] !== true)
      continue;
    if (state.blockDepth === 0) {
      if (
        (character === SLASH)
          && (characters[index + 1] === SLASH)
          && (mask[index + 1] === true)
      ) {
        result[index] = SPACE;
        result[index + 1] = SPACE;
        /**
         Index just past the comment marker.
         */
        let marker = index + 2;
        if ((characters[marker] === SLASH) || (characters[marker] === BANG)) {
          result[marker] = SPACE;
          marker += 1;
        }
        index = marker - 1;
        continue;
      }
      if (
        (character === SLASH)
          && (characters[index + 1] === STAR)
          && (mask[index + 1] === true)
      ) {
        result[index] = SPACE;
        result[index + 1] = SPACE;
        /**
         Index just past the block opener.
         */
        let marker = index + 2;
        if ((characters[marker] === STAR) || (characters[marker] === BANG)) {
          result[marker] = SPACE;
          marker += 1;
        }
        state.blockDepth = 1;
        index = marker - 1;
        continue;
      }
      continue;
    }
    if (
      (character === SLASH)
        && (characters[index + 1] === STAR)
        && (mask[index + 1] === true)
    ) {
      state.blockDepth += 1;
      result[index] = SPACE;
      result[index + 1] = SPACE;
      index += 1;
      continue;
    }
    if (
      (character === STAR)
        && (characters[index + 1] === SLASH)
        && (mask[index + 1] === true)
    ) {
      state.blockDepth -= 1;
      result[index] = SPACE;
      result[index + 1] = SPACE;
      index += 1;
      continue;
    }
    if (lineStart && (character === STAR)) {
      result[index] = SPACE;
    }
  }
  return result.join('',);
}

/**
 Says whether two Rust sources hold the same words once the comment markers a broken line adds are ignored.

 @param before - the text before the fixer ran

 @param after - the text after the fixer ran


 @returns whether both hold the same words in the same order


 @example
 ```ts
 const same = holdsSameRustWords({ before: '/// one two\n', after: '/// one\n/// two\n' }); // true
 ```
 */
export function holdsSameRustWords({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): boolean {
  return holdsSameWords({
    before: textWithoutCommentMarkersOf({ text: before, },),
    after: textWithoutCommentMarkersOf({ text: after, },),
  },);
}

//endregion Source comparisons
