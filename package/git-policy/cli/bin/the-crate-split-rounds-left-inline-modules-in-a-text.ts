/**
 The inline module bodies one text of the crate writes, and whether a re-export's path stays inside them.

 A `mod name { … }` body is a module Rust resolves a path from, and a `mod name;` is a file of the same folder, so the two
 declarations of one name send a path to two different places. Every reading here answers that from the code of one file:
 comments and literals blanked first, brackets paired, and the body each declaration and each line stands in.

 The bracket reader and the path reader are the crate's own: `afterBlanks` and `nameAt` of
 `the-crate-split-loops-source-characters.ts`, and `useTreeAt` of `the-crate-split-loops-use-declaration.ts`, which reads
 a use tree's entries one per name.

 @module
 */
import {
  afterBlanks,
  codeAt,
  nameAt,
  startsAName,
} from './the-crate-split-loops-source-characters.ts';
import { useTreeAt, } from './the-crate-split-loops-use-declaration.ts';

/**
 The code point of an opening brace, which opens a module's body and every other block a file writes.
 */
const OPENING_BRACE = 123;

/**
 The code point of a closing brace, which closes one.
 */
const CLOSING_BRACE = 125;

/**
 The code point of an opening parenthesis, which opens a `macro_rules!` body written with one.
 */
const OPENING_PARENTHESIS = 40;

/**
 The code point of a closing parenthesis, which closes one.
 */
const CLOSING_PARENTHESIS = 41;

/**
 The code point of an opening square bracket, which opens a `macro_rules!` body written with one.
 */
const OPENING_BRACKET = 91;

/**
 The code point of a closing square bracket, which closes one.
 */
const CLOSING_BRACKET = 93;

/**
 The code point of a semicolon, which ends a `mod` declaration that names another file.
 */
const SEMICOLON = 59;

/**
 The code point of a line feed, which ends a line of the text and starts the next one in the bracket it stands in.
 */
const LINE_FEED = 10;

/**
 The bracket a delimiter opens, with the code point that closes it.
 */
const DELIMITERS_OF: ReadonlyMap<number, number> = new Map([
  [
    OPENING_BRACE,
    CLOSING_BRACE,
  ],
  [
    OPENING_PARENTHESIS,
    CLOSING_PARENTHESIS,
  ],
  [
    OPENING_BRACKET,
    CLOSING_BRACKET,
  ],
]);

/**
 The code points that close a bracket, each of which pops the bracket the reading stands in.
 */
const CLOSING_DELIMITERS: ReadonlySet<number> = new Set([
  CLOSING_BRACE,
  CLOSING_PARENTHESIS,
  CLOSING_BRACKET,
]);

/**
 One `mod` declaration a text writes: its name, the body it stands in, and whether it names another file.
 */
export type ModuleDeclaration = {
  /**
   The module's name, which is the first segment a path reaching it writes.
   */
  readonly name: string;
  /**
   Whether the declaration is `mod name;` and so names another file, rather than `mod name { … }` and so holds a body.
   */
  readonly namesAFile: boolean;
  /**
   The bracket whose body the declaration's name and its own body or semicolon stand in, or -1 at the file's top
   level.

   The enclosing body is what a path is resolved from, and it is not a depth: two sibling modules' bodies stand at one
   depth and are two bodies, and a name declared in a `fn` body declares no module wherever it stands.
   */
  readonly enclosing: number;
  /**
   The bracket the declaration's own body opens with `{`, which is the body a path goes on inside, or -1 for a
   declaration that names a file.
   */
  readonly body: number;
};

/**
 What the `mod` declarations of one text say: each of them, and the bracket each line of the text starts inside.

 A line's bracket is the one its first character stands in, so a `pub use` read from one line is resolved from the body
 that line stands in rather than from the body of what follows it.

 A `mod` declaration is read where the code writes the keyword `mod` and then a name and then either a body's `{` or a
 `;`, whatever attribute or visibility stands before the keyword, so the reading does not depend on how the line is laid
 out.

 A `mod` declaration written inside the body of a `macro_rules!`, whatever delimiter that body is written with, declares
 no module: Rust compiles it only where the macro is invoked, and it stands in a block no module owns.
 */
export type ModuleShape = {
  readonly declarations: readonly ModuleDeclaration[];
  readonly enclosingOfLine: readonly number[];
  readonly offsetOfLine: readonly number[];
  /**
   The bracket each `macro_rules!` body stands in.

   A macro's text declares no module here, and what a macro expands to is no module of this file's source at all, so a
   body that holds one is a body whose names this reading cannot know in full: a statement resolved through it is never
   certain.
   */
  readonly macroHeldBy: readonly number[];
};

/**
 The place of the next bracket the text opens after one place.

 @param text - the code being read

 @param at - the place to search from

 @returns that place, and -1 when the text opens no bracket after it

 @example
 ```ts
 const place = placeOfTheNextBracket({ text: 'macro_rules! make ( () => () );', at: 18 });
 ```
 */
function placeOfTheNextBracket({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  for (let place = at; place < text.length; place += 1) {
    if (DELIMITERS_OF.has(codeAt({
      text,
      at: place,
    },),))
      return place;
  }
  return -1;
}

/**
 Read the `mod` declarations of one text and the bracket each of its lines starts inside.

 The text handed here is the code of a file, its comments and literals blanked
 (`textOutsideItsCommentsAndLiterals`), so a declaration written inside a comment or a string is no declaration and a
 brace written inside one opens no bracket.

 @param text - the code of one file, its comments and literals blanked

 @returns the declarations in the order the text writes them, and the bracket of each line

 @example
 ```ts
 const shape = moduleShapeOf({ text: 'mod other {\n    mod inner;\n}\nmod a_file;\n' });
 ```
 */
export function moduleShapeOf({ text, }: {
  readonly text: string;
},): ModuleShape {
  /**
   The declarations found so far.
   */
  const declarations: ModuleDeclaration[] = [];
  /**
   The bracket each line starts inside, the first line standing at the file's top level.
   */
  const enclosingOfLine: number[] = [-1,];
  /**
   The place each line starts at, the first line at the text's own start.
   */
  const offsetOfLine: number[] = [0,];
  /**
   The bracket that holds each bracket, by the index the reading gives it.
   */
  const enclosing: number[] = [];
  /**
   The brackets standing open, innermost last.
   */
  const stack: number[] = [];
  /**
   The brackets a `macro_rules!` body opened, whose contents declare no module.
   */
  const macroBodies = new Set<number>();
  /**
   The bracket each of those bodies stands in, which is the body whose names a macro could declare.
   */
  const macroHeldBy: number[] = [];
  /**
   Where the reading stands, and the place of a `macro_rules!` body's bracket it has still to open.
   */
  const walk = {
    at: 0,
    macroBracketAt: -1,
  };
  while (walk.at < text.length) {
    /**
     The code point at this place.
     */
    const code = codeAt({
      text,
      at: walk.at,
    },);
    if (code === LINE_FEED) {
      enclosingOfLine.push(stack.at(-1,) ?? (-1),);
      offsetOfLine.push(walk.at + 1,);
      walk.at += 1;
      continue;
    }
    if (DELIMITERS_OF.has(code,)) {
      /**
       The index this bracket is given.
       */
      const index = enclosing.length;
      enclosing.push(stack.at(-1,) ?? (-1),);
      stack.push(index,);
      if (walk.at === walk.macroBracketAt) {
        macroBodies.add(index,);
        macroHeldBy.push(enclosing[index] ?? (-1),);
        walk.macroBracketAt = -1;
      }
      walk.at += 1;
      continue;
    }
    if (CLOSING_DELIMITERS.has(code,)) {
      stack.pop();
      walk.at += 1;
      continue;
    }
    if (!startsAName(code,)) {
      walk.at += 1;
      continue;
    }
    /**
     The word that begins here, which is the keyword `mod` or something else.
     */
    const word = nameAt({
      text,
      at: walk.at,
    },);
    if (word.name === undefined) {
      walk.at += 1;
      continue;
    }
    walk.at = word.after;
    if (word.name === 'macro_rules') {
      /**
       The place of the bracket the macro's body or its matcher opens, which the reading steps to.
       */
      const bracketAt = placeOfTheNextBracket({
        text,
        at: walk.at,
      },);
      if (bracketAt !== (-1)) {
        walk.macroBracketAt = bracketAt;
        walk.at = bracketAt;
      }
      continue;
    }
    if (word.name !== 'mod')
      continue;
    if (stack.some(function inAMacroBody(index) {
      return macroBodies.has(index,);
    },))
      continue;
    /**
     The name the keyword declares, past the blanks between them.
     */
    const named = nameAt({
      text,
      at: afterBlanks({
        text,
        at: walk.at,
      },),
    },);
    if (named.name === undefined)
      continue;
    /**
     The place of what ends the declaration, which a body's `{` or the semicolon of one that names another file.
     */
    const terminatorAt = afterBlanks({
      text,
      at: named.after,
    },);
    /**
     That code point.
     */
    const terminator = codeAt({
      text,
      at: terminatorAt,
    },);
    if ((terminator !== OPENING_BRACE) && (terminator !== SEMICOLON))
      continue;
    declarations.push({
      name: named.name,
      namesAFile: terminator === SEMICOLON,
      enclosing: stack.at(-1,) ?? (-1),
      body: terminator === OPENING_BRACE
        ? enclosing.length
        : -1,
    },);
  }
  return {
    declarations,
    enclosingOfLine,
    offsetOfLine,
    macroHeldBy,
  };
}

/**
 Whether one entry of a re-exported path is certain to stay inside the inline module bodies of the file it is written in,
 from the body the path is written in.

 The answer starts at "not certain", and each certain step is one of three arms:

 - the name is declared exactly once in the body being walked, with a body of its own, and that body declares no `mod` of
   the name with no body;
 - the walk reaches the body the glob opens, and that body declares no module with no body of its own;
 - the last name of a path is written in the body the walk stands in and is no module there at all.

 Everything else answers "not certain": two bodies of one name, a `mod` with no body anywhere in the body walked, a
 name the body writes more than once, the last name naming a module at all, and a body holding a `macro_rules!` body,
 whose text this reading cannot know. A statement that is not certain counts.

 @param segments - the entry's segments, the optional `self` already dropped

 @param glob - whether the entry is a glob of the module its segments name

 @param enclosing - the bracket the statement stands in, or -1 at the file's top level

 @param shape - the declarations and the `macro_rules!` bodies of that file's code

 @returns true only when every step above is certain

 @example
 ```ts
 const certain = staysInsideAnInlineBody({
   segments: ['other', 'A'],
   glob: false,
   enclosing: -1,
   shape: moduleShapeOf({ text: 'mod other { pub struct A; }\n' }),
 });
 ```
 */
function staysInsideAnInlineBody({
  segments,
  glob,
  enclosing,
  shape,
}: {
  readonly segments: readonly string[];
  readonly glob: boolean;
  readonly enclosing: number;
  readonly shape: ModuleShape;
},): boolean {
  /**
   The first name of the path, without which nothing is certain.
   */
  const [first,] = segments;
  if (first === undefined)
    return false;
  /**
   The names every step of the walk must reach a body by: all of a glob's, and every name of a path but its last, which
   names an item of the body the walk ends in.
   */
  const bodyNames = glob ? segments : segments.slice(
    0,
    -1,
  );
  /**
   The body the walk stands in, which starts at the statement's own body.
   */
  const walked = { body: enclosing, };
  for (const name of bodyNames) {
    /**
     The one body this name declares in the body the walk stands in, when it declares exactly one and no `mod` of that
     name with no body.
     */
    const next = theOneBodyOf({
      name,
      body: walked.body,
      shape,
    },);
    /**
     The bracket that body opens.
     */
    const nextBody = next.body;
    if (nextBody === undefined)
      return false;
    walked.body = nextBody;
  }
  if (glob) {
    /**
     The declarations the body the glob opens holds itself.
     */
    const held = shape.declarations
      .filter(function inThisBody(declaration) {
        return declaration.enclosing === walked.body;
      },);
    /**
     Whether that body is certain: it declares no `mod` with no body, and holds no macro whose text this reading cannot
     know.
     */
    const declaresNoFile = !held.some(function namesAFile(declaration) {
      return declaration.namesAFile;
    },);
    /**
     Whether a macro whose text this reading cannot know stands in that body.
     */
    /**
     Whether a macro whose text this reading cannot know stands in that body.
     */
    const holdsNoMacro = !holdsAMacro({
      body: walked.body,
      shape,
    },);
    return declaresNoFile && holdsNoMacro;
  }
  /**
   The last name of the path, which names an item of the body the walk ends in and no module of it.
   */
  const last = segments.at(-1,);
  if (last === undefined)
    return false;
  /**
   Whether the last name is a module of that body in any way, which makes the statement count.
   */
  const isAModule = shape.declarations
    .some(function named(declaration) {
      return declaration.enclosing === walked.body;
    },)
    && shape.declarations
      .some(function isCalled(declaration) {
        return declaration.name === last;
      },);
  /**
   Whether a macro whose text this reading cannot know stands in that body.
   */
  /**
   Whether a macro whose text this reading cannot know stands in that body.
   */
  const holdsNoMacro = !holdsAMacro({
    body: walked.body,
    shape,
  },);
  return (!isAModule) && holdsNoMacro;
}

/**
 The one body a name declares in one body, when it declares exactly one and no `mod` of that name with no body.

 @param name - the name to look up

 @param body - the bracket of the body to look it up in

 @param shape - the declarations and macro bodies of the file's code

 @returns the bracket of that body, and nothing when the name is not certain to name exactly one body here

 @example
 ```ts
 const body = theOneBodyOf({ name: 'other', body: -1, shape: moduleShapeOf({ text: 'mod other { }\n' }) });
 ```
 */
function theOneBodyOf({
  name,
  body,
  shape,
}: {
  readonly name: string;
  readonly body: number;
  readonly shape: ModuleShape;
},): { readonly body?: number } {
  /**
   The declarations of that name in that body.
   */
  const here = shape.declarations
    .filter(function inThisBody(declaration) {
      return declaration.enclosing === body;
    },)
    .filter(function isCalled(declaration) {
      return declaration.name === name;
    },);
  /**
   A `mod` with no body of that name makes the name another file's module on some build, so nothing here is certain.
   */
  if (here.some(function namesAFile(declaration) {
    return declaration.namesAFile;
  },))
    return {};
  /**
   Exactly one body of that name is the one arm this walk can go on through; two of them name two modules.
   */
  if (here.length !== 1)
    return {};
  /**
   The body that one declaration opens, which nothing opens when the declaration was read as a file module.
   */
  const [first,] = here;
  /**
   The bracket that one declaration opens.
   */
  const opened = first?.body ?? (-1);
  return opened < 0 ? {} : { body: opened, };
}

/**
 Whether a `macro_rules!` body stands in one body, whose text this reading cannot know.

 @param body - the bracket of the body to ask about

 @param shape - the declarations and macro bodies of the file's code

 @returns true when a macro's body stands in that body

 @example
 ```ts
 const holds = holdsAMacro({ body: -1, shape: moduleShapeOf({ text: 'macro_rules! m { () => { } }' }) });
 ```
 */
function holdsAMacro({
  body,
  shape,
}: {
  readonly body: number;
  readonly shape: ModuleShape;
},): boolean {
  return shape.macroHeldBy
    .includes(body,);
}

/**
 Whether one re-export statement is left out of round 6's count, because its path stays inside the inline module bodies of
 the file it is written in.

 Such a statement names no other file: the names it publishes are declared by a body this file holds, which only a build
 for another platform or another system compiles, and no path of the crate's tree can reach a body. It cannot go without
 moving those names into a file the tree reaches, which changes what such a build publishes, so it is no finding of this
 round. The check that bans a re-export outside an index file reads the same rule.

 The default is that a statement counts. It is left out only when the walk is certain at every step, and certain means
 exactly this and nothing else:

 - a segment names exactly one inline body in the body being walked, and that body holds no `mod` of the name with no
   body of its own;
 - the next segment is an item written in that body, or again exactly one inline body in it, and then the first rule
   again one level down;
 - the last segment, or every entry of a brace list read entry by entry, is an item written in the body the walk stands
   in, and a glob is certain only when the body it opens declares no module with no body of its own.

 Everything else counts, and no shape needs a case of its own for that: two or more bodies of one name, whatever their
 attributes, because this reading resolves no `cfg`; a `mod` with no body of the name anywhere in the body being walked;
 a glob over a body that declares a file module; a name a body writes more than once in any way; a body holding a
 `macro_rules!` body, whose text this reading cannot know; and any construct this walk has no arm for.
 The fall-through answer of `staysInsideAnInlineBody` is "counts", so an unknown shape cannot be excused.

 A path that begins `crate::` or `super::` is never left out either.

 @param code - one file's code, its comments and literals blanked

 @param at - the place just after the statement's `use`, where its use tree begins

 @param enclosing - the bracket the statement stands in, which `moduleShapeOf` gives for its line

 @param shape - the declarations and the `macro_rules!` bodies of that file's code

 @returns true only when every entry of the path is certain to stay inside the bodies the statement's own body holds

 @example
 ```ts
 const leftOut = reExportsANameOfAnInlineModule({
   code: 'mod other { pub struct Link; }\npub use other::{Link};',
   at: 36,
   enclosing: -1,
   shape: moduleShapeOf({ text: 'mod other { pub struct Link; }\npub use other::{Link};' }),
 });
 ```
 */
export function reExportsANameOfAnInlineModule({
  code,
  at,
  enclosing,
  shape,
}: {
  readonly code: string;
  readonly at: number;
  readonly enclosing: number;
  readonly shape: ModuleShape;
},): boolean {
  /**
   The entries of the statement's path, read from the whole code by the crate's own reader of a use tree, so a brace
   list written over several lines is one entry per name and no line of it is read alone.
   */
  const tree = useTreeAt({
    text: code,
    at,
    prefix: [],
    depth: 0,
  },);
  /**
   The entries the statement writes, one per name it re-exports.
   */
  const { entries, } = tree;
  if (entries.length === 0)
    return false;
  return entries.every(function staysInside(entry) {
    /**
     The entry's first segment, which a path that begins at the crate root or a module above is never left out by.
     */
    const [first,] = entry.segments;
    if ((first === 'crate') || (first === 'super'))
      return false;
    /**
     The entry's segments, the optional `self` dropped because a body is reached from inside itself that way.
     */
    const written = entry.segments;
    /**
     Those segments from the name after `self::`, because a body is reached from inside itself that way.
     */
    const segments = first === 'self' ? written.slice(1,) : written;
    return staysInsideAnInlineBody({
      segments,
      glob: entry.glob,
      enclosing,
      shape,
    },);
  },);
}
