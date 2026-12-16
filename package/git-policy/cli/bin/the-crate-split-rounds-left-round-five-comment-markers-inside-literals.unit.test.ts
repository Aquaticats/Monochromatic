/**
 The planted controls of round 5's reading where a comment marker stands inside a literal: a `/*` or a `//` that a text
 literal, a raw text literal or a character literal writes opens no comment, so the real use after it reads as itself.

 Round 5 counts, in each library file, every path the file's text writes, and `the-crate-split-rounds-left-paths-in-a-text.ts`
 is the reading that finds them. A marker a literal writes is no comment, and a reading that took it for one read the rest of
 the file under a comment's rules: a glob entry standing on a line of its own was read as a comment's `*` margin, and an
 entry after a marker the comment seemed not to close was cut off. Both are a real use that is not counted, which is how the
 line could read done too soon.

 Each case reads the text of one library file through that reading alone, in a fixture of this test's own rather than from
 this checkout, whose own count changes every day (`AGENTS.md` rule `THR`).
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  pathText,
  pathsIn,
} from './the-crate-split-rounds-left-paths-in-a-text.ts';

/**
 Milliseconds one case may take: a case reads one short text and writes nothing.
 */
const CASE_TIMEOUT_MS = 30_000;

/**
 What one text's reading found, one path a line, with whether the path was written as an entry of a brace list.

 @param text - the text to read

 @returns each path the reading wrote, as the reading spells it

 @example
 ```ts
 const read = readPaths({ text: 'use crate::a::B;' });
 ```
 */
function readPaths({ text, }: {
  readonly text: string;
},): readonly string[] {
  return pathsIn({ text, },)
    .map(function spelled(path) {
      return `${pathText({ path, },)}${path.inBraceList ? ' in a brace list' : ''}`;
    },);
}

await describe({
  name: 'the planted controls of round 5\'s reading of a comment marker inside a literal',
  concurrency: 1,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region A marker a literal writes opens no comment

    it({
      name: 'round 5 reads a list after a comment marker a text literal writes, and the glob entry the list writes',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        expect(readPaths({
          text: 'let s = "/*";\nuse crate::a::{\n    B,\n    *,\n};\n',
        },),).toEqual([
          'crate::a::B in a brace list',
          'crate::a in a brace list',
        ],);
      },
    },),

    it({
      name: 'round 5 reads an entry after a comment marker a text literal writes and a line comment that seems to cut it off',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        expect(readPaths({
          text: 'let s = "/*";\nuse crate::a::{B,\n    // note */\n    C};\n',
        },),).toEqual([
          'crate::a::B in a brace list',
          'crate::a::C in a brace list',
        ],);
      },
    },),

    it({
      name: 'round 5 reads every entry of a list whose line writes a `//` inside a text literal',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        expect(readPaths({
          text: 'let s = "//"; use crate::a::{B,\n    C};\n',
        },),).toEqual([
          'crate::a::B in a brace list',
          'crate::a::C in a brace list',
        ],);
      },
    },),

    it({
      name: 'round 5 reads a list after a `/*` a raw text literal with hashes writes, and the glob entry the list writes',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        expect(readPaths({
          text: 'let s = r#"/* "#;\nuse crate::a::{\n    B,\n    *,\n};\n/* a note */\n',
        },),).toEqual([
          'crate::a::B in a brace list',
          'crate::a in a brace list',
        ],);
      },
    },),

    //endregion A marker a literal writes opens no comment

    //region The two shapes that stay as they are

    it({
      name: 'guard: round 5 reads a real use after a lifetime context and a block comment that holds a quote',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        expect(readPaths({
          text: 'fn f<\'a>(x: &\'a str) -> char { \'q\' }\n/* a note with a \' in it */\nuse crate::b::TWO;\n',
        },),).toEqual(['crate::b::TWO',],);
      },
    },),

    it({
      name: 'guard: round 5 reads a real use after a comment marker a text literal writes and never closes',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        expect(readPaths({
          text: 'let s = "/*";\nuse crate::b::TWO;\n',
        },),).toEqual(['crate::b::TWO',],);
      },
    },),

    //endregion The two shapes that stay as they are
  ],
},);
